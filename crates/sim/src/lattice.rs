//! The cell lattice (docs/design/lattice.md): every body is a lattice of cells (drill sub-units: a
//! file-group of a few files x the ranks of one depth band) held to their slots in the body's
//! formation by bonds, kept apart from other bodies' cells by contact, and off impassable ground.
//!
//! Phase 1 (`lattice_k` 1): the slots follow the body's frame (the box the march moves: the ordered
//! move) and the engine reads nothing back, so a run is identical with the switch on or off; the
//! viewer draws the men placed by the cells and the audit measures the cells' lines.
//!
//! Integrator: position-based dynamics (Muller et al. 2007), stable at the engine's 2 s tick:
//! predict toward the slot at no more than the cells' pace, then K sweeps of bond and contact
//! projections, then velocity from the displacement. Arrays are flat (SoA) and each body's cells
//! contiguous, for the cache and the WASM viewer.

use crate::data::Kind;
use crate::fmath::DetMath;
use crate::geom::V2;
use crate::world::{World, NSEG};

/// Men in a foot cell: half a maniple (a century, Polybius 6.24 [S]) or half a company (a section
/// of the Reglement 1791 / a half-company of Dundas 1792 [S]); lattice.md 2.1.
pub const MEN_FOOT: f32 = 60.0;
/// Men in a horse cell: a turma (Polybius 6.25 [S]), half an ile of 64 [S].
pub const MEN_HORSE: f32 = 30.0;
/// Most cells across the front and in depth of one body (perf bound, lattice.md 4) [U].
pub const MAX_NU: usize = 24;
pub const MAX_NV: usize = 4;
/// Constraint sweeps per tick [U]; time constant of re-dressing at full drill x cohesion [U].
const SWEEPS: usize = 4;
const CONTACT_SWEEPS: usize = 6;
const TAU_S: f32 = 2.0;
const F_FORMED: u8 = 1;
const F_BEAST: u8 = 2;
const F_OCC: u8 = 4;
const F_RELIEF: u8 = 8;

#[derive(Default, Clone)]
pub struct Lattice {
    /// per cell
    pub px: Vec<f32>,
    pub py: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub fa: Vec<f32>,
    pub col: Vec<u8>,
    pub row: Vec<u8>,
    /// per body: first cell, cell count, cells across and in depth this tick, cell front and depth
    /// (m), the cell front the body was cut into (m), whether its cells stood last tick
    pub start: Vec<u32>,
    pub n: Vec<u16>,
    pub nu: Vec<u8>,
    pub nv: Vec<u8>,
    pub cw: Vec<f32>,
    pub cd: Vec<f32>,
    pub cw0: Vec<f32>,
    pub live: Vec<bool>,
    /// scratch: slot targets, previous positions, cell -> body, contact pairs, hash
    sx: Vec<f32>,
    sy: Vec<f32>,
    fx: Vec<f32>,
    fy: Vec<f32>,
    qx: Vec<f32>,
    qy: Vec<f32>,
    ox: Vec<f32>,
    oy: Vec<f32>,
    el: Vec<u32>,
    pairs: Vec<(u32, u32)>,
    bonds: Vec<(u32, u32, f32, u32)>,
}

impl Lattice {
    pub fn cells(&self) -> usize {
        self.px.len()
    }
    #[inline]
    pub fn pos(&self, c: usize) -> V2 {
        V2::new(self.px[c], self.py[c])
    }
}

impl World {
    /// Cut every body into its cells (lattice.md 2.1) and stand them on their slots.
    pub fn lattice_init(&mut self) {
        let mut l = Lattice::default();
        for i in 0..self.els.len() {
            let (nu, nv, cw) = self.lattice_shape(i);
            l.start.push(l.px.len() as u32);
            let n = nu * nv;
            l.n.push(n as u16);
            l.nu.push(nu as u8);
            l.nv.push(nv as u8);
            l.cw.push(cw);
            l.cd.push(1.0);
            l.cw0.push(cw);
            l.live.push(false);
            for _ in 0..n {
                l.px.push(0.0);
                l.py.push(0.0);
                l.vx.push(0.0);
                l.vy.push(0.0);
                l.fa.push(0.0);
                l.col.push(0);
                l.row.push(0);
                l.el.push(i as u32);
            }
        }
        let nc = l.px.len();
        l.sx = vec![0.0; nc];
        l.fx = vec![0.0; nc];
        l.fy = vec![0.0; nc];
        l.sy = vec![0.0; nc];
        l.ox = vec![0.0; nc];
        l.oy = vec![0.0; nc];
        self.lat = l;
        self.lattice_slots();
        let l = &mut self.lat;
        for c in 0..l.px.len() {
            l.px[c] = l.sx[c];
            l.py[c] = l.sy[c];
        }
    }

    /// Cells across, in depth, and the cell front (m) of body i from its men, ranks and frontage
    /// per man (lattice.md 2.1).
    fn lattice_shape(&self, i: usize) -> (usize, usize, f32) {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let w = e.width.max(0.5);
        if f.elem_w > 0.0 && matches!(e.kind, Kind::Elephant | Kind::Chariot) || matches!(e.kind, Kind::Artillery | Kind::Engine | Kind::Vehicle) {
            // beasts, cars, guns: a cell per stretch of at least 20 m of front [U]
            let nu = ((w / 20.0).round() as usize).clamp(1, MAX_NU);
            return (nu, 1, w / nu as f32);
        }
        let ranks = e.ranks.max(1.0);
        let band = f.melee_ranks.max(4.0);
        let nv = ((ranks / band).ceil() as usize).clamp(1, MAX_NV);
        let men_cell = if matches!(e.kind, Kind::Cavalry) || f.mounted { MEN_HORSE } else { MEN_FOOT };
        let files = (men_cell / ranks.min(band)).round().max(1.0);
        let cw = (files * f.file_w.max(0.3)).max(1.0);
        let nu = ((w / cw).round() as usize).clamp(1, MAX_NU);
        (nu, nv, cw)
    }

    /// Slot of every cell in its body's frame this tick (lattice.md 2.4): a grid of nu x nv re-laid
    /// from the current front, or the perimeter of a square; the front row bent by `seg`.
    fn lattice_slots(&mut self) {
        let l = &mut self.lat;
        for i in 0..self.els.len() {
            let e = &self.els[i];
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            if n == 0 {
                continue;
            }
            let f = &self.reg.formations[e.form];
            let fwd = V2::from_bearing(e.facing);
            let right = fwd.perp();
            if f.all_round {
                // square: the cells round the perimeter, each facing out
                let side = e.width.max(1.0);
                let per = 4.0 * side;
                let cw = per / n as f32;
                l.nu[i] = n as u8;
                l.nv[i] = 1;
                l.cw[i] = cw.min(side);
                l.cd[i] = e.depth.min(side * 0.5).max(1.0).min(f.rank_d * e.ranks.max(1.0));
                for k in 0..n {
                    let s = (k as f32 + 0.5) * cw;
                    let side_k = ((s / side) as usize).min(3);
                    let t = s - side_k as f32 * side - side * 0.5;
                    let h = side * 0.5 - l.cd[i] * 0.5;
                    let (u, v, fa) = match side_k {
                        0 => (t, h, e.facing),
                        1 => (h, -t, e.facing + std::f32::consts::FRAC_PI_2),
                        2 => (-t, -h, e.facing + std::f32::consts::PI),
                        _ => (-h, t, e.facing - std::f32::consts::FRAC_PI_2),
                    };
                    let p = e.pos + right * u + fwd * v;
                    let c = s0 + k;
                    l.sx[c] = p.x;
                    l.sy[c] = p.y;
                    l.fa[c] = fa;
                    l.col[c] = k as u8;
                    l.row[c] = 0;
                }
                continue;
            }
            let nu = ((e.width / l.cw0[i]).round() as usize).clamp(1, n);
            let nv = n.div_ceil(nu);
            let cw = e.width.max(0.5) / nu as f32;
            let cd = e.depth.max(0.5) / nv as f32;
            l.nu[i] = nu as u8;
            l.nv[i] = nv as u8;
            l.cw[i] = cw;
            l.cd[i] = cd;
            let segw = e.width.max(0.1) / NSEG as f32;
            for k in 0..n {
                let row = k / nu;
                let in_row = if row + 1 == nv { n - row * nu } else { nu };
                let col = k % nu;
                // a short last row stands centred behind the others
                let u = (col as f32 + 0.5 + (nu - in_row) as f32 * 0.5) * cw - e.width * 0.5;
                let si = (((u + e.width * 0.5) / segw) as usize).min(NSEG - 1);
                let bend = e.seg[si].clamp(-e.depth - 15.0, e.depth);
                let v = e.depth * 0.5 - (row as f32 + 0.5) * cd - bend;
                let p = e.pos + right * u + fwd * v;
                let c = s0 + k;
                l.sx[c] = p.x;
                l.sy[c] = p.y;
                l.fa[c] = e.facing;
                l.col[c] = col as u8;
                l.row[c] = row as u8;
            }
        }
    }

    /// One tick of the lattice (lattice.md 2.3). Reads the world, writes only `self.lat`.
    pub fn lattice_step(&mut self) {
        if self.lat.start.len() != self.els.len() {
            return;
        }
        let dt = self.dt;
        // last tick's slots: the ordered move this tick is the slot's displacement
        let l = &mut self.lat;
        l.qx.clone_from(&l.sx);
        l.qy.clone_from(&l.sy);
        self.lattice_slots();
        let nb = self.els.len();
        // per body: how fast its cells may go, how firmly they keep their slots, inverse mass
        let mut vmax = vec![0.0f32; nb];
        let mut grip = vec![0.0f32; nb];
        let mut slack = vec![0.0f32; nb];
        let mut imass = vec![0.0f32; nb];
        let mut solid_any = vec![false; nb];
        let mut flags = vec![0u8; nb];
        let mut ground_k = vec![(Kind::Infantry, false); nb];
        for i in 0..nb {
            let e = &self.els[i];
            if !e.present {
                continue;
            }
            vmax[i] = self.speed_bound(i) * 1.25;
            let order = (e.drill.max(0.2) * e.cohesion.clamp(0.05, 1.0)).min(1.5);
            grip[i] = 1.0 - (-dt * order / TAU_S).dexp();
            slack[i] = 0.1 + 0.6 * (1.0 - e.cohesion.clamp(0.0, 1.0));
            imass[i] = 1.0 / (e.men.max(1.0) / self.lat.n[i].max(1) as f32);
            flags[i] = self.lattice_flags(i);
            solid_any[i] = flags[i] & (F_OCC | F_FORMED) != 0;
            let f = &self.reg.formations[e.form];
            ground_k[i] = (e.kind, f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot));
        }
        let wet = self.env.wet;
        let mut l = std::mem::take(&mut self.lat);
        // 1. predict
        for i in 0..nb {
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let e = &self.els[i];
            if !e.present {
                l.live[i] = false;
                continue;
            }
            let far = (e.width + e.depth) * 2.0 + 60.0;
            for c in s0..s0 + n {
                l.ox[c] = l.px[c];
                l.oy[c] = l.py[c];
                let to = V2::new(l.sx[c] - l.px[c], l.sy[c] - l.py[c]);
                if !l.live[i] || to.len() > far {
                    // arrived, re-formed off the map, or set down by the set-up fit: on the slot
                    l.px[c] = l.sx[c];
                    l.py[c] = l.sy[c];
                    l.vx[c] = 0.0;
                    l.vy[c] = 0.0;
                    continue;
                }
                // carried by the ordered move, then re-dressing toward the slot
                let mv = V2::new(l.sx[c] - l.qx[c], l.sy[c] - l.qy[c]);
                let mut d = mv + (to - mv) * grip[i];
                let dl = d.len();
                let cap = vmax[i] * dt;
                if dl > cap {
                    d = d * (cap / dl);
                }
                l.px[c] += d.x;
                l.py[c] += d.y;
            }
            l.live[i] = true;
        }
        // 2. contact candidates: bodies near each other (the engine's body grid, built this tick
        // before the march: + 40 m for the march and the cells' lag), then their cells
        let mut cen = vec![(V2::ZERO, 0.0f32); nb];
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let mut c = V2::ZERO;
            for k in s0..s0 + n {
                c += V2::new(l.px[k], l.py[k]);
            }
            c = c * (1.0 / n as f32);
            let mut r = 0.0f32;
            for k in s0..s0 + n {
                r = r.max(c.dist(V2::new(l.px[k], l.py[k])));
            }
            cen[i] = (c, r + 0.5 * (l.cw[i] + l.cd[i]));
        }
        l.pairs.clear();
        let mut near: Vec<u32> = Vec::new();
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] {
                continue;
            }
            near.clear();
            self.grid.query(cen[i].0, cen[i].1 + 40.0, |j| near.push(j));
            for &j in &near {
                let j = j as usize;
                if j <= i || !solid_any[j] || !l.live[j] || cen[i].0.dist(cen[j].0) > cen[i].1 + cen[j].1 + 3.0 {
                    continue;
                }
                let sol = self.lattice_solid(i, j, flags[i], flags[j]);
                if !sol {
                    continue;
                }
                let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]) + 3.0;
                let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                for c in si..si + l.n[i] as usize {
                    for o in sj..sj + l.n[j] as usize {
                        let dx = l.px[o] - l.px[c];
                        let dy = l.py[o] - l.py[c];
                        if dx * dx + dy * dy <= lim * lim {
                            l.pairs.push((c as u32, o as u32));
                        }
                    }
                }
            }
        }
        // 3. constraint sweeps
        // the bonds this tick, rest length = the two slots' distance in the formation
        l.bonds.clear();
        for i in 0..nb {
            if !l.live[i] || self.reg.formations[self.els[i].form].all_round {
                continue;
            }
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let nu = l.nu[i] as usize;
            let nv = n.div_ceil(nu);
            // a short last row stands centred: its cells bond to the cell in front of them
            let off_last = (nu * nv - n) as f32 * 0.5;
            for k in 0..n {
                let (row, col) = (k / nu, k % nu);
                let lat = if col + 1 < nu && k + 1 < n { Some(k + 1) } else { None };
                let dep = if row > 0 {
                    let off = if row + 1 == nv { off_last } else { 0.0 };
                    Some(((row - 1) * nu + ((col as f32 + off).round() as usize).min(nu - 1)).min(n - 1))
                } else {
                    None
                };
                for o in [lat, dep].into_iter().flatten() {
                    let (c, oc) = (s0 + k, s0 + o);
                    let rest = V2::new(l.sx[oc] - l.sx[c], l.sy[oc] - l.sy[c]).len().max(0.1);
                    l.bonds.push((c as u32, oc as u32, rest, i as u32));
                }
            }
        }
        for c in 0..l.px.len() {
            let f = V2::from_bearing(l.fa[c]);
            l.fx[c] = f.x;
            l.fy[c] = f.y;
        }
        // (the last sweeps project contact alone, so the bonds' pull leaves no overlap behind)
        for sweep in 0..SWEEPS + CONTACT_SWEEPS {
            if sweep == SWEEPS {
                // off impassable ground before contact alone settles the cells
                self.lattice_ground(&mut l, &ground_k, wet);
            }
            // bonds: lateral (same row, next column) and depth (to the cell in front)
            if sweep < SWEEPS {
                for &(c, oc, rest, i) in &l.bonds {
                    let (c, oc, i) = (c as usize, oc as usize, i as usize);
                    let sl = slack[i];
                    let stiff = grip[i].max(0.3);
                    let d = V2::new(l.px[oc] - l.px[c], l.py[oc] - l.py[c]);
                    let dl = d.len().max(1e-4);
                    let tgt = dl.clamp(rest * (1.0 - 0.5 * sl), rest * (1.0 + sl));
                    if (tgt - dl).abs() < 1e-4 {
                        continue;
                    }
                    let corr = d * ((dl - tgt) / dl * 0.5 * stiff);
                    l.px[c] += corr.x;
                    l.py[c] += corr.y;
                    l.px[oc] -= corr.x;
                    l.py[oc] -= corr.y;
                }
            }
            // contact: the cells' rectangles held apart along their least-overlap axis (SAT), split
            // by inverse mass, so lines touch but never cross
            for &(a, b) in &l.pairs {
                let (a, b) = (a as usize, b as usize);
                let (i, j) = (l.el[a] as usize, l.el[b] as usize);
                let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
                let (ra, rb) = (fa.perp(), fb.perp());
                let (hua, hva, hub, hvb) = (0.5 * l.cw[i], 0.5 * l.cd[i], 0.5 * l.cw[j], 0.5 * l.cd[j]);
                let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                let mut best = f32::MAX;
                let mut axis = V2::ZERO;
                for ax in [ra, fa, rb, fb] {
                    let ext = hua * ax.dot(ra).abs() + hva * ax.dot(fa).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                    let dd = d.dot(ax);
                    let ov = ext - dd.abs();
                    if ov <= 0.0 {
                        best = 0.0;
                        break;
                    }
                    if ov < best {
                        best = ov;
                        axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                    }
                }
                if best <= 0.0 || best == f32::MAX {
                    continue;
                }
                let (wa, wb) = (imass[i], imass[j]);
                let ws = (wa + wb).max(1e-9);
                l.px[a] -= axis.x * best * wa / ws;
                l.py[a] -= axis.y * best * wa / ws;
                l.px[b] += axis.x * best * wb / ws;
                l.py[b] += axis.y * best * wb / ws;
            }
        }
        // 4. ground and velocity
        self.lattice_ground(&mut l, &ground_k, wet);
        let inv_dt = 1.0 / dt.max(1e-3);
        for i in 0..nb {
            if !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            for c in s0..s0 + l.n[i] as usize {
                l.vx[c] = (l.px[c] - l.ox[c]) * inv_dt;
                l.vy[c] = (l.py[c] - l.oy[c]) * inv_dt;
            }
        }
        self.lat = l;
    }

    fn lattice_flags(&self, i: usize) -> u8 {
        (self.formed_body(i) as u8 * F_FORMED) | (self.beast_body(i) as u8 * F_BEAST) | (self.occ_body(i) as u8 * F_OCC) | (self.relief_passing(i) as u8 * F_RELIEF)
    }

    /// Whether the cells of bodies i and j hold ground against each other: friends as the
    /// invariants count them (phys.rs occ_body + occ_pair, not in a relief passage), enemies both
    /// formed.
    fn lattice_solid(&self, i: usize, j: usize, fi: u8, fj: u8) -> bool {
        if self.els[i].side == self.els[j].side {
            let men_lat = |f: u8| f & F_FORMED == 0 && f & F_BEAST == 0;
            let lat = |f: u8| f & F_FORMED == 0;
            // two loose screens of one side stand apart when neither is marching through the other
            // (two standing screens crossed in an X, the men of both on the same ground)
            if men_lat(fi) && men_lat(fj) && !self.transit(i) && !self.transit(j) && fi & fj & F_OCC != 0 && (fi | fj) & F_RELIEF == 0 {
                return true;
            }
            fi & fj & F_OCC != 0 && !((men_lat(fi) && lat(fj)) || (lat(fi) && men_lat(fj))) && (fi | fj) & F_RELIEF == 0
        } else {
            fi & fj & F_FORMED != 0
        }
    }

    /// The deepest overlap (m) between two cells of different bodies that hold ground against each
    /// other (tests/lattice.rs: lines touch but never cross).
    pub fn lattice_max_overlap(&self) -> f32 {
        let l = &self.lat;
        if l.start.len() != self.els.len() {
            return 0.0;
        }
        let nb = self.els.len();
        let flags: Vec<u8> = (0..nb).map(|i| if self.els[i].present { self.lattice_flags(i) } else { 0 }).collect();
        let mut worst = 0.0f32;
        for i in 0..nb {
            for j in i + 1..nb {
                if !l.live[i] || !l.live[j] || self.els[i].pos.dist(self.els[j].pos) > self.els[i].width + self.els[i].depth + self.els[j].width + self.els[j].depth + 60.0 || !self.lattice_solid(i, j, flags[i], flags[j]) {
                    continue;
                }
                for a in l.start[i] as usize..(l.start[i] + l.n[i] as u32) as usize {
                    for b in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
                        let (fa, fb) = (V2::from_bearing(l.fa[a]), V2::from_bearing(l.fa[b]));
                        let (ra, rb) = (fa.perp(), fb.perp());
                        let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                        let mut ov = f32::MAX;
                        for ax in [ra, fa, rb, fb] {
                            let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                            ov = ov.min(ext - d.dot(ax).abs());
                        }
                        worst = worst.max(ov);
                    }
                }
            }
        }
        worst
    }

    /// A cell on ground its men cannot stand on (terrain move_cost >= 99 for its kind: cliffs, deep
    /// water, buildings for horse) goes back to where it stood last tick; off the map is open ground
    /// (bodies march on and off it).
    fn lattice_ground(&self, l: &mut Lattice, ground_k: &[(Kind, bool)], wet: f32) {
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let on_map = |p: V2| p.x >= 0.0 && p.y >= 0.0 && p.x <= mw && p.y <= mh;
        for i in 0..self.els.len() {
            if !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            let (kind, mounted) = ground_k[i];
            for c in s0..s0 + l.n[i] as usize {
                let p = V2::new(l.px[c], l.py[c]);
                if on_map(p) && self.terrain.move_cost(p, kind, false, mounted, wet) >= 99.0 {
                    let o = V2::new(l.ox[c], l.oy[c]);
                    if !on_map(o) || self.terrain.move_cost(o, kind, false, mounted, wet) < 99.0 {
                        l.px[c] = o.x;
                        l.py[c] = o.y;
                    }
                }
            }
        }
    }

    /// Where the point (u across the front, v toward the front) of body i's formation stands, by
    /// the cell that holds it (dots.rs: the men drawn where their cell is); None without a lattice.
    pub fn in_cell(&self, i: usize, u: f32, v: f32) -> Option<V2> {
        let l = &self.lat;
        if l.start.len() != self.els.len() || !l.live[i] || l.n[i] == 0 {
            return None;
        }
        let e = &self.els[i];
        if self.reg.formations[e.form].all_round {
            return None;
        }
        let (n, nu) = (l.n[i] as usize, l.nu[i] as usize);
        let nv = n.div_ceil(nu);
        let (cw, cd) = (l.cw[i], l.cd[i]);
        let row = (((e.depth * 0.5 - v) / cd).floor().max(0.0) as usize).min(nv - 1);
        let in_row = if row + 1 == nv { n - row * nu } else { nu };
        let off = (nu - in_row) as f32 * 0.5;
        let col = (((u + e.width * 0.5) / cw - off).floor().max(0.0) as usize).min(in_row - 1);
        let c = l.start[i] as usize + row * nu + col;
        let su = (col as f32 + 0.5 + off) * cw - e.width * 0.5;
        let sv = e.depth * 0.5 - (row as f32 + 0.5) * cd;
        let f = V2::from_bearing(l.fa[c]);
        Some(V2::new(l.px[c], l.py[c]) + f.perp() * (u - su) + f * (v - sv))
    }

    /// The pieces body i stands on (realism audit `xcell`): its cells (x, y, facing, front, depth)
    /// when the lattice runs, else its box.
    pub fn pieces(&self, i: usize) -> Vec<[f32; 5]> {
        let e = &self.els[i];
        let l = &self.lat;
        if l.start.len() == self.els.len() && l.live[i] {
            let s0 = l.start[i] as usize;
            return (s0..s0 + l.n[i] as usize).map(|c| [l.px[c], l.py[c], l.fa[c], l.cw[i], l.cd[i]]).collect();
        }
        vec![[e.pos.x, e.pos.y, e.facing, e.width, e.depth]]
    }

    /// The box outline of body i as the viewer drew it before the lattice (web/app.js): the front
    /// set back by `seg` up to twice the half depth, inset `inset` m (realism audit `xself`).
    pub fn outline(&self, i: usize, inset: f32) -> Vec<V2> {
        let e = &self.els[i];
        let mut out = Vec::new();
        let fwd = V2::from_bearing(e.facing);
        let right = fwd.perp();
        let hw = (0.5 * e.width - inset).max(0.05);
        let hd = (0.5 * e.depth - inset).max(0.05);
        let p = |u: f32, v: f32| e.pos + right * u + fwd * v;
        let sg = |k: usize, cap: f32| if e.seg[k] > 0.0 { e.seg[k].min(cap) } else { 0.0 };
        out.push(p(-hw, hd - sg(0, hd)));
        for k in 0..NSEG {
            out.push(p(-hw + (k as f32 + 0.5) * 2.0 * hw / NSEG as f32, hd - sg(k, 2.0 * hd)));
        }
        out.push(p(hw, hd - sg(NSEG - 1, hd)));
        out.push(p(hw, -hd));
        out.push(p(-hw, -hd));
        out
    }

    /// Lattice render buffer (lattice.md 2.10): per cell x, y, facing, cell front, cell depth,
    /// body index, row | col << 8, 1 if its body stands.
    pub fn lattice_render(&self, out: &mut Vec<f32>) {
        out.clear();
        let l = &self.lat;
        if l.start.len() != self.els.len() {
            return;
        }
        for i in 0..self.els.len() {
            let s0 = l.start[i] as usize;
            for c in s0..s0 + l.n[i] as usize {
                out.extend_from_slice(&[l.px[c], l.py[c], l.fa[c], l.cw[i], l.cd[i], i as f32, (l.row[c] as u32 | (l.col[c] as u32) << 8) as f32, l.live[i] as u8 as f32]);
            }
        }
    }
}

pub const LATTICE_STRIDE: usize = 8;
