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
use crate::geom::{wrap_angle, V2};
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
    slot_frames: Vec<SlotFrame>,
}

// About-faces reverse the file and rank axes under the same living men.
// Track this per element so dot indices, casualty selection and pack order stay fixed.
struct SlotFrame {
    facing: f32,
    reversed: bool,
}

#[inline]
fn hash01(a: u64, b: u64) -> f32 {
    (splitmix(a.wrapping_mul(0x9E37) ^ b) >> 40) as f32 / (1u64 << 24) as f32
}

impl Dots {
    pub fn new(w: &World, budget: usize) -> Dots {
        let total_men: f32 = w.els.iter().map(|e| e.men0).sum();
        let men_per_dot = (total_men / budget.max(1) as f32).max(1.0).ceil();
        let slot_frames = w.els.iter().map(|e| SlotFrame { facing: e.facing, reversed: false }).collect();
        let mut d = Dots { men_per_dot, pos: vec![], vel: vec![], el: vec![], slot: vec![], alive: vec![], range: vec![], fallen: vec![], max_fallen: 60_000, slot_frames };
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
            let target = slot_layout(w, i, n, false);
            for k in 0..n {
                let di = (s + k) as usize;
                d.pos[di] = target(k);
            }
        }
        d
    }

    fn track_turns(&mut self, w: &World) {
        for (frame, e) in self.slot_frames.iter_mut().zip(&w.els) {
            if !e.active() || (e.state.fleeing() && !e.feigning) || w.reg.formations[e.form].all_round {
                frame.reversed = false;
            } else if wrap_angle(e.facing - frame.facing).abs() > 3.0 * std::f32::consts::FRAC_PI_4 {
                // Same threshold as Motion.sample. A loose screen may turn
                // nearly halfway round in one tick (Cowpens at 06:56:48).
                frame.reversed = !frame.reversed;
            }
            frame.facing = e.facing;
        }
    }

    /// Far views draw cells. Keep the same casualty selection and history
    /// without integrating tens of thousands of invisible individual springs.
    pub fn overview(&mut self, w: &World) {
        self.track_turns(w);
        self.casualties(w, true);
    }

    /// Restore individual positions at the occupied cells after an overview.
    /// Dead slots stay dead and survivors close up as in the spring update.
    pub fn place_survivors(&mut self, w: &World) {
        self.track_turns(w);
        for (i, &(start, n)) in self.range.iter().enumerate() {
            let range = start as usize..(start + n) as usize;
            let alive = self.alive[range.clone()].iter().filter(|&&a| a).count() as u32;
            let target = slot_layout(w, i, alive, self.slot_frames[i].reversed);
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
            // The entire formation left the ranks alive. Remove its
            // markers in this update, without generating any fallen.
            if e.state == MState::Surrendered || (!e.present && e.state == MState::Gone && e.left) {
                self.alive[s as usize..(s + n) as usize].fill(false);
                continue;
            }
            let want_alive = ((e.men / self.men_per_dot).round() as u32).min(n);
            let mut alive_now = 0;
            for k in 0..n {
                if self.alive[(s + k) as usize] {
                    alive_now += 1;
                }
            }
            if alive_now > want_alive {
                let mut to_kill = alive_now - want_alive;
                // Odd multiplication and XOR permute a power-of-two range.
                // Skip its padding. Modulo n could visit a slot twice and
                // leave other figures fighting for several more ticks.
                let span = n.next_power_of_two();
                for k in 0..span {
                    if to_kill == 0 {
                        break;
                    }
                    let kk = (k.wrapping_mul(2654435761) ^ (w.tick as u32)) & (span - 1);
                    if kk >= n {
                        continue;
                    }
                    let di = (s + kk) as usize;
                    if self.alive[di] {
                        self.alive[di] = false;
                        to_kill -= 1;
                        if self.fallen.len() < self.max_fallen && !e.left && e.state != MState::Gone {
                            // Hidden positions are stale. Map the casualty's
                            // fractional file index into today's occupied ranks.
                            let p = if overview {
                                let rank = (kk as u64 * alive_now as u64 / n as u64) as u32;
                                slot_layout(w, i, alive_now, self.slot_frames[i].reversed)(rank)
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
        self.track_turns(w);
        self.casualties(w, false);
        let n_el = w.els.len();
        let pos = &mut self.pos;
        let vel = &mut self.vel;
        let alive = &self.alive;
        let range = &self.range;
        let frames = &self.slot_frames;
        let update_el = |i: usize, pos: &mut [V2], vel: &mut [V2]| {
            let e = &w.els[i];
            let (_, n) = range[i];
            let mut alive_rank = 0u32;
            let alive_count = (0..n).filter(|&k| alive_k(alive, range[i].0, k)).count() as u32;
            let fleeing = (e.state.fleeing() && !e.feigning) || e.state == MState::Gone;
            let ut = &w.reg.unit_types[e.ut];
            let maxv = ut.run * 1.4 + 1.5;
            let target_slot = slot_layout(w, i, alive_count, frames[i].reversed);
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
    /// flags: state code | kind<<4 | (in_melee<<8) | (fired_this_tick<<9)
    /// Bit 9 describes the whole element's latest fire phase. It does not
    /// identify individual shooters, completed volleys or hits.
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
            let flags = e.state.code() as u32 | kind << 4 | (e.melee_any as u32) << 8 | (e.fired_this_tick() as u32) << 9;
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

/// Target world position of slot k in the element's current file order.
pub fn slot_target(w: &World, i: usize, k: u32, alive: u32, _n: u32) -> V2 {
    slot_layout(w, i, alive, false)(k)
}

/// All survivors in one element use the same axes, jitter scale and grid.
/// Compute them once for this update, retaining the exact per-slot arithmetic.
fn slot_layout(w: &World, i: usize, alive: u32, reversed: bool) -> impl Fn(u32) -> V2 + '_ {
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
        // Keep each man's displacement on the same side, with or without cells.
        let (jx, jy) = if reversed { (-jx, -jy) } else { (jx, jy) };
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
            // Reversing a packed index would send a partial rear rank across
            // the line when the two ranks have different numbers of files.
            let (u, v, rank) = if reversed { (-u, -v, ranks - 1 - rank) } else { (u, v, rank) };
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

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> World {
        let mut w = World::from_json(r#"{
            "name":"Turn in place","libraries":["napoleonic"],"era":"napoleonic",
            "start":"06:45","duration_h":1,"dt":2,"map":{"width":1600,"height":1600,"cell":20},
            "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
            "oob":[
                {"id":"line","name":"Line","side":"a","units":[
                    {"type":"continental","men":51,"formation":"skirmish","facing":178.2,"at":[600,850]},
                    {"type":"continental","men":97,"formation":"awi_line","facing":180,"at":[1100,850]}]},
                {"id":"foe","name":"Foe","side":"b","units":[
                    {"type":"continental","men":60,"formation":"awi_line","facing":180,"at":[800,300]}]}
            ]
        }"#).unwrap();
        w.rebuild_grid();
        w.lattice_step();
        w
    }

    fn assert_render_fire(w: &World, shooter: Option<usize>) {
        let mut rows = Vec::new();
        w.render_buffer(&mut rows);
        assert_eq!(rows.len(), w.els.len() * crate::RENDER_STRIDE);
        for (i, row) in rows.chunks_exact(crate::RENDER_STRIDE).enumerate() {
            assert_eq!(row[12], w.els[i].act as u8 as f32);
            assert_eq!(row[25], w.els[i].target.map_or(-1.0, |t| t as f32));
            assert_eq!(row[26], if shooter == Some(i) { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn firing_intent_alone_keeps_the_dot_fire_bit_clear() {
        let mut w = lines();
        let d = Dots::new(&w, 100_000);
        w.els[1].act = Act::Firing;
        w.els[1].target = Some(2);
        let mut packed = Vec::new();
        assert_render_fire(&w, None);
        d.render(&w, &mut packed);
        assert!(packed.chunks_exact(6).all(|p| p[4] as u32 & (1 << 9) == 0));
        w.fire_phase();
        assert_eq!(w.els[1].act, Act::Firing);
        assert_render_fire(&w, None);
        d.render(&w, &mut packed);
        assert!(packed.chunks_exact(6).all(|p| p[4] as u32 & (1 << 9) == 0));
    }

    #[test]
    fn fire_bit_follows_the_last_fire_phase_even_if_the_action_changes() {
        let mut w = lines();
        w.els[2].pos = w.els[1].pos + V2::new(0.0, 40.0);
        w.rebuild_grid();
        let d = Dots::new(&w, 100_000);
        w.els[1].act = Act::Firing;
        w.els[1].target = Some(2);
        w.fire_phase();
        assert_eq!(w.els[1].idle_fire_s, 0.0);
        w.els[1].act = Act::Moving;
        w.els[1].target = None;
        assert_render_fire(&w, Some(1));
        let (mut packed, mut owners) = (Vec::new(), Vec::new());
        d.render_with_indices(&w, &mut packed, Some(&mut owners));
        assert!(owners.contains(&1.0));
        for (p, owner) in packed.chunks_exact(6).zip(owners) {
            assert_eq!(p[4] as u32 & (1 << 9) != 0, owner == 1.0);
        }
        assert_eq!(w.els[1].act, Act::Moving);
        w.fire_phase();
        assert_render_fire(&w, None);
        d.render(&w, &mut packed);
        assert!(packed.chunks_exact(6).all(|p| p[4] as u32 & (1 << 9) == 0));
    }

    #[test]
    fn about_face_keeps_the_screen_spread_and_the_same_men_on_each_wing() {
        // Cowpens, 06:56:48. Sending both wings to the same slot numbers
        // after the turn squeezed the 153 m screen to 52 m eight seconds later.
        let mut w = lines();
        let mut d = Dots::new(&w, 100_000);
        let start = d.pos.clone();
        let original = [w.els[0].facing, w.els[1].facing];
        for facing in [[0.0, 0.0], original] {
            w.els[0].facing = facing[0];
            w.els[1].facing = facing[1];
            w.lattice_step();
            for _ in 0..6 {
                d.update(&w, w.dt);
                assert!(d.pos[0].dist(d.pos[50]) > 145.0);
                // The screen also wheels 1.8 degrees. The second company
                // turns exactly about, with an odd number of men in two ranks.
                for (k, &p) in start.iter().enumerate() {
                    let tolerance = if d.el[k] == 0 { 3.0 } else { 0.02 };
                    assert!(d.pos[k].dist(p) < tolerance, "dot {k} crossed the line");
                }
            }
        }
    }

    #[test]
    fn turn_keeps_individual_offsets_without_lattice_cells() {
        let mut w = lines();
        w.lat.live[1] = false;
        let mut d = Dots::new(&w, 100_000);
        let before = d.pos.clone();
        w.els[1].facing = 0.0;
        d.update(&w, w.dt);
        let (start, n) = d.range[1];
        for k in start as usize..(start + n) as usize {
            assert!(d.pos[k].dist(before[k]) < 0.02);
        }
    }

    #[test]
    fn ranks_empty_in_one_update_without_turning_prisoners_into_fallen() {
        let mut w = lines();
        let mut hidden = Dots::new(&w, 100_000);
        let mut shown = Dots::new(&w, 100_000);
        // A 97-man line catches accidental duplicate visits in slot selection.
        let (start, n) = hidden.range[1];
        assert_eq!(n, 97);
        let ranks = start as usize..(start + n) as usize;
        w.els[1].men = 7.0;
        w.els[1].killed = 90.0;
        hidden.overview(&w);
        shown.update(&w, w.dt);
        assert_eq!(hidden.alive, shown.alive);
        assert_eq!(shown.alive[ranks.clone()].iter().filter(|&&a| a).count(), 7);
        assert_eq!(shown.fallen.len(), 90);

        w.accept_surrender(1);
        hidden.overview(&w);
        shown.update(&w, w.dt);
        assert_eq!(hidden.alive, shown.alive);
        assert!(shown.alive[ranks].iter().all(|&a| !a));
        assert_eq!((hidden.fallen.len(), shown.fallen.len()), (90, 90));
    }

    #[test]
    fn overview_restores_the_same_survivors_after_a_turn_and_loss() {
        let mut w = lines();
        let mut hidden = Dots::new(&w, 100_000);
        let mut shown = Dots::new(&w, 100_000);
        w.els[1].facing = 0.0;
        w.els[1].men -= 1.0;
        w.lattice_step();
        hidden.overview(&w);
        hidden.place_survivors(&w);
        // Visible survivors close a casualty's gap over several frames.
        for _ in 0..8 {
            shown.update(&w, w.dt);
        }
        assert_eq!(hidden.alive, shown.alive);
        assert_eq!(hidden.fallen.len(), 1);
        assert_eq!(shown.fallen.len(), 1);
        for (k, &alive) in hidden.alive.iter().enumerate() {
            if alive {
                assert!(hidden.pos[k].dist(shown.pos[k]) < 0.02, "survivor {k} shifted at zoom");
            }
        }
    }

    #[test]
    fn turning_into_a_rout_still_scatters_the_survivors() {
        let mut w = lines();
        let mut d = Dots::new(&w, 100_000);
        let before = d.pos.clone();
        w.els[0].state = MState::Routing;
        w.els[0].facing = 0.0;
        w.els[0].vel = V2::new(0.0, -1.0);
        d.update(&w, w.dt);
        let (start, n) = d.range[0];
        for k in start as usize..(start + n) as usize {
            assert!(d.pos[k].y < before[k].y - 1.0);
        }
    }
}
