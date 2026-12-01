//! Fidelity instrumentation: who fought whom and when (engagement history per command pair, for
//! `engagement` keyframes) and the physical plausibility of the run (the `physical` aspect). Both
//! are logged while the battle runs and only read by checkpoint evaluation; nothing here feeds back
//! into the simulation.

use crate::data::Kind;
use crate::fmath::DetMath;
use crate::geom::{Obb, V2};
use crate::scenario::{Cmds, EngState};
use crate::sim::CheckResult;
use crate::world::{Act, World};
use std::collections::HashMap;

/// One minute of contact between two (leaf) commands. `m` is the history index (the minute that
/// ends at `hist.t[m]`), `mask` bits: 1 melee contact; 2 shot lo -> hi; 4 shot hi -> lo; 8 / 16 lo
/// struck on its flank / rear; 32 / 64 hi struck on its flank / rear. `t0` is the first contact
/// time in the minute, `w` the summed contact width (metres x ticks).
#[derive(Clone, Copy, Debug, Default)]
pub struct EngMin {
    pub m: u32,
    pub mask: u8,
    pub t0: f32,
    pub w: f32,
}

/// Physical-plausibility measures. The first five are hard invariants: nothing on a real field
/// does them, so the tolerance is zero. The last two are soft and z-scored against what a real
/// field allows (see `World::physical_checks`).
pub const NPHYS: usize = 7;
pub const PHYS_NAMES: [&str; NPHYS] = ["overlap", "xcross", "enemy_in", "rout_thru", "teleport", "facing", "melee_gap"];
pub const PHYS_HARD: usize = 5;
const PHYS_DESC: [&str; NPHYS] = [
    "friendly bodies standing on each other's ground as `battlesim inv` counts it (close order: rectangles deeper than 0.25 m; elephants and chariots by their beasts and cars; loose men when crowded off their friends' ranks; a relief passing a line not counted), pair-minutes",
    "of those, pairs whose lines cross at more than 30 deg (an X of lines marching through each other), pair-minutes",
    "formed enemy bodies interpenetrating while neither is in melee (deeper than 0.25 m, boxes shrunk to 0.9 intersect), pair-minutes",
    "fugitives inside a formed enemy body (running through it; boxes shrunk to 0.7), body-minutes",
    "a body moving faster than a man (7 m/s) or a horse (12 m/s) can in one tick, body-ticks",
    "formed bodies out of hand contact facing more than 60 deg away from the nearest free enemy within 400 m (a body screened from it by friends: from its command's front), share of body-minutes",
    "bodies in melee with no enemy within 25 m, share of melee body-minutes",
];

#[derive(Clone, Debug, Default)]
pub struct FidLog {
    /// (shooter, target) element pairs hit by fire or artillery this tick (combat::apply_hit)
    pub fire_tick: Vec<(u32, u32)>,
    /// (lo cmd, hi cmd) -> the minutes they were in contact, in order
    pub pairs: HashMap<(u16, u16), Vec<EngMin>>,
    /// each element's position and presence last tick (teleports)
    pub prev: Vec<(V2, bool)>,
    /// violations per measure over the run, and the denominators of the soft shares
    pub phys: [f64; NPHYS],
    pub phys_den: [f64; NPHYS],
    /// violations per element per measure (attribution to commands)
    pub phys_el: Vec<[u32; NPHYS]>,
    /// per element: body-minutes eligible for the facing and the melee-gap measures
    pub phys_el_den: Vec<[u32; 2]>,
    /// first violations of each kind: (t, measure, element, other element or u32::MAX)
    pub phys_ex: Vec<(f32, u8, u32, u32)>,
}

impl FidLog {
    fn note(&mut self, key: (u16, u16), m: u32, mask: u8, t: f32, w: f32) {
        let v = self.pairs.entry(key).or_default();
        match v.last_mut() {
            Some(l) if l.m == m => {
                l.mask |= mask;
                l.w += w;
            }
            _ => v.push(EngMin { m, mask, t0: t, w }),
        }
    }
}

fn angdiff_deg(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

impl World {
    fn mounted(&self, i: usize) -> bool {
        matches!(self.els[i].kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant)
    }

    fn phys_hit(&mut self, k: usize, i: usize, j: Option<usize>) {
        let f = &mut self.fid;
        if f.phys_el.len() < self.els.len() {
            f.phys_el.resize(self.els.len(), [0; NPHYS]);
        }
        f.phys[k] += 1.0;
        f.phys_el[i][k] += 1;
        if let Some(j) = j {
            f.phys_el[j][k] += 1;
        }
        if f.phys_ex.iter().filter(|x| x.1 as usize == k).count() < 12 {
            f.phys_ex.push((self.t, k as u8, i as u32, j.map(|j| j as u32).unwrap_or(u32::MAX)));
        }
    }

    /// Every tick, after the combat phases: log the contacts and hits of the tick against the
    /// coming history minute, and check every body's step against the speed of a man or a horse.
    pub fn fid_tick(&mut self) {
        let mi = self.hist.t.len() as u32;
        let t = self.t;
        let mut notes: Vec<((u16, u16), u8, f32)> = Vec::new();
        for (i, e) in self.els.iter().enumerate() {
            if e.contacts.is_empty() || !e.active() {
                continue;
            }
            for &(j, asp) in &e.contacts {
                let o = &self.els[j as usize];
                if o.side == e.side {
                    continue;
                }
                let (ci, cj) = (e.cmd as u16, o.cmd as u16);
                // each touching pair is seen from both bodies: half the width each time
                let w: f32 = 0.5 * e.contact_w.iter().filter(|c| c.0 == j).map(|c| c.2).sum::<f32>();
                let lo_is_i = ci <= cj;
                let key = if lo_is_i { (ci, cj) } else { (cj, ci) };
                let mut mask = 1u8;
                if asp == 1 {
                    mask |= if lo_is_i { 8 } else { 32 };
                } else if asp == 2 {
                    mask |= if lo_is_i { 16 } else { 64 };
                }
                let _ = i;
                notes.push((key, mask, w));
            }
        }
        let fire = std::mem::take(&mut self.fid.fire_tick);
        for (s, g) in fire {
            let (a, b) = (&self.els[s as usize], &self.els[g as usize]);
            if a.side == b.side {
                continue;
            }
            let (cs, cg) = (a.cmd as u16, b.cmd as u16);
            if cs <= cg {
                notes.push(((cs, cg), 2, 0.0));
            } else {
                notes.push(((cg, cs), 4, 0.0));
            }
        }
        for (key, mask, w) in notes {
            self.fid.note(key, mi, mask, t, w);
        }
        // teleports: a step longer than a man (7 m/s) or a horse (12 m/s) can cover in one tick
        // (+1 m for the rounding of a reshaped box); bodies arriving or leaving are not compared
        let n = self.els.len();
        if self.fid.prev.len() != n {
            self.fid.prev = self.els.iter().map(|e| (e.pos, e.active())).collect();
            return;
        }
        let mut tele: Vec<usize> = Vec::new();
        for i in 0..n {
            let e = &self.els[i];
            let act = e.active();
            let (p, was) = self.fid.prev[i];
            if act && was {
                let lim = if self.mounted(i) { 12.0 } else { 7.0 };
                if e.pos.dist(p) > lim * self.dt + 1.0 {
                    tele.push(i);
                }
            }
            self.fid.prev[i] = (e.pos, act);
        }
        for i in tele {
            self.phys_hit(4, i, None);
        }
    }

    /// Once a minute: the physical-plausibility sample (mirrors scripts/analysis/realism_audit.py).
    pub fn fid_sample(&mut self) {
        let n = self.els.len();
        let formed: Vec<bool> = self
            .els
            .iter()
            .map(|e| e.fighting() && e.men > 0.0 && self.reg.formations[e.form].formed_order() && e.kind != Kind::Artillery)
            .collect();
        let occ: Vec<bool> = (0..n).map(|i| self.occ_body(i)).collect();
        let shrunk = |e: &crate::world::Element, k: f32| Obb::new(e.pos, e.facing, k * e.width, k * e.depth.max(1.0));
        let mut hits: Vec<(usize, usize, Option<usize>)> = Vec::new();
        let mut den = [0.0f64; NPHYS];
        let mut den_el: Vec<(usize, usize)> = Vec::new();
        let mut nb: Vec<u32> = Vec::new();
        for i in 0..n {
            let e = &self.els[i];
            if !e.active() || e.men <= 0.0 {
                continue;
            }
            let r = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
            nb.clear();
            // the grid was built at the start of the tick: 30 m of slack for the tick's movement
            self.grid.query(e.pos, r + 30.0, |j| nb.push(j));
            // overlap, xcross, enemy_in: bodies on each other's ground as `battlesim inv` counts
            // them (phys.rs `ground_pair`, `ground_viol`): close order by the rectangles, elephants
            // and chariots by their beasts and cars, loose men by crowding (open_order_report.md).
            // A relief passing a line is not counted; the checker's onset bookkeeping (a pair the
            // scenario's layout puts inside each other at t = 0, the tail of a relief) is not
            // kept here.
            if occ[i] {
                for &j in &nb {
                    let j = j as usize;
                    if j <= i || !occ[j] {
                        continue;
                    }
                    let crate::phys::GroundPair::Ovl { g, both_formed } = self.ground_pair(i, j) else { continue };
                    match self.ground_viol(i, j, g, both_formed) {
                        crate::phys::GroundViol::Friend { xcross, .. } => {
                            hits.push((0, i, Some(j)));
                            if xcross {
                                hits.push((1, i, Some(j)));
                            }
                        }
                        crate::phys::GroundViol::Enemy => hits.push((2, i, Some(j))),
                        _ => {}
                    }
                }
            }
            if formed[i] {
                // facing: against the nearest enemy that is free (standing, not locked in melee).
                // Not for a body in hand contact (in melee, in a bout's lull, or touching an enemy):
                // its facing is set by the fight it is in, which it cannot leave to wheel (a formed
                // line wheels only at the halt, not in the press: Polybius 18.26.4, 18.30.4;
                // line_dressing.md), and a free enemy elsewhere is not its to face. Measured at the
                // defaults (15 battles, seeds 1-2), 61% of such samples faced the enemy they were
                // touching and the rest were taken in flank or rear by it (facing_report.md).
                let in_contact = matches!(e.act, Act::Melee | Act::Lull) || !e.contacts.is_empty();
                if !self.reg.formations[e.form].all_round && !in_contact {
                    let mut best: Option<(f32, usize)> = None;
                    self.grid.query_centers(e.pos, 430.0, |j| {
                        let o = &self.els[j as usize];
                        if o.side != e.side && o.fighting() && o.men > 0.0 && o.act != Act::Melee {
                            let d = o.pos.dist(e.pos);
                            if d > 1.0 && d < 400.0 && best.map(|b| d < b.0).unwrap_or(true) {
                                best = Some((d, j as usize));
                            }
                        }
                    });
                    if let Some((_, j)) = best {
                        den[5] += 1.0;
                        den_el.push((i, 0));
                        let dv = self.els[j].pos - e.pos;
                        let brg = dv.x.datan2(-dv.y).to_degrees();
                        // ... and a body whose nearest free enemy is screened by a formed friend
                        // standing across the way between them (a support line, a second line, a
                        // reserve) faces its command's front, not that enemy: the line ahead meets
                        // it, and the support stands ready to relieve or follow it (Polybius
                        // 15.9.7-10 and Livy 8.8.9-11 on the Roman lines; the 1791 Règlement's
                        // second line at 150 toises behind the first, drill_manuals_1791_1792.md)
                        let cmd_front = self.cmds[e.cmd].order.as_ref().map(|o| o.facing.to_degrees());
                        let support_ok = || cmd_front.map(|cf| angdiff_deg(cf, e.facing.to_degrees()) <= 60.0).unwrap_or(false) && self.fid_screened(i, j, &formed);
                        if angdiff_deg(brg, e.facing.to_degrees()) > 60.0 && !support_ok() {
                            hits.push((5, i, Some(j)));
                            if crate::dbg_env("BSIM_DEBUG_FACE").is_some() {
                                self.face_dbg(i, j, brg);
                            }
                        }
                    }
                }
                // melee with nobody there
                if e.act == Act::Melee {
                    den[6] += 1.0;
                    den_el.push((i, 1));
                    let me = e.obb();
                    let mut near = false;
                    self.grid.query(e.pos, r + 60.0, |j| {
                        let o = &self.els[j as usize];
                        if !near && o.side != e.side && o.active() && o.men > 0.0 && me.gap(&o.obb()) <= 25.0 {
                            near = true;
                        }
                    });
                    if !near {
                        hits.push((6, i, None));
                    }
                }
            } else if e.state.fleeing() {
                let ob = shrunk(e, 0.7);
                for &j in &nb {
                    let j = j as usize;
                    if formed[j] && self.els[j].side != e.side && ob.gap(&shrunk(&self.els[j], 0.7)) < 0.0 {
                        hits.push((3, i, Some(j)));
                        break;
                    }
                }
            }
        }
        for k in 0..NPHYS {
            self.fid.phys_den[k] += den[k];
        }
        if self.fid.phys_el_den.len() < n {
            self.fid.phys_el_den.resize(n, [0; 2]);
        }
        for (i, k) in den_el {
            self.fid.phys_el_den[i][k] += 1;
        }
        for (k, i, j) in hits {
            self.phys_hit(k, i, j);
        }
    }

    /// The leaf commands (those elements belong to) of a list of commands, as a mask over `cmds`.
    fn leaf_mask(&self, ids: &Cmds) -> Vec<bool> {
        let mut m = vec![false; self.cmds.len()];
        for id in ids.ids() {
            if let Some(&c) = self.cmd_ix.get(id) {
                m[c] = true;
                for &e in &self.cmds[c].all_elements {
                    m[self.els[e].cmd] = true;
                }
            }
        }
        m
    }

    /// Per history minute: whether the groups `a` and `b` touched (or shot, per `mode`) in that
    /// minute, and the first contact time in it.
    pub fn engagement_series(&self, a: &Cmds, b: &Cmds, mode: Option<&str>, on: Option<&str>) -> (Vec<bool>, Vec<f32>) {
        let n = self.hist.t.len().max(1);
        let (ma, mb) = (self.leaf_mask(a), self.leaf_mask(b));
        let mut raw = vec![false; n];
        let mut t0 = vec![f32::MAX; n];
        for (&(lo, hi), mins) in &self.fid.pairs {
            let (lo, hi) = (lo as usize, hi as usize);
            let a_lo = ma[lo] && mb[hi];
            let a_hi = ma[hi] && mb[lo];
            if !a_lo && !a_hi {
                continue;
            }
            // the faces of b: hi when a is lo
            let (fl, rr) = if a_lo { (32u8, 64u8) } else { (8u8, 16u8) };
            for em in mins {
                let melee = em.mask & 1 != 0;
                let fire = em.mask & 6 != 0;
                let mut ok = match mode.unwrap_or("melee") {
                    "missile" => fire,
                    "any" => melee || fire,
                    _ => melee,
                };
                if ok {
                    if let Some(f) = on {
                        let bits = match f {
                            "flank" => fl,
                            "rear" => rr,
                            _ => fl | rr,
                        };
                        ok = em.mask & bits != 0;
                    }
                }
                if ok {
                    let m = (em.m as usize).min(n - 1);
                    raw[m] = true;
                    t0[m] = t0[m].min(em.t0);
                }
            }
        }
        (raw, t0)
    }

    /// Score an engagement keyframe: (pass, z, what was measured).
    #[allow(clippy::too_many_arguments)]
    pub fn engagement_check(&self, a: &Cmds, b: &Cmds, state: EngState, from: &Option<String>, to: &Option<String>, at: &Option<String>, sd: f32, mode: &Option<String>, on: &Option<String>) -> (bool, f32, String) {
        let n = self.hist.t.len();
        if n == 0 {
            return (false, 4.0, "no history".into());
        }
        let (raw, t0) = self.engagement_series(a, b, mode.as_deref(), on.as_deref());
        // a lull (the engine's bout_lull_s is 90 s) is still the same fight: engaged when touched in
        // the last 3 minutes
        const HOLD: usize = 3;
        let eng: Vec<bool> = (0..n).map(|m| (m.saturating_sub(HOLD)..=m).any(|k| raw[k])).collect();
        let tp = |s: &Option<String>, d: f32| s.as_ref().map(|x| self.parse_t(x)).unwrap_or(d);
        let (fa, fb) = (tp(from, 0.0), tp(to, self.duration));
        let sd = sd.max(1.0);
        let first_any = (0..n).find(|&m| raw[m]).map(|m| t0[m]);
        let fc = first_any.map(|t| self.clock_str(t)).unwrap_or_else(|| "never".into());
        let win: Vec<usize> = (0..n).filter(|&m| self.hist.t[m] >= fa - 1.0 && self.hist.t[m] <= fb + 1.0).collect();
        let span = format!("{}-{}", self.clock_str(fa), self.clock_str(fb));
        match state {
            EngState::Engaged => {
                let l = win.len().max(1) as f32;
                let k = win.iter().filter(|&&m| eng[m]).count() as f32;
                let miss = if k >= l {
                    0.0
                } else if k > 0.0 {
                    l - k
                } else {
                    // nearest contact outside the window, in minutes
                    let g = (0..n).filter(|&m| eng[m]).map(|m| ((fa - self.hist.t[m]).max(self.hist.t[m] - fb).max(0.0)) / 60.0).fold(f32::MAX, f32::min);
                    if g == f32::MAX {
                        f32::MAX
                    } else {
                        l + g
                    }
                };
                let z = (miss / sd).min(4.0);
                (z <= 1.0, z, format!("engaged {:.0}/{:.0} min of {} (first contact {})", k, l, span, fc))
            }
            EngState::NotEngaged => {
                let k = win.iter().filter(|&&m| raw[m]).count() as f32;
                let z = (k / sd).min(4.0);
                let first_in = win.iter().find(|&&m| raw[m]).map(|&m| self.clock_str(t0[m])).unwrap_or_else(|| "-".into());
                (z <= 1.0, z, format!("in contact {:.0} min of {} (first at {})", k, span, first_in))
            }
            EngState::FirstContact => {
                let ta = tp(at, fa);
                let first = (0..n).find(|&m| raw[m] && self.hist.t[m] >= fa - 1.0 && self.hist.t[m] <= fb + 61.0).map(|m| t0[m]);
                let (miss, s) = match first {
                    Some(t1) => ((t1 - ta).abs() / 60.0, format!("first contact {} (expected {})", self.clock_str(t1), self.clock_str(ta))),
                    None => (((self.duration - ta) / 60.0).max(3.0 * sd), format!("no contact in {} (expected {})", span, self.clock_str(ta))),
                };
                let z = (miss / sd).min(4.0);
                (z <= 1.0, z, s)
            }
        }
    }

    /// Violations per measure attributed to the elements of command c (subordinates included),
    /// and the body-minutes eligible for the facing and melee-gap shares.
    pub fn phys_for_cmd(&self, c: usize) -> ([u32; NPHYS], [u32; 2]) {
        let mut v = [0u32; NPHYS];
        let mut d = [0u32; 2];
        for &e in &self.cmds[c].all_elements {
            if let Some(x) = self.fid.phys_el.get(e) {
                for k in 0..NPHYS {
                    v[k] += x[k];
                }
            }
            if let Some(x) = self.fid.phys_el_den.get(e) {
                d[0] += x[0];
                d[1] += x[1];
            }
        }
        (v, d)
    }

    /// The `physical` aspect: one result per measure.
    /// - Hard invariants (friendly overlap, X-crossing, enemy interpenetration outside melee,
    ///   fugitives through a formed enemy, teleports): no real field allows any, so the tolerance is
    ///   zero and every violation costs: closeness 1/(1+n) for n violations (one pair-minute = 0.5).
    /// - Soft measures, z = share / tolerance, closeness exp(-z^2/2):
    ///   - facing away from the nearest free enemy within 400 m: tolerance 10% of body-minutes. A
    ///     body near the enemy is turned away from it only while it wheels or marches across its
    ///     front: a 90-degree wheel of a 200 m line at the drill pace of about 75 m/min takes about
    ///     4 minutes (outer arc 314 m; Dundas 1792, Regolamento 1791 wheeling paces), roughly once an
    ///     hour near the enemy (7%), plus bodies facing a different enemy than the nearest one.
    ///     Not counted: bodies in hand contact (their facing is the fight's), and bodies screened
    ///     from that enemy by a formed friend that face their command's front (supports and second
    ///     lines); see fid_sample and facing_report.md;
    ///   - melee with no enemy within 25 m: tolerance 5% of melee body-minutes. A body is in melee
    ///     only when touching; it may stand in its melee state for the half minute after its
    ///     opponent breaks or steps back for a lull (8 m, bout_step_m), out of a fight of ~10 min.
    pub fn physical_checks(&self) -> Vec<CheckResult> {
        let f = &self.fid;
        let mut out = vec![];
        for k in 0..NPHYS {
            let v = f.phys[k] as f32;
            let (pass, err, value, measured, comps) = if k < PHYS_HARD {
                let ex: Vec<String> = f
                    .phys_ex
                    .iter()
                    .filter(|x| x.1 as usize == k)
                    .take(3)
                    .map(|x| {
                        let a = &self.els[x.2 as usize].name;
                        if x.3 == u32::MAX {
                            format!("{} {}", self.clock_str(x.0), a)
                        } else {
                            format!("{} {} / {}", self.clock_str(x.0), a, self.els[x.3 as usize].name)
                        }
                    })
                    .collect();
                let m = if v > 0.0 { format!("{} violations (hard invariant, tolerance 0); e.g. {}", v, ex.join("; ")) } else { "0 violations".into() };
                (v == 0.0, (1.0 + v).dlog2().min(4.0), v, m, vec![("count".to_string(), v)])
            } else {
                let tol = if k == 5 { 0.10 } else { 0.05 };
                let share = if f.phys_den[k] > 0.0 { (f.phys[k] / f.phys_den[k]) as f32 } else { 0.0 };
                let z = share / tol;
                (z <= 1.0, (0.5 * z * z / std::f32::consts::LN_2).min(4.0), z, format!("{:.1}% of {:.0} (tolerance {:.0}%)", 100.0 * share, f.phys_den[k], 100.0 * tol), vec![("share".to_string(), z)])
            };
            out.push(CheckResult {
                id: format!("phys_{}", PHYS_NAMES[k]),
                desc: PHYS_DESC[k].into(),
                grade: if k < PHYS_HARD { "A".into() } else { "B".into() },
                aspect: "physical".into(),
                pass,
                value,
                err: if pass && k < PHYS_HARD { 0.0 } else { err },
                measured,
                z: comps,
                cmds: vec![],
            });
        }
        out
    }

    /// Is enemy `j` screened from body `i` by a formed friend (`formed`) other than `i` standing
    /// across the segment between their centres? (the physical-sample mirror of
    /// scripts/analysis/realism_audit.py `screened`)
    fn fid_screened(&self, i: usize, j: usize, formed: &[bool]) -> bool {
        let (a, b) = (self.els[i].pos, self.els[j].pos);
        let side = self.els[i].side;
        let mut hit = false;
        self.grid.query_centers((a + b) * 0.5, a.dist(b) * 0.5 + 250.0, |k| {
            let k = k as usize;
            if hit || k == i || k == j || !formed[k] || self.els[k].side != side {
                return;
            }
            let o = &self.els[k];
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth.max(1.0));
            let (u0, v0) = ob.local(a);
            let (u1, v1) = ob.local(b);
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (p0, p1, h) in [(u0, u1, 0.5 * o.width), (v0, v1, 0.5 * o.depth.max(1.0))] {
                let d = p1 - p0;
                if d.abs() < 1e-6 {
                    if p0.abs() > h {
                        return;
                    }
                } else {
                    let (mut ta, mut tb) = ((-h - p0) / d, (h - p0) / d);
                    if ta > tb {
                        std::mem::swap(&mut ta, &mut tb);
                    }
                    t0 = t0.max(ta);
                    t1 = t1.min(tb);
                    if t0 > t1 {
                        return;
                    }
                }
            }
            hit = true;
        });
        hit
    }

    /// (BSIM_DEBUG_FACE) one line per facing-away sample, with what the classification needs.
    fn face_dbg(&self, i: usize, j: usize, brg: f32) {
        let e = &self.els[i];
        let o = &self.els[j];
        let f = e.facing.to_degrees();
        let rel = crate::geom::wrap_angle((brg - f).to_radians()).to_degrees();
        let cmd = &self.cmds[e.cmd];
        let cf = cmd.order.as_ref().map(|x| x.facing.to_degrees()).unwrap_or(f32::NAN);
        // the command's mean facing over its formed bodies
        let mut v = V2::ZERO;
        let mut nform = 0;
        for &k in &cmd.all_elements {
            let x = &self.els[k];
            if x.fighting() && !x.state.fleeing() && x.men > 0.0 {
                v += V2::from_bearing(x.facing);
                nform += 1;
            }
        }
        let mf = if v.len2() > 1e-6 { v.bearing().to_degrees() } else { f32::NAN };
        let (tb, tsame, td) = match e.target {
            Some(t) if (t as usize) < self.els.len() => {
                let tp = self.els[t as usize].pos - e.pos;
                (angdiff_deg(tp.bearing().to_degrees(), f), t as usize == j, tp.len())
            }
            _ => (f32::NAN, false, f32::NAN),
        };
        // friends in melee within 150 m (a fight going on nearby) and the nearest enemy in melee
        let mut fr_melee = 0;
        let mut en_melee = f32::INFINITY;
        self.grid.query_centers(e.pos, 400.0, |k| {
            let x = &self.els[k as usize];
            if x.act == Act::Melee && x.men > 0.0 {
                if x.side == e.side && x.pos.dist(e.pos) < 150.0 {
                    fr_melee += 1;
                } else if x.side != e.side {
                    en_melee = en_melee.min(x.pos.dist(e.pos));
                }
            }
        });
        // the enemy in contact with the widest touching front: how far off its bearing the body faces
        let cb = e
            .contact_w
            .iter()
            .filter(|x| (x.0 as usize) < self.els.len())
            .max_by(|a, b| a.2.total_cmp(&b.2))
            .map(|x| angdiff_deg((self.els[x.0 as usize].pos - e.pos).bearing().to_degrees(), f))
            .unwrap_or(f32::NAN);
        eprintln!(
            "FACE\t{:.0}\t{}\t{}\t{}\t{:?}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{}\t{:?}\t{:?}\t{:.1}\t{}\t{:.0}\t{}\t{:.0}\t{:.1}\t{}\t{}\t{:.0}\t{}\t{}\t{:?}\t{:.0}",
            self.t, i, e.name, cmd.id, e.kind, self.reg.formations[e.form].id, e.state, e.act, e.mode, e.style,
            e.front_hold as u8, e.face_saved.is_some() as u8,
            f, e.goal_facing.to_degrees(), e.axis.to_degrees(), cf, mf, rel, e.pos.dist(o.pos),
            o.name, o.kind, o.act, o.vel.len(), self.screened(i, j) as u8,
            tb, tsame as u8, td, e.vel.len(), e.melee_any as u8, e.contacts.len(), en_melee.min(9999.0), fr_melee, nform,
            cmd.order.as_ref().map(|x| x.spec.kind), cb
        );
    }
}
