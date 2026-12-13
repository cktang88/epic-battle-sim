//! Tick orchestration, zones, history, outcome and checkpoint evaluation,
//! and the flat render buffer consumed by the WASM/PixiJS viewer.

use crate::scenario::CheckTest;
use crate::geom::{wrap_angle, V2};
use crate::world::*;
use serde::Serialize;
use crate::fmath::DetMath;

/// A historical timestamp is supported only by an exact sample or two adjacent
/// observations. Do not project a command across an absence or beyond a replay.
fn sample_at<T: Copy>(times: &[f32], samples: &[Option<T>], at: f32, lerp: impl FnOnce(T, T, f32) -> T) -> Option<T> {
    let hi = times.partition_point(|&t| t < at);
    let t1 = *times.get(hi)?;
    let b = (*samples.get(hi)?)?;
    if t1 == at {
        return Some(b);
    }
    let lo = hi.checked_sub(1)?;
    let a = (*samples.get(lo)?)?;
    Some(lerp(a, b, (at - times[lo]) / (t1 - times[lo])))
}

impl History {
    // Select the same recorded tick for both parts, even when scoring an
    // earlier checkpoint after a battle has ended. A manually supplied
    // history may have a timestamp without a reading for this count.
    fn loss_at(i: usize, count: Option<&str>, casualties: &[f32], killed: &[f32], captured: &[f32], surrendered: &[f32]) -> Option<f32> {
        let sample = |series: &[f32]| series.get(i).copied();
        match count {
            Some("killed") => sample(killed),
            Some("captured") => sample(captured),
            Some("surrendered") => sample(surrendered),
            Some("killed_captured") => Some(sample(killed)? + sample(captured)?),
            _ => sample(casualties),
        }
    }

    fn side_loss_at(&self, s: usize, i: usize, count: Option<&str>) -> Option<f32> {
        Self::loss_at(i, count, &self.side_losses[s], &self.side_killed[s], &self.side_captured[s], &self.side_surrendered[s])
    }

    fn cmd_loss_at(&self, c: usize, i: usize, count: Option<&str>) -> Option<f32> {
        Self::loss_at(i, count, &self.cmd_losses[c], &self.cmd_killed[c], &self.cmd_captured[c], &self.cmd_surrendered[c])
    }
}

impl Disposition {
    fn interpolate(self, other: Self, f: f32) -> Self {
        let mix = |a: f32, b: f32| a + f * (b - a);
        Self {
            facing: wrap_angle(self.facing + f * wrap_angle(other.facing - self.facing)),
            spread: mix(self.spread, other.spread),
            front: mix(self.front, other.front),
            depth: mix(self.depth, other.depth),
        }
    }
}

impl World {
    /// Advance one fixed tick.
    pub fn step(&mut self) {
        if self.ended {
            return;
        }
        // the history starts at t = 0, before anything has moved: start-time disposition keyframes
        // and positions measure the armies as drawn up, not a minute into their first moves
        if self.tick == 0 && self.hist.t.is_empty() {
            self.record();
            self.record_due_counts();
        }
        self.t += self.dt;
        self.tick += 1;
        for e in self.els.iter_mut() {
            e.cas_tick = 0.0;
            e.cas_friend_tick = 0.0;
            e.incoming_tick = 0.0;
            e.fear_tick = 0.0;
            e.push_tick = 0.0;
            e.press_recv_prev = e.press_recv;
            e.press_recv = 0.0;
            e.press_out_prev = e.press_out;
            e.press_out = 0.0;
            e.engaged_share = 0.0;
            e.blow_duty = 0.0;
            e.x_eng = [0.0; 3];
            e.seg_engaged_prev = e.seg_engaged;
            e.seg_engaged = [0.0; NSEG];
            e.wrap_men = 0.0;
            e.wrap_by.clear();
            for k in 0..2 {
                if !e.lap_hit[k] {
                    e.lap_wheel[k][1] = (e.lap_wheel[k][1] - std::f32::consts::FRAC_PI_2 / 180.0 * self.dt).max(0.0);
                }
            }
            e.lap_hit = [false; 2];
        }
        self.phys_tick_begin();
        crate::prof::time("env.update", || self.env.update(self.t, self.dt, self.tun.smoke_half_life_s));
        crate::prof::time("arrivals", || self.arrivals());
        if self.tick % 5 == 0 {
            crate::prof::time("run_script", || self.run_script());
        }
        crate::prof::time("process_inboxes", || self.process_inboxes());
        crate::prof::time("execute_orders", || self.execute_orders());
        crate::prof::time("rotate_lines", || self.rotate_lines());
        if self.tun.relief_k > 0.0 {
            crate::prof::time("relieve_lines", || self.relieve_lines());
        }
        crate::prof::time("update_leaders", || self.update_leaders());
        crate::prof::time("leader_ai", || self.leader_ai());
        crate::prof::time("recall_pursuit", || self.recall_pursuit());
        crate::prof::time("rebuild_grid", || self.rebuild_grid());
        crate::prof::time("perceive", || self.perceive());
        self.observe_script_contacts();
        crate::prof::time("decide", || self.decide());
        crate::prof::time("fire_phase", || self.fire_phase());
        crate::prof::time("resolve_charges", || self.resolve_charges());
        crate::prof::time("melee_phase", || self.melee_phase());
        crate::prof::time("rampage_phase", || self.rampage_phase());
        crate::prof::time("morale_phase", || self.morale_phase());
        let coh0: Vec<f32> = self.els.iter().map(|e| e.cohesion).collect();
        crate::prof::time("movement_phase", || self.movement_phase());
        for (e, c0) in self.els.iter_mut().zip(coh0) {
            if e.cohesion < c0 {
                e.coh_acc[8] += c0 - e.cohesion;
            }
        }
        crate::prof::time("physio_phase", || self.physio_phase());
        crate::prof::time("army_phase", || self.army_phase());
        if self.tun.offmap_pool_k > 0.0 {
            let dt = self.dt;
            self.offmap_pursuit(dt);
        }
        for e in self.els.iter_mut() {
            if e.present && e.act == Act::Idle {
                e.idle_m += e.pos.dist(e.ph.p0);
            }
        }
        if self.tun.lattice_k > 0.0 {
            crate::prof::time("lattice", || self.lattice_step());
        }
        if self.inv.is_some() {
            self.check_invariants();
        }
        // (friendly_overlap checkpoint) sampled every tick: a body marching through another is
        // inside it for only a few seconds
        if self.checkpoints.iter().any(|c| matches!(c.test, CheckTest::FriendlyOverlap { .. })) {
            let n = self.friendly_overlaps();
            for s in 0..4 {
                self.ovl_max[s] = self.ovl_max[s].max(n[s]);
            }
        }
        // first melee contact is caught on the tick it happens, not only when it is still going on
        // at a once-a-minute history sample (a cavalry brush or a bout between lulls can fall between)
        for c in 0..self.cmds.len() {
            if self.hist.cmd_contact_t[c].is_none() && self.cmds[c].all_elements.iter().any(|&e| self.els[e].melee_any) {
                self.hist.cmd_contact_t[c] = Some(self.t);
            }
        }
        if self.tick % ((30.0 / self.dt).max(1.0) as u64) == 0 {
            self.update_zones();
        }
        // fidelity log (contacts, hits and steps of this tick; physical sample once a minute)
        self.fid_tick();
        // Anchor samples to elapsed minutes, even with e.g. seven-second ticks.
        if (self.t / 60.0).floor() > ((self.t - self.dt) / 60.0).floor() {
            self.fid_sample();
            if self.t < self.duration {
                self.record();
            }
        }
        if self.t >= self.duration {
            self.finish();
        }
        self.record_due_counts();
    }

    /// Run for `secs` of simulated time (fast-forward).
    pub fn advance(&mut self, secs: f32) {
        let n = (secs / self.dt).ceil() as u64;
        for _ in 0..n {
            if self.ended {
                break;
            }
            self.step();
        }
    }

    pub fn run_to_end(&mut self) {
        while !self.ended {
            self.step();
        }
    }

    /// An empty or contested zone retains its owner on the map. A local
    /// decision to halt an advance needs evidence of control at this tick.
    pub(crate) fn current_control(&self, zone: &Zone) -> Option<usize> {
        let mut men = vec![0.0f32; self.sides.len()];
        for e in &self.els {
            if e.fighting() && zone.shape.contains(e.pos) {
                men[e.side as usize] += e.men;
            }
        }
        let total: f32 = men.iter().sum();
        let (best, &m) = men.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap())?;
        (total > 0.0 && m / total > 0.75).then_some(best)
    }

    pub fn update_zones(&mut self) {
        for zi in 0..self.zones.len() {
            let Some(best) = self.current_control(&self.zones[zi]) else { continue };
            let old = self.zones[zi].owner;
            if old == best as i8 {
                continue;
            }
            if std::env::var("BSIM_DEBUG_ZONE").is_ok() {
                let who: Vec<String> = self.els.iter().filter(|e| e.active() && self.zones[zi].shape.contains(e.pos)).map(|e| format!("{}[s{} {:?} {:?} men {:.0}]", e.name, e.side, e.state, e.act, e.men)).collect();
                eprintln!("zone t={:.0} {} -> side {}: {:?}", self.t, self.zones[zi].id, best, who);
            }
            self.zones[zi].owner = best as i8;
            if old >= 0 {
                let (zid, sname) = (self.zones[zi].id.clone(), self.sides[best].name.clone());
                self.event("zone", best as i32, -1, -1, format!("{sname} take {zid}"));
            }
        }
    }

    /// Pairs of formed friendly bodies whose footprints (shrunk to 0.9, as the realism audit)
    /// intersect, per side.
    pub fn friendly_overlaps(&self) -> [u32; 4] {
        let mut n = [0u32; 4];
        let formed = |e: &Element| e.fighting() && e.men > 0.0 && self.reg.formations[e.form].formed_order() && e.kind != crate::data::Kind::Artillery;
        let ob = |e: &Element| crate::geom::Obb::new(e.pos, e.facing, 0.9 * e.width, 0.9 * e.depth.max(1.0));
        for i in 0..self.els.len() {
            let a = &self.els[i];
            if !formed(a) {
                continue;
            }
            for j in i + 1..self.els.len() {
                let b = &self.els[j];
                if b.side != a.side || !formed(b) || a.pos.dist(b.pos) > 0.5 * (a.width + b.width + a.depth + b.depth) {
                    continue;
                }
                // (lattice_k 3) two formed friends overlap where their cells do (by more than the
                // audit's 0.5 m, as the 0.9 box allows for men not drawn to the centimetre)
                if self.lat_pair(i, j) {
                    if self.lattice_gap(i, j, crate::geom::V2::ZERO) < -0.5 {
                        n[(a.side as usize).min(3)] += 1;
                    }
                    continue;
                }
                if ob(a).gap(&ob(b)) < 0.0 {
                    n[(a.side as usize).min(3)] += 1;
                }
            }
        }
        n
    }

    /// Shared by the historical judge and CLI snapshots. Fugitives provide a
    /// last known centre only when the command has no formed remnant.
    pub fn recorded_position(&self, c: usize) -> Option<V2> {
        let (mut sx, mut sy, mut sm) = (0.0f32, 0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if el.fighting() && !el.state.fleeing() {
                sx += el.pos.x * el.men;
                sy += el.pos.y * el.men;
                sm += el.men;
            }
        }
        // a command wholly in flight is still somewhere (the Phocians fled to the peak, Hdt 7.218):
        // fall back to where its fugitives are
        if sm <= 0.0 {
            for &e in &self.cmds[c].all_elements {
                let el = &self.els[e];
                if el.active() && el.men > 0.0 {
                    sx += el.pos.x * el.men;
                    sy += el.pos.y * el.men;
                    sm += el.men;
                }
            }
        }
        (sm > 0.0).then(|| V2::new(sx / sm, sy / sm))
    }

    pub fn recorded_leader_position(&self, c: usize) -> Option<V2> {
        self.cmds[c].leader.as_ref().filter(|l| l.alive && !l.fled && l.pos != V2::ZERO).map(|l| l.pos)
    }

    // Counts jump on individual ticks. Before advancing past a requested
    // time, keep the last completed tick. Leave the contact buckets, rout
    // samples, and position interpolation on the original history clock.
    fn record_due_counts(&mut self) {
        while self.hist.pending_counts.last().is_some_and(|&t| t < self.t + self.dt) {
            self.hist.pending_counts.pop();
            if self.hist.count_t.last() != Some(&self.t) {
                self.record_counts();
            }
        }
    }

    fn record_counts(&mut self) {
        self.hist.count_t.push(self.t);
        for c in 0..self.cmds.len() {
            let l = self.cmd_losses(c);
            self.hist.cmd_losses[c].push(l);
            let (k, cp, surrendered) = self.cmds[c].all_elements.iter().fold((0.0, 0.0, 0.0), |a, &i| {
                let e = &self.els[i];
                (a.0 + e.killed, a.1 + e.captured, a.2 + e.surrendered)
            });
            self.hist.cmd_killed[c].push(k);
            self.hist.cmd_captured[c].push(cp);
            self.hist.cmd_surrendered[c].push(surrendered);
            let on: f32 = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].active()).map(|&e| self.els[e].men).sum();
            self.hist.cmd_on_field[c].push(on / self.cmds[c].men0.max(1.0));
        }
        for s in 0..self.sides.len() {
            let l = self.side_losses(s as u8);
            self.hist.side_losses[s].push(l);
            let (k, c) = self.els.iter().filter(|e| e.side as usize == s).fold((0.0, 0.0), |a, e| (a.0 + e.killed, a.1 + e.captured));
            self.hist.side_killed[s].push(k);
            self.hist.side_captured[s].push(c);
            self.hist.side_surrendered[s].push(self.sides[s].surrender_captured);
        }
    }

    fn record(&mut self) {
        self.record_counts();
        self.hist.t.push(self.t);
        for c in 0..self.cmds.len() {
            let r = self.cmd_routing_frac(c);
            self.hist.cmd_routing[c].push(r);
            let centre = self.recorded_position(c);
            self.hist.cmd_pos[c].push(centre);
            let disp = self.cmd_disposition(c);
            self.hist.cmd_disp[c].push(disp);
            let lp = self.recorded_leader_position(c);
            self.hist.leader_pos[c].push(lp);
            let (fled, rear0) = self.cmds[c].all_elements.iter().fold((0.0f32, 0.0f32), |a, &e| (a.0 + self.els[e].rear_fled, a.1 + self.els[e].rear0.max(self.els[e].rear_men + self.els[e].rear_fled)));
            self.hist.cmd_rear_shed[c].push(if rear0 > 0.0 { fled / rear0 } else { 0.0 });
            if self.hist.cmd_contact_t[c].is_none() && self.cmds[c].all_elements.iter().any(|&e| self.els[e].melee_any) {
                self.hist.cmd_contact_t[c] = Some(self.t);
                if crate::dbg_env("BSIM_DEBUG_CONTACT").is_some() { for &e in &self.cmds[c].all_elements { if self.els[e].melee_any { let o = self.els[e].contacts[0].0 as usize; eprintln!("contact t={:.0} {} <-> {} ({:?}/{:?})", self.t, self.els[e].name, self.els[o].name, self.els[o].state, self.els[o].act); } } }
            }
        }
        for z in 0..self.zones.len() {
            // A map flag persists after the last troops leave. Historical
            // control requires fighting troops at this observation.
            let o = self.current_control(&self.zones[z]).map_or(-1, |side| side as i8);
            self.hist.zone_owner[z].push(o);
        }
        for s in 0..self.sides.len() {
            let p: f32 = self.els.iter().filter(|e| e.side as usize == s && e.fighting()).map(|e| e.men).sum();
            self.hist.side_present[s].push(p);
        }
    }

    fn finish(&mut self) {
        // (offmap_pool_k) the pursuit beyond the map runs on after the battle on the map is over,
        // until each pursuer's time is out
        if self.tun.offmap_pool_k > 0.0 {
            let t_end = self.off_pur.iter().map(|p| p.5).fold(self.t, f32::max);
            let t_now = self.t;
            while self.t < t_end && !self.off_pool.is_empty() {
                let s = (t_end - self.t).min(60.0);
                self.t += s;
                self.offmap_pursuit(s);
            }
            self.t = t_now;
        }
        self.ended = true;
        let broken: Vec<bool> = self.sides.iter().map(|s| s.broken).collect();
        let unbroken: Vec<usize> = (0..self.sides.len()).filter(|&s| !broken[s]).collect();
        // (first_break_k) both armies broken: the one that broke first left the field to the other
        // (the second break is the victor's own disorder in the pursuit, not a defeat)
        let first_broken = if self.tun.first_break_k > 0.0 && unbroken.is_empty() && self.sides.len() == 2 {
            match (self.sides[0].broken_t, self.sides[1].broken_t) {
                (Some(a), Some(b)) if a < b => Some(1u8),
                (Some(a), Some(b)) if b < a => Some(0u8),
                _ => None,
            }
        } else {
            None
        };
        self.winner = if unbroken.len() == 1 {
            Some(unbroken[0] as u8)
        } else if first_broken.is_some() {
            first_broken
        } else {
            // neither (or both) broken: compare key zones held, then relative losses
            let mut score = vec![0.0f32; self.sides.len()];
            // a key zone counts for the side still standing on it, not for one that marched off it
            // (Leuctra: the Spartan deployment ground, left at the advance)
            for z in &self.zones {
                if z.key && z.owner >= 0 && self.els.iter().any(|e| e.side as i8 == z.owner && e.fighting() && z.shape.contains(e.pos)) {
                    score[z.owner as usize] += 1.0;
                }
            }
            for s in 0..self.sides.len() {
                let lf = self.side_losses(s as u8) / self.sides[s].men0.max(1.0);
                score[s] -= lf * 2.0;
            }
            let (b, _) = score.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
            Some(b as u8)
        };
        // (last_wounded_k) men who resolved to die where they stood (last_stand) and whose body is
        // gone on a field the enemy holds leave no survivors: their wounded were killed where they lay
        // (Hdt 7.225.3: the barbarians 'buried them with missiles'; none of those at the pass lived,
        // 7.229-232 [V], save the two away at Alpeni and the messenger; Livy 22.51)
        if let Some(wn) = self.winner {
            if self.tun.last_wounded_k > 0.0 {
                for i in 0..self.els.len() {
                    if self.els[i].side != wn && self.last_stand(i) && !self.els[i].fighting() && self.els[i].wounded > 0.0 {
                        let e = &mut self.els[i];
                        e.killed += e.wounded;
                        e.wounded = 0.0;
                    }
                }
            }
        }
        self.record();
        let w = self.winner.map(|w| self.sides[w as usize].name.clone()).unwrap_or_default();
        self.event("end", -1, -1, -1, format!("Battle ends. Victory: {w}"));
    }

    /// How command `c` stands now over its fighting, unrouted bodies (men-weighted): mean facing,
    /// circular spread of facings, frontage across that facing and depth along it. None when none.
    pub fn cmd_disposition(&self, c: usize) -> Option<crate::world::Disposition> {
        let (mut sx, mut sy, mut sm) = (0.0f32, 0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if el.fighting() && !el.state.fleeing() && el.men > 0.0 {
                sx += el.facing.dsin() * el.men;
                sy += el.facing.dcos() * el.men;
                sm += el.men;
            }
        }
        if sm <= 0.0 {
            return None;
        }
        let f = sx.datan2(sy);
        let r = ((sx * sx + sy * sy).sqrt() / sm).clamp(1e-6, 1.0);
        let spread = (-2.0 * r.dln()).max(0.0).sqrt();
        let fwd = V2::from_bearing(f);
        let right = V2::new(fwd.y * -1.0, fwd.x);
        let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if el.fighting() && !el.state.fleeing() && el.men > 0.0 {
                let df = el.facing - f;
                let (hw, hd) = (0.5 * el.width, 0.5 * el.depth);
                let eu = df.dcos().abs() * hw + df.dsin().abs() * hd;
                let ev = df.dsin().abs() * hw + df.dcos().abs() * hd;
                let (cu, cv) = (el.pos.dot(right), el.pos.dot(fwd));
                u0 = u0.min(cu - eu);
                u1 = u1.max(cu + eu);
                v0 = v0.min(cv - ev);
                v1 = v1.max(cv + ev);
            }
        }
        Some(crate::world::Disposition { facing: f, spread, front: u1 - u0, depth: v1 - v0 })
    }

    fn historical_position(&self, c: usize, t: f32, leader: bool) -> Option<V2> {
        if leader {
            return sample_at(&self.hist.t, &self.hist.leader_pos[c], t, V2::lerp);
        }
        // A surviving line and a column of fugitives have different centres
        // even if nobody moved. Do not draw a path through the transition.
        let hi = self.hist.t.partition_point(|&u| u < t);
        if hi > 0 && self.hist.t.get(hi).is_some_and(|&u| u != t) {
            let shape = &self.hist.cmd_disp[c];
            if shape.get(hi - 1).is_some_and(Option::is_some) != shape.get(hi).is_some_and(Option::is_some) {
                return None;
            }
        }
        sample_at(&self.hist.t, &self.hist.cmd_pos[c], t, V2::lerp)
    }

    /// Only contemporaneous fighting centres can witness a spatial relationship.
    /// Fugitives may still be plotted, but cannot stand in for a surviving line.
    fn standing_centre(&self, c: usize, t: f32) -> Option<V2> {
        sample_at(&self.hist.t, &self.hist.cmd_disp[c], t, Disposition::interpolate)?;
        self.historical_position(c, t, false)
    }

    fn count_index(&self, at: &Option<String>) -> Option<usize> {
        // Manually supplied minute histories can share the regular clock.
        let times = if self.hist.count_t.is_empty() { &self.hist.t } else { &self.hist.count_t };
        let Some(clock) = at else { return times.len().checked_sub(1) };
        let t = self.parse_t(clock);
        if t > self.t.max(*times.last()?) {
            return None;
        }
        times.partition_point(|&x| x <= t).checked_sub(1)
    }

    fn side_idx(&self, id: &str) -> Option<usize> {
        self.sides.iter().position(|s| s.id == id)
    }

    /// Evaluate all checkpoints after a run.
    pub fn evaluate(&self) -> Vec<CheckResult> {
        let mut out = vec![];
        let end = self.hist.t.len().saturating_sub(1);
        let tparse = |s: &Option<String>, d: f32| s.as_ref().map(|x| self.parse_t(x)).unwrap_or(d);
        for cp in &self.checkpoints {
            let mut measured = String::new();
            let mut event_s = None;
            let mut comps: Vec<(String, f32)> = Vec::new();
            let count_index = match &cp.test {
                CheckTest::Losses { at, .. } | CheckTest::LossRatio { at, .. } | CheckTest::OnField { at, .. } => self.count_index(at),
                _ => None,
            };
            let (pass, value) = match &cp.test {
                // Legacy scenario metadata, already filtered at world creation.
                CheckTest::Winner { .. } => continue,
                CheckTest::ZoneHeld { zone, side, at, from, to, never } => {
                    let zi = self.zones.iter().position(|z| &z.id == zone);
                    let si = self.side_idx(side).map(|s| s as i8);
                    match (zi, si) {
                        (Some(zi), Some(si)) => {
                            let h = &self.hist.zone_owner[zi];
                            // Ownership is discrete. Use the last observation at or
                            // before the requested time, without borrowing a future sample.
                            let owner = |t| self.hist.t.partition_point(|&u| u <= t).checked_sub(1)
                                .and_then(|i| h.get(i)).copied();
                            if let Some(at) = at {
                                match owner(self.parse_t(at)) {
                                    Some(o) => ((o == si) != *never, o as f32),
                                    None => (false, -1.0),
                                }
                            } else if *never || from.is_some() || to.is_some() {
                                let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                                let observations = self.hist.t.iter().zip(h)
                                    .filter(|(t, _)| **t >= a && **t <= b).map(|(_, &o)| o);
                                let mut n = 0;
                                let mut held = 0;
                                for o in observations {
                                    n += 1;
                                    held += (o == si) as usize;
                                }
                                if n == 0 {
                                    (false, -1.0)
                                } else {
                                    let share = held as f32 / n as f32;
                                    (if *never { held == 0 } else { share >= 0.95 }, share)
                                }
                            } else {
                                (h.get(end).copied() == Some(si), h.get(end).copied().unwrap_or(-1) as f32)
                            }
                        }
                        _ => (false, -1.0),
                    }
                }
                CheckTest::Losses { .. } | CheckTest::LossRatio { .. } | CheckTest::OnField { .. } if count_index.is_none() => {
                    measured = "no count observation at the requested time".into();
                    (false, -1.0)
                }
                CheckTest::Losses { side, command, min, max, absolute, count, .. } => {
                    let i = count_index.unwrap();
                    let (l, base) = if let Some(s) = side {
                        let si = self.side_idx(s).unwrap_or(0);
                        (self.hist.side_loss_at(si, i, count.as_deref()), self.sides[si].men0)
                    } else if let Some(c) = command {
                        let ci = self.cmd_ix.get(c).copied().unwrap_or(0);
                        (self.hist.cmd_loss_at(ci, i, count.as_deref()), self.cmds[ci].men0)
                    } else {
                        (None, 1.0)
                    };
                    if let Some(l) = l {
                        let v = if *absolute { l } else { l / base.max(1.0) };
                        (min.map(|m| v >= m).unwrap_or(true) && max.map(|m| v <= m).unwrap_or(true), v)
                    } else {
                        measured = "no count observation at the requested time".into();
                        (false, -1.0)
                    }
                }
                CheckTest::LossRatio { a, b, min, max, count, .. } => {
                    let i = count_index.unwrap();
                    // a side id, or else a command id (micro tests comparing two bodies of one side)
                    let loss = |k: &str| match self.side_idx(k) {
                        Some(s) => self.hist.side_loss_at(s, i, count.as_deref()),
                        None => self.cmd_ix.get(k).and_then(|&c| self.hist.cmd_loss_at(c, i, count.as_deref())),
                    };
                    match (loss(a), loss(b)) {
                        (Some(la), Some(lb)) if lb > 0.0 => {
                            let v = la / lb;
                            (min.map(|m| v >= m).unwrap_or(true) && max.map(|m| v <= m).unwrap_or(true), v)
                        }
                        (Some(_), Some(_)) => {
                            measured = format!("undefined ratio: zero {} for {b}", count.as_deref().unwrap_or("casualties"));
                            (false, -1.0)
                        }
                        _ => {
                            measured = "no count observation at the requested time".into();
                            (false, -1.0)
                        }
                    }
                }
                CheckTest::Routs { command, from, to, frac, never } => {
                    let ci = self.cmd_ix.get(command).copied().unwrap_or(0);
                    let h = &self.hist.cmd_routing[ci];
                    let first = h.iter().position(|&r| r >= *frac).map(|i| self.hist.t[i]);
                    let v = first.unwrap_or(-1.0);
                    if *never {
                        // "never" with a window = not within that window (e.g. "does not rout before 09:30")
                        let windowed = from.is_some() || to.is_some();
                        let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                        (first.map(|t| windowed && (t < a || t > b)).unwrap_or(true), v)
                    } else {
                        let a = tparse(from, 0.0);
                        let b = tparse(to, self.duration);
                        (first.map(|t| t >= a && t <= b).unwrap_or(false), v)
                    }
                }
                CheckTest::Contact { command, from, to, never } => {
                    let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                    if *never && (from.is_some() || to.is_some()) {
                        let violation = self.first_melee_in_window(command, a, b);
                        (violation.is_none(), violation.unwrap_or(-1.0))
                    } else {
                        let first = self.hist.cmd_contact_t[self.cmd_ix[command]];
                        let pass = if *never { first.is_none() } else { first.is_some_and(|t| t >= a && t <= b) };
                        (pass, first.unwrap_or(-1.0))
                    }
                }
                CheckTest::ArmyBreaks { side, from, to, never } => {
                    let si = self.side_idx(side).unwrap_or(0);
                    let bt = self.sides[si].broken_t;
                    let v = bt.unwrap_or(-1.0);
                    if *never {
                        let windowed = from.is_some() || to.is_some();
                        let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                        (bt.map(|t| windowed && (t < a || t > b)).unwrap_or(true), v)
                    } else {
                        let a = tparse(from, 0.0);
                        let b = tparse(to, self.duration);
                        (bt.map(|t| t >= a && t <= b).unwrap_or(false), v)
                    }
                }
                CheckTest::LeaderKilled { command, from, to, never } => {
                    let ci = self.cmd_ix.get(command).copied().unwrap_or(0);
                    let kt = self.cmds[ci].leader.as_ref().and_then(|l| l.killed_t);
                    let v = kt.unwrap_or(-1.0);
                    if *never {
                        let windowed = from.is_some() || to.is_some();
                        let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                        (kt.map(|t| windowed && (t < a || t > b)).unwrap_or(true), v)
                    } else {
                        let a = tparse(from, 0.0);
                        let b = tparse(to, self.duration);
                        (kt.map(|t| t >= a && t <= b).unwrap_or(false), v)
                    }
                }
                CheckTest::Position { command, at, pos, tol, leader, relation } => {
                    let ci = self.cmd_ix[command];
                    let t = self.parse_t(at);
                    let p = self.historical_position(ci, t, *leader);
                    if let Some(r) = relation {
                        if let Some(p) = p {
                            comps.push(("map".into(), p.dist(V2::new(pos[0], pos[1])) / tol));
                        }
                        let subject = if *leader { p } else { self.standing_centre(ci, t) };
                        match subject.and_then(|p| r.measure(p, *tol, |id| self.standing_centre(self.cmd_ix[id], t))) {
                            Some((miss, fits, detail)) => {
                                comps.push(("relation".into(), miss / tol));
                                measured = format!("{detail}, miss {miss:.0} m");
                                (fits, miss)
                            }
                            None => {
                                measured = "missing subject or reference at the observation time".into();
                                (false, -1.0)
                            }
                        }
                    } else if let Some(p) = p {
                        let d = p.dist(V2::new(pos[0], pos[1]));
                        (d <= *tol, d)
                    } else {
                        (false, -1.0)
                    }
                }
                CheckTest::Disposition { command, at, pos, relation, pos_sd, facing, facing_sd, front, front_sd, depth, depth_sd, spread_sd } => {
                    let ci = self.cmd_ix[command];
                    let t = self.parse_t(at);
                    let p = self.historical_position(ci, t, false);
                    let d = sample_at(&self.hist.t, &self.hist.cmd_disp[ci], t, Disposition::interpolate);
                    if let (Some(q), Some(at)) = (pos, p) {
                        let key = if relation.is_some() { "map" } else { "pos" };
                        comps.push((key.into(), at.dist(V2::new(q[0], q[1])) / pos_sd));
                    }
                    let relative = relation.as_ref().and_then(|r| {
                        d?;
                        r.measure(p?, *pos_sd, |id| self.standing_centre(self.cmd_ix[id], t))
                    });
                    match (p, d) {
                        _ if relation.is_some() && relative.is_none() => {
                            measured = "missing fighting subject or reference at the observation time".into();
                            (false, -1.0)
                        }
                        (Some(p), Some(d)) => {
                            let mut zz: Vec<f32> = Vec::new();
                            let mut ms: Vec<String> = Vec::new();
                            let mut inside = true;
                            if let Some((miss, fits, detail)) = relative {
                                inside = fits;
                                zz.push(miss / pos_sd);
                                comps.push(("relation".into(), miss / pos_sd));
                                ms.push(format!("{detail}, miss {miss:.0} m"));
                            } else if let Some(q) = pos {
                                zz.push(p.dist(V2::new(q[0], q[1])) / pos_sd);
                                ms.push(format!("pos ({:.0},{:.0}) vs ({:.0},{:.0})", p.x, p.y, q[0], q[1]));
                            }
                            if let Some(f) = facing {
                                let mut a = (d.facing.to_degrees() - f).rem_euclid(360.0);
                                if a > 180.0 {
                                    a = 360.0 - a;
                                }
                                zz.push(a / facing_sd);
                                comps.push(("facing".into(), *zz.last().unwrap()));
                                ms.push(format!("facing {:.0} vs {:.0}", d.facing.to_degrees().rem_euclid(360.0), f));
                            }
                            if let Some(w) = front {
                                zz.push((d.front - w).abs() / front_sd.unwrap_or((0.25 * w).max(30.0)));
                                comps.push(("front".into(), *zz.last().unwrap()));
                                ms.push(format!("front {:.0} vs {:.0}", d.front, w));
                            }
                            if let Some(w) = depth {
                                zz.push((d.depth - w).abs() / depth_sd.unwrap_or((0.5 * w).max(20.0)));
                                comps.push(("depth".into(), *zz.last().unwrap()));
                                ms.push(format!("depth {:.0} vs {:.0}", d.depth, w));
                            }
                            if let Some(s) = spread_sd {
                                zz.push(d.spread.to_degrees() / s);
                                comps.push(("spread".into(), *zz.last().unwrap()));
                                ms.push(format!("spread {:.0} deg", d.spread.to_degrees()));
                            }
                            measured = ms.join(", ");
                            if std::env::var("BSIM_DEBUG_DISP").is_ok() {
                                eprintln!("disp {} {} at {}: pos {:?} facing {:.0} spread {:.0} front {:.0} depth {:.0} z {:?}", command, ci, at, p, d.facing.to_degrees(), d.spread.to_degrees(), d.front, d.depth, zz);
                            }
                            let rms = if zz.is_empty() { 0.0 } else { (zz.iter().map(|z| z * z).sum::<f32>() / zz.len() as f32).sqrt() };
                            // A documented centre is a constraint in its own right.
                            // Matching the frontage cannot put a distant command in place.
                            let z = if pos.is_some() || relation.is_some() { rms.max(zz[0]) } else { rms };
                            (inside && z <= 1.0, z)
                        }
                        // A retreating formation and a rout can cross the same point.
                        // Keep the map observation above, but a disposition needs fighters.
                        _ => {
                            measured = "no surviving formation to measure".into();
                            (false, -1.0)
                        }
                    }
                }
                CheckTest::RearShed { command, min, frac } => {
                    let ci = self.cmd_ix.get(command).copied().unwrap_or(0);
                    let h = &self.hist.cmd_routing[ci];
                    // the minute before the rout is recorded: what had gone while the body still stood
                    let i = h.iter().position(|&r| r >= *frac).map(|i| i.saturating_sub(1)).unwrap_or(end);
                    let v = self.hist.cmd_rear_shed[ci].get(i).copied().unwrap_or(0.0);
                    (v >= *min, v)
                }
                CheckTest::OnField { command, max, .. } => {
                    let ci = self.cmd_ix.get(command).copied().unwrap_or(0);
                    let i = count_index.unwrap();
                    let v = self.hist.cmd_on_field[ci].get(i).copied().unwrap_or(0.0);
                    (v <= *max, v)
                }
                CheckTest::FriendlyOverlap { side, max } => {
                    let v = match side.as_ref().and_then(|s| self.side_idx(s)) {
                        Some(s) => self.ovl_max[s.min(3)],
                        None => self.ovl_max.iter().copied().max().unwrap_or(0),
                    } as f32;
                    (v <= *max, v)
                }
                CheckTest::SimultaneousContacts { contacts, before_break } => {
                    let (pass, first, detail) = self.simultaneous_contacts(contacts, before_break);
                    measured = detail;
                    event_s = pass.then_some(first);
                    (pass, first)
                }
                CheckTest::Engagement { a, b, state, from, to, at, sd, mode, on } => {
                    let ((pass, z, m), first) = self.engagement_observation(a, b, *state, from, to, at, *sd, mode, on);
                    if matches!(state, crate::scenario::EngState::FirstContact) { event_s = first; }
                    measured = m;
                    comps.push(("timing".into(), z));
                    (pass, z)
                }
                CheckTest::NoBreakInFormation { command, formation } => {
                    let ci = self.cmd_ix.get(command).copied().unwrap_or(0);
                    let fi = self.reg.formation(formation);
                    let broken = self.cmds[ci].all_elements.iter().filter(|&&e| self.els[e].broken_by_cav_in.is_some() && self.els[e].broken_by_cav_in == fi).count();
                    (broken == 0, broken as f32)
                }
            };
            // disposition and engagement keyframes score exp(-z^2/2) at every z (1 sigma = 0.61), not 1
            // up to z = 1 and then a drop to 0.61; pass stays z <= 1
            let err = if matches!(cp.test, CheckTest::Engagement { .. } | CheckTest::Disposition { .. } | CheckTest::Position { relation: Some(_), .. }) {
                self.check_err(&cp.test, value)
            } else if pass {
                0.0
            } else {
                self.check_err(&cp.test, value)
            };
            if measured.is_empty() {
                measured = self.measured_str(&cp.test, value);
            }
            if matches!(cp.test, CheckTest::Contact { .. } | CheckTest::ArmyBreaks { .. }
                | CheckTest::Routs { .. } | CheckTest::LeaderKilled { .. }) {
                event_s = (value >= 0.0).then_some(value);
            }
            out.push(CheckResult { event_s, id: cp.id.clone(), desc: cp.desc.clone(), grade: cp.grade.clone(), aspect: cp.aspect(), pass, value, err, measured, z: comps, cmds: cp.commands() });
        }
        out.extend(self.physical_checks());
        out
    }

    /// What a run did on a checkpoint, in words, against what was expected (eval breakdown).
    fn measured_str(&self, test: &CheckTest, v: f32) -> String {
        let clock = |t: f32| if t < 0.0 { "never".to_string() } else { self.clock_str(t) };
        let win = |from: &Option<String>, to: &Option<String>, never: bool| {
            let w = format!("{}-{}", from.as_deref().unwrap_or("start"), to.as_deref().unwrap_or("end"));
            if never { format!("expected not in {w}") } else { format!("expected {w}") }
        };
        let band = |min: &Option<f32>, max: &Option<f32>| format!("band {}-{}", min.map(|x| format!("{x}")).unwrap_or("".into()), max.map(|x| format!("{x}")).unwrap_or("".into()));
        match test {
            CheckTest::Winner { side } => format!("winner {} (expected {})", if v < 0.0 { "-".into() } else { self.sides[v as usize].id.clone() }, side),
            CheckTest::ZoneHeld { side, at, from, to, never, .. } => {
                if at.is_some() || (!*never && from.is_none() && to.is_none()) {
                    let owner = self.sides.get(v as i32 as usize).map_or("unheld", |s| s.id.as_str());
                    format!("held by {owner} (expected {}{side})", if *never { "anyone except " } else { "" })
                } else if v < 0.0 {
                    "no ownership samples in window".into()
                } else {
                    format!("{side} held it {:.0}% of the window (expected {}%)", 100.0 * v, if *never { 0 } else { 95 })
                }
            }
            CheckTest::Losses { min, max, .. } | CheckTest::LossRatio { min, max, .. } => format!("{v:.3} ({})", band(min, max)),
            CheckTest::Routs { from, to, never, .. } | CheckTest::Contact { from, to, never, .. } | CheckTest::ArmyBreaks { from, to, never, .. } | CheckTest::LeaderKilled { from, to, never, .. } => if v < 0.0 { format!("never ({})", win(from, to, *never)) } else { format!("at {} ({})", clock(v), win(from, to, *never)) },
            CheckTest::Position { tol, .. } => if v < 0.0 { "nothing to place".into() } else { format!("{v:.0} m off (tolerance {tol:.0})") },
            CheckTest::RearShed { min, .. } => format!("{v:.2} of the rear shed (expected at least {min})"),
            CheckTest::OnField { max, .. } => format!("{v:.2} still on the field (expected at most {max})"),
            CheckTest::FriendlyOverlap { max, .. } => format!("{v:.0} overlapping pairs (expected at most {max})"),
            CheckTest::NoBreakInFormation { .. } => format!("{v:.0} bodies broken by cavalry in formation (expected 0)"),
            _ => format!("{v:.3}"),
        }
    }

    /// How far a failed checkpoint misses, as a continuous error (0 = within the historical band):
    /// - quantities with a band (losses, loss ratios): log2 distance outside the band, so a value
    ///   twice the maximum (or half the minimum) is 1;
    /// - events in a time window: minutes outside the window / 30, so half an hour early or late is
    ///   1. An expected event that never happens earns zero credit.
    /// - missed point control or missing location: no credit. Other yes/no misses: 1.
    /// A run's closeness to history on a checkpoint is 2^-err.
    fn check_err(&self, test: &CheckTest, value: f32) -> f32 {
        let tparse = |s: &Option<String>, d: f32| s.as_ref().map(|x| self.parse_t(x)).unwrap_or(d);
        // 2^-150 rounds to zero in f32. Keep JSON reports finite for an
        // impossible match rather than encoding infinity or a missing value.
        const NO_CREDIT: f32 = 150.0;
        let band = |v: f32, min: &Option<f32>, max: &Option<f32>| -> f32 {
            // A positive amount compared with zero is infinitely far
            // outside a multiplicative band. Do not award epsilon credit.
            if (v == 0.0 && min.is_some_and(|m| m > 0.0)) || (v > 0.0 && *max == Some(0.0)) {
                return NO_CREDIT;
            }
            let lo = min.map(|m| if v < m { (m / v).dlog2() } else { 0.0 }).unwrap_or(0.0);
            let hi = max.map(|m| if v > m { (v / m).dlog2() } else { 0.0 }).unwrap_or(0.0);
            lo + hi
        };
        let window = |t: f32, from: &Option<String>, to: &Option<String>, never: bool| -> f32 {
            if never {
                // a forbidden event that happened: inside the forbidden window, the deeper the worse
                // (half an hour inside = 1); without a window, a flat 1
                if from.is_none() && to.is_none() {
                    return 1.0;
                }
                let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
                if t < a || t > b {
                    return 0.0;
                }
                let inside = match (from, to) {
                    (None, Some(_)) => b - t,
                    (Some(_), None) => t - a,
                    _ => (t - a).min(b - t),
                };
                return (inside / 1800.0).max(0.1);
            }
            if t < 0.0 {
                return NO_CREDIT;
            }
            let (a, b) = (tparse(from, 0.0), tparse(to, self.duration));
            let off = if t < a { a - t } else if t > b { t - b } else { 0.0 };
            off / 1800.0
        };
        match test {
            CheckTest::Losses { .. } | CheckTest::LossRatio { .. } | CheckTest::OnField { .. } if value < 0.0 => NO_CREDIT,
            CheckTest::Losses { min, max, .. } | CheckTest::LossRatio { min, max, .. } => band(value, min, max),
            CheckTest::Routs { from, to, never, .. } | CheckTest::Contact { from, to, never, .. } | CheckTest::ArmyBreaks { from, to, never, .. } | CheckTest::LeaderKilled { from, to, never, .. } => window(value, from, to, *never),
            CheckTest::Winner { .. } | CheckTest::SimultaneousContacts { .. } => NO_CREDIT,
            // Never award half credit merely for having an ownership flag.
            // For intervals, measure the share of the required observations.
            CheckTest::ZoneHeld { at, from, to, never, .. } => {
                if at.is_some() || value < 0.0 || (!*never && from.is_none() && to.is_none()) {
                    NO_CREDIT
                } else if *never {
                    band(1.0 - value, &Some(1.0), &None)
                } else {
                    band(value, &Some(0.95), &None)
                }
            }
            CheckTest::Position { tol, relation, .. } => {
                if value < 0.0 { NO_CREDIT }
                else if relation.is_some() { 0.5 * (value / tol) * (value / tol) / std::f32::consts::LN_2 }
                else { ((value - tol) / tol).max(0.0) }
            }
            CheckTest::RearShed { min, .. } => band(value, &Some(*min), &None),
            // closeness 2^-err = exp(-z_rms^2 / 2)
            CheckTest::Disposition { .. } => if value < 0.0 { NO_CREDIT } else { 0.5 * value * value / std::f32::consts::LN_2 },
            CheckTest::Engagement { .. } => 0.5 * value * value / std::f32::consts::LN_2,
            CheckTest::FriendlyOverlap { max, .. } => (value - max).max(0.0),
            _ => 1.0,
        }
    }

    /// Summary of the run for reports.
    pub fn summary(&self) -> RunSummary {
        let sides = self
            .sides
            .iter()
            .enumerate()
            .map(|(s, sd)| {
                let els = self.els.iter().filter(|e| e.side as usize == s);
                let (mut k, mut w, mut c, mut d) = (0.0, 0.0, 0.0, 0.0);
                for e in els {
                    k += e.killed;
                    w += e.wounded;
                    c += e.captured;
                    d += e.dispersed;
                }
                SideSummary { id: sd.id.clone(), name: sd.name.clone(), men0: sd.men0, killed: k, wounded: w, captured: c,
                    surrendered: sd.surrender_captured, offmap_losses: sd.offmap_losses, dispersed: d, losses: self.side_losses(s as u8), broken_t: sd.broken_t }
            })
            .collect();
        RunSummary { name: self.name.clone(), t: self.t, winner: self.winner.map(|w| self.sides[w as usize].id.clone()), sides }
    }

    /// Flat render buffer: RENDER_STRIDE floats per element.
    pub fn render_buffer(&self, out: &mut Vec<f32>) {
        out.clear();
        for e in &self.els {
            let fid = e.form as f32;
            out.extend_from_slice(&[
                e.pos.x,
                e.pos.y,
                e.facing,
                e.width,
                e.depth,
                e.side as f32,
                e.state.code() as f32,
                if e.men0 > 0.0 { e.men / e.men0 } else { 0.0 },
                e.morale,
                kind_code(e.kind),
                e.cmd as f32,
                if e.present { 1.0 } else { 0.0 },
                e.act as u8 as f32,
                e.cohesion,
                e.fatigue,
                fid,
                e.men,
                e.seg[0],
                e.seg[1],
                e.seg[2],
                e.seg[3],
                e.seg[4],
                e.seg[5],
                e.seg[6],
                e.seg[7],
                e.target.map(|t| t as f32).unwrap_or(-1.0),
                // +26 reports the last fire phase independently of the action at +12.
                if e.fired_this_tick() { 1.0 } else { 0.0 },
            ]);
        }
    }
}

pub const RENDER_STRIDE: usize = 27;

fn kind_code(k: crate::data::Kind) -> f32 {
    use crate::data::Kind::*;
    match k {
        Infantry => 0.0,
        Cavalry => 1.0,
        Artillery => 2.0,
        Vehicle => 3.0,
        Chariot => 4.0,
        Elephant => 5.0,
        Engine => 6.0,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct CheckResult {
    pub id: String,
    pub desc: String,
    pub grade: String,
    /// The weighted aspect inferred from the test or set by the scenario.
    pub aspect: String,
    pub pass: bool,
    pub value: f32,
    /// Elapsed seconds at an observed event, including the first qualifying contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_s: Option<f32>,
    /// continuous miss distance (0 when within the historical band); see `World::check_err`
    pub err: f32,
    /// what the run did, against what was expected, in words
    pub measured: String,
    /// normalised differences per component (dispositions: pos, facing, front, depth, spread;
    /// engagements: timing; physical: count or share/tolerance)
    pub z: Vec<(String, f32)>,
    /// the commands the checkpoint is about
    pub cmds: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SideSummary {
    pub id: String,
    pub name: String,
    pub men0: f32,
    pub killed: f32,
    pub wounded: f32,
    pub captured: f32,
    /// Prisoners who surrendered, already included in captured.
    pub surrendered: f32,
    pub offmap_losses: OffmapLosses,
    pub dispersed: f32,
    pub losses: f32,
    pub broken_t: Option<f32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RunSummary {
    pub name: String,
    pub t: f32,
    pub winner: Option<String>,
    pub sides: Vec<SideSummary>,
}
