//! Soldier-dot particle layer: visual (and geometric) fluidity without per-man AI.
//!
//! Every element owns a set of dots (1 per man, or 1 per `men_per_dot` at
//! scale). Each dot has a slot in the element's file/rank grid; it springs
//! toward that slot in the element's frame, bent by the element's line
//! deformation (segments), shaken by disorder, pulled forward into a mixed
//! contact band in melee, and released into a scattering flight when the
//! element routs. Dead men leave fallen markers. Cost is O(dots) per update
//! with no decisions; it runs in parallel natively and fast in WASM.

use crate::data::Kind;
use crate::geom::V2;
use crate::rng::splitmix;
use crate::world::*;

pub struct Dots {
    pub men_per_dot: f32,
    pub pos: Vec<V2>,
    pub vel: Vec<V2>,
    pub el: Vec<u32>,
    pub slot: Vec<u32>,
    pub alive: Vec<bool>,
    /// Per element: first dot index and count.
    pub range: Vec<(u32, u32)>,
    pub fallen: Vec<(V2, u8)>,
    pub max_fallen: usize,
}

#[inline]
fn hash01(a: u64, b: u64) -> f32 {
    (splitmix(a.wrapping_mul(0x9E37) ^ b) >> 40) as f32 / (1u64 << 24) as f32
}

impl Dots {
    pub fn new(w: &World, budget: usize) -> Dots {
        let total_men: f32 = w.els.iter().map(|e| e.men0).sum();
        let men_per_dot = (total_men / budget.max(1) as f32).max(1.0).ceil();
        let mut d = Dots { men_per_dot, pos: vec![], vel: vec![], el: vec![], slot: vec![], alive: vec![], range: vec![], fallen: vec![], max_fallen: 60_000 };
        for (i, e) in w.els.iter().enumerate() {
            let n = (e.men0 / men_per_dot).round().max(1.0) as u32;
            let start = d.pos.len() as u32;
            d.range.push((start, n));
            for s in 0..n {
                d.el.push(i as u32);
                d.slot.push(s);
                d.alive.push(true);
                d.vel.push(V2::ZERO);
                d.pos.push(V2::ZERO);
            }
        }
        // place at slots
        for i in 0..w.els.len() {
            let (s, n) = d.range[i];
            let target = slot_layout(w, i, n);
            for k in 0..n {
                let di = (s + k) as usize;
                d.pos[di] = target(k);
            }
        }
        d
    }

    /// Far views draw cells. Keep the same casualty selection and history
    /// without integrating tens of thousands of invisible individual springs.
    pub fn overview(&mut self, w: &World) {
        self.casualties(w, true);
    }

    /// Restore individual positions at the occupied cells after an overview.
    /// Dead slots stay dead and survivors close up as in the spring update.
    pub fn place_survivors(&mut self, w: &World) {
        for (i, &(start, n)) in self.range.iter().enumerate() {
            let range = start as usize..(start + n) as usize;
            let alive = self.alive[range.clone()].iter().filter(|&&a| a).count() as u32;
            let target = slot_layout(w, i, alive);
            let mut rank = 0;
            for di in range {
                if self.alive[di] {
                    self.pos[di] = target(rank);
                    self.vel[di] = V2::ZERO;
                    rank += 1;
                }
            }
        }
    }

    fn casualties(&mut self, w: &World, overview: bool) {
        for i in 0..w.els.len() {
            let e = &w.els[i];
            let (s, n) = self.range[i];
            let want_alive = if e.state == MState::Surrendered || !e.present && e.state == MState::Gone && e.left {
                0
            } else {
                ((e.men / self.men_per_dot).round() as u32).min(n)
            };
            let mut alive_now = 0;
            for k in 0..n {
                if self.alive[(s + k) as usize] {
                    alive_now += 1;
                }
            }
            if alive_now > want_alive {
                let mut to_kill = alive_now - want_alive;
                // kill front-rank/random-ish dots for visual plausibility (they fell in combat)
                for k in 0..n {
                    if to_kill == 0 {
                        break;
                    }
                    let kk = (k.wrapping_mul(2654435761) ^ (w.tick as u32)) % n;
                    let di = (s + kk) as usize;
                    if self.alive[di] {
                        self.alive[di] = false;
                        to_kill -= 1;
                        if self.fallen.len() < self.max_fallen && e.state != MState::Surrendered && !e.left && e.state != MState::Gone {
                            // Hidden positions are stale. Map the casualty's
                            // fractional file index into today's occupied ranks.
                            let p = if overview {
                                let rank = (kk as u64 * alive_now as u64 / n as u64) as u32;
                                slot_target(w, i, rank, alive_now, n)
                            } else {
                                self.pos[di]
                            };
                            self.fallen.push((p, e.side));
                        }
                    }
                }
            }
        }
    }

    pub fn update(&mut self, w: &World, dt: f32) {
        self.casualties(w, false);
        let n_el = w.els.len();
        let pos = &mut self.pos;
        let vel = &mut self.vel;
        let alive = &self.alive;
        let range = &self.range;
        let update_el = |i: usize, pos: &mut [V2], vel: &mut [V2]| {
            let e = &w.els[i];
            let (_, n) = range[i];
            let mut alive_rank = 0u32;
            let alive_count = (0..n).filter(|&k| alive_k(alive, range[i].0, k)).count() as u32;
            let fleeing = (e.state.fleeing() && !e.feigning) || e.state == MState::Gone;
            let ut = &w.reg.unit_types[e.ut];
            let maxv = ut.run * 1.4 + 1.5;
            let target_slot = slot_layout(w, i, alive_count);
            let flee_bearing = if fleeing {
                let dir = if e.vel.len() > 0.1 { e.vel.norm() } else { V2::from_bearing(e.facing) };
                dir.bearing()
            } else {
                0.0
            };
            for k in 0..n {
                let di = k as usize;
                if !alive_k(alive, range[i].0, k) {
                    continue;
                }
                let seed = (i as u64) << 20 | k as u64;
                let target = if fleeing {
                    // scatter: flee direction + per-man angle + speed variance
                    let ang = (hash01(seed, 1) - 0.5) * 1.6;
                    let b = flee_bearing + ang;
                    pos[di] + V2::from_bearing(b) * (ut.run * (0.6 + 0.8 * hash01(seed, 2)) * dt * 3.0)
                } else {
                    let t = target_slot(alive_rank);
                    alive_rank += 1;
                    t
                };
                let to = target - pos[di];
                let spring = if fleeing { 0.8 } else { 1.2 };
                let mut v = to * spring;
                let vl = v.len();
                if vl > maxv {
                    v = v * (maxv / vl);
                }
                vel[di] = vel[di] * 0.3 + v * 0.7;
                // never past the target: a long render step (the viewer jumping minutes ahead) would
                // otherwise fling the men kilometres off their places
                let step = vel[di] * dt;
                pos[di] += if !fleeing && step.len() > to.len() { to } else { step };
            }
        };
        // per-element slices are contiguous
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            let mut chunks: Vec<(usize, &mut [V2], &mut [V2])> = Vec::with_capacity(n_el);
            let mut prest: &mut [V2] = pos.as_mut_slice();
            let mut vrest: &mut [V2] = vel.as_mut_slice();
            for i in 0..n_el {
                let n = range[i].1 as usize;
                let (p, pr) = prest.split_at_mut(n);
                let (v, vr) = vrest.split_at_mut(n);
                prest = pr;
                vrest = vr;
                chunks.push((i, p, v));
            }
            chunks.into_par_iter().for_each(|(i, p, v)| update_el(i, p, v));
        }
        #[cfg(not(feature = "parallel"))]
        {
            for i in 0..n_el {
                let (s, n) = range[i];
                let (s, n) = (s as usize, n as usize);
                update_el(i, &mut pos[s..s + n], &mut vel[s..s + n]);
            }
        }
    }

    /// Render buffer: [x, y, facing, side, flags, weapon_len] per live dot.
    /// flags: state code | kind<<4 | (in_melee<<8) | (firing<<9)
    pub fn render(&self, w: &World, out: &mut Vec<f32>) {
        self.render_with_indices(w, out, None);
    }

    /// Each element owns one contiguous range. Pack its shared fields once and
    /// optionally emit the owning element per visible dot in the same pass.
    pub fn render_with_indices(&self, w: &World, out: &mut Vec<f32>, mut indices: Option<&mut Vec<f32>>) {
        out.clear();
        out.reserve(self.el.len() * 6);
        if let Some(ids) = &mut indices {
            ids.clear();
            ids.reserve(self.el.len());
        }
        for (i, &(start, n)) in self.range.iter().enumerate() {
            let e = &w.els[i];
            if !e.present {
                continue;
            }
            let fleeing = e.state.fleeing();
            let kind = match e.kind {
                Kind::Infantry => 0,
                Kind::Cavalry => 1,
                Kind::Artillery => 2,
                Kind::Vehicle => 3,
                Kind::Chariot => 4,
                Kind::Elephant => 5,
                Kind::Engine => 6,
            };
            let flags = e.state.code() as u32 | kind << 4 | (e.melee_any as u32) << 8 | ((e.act == Act::Firing) as u32) << 9;
            let reach = w.reg.unit_types[e.ut].reach;
            for di in start as usize..(start + n) as usize {
                if !self.alive[di] {
                    continue;
                }
                let face = if fleeing && self.vel[di].len() > 0.3 { self.vel[di].bearing() } else { e.facing };
                out.extend_from_slice(&[self.pos[di].x, self.pos[di].y, face, e.side as f32, flags as f32, reach]);
            }
            if let Some(ids) = &mut indices {
                ids.resize(out.len() / 6, i as f32);
            }
        }
    }
}

#[inline]
fn alive_k(alive: &[bool], start: u32, k: u32) -> bool {
    alive[(start + k) as usize]
}

/// Target world position of the k-th living dot of element i (of `alive` living).
pub fn slot_target(w: &World, i: usize, k: u32, alive: u32, _n: u32) -> V2 {
    slot_layout(w, i, alive)(k)
}

/// All survivors in one element use the same axes, jitter scale and grid.
/// Compute them once for this update, retaining the exact per-slot arithmetic.
fn slot_layout(w: &World, i: usize, alive: u32) -> impl Fn(u32) -> V2 + '_ {
    let e = &w.els[i];
    let f = &w.reg.formations[e.form];
    let fwd = V2::from_bearing(e.facing);
    let right = fwd.perp();
    let disorder = (1.0 - e.cohesion).clamp(0.0, 1.0);
    let jitter_m = 0.15 + disorder * 3.0 + if e.melee_any { 0.8 } else { 0.0 } + if e.act == Act::Milling { 4.0 } else { 0.0 };
    // men in loose order (skirmishers, loose horse, open order) stand scattered over their files,
    // not in ruled lines: a loose screen read as lines drew X's where two screens passed
    let loose = f.elem_w > 0.0 && !matches!(e.kind, Kind::Elephant | Kind::Chariot);
    let (jmx, jmy) = if loose { (jitter_m.max(0.45 * f.file_w), jitter_m.max(0.45 * f.rank_d)) } else { (jitter_m, jitter_m) };
    let alive = alive.max(1);
    let (files, ranks) = if f.all_round {
        let ranks = e.ranks.max(1.0) as u32;
        (alive.div_ceil(ranks).max(4), ranks)
    } else {
        let mut files = (e.width / f.file_w.max(0.3)).round().max(1.0) as u32;
        let ranks_needed = alive.div_ceil(files);
        let ranks = (e.depth / f.rank_d.max(0.3)).round().max(1.0) as u32;
        if ranks_needed > ranks {
            files = alive.div_ceil(ranks).max(1);
        }
        let ranks = alive.div_ceil(files).max(1);
        (files, ranks)
    };
    let (su, sv) = (e.width / files as f32, e.depth / ranks as f32);
    let k_sp = if loose { 0.5 } else { 0.25 };
    move |k| {
        let seed = (i as u64) << 20 | k as u64;
        let jx = (hash01(seed, 11) - 0.5) * 2.0 * jmx;
        let jy = (hash01(seed, 12) - 0.5) * 2.0 * jmy;
        let (u, v) = if f.all_round {
            // hollow square: distribute along perimeter in ranks
            let per_rank = files;
            let r = k / per_rank;
            let p = (k % per_rank) as f32 / per_rank as f32;
            let side = e.width - 2.0 * r as f32 * f.rank_d;
            let hs = side * 0.5;
            let t = p * 4.0;
            let (u, v) = match t as u32 {
                0 => (-hs + side * t.fract(), hs),
                1 => (hs, hs - side * t.fract()),
                2 => (hs - side * t.fract(), -hs),
                _ => (-hs, -hs + side * t.fract()),
            };
            (u, v)
        } else {
            let file = k % files;
            let rank = k / files;
            let u = ((file as f32 + 0.5) / files as f32 - 0.5) * e.width;
            let v = e.depth * 0.5 - (rank as f32 + 0.5) / ranks as f32 * e.depth;
            // (lattice) men are not ruled: each stands off his file and rank by up to a quarter of their
            // spacing (half in loose order: scattered over the ground), so files and ranks show and the
            // edges of a cell are ragged
            let jx = jx.signum() * jx.abs().max((hash01(seed, 14) - 0.5).abs() * 2.0 * k_sp * su);
            let jy = jy.signum() * jy.abs().max((hash01(seed, 15) - 0.5).abs() * 2.0 * k_sp * sv);
            // front ranks lean into the melee
            let lean = if e.melee_any && rank < f.melee_ranks.ceil() as u32 { 0.8 + hash01(seed, 13) * 1.2 } else { 0.0 };
            // (lattice_k) the man stands where his cell stands (the cells carry the line's bends)
            if let Some(p) = w.in_cell(i, u, v) {
                return p + right * jx + fwd * (jy + lean);
            }
            // bend by segment deformation
            let segw = e.width / NSEG as f32;
            let si = (((u + e.width * 0.5) / segw.max(0.1)) as usize).min(NSEG - 1);
            let v = v - e.seg[si] + lean;
            (u, v)
        };
        e.pos + right * (u + jx) + fwd * (v + jy)
    }
}
