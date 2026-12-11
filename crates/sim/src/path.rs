//! (path_k) Routes over the ground: least-time search on the terrain grid.
//!
//! A formed body marching to a destination goes straight at it unless the straight way crosses
//! ground it cannot enter (cliff, sea, river, a building) or is much slower than a way round (a
//! wood beside a road). Then it marches by a route: the least-time path over the terrain cells,
//! each cell's time being its length x the movement cost of its ground for the body (Terrain::
//! move_cost, the same as the march) / the slope factor of the climb (Terrain::slope_factor), and
//! the path pulled straight wherever a straight leg is no slower. No new constant beyond the
//! search's own resolution (the terrain cell, coarsened so a search stays under ~60,000 nodes) and
//! the hysteresis that keeps a body from replanning every tick.

use crate::data::Kind;
use crate::geom::V2;
use crate::terrain::Terrain;
use crate::world::{Element, World};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

/// a route is taken only when it saves at least this share of the straight way's time (a body does
/// not leave the straight line for a marginal gain; and the coarse grid's own error is about this)
const GAIN: f32 = 0.8;
/// seconds between route searches for one body whose destination keeps moving
const REPLAN_S: f32 = 30.0;
/// No destination has been searched for the current order yet.
pub(crate) const UNPLANNED: V2 = V2 { x: -1e9, y: -1e9 };

#[derive(Copy, Clone, PartialEq)]
struct Node {
    f: f32,
    i: u32,
}
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal).then_with(|| o.i.cmp(&self.i))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// The ground as the body sees it: seconds per metre on each coarse cell (None = impassable).
struct Field<'a> {
    t: &'a Terrain,
    k: usize,
    w: usize,
    h: usize,
    cost: std::sync::Arc<Vec<f32>>,
    kind: Kind,
}

/// Cache of coarse cost fields by (kind, mounted, wetness in tenths, terrain version).
pub type PathCache = std::sync::Mutex<std::collections::HashMap<(u8, bool, u32, u32), std::sync::Arc<Vec<f32>>>>;

impl<'a> Field<'a> {
    fn new(t: &'a Terrain, kind: Kind, mounted: bool, wet: f32, cache: &PathCache) -> Field<'a> {
        let k = (((t.w * t.h) as f32 / 60000.0).sqrt().ceil() as usize).max(1);
        let (w, h) = (t.w.div_ceil(k), t.h.div_ceil(k));
        let wq = (wet * 10.0).round() as u32;
        let key = (kind as u8, mounted, wq, t.version);
        if let Some(c) = cache.lock().unwrap().get(&key) {
            return Field { t, k, w, h, cost: c.clone(), kind };
        }
        let wet = wq as f32 / 10.0;
        let mut cost = vec![f32::INFINITY; w * h];
        for cy in 0..h {
            for cx in 0..w {
                // a coarse cell is passable if most of its ground is, at the cost of its cheapest
                // passable ground (a road through it is the way the men take)
                let (mut pass, mut all, mut best) = (0, 0, f32::INFINITY);
                for y in cy * k..((cy + 1) * k).min(t.h) {
                    for x in cx * k..((cx + 1) * k).min(t.w) {
                        all += 1;
                        let c = t.move_cost(t.center_of(x, y), kind, false, mounted, wet);
                        if c < 99.0 {
                            pass += 1;
                            best = best.min(c);
                        }
                    }
                }
                if 2 * pass >= all {
                    cost[cy * w + cx] = best;
                }
            }
        }
        let cost = std::sync::Arc::new(cost);
        cache.lock().unwrap().insert(key, cost.clone());
        Field { t, k, w, h, cost, kind }
    }
    fn centre(&self, n: usize) -> V2 {
        let (cx, cy) = (n % self.w, n / self.w);
        let c = self.t.cell * self.k as f32;
        V2::new((cx as f32 + 0.5) * c, (cy as f32 + 0.5) * c)
    }
    fn node(&self, p: V2) -> usize {
        let c = self.t.cell * self.k as f32;
        let cx = ((p.x / c).max(0.0) as usize).min(self.w - 1);
        let cy = ((p.y / c).max(0.0) as usize).min(self.h - 1);
        cy * self.w + cx
    }
    /// seconds per metre (relative) between two points a step apart, None if impassable
    fn step(&self, a: V2, b: V2, ca: f32, cb: f32) -> Option<f32> {
        if !ca.is_finite() || !cb.is_finite() {
            return None;
        }
        let d = b - a;
        let len = d.len().max(1e-3);
        let slope = (self.t.elev_at(b) - self.t.elev_at(a)) / len;
        let sf = Terrain::slope_factor(slope, self.kind).max(0.05);
        Some(len * 0.5 * (ca + cb) / sf)
    }
    /// whether the straight segment a-b crosses heavy ground (movement cost >= 1.5)
    fn heavy_on(&self, a: V2, b: V2) -> bool {
        let d = b - a;
        let h = 0.5 * self.t.cell * self.k as f32;
        let n = ((d.len() / h).ceil() as usize).max(1);
        (0..=n).any(|s| self.cost[self.node(a + d * (s as f32 / n as f32))] >= 1.5)
    }
    /// time along the straight segment a-b, sampled every half coarse cell; None if it crosses
    /// impassable ground
    fn straight(&self, a: V2, b: V2) -> Option<f32> {
        let d = b - a;
        let len = d.len();
        let h = 0.5 * self.t.cell * self.k as f32;
        let n = ((len / h).ceil() as usize).max(1);
        let mut tot = 0.0;
        let mut p0 = a;
        let mut c0 = self.cost[self.node(a)];
        for s in 1..=n {
            let p1 = a + d * (s as f32 / n as f32);
            let c1 = self.cost[self.node(p1)];
            tot += self.step(p0, p1, c0, c1)?;
            p0 = p1;
            c0 = c1;
        }
        Some(tot)
    }
}

impl Element {
    pub(crate) fn set_route(&mut self, route: Option<Vec<V2>>, dest: V2, now: f32) {
        self.route = route.map(VecDeque::from).unwrap_or_default();
        self.route_for = dest;
        self.route_t = now + REPLAN_S;
    }
}

impl World {
    fn route_field(&self, i: usize) -> Field<'_> {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let mounted = f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
        Field::new(&self.terrain, e.kind, mounted, self.env.wet, &self.path_cache)
    }

    /// A route for body i to `to` over the ground (waypoints, the last one `to`), or None when the
    /// straight way is passable and not much slower than any way round, or no way exists.
    pub(crate) fn plan_route(&self, i: usize, to: V2) -> Option<Vec<V2>> {
        let e = &self.els[i];
        let fd = self.route_field(i);
        let straight = fd.straight(e.pos, to);
        // only a way across impassable or heavy ground (a wood, a marsh, scree: half pace or worse,
        // cost >= 1.5 in the terrain library) is worth a search; on open ground straight is best
        if straight.is_some() && !fd.heavy_on(e.pos, to) {
            return None;
        }
        let (s, g) = (fd.node(e.pos), fd.node(to));
        if s == g {
            return None;
        }
        // A* over 8-neighbours; heuristic: straight distance at the cheapest ground of the map
        let cmin = fd.cost.iter().cloned().fold(f32::INFINITY, f32::min).max(1e-3) / 1.15;
        let n = fd.w * fd.h;
        let mut gs = vec![f32::INFINITY; n];
        let mut from = vec![u32::MAX; n];
        let mut open = BinaryHeap::new();
        let gp = fd.centre(g);
        // the start cell is taken as passable (the body stands there)
        let cost_of = |k: usize| if k == s && !fd.cost[k].is_finite() { 2.0 } else { fd.cost[k] };
        gs[s] = 0.0;
        open.push(Node { f: gp.dist(fd.centre(s)) * cmin, i: s as u32 });
        let mut found = false;
        while let Some(Node { i: u, .. }) = open.pop() {
            let u = u as usize;
            if u == g {
                found = true;
                break;
            }
            let (ux, uy) = ((u % fd.w) as i64, (u / fd.w) as i64);
            let pu = fd.centre(u);
            for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (vx, vy) = (ux + dx, uy + dy);
                if vx < 0 || vy < 0 || vx >= fd.w as i64 || vy >= fd.h as i64 {
                    continue;
                }
                let v = (vy as usize) * fd.w + vx as usize;
                // no cutting a corner between two impassable cells
                if dx != 0 && dy != 0 && (!fd.cost[(uy as usize) * fd.w + vx as usize].is_finite() || !fd.cost[(vy as usize) * fd.w + ux as usize].is_finite()) {
                    continue;
                }
                let pv = fd.centre(v);
                let Some(c) = fd.step(pu, pv, cost_of(u), cost_of(v)) else { continue };
                let ng = gs[u] + c;
                if ng < gs[v] {
                    gs[v] = ng;
                    from[v] = u as u32;
                    open.push(Node { f: ng + pv.dist(gp) * cmin, i: v as u32 });
                }
            }
        }
        if !found {
            return None;
        }
        if let Some(st) = straight {
            if gs[g] >= GAIN * st {
                return None;
            }
        }
        // the cells of the path, start to goal
        let mut cells = vec![g];
        while let Some(&c) = cells.last() {
            let p = from[c] as usize;
            if p == u32::MAX as usize || c == s {
                break;
            }
            cells.push(p);
        }
        cells.reverse();
        let mut pts: Vec<V2> = cells.iter().map(|&c| fd.centre(c)).collect();
        pts[0] = e.pos;
        let last = pts.len() - 1;
        pts[last] = to;
        // pull the path straight: from each kept point, go on to the farthest point a straight
        // leg reaches no slower than the path itself
        let mut cum = vec![0.0f32; pts.len()];
        for k in 1..pts.len() {
            cum[k] = cum[k - 1] + fd.straight(pts[k - 1], pts[k]).unwrap_or(f32::INFINITY);
        }
        let mut out = Vec::new();
        let mut a = 0;
        while a < last {
            let mut b = a + 1;
            for c in (a + 2..=last).rev() {
                if let Some(t) = fd.straight(pts[a], pts[c]) {
                    if t <= (cum[c] - cum[a]) * 1.02 {
                        b = c;
                        break;
                    }
                }
            }
            out.push(pts[b]);
            a = b;
        }
        Some(out)
    }

    /// (path_k) Keep body i's route to its present destination: plan one when the destination has
    /// moved off the one the route was made for (at most every REPLAN_S), drop waypoints reached
    /// (under the footprint, or within its half-diagonal).
    pub(crate) fn update_route(&mut self, i: usize, dest: V2) {
        let e = &self.els[i];
        let reach = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
        if e.route_for.dist(dest) > reach.max(20.0) && self.t >= e.route_t {
            let r = self.plan_route(i, dest);
            self.els[i].set_route(r, dest, self.t);
        }
        while self.els[i].route.len() > 1 {
            let e = &self.els[i];
            let p = e.route[0];
            if e.pos.dist(p) >= reach.max(5.0) && !e.obb().contains(p) {
                break;
            }
            // A wide front can cover a corner while its centre is still on the wrong
            // side of a cliff. Use the route planner's own test before cutting across.
            if self.route_field(i).straight(e.pos, e.route[1]).is_none() {
                break;
            }
            self.els[i].route.pop_front();
        }
    }
}
