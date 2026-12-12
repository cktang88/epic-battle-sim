//! Fidelity instrumentation: who fought whom and when (engagement history per command pair, for
//! `engagement` keyframes) and the physical plausibility of the run (the `physical` aspect). Both
//! are logged while the battle runs and only read by checkpoint evaluation; nothing here feeds back
//! into the simulation.

use crate::data::Kind;
use crate::fmath::DetMath;
use crate::geom::{Obb, V2};
use crate::scenario::{CheckTest, Cmds, EngState, Grading};
use crate::sim::CheckResult;
use crate::world::{Act, World};
use std::collections::{BTreeSet, HashMap};

/// One run of consecutive ticks with the same contact types within a minute. `m` is the history index (the minute that
/// ends at `hist.t[m]`). The low byte of `mask` records 1 melee contact, 2 shot lo -> hi, 4 shot
/// hi -> lo, 8 / 16 lo struck on its flank / rear, 32 / 64 hi struck on its flank / rear.
/// The high byte repeats the melee and face bits for pairs where neither body began the tick
/// fleeing. `t0` is the first contact time in the run, `w` the summed contact width (metres x ticks).
#[derive(Clone, Copy, Debug, Default)]
pub struct EngMin {
    pub m: u32,
    pub mask: u16,
    pub t0: f32,
    pub t1: f32,
    pub w: f32,
}

impl EngMin {
    /// Round up to a real tick of this contact run. The caller checks its end.
    fn tick_from(&self, from: f32, dt: f32) -> f32 {
        self.t0 + ((from - self.t0).max(0.0) / dt).ceil() * dt
    }
}

/// Physical-plausibility measures. The first five are hard invariants: nothing on a real field
/// does them, so the tolerance is zero. The last two are soft and z-scored against what a real
/// field allows (see `World::physical_checks`).
pub const NPHYS: usize = 7;
pub const PHYS_NAMES: [&str; NPHYS] = ["overlap", "xcross", "enemy_in", "rout_thru", "teleport", "facing", "melee_gap"];
pub const PHYS_HARD: usize = 5;
const PHYS_FACING: usize = 5;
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
    /// facing jitter (not scored; `battlesim eval` prints it): per element the tracker
    /// (last facing, extreme facing since the last turn reversal, turn sign, tracked last tick)
    pub jit_st: Vec<(f32, f32, i8, bool)>,
    /// [reversals, degrees turned, eligible body-seconds, line-pair |facing diff| sum (deg),
    /// line pairs sampled, line pairs differing by more than 10 deg]
    pub jit: [f64; 6],
    /// idle and targeting counters (not scored; `idle_tick`): per element, seconds in each
    /// IDLE_CATS and TGT_CATS class
    pub idle_s: Vec<[f32; NIDLE]>,
    pub tgt_s: Vec<[f32; NTGT]>,
    /// Diagnostics (not scored; lap_overlap_report.md), sampled once a minute:
    /// [0] hostile bodies' footprints on each other, in or out of melee, m^2 s (cells for a body whose
    /// cells are its body, else the box); [1] flank-lap sides engaged, [2] flank-lap sides eligible: a
    /// formed body in hand contact whose opposed, wider enemy's front overhangs its flank by 3 m or more
    /// with free, passable ground beside that flank; engaged when a hostile body stands on the flank
    /// (within 1.5 m of its side, behind the front rank)
    pub lap: [f64; 3],
    /// (audit, not scored) loose-order or skirmisher foot, not routed, in hand contact with formed
    /// close-order foot: body-minutes. Skirmishers shoot and fall back before formed foot reaches
    /// them (Polybius 3.113-115, 11.22; Livy 30.33); skirmisher_withdraw_report.md
    pub skirm_melee: f64,
    /// ... the first few such samples: (t, skirmisher, formed foot)
    pub skirm_melee_ex: Vec<(f32, u32, u32)>,
    /// (audit, not scored) loose-order or skirmisher foot, not routed, standing on the ground of a
    /// formed friend (boxes overlapping deeper than 0.25 m): body-minutes. Light troops retire
    /// through the intervals or round the flanks and re-form behind the line (Polybius 15.9.9;
    /// Livy 22.47), they do not stand mixed into the ranks
    pub skirm_own: f64,
}

/// Idle classes: a fighting body under an attack, move or hold order with no enemy in contact or in
/// its missile range and standing still (< 0.2 m/s), while neither army is broken.
/// legitimate: `hold` (ordered to hold, no further order pending), `reserve` (holding, a scripted
/// order for it still to come), `no_order`, `support` (attack or move order, a fighting friend of its
/// side stands within 150 m before it toward the enemy it would close with: a support line behind
/// the line it supports, Livy 8.8.9-11, Vegetius 3.17); illegitimate: `blocked` (halted behind a friend across
/// its way, sup_hold), `target_gone` (the enemy command it was sent against is beaten off or gone),
/// `at_objective` (attack or move order, standing on its objective with nobody within its reach),
/// `other` (attack or move order, standing elsewhere). `trigger_never` is `reserve` whose order
/// never came (reclassified at the end of the run).
pub const NIDLE: usize = 9;
pub const IDLE_CATS: [&str; NIDLE] = [
    "hold",
    "reserve",
    "no_order",
    "support",
    "blocked",
    "target_gone",
    "at_objective",
    "other",
    "trigger_never",
];
/// Targeting classes (seconds of a body under an attack order, `eng_tgt` = the enemy it closes with):
/// `flank_ignored` (an enemy threatens its flank or rear, uncovered, and it closes with another),
/// `farther` (a steady enemy at least 100 m and half again nearer than the one it chose, not in
/// contact), `routed_lock` (its chosen enemy is fleeing or gone and not in contact), `pile` (three
/// or more of its side, not standing as supports behind a friend (friend_before) and wider together
/// than the foe's front and both flanks + 40 m, close with its foe while another fighting enemy body within 300 m of that
/// foe has nobody closing with it), `pike_frontal` (horse closing with or charging the front of a
/// formed pike hedge).
pub const NTGT: usize = 5;
pub const TGT_CATS: [&str; NTGT] = [
    "flank_ignored",
    "farther",
    "routed_lock",
    "pile",
    "pike_frontal",
];

/// Idle/targeting summary of a run: seconds per class summed over bodies, and the worst bodies.
#[derive(Clone, Debug, Default)]
pub struct IdleTgt {
    pub idle: [f32; NIDLE],
    pub tgt: [f32; NTGT],
    /// (body name, class, seconds), the largest illegitimate idle and targeting entries
    pub worst: Vec<(String, String, f32)>,
}


/// Facing-jitter summary of a run (fidelity.rs `jit_tick`, `jit_sample`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Jitter {
    /// turn reversals of more than JIT_REV_DEG per body-hour, formed bodies holding or advancing
    pub rev_per_hr: f32,
    /// degrees turned per body-minute by the same bodies
    pub rot_per_min: f32,
    /// mean |facing difference| of adjacent formed bodies of one command standing in line (deg)
    pub line_disc: f32,
    /// share of those pairs differing by more than 10 deg
    pub line_bad: f32,
    /// eligible body-minutes
    pub body_min: f32,
}

/// A turn reversal counts once the body has swung back this far from its extreme facing.
pub const JIT_REV_DEG: f32 = 5.0;

impl FidLog {
    fn note(&mut self, key: (u16, u16), m: u32, mask: u16, t: f32, w: f32, dt: f32) {
        let v = self.pairs.entry(key).or_default();
        if let Some(last) = v.last_mut() {
            if last.t0 == t {
                last.mask |= mask;
                last.w += w;
                return;
            }
        }
        // All notes for the previous tick are now complete. Coalesce that
        // tick only if both the kind and struck face stayed the same.
        if v.len() >= 2 {
            let i = v.len() - 2;
            let tick = v[i + 1];
            let prev = &mut v[i];
            if prev.m == tick.m && prev.mask == tick.mask && prev.t1 + dt == tick.t0 {
                prev.t1 = tick.t0;
                prev.w += tick.w;
                v.pop();
            }
        }
        v.push(EngMin { m, mask, t0: t, t1: t, w });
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
        // Only i's facing was sampled. Keep j as the reference in the
        // example below, but count its facing only on its own observation.
        if let Some(j) = j.filter(|_| k != PHYS_FACING) {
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
        let mut notes: Vec<((u16, u16), u16, f32)> = Vec::new();
        for e in &self.els {
            // Perception cleared inactive bodies at the start of the tick.
            // A body removed during combat still made its observed contact.
            if e.contacts.is_empty() {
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
                let mut mask = 1u16;
                if asp == 1 {
                    mask |= if lo_is_i { 8 } else { 32 };
                } else if asp == 2 {
                    mask |= if lo_is_i { 16 } else { 64 };
                }
                // Qualify this pair's own face before merging the command's contacts.
                // A rout caused by this tick's encounter still counts on this tick.
                if !e.ph.fleeing0 && !o.ph.fleeing0 {
                    mask |= mask << 8;
                }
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
            self.fid.note(key, mi, mask, t, w, self.dt);
        }
        self.jit_tick();
        self.idle_tick();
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

    /// Is body i a formed body out of hand contact that is holding, firing or marching (the
    /// bodies whose facing should be steady unless they deliberately turn)? Not artillery, not
    /// an all-round formation, not charging, pursuing, evading or fleeing.
    fn jit_eligible(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.active()
            && e.fighting()
            && e.men > 0.0
            && e.kind != Kind::Artillery
            && self.reg.formations[e.form].formed_order()
            && !self.reg.formations[e.form].all_round
            && matches!(e.act, Act::Idle | Act::Moving | Act::Firing)
            && e.contacts.is_empty()
    }

    /// Every tick: the facing-jitter tracker. A body's turn direction reverses when it has
    /// swung JIT_REV_DEG back from the furthest facing reached in its last turn direction.
    fn jit_tick(&mut self) {
        let n = self.els.len();
        if self.fid.jit_st.len() != n {
            self.fid.jit_st = self.els.iter().map(|e| (e.facing, e.facing, 0, false)).collect();
        }
        let th = JIT_REV_DEG.to_radians();
        let wrap = |d: f32| {
            let mut d = d.rem_euclid(std::f32::consts::TAU);
            if d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            d
        };
        let (mut rev, mut rot, mut secs) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..n {
            let ok = self.jit_eligible(i);
            let f = self.els[i].facing;
            let st = &mut self.fid.jit_st[i];
            if ok && st.3 {
                let d = wrap(f - st.0);
                rot += d.abs().to_degrees() as f64;
                if d.abs() > 0.5 && crate::dbg_env("BSIM_DEBUG_JIT") == Some("big") {
                    let e = &self.els[i];
                    eprintln!("JITBIG t {:.0} {} act {:?} mode {:?} d {:.0} f {:.0} goal_f {:.0} v {:.1}", self.t, e.name, e.act, e.mode, d.to_degrees(), f.to_degrees(), e.goal_facing.to_degrees(), e.vel.len());
                }
                secs += self.dt as f64;
                // offset from the extreme, signed in the current turn direction
                let off = wrap(f - st.1);
                if st.2 == 0 {
                    if off.abs() >= th {
                        st.2 = if off > 0.0 { 1 } else { -1 };
                        st.1 = f;
                    }
                } else if off * st.2 as f32 > 0.0 {
                    st.1 = f;
                } else if off.abs() >= th {
                    rev += 1.0;
                    if crate::dbg_env("BSIM_DEBUG_JIT").is_some() {
                        let e = &self.els[i];
                        let cf = self.cmds[e.cmd].order.as_ref().map(|o| o.facing.to_degrees()).unwrap_or(f32::NAN);
                        eprintln!(
                            "JIT t {:.0} {} act {:?} mode {:?} f {:.0} goal_f {:.0} axis {:.0} cmd_f {:.0} v {:.1} ord {:?}",
                            self.t, e.name, e.act, e.mode, f.to_degrees(), e.goal_facing.to_degrees(), e.axis.to_degrees(), cf, e.vel.len(),
                            self.cmds[e.cmd].order.as_ref().map(|o| format!("{:?}", o.spec.kind)).unwrap_or_default()
                        );
                    }
                    st.2 = -st.2;
                    st.1 = f;
                }
            } else {
                st.1 = f;
                st.2 = 0;
            }
            st.0 = f;
            st.3 = ok;
        }
        self.fid.jit[0] += rev;
        self.fid.jit[1] += rot;
        self.fid.jit[2] += secs;
    }

    /// Once a minute: line discordance, the |facing difference| of adjacent eligible bodies of one
    /// command standing side by side (lateral gap under 40 m, fronts within 30 m of each other).
    fn jit_sample(&mut self) {
        let n = self.els.len();
        let ok: Vec<bool> = (0..n).map(|i| self.jit_eligible(i)).collect();
        let (mut sum, mut cnt, mut bad) = (0.0f64, 0.0f64, 0.0f64);
        let mut nb: Vec<u32> = Vec::new();
        for i in 0..n {
            if !ok[i] {
                continue;
            }
            let e = &self.els[i];
            nb.clear();
            self.grid.query_centers(e.pos, e.width + 300.0, |j| nb.push(j));
            for &j in &nb {
                let j = j as usize;
                if j <= i || !ok[j] {
                    continue;
                }
                let o = &self.els[j];
                if o.cmd != e.cmd || o.side != e.side {
                    continue;
                }
                let ob = Obb::new(e.pos, e.facing, e.width, e.depth.max(1.0));
                let (u, v) = ob.local(o.pos);
                if u.abs() > 0.5 * (e.width + o.width) + 40.0 || v.abs() > 30.0 + 0.5 * (e.depth + o.depth) {
                    continue;
                }
                let d = angdiff_deg(e.facing.to_degrees(), o.facing.to_degrees());
                // a body faced about or to a flank is not in the line
                if d > 75.0 {
                    continue;
                }
                sum += d as f64;
                cnt += 1.0;
                if d > 10.0 {
                    bad += 1.0;
                }
            }
        }
        self.fid.jit[3] += sum;
        self.fid.jit[4] += cnt;
        self.fid.jit[5] += bad;
    }

    /// Every tick: the idle and targeting counters (IDLE_CATS, TGT_CATS).
    fn idle_tick(&mut self) {
        use crate::world::Mode;
        let n = self.els.len();
        if self.fid.idle_s.len() != n {
            self.fid.idle_s = vec![[0.0; NIDLE]; n];
            self.fid.tgt_s = vec![[0.0; NTGT]; n];
        }
        if self.sides.iter().any(|s| s.broken) {
            return;
        }
        let dt = self.dt;
        // attackers per enemy body (pile test)
        let mut on: Vec<u16> = vec![0; n];
        let mut wid: Vec<f32> = vec![0.0; n];
        // (a support standing behind a friend that is before it toward the same foe is not
        // piling on: it is the next line, friend_before)
        let mut sup: Vec<bool> = vec![false; n];
        for (i, e) in self.els.iter().enumerate() {
            if e.fighting() && e.mode == Mode::Attack {
                if let Some(j) = e.eng_tgt {
                    if e.contacts.is_empty() && self.friend_before(i) {
                        sup[i] = true;
                        continue;
                    }
                    on[j as usize] += 1;
                    wid[j as usize] += e.width;
                }
            }
        }
        for i in 0..n {
            let e = &self.els[i];
            if !e.fighting() || e.men <= 0.0 {
                continue;
            }
            // ---- idle
            if matches!(e.mode, Mode::Hold | Mode::Attack | Mode::Move)
                && matches!(e.act, Act::Idle | Act::Moving)
                && e.contacts.is_empty()
                && e.target.is_none()
                && e.vel.len() < 0.2
                && e.nearest_enemy
                    .map(|(_, d)| d > self.max_range(i).max(20.0))
                    .unwrap_or(true)
            {
                let c = e.cmd;
                let k = if e.mode == Mode::Hold {
                    if self.cmds[c].order.is_none() {
                        2
                    } else if self.script_pending(c) {
                        1
                    } else {
                        0
                    }
                } else if e.sup_hold {
                    4
                } else if self.target_gone(c) {
                    5
                } else if self.friend_before(i) {
                    3
                } else if e.via.is_empty() && e.pos.dist(e.slot) < 20.0 {
                    6
                } else {
                    7
                };
                self.fid.idle_s[i][k] += dt;
                if k >= 4 && (self.t / dt).round() as i64 % (60.0 / dt).round().max(1.0) as i64 == 0
                {
                    if let Some(f) = crate::dbg_env("BSIM_DEBUG_IDLE") {
                        if f == "1" || f.split('|').any(|x| x == IDLE_CATS[k]) {
                            let nm = |j: Option<u32>| {
                                j.map(|j| {
                                    format!(
                                        "{}@{:.0}",
                                        self.els[j as usize].name,
                                        self.obbs[i].gap(&self.obbs[j as usize]).max(0.0)
                                    )
                                })
                                .unwrap_or("-".into())
                            };
                            eprintln!(
                                "IDLE t={:.0} {} [{}] {} mode={:?} act={:?} st={:?} eng={} near={} front={} goal_d={:.0} slot_d={:.0} via={} engage_r={:.0} sup_on={} style={:?}",
                                self.t, IDLE_CATS[k], self.cmds[c].id, e.name, e.mode, e.act, e.state, nm(e.eng_tgt), nm(e.nearest_enemy.map(|x| x.0)), nm(e.front_enemy.map(|x| x.0)),
                                e.pos.dist(e.goal), e.pos.dist(e.slot), e.via.len(), e.engage_r, if e.sup_hold { let o = &self.els[e.sup_on as usize]; format!("{}[{}]/{:?}/{:?}/v{:.1}/sh{}", o.name, self.cmds[o.cmd].id, o.mode, o.act, o.vel.len(), o.sup_hold) } else { "-".into() }, e.style
                            );
                        }
                    }
                }
            }
            // ---- targeting
            if e.mode != Mode::Attack {
                continue;
            }
            let Some(t) = e.eng_tgt.map(|t| t as usize) else {
                continue;
            };
            let o = &self.els[t];
            let in_contact = e.contacts.iter().any(|c| c.0 as usize == t);
            let dt_t = self.obbs[i].gap(&self.obbs[t]).max(0.0);
            let mut f = [false; NTGT];
            if e.threat_flank > 0 && !in_contact && !e.threat_by.iter().any(|b| b.0 as usize == t) {
                f[0] = true;
            }
            if let Some((nj, nd)) = e.nearest_enemy {
                let nj = nj as usize;
                if nj != t
                    && !in_contact
                    && self.els[nj].fighting()
                    && dt_t > 100.0
                    && nd * 1.5 < dt_t
                {
                    f[1] = true;
                }
            }
            if !o.fighting() && !in_contact {
                f[2] = true;
            }
            // more of its side closing with the foe than its front and flanks have room for
            let room = o.width + 2.0 * o.depth + 40.0;
            if on[t] >= 3 && wid[t] > room && o.fighting() && !sup[i] {
                // another fighting enemy body near the foe with nobody closing with it
                let tp = o.pos;
                let free = self.els.iter().enumerate().any(|(k, x)| {
                    k != t
                        && x.side == o.side
                        && x.fighting()
                        && x.men > 0.0
                        && on[k] == 0
                        && x.contacts.is_empty()
                        && x.pos.dist(tp) < 300.0
                });
                f[3] = free;
            }
            if matches!(e.kind, Kind::Cavalry | Kind::Chariot)
                && self.reg.formations[o.form].cav_resist >= crate::combat::HEDGE_RESIST
                && o.state == crate::world::MState::Steady
            {
                // in front of the hedge: our centre within its frontal arc (local y ahead of it)
                let ob = Obb::new(o.pos, o.facing, o.width, o.depth.max(1.0));
                let (u, v) = ob.local(e.pos);
                if v > 0.0 && u.abs() < 0.5 * o.width + 0.5 * v {
                    f[4] = true;
                }
            }
            for k in 0..NTGT {
                if f[k] {
                    self.fid.tgt_s[i][k] += dt;
                }
            }
        }
    }

    /// A fighting friend within 150 m before body `i`, toward the enemy it would close with (else
    /// its nearest enemy, else its front), across its frontage and nearer than that enemy.
    fn friend_before(&self, i: usize) -> bool {
        let e = &self.els[i];
        let foe = e
            .eng_tgt
            .or(e.nearest_enemy.map(|x| x.0))
            .map(|j| self.els[j as usize].pos);
        let fwd = foe
            .map(|p| (p - e.pos).norm())
            .unwrap_or(V2::from_bearing(e.facing));
        let lim = foe.map(|p| p.dist(e.pos)).unwrap_or(f32::MAX);
        let right = fwd.perp();
        let mut found = false;
        self.grid.query(e.pos, 150.0 + e.width, |k| {
            let k = k as usize;
            let o = &self.els[k];
            if found || k == i || o.side != e.side || !o.fighting() || o.men <= 0.0 {
                return;
            }
            let rel = o.pos - e.pos;
            let along = rel.dot(fwd);
            if along > 0.0
                && along < lim
                && rel.dot(right).abs() < 0.5 * (e.width + o.width)
                && self.obbs[i].gap(&self.obbs[k]) < 150.0
            {
                found = true;
            }
        });
        found
    }

    /// Does a scripted order still to come name command `c` or one of its superiors?
    fn script_pending(&self, c: usize) -> bool {
        let mut ids: Vec<&str> = Vec::new();
        let mut k = Some(c);
        while let Some(x) = k {
            ids.push(self.cmds[x].id.as_str());
            k = self.cmds[x].parent;
        }
        self.script
            .iter()
            .any(|s| !s.fired && ids.contains(&s.entry.to.as_str()))
    }

    /// Is the enemy command named by `c`'s order beaten off or out of the fight?
    fn target_gone(&self, c: usize) -> bool {
        let Some(o) = self.cmds[c].order.as_ref() else {
            return false;
        };
        let Some(crate::scenario::Target::Named(name)) = o.spec.target.as_ref() else {
            return false;
        };
        if self.foe_beaten_off(c) {
            return true;
        }
        let Some(&tc) = self.cmd_ix.get(name) else {
            return false;
        };
        !self.cmds[tc]
            .all_elements
            .iter()
            .any(|&k| self.els[k].fighting())
    }

    /// The run's idle and targeting summary.
    pub fn idle_tgt(&self) -> IdleTgt {
        let mut r = IdleTgt::default();
        let mut worst: Vec<(String, String, f32)> = Vec::new();
        for (i, row) in self.fid.idle_s.iter().enumerate() {
            let mut row = *row;
            // a reserve whose order never came
            if row[1] > 0.0 && self.script_pending(self.els[i].cmd) {
                row[8] += row[1];
                row[1] = 0.0;
            }
            for k in 0..NIDLE {
                r.idle[k] += row[k];
                if k >= 4 && row[k] >= 60.0 {
                    worst.push((self.els[i].name.clone(), IDLE_CATS[k].to_string(), row[k]));
                }
            }
        }
        for (i, row) in self.fid.tgt_s.iter().enumerate() {
            for k in 0..NTGT {
                r.tgt[k] += row[k];
                if row[k] >= 30.0 {
                    worst.push((self.els[i].name.clone(), TGT_CATS[k].to_string(), row[k]));
                }
            }
        }
        worst.sort_by(|a, b| b.2.total_cmp(&a.2));
        worst.truncate(12);
        r.worst = worst;
        r
    }

    /// The run's facing-jitter summary.
    pub fn jitter(&self) -> Jitter {
        let j = &self.fid.jit;
        let bm = (j[2] / 60.0).max(1e-9);
        Jitter {
            rev_per_hr: (j[0] / bm * 60.0) as f32,
            rot_per_min: (j[1] / bm) as f32,
            line_disc: if j[4] > 0.0 { (j[3] / j[4]) as f32 } else { 0.0 },
            line_bad: if j[4] > 0.0 { (j[5] / j[4]) as f32 } else { 0.0 },
            body_min: (j[2] / 60.0) as f32,
        }
    }

    /// Once a minute: the physical-plausibility sample (mirrors scripts/analysis/realism_audit.py).
    pub fn fid_sample(&mut self) {
        self.jit_sample();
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
                        den[PHYS_FACING] += 1.0;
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
                            hits.push((PHYS_FACING, i, Some(j)));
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
        // (audit) skirmishers caught hand to hand by formed close-order foot
        let mut sk: Vec<(u32, u32)> = Vec::new();
        let mut own = 0.0f64;
        for i in 0..n {
            let e = &self.els[i];
            if !e.active() || e.men <= 0.0 || e.state.fleeing() || e.kind != Kind::Infantry {
                continue;
            }
            let loose = !self.reg.formations[e.form].formed_order() || self.reg.unit_types[e.ut].skirmisher;
            if !loose {
                continue;
            }
            let me = e.obb();
            let mut on_friend = false;
            self.grid.query(e.pos, 0.5 * (e.width + e.depth) + 150.0, |j| {
                let j = j as usize;
                let o = &self.els[j];
                if !on_friend && j != i && o.side == e.side && formed[j] && !self.reg.unit_types[o.ut].skirmisher && me.gap(&o.obb()) < -0.25 {
                    on_friend = true;
                }
            });
            if on_friend {
                own += 1.0;
            }
            if e.contacts.is_empty() {
                continue;
            }
            if let Some(c) = e.contacts.iter().find(|c| {
                let o = &self.els[c.0 as usize];
                o.side != e.side && o.kind == Kind::Infantry && formed[c.0 as usize] && !self.reg.unit_types[o.ut].skirmisher
            }) {
                sk.push((i as u32, c.0));
            }
        }
        self.fid.skirm_melee += sk.len() as f64;
        self.fid.skirm_own += own;
        for (i, j) in sk {
            if self.fid.skirm_melee_ex.len() < 5 {
                let t = self.t;
                self.fid.skirm_melee_ex.push((t, i, j));
            }
        }
        for k in 0..NPHYS {
            self.fid.phys_den[k] += den[k];
        }
        self.lap_sample(&formed, &occ);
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

    /// The lap/overlap diagnostics (FidLog::lap), once a minute.
    fn lap_sample(&mut self, formed: &[bool], occ: &[bool]) {
        let n = self.els.len();
        let mut nb: Vec<u32> = Vec::new();
        let (mut ca, mut cb): (Vec<Obb>, Vec<Obb>) = (vec![], vec![]);
        let mut add = [0.0f64; 3];
        for i in 0..n {
            let e = &self.els[i];
            if !e.active() || e.men <= 0.0 || !occ[i] {
                continue;
            }
            let r = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
            nb.clear();
            self.grid.query(e.pos, r + 30.0, |j| nb.push(j));
            let eo = Obb::new(e.pos, e.facing, e.width, e.depth.max(1.0));
            for &j in &nb {
                let j = j as usize;
                let o = &self.els[j];
                if j <= i || !occ[j] || o.side == e.side || !o.active() || o.men <= 0.0 {
                    continue;
                }
                let oo = Obb::new(o.pos, o.facing, o.width, o.depth.max(1.0));
                if eo.gap(&oo) >= 0.0 {
                    continue;
                }
                // cells where the cells are the body, else boxes
                if self.lat_body(i) { self.cell_obbs(i, &mut ca) } else { ca.clear(); ca.push(eo) }
                if self.lat_body(j) { self.cell_obbs(j, &mut cb) } else { cb.clear(); cb.push(oo) }
                let mut ar = 0.0f64;
                for a in &ca {
                    for b in &cb {
                        if a.gap(b) < 0.0 {
                            ar += a.overlap_area(b) as f64 * 60.0;
                        }
                    }
                }
                add[0] += ar;
                if ar > 0.0 && crate::dbg_env("BSIM_DEBUG_LAP").is_some() {
                    eprintln!("ovl t={:.0} {:.0} {} [{:?} {:?} lat {} formed {} n {}] / {} [{:?} {:?} lat {} formed {} n {}]", self.t, ar / 60.0, e.name, e.kind, e.act, self.lat_body(i), formed[i], ca.len(), o.name, o.kind, o.act, self.lat_body(j), formed[j], cb.len());
                }
            }
            // flank lap: i the narrower body in hand contact
            let in_contact = matches!(e.act, Act::Melee | Act::Lull) || !e.contacts.is_empty();
            if !formed[i] || !in_contact {
                continue;
            }
            for &j in &nb {
                let j = j as usize;
                let o = &self.els[j];
                if o.side == e.side || !formed[j] || o.width <= e.width + 3.0 || eo.gap(&o.obb()) > 5.0 {
                    continue;
                }
                let f = eo.fwd;
                if f.dot(o.obb().fwd) > -0.7 || eo.local(o.pos).1 <= 0.0 {
                    continue;
                }
                let (uo, _) = eo.local(o.pos);
                let rt = eo.right;
                // o's front along i's line (o's right axis is i's left)
                let (lo, hi) = (uo - 0.5 * o.width * rt.dot(o.obb().right).abs(), uo + 0.5 * o.width * rt.dot(o.obb().right).abs());
                let hw = 0.5 * e.width;
                for (s, over) in [(-1.0f32, -hw - lo), (1.0, hi - hw)] {
                    if over < 3.0 {
                        continue;
                    }
                    // free ground beside the flank: the strip the lapping files would stand on (as
                    // deep out from the flank as the lapping body is, along the flank's length),
                    // passable and with no friend of i on it
                    let wide = o.depth.max(1.0).min(over);
                    let long = e.depth.max(1.0);
                    let mounted = o.kind == Kind::Cavalry;
                    let (nu, nv) = ((wide / 2.5).ceil() as usize + 1, (long / 2.5).ceil() as usize + 1);
                    let mut free = true;
                    'strip: for a in 0..nu {
                        for b in 0..nv {
                            let p = e.pos + rt * (s * (hw + 0.5 + wide * a as f32 / (nu - 1) as f32)) + f * (0.5 * long - long * b as f32 / (nv - 1) as f32);
                            if !self.terrain.in_bounds(p) || self.terrain.move_cost(p, o.kind, false, mounted, self.env.wet) >= 99.0 {
                                free = false;
                                break 'strip;
                            }
                            let mut friend = false;
                            self.grid.query_centers(p, 200.0, |k| {
                                let g = &self.els[k as usize];
                                if k as usize != i && g.side == e.side && g.active() && g.men > 0.0 && g.obb().contains(p) {
                                    friend = true;
                                }
                            });
                            if friend {
                                free = false;
                                break 'strip;
                            }
                        }
                    }
                    if !free {
                        continue;
                    }
                    add[2] += 1.0;
                    // a hostile body on the flank behind the front rank
                    let hd = 0.5 * e.depth.max(1.0);
                    let fb = Obb::new(e.pos + rt * (s * (hw + 0.75)) - f * 0.5, e.facing, 1.5, (2.0 * hd - 1.0).max(0.5));
                    let mut eng = false;
                    for &k in &nb {
                        let h = &self.els[k as usize];
                        if h.side != e.side && h.active() && h.men > 0.0 && occ[k as usize] {
                            let hit = if self.lat_body(k as usize) {
                                self.cell_obbs(k as usize, &mut cb);
                                cb.iter().any(|c| c.gap(&fb) < 0.0)
                            } else {
                                h.obb().gap(&fb) < 0.0
                            };
                            if hit {
                                eng = true;
                                break;
                            }
                        }
                    }
                    if eng {
                        add[1] += 1.0;
                    }
                    if crate::dbg_env("BSIM_DEBUG_LAP").is_some() {
                        eprintln!("lapm t={:.0} {} side {} over {:.1} by {} (w {:.0} f {:.0} vs {:.0}) eng {} wheel {:?} wrap_men {:.0}", self.t, e.name, s, over, o.name, o.width, o.facing.to_degrees(), e.facing.to_degrees(), eng, o.lap_wheel, e.wrap_men);
                    }
                }
            }
        }
        for k in 0..3 {
            self.fid.lap[k] += add[k];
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

    /// A command can meet an enemy before a forbidden window, stay in melee
    /// or meet another enemy later. Include every subordinate and either side
    /// of a logged pair, and ignore missile-only ticks.
    pub(crate) fn first_melee_in_window(&self, command: &str, from: f32, to: f32) -> Option<f32> {
        let group = self.leaf_mask(&Cmds::One(command.into()));
        self.fid.pairs.iter()
            .filter(|&(&(lo, hi), _)| group[lo as usize] || group[hi as usize])
            .flat_map(|(_, runs)| runs)
            .filter(|run| run.mask & 1 != 0)
            .filter_map(|run| {
                let tick = run.tick_from(from, self.dt);
                (tick <= run.t1.max(run.t0).min(to)).then_some(tick)
            })
            .min_by(f32::total_cmp)
    }

    /// Per history minute, did the groups meet and when was the first matching tick?
    pub fn engagement_series(&self, a: &Cmds, b: &Cmds, mode: Option<&str>, on: Option<&str>) -> (Vec<bool>, Vec<f32>) {
        let mut first = vec![f32::MAX; self.hist.t.len().max(1)];
        self.visit_contacts(a, b, mode, on, |contact| {
            if let Some(t) = first.get_mut(contact.m as usize) {
                *t = t.min(contact.t0);
            }
        });
        (first.iter().map(|&t| t < f32::MAX).collect(), first)
    }

    fn visit_contacts(&self, a: &Cmds, b: &Cmds, mode: Option<&str>, on: Option<&str>, mut visit: impl FnMut(&EngMin)) {
        let (ma, mb) = (self.leaf_mask(a), self.leaf_mask(b));
        for (&(lo, hi), mins) in &self.fid.pairs {
            let (lo, hi) = (lo as usize, hi as usize);
            let a_lo = ma[lo] && mb[hi];
            let a_hi = ma[hi] && mb[lo];
            if !a_lo && !a_hi {
                continue;
            }
            // the faces of b: hi when a is lo
            let (fl, rr) = if a_lo { (32u16, 64u16) } else { (8u16, 16u16) };
            for em in mins {
                let mask = if mode == Some("non_fleeing_melee") { em.mask >> 8 } else { em.mask };
                let melee = mask & 1 != 0;
                let fire = mask & 6 != 0;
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
                        ok = mask & bits != 0;
                    }
                }
                if ok {
                    visit(em);
                }
            }
        }
    }

    /// Intersect actual contact ticks. Each reference supplies the opposing
    /// groups, mode and struck face. Its timing estimate and any allowance
    /// for lulls apply only to the individual engagement check.
    pub(crate) fn simultaneous_contacts(&self, contacts: &[String], before_break: &str) -> (bool, f32, String) {
        let Some(side) = self.sides.iter().find(|s| s.id == before_break) else {
            return (false, -1.0, format!("unknown side '{before_break}'"));
        };
        let cutoff = side.broken_t.unwrap_or(f32::INFINITY);
        let mut common = BTreeSet::new();
        for (i, id) in contacts.iter().enumerate() {
            let test = self.checkpoints.iter().find(|c| &c.id == id).map(|c| &c.test);
            let Some(CheckTest::Engagement { a, b, mode, on, .. }) = test else {
                return (false, -1.0, format!("missing engagement '{id}'"));
            };
            let mut matching = BTreeSet::new();
            self.visit_contacts(a, b, mode.as_deref(), on.as_deref(), |run| {
                // Replay the same additions as World::step. Nonnegative tick
                // times sort by their bits, even with a fractional dt. Several
                // subordinate pairs can witness the same tick only once.
                let mut t = run.t0;
                let end = run.t1.max(t).min(self.duration);
                while t <= end && t < cutoff {
                    if i == 0 || common.contains(&t.to_bits()) {
                        matching.insert(t.to_bits());
                    }
                    if t + self.dt <= t { break; }
                    t += self.dt;
                }
            });
            common = matching;
            if common.is_empty() { break; }
        }
        let span = side.broken_t.map_or_else(|| "through battle end".into(),
            |t| format!("before {before_break} broke at {}", self.precise_clock(t)));
        let Some(&bits) = common.first() else {
            return (false, -1.0, format!("0 s of simultaneous contact {span}"));
        };
        let first = f32::from_bits(bits);
        let seconds = common.len() as f32 * self.dt;
        (true, first, format!("{seconds} s of simultaneous contact {span} (first at {})", self.precise_clock(first)))
    }

    /// Score an engagement keyframe: (pass, z, what was measured).
    #[allow(clippy::too_many_arguments)]
    pub fn engagement_check(&self, a: &Cmds, b: &Cmds, state: EngState, from: &Option<String>, to: &Option<String>, at: &Option<String>, sd: f32, mode: &Option<String>, on: &Option<String>) -> (bool, f32, String) {
        self.engagement_observation(a, b, state, from, to, at, sd, mode, on).0
    }

    /// Keep the tick with its score. Absolute timing errors alone lose the order
    /// of two events occurring on opposite sides of the expected clock.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn engagement_observation(&self, a: &Cmds, b: &Cmds, state: EngState, from: &Option<String>, to: &Option<String>, at: &Option<String>, sd: f32, mode: &Option<String>, on: &Option<String>) -> ((bool, f32, String), Option<f32>) {
        let n = self.hist.t.len();
        if n == 0 {
            return ((false, 4.0, "no history".into()), None);
        }
        let tp = |s: &Option<String>, d: f32| s.as_ref().map(|x| self.parse_t(x)).unwrap_or(d);
        let (fa, fb) = (tp(from, 0.0), tp(to, self.duration));
        // Keep actual tick times. Contact early in a minute must not borrow
        // the face, duration or type of a second encounter later that minute.
        let mut first_any: Option<f32> = None;
        let mut latest = vec![f32::NEG_INFINITY; n];
        let mut distance = f32::INFINITY;
        self.visit_contacts(a, b, mode.as_deref(), on.as_deref(), |em| {
            let last = em.t1.max(em.t0);
            let start = em.tick_from(fa, self.dt);
            if start <= last.min(fb) {
                first_any = Some(first_any.map_or(start, |t| t.min(start)));
                distance = 0.0;
            } else if start > last {
                distance = distance.min(fa - last);
            } else {
                // A window can fall strictly between two ticks of a compressed run.
                distance = distance.min(start - fb);
                if start > em.t0 {
                    distance = distance.min(fa - (start - self.dt));
                }
            }
            if em.t0 > fb { return; }
            let end = if last > fb {
                em.t0 + ((fb - em.t0) / self.dt).floor() * self.dt
            } else {
                last
            };
            if let Some(t) = latest.get_mut(em.m as usize) {
                *t = t.max(end);
            }
        });
        let clock = |t| self.precise_clock(t);
        let fc = first_any.map(clock).unwrap_or_else(|| "never".into());
        let span = format!("{}-{}", clock(fa), clock(fb));
        let score = match state {
            EngState::Engaged | EngState::NotEngaged => {
                // Count each observed minute once. Partial samples contribute
                // their actual overlap, including the last fraction of a run.
                let mut contact_s = 0.0;
                let mut last = f32::NEG_INFINITY;
                for (m, times) in self.hist.t.windows(2).enumerate() {
                    let start = times[0].max(fa);
                    let end = times[1].min(fb);
                    last = last.max(latest[m + 1]);
                    if end <= start { continue; }
                    // A tick exactly at the opening boundary was logged at
                    // the end of the preceding interval. Include that edge once.
                    if latest[m + 1] >= start || (start == fa && first_any == Some(fa)) {
                        contact_s += end - start;
                    } else if state == EngState::Engaged {
                        // A lull can continue a fight for at most 180 seconds.
                        contact_s += (end.min(last + 180.0) - start).max(0.0);
                    }
                }
                let mut length = (fb - fa).max(0.0);
                if length == 0.0 {
                    length = self.dt;
                    if first_any.is_some() || (state == EngState::Engaged && last + 180.0 >= fa) {
                        contact_s = length;
                    }
                }
                let k = contact_s / 60.0;
                if state == EngState::NotEngaged {
                    // The absence claim is the exact complement of ContactInWindow.
                    // Keep the duration penalty for partial credit: a brief clash
                    // and a long fight both refute absence, by different amounts.
                    let z = k / sd;
                    return ((first_any.is_none(), z, format!("in contact {k:.2} min of {span} (first at {fc})")), first_any);
                }
                let z = if !distance.is_finite() {
                    4.0 // no encounter, per the scenario contract
                } else {
                    let gap = if contact_s > 0.0 { 0.0 } else { distance };
                    ((length - contact_s).max(0.0) + gap) / (60.0 * sd)
                };
                (z <= 1.0, z, format!("engaged {k:.2}/{:.2} min of {span} (first in window {fc})", length / 60.0))
            }
            EngState::ContactInWindow => {
                // Narrative evidence can support participation during a phase
                // without dating the first encounter or requiring sustained contact.
                let z = if distance.is_finite() { distance / (60.0 * sd) } else { 4.0 };
                (first_any.is_some(), z, format!("contact in {span}: {fc}"))
            }
            EngState::FirstContact => {
                let ta = tp(at, fa);
                let (miss, s) = match first_any {
                    Some(t1) => ((t1 - ta).abs() / 60.0, format!("first contact {} (expected {})", clock(t1), clock(ta))),
                    None => (((self.duration - ta) / 60.0).max(3.0 * sd), format!("no contact in {} (expected {})", span, clock(ta))),
                };
                let z = miss / sd;
                (z <= 1.0, z, s)
            }
        };
        (score, first_any)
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
                (v == 0.0, (1.0 + v).dlog2(), v, m, vec![("count".to_string(), v)])
            } else {
                let tol = if k == 5 { 0.10 } else { 0.05 };
                let share = if f.phys_den[k] > 0.0 { (f.phys[k] / f.phys_den[k]) as f32 } else { 0.0 };
                let z = share / tol;
                (z <= 1.0, 0.5 * z * z / std::f32::consts::LN_2, z, format!("{:.1}% of {:.0} (tolerance {:.0}%)", 100.0 * share, f.phys_den[k], 100.0 * tol), vec![("share".to_string(), z)])
            };
            out.push(CheckResult {
                id: format!("phys_{}", PHYS_NAMES[k]),
                desc: PHYS_DESC[k].into(),
                grade: if k < PHYS_HARD { "A".into() } else { "B".into() },
                aspect: "physical".into(),
                pass,
                value,
                event_s: None,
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

/// Results from different historical scoring rules require separate baselines.
pub const SCORING_VERSION: &str = "historical-v3.6";

impl CheckResult {
    /// Credit in [0, 1]. At error 150 the result already rounds to zero in f32.
    pub fn closeness(&self) -> f32 {
        if self.err >= 150.0 { 0.0 } else { (-self.err).dexp2() }
    }
}

/// Apply this ceiling to each run before averaging scores. A missing
/// observation cannot establish the defining outcome.
pub fn outcome_ceiling(grading: &Grading, checks: &[CheckResult]) -> f32 {
    grading.outcome_checks.iter().map(|id| {
        checks.iter().find(|check| &check.id == id).map_or(0.0, |check| 100.0 * check.closeness())
    }).fold(100.0, f32::min)
}

/// Allocate 100 fidelity points in checkpoint order. Evidence is counted once
/// per checkpoint, independent of the number of runs or their outcomes.
/// An aspect gets its evidence-scaled weight, shared in proportion to grades.
/// With no weighted evidence each checkpoint receives zero points.
pub fn checkpoint_weight_points(grading: &Grading, checks: &[CheckResult]) -> Vec<f32> {
    use crate::scenario::grade_weight;
    let mut evidence = std::collections::BTreeMap::<&str, f32>::new();
    for check in checks {
        *evidence.entry(&check.aspect).or_default() += grade_weight(&check.grade);
    }
    let weight = |aspect: &str| {
        let w = grading.effective_weight(aspect, evidence[aspect]);
        if w.is_finite() && w > 0.0 { f64::from(w) } else { 0.0 }
    };
    let total: f64 = evidence.keys().map(|aspect| weight(aspect)).sum();
    if total <= 0.0 {
        return vec![0.0; checks.len()];
    }
    checks.iter().map(|check| {
        let aspect = check.aspect.as_str();
        let share = f64::from(grade_weight(&check.grade)) / f64::from(evidence[aspect]);
        (100.0 * weight(aspect) / total * share) as f32
    }).collect()
}

/// Sum points using either a single run's closenesses or their means across runs.
pub fn weighted_fidelity(points: &[f32], closeness: impl ExactSizeIterator<Item = f32>) -> f32 {
    assert_eq!(points.len(), closeness.len());
    points.iter().zip(closeness).map(|(&p, c)| f64::from(p) * f64::from(c)).sum::<f64>() as f32
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    #[test]
    fn facing_belongs_to_the_observed_body_but_overlap_belongs_to_both() {
        // Both bodies face north. Only the northern one has its back to
        // its opponent. At Gaugamela the opponent used to get a flag too.
        let mut w = World::from_json(r#"{
            "name":"Facing attribution", "libraries":["napoleonic"], "era":"napoleonic",
            "start":"08:00", "duration_h":1, "dt":2, "map":{"width":1000,"height":1000,"cell":20},
            "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
            "oob":[
                {"id":"north","name":"North","side":"a","units":[
                    {"type":"highlander","formation":"awi_line","men":100,"at":[500,400],"facing":0}]},
                {"id":"south","name":"South","side":"b","units":[
                    {"type":"continental","formation":"awi_line","men":100,"at":[500,600],"facing":0}]}
            ]
        }"#).unwrap();
        w.rebuild_grid();
        w.fid_sample();
        let (north, south) = (w.cmd_ix["north"], w.cmd_ix["south"]);
        let (n, nd) = w.phys_for_cmd(north);
        let (s, sd) = w.phys_for_cmd(south);
        assert_eq!((n[PHYS_FACING], nd[0]), (1, 1));
        assert_eq!((s[PHYS_FACING], sd[0]), (0, 1));
        assert_eq!((w.fid.phys[PHYS_FACING], w.fid.phys_den[PHYS_FACING]), (1.0, 2.0));
        assert_eq!(w.physical_checks()[PHYS_FACING].value, 5.0);
        assert!(w.fid.phys_ex.contains(&(w.t, PHYS_FACING as u8, 0, 1)));

        // One enemy overlap counts once for the battle and once for each command.
        let overlap = PHYS_NAMES.iter().position(|&name| name == "enemy_in").unwrap();
        w.phys_hit(overlap, 0, Some(1));
        assert_eq!(w.fid.phys[overlap], 1.0);
        assert_eq!(w.phys_for_cmd(north).0[overlap], 1);
        assert_eq!(w.phys_for_cmd(south).0[overlap], 1);
    }
}

#[cfg(test)]
mod scoring_tests {
    use super::*;

    fn check(aspect: &str, grade: &str, err: f32) -> CheckResult {
        CheckResult {
            id: format!("{aspect}_{grade}"), desc: String::new(), grade: grade.into(), aspect: aspect.into(),
            pass: err == 0.0, value: 0.0, event_s: None, err, measured: String::new(), z: vec![], cmds: vec![],
        }
    }

    #[test]
    fn grades_split_the_aspect_and_a_lone_a_gets_half_the_set_weight() {
        let grading = Grading { objective: 3.0, ..Default::default() };
        let checks = [
            check("event", "A", 0.0), check("event", "B", 1.0), check("event", "C", 2.0),
            check("objective", "A", 150.0), check("setup", "A", 0.0),
        ];
        // Events have six evidence points and receive 40% of the score.
        // The lone objective has three, so its effective weight is 1.5.
        let points = checkpoint_weight_points(&grading, &checks);
        assert_eq!(points, [20.0, 40.0 / 3.0, 20.0 / 3.0, 60.0, 0.0]);
        assert_eq!(checks[3].closeness(), 0.0);
        let score = weighted_fidelity(&points, checks.iter().map(CheckResult::closeness));
        assert!((score - 85.0 / 3.0).abs() < 1e-5);
        assert_eq!(weighted_fidelity(&points, checks.iter().map(|_| 1.0)), 100.0);
    }

    #[test]
    fn excess_evidence_does_not_increase_an_aspects_share() {
        let grading = Grading { disposition: 2.0, physical: 1.0, ..Default::default() };
        let checks = [
            check("disposition", "A", 0.0), check("disposition", "A", 1.0), check("disposition", "A", 2.0),
            check("physical", "A", 0.0), check("physical", "A", 0.0),
        ];
        let points = checkpoint_weight_points(&grading, &checks);
        assert!((points[..3].iter().sum::<f32>() - 200.0 / 3.0).abs() < 1e-5);
        assert!((points[3..].iter().sum::<f32>() - 100.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn no_scored_evidence_has_no_points() {
        let grading = Grading { event: 0.0, ..Default::default() };
        assert!(checkpoint_weight_points(&grading, &[]).is_empty());
        let checks = [check("event", "A", 0.0), check("setup", "B", 0.0)];
        assert_eq!(checkpoint_weight_points(&grading, &checks), [0.0, 0.0]);
    }
}
