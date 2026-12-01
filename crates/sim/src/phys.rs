//! Physical plausibility: one displacement path and an invariant checker.
//!
//! Every change of a body's position after it is on the field goes through `World::displace`. It
//! caps the body's net displacement over a tick at its speed this tick (`speed_cap`: the gait it may
//! use in its present state, its formation's pace, fatigue and the ground) and stops it at contact
//! with a formed body instead of entering it. Each call carries a `Cause`, so that the invariant
//! checker (`check_invariants`, enabled by setting `World::inv`) can say where a violation came from.
//!
//! The only position changes that are not displacements are the documented exceptions:
//! - a body coming onto the field (arrival from off the map, or a pursuer riding back on after
//!   following fugitives off it): it was not on the map before;
//! - a body leaving the map (fugitives, a march off the field): it is no longer on it;
//! - the layout of a command before it arrives (bodies not yet present).

use crate::data::Kind;
use crate::fmath::DetMath;
use crate::geom::{Obb, V2};
use crate::world::{Act, Mode, World};
use std::collections::{BTreeMap, HashSet};

/// Why a body moved. Bit flags, so one tick can carry several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Cause {
    /// the march step of the movement phase
    March = 1,
    /// formed friends standing on each other's ground step apart (movement.rs give_way)
    GiveWay = 2,
    /// the old gentle separation push (movement.rs separate)
    Separate = 4,
    /// a loose body wheeling about one end (movement.rs loose_turn)
    Pivot = 8,
    /// ground given in a push of the melee (combat.rs)
    Push = 16,
    /// the step back after a lost bout (combat.rs)
    Bout = 32,
    /// both sides drawing apart in a lull (combat.rs)
    Lull = 64,
    /// cavalry recoiling from formed foot (combat.rs)
    Recoil = 128,
    /// a fugitive stopping clear of a formed friend's ground (movement.rs)
    Clear = 256,
    /// a body changing formation edging away from a body its new footprint would enter
    Reshape = 512,
}

pub const CAUSES: [(u32, &str); 10] = [(1, "march"), (2, "give_way"), (4, "separate"), (8, "pivot"), (16, "push"), (32, "bout"), (64, "lull"), (128, "recoil"), (256, "clear"), (512, "reshape_step")];

fn cause_names(bits: u32) -> String {
    if bits == 0 {
        return "untracked".into();
    }
    CAUSES.iter().filter(|(b, _)| bits & b != 0).map(|(_, n)| *n).collect::<Vec<_>>().join("+")
}

/// Per-element state for the tick, reset at its start.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhysTick {
    /// position at the start of the tick
    pub p0: V2,
    /// speed cap for the tick (m/s); < 0 until first computed
    pub cap: f32,
    /// Cause bits of the displacements made this tick
    pub causes: u32,
    pub present0: bool,
    pub formed0: bool,
    pub fleeing0: bool,
    pub w0: f32,
    pub d0: f32,
    pub f0: f32,
}

/// Per-element state that lasts across ticks.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhysState {
    /// a formation change under way: footprint at its start, footprint it is changing to, its time
    /// and how long it has waited for room
    pub fw0: f32,
    pub fd0: f32,
    pub fwt: f32,
    pub fdt: f32,
    pub ft: f32,
    pub fwait: f32,
    /// the rest of a one-off step (a bout's step back, a lull, a recoil) that the body could not
    /// make within one tick at its pace: it makes it over the next ticks (`displace_defer`)
    pub pending: V2,
    pub pending_cause: u32,
    /// (give_way) the body stood on a friend's ground at its last check: checked every tick until clear
    pub gw_hot: bool,
}

/// Counts kept by the invariant checker over a run.
#[derive(Clone, Debug, Default)]
pub struct InvLog {
    pub ticks: u64,
    /// element-ticks checked for displacement
    pub disp_n: u64,
    /// element-ticks whose net displacement exceeded cap x dt, by cause
    pub disp_viol: BTreeMap<String, u64>,
    pub disp_worst: f32,
    pub disp_worst_at: String,
    /// element-ticks whose speed cap exceeded the absolute bound of its kind (the fastest gait on
    /// the fastest ground)
    pub cap_viol: u64,
    /// leader-ticks moved faster than a galloping horse, or snapped
    pub leader_viol: u64,
    pub leader_worst: String,
    /// formed friendly pairs overlapping, pair-ticks (full footprints, deeper than 0.1 m)
    pub friend_ovl: u64,
    /// the same with footprints shrunk to 0.9 (the realism audit's measure)
    pub friend_ovl90: u64,
    /// new overlapping friendly pairs by cause
    pub friend_onset: BTreeMap<String, u64>,
    /// formed enemy pairs overlapping outside melee, pair-ticks (0.9 shrink, as the audit)
    pub enemy_in: u64,
    pub enemy_onset: BTreeMap<String, u64>,
    /// documented exceptions, by kind (counted, not violations)
    pub exempt: BTreeMap<String, u64>,
    /// pair-ticks of overlap that existed at t = 0 (scenario layout) and never separated
    pub initial_ovl: u64,
    pub examples: Vec<String>,
    /// friendly pairs: pair-ticks overlapping and how they stood the last time (diagnostics)
    pub pair_ticks: std::collections::HashMap<(u32, u32), (u64, String)>,
    prev_friend: HashSet<(u32, u32)>,
    prev_relief: HashSet<(u32, u32)>,
    /// what made each overlapping friendly pair overlap
    pair_cause: std::collections::HashMap<(u32, u32), String>,
    prev_enemy: HashSet<(u32, u32)>,
    leader_prev: Vec<Option<V2>>,
}

impl InvLog {
    pub fn violations(&self) -> u64 {
        self.disp_viol.values().sum::<u64>() + self.cap_viol + self.leader_viol + self.friend_ovl + self.enemy_in
    }
    fn note(&mut self, s: String) {
        if self.examples.len() < 40 {
            self.examples.push(s);
        }
    }
    pub fn summary(&self) -> String {
        serde_json::json!({
            "ticks": self.ticks, "disp_n": self.disp_n, "disp_viol": self.disp_viol, "disp_worst": self.disp_worst,
            "disp_worst_at": self.disp_worst_at, "cap_viol": self.cap_viol, "leader_viol": self.leader_viol,
            "leader_worst": self.leader_worst, "friend_ovl": self.friend_ovl, "friend_ovl90": self.friend_ovl90,
            "initial_ovl": self.initial_ovl, "friend_onset": self.friend_onset, "enemy_in": self.enemy_in,
            "enemy_onset": self.enemy_onset, "exempt": self.exempt,
        })
        .to_string()
    }
}

/// Leaders ride at most at a gallop: 11-13 m/s (horses.md, "Canter and gallop" [S]); the upper end.
pub const LEADER_GALLOP: f32 = 13.0;
impl World {
    /// A body that occupies its ground in close order for the physical invariants: in the ranks
    /// (not fleeing, not gone), with men, close order (files under 1.5 m), not a battery. The same
    /// test as the `friendly_overlap` checkpoint and the realism audit.
    pub(crate) fn formed_body(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.fighting() && e.men > 0.0 && self.reg.formations[e.form].formed_order() && e.kind != Kind::Artillery
    }

    /// Whether body i may use its fastest gait (the run; the gallop for horse) this tick: fleeing,
    /// charging, pursuing, evading, rampaging, feigning flight, recoiling, or ordered at the run.
    fn fast_gait(&self, i: usize) -> bool {
        let e = &self.els[i];
        (e.state.fleeing() && !e.feigning) || matches!(e.act, Act::Charging | Act::Pursuing | Act::Evading | Act::Rampage) || e.mode == Mode::Feint || e.pace >= 2 || e.recoil
    }

    /// The most body i can cover in a second this tick, before obstacles: its gait (the quick step,
    /// 108 paces/min against the ordinary 75, drill_paces.md, unless it may run: `fast_gait`), its
    /// formation's pace, fatigue and the ground it stands on -- the same terms the march step
    /// applies (movement.rs). The march step raises the tick's cap to the speed it worked out with
    /// the ground ahead (`raise_cap`), so this is the cap for every other displacement.
    pub fn speed_cap(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let ut = &self.reg.unit_types[e.ut];
        let f = &self.reg.formations[e.form];
        let mounted = f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
        let fleeing = e.state.fleeing() && !e.feigning;
        let mut v = if self.fast_gait(i) {
            if !mounted && !fleeing {
                ut.walk + (ut.run - ut.walk).max(0.0) * (1.0 - e.fatigue).max(0.0).dpowf(1.5)
            } else {
                ut.run
            }
        } else {
            ut.walk * 1.44 * (1.0 - 0.5 * e.fatigue)
        };
        if !fleeing {
            v *= f.speed.max(0.05);
        }
        let tracked = false;
        let cost = self.terrain.move_cost(e.pos, e.kind, tracked, mounted, self.env.wet);
        let cost = if cost >= 99.0 { 1.0 } else { cost.max(0.3) };
        v / cost * 1.15
    }

    /// The absolute bound on body i's speed: its fastest gait on the fastest ground.
    pub fn speed_bound(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let ut = &self.reg.unit_types[e.ut];
        let fs = self.reg.formations[e.form].speed.max(1.0);
        // wheels on a road: cost 0.5 (common.json), against 0.8 on foot or horseback
        let road = if matches!(e.kind, Kind::Artillery | Kind::Engine | Kind::Vehicle) { 0.5 } else { 0.8 };
        ut.run.max(ut.walk * 1.44) * fs * 1.15 / road
    }

    fn tick_cap(&mut self, i: usize) -> f32 {
        if self.els[i].ph.cap < 0.0 {
            self.els[i].ph.cap = self.speed_cap(i);
        }
        self.els[i].ph.cap
    }

    /// The march step has worked out body i's speed for this tick with the ground ahead of it.
    pub(crate) fn raise_cap(&mut self, i: usize, speed: f32) {
        let c = self.tick_cap(i);
        self.els[i].ph.cap = c.max(speed);
    }

    /// Start of a tick: remember where every body stands and how.
    pub(crate) fn phys_tick_begin(&mut self) {
        for i in 0..self.els.len() {
            let formed = self.formed_body(i);
            let e = &mut self.els[i];
            e.ph = crate::phys::PhysTick { p0: e.pos, cap: -1.0, causes: 0, present0: e.present, formed0: formed, fleeing0: e.state.fleeing(), w0: e.width, d0: e.depth, f0: e.facing };
        }
    }

    /// Move body i by `delta`, for `cause`. The move is cut short so that the body's net
    /// displacement over the tick stays within its speed this tick (`speed_cap` x dt), and stopped
    /// at contact with a formed body it would otherwise enter (`collide_len`). Returns the
    /// displacement made. A body not yet on the field (a command's layout before it arrives) is
    /// placed freely.
    pub fn displace(&mut self, i: usize, delta: V2, cause: Cause) -> V2 {
        let len = delta.len();
        if len < 1e-6 {
            return V2::ZERO;
        }
        if !self.els[i].present {
            self.els[i].pos += delta;
            return delta;
        }
        let budget = self.tick_cap(i) * self.dt;
        let e = &self.els[i];
        // largest s in [0,1] with |pos + s delta - p0| <= budget
        let r = e.pos - e.ph.p0;
        let a = delta.len2();
        let b = 2.0 * r.dot(delta);
        let c = r.len2() - budget * budget;
        let s = if c > 0.0 {
            // already at the edge of the budget: only a move back toward the start is allowed
            if b < 0.0 {
                ((-b) / a).min(1.0) * 0.5
            } else {
                0.0
            }
        } else {
            let disc = (b * b - 4.0 * a * c).max(0.0);
            ((-b + disc.sqrt()) / (2.0 * a)).clamp(0.0, 1.0)
        };
        let dir = delta * (1.0 / len);
        let l = self.collide_len(i, dir, len * s);
        if l <= 0.0 {
            return V2::ZERO;
        }
        let e = &mut self.els[i];
        e.pos += dir * l;
        e.ph.causes |= cause as u32;
        dir * l
    }

    /// How far body i can move along `dir` (up to `len`) without its footprint entering a formed
    /// body it is clear of, or going deeper into one it already overlaps: a formed body (in the
    /// ranks, close order) stops at contact with any formed friend or enemy body; a fugitive only
    /// at a formed enemy body (it barges through friends, disordering them: `separate`). Bodies
    /// passing each other's line in a relief (`passing_lines`) go through each other's intervals.
    pub(crate) fn collide_len(&self, i: usize, dir: V2, len: f32) -> f32 {
        let e = &self.els[i];
        let me_formed = self.formed_body(i);
        let me_flee = e.state.fleeing();
        if !me_formed && !me_flee {
            return len; // loose bodies, batteries: their men filter through
        }
        let cur = Obb::new(e.pos, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        // (the grid was built before this tick's moves: allow for them)
        self.grid.query(e.pos, cur.radius() + len + 40.0, |j| nb.push(j));
        let mut l = len;
        let passing_i = self.passing_lines(i);
        for &j in &nb {
            let j = j as usize;
            if j == i || !self.formed_body(j) {
                continue;
            }
            let o = &self.els[j];
            if o.side == e.side && (me_flee || passing_i || self.passing_lines(j)) {
                continue;
            }
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
            let nw = Obb::new(e.pos + dir * l, e.facing, e.width, e.depth);
            if nw.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                continue;
            }
            let g0 = cur.gap(&ob);
            let g1 = nw.gap(&ob);
            let floor = g0.min(0.0);
            if g1 >= floor - 1e-4 {
                continue;
            }
            // bisect for the longest step that keeps the gap at or above the floor
            let (mut lo, mut hi) = (0.0f32, l);
            for _ in 0..12 {
                let m = 0.5 * (lo + hi);
                let g = Obb::new(e.pos + dir * m, e.facing, e.width, e.depth).gap(&ob);
                if g >= floor - 1e-4 {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            l = lo;
            if l <= 0.0 {
                return 0.0;
            }
        }
        l
    }

    /// As `displace`, for a one-off step (a bout's step back, a lull, a recoil): what the body cannot
    /// make this tick at its pace it makes over the next ticks (`apply_pending`), so the step is
    /// walked, not jumped.
    pub fn displace_defer(&mut self, i: usize, delta: V2, cause: Cause) -> V2 {
        let mv = self.displace(i, delta, cause);
        let rem = delta - mv;
        if rem.len() > 0.05 && self.els[i].present {
            let e = &mut self.els[i];
            e.phs.pending = rem;
            e.phs.pending_cause = cause as u32;
        } else {
            self.els[i].phs.pending = V2::ZERO;
        }
        mv
    }

    /// Carry on with a deferred step (displace_defer). Dropped once nothing more can be made.
    pub(crate) fn apply_pending(&mut self, i: usize) {
        let p = self.els[i].phs.pending;
        if p.len() < 1e-3 {
            return;
        }
        let cause = match self.els[i].phs.pending_cause {
            32 => Cause::Bout,
            64 => Cause::Lull,
            128 => Cause::Recoil,
            _ => Cause::Push,
        };
        let mv = self.displace(i, p, cause);
        let e = &mut self.els[i];
        e.phs.pending = if mv.len() < 1e-3 || !e.active() { V2::ZERO } else { p - mv };
    }

    /// What is left of body i's displacement budget this tick (m).
    pub(crate) fn budget_left(&mut self, i: usize) -> f32 {
        let b = self.tick_cap(i) * self.dt;
        (b - self.els[i].pos.dist(self.els[i].ph.p0)).max(0.0)
    }

    /// May formed body i turn from f0 to f1 where it stands? Not if the turned footprint would
    /// enter a formed body (friend or enemy) it is clear of, or go deeper into one it overlaps: the
    /// wheeling flank cannot march through men standing there. Bodies passing each other's line
    /// in a relief are exempt, as in `collide_len`.
    pub(crate) fn turn_room(&self, i: usize, f0: f32, f1: f32) -> bool {
        let e = &self.els[i];
        let cur = Obb::new(e.pos, f0, e.width, e.depth);
        let new = Obb::new(e.pos, f1, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, cur.radius() + 40.0, |j| nb.push(j));
        let passing_i = self.passing_lines(i);
        !nb.iter().any(|&j| {
            let j = j as usize;
            if j == i || !self.formed_body(j) {
                return false;
            }
            let o = &self.els[j];
            if o.side == e.side && (passing_i || self.passing_lines(j)) {
                return false;
            }
            if new.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                return false;
            }
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
            new.gap(&ob) < cur.gap(&ob).min(0.0) - 1e-4
        })
    }

    /// Give body i the footprint w x d about its centre, if that does not enter a formed body it is
    /// clear of or go deeper into one it overlaps (`formed_as`: whether the body counts as formed
    /// in its new footprint). Where the new footprint is blocked, the body first edges away from
    /// what blocks it, within its pace this tick (as a battalion deploying beside another dresses
    /// away from it). Returns whether the footprint was taken.
    pub(crate) fn reshape_to(&mut self, i: usize, w: f32, d: f32, formed_as: bool) -> bool {
        let e = &self.els[i];
        if !formed_as || !e.present || (w <= e.width + 1e-4 && d <= e.depth + 1e-4) {
            let e = &mut self.els[i];
            e.width = w;
            e.depth = d;
            return true;
        }
        for attempt in 0..2 {
            let e = &self.els[i];
            let cur = Obb::new(e.pos, e.facing, e.width, e.depth);
            let new = Obb::new(e.pos, e.facing, w, d);
            let mut nb: Vec<u32> = Vec::with_capacity(32);
            self.grid.query(e.pos, new.radius() + 40.0, |j| nb.push(j));
            let passing_i = self.passing_lines(i);
            let mut out = V2::ZERO;
            let mut blocked = false;
            for &j in &nb {
                let j = j as usize;
                if j == i || !self.formed_body(j) {
                    continue;
                }
                let o = &self.els[j];
                if o.side == e.side && (passing_i || self.passing_lines(j)) {
                    continue;
                }
                if new.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                    continue;
                }
                let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
                let (gn, ax) = new.gap_axis(&ob);
                if gn < cur.gap(&ob).min(0.0) - 1e-4 {
                    blocked = true;
                    out += ax * (0.5 - gn);
                }
            }
            if !blocked {
                let e = &mut self.els[i];
                e.width = w;
                e.depth = d;
                return true;
            }
            if attempt == 1 || out.len() < 1e-4 {
                return false;
            }
            self.displace(i, out, Cause::Reshape);
        }
        false
    }

    /// Whether body e, waiting to come onto the field, has its ground clear: its footprint enters
    /// no formed body on the field (it is not itself formed: loose bodies and batteries filter on).
    pub(crate) fn arrival_clear(&self, e: usize) -> bool {
        let el = &self.els[e];
        let f = &self.reg.formations[el.form];
        if !(el.men > 0.0 && f.formed_order() && el.kind != Kind::Artillery) || el.state.out() || el.state.fleeing() {
            return true;
        }
        let me = Obb::new(el.pos, el.facing, el.width, el.depth);
        // (the grid holds only bodies on the field, as of this tick's start; arrivals placed this
        // tick are checked directly)
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(el.pos, me.radius() + 40.0, |j| nb.push(j));
        let blocks = |j: usize| j != e && self.formed_body(j) && me.gap(&Obb::new(self.els[j].pos, self.els[j].facing, self.els[j].width, self.els[j].depth)) < 0.0;
        !nb.iter().any(|&j| blocks(j as usize)) && !self.arrive_new.iter().any(|&j| blocks(j))
    }

    /// The way out of the formed bodies whose ground body i stands on (the sum of the shortest ways
    /// out of each), or None when it stands clear. A fugitive that comes to a stop there walks out of
    /// it, and it does not re-form there: men cannot form their ranks inside another body's ranks.
    pub fn on_formed_ground(&self, i: usize) -> Option<V2> {
        let e = &self.els[i];
        if !e.present || e.state.out() {
            return None;
        }
        let me = Obb::new(e.pos, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, me.radius() + 40.0, |j| nb.push(j));
        let mut out = V2::ZERO;
        let mut any = false;
        for &j in &nb {
            let j = j as usize;
            if j == i || !self.formed_body(j) {
                continue;
            }
            let o = &self.els[j];
            if me.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                continue;
            }
            let (g, ax) = me.gap_axis(&Obb::new(o.pos, o.facing, o.width, o.depth));
            if g < 0.0 {
                any = true;
                out += ax * (0.5 - g);
            }
        }
        if any {
            Some(if out.len() > 1e-3 { out } else { V2::from_bearing(e.facing) })
        } else {
            None
        }
    }

    /// Move leader of command c toward `p` at no more than a gallop: a leader never jumps.
    pub(crate) fn leader_toward(&mut self, c: usize, p: V2, speed: f32) {
        let dt = self.dt;
        let Some(l) = self.cmds[c].leader.as_mut() else { return };
        if l.pos == V2::ZERO {
            l.pos = p; // first placement on the field
            return;
        }
        let d = p - l.pos;
        let step = (speed.min(LEADER_GALLOP) * dt).min(d.len());
        if d.len() > 1e-3 {
            l.pos = l.pos + d.norm() * step;
        }
    }

    /// End of a tick: check the physical invariants and count violations (only when `inv` is set).
    pub fn check_invariants(&mut self) {
        let Some(mut log) = self.inv.take() else { return };
        log.ticks += 1;
        let dt = self.dt;
        // 1. displacement within the speed cap
        for i in 0..self.els.len() {
            let e = &self.els[i];
            if !e.ph.present0 || !e.present {
                if !e.ph.present0 && e.present {
                    *log.exempt.entry("arrive".into()).or_default() += 1;
                } else if e.ph.present0 && !e.present {
                    *log.exempt.entry("leave_map".into()).or_default() += 1;
                }
                continue;
            }
            log.disp_n += 1;
            let d = e.pos.dist(e.ph.p0);
            let cap = if e.ph.cap < 0.0 { self.speed_cap(i) } else { e.ph.cap };
            if d > cap * dt * 1.001 + 1e-3 {
                let k = cause_names(e.ph.causes);
                *log.disp_viol.entry(k.clone()).or_default() += 1;
                let ratio = d / (cap * dt).max(1e-3);
                if ratio > log.disp_worst {
                    log.disp_worst = ratio;
                    log.disp_worst_at = format!("t={:.0} {} {:.1} m (cap {:.1} m) {}", self.t, e.name, d, cap * dt, k);
                }
                let s = format!("disp t={:.0} {} {:.1} m cap {:.1} m by {}", self.t, e.name, d, cap * dt, k);
                log.note(s);
            }
            if cap > self.speed_bound(i) * 1.001 {
                log.cap_viol += 1;
                if log.cap_viol % 500 == 1 {
                    let s = format!("cap t={:.0} {} cap {:.2} bound {:.2} act {:?} kind {:?}", self.t, e.name, cap, self.speed_bound(i), e.act, e.kind);
                    log.note(s);
                }
            }
        }
        // leaders
        if log.leader_prev.len() != self.cmds.len() {
            log.leader_prev = vec![None; self.cmds.len()];
        }
        for c in 0..self.cmds.len() {
            let Some(l) = self.cmds[c].leader.as_ref() else { continue };
            if !l.alive || l.pos == V2::ZERO {
                log.leader_prev[c] = None;
                continue;
            }
            if let Some(p) = log.leader_prev[c] {
                let d = l.pos.dist(p);
                if d > LEADER_GALLOP * dt * 1.001 + 1e-3 {
                    log.leader_viol += 1;
                    if log.leader_worst.is_empty() || log.leader_viol % 1000 == 1 {
                        log.leader_worst = format!("t={:.0} {} {:.0} m", self.t, l.spec.name, d);
                    }
                }
            }
            log.leader_prev[c] = Some(l.pos);
        }
        // 2-3. overlap: sweep over formed bodies sorted by x
        let mut idx: Vec<(f32, f32, usize)> = (0..self.els.len()).filter(|&i| self.formed_body(i)).map(|i| {
            let e = &self.els[i];
            let r = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
            (e.pos.x - r, e.pos.x + r, i)
        }).collect();
        idx.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut fr: HashSet<(u32, u32)> = HashSet::new();
        let mut en: HashSet<(u32, u32)> = HashSet::new();
        let mut rl: HashSet<(u32, u32)> = HashSet::new();
        for k in 0..idx.len() {
            let (_, x1, a) = idx[k];
            for &(x0b, _, b) in &idx[k + 1..] {
                if x0b > x1 {
                    break;
                }
                let (ea, eb) = (&self.els[a], &self.els[b]);
                if (ea.pos.y - eb.pos.y).abs() > 0.5 * (ea.width + ea.depth + eb.width + eb.depth) {
                    continue;
                }
                let oa = Obb::new(ea.pos, ea.facing, ea.width, ea.depth);
                let obb_b = Obb::new(eb.pos, eb.facing, eb.width, eb.depth);
                let g = oa.gap(&obb_b);
                if g >= -0.1 {
                    continue;
                }
                let g90 = Obb::new(ea.pos, ea.facing, 0.9 * ea.width, 0.9 * ea.depth.max(1.0)).gap(&Obb::new(eb.pos, eb.facing, 0.9 * eb.width, 0.9 * eb.depth.max(1.0)));
                let key = (a.min(b) as u32, a.max(b) as u32);
                if ea.side == eb.side {
                    if self.passing_lines(a) || self.passing_lines(b) {
                        *log.exempt.entry("relief".into()).or_default() += 1;
                        rl.insert(key);
                        continue;
                    }
                    if !log.prev_friend.contains(&key) {
                        let why = if self.tick <= 1 {
                            "initial".to_string()
                        } else if log.prev_relief.contains(&key) {
                            "relief_end".to_string()
                        } else {
                            self.onset_cause(a, b)
                        };
                        let s = format!("friend t={:.0} {} / {} by {} gap {:.1}", self.t, ea.name, eb.name, why, g);
                        *log.friend_onset.entry(why.clone()).or_default() += 1;
                        log.note(s);
                        log.pair_cause.insert(key, why);
                    }
                    // documented exceptions: the scenario's own layout at t = 0 (bodies the layout
                    // puts inside each other that the set-up fit cannot separate) and the tail of a
                    // relief (bodies still inside each other's intervals when the passage ends)
                    match log.pair_cause.get(&key).map(|s| s.as_str()) {
                        Some("initial") => {
                            log.initial_ovl += 1;
                            *log.exempt.entry("initial_layout".into()).or_default() += 1;
                        }
                        Some("relief_end") => *log.exempt.entry("relief_tail".into()).or_default() += 1,
                        _ => {
                            log.friend_ovl += 1;
                            if g90 < 0.0 {
                                log.friend_ovl90 += 1;
                            }
                        }
                    }
                    let ent = log.pair_ticks.entry(key).or_insert((0, String::new()));
                    ent.0 += 1;
                    if ent.0 % 50 == 1 {
                        let fa = &self.reg.formations[ea.form];
                        let fb = &self.reg.formations[eb.form];
                        ent.1 = format!(
                            "t={:.0} gap {:.1} | {} {:?} {:?} {:?} {} hot{} lock{} | {} {:?} {:?} {:?} {} hot{} lock{}",
                            self.t, g, ea.name, ea.kind, ea.mode, ea.act, fa.id, ea.phs.gw_hot, ea.melee_any || !ea.contacts.is_empty(),
                            eb.name, eb.kind, eb.mode, eb.act, fb.id, eb.phs.gw_hot, eb.melee_any || !eb.contacts.is_empty()
                        );
                    }
                    fr.insert(key);
                } else if ea.act != Act::Melee && eb.act != Act::Melee && g90 < 0.0 {
                    log.enemy_in += 1;
                    if !log.prev_enemy.contains(&key) {
                        let why = self.onset_cause(a, b);
                        let s = format!("enemy t={:.0} {} / {} by {} gap {:.1}", self.t, ea.name, eb.name, why, g);
                        *log.enemy_onset.entry(why).or_default() += 1;
                        log.note(s);
                    }
                    en.insert(key);
                }
            }
        }
        log.pair_cause.retain(|k, _| fr.contains(k));
        log.prev_friend = fr;
        log.prev_enemy = en;
        log.prev_relief = rl;
        self.inv = Some(log);
    }

    /// What made bodies a and b overlap this tick.
    fn onset_cause(&self, a: usize, b: usize) -> String {
        let (ea, eb) = (&self.els[a], &self.els[b]);
        if self.tick <= 1 {
            return "initial".into();
        }
        if !ea.ph.present0 || !eb.ph.present0 {
            return "arrive".into();
        }
        if !ea.ph.formed0 || !eb.ph.formed0 {
            return if ea.ph.fleeing0 || eb.ph.fleeing0 { "rally".into() } else { "form".into() };
        }
        if ea.width > ea.ph.w0 + 1e-3 || ea.depth > ea.ph.d0 + 1e-3 || eb.width > eb.ph.w0 + 1e-3 || eb.depth > eb.ph.d0 + 1e-3 {
            return "reshape".into();
        }
        let bits = ea.ph.causes | eb.ph.causes;
        let turned = ea.facing != ea.ph.f0 || eb.facing != eb.ph.f0;
        match (bits != 0, turned) {
            (true, true) => format!("{}+turn", cause_names(bits)),
            (true, false) => cause_names(bits),
            (false, true) => "turn".into(),
            _ => "none".into(),
        }
    }
}
