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
    /// (lattice_k 3) the frame fitted to where its cells stand (lattice.rs, `fit_frame`)
    Lattice = 1024,
}

pub const CAUSES: [(u32, &str); 11] = [(1, "march"), (2, "give_way"), (4, "separate"), (8, "pivot"), (16, "push"), (32, "bout"), (64, "lull"), (128, "recoil"), (256, "clear"), (512, "reshape_step"), (1024, "lattice")];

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
    /// passing another line (relief, shooters going back through their lines) at the tick's start
    pub passing0: bool,
}

/// A wedged line can shed very little depth and still add many metres at each
/// flank. Limit all four corners from the start of the tick, including any
/// march, turn or earlier widening. An about-face exchanges the two flanks.
fn paced_wedge(start: PhysTick, now: Obb, out: V2, requested: (f32, f32, V2), travel: f32) -> Option<(f32, f32, V2)> {
    let mut old = V2::from_bearing(start.f0);
    if old.dot(now.fwd) < 0.0 {
        old = -old;
    }
    let fits = |(w, d, shift): (f32, f32, V2)| {
        let centre = (now.c - start.p0) + shift;
        let across = (now.right * w - old.perp() * start.w0) * 0.5;
        let along = (now.fwd * d - old * start.d0) * 0.5;
        [centre + across, centre - across].into_iter().all(|end| {
            (end + along).len2().max((end - along).len2()) <= travel * travel
        })
    };
    if fits(requested) {
        return Some(requested);
    }
    // Shorten the step, keeping the same area and half-step of the centre.
    let depth = 2.0 * now.hd;
    let area = (2.0 * now.hw) * depth;
    let (mut lo, mut hi) = (requested.1, depth);
    let mut best = None;
    for _ in 0..16 {
        let d = (lo + hi) * 0.5;
        if d == lo || d == hi {
            break;
        }
        let proposal = (area / d, d, out * (0.5 * (depth - d)));
        if fits(proposal) {
            hi = d;
            best = Some(proposal);
        } else {
            lo = d;
        }
    }
    best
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
    /// the tail of a passage of lines: the relief ended with the body still inside a friend's
    /// ground; it goes on passing (through the intervals) until it is clear
    pub tail: bool,
    /// the way it walks out (kept until clear: a way chosen afresh each tick swings between two
    /// bodies on either side)
    pub tail_dir: V2,
    /// when the body last passed another line (relief or its tail), s; -1 never
    pub passed_t: f32,
    /// its march step moved it last tick (`transit`)
    pub marched: bool,
    /// (occ_k) a loose body crowded onto its friends' ranks, stepping to room (`uncrowd`)
    pub crowded: bool,
    /// (lattice_k 3) ranks added to pass a defile (`defile_deepen`), given back beyond it
    pub defile: f32,
    /// (lattice_k 3) its whole move over the last tick, the cells' fit included (movement.rs held_at)
    pub last_net: V2,
    /// (lattice_k 3) its march step tried to move it last tick (movement.rs held_at)
    pub last_march: bool,
    /// (lattice_k 3) it was moving to a place last tick (act Moving; movement.rs held_at)
    pub last_moving: bool,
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
    /// Unscored body-ticks checked for internal overlap. Count each formed,
    /// non-square body with at least two live cells once per tick.
    pub self_overlap_eligible_ticks: u64,
    /// Eligible body-ticks with any pair of cells overlapping by more than 0.25 m.
    pub self_overlap_ticks: u64,
    /// Peak penetration, including overlaps below the counting threshold.
    pub self_overlap_max_m: f32,
    pub self_overlap_worst_at: String,
    /// formed friendly pairs overlapping, pair-ticks (full footprints, deeper than 0.25 m)
    pub friend_ovl: u64,
    /// of those, pairs whose facings differ by more than 30 deg (crossing)
    pub friend_xcross: u64,
    /// friend_ovl by the kind of ground the two stand on: "formed" (both close order), "beast"
    /// (an elephant or chariot body with a formed one or another beast body), "loose" (a loose
    /// body of men on a formed one)
    pub friend_cls: BTreeMap<String, u64>,
    /// the same with footprints shrunk to 0.9 (the realism audit's measure)
    pub friend_ovl90: u64,
    /// formed friendly pairs inside each other at all (gap < -2 cm) that drew less than STUCK_M apart
    /// over STUCK_S, pair-ticks: a deadlock (neither can step out), however shallow
    pub friend_stuck: u64,
    stuck_since: std::collections::HashMap<(u32, u32), (f32, f32)>,
    /// new overlapping friendly pairs by cause
    pub friend_onset: BTreeMap<String, u64>,
    /// formed enemy pairs overlapping outside melee, pair-ticks (0.9 shrink, as the audit)
    pub enemy_in: u64,
    pub enemy_onset: BTreeMap<String, u64>,
    /// fugitives inside a formed enemy body (both footprints shrunk to 0.7, the eval's `rout_thru`
    /// measure), fugitive-ticks
    pub fug_in: u64,
    /// new fugitive-in-enemy pairs by what made them: the fugitive's moves (`fug:`), the formed
    /// body's (`frm:`), a rout inside contact (`routed`), or a body forming on fugitives (`formed`)
    pub fug_onset: BTreeMap<String, u64>,
    /// fugitive-in-body pair-ticks by the cause of the pair's onset
    pub fug_ticks: BTreeMap<String, u64>,
    prev_fug: std::collections::HashMap<(u32, u32), String>,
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
    leader_prev: Vec<Option<(String, V2)>>,
}

impl InvLog {
    pub fn violations(&self) -> u64 {
        self.disp_viol.values().sum::<u64>() + self.cap_viol + self.leader_viol + self.friend_ovl + self.friend_stuck + self.enemy_in + self.fug_in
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
            "leader_worst": self.leader_worst, "friend_ovl": self.friend_ovl, "friend_xcross": self.friend_xcross, "friend_cls": self.friend_cls, "friend_ovl90": self.friend_ovl90, "friend_stuck": self.friend_stuck,
            "self_overlap_eligible_ticks": self.self_overlap_eligible_ticks, "self_overlap_ticks": self.self_overlap_ticks,
            "self_overlap_max_m": self.self_overlap_max_m, "self_overlap_worst_at": self.self_overlap_worst_at,
            "initial_ovl": self.initial_ovl, "friend_onset": self.friend_onset, "enemy_in": self.enemy_in,
            "enemy_onset": self.enemy_onset, "fug_in": self.fug_in, "fug_onset": self.fug_onset, "fug_ticks": self.fug_ticks, "exempt": self.exempt,
        })
        .to_string()
    }
}

/// Two bodies' lines cross (an X) when their fronts differ by more than 30 deg as lines: a body
/// faced about to march back through a relief is parallel to the line it passes, not across it.
fn crossing(f1: f32, f2: f32) -> bool {
    let d = crate::geom::wrap_angle(f1 - f2).abs();
    d.min(std::f32::consts::PI - d) > 30f32.to_radians()
}

/// Two formed friends inside each other (at any depth) that have not drawn at least STUCK_M apart
/// in STUCK_S are in a deadlock: a body steps out at a walk (over 1 m/s), so a minute allows for
/// one held in a fight, and a deep overlap (a relief's tail walking out through a line) counts
/// while it is being taken out.
const STUCK_S: f32 = 60.0;
const STUCK_M: f32 = 0.5;
/// seconds after a body last passed another line within which a friend overlap that does not draw
/// apart is counted as a relief knot (an exception) rather than a deadlock
const RELIEF_KNOT_S: f32 = 300.0;

/// Whether the occupied grounds of a and b overlap by more than the invariants' 0.25 m.
fn oa_gap_neg(w: &World, a: usize, b: usize) -> bool {
    if w.loose_on_cells(a, b) {
        return w.loose_cells_gap(a, b) < -0.25;
    }
    w.occ_gap_axis(a, b).0 < -0.25
}

/// How two bodies' occupied grounds stand to each other (`World::ground_pair`): the one
/// definition of "standing on each other's ground" used by the invariant checker (`inv`,
/// physical_invariants.rs), the eval's physical aspect (fidelity.rs `fid_sample`) and, in Python,
/// the realism audit (open_order_report.md, idle_label_report.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GroundPair {
    /// not both ground-holding, not held apart (a loose body against another open-order body), or
    /// clear of each other
    Clear,
    /// a loose body of men on ground its friends leave free (`loose_room`), or passing through a
    /// friend's line (`loose_transit`): not a violation
    Exempt(&'static str),
    /// the occupied grounds at gap `g` (m, negative inside each other; it may be shallower than
    /// the 0.25 m allowance: `ground_viol` judges)
    Ovl { g: f32, both_formed: bool },
}

/// What an overlap of two occupied grounds is (`World::ground_viol`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GroundViol {
    /// within the 0.25 m allowance, or enemies in melee
    None,
    /// friends, one of them passing the other's line in a relief (a documented exception)
    Relief { xcross: bool },
    /// friends standing on each other's ground: `cls` formed, beast or loose; `xcross` their lines
    /// cross (an X); `ovl90` their boxes shrunk to 0.9 still intersect
    Friend { cls: &'static str, xcross: bool, ovl90: bool },
    /// formed enemies inside each other while neither is in melee
    Enemy,
}

/// Leaders ride at most at a gallop: 11-13 m/s (horses.md, "Canter and gallop" [S]); the upper end.
pub const LEADER_GALLOP: f32 = 13.0;
impl World {
    /// A fighting body with men in close order (files under 2 m, excluding open
    /// order and artillery). Used by the physical invariants and `friendly_overlap`.
    pub(crate) fn formed_body(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.fighting() && e.men > 0.0 && self.reg.formations[e.form].formed_order() && e.kind != Kind::Artillery
    }

    /// (fug_solid_k) Body j is a crowd of fugitives standing on its ground: present, with men, in
    /// flight.
    pub(crate) fn fugitive_crowd(&self, j: usize) -> bool {
        let e = &self.els[j];
        e.present && e.men > 0.0 && e.state.fleeing() && !e.state.out()
    }

    /// Whether body j is ground body i cannot enter. A formed body (in the ranks, close order) is
    /// solid to a formed body of either side, except to a friend passing its line in a relief, and
    /// to a fugitive of the other side (fugitives barge through their own: `separate`).
    /// (fug_solid_k) An enemy fugitive crowd is solid to a formed body: the formed body comes up
    /// against it and cuts it down there (pursuit_hit, at contact), it does not walk over it.
    pub(crate) fn solid_for(&self, i: usize, j: usize, passing_i: bool) -> bool {
        if j == i {
            return false;
        }
        let (e, o) = (&self.els[i], &self.els[j]);
        let me_formed = self.formed_body(i);
        // (occ_k) beasts hold their ground against friends: a beast body is stopped by a formed
        // friend or another beast body, and a formed friend by the beasts, by the ground the beasts
        // stand on (`occ`; collide_len, turn_room)
        if self.tun.occ_k > 0.0 && o.side == e.side {
            let (bi, bj) = (!me_formed && self.beast_body(i), !self.formed_body(j) && self.beast_body(j));
            if bi || bj {
                return (me_formed || bi) && (self.formed_body(j) || bj) && !(passing_i || self.passing_lines(j));
            }
        }
        if self.formed_body(j) {
            if o.side == e.side {
                return me_formed && !(passing_i || self.passing_lines(j));
            }
            return true;
        }
        if self.tun.fug_solid_k <= 0.0 || o.side == e.side || !me_formed {
            return false;
        }
        if self.fugitive_crowd(j) {
            return true;
        }
        // (fug_solid_k >= 2) an enemy body in loose order (skirmishers, horse in open order,
        // elephants) is solid to a formed body as well: its men stand on that ground. The march
        // step already halts at contact with it (clear_step); the pushes and turns of a fight
        // carried the formed body over it, and the loose body routed inside the formed one.
        self.tun.fug_solid_k >= 2.0 && self.loose_enemy_body(j)
    }

    /// (fug_solid_k >= 2) Body j is a body not in close order standing on its ground: present, with
    /// men, not in flight (skirmishers, horse in open order, elephants, a battery: a line storming
    /// guns comes up to them and fights the gunners at the guns; it walks onto the ground once they
    /// have fled or been taken).
    pub(crate) fn loose_enemy_body(&self, j: usize) -> bool {
        let o = &self.els[j];
        o.present && o.men > 0.0 && o.fighting() && !self.formed_body(j)
    }

    /// The ground body i's men, horses, beasts or cars stand on (geom.rs `Occ`): its footprint in
    /// close order; in open order (a formation with `elem_w`) one element per file and rank, the
    /// beast with its crew in its interval (Arrian 5.15.5, a plethron apart), the man in his loose
    /// file; the interval between is ground friends pass through (Polybius 15.9.7-10, 15.12.4;
    /// Livy 30.33.1-3; docs/research/params/open_order_footprint.md).
    pub fn occ(&self, i: usize) -> crate::geom::Occ {
        self.occ_on(i, self.els[i].obb())
    }

    /// `occ` of body i drawn on footprint `b` (a change of formation's new ground: footprint_room).
    pub(crate) fn occ_on(&self, i: usize, b: Obb) -> crate::geom::Occ {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        if f.elem_w <= 0.0 || f.elem_d <= 0.0 || f.all_round {
            return crate::geom::Occ::solid(b);
        }
        let nu = (2.0 * b.hw / f.file_w.max(0.1)).round().max(1.0) as u32;
        let nv = (2.0 * b.hd / f.rank_d.max(0.1)).round().max(1.0) as u32;
        crate::geom::Occ { b, nu, nv, ew: f.elem_w, ed: f.elem_d }
    }

    /// A body in open order whose elements are beasts or cars (elephants, chariots).
    pub(crate) fn beast_body(&self, i: usize) -> bool {
        let e = &self.els[i];
        matches!(e.kind, Kind::Elephant | Kind::Chariot) && e.fighting() && e.men > 0.0 && self.reg.formations[e.form].elem_w > 0.0
    }

    /// A body that stands on ground for the physical invariants and the realism audit: formed
    /// (close order), or in the ranks in open order (its elements: `occ`).
    pub(crate) fn occ_body(&self, i: usize) -> bool {
        let e = &self.els[i];
        self.formed_body(i) || (e.fighting() && e.men > 0.0 && e.kind != Kind::Artillery && self.reg.formations[e.form].elem_w > 0.0)
    }

    /// Whether two ground-holding bodies' occupied grounds are held apart. Men in loose order stand
    /// in files three or four times their own breadth (skirmish 3 m a man of 0.9 m), so they close
    /// into their own intervals to let a man, a horse or a beast through, as the velites let the
    /// elephants through at Zama (Polybius 15.12.4): a loose body of men does not hold its ground
    /// against another open-order body, only against a close-order one.
    pub(crate) fn occ_pair(&self, a: usize, b: usize) -> bool {
        let men_lat = |k: usize| !self.formed_body(k) && !self.beast_body(k);
        let lat = |k: usize| !self.formed_body(k);
        !((men_lat(a) && lat(b)) || (lat(a) && men_lat(b)))
    }

    /// (occ_k) A body that holds its ground against friends' movement: formed, or an elephant or
    /// chariot body (by the ground its beasts stand on).
    pub(crate) fn holder(&self, i: usize) -> bool {
        self.formed_body(i) || (self.tun.occ_k > 0.0 && self.beast_body(i))
    }

    /// Body i's occupied ground (`occ`) with its centre at p.
    pub(crate) fn occ_at(&self, i: usize, p: V2) -> crate::geom::Occ {
        let mut o = self.occ(i);
        o.b.c = p;
        o
    }

    /// Whether bodies a and b stand on each other's ground, by the ground they occupy (`occ`):
    /// close-order bodies by their rectangles; an elephant or chariot body by its beasts or cars;
    /// a loose body of men against close-order friends only when the ground they leave it is too
    /// small for its men (`loose_room_at`, with a 0.25 m strip round its footprint), and not while
    /// it marches through their line or they move onto it (`transit`; a passage of lines, Polybius
    /// 15.9.9, 15.13.1). Open-order enemies are not counted (see `check_invariants`).
    pub(crate) fn ground_pair(&self, a: usize, b: usize) -> GroundPair {
        if a == b || !self.occ_body(a) || !self.occ_body(b) {
            return GroundPair::Clear;
        }
        let (ea, eb) = (&self.els[a], &self.els[b]);
        if ea.pos.dist(eb.pos) > 0.5 * (ea.width + ea.depth + eb.width + eb.depth) {
            return GroundPair::Clear;
        }
        let both_formed = self.formed_body(a) && self.formed_body(b);
        // (open-order bodies: friends only, by the ground their elements stand on; formed enemies
        // in each other are counted between formed bodies)
        if !both_formed && (ea.side != eb.side || !self.occ_pair(a, b)) {
            return GroundPair::Clear;
        }
        // (a loose body of men marching through a formed friend's line, or a formed body moving
        // onto ground its loose friends stand on, which they leave as it comes (the velites falling
        // back before their own line, Polybius 15.9.9, 15.13.1): the men pass through the
        // intervals, a passage of lines, counted apart as the relief)
        let marching = |k: usize| {
            let e = &self.els[k];
            e.pos.dist(e.ph.p0) > 1e-3 || e.width > e.ph.w0 + 1e-3 || e.depth > e.ph.d0 + 1e-3 || e.facing != e.ph.f0
        };
        // (lattice_k 3) a formed body whose cells are its body moves where its men move: its cells
        // walked this tick (re-dressing toward their places, pressed by a friend or the enemy) onto
        // ground its loose friends stand on, which they leave as it comes, as its box marching does
        let marching = |k: usize| marching(k) || (self.lat_body(k) && self.lattice_cells_moving(k));
        // (lattice_k 3) loose men and a formed friend whose cells are its body: by the loose cells, at
        // their men's own ground, against the friend's cells (the men pass through the intervals,
        // `lattice_loose_hard`), with no allowance for room or a march through
        if self.loose_on_cells(a, b) && self.lat.start.len() == self.els.len() {
            let (lo, f) = if self.loose_men(a) { (a, b) } else { (b, a) };
            if self.lat.live[lo] && self.lat.n[lo] > 0 {
                let g = self.loose_cores_gap(lo, f);
                return if g >= 0.0 { GroundPair::Clear } else { GroundPair::Ovl { g, both_formed } };
            }
        }
        if self.loose_men(a) || self.loose_men(b) {
            let l = if self.loose_men(a) { a } else { b };
            if !oa_gap_neg(self, a, b) {
                return GroundPair::Clear;
            }
            // (its men stand on the ground its friends leave free: `loose_crowded`; short of it by
            // no more than a 0.25 m strip round its footprint, the same allowance as for two
            // close-order rectangles: the men are not drawn to the centimetre)
            let el = &self.els[l];
            if self.loose_room_at(l, el.pos, true) >= -0.5 * (el.width + el.depth) {
                return GroundPair::Exempt("loose_room");
            }
            if [a, b].iter().any(|&k| if k == l { self.transit(k) } else { marching(k) }) {
                return GroundPair::Exempt("loose_transit");
            }
        }
        let g = if both_formed { ea.obb().gap(&eb.obb()) } else { self.occ_gap_axis(a, b).0 };
        // (lattice_k 3) a loose body against a formed friend: against the friend's cells
        let g = if self.loose_on_cells(a, b) { self.loose_cells_gap(a, b) } else { g };
        // (lattice_k 3) formed friends stand on each other's ground where their cells do
        let g = if both_formed && self.lat_pair(a, b) { self.lattice_gap(a, b, V2::ZERO) } else { g };
        // (lattice_k 3) a formed body whose cells are its body and a formed friend that is not (a
        // square): the one's cells against the other's box (the box is only the cells' fit)
        let g = if both_formed && self.lat_mixed(a, b) { self.mixed_gap(a, b) } else { g };
        if g >= 0.0 {
            return GroundPair::Clear;
        }
        GroundPair::Ovl { g, both_formed }
    }

    /// Body i is passing a friend's line in a relief at this tick's start or end (`ground_viol`;
    /// the snapshot key `pl`, realism_audit.py).
    pub fn relief_passing(&self, i: usize) -> bool {
        self.passing_lines(i) || self.els[i].ph.passing0
    }

    /// What an overlap at gap `g` of bodies a and b (`ground_pair`) is. Deeper than 0.25 m, a
    /// quarter of a rank's depth (the footprints are ideal rectangles, and a body's men are not
    /// drawn to the centimetre): friends stand on each other's ground, unless one is passing the
    /// other's line at the tick's start or end (a relief: the moves that made the overlap were made
    /// while passing); formed enemies are inside each other unless one is in melee (and their boxes
    /// shrunk to 0.9 intersect: men pressed face to face are not inside each other).
    pub(crate) fn ground_viol(&self, a: usize, b: usize, g: f32, both_formed: bool) -> GroundViol {
        if g >= -0.25 {
            return GroundViol::None;
        }
        let (ea, eb) = (&self.els[a], &self.els[b]);
        let g90 = if both_formed { Obb::new(ea.pos, ea.facing, 0.9 * ea.width, 0.9 * ea.depth.max(1.0)).gap(&Obb::new(eb.pos, eb.facing, 0.9 * eb.width, 0.9 * eb.depth.max(1.0))) } else { g };
        let xcross = crossing(ea.facing, eb.facing);
        if ea.side == eb.side {
            if self.relief_passing(a) || self.relief_passing(b) {
                return GroundViol::Relief { xcross };
            }
            let cls = if both_formed {
                "formed"
            } else if self.beast_body(a) || self.beast_body(b) {
                "beast"
            } else {
                "loose"
            };
            return GroundViol::Friend { cls, xcross, ovl90: g90 < 0.0 };
        }
        if ea.act != Act::Melee && eb.act != Act::Melee && g90 < 0.0 {
            GroundViol::Enemy
        } else {
            GroundViol::None
        }
    }

    /// (lattice_k 3) One of a, b a loose body of men and the other a formed body whose cells are
    /// its body: the loose men stand on the ground the cells leave free (an elephant or chariot
    /// body is still held off a formed friend by the boxes, `collide_len`, and judged by them).
    pub(crate) fn loose_on_cells(&self, a: usize, b: usize) -> bool {
        (self.loose_men(a) && self.lat_body(b)) || (self.loose_men(b) && self.lat_body(a))
    }

    /// (lattice_k 3) The gap between the occupied ground of a body and a formed friend's cells
    /// (one of a, b a `lat_body`): the least over the cells.
    pub(crate) fn loose_cells_gap(&self, a: usize, b: usize) -> f32 {
        let (f, o) = if self.lat_body(a) { (a, b) } else { (b, a) };
        let oo = self.occ(o);
        // (none of the cells near: as the per-cell test below finds)
        let (cc, r) = self.cells_circle(f);
        if cc.dist(oo.b.c) > r + oo.b.hw + oo.b.hd + 1.0 {
            return 1e3;
        }
        let mut cells = Vec::new();
        self.cell_obbs(f, &mut cells);
        let mut g = 1e3f32;
        for c in &cells {
            if c.c.dist(oo.b.c) > c.hw + c.hd + oo.b.hw + oo.b.hd + 1.0 {
                continue;
            }
            g = g.min(crate::geom::occ_gap_axis(&oo, &crate::geom::Occ::solid(*c)).0);
        }
        g
    }

    /// A loose body of men (open order, not beasts or cars) in the ranks.
    pub(crate) fn loose_men(&self, i: usize) -> bool {
        !self.formed_body(i) && !self.beast_body(i) && self.occ_body(i)
    }

    /// Whether loose body of men i has too little ground for its men off its formed friends'
    /// ranks. Men in loose order are not a rigid lattice: a skirmisher stands in a file of 3 m and
    /// a rank of 4 m (12 m^2) on ground of his own of 0.9 x 1.0 m (the close-order file and rank,
    /// Polybius 18.29.2), so a loose body round a formed friend, or with one in its outline (light
    /// troops in the intervals of the line, Livy 30.33.3; Arrian 5.15.6), stands its men on the
    /// ground left free. It stands on its friends only when that ground cannot hold its men at their
    /// own breadth: the footprint less the friends' ground is under men x elem_w x elem_d.
    pub(crate) fn loose_crowded(&self, i: usize) -> bool {
        self.loose_room_at(i, self.els[i].pos, true) < 0.0
    }

    /// The ground loose body i would have free for its men with its centre at p, less what its men
    /// need (m^2; negative: crowded). `stop`: return as soon as it is negative.
    pub(crate) fn loose_room_at(&self, i: usize, p: V2, stop: bool) -> f32 {
        self.loose_room_fp(i, p, self.els[i].facing, stop)
    }

    /// As `loose_room_at`, with the body's facing `fa`.
    pub(crate) fn loose_room_fp(&self, i: usize, p: V2, fa: f32, stop: bool) -> f32 {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let me = Obb::new(p, fa, e.width, e.depth);
        let need = e.men * f.elem_w * f.elem_d;
        let mut free = 4.0 * me.hw * me.hd - need;
        if free < 0.0 && stop {
            return free;
        }
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, me.radius() + 40.0, |j| nb.push(j));
        nb.extend(self.arrive_new.iter().map(|&j| j as u32));
        nb.sort_unstable();
        nb.dedup();
        for &j in &nb {
            let j = j as usize;
            // (a friend passing a line in a relief stands on its ground all the same)
            if j == i || self.els[j].side != e.side || !self.formed_body(j) {
                continue;
            }
            let o = &self.els[j];
            // (lattice_k 3) a formed friend's ground is its cells, its box only their fit
            if self.lat_body(j) {
                // (clear of all its cells: nothing to take off)
                let (cc, r) = self.cells_circle(j);
                if me.surely_clear_of(cc, 2.0 * r, 0.0, 0.0) {
                    continue;
                }
                let mut cells = Vec::new();
                self.cell_obbs(j, &mut cells);
                for c in &cells {
                    if !me.surely_clear_of(c.c, 2.0 * c.hw, 2.0 * c.hd, 0.0) {
                        free -= me.overlap_area(c);
                    }
                }
                if free < 0.0 && stop {
                    return free;
                }
                continue;
            }
            if me.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                continue;
            }
            free -= me.overlap_area(&o.obb());
            if free < 0.0 && stop {
                return free;
            }
        }
        free
    }

    /// (loose_gw_k) How far along `d` (up to `len`) loose body i, crowded among formed friends with
    /// room r0 at p0, frees the most ground: the uncrowd search in 0.5 m steps, stopping where the
    /// room shrinks below r0.
    fn freeing_len(&self, i: usize, p0: V2, d: V2, r0: f32, len: f32) -> f32 {
        let (mut best, mut at) = (r0, 0.0f32);
        for n in 1..=80 {
            let s = n as f32 * 0.5;
            if s > len {
                break;
            }
            let r = self.loose_room_at(i, p0 + d * s, false);
            if r < r0 - 1e-3 {
                break;
            }
            if r > best + 1e-3 {
                best = r;
                at = s;
            }
        }
        at
    }

    /// (occ_k) A crowded loose body of men steps to where its men have room off its formed
    /// friends' ranks: of the ways along its own front and depth and the diagonals, the shortest
    /// (0.5 m steps, up to 40 m) to ground with room enough, at the walk.
    fn uncrowd(&mut self, i: usize) {
        let e = &self.els[i];
        let (fw, rt) = (V2::from_bearing(e.facing), V2::from_bearing(e.facing).perp());
        let p0 = e.pos;
        let dirs = [fw, -fw, rt, -rt, (fw + rt).norm(), (fw - rt).norm(), (rt - fw).norm(), (-fw - rt).norm()];
        // (a way that crowds it more on the way, through another friend's ranks, is no way out; with
        // none, the step that frees the most ground)
        let r0 = self.loose_room_at(i, p0, false);
        // (at the body's pace this tick: men stepping out of a friend's way go at the quick step)
        let walk = self.budget_left(i) / self.dt;
        // (ways to room first, shortest first; then steps that free ground, most first; a way the
        // enemy or the ground blocks (displace) is passed over for the next)
        let mut ways: Vec<(f32, f32, V2)> = Vec::new();
        for d in dirs {
            let mut g: Option<f32> = None;
            for n in 1..=80 {
                let s = n as f32 * 0.5;
                let r = self.loose_room_at(i, p0 + d * s, false);
                if r < r0 - 1e-3 {
                    break;
                }
                if s <= walk * self.dt && r > r0 + 1e-3 {
                    g = Some(g.map_or(r, |x: f32| x.max(r)));
                }
                if r >= 0.0 {
                    ways.push((0.0, s, d));
                    g = None;
                    break;
                }
            }
            if let Some(r) = g {
                ways.push((1.0, -r, d));
            }
        }
        ways.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
        if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
            eprintln!("uncrowd t={:.0} {} room {:.0} walk {:.2} ways {}", self.t, self.els[i].name, r0, walk, ways.len());
        }
        for (k, s, d) in ways {
            let len = if k == 0.0 { (s + 0.02).min(walk * self.dt) } else { walk * self.dt };
            // (loose_gw_k) a step that only frees ground goes as far as it frees the most, not on
            // past where the room was seen to shrink again (the search above stops there)
            let len = if self.tun.loose_gw_k > 0.0 && k != 0.0 { self.freeing_len(i, p0, d, r0, len) } else { len };
            // (loose_gw_k) and not onto the ranks of a formed friend it is not already among, unless
            // its men find room where the step ends (loose_room, the allowance of `ground_pair`)
            let len = if self.tun.loose_gw_k > 0.0 {
                let l2 = self.clear_step_giveway(i, p0, d, len);
                if l2 < len - 1e-3 {
                    // (where the step actually ends: displace may stop it short)
                    let (pos0, c0) = (self.els[i].pos, self.els[i].ph.causes);
                    let got = self.displace(i, d * len, Cause::GiveWay);
                    let e = &self.els[i];
                    if got.len() > 1e-3 && self.loose_room_at(i, e.pos, false) >= -0.5 * (e.width + e.depth) {
                        break;
                    }
                    self.move_undo(i, pos0, Some(c0));
                    let e = &mut self.els[i];
                    e.pos = pos0;
                    e.ph.causes = c0;
                }
                l2
            } else {
                len
            };
            if self.tun.loose_gw_k > 0.0 && len <= 1e-3 {
                continue;
            }
            if self.displace(i, d * len, Cause::GiveWay).len() > 1e-3 {
                break;
            }
        }
    }

    /// Body i's march step moved it this tick or the last: a loose body of men marching through a
    /// friend's line goes through its intervals as a stream of men (the velites through the lanes
    /// and the intervals, Polybius 15.9.9, 15.13.1; the leves through the hastati's intervals,
    /// Livy 8.8.5), which the engine does not draw man by man: while it marches, its footprint
    /// crosses the line's; it may not stand there.
    pub(crate) fn transit(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.phs.marched || (e.ph.causes & Cause::March as u32 != 0 && e.pos.dist(e.ph.p0) > 1e-3)
    }

    /// Gap between the occupied grounds of bodies a and b (`occ`), and a's way out of b.
    pub fn occ_gap_axis(&self, a: usize, b: usize) -> (f32, V2) {
        crate::geom::occ_gap_axis(&self.occ(a), &self.occ(b))
    }

    /// Whether body i may use its fastest gait (the run; the gallop for horse) this tick: fleeing,
    /// charging, pursuing, evading, rampaging, feigning flight, recoiling, or ordered at the run.
    fn fast_gait(&self, i: usize) -> bool {
        let e = &self.els[i];
        (e.state.fleeing() && !e.feigning) || matches!(e.act, Act::Charging | Act::Pursuing | Act::Evading | Act::Rampage) || e.mode == Mode::Feint || e.pace >= 2 || e.recoil || e.phs.crowded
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
            // the tail of a passage: a body still in another's ground when its relief ends keeps
            // passing until it is clear (else it is caught inside the line it was passing, unable
            // to step out through the bodies on either side of the interval)
            let was = self.els[i].ph.passing0 || self.els[i].phs.tail;
            let tail = formed && !self.passing_base(i) && was && self.on_formed_ground(i).is_some();
            self.els[i].phs.tail = tail;
            if !tail {
                self.els[i].phs.tail_dir = V2::ZERO;
            }
            let passing0 = formed && self.passing_lines(i);
            if passing0 {
                self.els[i].phs.passed_t = self.t;
            }
            let occ0 = formed || self.occ_body(i);
            let e = &mut self.els[i];
            e.phs.last_net = e.pos - e.ph.p0;
            e.phs.last_march = e.ph.causes & Cause::March as u32 != 0;
            e.phs.last_moving = e.act == crate::world::Act::Moving;
            e.phs.marched = e.ph.causes & Cause::March as u32 != 0 && e.pos.dist(e.ph.p0) > 1e-3;
            e.ph = crate::phys::PhysTick { p0: e.pos, cap: -1.0, causes: 0, present0: e.present, formed0: occ0, fleeing0: e.state.fleeing(), w0: e.width, d0: e.depth, f0: e.facing, passing0 };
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
        let l0 = l;
        let l = self.ground_len(i, dir, l);
        let l = if self.tun.map_edge_k > 0.0 { self.edge_len(i, dir, l) } else { l };
        if crate::dbg_env("BSIM_DEBUG_DISP_EL").map(|n| self.els[i].name.contains(n)).unwrap_or(false) {
            eprintln!("displace t={:.0} {} want {:.2} budget_s {:.2} collide {:.2} ground {:.2}", self.t, self.els[i].name, len, s, l0, l);
        }
        if l <= 0.0 {
            return V2::ZERO;
        }
        // (lattice_k 3) a formed body moves by its cells: they are moved and resolved against its
        // formed friends' cells and the ground, and the frame follows them by the achieved move
        // (lattice.md 5a step 2)
        if self.lat_body(i) {
            let march = cause == Cause::March;
            let (achieved, cells, _) = self.resolve_displacement(i, dir * l, march);
            let follow = march && self.ordered_march(i);
            if follow {
                // A slide can be safe even when the original heading is
                // blocked. Check the resulting vector before committing
                // either the frame or the cells. Projecting it back onto
                // the proposed direction would reintroduce blocked travel.
                let travel = achieved.len();
                if travel < 1e-5 || achieved.dot(dir) <= 0.0 || travel > l + 1e-3
                    || (r + achieved).len() > budget.max(r.len()) + 1e-3 {
                    return V2::ZERO;
                }
                if (achieved - dir * l).len2() > 1e-6 {
                    let actual = achieved * (1.0 / travel);
                    if self.collide_len(i, actual, travel) + 1e-3 < travel
                        || self.ground_len(i, actual, travel) + 1e-3 < travel
                        || (self.tun.map_edge_k > 0.0 && self.edge_len(i, actual, travel) + 1e-3 < travel)
                    {
                        return V2::ZERO;
                    }
                }
                self.commit_cells(i, achieved, &cells);
                self.els[i].pos += achieved;
                self.els[i].ph.causes |= cause as u32;
                return achieved;
            }
            self.commit_cells(i, achieved, &cells);
            // (the frame makes the cells' way along the step; where they bent round a friend the
            // frame follows them at the tick's end, as far as its box may go: lattice.rs fit_frame)
            let got = dir * achieved.dot(dir).clamp(0.0, l);
            // (the cells' move may turn off the step's line: still within the tick's pace)
            let r = self.els[i].pos - self.els[i].ph.p0;
            let got = if (r + got).len() > budget && got.len2() > 1e-12 {
                let (a, b, c) = (got.len2(), 2.0 * r.dot(got), r.len2() - budget * budget);
                let s = if c > 0.0 { if b < 0.0 { ((-b) / a).min(1.0) * 0.5 } else { 0.0 } } else { ((-b + (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a)).clamp(0.0, 1.0) };
                got * s
            } else {
                got
            };
            if got.len() < 1e-6 {
                return V2::ZERO;
            }
            let e = &mut self.els[i];
            e.pos += got;
            e.ph.causes |= cause as u32;
            return got;
        }
        let e = &mut self.els[i];
        e.pos += dir * l;
        e.ph.causes |= cause as u32;
        dir * l
    }

    /// (map_edge_k) How far body i can move along `dir` (up to `len`) without a formed body's centre
    /// passing the map edge. Bodies leaving the field (a Leave order, a broken army's general retreat
    /// under retreat_off_k) and fugitives are not held; a body already outside may only move back in.
    pub(crate) fn edge_len(&self, i: usize, dir: V2, len: f32) -> f32 {
        let e = &self.els[i];
        if len <= 0.0 || !self.formed_body(i) {
            return len;
        }
        let leaving = e.mode == crate::world::Mode::Leave || (self.tun.retreat_off_k > 0.0 && e.mode == crate::world::Mode::Withdraw && self.sides[e.side as usize].broken);
        if leaving {
            return len;
        }
        let (w, h) = (self.terrain.width, self.terrain.height);
        if !self.terrain.in_bounds(e.pos) {
            // outside: a step that takes it no further out is free
            let out = |p: V2| (-p.x).max(p.x - w).max(-p.y).max(p.y - h).max(0.0);
            return if out(e.pos + dir * len) <= out(e.pos) { len } else { 0.0 };
        }
        let mut m = len;
        for (p, d, hi) in [(e.pos.x, dir.x, w), (e.pos.y, dir.y, h)] {
            if d > 1e-6 {
                m = m.min(((hi - 0.5 - p) / d).max(0.0));
            } else if d < -1e-6 {
                m = m.min(((0.5 - p) / d).max(0.0));
            }
        }
        m
    }

    /// How far body i can move along `dir` (up to `len`) without its centre entering ground it cannot
    /// stand on (sea, cliff, a river: movement cost >= 99), unless it already stands on such ground
    /// (then any step is allowed: it is getting out). Off the map is the movement phase's affair.
    pub(crate) fn ground_len(&self, i: usize, dir: V2, len: f32) -> f32 {
        if len <= 0.0 {
            return len;
        }
        let e = &self.els[i];
        let mounted = self.reg.formations[e.form].mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
        let bad = |p: V2| self.terrain.in_bounds(p) && self.terrain.move_cost(p, e.kind, false, mounted, self.env.wet) >= 99.0;
        // (edge_ground_k) a formed body's ranks, not only its centre, are kept off a wall no man can
        // pass: its four corners and four edge midpoints may not step onto it (a point already on it
        // is free to move: it is getting out)
        if self.tun.edge_ground_k > 0.0 && self.formed_body(i) {
            let ob = e.obb();
            let mut offs: Vec<V2> = Vec::with_capacity(9);
            offs.push(V2::ZERO);
            for (a, b) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                offs.push(ob.fwd * (a * ob.hd) + ob.right * (b * ob.hw));
            }
            // only masonry no one passes (a wall: impassable and closed to horse) is held at the
            // footprint; water and cliff edges keep the centre test
            let wall = |p: V2| bad(p) && self.terrain.def_at(p).blocks_cav;
            let live: Vec<V2> = offs.into_iter().filter(|o| !wall(e.pos + *o)).collect();
            let any_bad = |m: f32| bad(e.pos + dir * m) || live.iter().any(|o| wall(e.pos + *o + dir * m));
            if live.is_empty() || !any_bad(len) {
                return len;
            }
            let (mut lo, mut hi) = (0.0f32, len);
            for _ in 0..10 {
                let m = 0.5 * (lo + hi);
                if any_bad(m) {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            return lo;
        }
        if bad(e.pos) || !bad(e.pos + dir * len) {
            return len;
        }
        let (mut lo, mut hi) = (0.0f32, len);
        for _ in 0..10 {
            let m = 0.5 * (lo + hi);
            if bad(e.pos + dir * m) {
                hi = m;
            } else {
                lo = m;
            }
        }
        lo
    }

    /// How far body i can move along `dir` (up to `len`) without its footprint entering a formed
    /// body it is clear of, or going deeper into one it already overlaps: a formed body (in the
    /// ranks, close order) stops at contact with any formed friend or enemy body; a fugitive only
    /// at a formed enemy body (it barges through friends, disordering them: `separate`). Bodies
    /// passing each other's line in a relief (`passing_lines`) go through each other's intervals.
    pub(crate) fn collide_len(&self, i: usize, dir: V2, len: f32) -> f32 {
        self.collide_len_by(i, dir, len).0
    }

    /// collide_len, and the body it stops at (None: the whole `len`, or no stop).
    pub(crate) fn collide_len_by(&self, i: usize, dir: V2, len: f32) -> (f32, Option<usize>) {
        let mut by: Option<usize> = None;
        let e = &self.els[i];
        let me_formed = self.formed_body(i);
        let me_flee = e.state.fleeing();
        // (fug_solid_k >= 2) a loose body stops at a formed enemy body (solid_for), whose ranks its men
        // cannot filter through as they do through friends
        let loose_k = !me_formed && !me_flee && self.tun.fug_solid_k >= 2.0 && self.loose_enemy_body(i);
        // (occ_k) an elephant or chariot body: its beasts stop at a friend's ground
        let me_beast = !me_formed && self.tun.occ_k > 0.0 && self.beast_body(i);
        if !me_formed && !me_flee && !loose_k && !me_beast {
            return (len, None); // loose bodies, batteries: their men filter through
        }
        let occ_i = if me_beast || self.tun.occ_k > 0.0 { Some(self.occ(i)) } else { None };
        let cur = Obb::new(e.pos, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        // (the grid was built before this tick's moves: allow for them)
        self.grid.query(e.pos, cur.radius() + len + 40.0, |j| nb.push(j));
        // (bodies come onto the field this tick are not in the grid yet)
        nb.extend(self.arrive_new.iter().map(|&j| j as u32));
        let mut l = len;
        let passing_i = self.passing_lines(i);
        let at = |m: f32| Obb::new(e.pos + dir * m, e.facing, e.width, e.depth);
        for &j in &nb {
            let j = j as usize;
            // (lattice_k 3) a step is held by formed friends' cells (cell_move), not by their boxes:
            // the body bends round a friend where its men do (a wheel and a change of formation
            // still keep off the friend's box: turn_room, footprint_room)
            if self.lat_pair(i, j) {
                continue;
            }
            if !self.solid_for(i, j, passing_i) {
                continue;
            }
            let o = &self.els[j];
            let j_beast = self.tun.occ_k > 0.0 && !self.formed_body(j) && self.beast_body(j);
            // (nothing to do if the whole swept path stays clear of it)
            let reach = 0.5 * ((e.width * e.width + e.depth * e.depth).sqrt() + (o.width * o.width + o.depth * o.depth).sqrt()) + 0.2;
            if crate::geom::dist_point_segment(o.pos, e.pos, e.pos + dir * l) > reach {
                continue;
            }
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
            // (occ_k) between a beast body and a friend, the ground the beasts stand on
            let lat = (me_beast || j_beast) && o.side == e.side;
            let occ_j = if lat { Some(self.occ(j)) } else { None };
            let gap_at = |m: f32| -> f32 {
                match (&occ_i, &occ_j) {
                    (Some(oi), Some(oj)) => {
                        let mut a = *oi;
                        a.b.c = e.pos + dir * m;
                        crate::geom::occ_sep(&a, oj)
                    }
                    _ => at(m).gap(&ob),
                }
            };
            let g0 = gap_at(0.0);
            let floor = g0.min(0.0);
            // (no creeping deeper into a body already overlapped: the numerical slack only at
            // contact)
            let tol = if g0 < 0.0 { 1e-6 } else { 1e-4 };
            // the first contact along the path, not only at its end: a long step (a gallop, 15 m in
            // a tick) would otherwise pass clean through a line two ranks deep. Sampled at a quarter
            // of the thinnest of the two footprints (of a beast's own ground), then bisected
            let thin = |k: usize, w: f32, d: f32| {
                let f = &self.reg.formations[self.els[k].form];
                if lat && f.elem_w > 0.0 { w.min(d).min(f.elem_w).min(f.elem_d) } else { w.min(d) }
            };
            let h = (0.25 * thin(i, e.width, e.depth).min(thin(j, o.width, o.depth))).max(0.25);
            let n = ((l / h).ceil() as usize).max(1);
            let mut prev = 0.0f32;
            let mut hit = false;
            for k in 1..=n {
                let m = l * k as f32 / n as f32;
                if gap_at(m) < floor - tol {
                    let (mut lo, mut hi) = (prev, m);
                    for _ in 0..10 {
                        let c = 0.5 * (lo + hi);
                        if gap_at(c) >= floor - tol {
                            lo = c;
                        } else {
                            hi = c;
                        }
                    }
                    l = lo;
                    by = Some(j);
                    hit = true;
                    break;
                }
                prev = m;
            }
            // (sweep_k) a box sliding obliquely past a friend's corner can enter it and be clear
            // again within one sample step: the samples see only the clear ends, and a shorter stop
            // set later by another body leaves this one inside the friend's ground. Between two
            // boxes the separating-axis gap along a straight path is the largest of terms
            // |a + b m| - c, a convex function of m, so its lowest point is found exactly by a
            // golden-section search and the first contact by bisection before it.
            if !hit && self.tun.sweep_k > 0.0 && occ_j.is_none() && l > 0.0 {
                let r = 0.618_034f32;
                let (mut a, mut b) = (0.0f32, l);
                for _ in 0..24 {
                    let (c1, c2) = (b - r * (b - a), a + r * (b - a));
                    if gap_at(c1) <= gap_at(c2) {
                        b = c2;
                    } else {
                        a = c1;
                    }
                }
                let mmin = 0.5 * (a + b);
                if gap_at(mmin) < floor - tol {
                    let (mut lo, mut hi) = (0.0f32, mmin);
                    for _ in 0..12 {
                        let c = 0.5 * (lo + hi);
                        if gap_at(c) >= floor - tol {
                            lo = c;
                        } else {
                            hi = c;
                        }
                    }
                    l = lo;
                    by = Some(j);
                }
            }
            if l <= 0.0 {
                return (0.0, Some(j));
            }
        }
        (l, by)
    }

    /// (lattice_k 3) Move body i's frame (not its cells) by `d`, toward where its cells stand: as
    /// far as `displace` would let the box go (the tick's pace, a body it may not enter, ground),
    /// formed friends excepted (their cells already hold this body's). Returns the move made.
    pub(crate) fn fit_frame(&mut self, i: usize, d: V2) -> V2 {
        let len = d.len();
        if len < 1e-6 || !self.els[i].present {
            return V2::ZERO;
        }
        let budget = self.tick_cap(i) * self.dt;
        let e = &self.els[i];
        let r = e.pos - e.ph.p0;
        let (a, b, c) = (d.len2(), 2.0 * r.dot(d), r.len2() - budget * budget);
        let s = if c > 0.0 {
            if b < 0.0 { ((-b) / a).min(1.0) * 0.5 } else { 0.0 }
        } else {
            ((-b + (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a)).clamp(0.0, 1.0)
        };
        let dir = d * (1.0 / len);
        let l = self.collide_len(i, dir, len * s);
        let l = self.ground_len(i, dir, l);
        let l = if self.tun.map_edge_k > 0.0 { self.edge_len(i, dir, l) } else { l };
        if l <= 0.0 {
            return V2::ZERO;
        }
        let e = &mut self.els[i];
        e.pos += dir * l;
        e.ph.causes |= Cause::Lattice as u32;
        dir * l
    }

    /// (lattice_k 3) Body i's way along `dir` at a defile: whether the ground `look` m ahead of
    /// its front is impassable under its flank file on the side of `perp()` and on the other side
    /// (its cells are held off it, lattice.rs `lattice_ground_hold`), with the ground ahead of its
    /// centre passable; (false, false) otherwise. `w` is the front to test.
    pub(crate) fn defile_sides(&self, i: usize, p: V2, dir: V2, w: f32, look: f32) -> (bool, bool) {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let mounted = f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
        let bad = |q: V2| self.terrain.in_bounds(q) && self.terrain.move_cost(q, e.kind, false, mounted, self.env.wet) >= 99.0;
        let fwd = V2::from_bearing(e.facing);
        if dir.dot(fwd) < 0.7 {
            return (false, false);
        }
        let hw = (0.5 * w - 0.5 * f.file_w.max(0.5)).max(0.0);
        let front = p + fwd * (0.5 * e.depth + look);
        if bad(front) || bad(p) {
            return (false, false);
        }
        (bad(front + fwd.perp() * hw), bad(front - fwd.perp() * hw))
    }

    fn defile_at(&self, i: usize, p: V2, dir: V2, w: f32, look: f32) -> bool {
        let (a, b) = self.defile_sides(i, p, dir, w, look);
        a || b
    }

    /// (lattice_k 3) A formed body held at a defile (`defile_at`: the march made under half its
    /// step and impassable ground ahead of a flank file, none ahead of its centre) doubles files
    /// into depth a rank at a time, the flank files falling in behind, so its front fits the
    /// passage (the evolutions of doubling the depth, Asclepiodotus, Tactics 10 [S]; a phalanx
    /// "forced to break up" at broken ground, Polybius 18.31.5-7 [S]); never narrower than deep
    /// (a column is another formation). Returns whether it deepened.
    pub(crate) fn defile_deepen(&mut self, i: usize, dir: V2, want: f32) -> bool {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        if f.files > 0.0 || f.all_round || e.form_left > 0.0 || !self.defile_at(i, e.pos, dir, e.width, want.max(1.0)) {
            return false;
        }
        let mut c = e.clone();
        c.ranks = e.ranks + 1.0;
        self.recompute_dims(&mut c);
        if c.width < c.depth {
            return false;
        }
        let (r0, w1, d1) = (e.ranks, c.width, c.depth);
        self.els[i].ranks = r0 + 1.0;
        if self.reshape_to(i, w1, d1, true) {
            self.els[i].phs.defile += 1.0;
            true
        } else {
            self.els[i].ranks = r0;
            false
        }
    }

    /// (lattice_k 3) A body that doubled its depth at a defile gives the ranks back, one at a time,
    /// once its wider front would stand clear of the impassable ground for twice its depth ahead.
    pub(crate) fn defile_restore(&mut self, i: usize) {
        let e = &self.els[i];
        if e.phs.defile < 1.0 || e.form_left > 0.0 {
            return;
        }
        let mut c = e.clone();
        c.ranks = (e.ranks - 1.0).max(1.0);
        self.recompute_dims(&mut c);
        let fwd = V2::from_bearing(e.facing);
        for k in 0..=4 {
            if self.defile_at(i, e.pos, fwd, c.width, k as f32 * 0.5 * c.depth) {
                return;
            }
        }
        let (r0, w1, d1) = (e.ranks, c.width, c.depth);
        self.els[i].ranks = c.ranks;
        if self.reshape_to(i, w1, d1, true) {
            self.els[i].phs.defile -= 1.0;
        } else {
            self.els[i].ranks = r0;
        }
    }

    /// Take back a move made this tick (a failed step off the map, a give-way step that found no room,
    /// a reshape edge that freed nothing): body i goes back to `p`, and its tick's causes to `causes`
    /// when given. With `displace` and the two below, the only doors through which a body's position
    /// changes (lattice.md 5a step 1), so the cells can follow every move. (The direct writes that
    /// still follow each call write the same value; they go when the revert guard's 3-day window
    /// over their lines passes, 2026-12-06.)
    pub(crate) fn move_undo(&mut self, i: usize, p: V2, causes: Option<u32>) {
        let e = &mut self.els[i];
        e.pos = p;
        if let Some(c) = causes {
            e.ph.causes = c;
        }
    }

    /// A change of formation's step (reshape_step): the centre moves to `p` with the new footprint,
    /// already tested for room and within the tick's pace by the caller.
    pub(crate) fn move_reshape(&mut self, i: usize, p: V2) {
        self.els[i].pos = p;
    }

    /// A body not yet on the field (a command's layout before it arrives) is placed freely.
    pub(crate) fn move_unplaced(&mut self, i: usize, delta: V2) {
        self.els[i].pos += delta;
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

    /// (step_room_k) How far body i's march step can go along `dir` (up to `len`) by the step's own
    /// test, `displace`: stopped at contact with a body it may not enter anywhere along the path
    /// (collide_len, swept), then held off ground its ranks cannot stand on (ground_len,
    /// edge_ground_k). Also whether a formed friend made the stop (Some(true)), an enemy
    /// (Some(false)), or the ground (None, when shorter than `len`).
    pub(crate) fn step_room(&self, i: usize, dir: V2, len: f32) -> (f32, Option<bool>) {
        let (l, by) = self.collide_len_by(i, dir, len);
        let g = self.ground_len(i, dir, l);
        match by {
            _ if g < l => (g, None),
            Some(j) => (l, Some(self.els[j].side == self.els[i].side)),
            None => (l, None),
        }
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
        nb.extend(self.arrive_new.iter().map(|&j| j as u32));
        let passing_i = self.passing_lines(i);
        // (occ_k) an elephant or chariot body wheels its beasts only where they have room among
        // friends, and a formed body wheels through a beast line's intervals
        let occ = self.tun.occ_k > 0.0;
        let me_beast = occ && !self.formed_body(i) && self.beast_body(i);
        let (mut oc, mut on) = (self.occ(i), self.occ(i));
        oc.b = cur;
        on.b = new;
        !nb.iter().any(|&j| {
            let j = j as usize;
            if !self.solid_for(i, j, passing_i) {
                return false;
            }
            let o = &self.els[j];
            let j_beast = occ && !self.formed_body(j) && self.beast_body(j);
            if new.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                return false;
            }
            if (me_beast || j_beast) && o.side == e.side {
                let oj = self.occ(j);
                return crate::geom::occ_sep(&on, &oj) < crate::geom::occ_sep(&oc, &oj).min(0.0) - 1e-4;
            }
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
            new.gap(&ob) < cur.gap(&ob).min(0.0) - 1e-4
        })
    }

    /// Whether body i may take the footprint (pos, f, w, d): it enters no formed body it is clear of
    /// and goes no deeper into one it overlaps (as `turn_room`), except `skip`.
    fn footprint_room(&self, i: usize, pos: V2, f: f32, w: f32, d: f32, skip: usize) -> bool {
        let e = &self.els[i];
        let cur = Obb::new(e.pos, e.facing, e.width, e.depth);
        let new = Obb::new(pos, f, w, d);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, cur.radius().max(new.radius()) + 40.0, |j| nb.push(j));
        let passing_i = self.passing_lines(i);
        !nb.iter().any(|&j| {
            let j = j as usize;
            if j == skip || !self.solid_for(i, j, passing_i) {
                return false;
            }
            // (lat_mixed_k, lattice_k 3) a friend whose cells are its body: by its cells
            if self.tun.lat_mixed_k > 0.0 && self.lat_mixed(i, j) && self.lat_body(j) {
                return self.obb_cells_gap(j, &new) < self.obb_cells_gap(j, &cur).min(0.0) - 1e-4;
            }
            // a body of beasts or cars (elephants, chariots) by the ground its beasts stand on, as
            // the invariants judge it (`occ`): its box spans the intervals between them, so a body
            // inside that box re-forming onto a beast was 'no worse' by boxes (Gaugamela s4 under
            // pack_push_k: Immortals/Guard 2 reshaping 0.31 m onto the Indian elephants, 41 min)
            if self.beast_body(j) {
                let oj = self.occ(j);
                let g_new = crate::geom::occ_gap_axis(&self.occ_on(i, new), &oj).0;
                let g_cur = crate::geom::occ_gap_axis(&self.occ_on(i, cur), &oj).0;
                return g_new < g_cur.min(0.0) - 1e-4;
            }
            let o = &self.els[j];
            if new.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                return false;
            }
            let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
            new.gap(&ob) < cur.gap(&ob).min(0.0) - 1e-4
        })
    }

    /// Two formed friends standing inside each other, however shallowly, always draw apart (no
    /// deadlock). Each tick, for every such pair (bodies passing lines in a relief excepted), the
    /// overlap is taken out along the shortest way out (the minimum translation axis) at no more
    /// than the bodies' pace this tick (displace): the body not in hand contact first (a body locked
    /// with the enemy keeps its front, Polyb. 18.30.4), the two sharing it otherwise; what the one
    /// cannot make, because a third body stands at its back, the other makes, the locked one too
    /// (a side-step along its own front, which the enemy does not prevent). When both are wedged
    /// (a closed line on both sides), the one the overlap runs along the front of closes its files
    /// toward its far flank (men side-step into the file intervals, the body standing deeper on a
    /// narrower front: it opens the interval), at the walk; a body overlapped through its depth
    /// steps back or forward the same way, or failing that narrows too.
    /// `after_march`: called after this tick's march steps, when a loose body that did not march
    /// this tick has halted (see `uncrowd` below).
    pub(crate) fn resolve_friend_overlaps(&mut self, after_march: bool) {
        let n = self.els.len();
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        // (occ_k) elephant and chariot bodies too, by the ground their beasts stand on
        let lat = |w: &World, k: usize| !w.formed_body(k);
        let held = |w: &World, k: usize| w.holder(k);
        // (occ_k) a loose body of men crowded onto a formed friend's ranks, not marching through
        // them (`transit`), steps to where its men have room. After the march steps, a body that
        // did not march this tick has halted: it starts stepping out the same tick, not one tick
        // later (its march last tick is no passage now; Cannae s3 under the sourced melee rate,
        // the 145 m Velites 5 halting to shoot inside four hastati maniples could not walk out in
        // the single tick left before it counted as standing there)
        if self.tun.occ_k > 0.0 {
            for k in 0..n {
                let tr = if after_march {
                    let e = &self.els[k];
                    e.ph.causes & Cause::March as u32 != 0 && e.pos.dist(e.ph.p0) > 1e-3
                } else {
                    self.transit(k)
                };
                // (men getting out of the way of their own ranks do so at the run)
                let c = self.loose_men(k) && !tr && self.loose_crowded(k);
                if c && !self.els[k].phs.crowded {
                    // (the tick's cap raised to the run; never lowered within a tick)
                    let old = self.els[k].ph.cap;
                    self.els[k].phs.crowded = true;
                    self.els[k].ph.cap = -1.0;
                    let now = self.tick_cap(k);
                    self.els[k].ph.cap = now.max(old);
                } else if !c && self.els[k].phs.crowded {
                    let cap = self.tick_cap(k);
                    self.els[k].phs.crowded = false;
                    self.els[k].ph.cap = cap;
                }
                if c {
                    self.uncrowd(k);
                }
            }
        }
        for a in 0..n {
            if !held(self, a) || self.passing_base(a) {
                continue;
            }
            let ea = &self.els[a];
            let oa = Obb::new(ea.pos, ea.facing, ea.width, ea.depth);
            nb.clear();
            self.grid.query(ea.pos, oa.radius() + 40.0, |j| nb.push(j));
            for &b in &nb {
                let b = b as usize;
                if b <= a || self.els[b].side != ea.side || !held(self, b) || self.passing_base(b) {
                    continue;
                }
                let eb = &self.els[b];
                if oa.surely_clear_of(eb.pos, eb.width, eb.depth, 0.0) {
                    continue;
                }
                // (lattice_k 3) two formed friends whose cells are their bodies: only whether their cells
                // overlap by more than CELL_SETTLE is asked, and the first cell pair that does answers it
                // (lattice.rs lattice_gap_below; the same answer as the gap below)
                if !lat(self, a) && !lat(self, b) && self.lat_pair(a, b) {
                    if self.lattice_gap_below(a, b, crate::lattice::CELL_SETTLE) {
                        pairs.push((a, b));
                    }
                    continue;
                }
                let g = if lat(self, a) || lat(self, b) { self.occ_gap_axis(a, b).0 } else { oa.gap(&Obb::new(eb.pos, eb.facing, eb.width, eb.depth)) };
                // (lattice_k 3) two formed friends are apart where their cells are
                let g = if !lat(self, a) && !lat(self, b) && self.lat_pair(a, b) { self.lattice_gap(a, b, V2::ZERO) } else { g };
                // (shallower than CELL_SETTLE the lattice step parts their cells itself)
                let g = if !lat(self, a) && !lat(self, b) && self.lat_pair(a, b) { g + crate::lattice::CELL_SETTLE } else { g };
                let g = if !lat(self, a) && !lat(self, b) && self.lat_mixed(a, b) { self.mixed_gap(a, b) + crate::lattice::CELL_SETTLE } else { g };
                if g < 0.0 {
                    pairs.push((a, b));
                }
            }
        }
        // (just clear: give_way, at the bodies' own pace, then keeps its contact clearance)
        const CLEAR: f32 = 0.02;
        // a body in the tail of a passage of lines walks on out of the line it stands in, by the
        // shortest way clear of every friend round it (through the interval, forward or back; its
        // own fronts and those of the bodies it stands in are the ways tried, each walked out in
        // 1 m steps against every formed friend within reach, so a way that leads into the next
        // body of the line is seen to be long)
        for t in 0..n {
            if !self.els[t].phs.tail || !self.formed_body(t) {
                continue;
            }
            let e = &self.els[t];
            let me = Obb::new(e.pos, e.facing, e.width, e.depth);
            nb.clear();
            self.grid.query(e.pos, me.radius() + 160.0, |j| nb.push(j));
            let friends: Vec<Obb> = nb.iter().map(|&j| j as usize).filter(|&j| j != t && self.els[j].side == e.side && self.formed_body(j)).map(|j| {
                let o = &self.els[j];
                Obb::new(o.pos, o.facing, o.width, o.depth)
            }).collect();
            let over: Vec<&Obb> = friends.iter().filter(|ob| me.gap(ob) < 0.0).collect();
            if over.is_empty() {
                continue;
            }
            let mut dirs = vec![me.fwd, -me.fwd, me.right, -me.right];
            for ob in &over {
                dirs.extend([ob.fwd, -ob.fwd, ob.right, -ob.right]);
            }
            let need = |d: V2| -> f32 {
                (1..=120).map(|k| k as f32).find(|&s| {
                    let at = Obb::new(e.pos + d * s, e.facing, e.width, e.depth);
                    friends.iter().all(|ob| at.surely_clear_of(ob.c, 2.0 * ob.hw, 2.0 * ob.hd, 0.0) || at.gap(ob) >= 0.0)
                }).unwrap_or(f32::INFINITY)
            };
            let mut ways: Vec<(f32, V2)> = dirs.into_iter().map(|d| (need(d), d)).collect();
            ways.sort_by(|x, y| x.0.total_cmp(&y.0));
            // (the way it took is kept while it is not clearly longer: no swinging between two)
            let kept = e.phs.tail_dir;
            if kept.len2() > 0.5 {
                let nk = need(kept);
                if nk <= ways[0].0 + 2.0 {
                    ways.insert(0, (nk, kept));
                }
            }
            let walk = self.reg.unit_types[e.ut].walk;
            // one way blocked (an enemy, impassable ground): the next
            self.els[t].phs.tail_dir = V2::ZERO;
            for (len, d) in ways {
                if !len.is_finite() {
                    break;
                }
                let got = self.displace(t, d * (len + CLEAR).min(walk * self.dt), Cause::GiveWay);
                if got.len() > 1e-3 {
                    self.els[t].phs.tail_dir = d;
                    break;
                }
            }
        }
        for (a, b) in pairs {
            if self.els[a].phs.tail || self.els[b].phs.tail {
                continue;
            }
            let beasts = lat(self, a) || lat(self, b);
            let gap = |w: &World| {
                if beasts {
                    return w.occ_gap_axis(a, b);
                }
                let (ea, eb) = (&w.els[a], &w.els[b]);
                let (g, ax) = Obb::new(ea.pos, ea.facing, ea.width, ea.depth).gap_axis(&Obb::new(eb.pos, eb.facing, eb.width, eb.depth));
                // (lattice_k 3) formed friends are apart where their cells are: the boxes' axis is
                // the way out, the cells' overlap how far (the boxes' would walk them on after
                // their men stand clear)
                if w.lat_pair(a, b) { (w.lattice_gap(a, b, V2::ZERO) + crate::lattice::CELL_SETTLE, ax) } else { (g, ax) }
            };
            // (lattice_k 3) a formed body whose cells are its body and a square: the cells against the box
            let gap = |w: &World| {
                let (g, ax) = gap(w);
                if !beasts && w.lat_mixed(a, b) { (w.mixed_gap(a, b) + crate::lattice::CELL_SETTLE, ax) } else { (g, ax) }
            };
            let (g, ax) = gap(self);
            if g >= 0.0 {
                continue;
            }
            let locked = |w: &World, k: usize| w.els[k].melee_any || !w.els[k].contacts.is_empty();
            // ax is a's way out of b; b's is -ax
            let (la, lb) = (locked(self, a), locked(self, b));
            let order: [(usize, V2, f32); 3] = match (la, lb) {
                (true, false) => [(b, -ax, 1.0), (a, ax, 1.0), (b, -ax, 1.0)],
                (false, true) => [(a, ax, 1.0), (b, -ax, 1.0), (a, ax, 1.0)],
                _ => [(a, ax, 0.5), (b, -ax, 1.0), (a, ax, 1.0)],
            };
            for (k, dir, share) in order {
                let (g, _) = gap(self);
                if g >= 0.0 {
                    break;
                }
                let walk = self.reg.unit_types[self.els[k].ut].walk;
                let want = ((CLEAR - g) * share).min(walk * self.dt);
                self.displace(k, dir * want, Cause::GiveWay);
            }
            let (g, ax) = gap(self);
            if g >= 0.0 {
                continue;
            }
            if beasts {
                // (occ_k) beasts among friends' elements (a beast in the interval between two cars, a
                // body between two beasts): the shortest way out of one element can lead into the
                // next, so the ways along the two bodies' fronts and depths are walked out in 0.5 m
                // steps and the shortest clear one taken, at the walk, by the body not in hand contact
                // first (as above)
                let (ea, eb) = (&self.els[a], &self.els[b]);
                let (fa, fb) = (V2::from_bearing(ea.facing), V2::from_bearing(eb.facing));
                let dirs = [ax, fa, -fa, fa.perp(), -fa.perp(), fb, -fb, fb.perp(), -fb.perp()];
                let movers: [(usize, f32); 2] = if la && !lb { [(b, -1.0), (a, 1.0)] } else { [(a, 1.0), (b, -1.0)] };
                let other = |k: usize| if k == a { b } else { a };
                'mv: for (k, _) in movers {
                    let ok = self.occ(other(k));
                    let p0 = self.els[k].pos;
                    // (a way is clear when it leads out of the other body without going deeper into
                    // any other friend that holds its ground)
                    let ek = &self.els[k];
                    let mut near: Vec<u32> = Vec::with_capacity(32);
                    self.grid.query(p0, ek.obb().radius() + 60.0, |j| near.push(j));
                    let others: Vec<(crate::geom::Occ, f32)> = near
                        .iter()
                        .map(|&j| j as usize)
                        .filter(|&j| j != k && j != other(k) && self.els[j].side == ek.side && self.holder(j) && !self.passing_lines(j) && self.occ_pair(k, j))
                        .map(|j| {
                            let oj = self.occ(j);
                            (oj, crate::geom::occ_sep(&self.occ(k), &oj).min(0.0))
                        })
                        .collect();
                    // (the whole way, not only its end, keeps out of the others: the body walks it)
                    let way = |d: V2| -> Option<f32> {
                        for n in 1..=60 {
                            let s = n as f32 * 0.5;
                            let at = self.occ_at(k, p0 + d * s);
                            if !others.iter().all(|(oj, g0)| at.b.surely_apart_obb(&oj.b, 0.0) || crate::geom::occ_sep(&at, oj) >= g0 - 1e-4) {
                                return None;
                            }
                            if crate::geom::occ_gap_axis(&at, &ok).0 >= 0.0 {
                                return Some(s);
                            }
                        }
                        None
                    };
                    let mut ways: Vec<(f32, V2)> = dirs.iter().filter_map(|&d| way(d).map(|s| (s, d))).collect();
                    ways.sort_by(|x, y| x.0.total_cmp(&y.0));
                    let walk = self.reg.unit_types[self.els[k].ut].walk;
                    if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                        eprintln!("occ t={:.0} {} out of {} g {:.2} ways {:?}", self.t, self.els[k].name, self.els[other(k)].name, g, ways.iter().take(3).map(|w| (w.0, w.1.x, w.1.y)).collect::<Vec<_>>());
                    }
                    for (len, d) in ways {
                        let got = self.displace(k, d * (len + CLEAR).min(walk * self.dt), Cause::GiveWay).len();
                        if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                            eprintln!("   moved {:.2}", got);
                        }
                        if got > 1e-3 {
                            break 'mv;
                        }
                    }
                }
                // (wedged among friends: a formed partner closes its files away from the beast, below)
                let (g, _) = gap(self);
                if g >= 0.0 || !(self.formed_body(a) || self.formed_body(b)) {
                    continue;
                }
            }
            let (g, ax) = gap(self);
            // both wedged: one closes its files (or its ranks) away from the other
            for (k, out) in [(a, ax), (b, -ax)] {
                if !self.formed_body(k) {
                    continue;
                }
                let e = &self.els[k];
                let walk = self.reg.unit_types[e.ut].walk;
                let step = ((CLEAR - g) * 1.0).min(walk * self.dt);
                let fwd = V2::from_bearing(e.facing);
                let along_front = out.dot(fwd).abs() < 0.7;
                // narrower by `step`, the near flank drawn in and the men stepping in behind (the
                // far flank and the front stay), or, overlapped through its depth, shallower by
                // `step`, the near ranks closing up and the files spreading to both flanks
                let (w1, d1, mv) = if along_front {
                    let w1 = e.width - step;
                    let d1 = e.depth * e.width / w1;
                    (w1, d1, out * (0.5 * step) - fwd * (0.5 * (d1 - e.depth)))
                } else {
                    let (mut d1, mut st) = (e.depth - step, step);
                    // (wedge_depth_k) no shallower than one doubling of the front, nor a rank
                    if self.tun.wedge_depth_k > 0.0 {
                        let rd = self.reg.formations[e.form].rank_d;
                        let floor = rd.max(0.5 * e.ranks.max(1.0) * rd);
                        if d1 < floor {
                            if floor >= e.depth - 1e-3 {
                                continue;
                            }
                            (d1, st) = (floor, e.depth - floor);
                        }
                    }
                    (e.width * e.depth / d1.max(1e-3), d1, out * (0.5 * st))
                };
                // (no narrower than deep -- a column is another formation -- nor under a rank)
                // (... nor to no width at all: a remnant narrower than the step went negative, both
                // w1 and d1 below zero passing the w1 < d1 test -- Pharsalus s2, a 4-man horse body)
                if w1 < 1.0 || (along_front && w1 < d1) || (!along_front && d1 < 1.0) {
                    continue;
                }
                {
                    let travel = self.tick_cap(k) * self.dt;
                    let e = &self.els[k];
                    let (w1, d1, mv) = if self.tun.lattice_k >= 4.0 && !along_front && w1 > e.width {
                        let Some(shape) = paced_wedge(e.ph, e.obb(), out, (w1, d1, mv), travel) else { continue };
                        shape
                    } else {
                        (w1, d1, mv)
                    };
                    if (e.pos + mv).dist(e.ph.p0) > travel {
                        continue;
                    }
                    let p1 = e.pos + mv;
                    let f = e.facing;
                    let room = self.footprint_room(k, p1, f, w1, d1, usize::MAX);
                    if room {
                        // (the near flank's men walk `step`; the centre moves half that)
                        self.move_reshape(k, p1);
                        let e = &mut self.els[k];
                        e.pos = p1;
                        if crate::dbg_env("BSIM_DEBUG_DIMS").map_or(false, |n| e.name == n) { eprintln!("DIMS t={:.0} wedge {:.1}x{:.1} -> {:.1}x{:.1} ranks {:.2}", self.t, e.width, e.depth, w1, d1, e.ranks); }
                        e.width = w1;
                        e.depth = d1;
                        e.ph.causes |= Cause::Reshape as u32;
                        break;
                    }
                }
            }
        }
    }

    /// Give body i the footprint w x d about its centre, if that does not enter a formed body it is
    /// clear of or go deeper into one it overlaps (`formed_as`: whether the body counts as formed
    /// in its new footprint). Where the new footprint is blocked, the body first edges away from
    /// what blocks it, within its pace this tick (as a battalion deploying beside another dresses
    /// away from it). Returns whether the footprint was taken.
    pub(crate) fn reshape_to(&mut self, i: usize, w: f32, d: f32, formed_as: bool) -> bool {
        if crate::dbg_env("BSIM_DEBUG_DIMS").map_or(false, |n| self.els[i].name == n) && ((w - self.els[i].width).abs() > 0.5 || (d - self.els[i].depth).abs() > 0.3) { eprintln!("DIMS t={:.0} reshape_to {:.1}x{:.1} -> {:.1}x{:.1} ranks {:.2} form {} tgt {} fl {:.1}", self.t, self.els[i].width, self.els[i].depth, w, d, self.els[i].ranks, self.els[i].form, self.els[i].form_target, self.els[i].form_left); }
        // (occ_k) beasts re-dressing their line (closing on a fallen beast's interval, a change of
        // formation) take their new places only where these keep off their friends' ground
        if self.tun.occ_k > 0.0 && self.beast_body(i) && (w != self.els[i].width || d != self.els[i].depth) {
            let e = &self.els[i];
            let cur = self.occ(i);
            let mut new = cur;
            new.b = Obb::new(e.pos, e.facing, w, d);
            let f = &self.reg.formations[e.form];
            new.nu = (w / f.file_w.max(0.1)).round().max(1.0) as u32;
            new.nv = (d / f.rank_d.max(0.1)).round().max(1.0) as u32;
            let mut nb: Vec<u32> = Vec::with_capacity(32);
            self.grid.query(e.pos, new.b.radius().max(cur.b.radius()) + 5.0, |j| nb.push(j));
            let blocked = nb.iter().map(|&j| j as usize).any(|j| {
                j != i && self.els[j].side == e.side && self.holder(j) && !self.passing_lines(j) && {
                    let oj = self.occ(j);
                    crate::geom::occ_sep(&new, &oj) < crate::geom::occ_sep(&cur, &oj).min(0.0) - 1e-4
                }
            });
            if blocked {
                return false;
            }
        }
        let e = &self.els[i];
        // (a loose body closing its files into close order takes up ground it did not hold: that
        // is checked even when the new footprint is smaller)
        let closing_up = formed_as && !self.formed_body(i);
        // (fug_solid_k) a fugitive crowd spreads only where it enters no formed enemy body; (>= 2)
        // nor does a body not in close order (a battery limbering, skirmishers extending)
        let fug = !formed_as && (self.tun.fug_solid_k > 0.0 && self.fugitive_crowd(i) || self.tun.fug_solid_k >= 2.0 && self.loose_enemy_body(i));
        if !(formed_as || fug) || !e.present || (!closing_up && w <= e.width + 1e-4 && d <= e.depth + 1e-4) {
            let e = &mut self.els[i];
            e.width = w;
            e.depth = d;
            return true;
        }
        // (the edge is kept only where it leaves the new footprint less deep in what blocks it: a
        // body wedged between two friends otherwise edges off one and back off the other tick
        // after tick, never taking its footprint -- Waterloo s1, the 3/95th square 0.83 m to and
        // fro every tick for half an hour)
        let mut before: Option<(V2, u32, f32)> = None;
        for attempt in 0..2 {
            let e = &self.els[i];
            let cur = Obb::new(e.pos, e.facing, e.width, e.depth);
            let new = Obb::new(e.pos, e.facing, w, d);
            let mut nb: Vec<u32> = Vec::with_capacity(32);
            self.grid.query(e.pos, new.radius() + 40.0, |j| nb.push(j));
            let passing_i = self.passing_lines(i);
            let mut out = V2::ZERO;
            let mut blocked = false;
            let mut pen = 0.0f32;
            for &j in &nb {
                let j = j as usize;
                // (a body closing up into close order is judged as the formed body it becomes)
                let solid = if closing_up && !self.formed_body(i) {
                    let enemy = self.els[j].side != e.side;
                    j != i
                        && (self.formed_body(j) && !(!enemy && (passing_i || self.passing_lines(j)))
                            || self.tun.fug_solid_k > 0.0 && enemy && self.fugitive_crowd(j)
                            || self.tun.fug_solid_k >= 2.0 && enemy && self.loose_enemy_body(j))
                } else {
                    self.solid_for(i, j, passing_i)
                };
                if !solid {
                    continue;
                }
                // (lat_mixed_k, lattice_k 3) a friend whose cells are its body: this body's new
                // footprint against those cells, not the friend's box (its fit); the way out is the
                // boxes' axis (a square widening onto a horse remnant whose cells stood 4-12 m before
                // its box, Waterloo s1 Brunswick Leib Bn / 1st Life Guards t 18390)
                if self.tun.lat_mixed_k > 0.0 && self.lat_mixed(i, j) && self.lat_body(j) {
                    let gn = self.obb_cells_gap(j, &new);
                    let floor = if closing_up { 0.0 } else { self.obb_cells_gap(j, &cur).min(0.0) };
                    if gn < floor - 1e-4 {
                        let o = &self.els[j];
                        let (_, ax) = new.gap_axis(&Obb::new(o.pos, o.facing, o.width, o.depth));
                        blocked = true;
                        out += ax * (0.5 - gn);
                        pen += floor - gn;
                    }
                    continue;
                }
                let o = &self.els[j];
                if new.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                    continue;
                }
                // (reshape_occ_k) a friend's body of beasts or cars by the ground its beasts stand on
                // (`occ`), as the invariants judge the pair: its box spans the intervals between the
                // beasts, so a box test let a body narrowing and deepening step onto a beast
                // (Gaugamela s1 with axis_keep_k, t 5680: Immortals/Guard 2, 109 -> 80 m wide,
                // onto Indian elephants (15), -2.1 m)
                if self.tun.reshape_occ_k > 0.0 && self.tun.occ_k > 0.0 && o.side == e.side && self.beast_body(j) {
                    let oj = self.occ(j);
                    let (gn, ax) = crate::geom::occ_gap_axis(&self.occ_on(i, new), &oj);
                    let floor = if closing_up { 0.0 } else { crate::geom::occ_gap_axis(&self.occ_on(i, cur), &oj).0.min(0.0) };
                    if gn < floor - 1e-4 {
                        blocked = true;
                        out += ax * (0.5 - gn);
                        pen += floor - gn;
                    }
                    continue;
                }
                let ob = Obb::new(o.pos, o.facing, o.width, o.depth);
                let (gn, ax) = new.gap_axis(&ob);
                let floor = if closing_up { 0.0 } else { cur.gap(&ob).min(0.0) };
                if gn < floor - 1e-4 {
                    blocked = true;
                    out += ax * (0.5 - gn);
                    pen += floor - gn;
                }
            }
            if !blocked {
                let e = &mut self.els[i];
                e.width = w;
                e.depth = d;
                return true;
            }
            if attempt == 1 {
                if let Some((p, c, pen0)) = before {
                    if self.tun.reshape_edge_k > 0.0 && pen >= pen0 - 1e-3 {
                        self.move_undo(i, p, Some(c));
                        let e = &mut self.els[i];
                        e.pos = p;
                        e.ph.causes = c;
                    }
                }
                return false;
            }
            if out.len() < 1e-4 {
                return false;
            }
            before = Some((self.els[i].pos, self.els[i].ph.causes, pen));
            self.displace(i, out, Cause::Reshape);
        }
        false
    }

    /// When two pursuers ride back during movement, neither is in the grid for the lattice
    /// to find the pair. Stage close returns until the first is in the grid next tick.
    pub(crate) fn return_clear(&self, i: usize, earlier: &[usize]) -> bool {
        if !self.arrival_clear(i) {
            return false;
        }
        let e = &self.els[i];
        if earlier.is_empty() || self.tun.return_fix_k <= 0.0 || self.tun.lattice_k < 3.0
            || e.kind == Kind::Artillery || e.men <= 0.0 || e.state.out() || e.state.fleeing() {
            return true;
        }
        // The returning body is still off the field, so formed_body and loose_men exclude it.
        let f = &self.reg.formations[e.form];
        let formed = f.formed_order() && !f.all_round;
        let loose = !f.formed_order() && f.elem_w > 0.0 && !matches!(e.kind, Kind::Elephant | Kind::Chariot);
        !earlier.iter().any(|&j| {
            let o = &self.els[j];
            if e.side != o.side {
                return false;
            }
            let other_formed = self.formed_body(j) && !self.reg.formations[o.form].all_round;
            if formed && other_formed {
                // Clear boxes on entry do not guarantee clearance as the lines wheel and
                // dress. Reserve room to turn (Cynoscephalae, Roman cavalry 5 and 6).
                return e.pos.dist(o.pos) < e.obb().radius() + o.obb().radius();
            }
            // Screens normally filter through friends. Stage only overlapping entries.
            ((formed && self.loose_men(j)) || (loose && other_formed)) && e.obb().gap(&o.obb()) < 0.0
        })
    }

    /// Whether body e, waiting to come onto the field, has its ground clear: its footprint enters
    /// no formed body on the field (it is not itself formed: loose bodies and batteries filter on).
    pub(crate) fn arrival_clear(&self, e: usize) -> bool {
        let el = &self.els[e];
        let f = &self.reg.formations[el.form];
        // (occ_k) beasts and cars coming back onto the field stand on their own ground too, and
        // keep off a friend's beasts (Hydaspes s4: chariots and horse riding back from a pursuit
        // came on onto a chariot body of their own wing)
        let occ = self.tun.occ_k > 0.0;
        // (`beast_body` asks for a body on the field: this one is still off it)
        let beast_e = occ && matches!(el.kind, Kind::Elephant | Kind::Chariot) && el.men > 0.0 && f.elem_w > 0.0;
        if !(el.men > 0.0 && (f.formed_order() || beast_e) && el.kind != Kind::Artillery) || el.state.out() || el.state.fleeing() {
            return true;
        }
        let me = Obb::new(el.pos, el.facing, el.width, el.depth);
        // (the grid holds only bodies on the field, as of this tick's start; arrivals placed this
        // tick are checked directly)
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(el.pos, me.radius() + 40.0, |j| nb.push(j));
        let beast_j = |j: usize| occ && self.els[j].side == el.side && !self.formed_body(j) && self.beast_body(j);
        let solid = |j: usize| self.formed_body(j) || beast_j(j) || self.tun.fug_solid_k > 0.0 && self.els[j].side != el.side && self.fugitive_crowd(j);
        let blocks = |j: usize| {
            j != e
                && solid(j)
                && if (beast_e || beast_j(j)) && self.els[j].side == el.side {
                    self.occ_gap_axis(e, j).0 < 0.0
                } else {
                    me.gap(&Obb::new(self.els[j].pos, self.els[j].facing, self.els[j].width, self.els[j].depth)) < 0.0
                }
        };
        !nb.iter().any(|&j| blocks(j as usize)) && !self.arrive_new.iter().any(|&j| blocks(j))
    }

    /// The way out of the formed bodies whose ground body i stands on (the sum of the shortest ways
    /// out of each), or None when it stands clear. A fugitive that comes to a stop there walks out of
    /// it, and it does not re-form there: men cannot form their ranks inside another body's ranks.
    pub fn on_formed_ground(&self, i: usize) -> Option<V2> {
        self.on_ground_of(i, false)
    }

    /// As `on_formed_ground`, counting also other fugitive crowds (`with_fugitives`): men of two
    /// crowds mixed on one piece of ground cannot form ranks there until they have drawn apart.
    /// Whether a crowd of enemy fugitives stands inside body i (the fug_in test's boxes, 0.7 of
    /// each body's width and depth).
    pub fn enemy_fugitives_in(&self, i: usize) -> bool {
        let e = &self.els[i];
        let me = Obb::new(e.pos, e.facing, 0.7 * e.width, 0.7 * e.depth.max(1.0));
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, me.radius() + 60.0, |j| nb.push(j));
        nb.iter().any(|&j| {
            let o = &self.els[j as usize];
            o.side != e.side && self.fugitive_crowd(j as usize) && me.gap(&Obb::new(o.pos, o.facing, 0.7 * o.width, 0.7 * o.depth.max(1.0))) < 0.0
        })
    }

    pub fn on_ground_of(&self, i: usize, with_fugitives: bool) -> Option<V2> {
        let e = &self.els[i];
        if !e.present || e.state.out() {
            return None;
        }
        let me = Obb::new(e.pos, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(e.pos, me.radius() + 40.0, |j| nb.push(j));
        let mut out = V2::ZERO;
        let mut any = false;
        let occ = self.tun.occ_k > 0.0;
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            let fug = with_fugitives && o.state.fleeing() && o.side == e.side && o.men > 0.0 && o.present;
            // (occ_k) a friend's beasts hold their ground too, and a body of beasts re-forms only
            // where its beasts stand clear
            let beast_j = occ && o.side == e.side && !self.formed_body(j) && self.beast_body(j);
            if j == i || !(self.formed_body(j) || fug || beast_j) {
                continue;
            }
            if me.surely_clear_of(o.pos, o.width, o.depth, 0.0) {
                continue;
            }
            let lat = occ && (beast_j || matches!(e.kind, Kind::Elephant | Kind::Chariot)) && !fug;
            let (g, ax) = if lat { self.occ_gap_axis(i, j) } else { me.gap_axis(&Obb::new(o.pos, o.facing, o.width, o.depth)) };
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
        let Some(l) = crate::command::lead_of(&mut self.cmds[c]) else { return };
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
            let Some(l) = self.lead(c) else { continue };
            if !l.alive || l.pos == V2::ZERO {
                log.leader_prev[c] = None;
                continue;
            }
            // (a successor taking over the command is another man, where he stood: no jump)
            if let Some((name, p)) = log.leader_prev[c].as_ref().filter(|(n, _)| *n == l.spec.name) {
                let _ = name;
                let d = l.pos.dist(*p);
                if d > LEADER_GALLOP * dt * 1.001 + 1e-3 {
                    log.leader_viol += 1;
                    if log.leader_worst.is_empty() || log.leader_viol % 1000 == 1 {
                        log.leader_worst = format!("t={:.0} {} {:.0} m", self.t, l.spec.name, d);
                    }
                }
            }
            log.leader_prev[c] = Some((l.spec.name.clone(), l.pos));
        }
        // The sweep below compares different bodies. A line can also compress
        // its own cells as it bends around a neighbour (Cowpens militia).
        if self.tun.lattice_k > 0.0 && self.lat.start.len() == self.els.len() {
            let mut cells = Vec::new();
            for (i, e) in self.els.iter().enumerate() {
                if !self.lat.live[i] || self.lat.n[i] < 2 || !self.formed_body(i) || self.reg.formations[e.form].all_round {
                    continue;
                }
                log.self_overlap_eligible_ticks += 1;
                self.cell_obbs(i, &mut cells);
                let mut peak = 0.0f32;
                for (k, a) in cells.iter().enumerate() {
                    for b in &cells[k + 1..] {
                        if !a.surely_apart_obb(b, 0.0) {
                            peak = peak.max(-a.gap(b));
                        }
                    }
                }
                if peak > 0.25 {
                    log.self_overlap_ticks += 1;
                }
                if peak > log.self_overlap_max_m {
                    log.self_overlap_max_m = peak;
                    log.self_overlap_worst_at = format!("t={} #{} {}", self.t, i, e.name);
                }
            }
        }
        // 2-3. overlap: sweep over the bodies that stand on ground (formed, and open order by the
        // ground its elements stand on: `occ`) sorted by x
        let mut idx: Vec<(f32, f32, usize)> = (0..self.els.len()).filter(|&i| self.occ_body(i)).map(|i| {
            let e = &self.els[i];
            let r = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
            (e.pos.x - r, e.pos.x + r, i)
        }).collect();
        idx.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut fr: HashSet<(u32, u32)> = HashSet::new();
        let mut en: HashSet<(u32, u32)> = HashSet::new();
        let mut rl: HashSet<(u32, u32)> = HashSet::new();
        let mut st: std::collections::HashMap<(u32, u32), (f32, f32)> = std::collections::HashMap::new();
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
                let (g, both_formed) = match self.ground_pair(a, b) {
                    GroundPair::Clear => continue,
                    GroundPair::Exempt(why) => {
                        *log.exempt.entry(why.into()).or_default() += 1;
                        continue;
                    }
                    GroundPair::Ovl { g, both_formed } => (g, both_formed),
                };
                let key = (a.min(b) as u32, a.max(b) as u32);
                // any overlap, however shallow, must be resolved: two friends at a slight negative
                // gap that neither steps out of is a deadlock (STUCK_S)
                if g < -0.02 && ea.side == eb.side && !(self.passing_base(a) || self.passing_base(b)) {
                    let (mut t0, mut g0) = *log.stuck_since.get(&key).unwrap_or(&(self.t, g));
                    if self.t - t0 > STUCK_S && g - g0 >= STUCK_M {
                        // drawing apart: a new window
                        (t0, g0) = (self.t, g);
                    }
                    st.insert(key, (t0, g0));
                    // (a knot left by a passage of lines within the last RELIEF_KNOT_S, the bodies
                    // locked in the fight that followed: counted apart, see the movement report)
                    let relief_knot = [a, b].iter().any(|&k| self.els[k].phs.passed_t > 0.0 && self.t - self.els[k].phs.passed_t < RELIEF_KNOT_S);
                    if self.t - t0 > STUCK_S && relief_knot {
                        *log.exempt.entry("relief_knot".into()).or_default() += 1;
                    } else if self.t - t0 > STUCK_S && !matches!(log.pair_cause.get(&key).map(|s| s.as_str()), Some("initial")) {
                        log.friend_stuck += 1;
                        if log.friend_stuck % 200 == 1 {
                            let s = format!("stuck t={:.0} {} / {} gap {:.2} since {:.0} | {:?} {:?} | {:?} {:?}", self.t, ea.name, eb.name, g, t0, ea.mode, ea.act, eb.mode, eb.act);
                            log.note(s);
                        }
                    }
                }
                let viol = self.ground_viol(a, b, g, both_formed);
                if let GroundViol::Relief { xcross } = viol {
                    *log.exempt.entry("relief".into()).or_default() += 1;
                    if xcross {
                        *log.exempt.entry("relief_xcross".into()).or_default() += 1;
                    }
                    rl.insert(key);
                    continue;
                }
                if let GroundViol::Friend { cls, xcross, ovl90 } = viol {
                    if !log.prev_friend.contains(&key) {
                        let why = if self.tick <= 1 {
                            "initial".to_string()
                        } else if log.prev_relief.contains(&key) {
                            "relief_end".to_string()
                        } else {
                            self.onset_cause(a, b)
                        };
                        if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                            for k in [a, b] {
                                let e = &self.els[k];
                                eprintln!("onset t={:.0} {} p0 ({:.2},{:.2}) -> ({:.2},{:.2}) f {:.2}->{:.2} w {:.1}->{:.1} causes {} sep0 {:.2}", self.t, e.name, e.ph.p0.x, e.ph.p0.y, e.pos.x, e.pos.y, e.ph.f0.to_degrees(), e.facing.to_degrees(), e.ph.w0, e.width, cause_names(e.ph.causes), g);
                            }
                        }
                        if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                            let bg = Obb::new(ea.pos, ea.facing, ea.width, ea.depth).gap(&Obb::new(eb.pos, eb.facing, eb.width, eb.depth));
                            eprintln!("friend_gap t={:.0} {} / {} gap {:.2} box {:.2} lat_pair {}", self.t, ea.name, eb.name, g, bg, self.lat_pair(a, b));
                        }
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
                            *log.friend_cls.entry(cls.into()).or_default() += 1;
                            if xcross {
                                log.friend_xcross += 1;
                            }
                            if ovl90 {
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
                } else if viol == GroundViol::Enemy {
                    log.enemy_in += 1;
                    if !log.prev_enemy.contains(&key) {
                        let why = self.onset_cause(a, b);
                        if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                            for k in [a, b] {
                                let e = &self.els[k];
                                eprintln!("enemy_onset t={:.0} {} p0 ({:.2},{:.2}) -> ({:.2},{:.2}) f {:.2}->{:.2} w {:.1}->{:.1} causes {} {:?} {:?}", self.t, e.name, e.ph.p0.x, e.ph.p0.y, e.pos.x, e.pos.y, e.ph.f0.to_degrees(), e.facing.to_degrees(), e.ph.w0, e.width, cause_names(e.ph.causes), e.mode, e.act);
                            }
                        }
                        let s = format!("enemy t={:.0} {} / {} by {} gap {:.1}", self.t, ea.name, eb.name, why, g);
                        *log.enemy_onset.entry(why).or_default() += 1;
                        log.note(s);
                    }
                    en.insert(key);
                }
            }
        }
        // 4. fugitives inside a formed enemy body: the eval's rout_thru (fidelity.rs fid_sample),
        // every tick. A crowd of fugitives cannot run through a body of men standing in their
        // ranks: it goes round, is stopped against it and cut down, or surrenders.
        let mut fg: std::collections::HashMap<(u32, u32), String> = std::collections::HashMap::new();
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        for i in 0..self.els.len() {
            let e = &self.els[i];
            if !e.present || e.men <= 0.0 || !e.state.fleeing() {
                continue;
            }
            let me = Obb::new(e.pos, e.facing, 0.7 * e.width, 0.7 * e.depth.max(1.0));
            let mut inside = false;
            nb.clear();
            self.grid.query(e.pos, me.radius() + 60.0, |j| nb.push(j));
            for &j in &nb {
                let j = j as usize;
                let o = &self.els[j];
                if o.side == e.side || !self.formed_body(j) {
                    continue;
                }
                if me.gap(&Obb::new(o.pos, o.facing, 0.7 * o.width, 0.7 * o.depth.max(1.0))) >= 0.0 {
                    continue;
                }
                // a fugitive body in open order (skirmishers, a file of 3 m a man: `occ`) is judged as
                // the loose men are against friends (`loose_room`): a formed enemy fighting among them
                // stands in their intervals, and it is a fault only where the ground left to its men
                // (its box less the formed enemies standing in it) is too small for them (Pydna s1,
                // Light infantry (left) 5 in skirmish order, 57 x 52 m and 249 men, routed with
                // Paelignians 3, 25 x 25 m, standing in its box: 48 ticks counted by the box). A loose
                // body caught inside a larger formed one (that one's centre outside it) is still a fault.
                let fi = &self.reg.formations[e.form];
                if !fi.formed_order() && fi.elem_w > 0.0 {
                    let full = Obb::new(e.pos, e.facing, e.width, e.depth.max(1.0));
                    let mut free = e.width * e.depth.max(1.0) - e.men * fi.elem_w * fi.elem_d;
                    // (the formed enemies' ground inside its box, sampled on a 5 x 5 grid of each)
                    let mut cover_j = 0.0f32;
                    for &k in &nb {
                        let k = k as usize;
                        let ok = &self.els[k];
                        if ok.side == e.side || !self.formed_body(k) {
                            continue;
                        }
                        let ob = Obb::new(ok.pos, ok.facing, ok.width, ok.depth.max(1.0));
                        let mut n_in = 0u32;
                        for a in 0..5 {
                            for b in 0..5 {
                                let u = (a as f32 + 0.5) / 5.0 * 2.0 - 1.0;
                                let v = (b as f32 + 0.5) / 5.0 * 2.0 - 1.0;
                                if full.contains(ob.c + ob.right * (u * ob.hw) + ob.fwd * (v * ob.hd)) {
                                    n_in += 1;
                                }
                            }
                        }
                        let a_in = n_in as f32 / 25.0 * ok.width * ok.depth.max(1.0);
                        free -= a_in;
                        if k == j {
                            cover_j = a_in;
                        }
                    }
                    if cover_j > 0.0 && free >= 0.0 {
                        continue;
                    }
                }
                let key = (i as u32, j as u32);
                // (once per fugitive, however many bodies it stands in; the onset per pair)
                if !inside {
                    log.fug_in += 1;
                    inside = true;
                }
                let why = match log.prev_fug.get(&key) {
                    Some(w) => w.clone(),
                    None => {
                        let why = self.fug_onset_cause(i, j);
                        let s = format!("fug t={:.0} {} [{:?} {:?}] in {} [{:?} {:?}] by {}", self.t, e.name, e.state, e.act, o.name, o.mode, o.act, why);
                        *log.fug_onset.entry(why.clone()).or_default() += 1;
                        log.note(s);
                        why
                    }
                };
                *log.fug_ticks.entry(why.clone()).or_default() += 1;
                fg.insert(key, why);
            }
        }
        log.prev_fug = fg;
        log.pair_cause.retain(|k, _| fr.contains(k));
        log.prev_friend = fr;
        log.prev_enemy = en;
        log.prev_relief = rl;
        log.stuck_since = st;
        self.inv = Some(log);
    }

    /// What put fugitive f inside formed enemy body b this tick.
    fn fug_onset_cause(&self, f: usize, b: usize) -> String {
        let (ef, eb) = (&self.els[f], &self.els[b]);
        if !ef.ph.present0 || !eb.ph.present0 {
            return "arrive".into();
        }
        if !ef.ph.fleeing0 && ef.state.fleeing() {
            let g = Obb::new(ef.pos, ef.facing, ef.width, ef.depth).gap(&Obb::new(eb.pos, eb.facing, eb.width, eb.depth));
            let k = if g < -0.5 * ef.depth.min(eb.depth) { "deep" } else { "shallow" };
            let pre = format!("routed_{}_{}", if ef.ph.formed0 { "formed" } else { "loose" }, k);
            let g0 = Obb::new(ef.ph.p0, ef.ph.f0, ef.ph.w0, ef.ph.d0).gap(&Obb::new(eb.ph.p0, eb.ph.f0, eb.ph.w0, eb.ph.d0));
            let mut v = vec![pre, format!("g0{}", if g0 < -0.5 { "in" } else { "out" })];
            if ef.pos != ef.ph.p0 { v.push(format!("fug:{}", cause_names(ef.ph.causes))); }
            if ef.facing != ef.ph.f0 { v.push("fug:turn".into()); }
            if ef.width > ef.ph.w0 + 1e-3 || ef.depth > ef.ph.d0 + 1e-3 { v.push("fug:grow".into()); }
            if eb.pos != eb.ph.p0 { v.push(format!("frm:{}", cause_names(eb.ph.causes))); }
            if eb.facing != eb.ph.f0 { v.push("frm:turn".into()); }
            return v.join(" ");
        }
        if !eb.ph.formed0 {
            return "formed".into();
        }
        let mut v = Vec::new();
        if ef.ph.causes != 0 || ef.pos != ef.ph.p0 {
            v.push(format!("fug:{}", cause_names(ef.ph.causes)));
        }
        if ef.facing != ef.ph.f0 {
            v.push("fug:turn".into());
        }
        if ef.width > ef.ph.w0 + 1e-3 || ef.depth > ef.ph.d0 + 1e-3 {
            v.push("fug:grow".into());
        }
        if eb.ph.causes != 0 || eb.pos != eb.ph.p0 {
            v.push(format!("frm:{}", cause_names(eb.ph.causes)));
        }
        if eb.facing != eb.ph.f0 {
            v.push("frm:turn".into());
        }
        if eb.width > eb.ph.w0 + 1e-3 || eb.depth > eb.ph.d0 + 1e-3 {
            v.push("frm:grow".into());
        }
        if v.is_empty() { "none".into() } else { v.join(" ") }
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

#[cfg(test)]
mod wedge_tests {
    use super::*;

    #[test]
    fn spreading_flanks_share_the_tick_with_the_march() {
        // Cowpens Militia bn 2 widened from 130.9 to 150.2 m in two seconds.
        // Only its centre was within pace. Use those widths on flat ground.
        let start = PhysTick { w0: 130.9, d0: 1.5, ..Default::default() };
        let before = Obb::new(start.p0, start.f0, start.w0, start.d0);
        let now = Obb { c: before.fwd * 1.6, ..before };
        let area = start.w0 * start.d0;
        let request = |width: f32| {
            let depth = area / width;
            (width, depth, now.fwd * (0.5 * (start.d0 - depth)))
        };
        let travel = 3.0;
        let (w, d, shift) = paced_wedge(start, now, now.fwd, request(150.2), travel).unwrap();
        assert!(w > start.w0 && w < 150.2);
        assert!((w * d - area).abs() < 1e-4);
        let after = Obb::new(now.c + shift, start.f0, w, d);
        let farthest = before.corners().into_iter().zip(after.corners())
            .map(|(a, b)| a.dist(b)).fold(0.0f32, f32::max);
        assert!(farthest <= travel + 1e-4 && farthest > travel - 0.01);
        assert_eq!(paced_wedge(start, now, now.fwd, request(132.0), travel), Some(request(132.0)));
        assert!(paced_wedge(start, now, now.fwd, request(150.2), 1.6).is_none());
    }
}
