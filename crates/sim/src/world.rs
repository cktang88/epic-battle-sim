//! World state: elements (the sim atoms: companies / battalions / squadrons /
//! batteries / elephant groups), the command tree with named leaders,
//! message traffic, environment and history recording.

use crate::data::{Kind, Registry};
use crate::env::Env;
use crate::geom::{wrap_angle, Obb, V2};
use crate::rng::Rng;
use crate::scenario::*;
use crate::terrain::Terrain;
use crate::tuning::Tuning;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use crate::fmath::DetMath;

pub const NSEG: usize = 8;
type Inh = (Option<f32>, Option<f32>, Option<f32>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MState {
    Steady,
    Shaken,
    Wavering,
    Routing,
    Rallying,
    Broken,
    Surrendered,
    /// Off map / destroyed / dispersed.
    Gone,
}

impl MState {
    pub fn fleeing(self) -> bool {
        matches!(self, MState::Routing | MState::Broken)
    }
    pub fn out(self) -> bool {
        matches!(self, MState::Gone | MState::Surrendered)
    }
    pub fn code(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Mode {
    Hold,
    Move,
    Attack,
    Withdraw,
    Bombard,
    Skirmish,
    Feint,
    Leave,
    Rally,
}

/// How a command stands at one moment, for disposition checkpoints: where it faces, how wide a
/// front and how deep a formation it makes, and how far its bodies agree on their front. Measured
/// over its fighting, unrouted bodies, men-weighted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Disposition {
    /// men-weighted circular mean of the bodies' facings (radians, bearing convention: 0 = -y)
    pub facing: f32,
    /// circular standard deviation of those facings (radians): 0 = every body faces one way
    pub spread: f32,
    /// extent of the command across its mean facing (metres, outer edges of the end bodies)
    pub front: f32,
    /// extent of the command along its mean facing (metres, front edge to rear edge)
    pub depth: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Act {
    Idle,
    Moving,
    Firing,
    Charging,
    Melee,
    Pursuing,
    Evading,
    Milling,
    Fleeing,
    Lull,
    Rampage,
}

#[derive(Clone, Debug)]
pub struct Element {
    pub id: u32,
    pub name: String,
    pub side: u8,
    pub cmd: usize,
    pub ut: usize,
    pub kind: Kind,
    pub present: bool,
    // strength
    pub men0: f32,
    pub men: f32,
    pub killed: f32,
    pub wounded: f32,
    pub captured: f32,
    /// Survivors taken when this body laid down its arms. Included in
    /// captured, which also counts prisoners taken during pursuit.
    pub surrendered: f32,
    pub dispersed: f32,
    // geometry
    pub pos: V2,
    pub facing: f32,
    pub form: usize,
    pub ranks: f32,
    pub width: f32,
    pub depth: f32,
    pub form_target: usize,
    pub form_left: f32,
    pub seg: [f32; NSEG],
    /// Cells re-faced to meet threats off the front (docs/design/subunits.md phase 2): lateral
    /// segments counted from the [left, right] ends wheeled back to face that flank (0..NSEG,
    /// fractional while turning; left + right <= NSEG), and the fraction 0..1 of the rear ranks
    /// faced about. Up to four fronts at once: front, both flanks, rear (the orbis, BG 4.37, 5.33).
    pub turned: [f32; 2],
    pub turned_rear: f32,
    /// Morale of each lateral segment relative to the body's (mean ~0): fear arrives where it comes
    /// from and spreads to the neighbours (subunits.md phase 2).
    pub seg_mor: [f32; NSEG],
    /// Men who have slipped away from each segment (its files thin, then go).
    pub seg_gone: [f32; NSEG],
    /// Fraction of each lateral segment in frontal contact with an enemy this tick (per-cell
    /// contacts: only the cells touching an enemy fight).
    pub seg_engaged: [f32; NSEG],
    /// The last tick's `seg_engaged` (second front: decided before this tick's melee fills it).
    pub seg_engaged_prev: [f32; NSEG],
    /// Seconds spent boarding at an embarkation refuge.
    pub embark_s: f32,
    /// Seconds standing still out of contact (for planting carried stakes); <0 once planted here.
    pub halt_s: f32,
    /// Frontage (m) of the strongest threat or contact this tick on the [left, right] flank and on
    /// the rear (0 = none): what the cells must turn to meet.
    pub threat_w: [f32; 3],
    /// (screen_k) seconds of surprise left (morale drain x surprise_mult)
    pub surprise_left: f32,
    pub vel: V2,
    // condition
    pub morale: f32,
    pub morale0: f32,
    pub cohesion: f32,
    pub fatigue: f32,
    pub suppression: f32,
    pub blown: f32,
    pub loss_rate: f32,
    pub state: MState,
    pub act: Act,
    pub quality: f32,
    pub discipline: f32,
    pub drill: f32,
    pub ammo: Vec<f32>,
    pub reload: Vec<f32>,
    pub idle_fire_s: f32,
    /// (resupply) supply point, loads left there, seconds spent taking up a load, handling time
    pub supply_at: Option<V2>,
    pub supply_left: f32,
    pub refill_s: f32,
    pub supply_handle_s: f32,
    pub supply_quiver: f32,
    pub volleys: u32,
    pub setup_left: f32,
    // orders
    pub mode: Mode,
    pub goal: V2,
    pub goal_facing: f32,
    /// Axis of advance of the current order (bearing). Formed lines march along it and only incline.
    pub axis: f32,
    /// Slot this element was last assigned by its command (to rejoin after rallying).
    pub slot: V2,
    /// Surviving fraction of the company officers / NCO cadre (file closers, sergeants).
    pub officers: f32,
    /// Volleys fired since this element opened fire (reset after a pause in firing).
    pub fire_seq: u32,
    /// Able men temporarily out of the ranks (helping wounded to the rear, skulking); they drift back when quiet.
    pub absent: f32,
    /// Scratch: share-weighted magnitude of being driven back this tick (0..1).
    pub push_tick: f32,
    /// Scratch: share of the front already engaged by melee contacts this tick (capped at 1).
    pub engaged_share: f32,
    /// (respite_k) share of this tick in which blows reached the body (1 = in hand contact, or the
    /// flurries' share under safety_k; 0 = none)
    pub blow_duty: f32,
    pub x_eng: [f32; 3],
    /// Last completed melee phase's exchanges (enemy idx, aspect, width m). Cleared at the next melee phase.
    pub contact_w: Vec<(u32, u8, f32)>,
    pub x_home: Option<V2>,
    /// Physiology: short-term reserve used (0..1), long-term endurance used (0..1),
    /// core temperature rise (C above 37), water deficit (fraction of body mass).
    pub fat_fast: f32,
    pub fat_slow: f32,
    pub core: f32,
    pub dehyd: f32,
    /// Last tick's movement for the energy budget: speed m/s, grade (rise/run), terrain factor.
    pub mv_speed: f32,
    pub mv_grade: f32,
    pub mv_eta: f32,
    /// Yielding-ground cost per metre (J/kg/m) under the body last tick.
    pub mv_sink: f32,
    /// Discipline with a full cadre; effective discipline falls as officers are lost.
    pub disc0: f32,
    pub via: VecDeque<V2>,
    /// Remaining suffix of via delivered by this body's order. Local detours
    /// go at the front, and a replacement order may still be with the leader.
    pub ordered_via: usize,
    /// Movement passed the last ordered waypoint. Cancelling the route or
    /// finishing a local detour alone does not establish this.
    pub(crate) completed_via: bool,
    pub pace: u8,
    /// Ordered to go for exposed flanks in the enemy's intervals (OrderSpec::seek_flanks).
    pub seek_flanks: bool,
    pub style: AttackStyle,
    /// A delivered order to close overrides a light infantry screen's
    /// automatic evasion. An inherited doctrine alone cannot do this.
    pub(crate) ordered_assault: bool,
    pub pursue_ok: bool,
    pub volleys_then_retire: Option<u32>,
    pub retire_to: Option<V2>,
    /// (art_objective_k) the objective a bombard order names (OrderSpec::fire_on)
    pub fire_on: Option<V2>,
    pub feint_left: f32,
    pub order_t: f32,
    pub engage_r: f32,
    // tactical
    pub target: Option<u32>,
    pub charge: Option<u32>,
    pub charge_dist: f32,
    pub charge_bonus: f32,
    pub charge_decided: bool,
    /// (wall_walk_k) the horses refused the charge; the riders come on at a walk to fight (s left
    /// to reach the wall before they fall back as from a refusal; 0 = not walking up)
    pub walk_up: f32,
    pub mill_left: f32,
    pub lull_left: f32,
    /// (relief_k) Time from which this front body has been unable to win while a fresher line
    /// behind it could (< 0 = not); the relief is ordered once the order latency has run.
    pub relief_since: f32,
    /// (relief_k) Relieved: falling back through the intervals to here, then rejoining its order.
    pub relief_back: Option<V2>,
    /// (relief_iv_k) Relieving body F: coming up into the interval beside it; F then falls back
    /// straight to the point given here.
    pub relief_for: Option<(u32, V2)>,
    /// (screen_pass_k) Light troops giving way to their own line coming up behind them: falling
    /// back through it to here, then rejoining their order.
    pub screen_back: Option<V2>,
    /// (horse_lane_k) Horse going in to the charge through its own formed foot, which opens lanes
    /// for it: a passage of lines while it is in or against the foot's ground.
    pub lane_pass: bool,
    /// (relief_k) Clear gap (m) this supporting body keeps behind the friendly body ahead of it.
    pub sup_gap: f32,
    /// (relief_k) Where and facing which way this body was drawn up: which line of its command it
    /// stood in (a line relieves only the lines drawn up ahead of it: Livy 8.8.9-11).
    pub dpos: V2,
    pub dface: f32,
    /// (relief_k) Has been relieved: it follows behind as a support and is not sent in again by the
    /// relief ("hastati sequebantur", Livy 8.8.10).
    pub relieved: bool,
    /// Time this body last lost ground in melee (was the loser of a push or of a bout).
    pub beaten_t: f32,
    /// (pedem_k) the body has given ground before a pike hedge it cannot reach and keeps at the
    /// points' length while that hedge stands before it (combat.rs pedem_referre)
    pub pedem: Option<u32>,
    /// (rush_k) the body came onto this enemy at the charge (impact) and has not given ground since
    pub rushed: Option<u32>,
    /// Ground given before the enemy in the current fight (m): push displacement plus bouts lost.
    /// Decays in a respite (push_ground_k).
    pub ground_given: f32,
    /// (press_k) Compression: share of the slack between its ranks that the press has closed up,
    /// 0 = its normal spacing, 1 = chest to back (push_rank_min). See Tuning::press_k.
    pub packed: f32,
    /// (press_k) the press closed it up further this tick (no relaxation)
    pub packed_in: bool,

    /// Position at the last morale tick (to credit ground regained by coming on again).
    pub gg_pos: V2,
    pub evade_left: f32,
    /// (skirm_retire_k) a skirmisher's retirement under way: the point behind its line it makes
    /// for, and the gate (an interval of the line or past its flank) it passes on the way
    pub skirm_back: Option<V2>,
    pub skirm_gate: Option<V2>,
    pub rout_t: f32,
    pub rally_left: f32,
    pub breach_left: f32,
    /// (breach_once_k) the breach shock of the present breach has been taken
    pub breach_shk: bool,
    pub flank_hit_left: f32,
    pub rampage_dir: V2,
    /// (eleph_amok_k) share of the body's files trampled by rampaging beasts still in it
    pub trampled: f32,
    /// has routed at least once (elite_demor_cap: the army takes the shock of an elite body's flight once)
    pub routed_once: bool,
    /// Last time this body was in melee, took casualties or was shot at (army_rule: committed).
    pub engaged_t: f32,
    /// (reserve_shock) fresh enemy men this body has seen thrown in (distance-weighted), decaying
    /// with demor_decay_s, and when it was last updated.
    pub fresh_seen: f32,
    /// (rout_shock_k) share of what this body sees of its own side that it has seen break, and when
    pub rout_seen: f32,
    pub rout_seen_t: f32,
    pub fresh_t: f32,
    /// Time of this body's first melee contact (-1 = never).
    pub first_melee_t: f32,
    /// demoralization this body's rout added to its side, withdrawn when it rallies (elite_rally_k)
    pub elite_given: f32,
    // per-tick scratch
    pub cas_tick: f32,
    /// (reserve_foe_k) of `cas_tick`, the men trampled by a beast of their own side this tick
    pub cas_friend_tick: f32,
    pub incoming_tick: f32,
    pub fear_tick: f32,
    pub can_reply: bool,
    pub contacts: Vec<(u32, u8)>,
    pub threat_cav: f32,
    pub threat_flank: u8,
    /// Men in the bodies threatening my flank/rear (last full tactics tick).
    pub threat_men: f32,
    /// Scratch: men of enemy overhangs wheeling onto my flank this tick.
    pub wrap_men: f32,
    /// (flank_union) the same two measures per enemy body (id, men), for the union in morale.rs
    pub threat_by: Vec<(u32, f32)>,
    pub wrap_by: Vec<(u32, f32)>,
    /// (lap_wheel_k) per wing (0 left, 1 right) of my front: the hinge (my local u of the enemy's
    /// front corner my overhang wheels about) and the wheel's angle (rad, 0 = none; it wheels back
    /// at the base pace on a tick the wing wraps no flank), and whether it wrapped this tick
    pub lap_wheel: [[f32; 2]; 2],
    pub lap_hit: [bool; 2],
    /// Opponent around which each wing has wheeled. A pause can hold that angle only against that body.
    pub lap_opponent: [u32; 2],
    pub nearest_enemy: Option<(u32, f32)>,
    /// Nearest non-fleeing enemy within this element's frontal corridor (score-weighted).
    pub front_enemy: Option<(u32, f32)>,
    pub melee_any: bool,
    /// (engage_k) any contact in clash (not at standoff); = melee_any with engage_k off
    pub clash_any: bool,
    pub moving_fast: bool,
    // records
    pub broken_by_cav_in: Option<usize>,
    pub routs: u32,
    pub left: bool,
    pub base_form: usize,
    /// The formation and ranks the scenario drew the body up in (`ranks` given): restored when it
    /// returns to that formation, so a round trip through line, square or column does not reset a
    /// deepened column to the drill default (Waterloo: d'Erlon's columns 12 deep went to 24).
    pub spawn_ranks: Option<(usize, f32)>,
    pub cav_clear_s: f32,
    pub pursue_origin: V2,
    /// (flee_off_k) Time a pursuer that followed fugitives off the map is back on the field (0 = not away).
    pub off_until: f32,
    /// (close_k) Interval (m) to the nearest body abreast in the slots of its last order (-1 unknown).
    pub interval: f32,
    /// (close_k) Closing its interval: sidestepping along its front without wheeling.
    pub closing: bool,
    /// Sidestepping past a screen this tick, with the footprint used for clearance.
    pub flank_step: bool,
    /// (pursuit_anchor_k) Pursued to its limit and not yet back on its station.
    pub pursue_spent: bool,
    /// (army_pursuit_k) pursuing a broken army: no distance limit, until dark or spent.
    pub army_pursuit: bool,
    pub feigning: bool,
    /// (repulse_k) falling back from a beaten-off assault under control (with `feigning` set, so
    /// it is not counted as flight), to re-form at the rally distance and come again
    pub repulsed: bool,
    /// The controlled withdrawal has cleared its original hand contact.
    pub(crate) repulse_clear: bool,
    /// Fell back after a refused charge or a failed melee with formed foot: on reaching the
    /// fall-back point it re-forms and returns to its command's order (cavalry charged formed
    /// foot again and again: Waterloo, Ney's 6-15 charges, melee_dynamics.md).
    pub recoil: bool,
    /// Failed charges (refusals, recoils from formed foot) at `fail_tgt` (refuse_mem/cost/max),
    /// the target's steadiness when it last threw the charge back, and when.
    pub fails: f32,
    pub fail_tgt: u32,
    pub fail_s: f32,
    pub fail_t: f32,
    /// (falter_once_k) The enemy body this one last faltered short of, and when.
    pub falter_tgt: u32,
    pub falter_t: f32,
    /// (recharge_k) The enemy body this one last struck in a charge.
    pub impact_tgt: u32,
    /// Time of that impact, or at recharge_k 2 the last hand contact continuing the same rush.
    pub impact_t: f32,
    /// Total pressure all enemies in contact put on this body (this tick / last tick): the weight of
    /// several bodies pressing one front adds up (Polybius 3.113-115, the deepened legions at Cannae).
    pub press_recv: f32,
    pub press_recv_prev: f32,
    /// Total pressure this body puts on all the enemies it is in contact with (this tick / last
    /// tick): the other half of the balance of its front (`push_bal_k`).
    pub press_out: f32,
    /// The scenario took the type's elite tag off this body (UnitGroupSpec::not_elite).
    pub not_elite: bool,
    pub press_out_prev: f32,
    /// Time at which a recoiled body has re-formed and resumes its order.
    pub recoil_t: f32,
    pub stalled: bool,
    /// (face_k) halted this tick to form front against a threat on its march
    pub front_hold: bool,
    /// (turn_commit_k) the time until which the front a holding body last turned to is kept
    pub front_lock_t: f32,
    /// (turn_commit_k) the direction of the last turn (+1 right, -1 left, 2 about-face, 0 none) and
    /// the time until which a counter-turn waits for it to be dressed
    pub turn_sign: i8,
    pub turn_lock_t: f32,
    /// (face_k) the gap to the threat when it halted to form front: it keeps the halt while that
    /// enemy is no farther off
    pub face_gap: f32,
    /// (sup_hold_k) halted this tick at its station behind a formed friend standing across its way
    pub sup_hold: bool,
    /// (sup_cycle_k) the friend it halted behind (valid while `sup_hold`)
    pub sup_on: u32,
    /// Scratch (instrumentation, fidelity.rs `idle_tick`): the enemy body `decide_attack` last chose
    /// to close with (None = nobody within reach, or not deciding an attack)
    pub eng_tgt: Option<u32>,
    /// (barred_k) seconds its charge has been held up by a formed friend across its way (0 = not
    /// held up last tick)
    pub charge_byfr: f32,
    /// (march_hold_k) seconds its march has been held up by a formed friend, the way round tried
    /// and found shut (0 = it made way last tick)
    pub march_byfr: f32,
    /// (march_hold_k >= 2) its distance to its destination when the present hold began (-1 = not held)
    pub march_d: f32,
    /// (sup_line_k) when (sim s) it halted behind a formed friend that is not its line (-1 = not)
    pub hold_off_t: f32,
    /// (barred_k >= 2) its distance to the point it charges at when the hold began (charge_byfr)
    pub byfr_d: f32,
    /// (barred_k) when (sim s) its charge last stood down, held up behind a friend with no enemy
    /// face before its own frontage
    pub charge_down_t: f32,
    /// Metres the body has moved in ticks it ended Idle (cumulative; the snapshot's `im`, the
    /// realism audit's drift_idle: idle bodies sliding, apart from marches between two idle spells)
    pub idle_m: f32,
    /// (break_word_k) when (sim s) the news of its army's break reached it (INFINITY = not yet)
    pub brk_heard_t: f32,
    /// (break_news_k) the army's demoralization as this body has heard it (by sight or by word),
    /// as of `dem_heard_t`; it fades with demor_decay_s (Element::heard_demor)
    pub dem_heard: f32,
    pub dem_heard_t: f32,
    /// (face_k) the ordered facing, kept while the body has changed front to a threat
    pub face_saved: Option<f32>,
    /// Carries stakes to plant when halted (UnitGroupSpec.stakes or the unit type).
    pub stakes: bool,
    pub first_left: f32,
    pub melee_s: f32,
    pub experience: f32,
    pub motivation: f32,
    pub rest: f32,
    /// Debug: last per-minute morale terms [loss, supp, flank, unanswered, contagion, army, fatigue, shock, recover]
    pub mdbg: [f32; 9],
    /// Integral of mdbg (morale drained per cause) since the start (instrumentation).
    pub mdrain_acc: [f32; 9],
    /// Cohesion lost per cause since the body was last fully dressed (instrumentation):
    /// [casualties, push, ground given, breach, second front, news/leader, charge/recoil/evade,
    /// trample, movement phase, -, regained]
    pub coh_acc: [f32; 11],
    /// Seconds of melee at which cohesion first fell below the breach threshold 0.35 (-1: not yet; instrumentation)
    pub coh_low_s: f32,
    // ---- depth bands (docs/design/subunits.md phase 1). A close-order body is a FRONT band (the
    // ranks that strike: formation melee_ranks, at least 1) and a REAR band (the rest). The scalar
    // `morale` and `fatigue` above are the men-weighted means of the bands; each band is stored as
    // an offset from that mean, so every other write to the scalar moves both bands alike.
    /// This body is banded this tick (close-order foot or horse, formed, not fleeing).
    pub band: bool,
    pub front_men: f32,
    pub rear_men: f32,
    /// Largest rear band this body has had (for the rear-dissolution checkpoint).
    pub rear0: f32,
    /// Men who slipped away from the rear band (cumulative; they are counted in `absent`).
    pub rear_fled: f32,
    /// Band morale = morale + offset (front, rear); men-weighted offsets sum to zero.
    pub mor_df: f32,
    pub mor_dr: f32,
    /// Band fatigue = fatigue + offset (front, rear).
    pub fat_df: f32,
    pub fat_dr: f32,
    /// Per-band short-term reserve used (W'), when relief by ranks is not instantaneous.
    pub ff_f: f32,
    pub ff_r: f32,
    /// (phys.rs) where the body stood at the start of the tick, its speed cap, what moved it
    pub ph: crate::phys::PhysTick,
    pub phs: crate::phys::PhysState,
    /// (seize_k) the objective (slot) for which the body went on at an unseen enemy
    pub seize_slot: Option<V2>,
    /// (path_k) route over the ground to `route_for`, and when it may next be replanned
    pub route: VecDeque<V2>,
    pub route_for: V2,
    pub route_t: f32,
}

impl Element {
    pub(crate) fn pass_waypoint(&mut self) {
        if self.ordered_via == 1 && self.via.len() == 1 {
            self.completed_via = true;
        }
        self.via.pop_front();
        self.ordered_via = self.ordered_via.min(self.via.len());
    }

    pub(crate) fn clear_waypoints(&mut self) {
        self.via.clear();
        self.ordered_via = 0;
        self.completed_via = false;
    }

    /// (relief_k) Body `o` was drawn up in a line ahead of this one (deployment geometry).
    pub fn deployed_ahead(&self, o: &Element) -> bool {
        (o.dpos - self.dpos).dot(V2::from_bearing(self.dface)) > 0.5 * (o.depth + self.depth)
    }
    pub fn obb(&self) -> Obb {
        Obb::new(self.pos, self.facing, self.width, self.depth)
    }
    pub fn active(&self) -> bool {
        self.present && !self.state.out()
    }
    /// Did the last fire phase record fire by this element? Only FireOut::fired
    /// resets the clock to zero. The action can change later in the same tick.
    pub fn fired_this_tick(&self) -> bool {
        self.idle_fire_s == 0.0
    }
    /// A pursuer is still part of its command while off the field, including when
    /// its return is due but the entry is blocked. Only flee_off_pursuit sets
    /// off_until, and movement clears it on actual entry. At Cowpens (seed 3,
    /// 08:00), dropping 92 steady pursuers made Howard appear to rout.
    pub(crate) fn pursuing_off_field(&self) -> bool {
        !self.present && self.off_until > 0.0 && !self.state.out() && !self.state.fleeing()
    }
    /// Keep the same original strength while pursuers are away. Reinforcements
    /// have yet to join, and permanent departures retain their existing treatment.
    pub(crate) fn counted_for_rout(&self) -> bool {
        self.present || self.state == MState::Gone || self.pursuing_off_field()
    }
    /// (break_news_k) the army's demoralization as this body has heard it, faded to time `t`
    /// (tau = demor_decay_s).
    pub fn heard_demor(&self, t: f32, tau: f32) -> f32 {
        if self.dem_heard <= 0.0 {
            return 0.0;
        }
        self.dem_heard * (-(t - self.dem_heard_t).max(0.0) / tau.max(1.0)).dexp()
    }
    /// (break_news_k) news of `x` more (or, negative, less) demoralization reaches this body at `t`.
    pub fn hear_demor(&mut self, t: f32, tau: f32, x: f32) {
        self.dem_heard = (self.heard_demor(t, tau) + x).max(0.0);
        self.dem_heard_t = t;
    }
    pub fn fighting(&self) -> bool {
        self.active() && !self.state.fleeing()
    }
    /// Men no longer in the ranks for any reason (killed, wounded, captured, or scattered/escaped):
    /// what an army's morale feels as lost.
    pub fn losses(&self) -> f32 {
        self.men0 - self.men - self.absent
    }
    /// Morale of the front band (the ranks that fight).
    pub fn morale_front(&self) -> f32 {
        if self.mor_df == 0.0 { self.morale } else { (self.morale + self.mor_df).clamp(0.0, 1.0) }
    }
    /// Morale of the rear band (the ranks that wait and watch).
    pub fn morale_rear(&self) -> f32 {
        if self.mor_dr == 0.0 { self.morale } else { (self.morale + self.mor_dr).clamp(0.0, 1.0) }
    }
    pub fn fatigue_front(&self) -> f32 {
        if self.fat_df == 0.0 { self.fatigue } else { (self.fatigue + self.fat_df).clamp(0.0, 1.0) }
    }
    pub fn fatigue_rear(&self) -> f32 {
        if self.fat_dr == 0.0 { self.fatigue } else { (self.fatigue + self.fat_dr).clamp(0.0, 1.0) }
    }
    /// Casualties in the historical sense: killed, wounded and captured.
    pub fn casualties(&self) -> f32 {
        self.killed + self.wounded + self.captured
    }
    pub fn turn_toward(&mut self, b: f32, max_rate: f32, dt: f32) {
        let d = wrap_angle(b - self.facing);
        let step = max_rate * dt;
        self.facing = wrap_angle(self.facing + d.clamp(-step, step));
    }
}

#[derive(Clone, Debug)]
pub struct Leader {
    pub spec: LeaderSpec,
    pub alive: bool,
    pub wounded: bool,
    pub fled: bool,
    pub pos: V2,
    pub killed_t: Option<f32>,
    /// when he was last wounded
    pub wounded_t: Option<f32>,
    /// (succ_k) he moved up to succeed a fallen superior (his own command passed to his next):
    /// he is off this command's post (`fled` is set) but was not lost
    pub promoted: bool,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub order: OrderSpec,
    /// (obj_next_k) issue number of an objective follow-up, shared by both riders.
    pub objective_origin: Option<u64>,
    pub eta: f32,
    pub lost: bool,
    pub misread: bool,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct ActiveOrder {
    pub spec: OrderSpec,
    pub ready_t: f32,
    pub distributed: bool,
    pub retarget_t: f32,
    pub target_pos: V2,
    pub facing: f32,
    /// (aim_k) where on the enemy command's front this order strikes, as an offset from its
    /// centroid fixed when the order is first given (kept on retargets)
    pub aim_off: Option<V2>,
    /// (keep_arr_k) a 'keep' order's arrangement, fixed when the order is first given: each body's
    /// (or child command's) place across and along the order's front, relative to its target
    /// (key: element index, or -1 - command index). Kept on retargets.
    pub keep_arr: Option<Vec<(i64, V2)>>,
    /// (rally_k 2) A formed foot attack's assigned slots at issue, in the same frame as
    /// keep_arr. An objective follow-up can take these even if retargets changed the live slots.
    pub issued_arr: Option<Vec<(i64, V2)>>,
    /// (cascade_k) issue number of the order this one comes from (a parent's, for a cascaded one)
    pub origin: u64,
}

#[derive(Clone, Debug)]
pub struct Command {
    /// (routed_k >= 3) the largest beaten share the script has seen (`cmd_beaten_frac`)
    pub beaten_peak: f32,
    /// (`fought` condition) whether any body of the command has yet been in hand contact
    pub fought: bool,
    pub id: String,
    pub name: String,
    pub echelon: String,
    pub side: u8,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub elements: Vec<usize>,
    pub all_elements: Vec<usize>,
    /// the leader the scenario appointed: his fate is the battle's record (checkpoints, events)
    pub leader: Option<Leader>,
    /// (succ_k) the man in command after the appointed leader fell: `World::lead` is whoever
    /// commands now
    pub acting: Option<Leader>,
    pub leaderless_until: f32,
    pub doctrine: Doctrine,
    /// The command's own refuge (CommandSpec::refuge), in place of the side's.
    pub refuge: Option<(V2, f32, bool)>,
    pub order: Option<ActiveOrder>,
    /// The enemy command and pursuit instruction actually given to the
    /// line. A replacement order may still be with the leader.
    pub distributed_foe: Option<(usize, OrderKind)>,
    pub distributed_pursue: Option<bool>,
    pub inbox: Vec<Message>,
    pub arrive_t: Option<f32>,
    /// Arrival also waits for this condition (CommandSpec::arrive_when).
    pub arrive_when: Option<Condition>,
    pub entry: Option<V2>,
    pub arrived: bool,
    pub men0: f32,
    pub depth: u32,
    pub last_initiative_t: f32,
    /// (cof_k) a change of front the leader has decided on: the time its order reaches the line
    /// (< 0 = none), and the time before which the line is still executing the last one
    pub cof_at: f32,
    pub cof_busy: f32,
    /// (cof_k) the front of the standing order (its issue number, bearing) before the line changed
    /// front: it goes back to it once the threat has gone
    pub cof_home: Option<(u64, f32)>,
    /// (recall_k) bodies of this command have been pursuing (on or off the map) since its order
    pub pursued: bool,
    /// (recall_rear_k) its order is the recall's way round onto the rear of the main fight
    pub rear_route: bool,
}

/// Losses in pursuit beyond the field. Already included in normal totals.
#[derive(Clone, Copy, Default, Debug, Serialize)]
pub struct OffmapLosses {
    pub killed: f32,
    pub wounded: f32,
    pub captured: f32,
}

#[derive(Clone, Debug)]
pub struct Side {
    pub id: String,
    pub name: String,
    pub color: String,
    pub retreat: V2,
    /// Fugitives' refuge (position, radius, embark), from the scenario.
    pub refuge: Option<(V2, f32, bool)>,
    pub army_break: f32,
    /// (army_rule) from the scenario: no general retreat; off-map intact reserve (men).
    pub no_retreat: bool,
    /// (chief_k) the commander-in-chief's command, from the scenario
    pub chief: Option<usize>,
    /// (chief_wing_k) command membership of the chief's personal division, if specified.
    pub chief_division: Option<Vec<bool>>,
    pub reserve_men: f32,
    pub doctrine: Doctrine,
    pub courier: f32,
    pub reputation: f32,
    pub broken: bool,
    pub broken_t: Option<f32>,
    /// (chief_rumour_k) the army believes its commander-in-chief has fallen (he was struck down
    /// and not seen since)
    pub chief_rumour: bool,
    /// (army_pursuit_k) the enemy army has broken: this side's horse and light foot pursue it.
    pub pursuing: bool,
    pub demoralization: f32,
    /// demoralization added so far by elite bodies routing (elite_demor_cap)
    pub elite_demor: f32,
    /// (army_news) share of the side's men in elite bodies that have broken at least once
    pub elite_out_share: f32,
    /// Kept for compatibility with older replays. Surrender causes no deaths.
    pub surrender_killed: f32,
    /// Prisoners taken by surrender, excluding captures during pursuit.
    pub surrender_captured: f32,
    pub offmap_losses: OffmapLosses,
    pub men0: f32,
    pub break_pressure_s: f32,
    pub bad_frac: f32,
    pub root_cmd: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub t: f32,
    pub kind: String,
    pub side: i32,
    pub cmd: i32,
    pub el: i32,
    pub text: String,
}

/// Per-minute history used by checkpoint evaluation.
#[derive(Clone, Debug, Default, Serialize)]
pub struct History {
    pub t: Vec<f32>,
    /// Losses, killed, captured and on-field strength use this clock. It
    /// includes requested ticks between the regular observations in `t`.
    pub count_t: Vec<f32>,
    /// Requested count clocks, earliest last. Consumed as the run advances.
    #[serde(skip)]
    pub(crate) pending_counts: Vec<f32>,
    pub cmd_losses: Vec<Vec<f32>>,
    pub cmd_routing: Vec<Vec<f32>>,
    pub cmd_contact_t: Vec<Option<f32>>,
    /// men-weighted centre of each command's fighting, unrouted bodies (None when none)
    pub cmd_pos: Vec<Vec<Option<V2>>>,
    /// [cmd][minute] = shape of the command's fighting, unrouted bodies: see `Disposition`
    pub cmd_disp: Vec<Vec<Option<Disposition>>>,
    pub leader_pos: Vec<Vec<Option<V2>>>,
    pub cmd_killed: Vec<Vec<f32>>,
    pub cmd_captured: Vec<Vec<f32>>,
    pub cmd_surrendered: Vec<Vec<f32>>,
    pub zone_owner: Vec<Vec<i8>>,
    pub side_losses: Vec<Vec<f32>>,
    pub side_killed: Vec<Vec<f32>>,
    pub side_captured: Vec<Vec<f32>>,
    pub side_surrendered: Vec<Vec<f32>>,
    pub side_present: Vec<Vec<f32>>,
    /// [cmd][minute] = share of the command's rear-band men who have slipped away
    pub cmd_rear_shed: Vec<Vec<f32>>,
    /// Men of the command still on the field (any state, not gone off it), as a fraction of men0.
    pub cmd_on_field: Vec<Vec<f32>>,
}

pub struct Zone {
    pub id: String,
    pub shape: crate::terrain::Shape,
    pub owner: i8,
    pub key: bool,
}

pub struct ScriptState {
    pub entry: ScriptEntry,
    pub at_s: f32,
    pub fired: bool,
}

/// (engage_k) State of a per-pair engagement: blows exchanged, or the lines standing apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngState {
    Clash,
    Standoff,
}

/// (engage_k) A lasting engagement between two enemy bodies, kept between ticks.
#[derive(Clone, Copy, Debug)]
pub struct Engagement {
    pub state: EngState,
    /// seconds spent in each state since the pair first came to blows
    pub clash_s: f32,
    pub standoff_s: f32,
    /// times the pair surged back into a clash
    pub surges: u32,
}

pub struct World {
    pub name: String,
    pub reg: Registry,
    pub tun: Tuning,
    pub era: Era,
    pub terrain: Terrain,
    pub env: Env,
    pub sides: Vec<Side>,
    pub cmds: Vec<Command>,
    pub cmd_ix: HashMap<String, usize>,
    /// Leader commands explicitly posted outside their own subtree, indexed by host command.
    pub visiting_leaders: Vec<Vec<usize>>,
    pub els: Vec<Element>,
    /// Fresh involuntary flight decided before morale. Its witnesses are
    /// evaluated alongside the other routs after all bodies have acted.
    pub(crate) combat_routs: Vec<usize>,
    pub zones: Vec<Zone>,
    pub script: Vec<ScriptState>,
    /// Only pairs requested by fought_with. Bits record the faces of the second
    /// command that the first command has contacted, including subordinate units.
    pub(crate) script_contacts: HashMap<(usize, usize), u8>,
    /// Immutable starting footprints for observations of a departure.
    /// The live deployment slots can rotate or be reassigned during play.
    pub(crate) initial_fronts: Vec<Obb>,
    pub checkpoints: Vec<Checkpoint>,
    pub grading: crate::scenario::Grading,
    pub t: f32,
    pub tick: u64,
    pub dt: f32,
    pub duration: f32,
    pub start_clock_s: f32,
    pub seed: u64,
    pub events: Vec<Event>,
    pub hist: History,
    /// melee lethality instrumentation per side: [engaged man-minutes, melee casualties, of which
    /// while that side was formed (cohesion > 0.5)]
    pub melee_stat: [[f64; 4]; 4],
    /// Per rout of a body that had fought hand to hand: (side, melee minutes, loss fraction).
    /// (side, minutes in melee, loss fraction, side's army not yet broken) of each body routing
    /// after melee (diagnostic: the losses at rout before and after the army break)
    pub rout_melee: Vec<(u8, f32, f32, bool)>,
    /// Infantry bouts ended by the loser stepping back (instrumentation).
    pub bouts: u32,
    /// (friendly_overlap checkpoint) most pairs of formed friends overlapping, per side, in any
    /// per-minute sample; measured only when a checkpoint asks for it
    pub ovl_max: [u32; 4],
    /// fidelity instrumentation: engagement history per command pair and physical-plausibility
    /// counts (crate::fidelity); read only by checkpoint evaluation
    pub fid: crate::fidelity::FidLog,
    /// (phys.rs) the physical-invariant checker, when enabled
    pub inv: Option<Box<crate::phys::InvLog>>,
    /// (phys.rs) bodies whose command has arrived, waiting for their ground at the entry to clear
    pub arrive_q: Vec<usize>,
    /// bodies that came onto the field this tick (not yet in the grid)
    pub arrive_new: Vec<usize>,
    /// (path_k) coarse ground-cost fields for route search
    pub path_cache: crate::path::PathCache,
    /// Per side: summed morale drain by cause of bodies at the moment they routed.
    pub rout_drain: [[f64; 9]; 4],
    /// the same, for the routs before the side's army broke
    pub rout_drain_pre: [[f64; 9]; 4],
    /// Per side: cohesion lost by cause (Element::coh_acc) of bodies routing after melee before the army broke
    pub rout_coh_pre: [[f64; 11]; 4],
    pub grid: crate::spatial::Grid,
    /// Each element's oriented box as of the last grid rebuild (perceive and fire use it; sin/cos once per tick).
    pub obbs: Vec<crate::geom::Obb>,
    /// The (pos, facing, width, depth) bits each of `obbs` was built from (`obb_of`).
    pub obb_keys: Vec<[u32; 5]>,
    pub los_cache: HashMap<(u32, u32), (f32, f32)>,
    /// (news_vis) news on its way by word: (due time, element, morale hit, cohesion hit,
    /// demoralization heard (break_news_k)).
    pub news_q: Vec<(f32, u32, f32, f32, f32)>,
    /// (cascade_k) issue counter of orders; and the origin a cascaded order inherits
    pub order_seq: u64,
    pub cascade_origin: Option<u64>,
    /// Dispatch counts by (sender, recipient), reused on the next tick with orders.
    pub(crate) courier_tick: u64,
    pub(crate) courier_routes: HashMap<(usize, usize), u32>,
    /// perception line-of-sight per (observer, observed) element pair: (time, visibility); interior
    /// mutability so perceive can fill it while reading the world
    pub seen_cache: std::sync::Mutex<HashMap<(u32, u32), (f32, f32, f32, V2)>>,
    /// (screen_k) per (watcher, enemy) pair: the gap at which the enemy was first seen (negative once
    /// the pair has come to hand strokes and its surprise, if any, was taken)
    pub first_seen: std::sync::Mutex<HashMap<(u32, u32), f32>>,
    /// (engage_k) per pair of enemy bodies (lower id, higher id) in contact: its engagement. Ordered,
    /// so that iteration (and the random draws it makes) does not depend on hashing.
    pub engagements: std::collections::BTreeMap<(u32, u32), Engagement>,
    /// (recharge_k) Opponents that exchanged blows and have yet to step clear
    /// or break, in ascending index order. A body can fight several at once.
    pub(crate) melee_bouts: std::collections::BTreeSet<(u32, u32)>,
    /// (engage_k) totals: pair-seconds in clash (infantry pairs), pair-seconds at standoff,
    /// surges, clash -> standoff transitions
    pub eng_stats: [f64; 4],
    /// (engage_k) clash pair-seconds by what keeps a bout from ending in a step back (combat.rs)
    pub eng_gate: [f64; 7],
    /// (obj_done_k >= 5) commands their commander sent on after taking their objective, with the id of
    /// the enemy command they were sent against (the near-part aim is for these orders only)
    pub sent_on: HashMap<usize, String>,
    pub ended: bool,
    pub winner: Option<u8>,
    /// Casualties by [side][cause: fire, artillery, melee, impact, pursuit, trample].
    pub cas_cause: Vec<[f32; 7]>,
    /// Scratch: officer-targeting multiplier for the casualties being applied.
    pub officer_bias: f32,
    /// (leader_risk_k) penetration of the weapon behind the hit being applied (-1 = none/unknown)
    pub hit_pen: f32,
    /// Scratch: which depth band the casualties being applied fall on (0 by cause, 1 front,
    /// 2 rear, 3 spread over both).
    pub cas_band: u8,
    /// kill fraction override for the casualties being applied (<0 = cause default)
    pub kill_over: f32,
    /// (offmap_pool_k) fugitives who have run off the map, still in flight: (body, side, men, their
    /// sustained pace over the ground they left by, m/s, exit time)
    pub off_pool: Vec<(u32, u8, f32, f32, f32)>,
    /// (offmap_pool_k) bodies following a local stream: (pursuer, quarry at exit,
    /// fugitives it cuts down per second when among them, its sustained pace, from, until)
    pub off_pur: Vec<(u32, u32, f32, f32, f32, f32)>,
    /// (recall_k) per side: one of its formed bodies is still fighting (in hand contact or in a lull
    /// of it), so the battle is not over for the enemy's pursuers
    pub fight_on: Vec<bool>,
    /// (lattice_k) the cell lattice (lattice.rs; empty when off)
    pub lat: crate::lattice::Lattice,
}

pub fn parse_clock(s: &str) -> Result<f32, String> {
    let mut parts = s.split(':');
    let h: f32 = parts.next().ok_or("bad time")?.trim().parse().map_err(|_| format!("bad time '{s}'"))?;
    let m: f32 = parts.next().unwrap_or("0").trim().parse().map_err(|_| format!("bad time '{s}'"))?;
    let sec: f32 = parts.next().unwrap_or("0").trim().parse().map_err(|_| format!("bad time '{s}'"))?;
    if parts.next().is_some() || !h.is_finite() || h < 0.0 || !(0.0..60.0).contains(&m) || !(0.0..60.0).contains(&sec) {
        return Err(format!("bad time '{s}'"));
    }
    Ok(h * 3600.0 + m * 60.0 + sec)
}

impl World {
    pub fn from_json(src: &str) -> Result<World, String> {
        let sc = Scenario::parse(src)?;
        World::new(sc, None)
    }

    pub fn new(sc: Scenario, seed: Option<u64>) -> Result<World, String> {
        let mut reg = Registry::default();
        reg.add_builtin("common")?;
        for l in &sc.libraries {
            if l != "common" {
                reg.add_builtin(l)?;
            }
        }
        if let Some(lib) = sc.library.clone() {
            reg.add(lib);
        }
        reg.resolve()?;
        // experiments: BSIM_TUNE='{"melee_mult":0.1}' overrides tuning fields without editing files
        let mut tv = sc.tuning.clone().unwrap_or_else(|| serde_json::json!({}));
        if let Some(over) = std::env::var("BSIM_TUNE").ok().filter(|v| !v.trim().is_empty()) {
            // a malformed BSIM_TUNE must not silently run the defaults (it would void an A/B)
            match serde_json::from_str::<serde_json::Value>(&over) {
                Ok(serde_json::Value::Object(o)) => {
                    let t = tv.as_object_mut().ok_or("scenario tuning is not an object")?;
                    for (k, v) in o {
                        t.insert(k, v);
                    }
                }
                Ok(_) => return Err(format!("BSIM_TUNE is not a JSON object: {over}")),
                Err(e) => return Err(format!("BSIM_TUNE is not valid JSON ({e}): {over}")),
            }
        }
        // a misspelt switch name must not be ignored either: every key must be a Tuning field
        if let (Some(t), Ok(serde_json::Value::Object(known))) = (tv.as_object(), serde_json::to_value(Tuning::default())) {
            let bad: Vec<&String> = t.keys().filter(|k| !known.contains_key(*k)).collect();
            if !bad.is_empty() {
                return Err(format!("tuning: unknown switch(es) {bad:?} (scenario \"tuning\" block or BSIM_TUNE)"));
            }
        }
        let tun: Tuning = serde_json::from_value(tv).map_err(|e| format!("tuning: {e}"))?;
        // (strike_room_k 2) sword bodies drawn at the room their weapon needs (Registry::pack_strike_room)
        if tun.strike_room_k >= 2.0 {
            reg.pack_strike_room(tun.strike_room_k >= 3.0);
        }
        let mut terrain = Terrain::build_with(&sc.map, &reg, tun.line_cover_k > 0.0)?;
        terrain.chariot_wheel = tun.chariot_wheel_k > 0.0;
        terrain.loophole_reach = 15.0 * tun.loophole_k.max(0.0);
        terrain.footing = tun.footing_k > 0.0;
        let start_clock_s = parse_clock(&sc.start)?;
        let mut env = Env::new(&sc.weather, start_clock_s, &terrain)?;
        env.dry_et = tun.dry_et_k > 0.0;
        let seed = seed.unwrap_or(sc.seed);

        let mut sides: Vec<Side> = sc
            .sides
            .iter()
            .map(|s| Ok(Side {
                id: s.id.clone(),
                name: s.name.clone(),
                color: s.color.clone(),
                retreat: V2::from_bearing(s.retreat_bearing.to_radians()),
                refuge: s.refuge.as_ref().map(|r| (V2::new(r.at[0], r.at[1]), r.radius, r.embark)),
                army_break: s.army_break,
                no_retreat: s.no_retreat,
                chief: None,
                chief_division: None,
                reserve_men: s.reserve_men,
                doctrine: reg.expand_doctrine(&s.doctrine).map_err(|e| format!("side {}: {e}", s.id))?,
                courier: s.courier_speed.unwrap_or(0.0),
                reputation: s.reputation,
                broken: false,
                broken_t: None,
                chief_rumour: false,
                pursuing: false,
                demoralization: 0.0,
                elite_demor: 0.0,
                elite_out_share: 0.0,
                surrender_killed: 0.0,
                surrender_captured: 0.0,
                offmap_losses: OffmapLosses::default(),
                men0: 0.0,
                break_pressure_s: 0.0,
                bad_frac: 0.0,
                root_cmd: None,
            }))
            .collect::<Result<Vec<Side>, String>>()?;
        let side_ix: HashMap<String, u8> = sides.iter().enumerate().map(|(i, s)| (s.id.clone(), i as u8)).collect();

        let mut w = World {
            name: sc.name.clone(),
            reg,
            tun,
            era: sc.era,
            terrain,
            env,
            sides: vec![],
            cmds: vec![],
            cmd_ix: HashMap::new(),
            visiting_leaders: Vec::new(),
            els: vec![],
            zones: vec![],
            script: vec![],
            script_contacts: HashMap::new(),
            initial_fronts: Vec::new(),
            checkpoints: sc.checkpoints.clone(),
            grading: sc.grading.clone(),
            t: 0.0,
            tick: 0,
            dt: sc.dt,
            duration: sc.duration_h * 3600.0,
            start_clock_s,
            seed,
            events: vec![],
            hist: History::default(),
            melee_stat: [[0.0; 4]; 4],
            rout_melee: vec![],
            bouts: 0,
            ovl_max: [0; 4],
            fid: Default::default(),
            inv: None,
            arrive_q: Vec::new(),
            arrive_new: Vec::new(),
            path_cache: Default::default(),
            rout_drain: [[0.0; 9]; 4],
            rout_drain_pre: [[0.0; 9]; 4],
            rout_coh_pre: [[0.0; 11]; 4],
            grid: crate::spatial::Grid::new(1.0, 1.0, 100.0),
            obbs: vec![],
            obb_keys: vec![],
            los_cache: HashMap::new(),
            news_q: Vec::new(),
            order_seq: 0,
            cascade_origin: None,
            courier_tick: 0,
            courier_routes: HashMap::new(),
            seen_cache: std::sync::Mutex::new(HashMap::new()),
            first_seen: std::sync::Mutex::new(HashMap::new()),
            engagements: std::collections::BTreeMap::new(),
            melee_bouts: std::collections::BTreeSet::new(),
            eng_stats: [0.0; 4],
            eng_gate: [0.0; 7],
            sent_on: HashMap::new(),
            ended: false,
            winner: None,
            cas_cause: vec![],
            combat_routs: vec![],
            officer_bias: 1.0,
            hit_pen: -1.0,
            cas_band: 0,
            kill_over: -1.0,
            off_pool: Vec::new(),
            off_pur: Vec::new(),
            fight_on: Vec::new(),
            lat: Default::default(),
        };

        for c in &sc.oob {
            let side = c.side.as_ref().ok_or_else(|| format!("top-level command {} needs a side", c.id))?;
            let si = *side_ix.get(side).ok_or_else(|| format!("unknown side {side}"))?;
            let root = w.build_cmd(c, si, None, 0, &sides, (None, None, None))?;
            if sides[si as usize].root_cmd.is_none() {
                sides[si as usize].root_cmd = Some(root);
            }
        }
        w.visiting_leaders = vec![Vec::new(); w.cmds.len()];
        for (i, cmd) in w.cmds.iter().enumerate() {
            let Some(post) = cmd.leader.as_ref().and_then(|l| l.spec.with.as_ref()) else { continue };
            let Some(&host) = w.cmd_ix.get(post) else {
                return Err(format!("{}: unknown leader post '{post}'", cmd.id));
            };
            if cmd.side != w.cmds[host].side {
                return Err(format!("{}: leader post '{post}' must be on the same side", cmd.id));
            }
            if !std::iter::successors(Some(host), |&c| w.cmds[c].parent).any(|c| c == i) {
                w.visiting_leaders[host].push(i);
            }
        }
        // subtree element lists, initial strengths
        for ci in (0..w.cmds.len()).rev() {
            let mut all = w.cmds[ci].elements.clone();
            for &ch in &w.cmds[ci].children.clone() {
                all.extend(w.cmds[ch].all_elements.iter().copied());
            }
            w.cmds[ci].men0 = all.iter().map(|&e| w.els[e].men0).sum();
            w.cmds[ci].all_elements = all;
        }
        for e in &w.els {
            sides[e.side as usize].men0 += e.men0;
        }
        w.cas_cause = vec![[0.0; 7]; sides.len()];
        w.sides = sides;
        for (si, s) in sc.sides.iter().enumerate() {
            if let Some(ch) = &s.chief {
                match w.cmd_ix.get(ch) {
                    Some(&c) if w.cmds[c].side as usize == si && w.cmds[c].leader.is_some() => w.sides[si].chief = Some(c),
                    Some(_) => return Err(format!("side {}: chief '{ch}' is not a command of this side with a leader", s.id)),
                    None => return Err(format!("side {}: unknown chief command '{ch}'", s.id)),
                }
            }
            if let Some(ids) = &s.chief_division {
                let chief = w.sides[si].chief.ok_or_else(|| format!("side {}: chief_division requires a chief", s.id))?;
                if ids.is_empty() {
                    return Err(format!("side {}: chief_division needs at least one command", s.id));
                }
                let mut members = vec![false; w.cmds.len()];
                for id in ids {
                    let &c = w.cmd_ix.get(id).ok_or_else(|| format!("side {}: unknown chief_division command '{id}'", s.id))?;
                    if w.cmds[c].side as usize != si || !std::iter::successors(w.cmds[c].parent, |&k| w.cmds[k].parent).any(|k| k == chief) {
                        return Err(format!("side {}: chief_division '{id}' must be a descendant of the chief on this side", s.id));
                    }
                    for &i in &w.cmds[c].all_elements {
                        members[w.els[i].cmd] = true;
                    }
                }
                w.sides[si].chief_division = Some(members);
            }
        }
        for z in &sc.zones {
            w.zones.push(Zone { id: z.id.clone(), shape: z.shape.clone(), owner: -1, key: z.key });
        }
        // Validate nested conditions once and register the pairs whose contacts matter.
        fn arms_ok(c: &Condition, w: &World, pairs: &mut HashMap<(usize, usize), u8>) -> Result<(), String> {
            use crate::scenario::Condition as C;
            match c {
                C::EnemyNear { kind: Some(k), .. } if !matches!(k.as_str(), "foot" | "horse" | "chariot" | "elephant" | "artillery") => Err(format!("script: enemy_near kind '{k}' is not foot, horse, chariot, elephant or artillery")),
                C::EnemyNear { command, enemy: Some(enemy), .. } => {
                    let index = |id: &str| w.cmd_ix.get(id).copied().ok_or_else(|| format!("script: enemy_near unknown command '{id}'"));
                    let (a, b) = (index(command)?, index(enemy)?);
                    if w.cmds[a].side == w.cmds[b].side {
                        return Err(format!("script: enemy_near '{command}' and '{enemy}' must be enemies"));
                    }
                    Ok(())
                }
                C::EnemyLevel { kind: Some(k), .. } if !matches!(k.as_str(), "foot" | "horse" | "chariot" | "elephant" | "artillery") => Err(format!("script: enemy_level kind '{k}' is not foot, horse, chariot, elephant or artillery")),
                C::ZoneSecured { zone, command, frac } => {
                    if !w.cmd_ix.contains_key(command) || !w.zones.iter().any(|z| &z.id == zone) || !(*frac > 0.0 && *frac <= 1.0) {
                        return Err(format!("script: zone_secured requires an existing zone and command and a fraction in (0, 1], got '{zone}', '{command}', {frac}"));
                    }
                    Ok(())
                }
                C::DepartedToward { command, enemy, observer, kind, frac } => {
                    let index = |id: &str| w.cmd_ix.get(id).copied().ok_or_else(|| format!("script: departed_toward unknown command '{id}'"));
                    let (a, b, o) = (index(command)?, index(enemy)?, index(observer)?);
                    if w.cmds[a].side == w.cmds[b].side || w.cmds[o].side != w.cmds[b].side {
                        return Err(format!("script: departed_toward '{observer}' must observe an opponent of '{enemy}'"));
                    }
                    if !(*frac > 0.0 && *frac <= 1.0) {
                        return Err("script: departed_toward frac must be in (0, 1]".into());
                    }
                    if !w.cmds[a].all_elements.iter().any(|&i| crate::command::arm_is(w.els[i].kind, kind.as_deref())) {
                        return Err(format!("script: departed_toward no matching kind {kind:?} in '{command}'"));
                    }
                    Ok(())
                }
                C::FoughtWith { command, enemy, on } => {
                    let index = |id: &str| w.cmd_ix.get(id).copied().ok_or_else(|| format!("script: fought_with unknown command '{id}'"));
                    let (a, b) = (index(command)?, index(enemy)?);
                    if w.cmds[a].side == w.cmds[b].side {
                        return Err(format!("script: fought_with '{command}' and '{enemy}' must be enemies"));
                    }
                    if let Some(face) = on {
                        if !matches!(face.as_str(), "front" | "flank" | "rear" | "flank_or_rear") {
                            return Err(format!("script: fought_with unknown enemy face '{face}'"));
                        }
                    }
                    pairs.entry((a, b)).or_default();
                    Ok(())
                }
                C::OnOrder { command, .. } if !w.cmd_ix.contains_key(command) =>
                    Err(format!("script: on_order unknown command '{command}'")),
                C::All(v) | C::Any(v) => v.iter().try_for_each(|child| arms_ok(child, w, pairs)),
                _ => Ok(()),
            }
        }
        let mut pairs = HashMap::new();
        for c in w.cmds.iter().filter_map(|cmd| cmd.arrive_when.as_ref()) {
            arms_ok(c, &w, &mut pairs)?;
        }
        for s in &sc.script {
            let at_s = match &s.at {
                Some(a) => parse_clock(a)? - start_clock_s,
                None => 0.0,
            };
            if !w.cmd_ix.contains_key(&s.to) {
                return Err(format!("script: unknown command '{}'", s.to));
            }
            // Only an omitted sender should default to the recipient's parent.
            if let Some(from) = &s.from {
                if !w.cmd_ix.contains_key(from) {
                    return Err(format!("script: unknown sender '{from}' for '{}'", s.to));
                }
            }
            for c in s.when.iter().chain(s.sourced_when.iter()) {
                arms_ok(c, &w, &mut pairs)?;
            }
            w.script.push(ScriptState { entry: s.clone(), at_s, fired: false });
        }
        w.script_contacts = pairs;
        // checkpoints must name real commands, sides, zones and clock times: an unknown id used to
        // fall back to command 0 / side 0 and a bad clock to t = 0, so a typo scored silently
        for key in Grading::ASPECTS {
            let weight = sc.grading.weight(key);
            if !weight.is_finite() || weight < 0.0 {
                return Err(format!("grading: {key} needs a finite, nonnegative weight"));
            }
        }
        let mut check_ids = std::collections::HashSet::new();
        for cp in &sc.checkpoints {
            use crate::scenario::CheckTest as T;
            if cp.id.trim().is_empty() || !check_ids.insert(&cp.id)
                || crate::fidelity::PHYS_NAMES.iter().any(|name| cp.id.strip_prefix("phys_") == Some(*name)) {
                return Err(format!("empty, duplicate or reserved checkpoint id '{}'", cp.id));
            }
            if !matches!(cp.grade.as_str(), "A" | "B" | "C") {
                return Err(format!("checkpoint {}: unknown grade '{}'", cp.id, cp.grade));
            }
            if let Some(aspect) = &cp.aspect {
                if !Grading::ASPECTS.contains(&aspect.as_str()) {
                    return Err(format!("checkpoint {}: unknown aspect '{aspect}'", cp.id));
                }
            }
            let bounds = match &cp.test {
                T::Routs { from, to, .. } | T::Contact { from, to, .. } | T::ArmyBreaks { from, to, .. }
                | T::LeaderKilled { from, to, .. } | T::Engagement { from, to, .. } | T::ZoneHeld { from, to, .. } => from.as_ref().zip(to.as_ref()),
                _ => None,
            };
            if let Some((a, b)) = bounds {
                if parse_clock(a)? > parse_clock(b)? {
                    return Err(format!("checkpoint {}: reversed time window", cp.id));
                }
            }
            if let T::Losses { count: Some(c), .. } | T::LossRatio { count: Some(c), .. } = &cp.test {
                if !matches!(c.as_str(), "killed" | "captured" | "surrendered" | "killed_captured" | "casualties") {
                    return Err(format!("checkpoint {}: unknown count '{c}'", cp.id));
                }
            }
            let (mut cmds, mut sides, mut zones, mut times): (Vec<&String>, Vec<&String>, Vec<&String>, Vec<&String>) = (vec![], vec![], vec![], vec![]);
            match &cp.test {
                T::Winner { side } => sides.push(side),
                T::ZoneHeld { zone, side, at, from, to, .. } => { zones.push(zone); sides.push(side); times.extend([at, from, to].into_iter().flatten()); }
                T::Losses { side, command, at, .. } => {
                    sides.extend(side.iter()); cmds.extend(command.iter()); times.extend(at.iter());
                    if side.is_none() && command.is_none() { return Err(format!("checkpoint {}: losses needs side or command", cp.id)); }
                }
                T::LossRatio { a, b, at, .. } => {
                    for k in [a, b] { if !w.sides.iter().any(|s| &s.id == k) && !w.cmd_ix.contains_key(k) { return Err(format!("checkpoint {}: unknown side/command '{k}'", cp.id)); } }
                    times.extend(at.iter());
                }
                T::Routs { command, from, to, .. } | T::Contact { command, from, to, .. } | T::LeaderKilled { command, from, to, .. } => {
                    if matches!(cp.test, T::LeaderKilled { .. }) && w.cmd_ix.get(command).is_some_and(|&c| w.cmds[c].leader.is_none()) {
                        return Err(format!("checkpoint {}: command '{command}' has no leader", cp.id));
                    }
                    cmds.push(command);
                    times.extend([from, to].into_iter().flatten());
                }
                T::ArmyBreaks { side, from, to, .. } => { sides.push(side); times.extend([from, to].into_iter().flatten()); }
                T::NoBreakInFormation { command, formation } => {
                    if w.reg.formation(formation).is_none() {
                        return Err(format!("checkpoint {}: unknown formation '{formation}'", cp.id));
                    }
                    cmds.push(command);
                }
                T::RearShed { command, .. } => cmds.push(command),
                T::Position { command, at, tol, leader, relation, .. } => {
                    if let Some(r) = relation {
                        r.validate(command, *leader).map_err(|e| format!("checkpoint {}: {e}", cp.id))?;
                        cmds.extend(r.references());
                    }
                    if !tol.is_finite() || *tol <= 0.0 { return Err(format!("checkpoint {}: invalid position tolerance", cp.id)); }
                    cmds.push(command);
                    times.push(at);
                }
                T::Disposition { command, at, pos, relation, pos_sd, facing, facing_sd, front, front_sd, depth, depth_sd, spread_sd } => {
                    if let Some(r) = relation {
                        r.validate(command, false).map_err(|e| format!("checkpoint {}: {e}", cp.id))?;
                        cmds.extend(r.references());
                    }
                    if pos.is_none() && relation.is_none() && facing.is_none() && front.is_none() && depth.is_none() && spread_sd.is_none() {
                        return Err(format!("checkpoint {}: no disposition observation", cp.id));
                    }
                    if [Some(*pos_sd), Some(*facing_sd), *front_sd, *depth_sd, *spread_sd].into_iter().flatten().any(|s| !s.is_finite() || s <= 0.0) {
                        return Err(format!("checkpoint {}: invalid disposition uncertainty", cp.id));
                    }
                    cmds.push(command);
                    times.push(at);
                }
                T::OnField { command, at, .. } => { cmds.push(command); times.extend(at.iter()); }
                T::FriendlyOverlap { side, .. } => sides.extend(side.iter()),
                T::SimultaneousContacts { contacts, before_break } => {
                    sides.push(before_break);
                    if contacts.len() < 2 {
                        return Err(format!("checkpoint {}: need at least two engagement IDs", cp.id));
                    }
                    let mut seen = std::collections::HashSet::new();
                    for id in contacts {
                        if !seen.insert(id) {
                            return Err(format!("checkpoint {}: duplicate engagement '{id}'", cp.id));
                        }
                        if !sc.checkpoints.iter().any(|other| other.id == *id && matches!(other.test, T::Engagement { .. })) {
                            return Err(format!("checkpoint {}: expected engagement checkpoint '{id}'", cp.id));
                        }
                    }
                }
                T::Engagement { a, b, from, to, at, mode, on, sd, state } => {
                    let (left, right) = (a.ids(), b.ids());
                    if left.is_empty() || right.is_empty() {
                        return Err(format!("checkpoint {}: empty engagement group", cp.id));
                    }
                    for &id in left.iter().chain(&right) {
                        if !w.cmd_ix.contains_key(id) { return Err(format!("checkpoint {}: unknown command '{id}'", cp.id)); }
                    }
                    let side = |id: &str| w.cmds[w.cmd_ix[id]].side;
                    if left.iter().any(|x| right.iter().any(|y| side(x) == side(y))) {
                        return Err(format!("checkpoint {}: engagement groups must be on opposing sides", cp.id));
                    }
                    times.extend([from, to, at].into_iter().flatten());
                    if *state == crate::scenario::EngState::FirstContact && at.is_none() { return Err(format!("checkpoint {}: first_contact needs 'at'", cp.id)); }
                    if *state == crate::scenario::EngState::ContactInWindow && at.is_some() {
                        return Err(format!("checkpoint {}: contact_in_window takes from/to, not at", cp.id));
                    }
                    if let Some(m) = mode { if !matches!(m.as_str(), "melee" | "non_fleeing_melee" | "missile" | "any") { return Err(format!("checkpoint {}: unknown mode '{m}'", cp.id)); } }
                    if let Some(f) = on { if !matches!(f.as_str(), "flank" | "rear" | "flank_or_rear") { return Err(format!("checkpoint {}: unknown face '{f}'", cp.id)); } }
                    if on.is_some() && mode.as_deref() == Some("missile") {
                        return Err(format!("checkpoint {}: missile hits have no recorded contact face", cp.id));
                    }
                    if !sd.is_finite() || *sd <= 0.0 { return Err(format!("checkpoint {}: sd must be positive", cp.id)); }
                }
            }
            for c in cmds { if !w.cmd_ix.contains_key(c) { return Err(format!("checkpoint {}: unknown command '{c}'", cp.id)); } }
            for s in sides { if !w.sides.iter().any(|x| &x.id == s) { return Err(format!("checkpoint {}: unknown side '{s}'", cp.id)); } }
            for z in zones { if !w.zones.iter().any(|x| &x.id == z) { return Err(format!("checkpoint {}: unknown zone '{z}'", cp.id)); } }
            for t in times { parse_clock(t).map_err(|e| format!("checkpoint {}: {e}", cp.id))?; }
            if let T::Losses { at: Some(at), .. } | T::LossRatio { at: Some(at), .. } | T::OnField { at: Some(at), .. } = &cp.test {
                let t = w.parse_t(at);
                if t < 0.0 || t > w.duration {
                    return Err(format!("checkpoint {}: count time '{at}' outside battle", cp.id));
                }
                w.hist.pending_counts.push(t);
            }
        }
        let mut outcomes = std::collections::HashSet::new();
        for id in &sc.grading.outcome_checks {
            if !outcomes.insert(id) {
                return Err(format!("grading.outcome_checks: duplicate checkpoint '{id}'"));
            }
            let Some(cp) = sc.checkpoints.iter().find(|cp| &cp.id == id) else {
                return Err(format!("grading.outcome_checks: unknown checkpoint '{id}'"));
            };
            let CheckTest::Losses { count, min, max, .. } = &cp.test else {
                return Err(format!("grading.outcome_checks: '{id}' must be a losses checkpoint"));
            };
            if !matches!(count.as_deref().unwrap_or("casualties"), "killed" | "captured" | "killed_captured" | "casualties") {
                return Err(format!("grading.outcome_checks: '{id}' must count killed, captured, killed_captured or casualties"));
            }
            if min.is_none() && max.is_none() {
                return Err(format!("grading.outcome_checks: '{id}' needs a minimum or maximum"));
            }
            if min.iter().chain(max).any(|v| !v.is_finite() || *v < 0.0) || min.zip(*max).is_some_and(|(lo, hi)| lo > hi) {
                return Err(format!("grading.outcome_checks: '{id}' has invalid loss bounds"));
            }
            if sc.grading.weight(&cp.aspect()) <= 0.0 {
                return Err(format!("grading.outcome_checks: '{id}' needs a positive aspect weight"));
            }
        }
        // Validate legacy winner declarations above, then keep them out of
        // the evidence entirely. Even a zero-point check inside an aspect
        // could change its budget, pass rate or the weight of other checks.
        // The result remains available in RunSummary and the event log.
        w.checkpoints.retain(|cp| !matches!(cp.test, CheckTest::Winner { .. }));
        w.hist.pending_counts.sort_by(|a, b| b.total_cmp(a));
        if w.tun.spawn_fit_k > 0.0 {
            w.fit_spawn_frontage();
        }
        w.grid = crate::spatial::Grid::new(w.terrain.width, w.terrain.height, w.tun.cell_m);
        let ncmd = w.cmds.len();
        w.hist.cmd_losses = vec![vec![]; ncmd];
        w.hist.cmd_routing = vec![vec![]; ncmd];
        w.hist.cmd_pos = vec![vec![]; ncmd];
        w.hist.cmd_disp = vec![vec![]; ncmd];
        w.hist.leader_pos = vec![vec![]; ncmd];
        w.hist.cmd_killed = vec![vec![]; ncmd];
        w.hist.cmd_captured = vec![vec![]; ncmd];
        w.hist.cmd_surrendered = vec![vec![]; ncmd];
        w.hist.cmd_contact_t = vec![None; ncmd];
        w.hist.cmd_rear_shed = vec![vec![]; ncmd];
        w.hist.cmd_on_field = vec![vec![]; ncmd];
        w.hist.zone_owner = vec![vec![]; w.zones.len()];
        w.hist.side_losses = vec![vec![]; w.sides.len()];
        w.hist.side_killed = vec![vec![]; w.sides.len()];
        w.hist.side_captured = vec![vec![]; w.sides.len()];
        w.hist.side_surrendered = vec![vec![]; w.sides.len()];
        w.hist.side_present = vec![vec![]; w.sides.len()];
        // initial orders
        for (ci, spec) in initial_orders(&sc.oob) {
            let idx = w.cmd_ix[&ci];
            w.set_order(idx, spec, true);
        }
        w.update_leaders();
        w.update_zones();
        if w.tun.lattice_k > 0.0 {
            w.lattice_init();
        }
        w.initial_fronts = w.els.iter().map(Element::obb).collect();
        Ok(w)
    }

    fn build_cmd(&mut self, c: &CommandSpec, side: u8, parent: Option<usize>, depth: u32, sides: &[Side], inh: Inh) -> Result<usize, String> {
        let inh: Inh = (c.experience.or(inh.0), c.motivation.or(inh.1), c.rest.or(inh.2));
        if self.cmd_ix.contains_key(&c.id) {
            return Err(format!("duplicate command id {}", c.id));
        }
        let idx = self.cmds.len();
        let mut doctrine = match parent {
            Some(p) => self.cmds[p].doctrine.clone(),
            None => sides[side as usize].doctrine.clone(),
        };
        if let Some(d) = &c.doctrine {
            merge_doctrine(&mut doctrine, &self.reg.expand_doctrine(d)?);
        }
        let arrive_t = match &c.arrive {
            Some(a) => Some(parse_clock(a)? - self.start_clock_s),
            None => None,
        };
        // The clock is a lower bound. An explicit opening time cannot
        // bypass an arrival condition, including one inherited by children.
        let arrive_t = arrive_t.or_else(|| c.arrive_when.as_ref().map(|_| 0.0));
        let arrived = c.arrive_when.is_none() && arrive_t.is_none_or(|t| t <= 0.0);
        self.cmds.push(Command {
            beaten_peak: 0.0,
            fought: false,
            id: c.id.clone(),
            name: c.name.clone(),
            echelon: c.echelon.clone(),
            side,
            parent,
            children: vec![],
            elements: vec![],
            all_elements: vec![],
            leader: c.leader.clone().map(|spec| Leader { spec, alive: true, wounded: false, fled: false, pos: V2::ZERO, killed_t: None, wounded_t: None, promoted: false }),
            acting: None,
            leaderless_until: 0.0,
            doctrine,
            refuge: c.refuge.as_ref().map(|r| (V2::new(r.at[0], r.at[1]), r.radius, r.embark)),
            order: None,
            distributed_foe: None,
            distributed_pursue: None,
            inbox: vec![],
            arrive_t,
            arrive_when: c.arrive_when.clone(),
            entry: c.entry.map(|e| V2::new(e[0], e[1])),
            arrived,
            men0: 0.0,
            depth,
            last_initiative_t: 0.0,
            cof_at: -1.0,
            cof_busy: 0.0,
            cof_home: None,
            pursued: false,
            rear_route: false,
        });
        self.cmd_ix.insert(c.id.clone(), idx);
        if let Some(p) = parent {
            self.cmds[p].children.push(idx);
        }
        for g in &c.units {
            self.spawn_group(idx, side, g, inh)?;
        }
        for ch in &c.children {
            self.build_cmd(ch, side, Some(idx), depth + 1, sides, inh)?;
            // inherit arrival from parent unless set
        }
        if arrive_t.is_some() {
            let desc = self.descendants(idx);
            for d in desc {
                if self.cmds[d].arrive_t.is_none() {
                    self.cmds[d].arrive_t = arrive_t;
                    self.cmds[d].arrive_when = self.cmds[idx].arrive_when.clone();
                    self.cmds[d].arrived = self.cmds[idx].arrived;
                    for &e in &self.cmds[d].elements.clone() {
                        self.els[e].present = self.cmds[idx].arrived;
                    }
                }
            }
        }
        Ok(idx)
    }

    pub fn descendants(&self, c: usize) -> Vec<usize> {
        let mut out = vec![];
        let mut stack = self.cmds[c].children.clone();
        while let Some(x) = stack.pop() {
            out.push(x);
            stack.extend(self.cmds[x].children.iter().copied());
        }
        out
    }

    fn spawn_group(&mut self, cmd: usize, side: u8, g: &UnitGroupSpec, inh: Inh) -> Result<(), String> {
        // (sourced_k) the research note's values in place of hand-set ones
        let gs;
        let g = if self.tun.sourced_k > 0.0 && g.sourced.is_some() {
            gs = g.with_sourced();
            &gs
        } else {
            g
        };
        let experience = g.experience.or(inh.0).unwrap_or(0.4);
        let motivation = g.motivation.or(inh.1).unwrap_or(0.0);
        let rest = g.rest.or(inh.2).unwrap_or(0.85);
        let ut = *self.reg.unit_ix.get(&g.unit_type).ok_or_else(|| format!("unknown unit type {}", g.unit_type))?;
        let udef = self.reg.unit_types[ut].clone();
        let fname = g.formation.clone().unwrap_or(udef.default_formation.clone());
        let form = self.reg.formation(&fname).ok_or_else(|| format!("unknown formation {fname}"))?;
        let form = self.reg.type_form(ut, form);
        let facing = g.facing.to_radians();
        let n = g.count.max(1) as usize;
        let per_line = g.per_line.unwrap_or(g.count).max(1) as usize;
        let nlines = n.div_ceil(per_line);
        let line_gap = g.line_gap.unwrap_or(80.0);
        let back = -V2::from_bearing(facing);
        for i in 0..n {
            let li = i / per_line;
            let ii = i % per_line;
            let in_line = if li + 1 == nlines { n - li * per_line } else { per_line };
            let base = match (&g.line, &g.at) {
                (Some(l), _) => {
                    let a = V2::new(l[0][0], l[0][1]);
                    let b = V2::new(l[1][0], l[1][1]);
                    let tt = if in_line == 1 { 0.5 } else { (ii as f32 + 0.5) / in_line as f32 };
                    a.lerp(b, tt)
                }
                (None, Some(p)) => V2::new(p[0], p[1]) + V2::from_bearing(facing).perp() * ((ii as f32 - (in_line as f32 - 1.0) * 0.5) * 60.0),
                _ => return Err(format!("unit group {} needs line or at", g.unit_type)),
            };
            let pos = base + back * (li as f32 * line_gap);
            let nw = self.reg.unit_weapons[ut].len();
            let quality = g.quality.unwrap_or(udef.quality);
            let morale0 = g.morale.unwrap_or(0.55 + 0.3 * quality + 0.12 * experience + 0.12 * motivation - 0.12 * (1.0 - rest)).clamp(0.2, 1.0);
            let mut ammo = vec![1.0; nw];
            if let Some(a) = g.ammo {
                for x in ammo.iter_mut() {
                    *x = a;
                }
            }
            // (resupply) what the man carries is one quiver; the rest is in the carts
            let quiver = g.supply.as_ref().and_then(|s| s.quiver).unwrap_or(1.0);
            if self.tun.resupply > 0.0 && g.supply.is_some() {
                for x in ammo.iter_mut() {
                    *x = quiver;
                }
            }
            let name = match &g.name {
                Some(nm) if n > 1 => format!("{} {}", nm, i + 1),
                Some(nm) => nm.clone(),
                None => format!("{} {}", udef.name, self.els.len()),
            };
            let present = self.cmds[cmd].arrived;
            let mut e = Element {
                id: self.els.len() as u32,
                name,
                side,
                cmd,
                ut,
                kind: udef.kind,
                present,
                men0: g.men,
                men: g.men,
                killed: 0.0,
                wounded: 0.0,
                captured: 0.0,
                surrendered: 0.0,
                dispersed: 0.0,
                pos,
                facing,
                form,
                ranks: g.ranks.unwrap_or(self.reg.formations[form].ranks),
                width: 0.0,
                depth: 0.0,
                form_target: form,
                form_left: 0.0,
                seg: [0.0; NSEG],
                turned: [0.0; 2],
                turned_rear: 0.0,
                seg_mor: [0.0; NSEG],
                seg_gone: [0.0; NSEG],
                seg_engaged: [0.0; NSEG],
                seg_engaged_prev: [0.0; NSEG],
                embark_s: 0.0,
                halt_s: 0.0,
                threat_w: [0.0; 3],
                surprise_left: 0.0,
                vel: V2::ZERO,
                morale: morale0,
                morale0,
                cohesion: 1.0,
                fatigue: g.fatigue.unwrap_or((1.0 - rest) * 0.35),
                suppression: 0.0,
                blown: 0.0,
                loss_rate: 0.0,
                state: MState::Steady,
                act: Act::Idle,
                quality,
                discipline: g.discipline.unwrap_or(udef.discipline),
                drill: udef.drill,
                ammo,
                reload: vec![0.0; nw],
                idle_fire_s: 999.0,
                supply_at: g.supply.as_ref().map(|s| V2::new(s.at[0], s.at[1])),
                supply_left: g.supply.as_ref().map(|s| s.loads).unwrap_or(0.0),
                refill_s: 0.0,
                supply_quiver: quiver,
                supply_handle_s: g.supply.as_ref().and_then(|s| s.handle_s).unwrap_or(60.0),
                volleys: 0,
                setup_left: 0.0,
                mode: Mode::Hold,
                goal: pos,
                goal_facing: facing,
                axis: facing,
                slot: pos,
                officers: 1.0,
                fire_seq: 0,
                absent: 0.0,
                push_tick: 0.0,
                seek_flanks: false,
                engaged_share: 0.0,
                blow_duty: 0.0,
                x_eng: [0.0; 3],
                contact_w: Vec::new(),
                x_home: None,
                fat_fast: 0.0,
                fat_slow: g.fatigue.unwrap_or((1.0 - rest) * 0.35),
                core: 0.0,
                dehyd: 0.0,
                mv_speed: 0.0,
                mv_grade: 0.0,
                mv_eta: 1.0,
                mv_sink: 0.0,
                disc0: g.discipline.unwrap_or(udef.discipline),
                via: VecDeque::new(),
                ordered_via: 0,
                completed_via: false,
                pace: 0,
                style: udef_style(&udef),
                ordered_assault: false,
                pursue_ok: false,
                volleys_then_retire: None,
                retire_to: None,
                fire_on: None,
                feint_left: 0.0,
                order_t: 0.0,
                engage_r: 300.0,
                target: None,
                charge: None,
                charge_dist: 0.0,
                charge_bonus: 0.0,
                charge_decided: false,
                walk_up: 0.0,
                mill_left: 0.0,
                lull_left: 0.0,
                relief_since: -1.0,
                dpos: pos,
                dface: facing,
                relieved: false,
                relief_back: None,
                relief_for: None,
                screen_back: None,
                lane_pass: false,
                sup_gap: 0.0,
                beaten_t: -1e9,
                pedem: None,
                rushed: None,
                ground_given: 0.0,
                packed: 0.0,
                packed_in: false,

                gg_pos: V2::new(0.0, 0.0),
                evade_left: 0.0,
                skirm_back: None,
                skirm_gate: None,
                rout_t: 0.0,
                rally_left: 0.0,
                breach_left: 0.0,
                breach_shk: false,
                flank_hit_left: 0.0,
                rampage_dir: V2::ZERO,
                trampled: 0.0,
                routed_once: false,
                engaged_t: -1e9,
                fresh_seen: 0.0,
                rout_seen: 0.0,
                rout_seen_t: 0.0,
                fresh_t: 0.0,
                first_melee_t: -1.0,
                elite_given: 0.0,
                cas_tick: 0.0,
                cas_friend_tick: 0.0,
                incoming_tick: 0.0,
                fear_tick: 0.0,
                can_reply: true,
                contacts: vec![],
                threat_cav: 1e9,
                threat_flank: 0,
                threat_men: 0.0,
                wrap_men: 0.0,
                threat_by: vec![],
                wrap_by: vec![],
                lap_wheel: [[0.0; 2]; 2],
                lap_hit: [false; 2],
                lap_opponent: [u32::MAX; 2],
                nearest_enemy: None,
                front_enemy: None,
                melee_any: false,
                clash_any: false,
                moving_fast: false,
                broken_by_cav_in: None,
                routs: 0,
                left: false,
                base_form: form,
                spawn_ranks: g.ranks.map(|r| (form, r)),
                cav_clear_s: 0.0,
                pursue_origin: pos,
                off_until: 0.0,
                interval: -1.0,
                closing: false,
                flank_step: false,
                pursue_spent: false,
                army_pursuit: false,
                feigning: false,
                repulsed: false,
                repulse_clear: false,
                stalled: false,
                front_hold: false,
                front_lock_t: 0.0,
                turn_sign: 0,
                turn_lock_t: 0.0,
                face_gap: 0.0,
                sup_hold: false,
                sup_on: u32::MAX,
                eng_tgt: None,
                charge_byfr: 0.0,
                march_byfr: 0.0,
                march_d: -1.0,
                hold_off_t: -1.0,
                byfr_d: 0.0,
                charge_down_t: -1e9,
                idle_m: 0.0,
                brk_heard_t: f32::INFINITY,
                dem_heard: 0.0,
                dem_heard_t: 0.0,
                face_saved: None,
                stakes: g.stakes || udef.stakes,
                first_left: 0.0,
                melee_s: 0.0,
                experience,
                motivation,
                rest,
                mdbg: [0.0; 9],
                mdrain_acc: [0.0; 9],
                coh_acc: [0.0; 11],
                coh_low_s: -1.0,
                recoil: false,
                fails: 0.0,
                fail_tgt: u32::MAX,
                fail_s: 0.0,
                fail_t: 0.0,
                falter_tgt: u32::MAX,
                falter_t: 0.0,
                impact_tgt: u32::MAX,
                impact_t: 0.0,
                press_recv: 0.0,
                press_recv_prev: 0.0,
                press_out: 0.0,
                not_elite: g.not_elite,
                press_out_prev: 0.0,
                recoil_t: 0.0,
                band: false,
                front_men: g.men,
                rear_men: 0.0,
                rear0: 0.0,
                rear_fled: 0.0,
                mor_df: 0.0,
                mor_dr: 0.0,
                fat_df: 0.0,
                fat_dr: 0.0,
                ff_f: 0.0,
                ff_r: 0.0,
                ph: Default::default(),
                phs: Default::default(),
                seize_slot: None,
                route: VecDeque::new(),
                route_for: crate::path::UNPLANNED,
                route_t: 0.0,
            };
            self.recompute_dims(&mut e);
            self.cmds[cmd].elements.push(self.els.len());
            self.els.push(e);
        }
        Ok(())
    }

    /// Frontage/depth from men, formation and ranks.
    /// (spawn_fit_k) Fit each formed body's frontage to the ground the scenario gives it: where
    /// bodies drawn up abreast (facing within 30 deg, ranks overlapping in depth) are placed closer
    /// than their frontages need, each takes its share of the spacing in proportion to its frontage
    /// and stands deeper by the same factor (more ranks, same men). A body cannot stand inside its
    /// neighbour; a commander given too little ground for his line formed it deeper or put
    /// battalions in a second line (Dundas 1788 on the close column formed "deeper" where ground is
    /// wanting [U]: the doubling factor follows from the geometry, not from a source).
    pub fn fit_spawn_frontage(&mut self) {
        let n = self.els.len();
        let mut fit = vec![1.0f32; n];
        for i in 0..n {
            let e = &self.els[i];
            let f = &self.reg.formations[e.form];
            if f.file_w >= 2.0 || f.all_round || matches!(e.kind, Kind::Artillery | Kind::Engine | Kind::Elephant | Kind::Chariot) || e.men <= 0.0 {
                continue;
            }
            let fwd = V2::from_bearing(e.facing);
            for (j, o) in self.els.iter().enumerate() {
                if j == i || o.side != e.side || o.men <= 0.0 || o.present != e.present || self.cmds[o.cmd].arrive_t != self.cmds[e.cmd].arrive_t {
                    continue;
                }
                let fo = &self.reg.formations[o.form];
                if fo.file_w >= 2.0 || fo.all_round || matches!(o.kind, Kind::Artillery | Kind::Engine) || V2::from_bearing(o.facing).dot(fwd) < 0.866 {
                    continue;
                }
                let rel = o.pos - e.pos;
                let lat = rel.dot(fwd.perp()).abs();
                if rel.dot(fwd).abs() >= 0.5 * (e.depth + o.depth) || lat < 1.0 {
                    continue;
                }
                let need = 0.5 * (e.width + o.width);
                if lat < need {
                    fit[i] = fit[i].max(need / lat);
                }
            }
        }
        for i in 0..n {
            if fit[i] > 1.0 {
                let mut e = self.els[i].clone();
                e.ranks *= fit[i];
                self.recompute_dims(&mut e);
                let x = &mut self.els[i];
                x.ranks = e.ranks;
                x.width = e.width;
                x.depth = e.depth;
            }
        }
    }

    pub(crate) fn battery_dims(&self, e: &Element, form: usize) -> (f32, f32) {
        let f = &self.reg.formations[form];
        let crew = self.reg.unit_types[e.ut].crew_per_gun.max(1.0);
        let guns = (e.men.max(1.0) / crew).max(1.0);
        ((guns * f.file_w).max(8.0), f.rank_d)
    }

    pub fn recompute_dims(&self, e: &mut Element) {
        let f = &self.reg.formations[e.form];
        let men = e.men.max(1.0);
        let ut = &self.reg.unit_types[e.ut];
        match e.kind {
            Kind::Artillery | Kind::Engine => {
                (e.width, e.depth) = self.battery_dims(e, e.form);
                return;
            }
            Kind::Elephant | Kind::Chariot => {
                // men = crew; one beast/vehicle per `crew` men (elephant: mahout + 2-3 fighters)
                let crew = ut.crew.max(1.0);
                let n = (men / crew).max(1.0);
                e.width = (n * f.file_w).max(8.0);
                e.depth = f.rank_d * f.ranks.max(1.0);
                return;
            }
            _ => {}
        }
        if f.all_round {
            // hollow square of n ranks and outer side L: the ranks hold 4n(L - n*rank_d)/file_w men,
            // so L = men*file_w/(4n) + n*rank_d
            let n = e.ranks.max(1.0);
            let side = (men * f.file_w / (4.0 * n)).max(6.0) + if self.tun.square_side_k > 0.0 { n * f.rank_d } else { 2.0 * e.ranks * f.rank_d };
            e.width = side;
            e.depth = side;
            return;
        }
        if f.files > 0.0 {
            e.width = f.files * f.file_w;
            e.depth = (men / f.files).max(1.0) * f.rank_d;
            return;
        }
        let mut ranks = e.ranks.max(1.0);
        // a loose swarm is not a rigid bar a kilometre long: skirmishers and horse archers worked in
        // small groups, so past a few hundred metres of front an open-order body deepens instead
        // of stretching (held-out run 8: a 500-man horse-archer element 2 deep was a 625 m solid
        // front that swept into the enemy as it wheeled)
        let mw = self.tun.loose_max_w;
        if mw > 0.0 && f.file_w >= 2.0 && men / ranks * f.file_w > mw {
            ranks = (men * f.file_w / mw).ceil();
            e.ranks = ranks;
        }
        let files = (men / ranks).max(1.0);
        e.width = files * f.file_w;
        e.depth = ranks * f.rank_d;
        // (sq_gap_k) the distances between the squadrons of a column
        if self.tun.sq_gap_k > 0.0 {
            e.depth += f.sub_gaps(ranks);
        }
        // (swarm_front_m) a loose mounted skirmisher swarm is drawn deeper, not wider, past a frontage
        let cap = self.tun.swarm_front_m;
        if cap > 0.0 && e.kind == Kind::Cavalry && f.mounted && f.file_w >= 2.0 && ut.skirmisher && e.width > cap {
            e.depth *= e.width / cap;
            e.width = cap;
        }
    }

    /// Whether a body is made of depth bands: close-order foot or horse (not skirmishers, guns,
    /// engines, elephants, chariots, squares or open/loose order).
    pub fn banded(&self, e: &Element) -> bool {
        if !matches!(e.kind, Kind::Infantry | Kind::Cavalry) || self.reg.unit_types[e.ut].skirmisher {
            return false;
        }
        let f = &self.reg.formations[e.form];
        !f.all_round && f.files <= 0.0 && f.formed_order() && f.ranks >= 1.0
    }

    /// Men the front band holds when full: files x the ranks that can strike (at least 1).
    pub fn front_cap(&self, e: &Element) -> f32 {
        let f = &self.reg.formations[e.form];
        let ranks = e.ranks.max(1.0);
        (e.men * f.melee_ranks.max(1.0).min(ranks) / ranks).min(e.men)
    }

    /// Weights by which a morale term is split between the bands, conserving the men-weighted
    /// mean: (fear on front, fear on rear, blow on front, blow on rear). Fear terms (what men see
    /// and cannot act on) weigh `band_fear_k` times more on the rear than on the front; blow terms
    /// (losses, being driven back, frightening casualties) the same factor more on the front.
    /// All 1.0 when the body has no rear band or the factor is 1.
    pub fn band_weights(&self, e: &Element) -> (f32, f32, f32, f32) {
        let k = self.tun.band_fear_k.max(0.01);
        let (nf, nr) = (e.front_men, e.rear_men);
        if !e.band || nf <= 0.0 || nr <= 0.0 || k == 1.0 {
            return (1.0, 1.0, 1.0, 1.0);
        }
        let n = nf + nr;
        let ff = n / (nf + k * nr);
        let br = n / (k * nf + nr);
        (ff, k * ff, k * br, br)
    }

    /// Keep the bands consistent with the body: account for men gained or lost outside the band
    /// bookkeeping, let rear men step up into gaps in the front (du Picq: "replaced by the man of
    /// the second rank"; slower when the rear hesitates, du Picq line ~2906), and re-centre the band
    /// offsets on the men-weighted mean.
    pub fn band_reconcile(&mut self, i: usize) {
        let band = self.els[i].active() && !self.els[i].state.fleeing() && self.banded(&self.els[i]);
        let cap = self.front_cap(&self.els[i]);
        let (step_s, dt) = (self.tun.band_step_s, self.dt);
        let (th_rout, th_shaken) = (self.tun.th_rout, self.tun.th_shaken);
        let e = &mut self.els[i];
        if !band {
            // a fleeing or loose body is one crowd: the bands merge at the mean
            e.band = false;
            e.front_men = e.men;
            e.rear_men = 0.0;
            e.mor_df = 0.0;
            e.mor_dr = 0.0;
            e.fat_df = 0.0;
            e.fat_dr = 0.0;
            e.ff_f = e.fat_fast;
            e.ff_r = e.fat_fast;
            return;
        }
        if !e.band {
            e.front_men = e.men;
            e.rear_men = 0.0;
            e.ff_f = e.fat_fast;
            e.ff_r = e.fat_fast;
        }
        e.band = true;
        let tot = e.front_men + e.rear_men;
        if tot <= 0.0 {
            e.front_men = e.men;
            e.rear_men = 0.0;
        } else {
            let d = e.men - tot;
            if d >= 0.0 {
                // men coming back to the colours fall in at the rear
                e.rear_men += d;
            } else {
                let k = e.men / tot;
                e.front_men *= k;
                e.rear_men *= k;
            }
        }
        if e.front_men > cap {
            e.rear_men += e.front_men - cap;
            e.front_men = cap;
        } else if e.rear_men > 0.0 {
            let need = (cap - e.front_men).min(e.rear_men);
            let x = if step_s <= 0.0 {
                1.0
            } else {
                let will = ((e.morale_rear() - th_rout) / (th_shaken - th_rout).max(0.01)).clamp(0.1, 1.0);
                1.0 - (-dt * will / step_s).dexp()
            };
            e.front_men += need * x;
            e.rear_men -= need * x;
        }
        e.rear0 = e.rear0.max(e.rear_men);
        let n = e.front_men + e.rear_men;
        if n > 0.0 {
            if e.mor_df != 0.0 || e.mor_dr != 0.0 {
                let c = (e.front_men * e.mor_df + e.rear_men * e.mor_dr) / n;
                e.morale = (e.morale + c).clamp(0.0, 1.0);
                e.mor_df -= c;
                e.mor_dr -= c;
            }
            if e.fat_df != 0.0 || e.fat_dr != 0.0 {
                let c = (e.front_men * e.fat_df + e.rear_men * e.fat_dr) / n;
                e.fatigue = (e.fatigue + c).clamp(0.0, 1.0);
                e.fat_df -= c;
                e.fat_dr -= c;
            }
        }
    }

    /// Share of the front band's places filled (1 when rear men step up at once).
    pub fn front_fill(&self, ei: usize) -> f32 {
        let e = &self.els[ei];
        if self.tun.band_step_s <= 0.0 || !e.band {
            return 1.0;
        }
        let cap = self.front_cap(e);
        if cap <= 0.0 { 1.0 } else { (e.front_men / cap).min(1.0) }
    }

    pub fn clock(&self) -> f32 {
        self.start_clock_s + self.t
    }
    pub fn clock_str(&self, t: f32) -> String {
        let s = self.start_clock_s + t;
        let h = (s / 3600.0).floor() as i32;
        let m = ((s - h as f32 * 3600.0) / 60.0).floor() as i32;
        format!("{:02}:{:02}", h % 24, m)
    }
    pub(crate) fn precise_clock(&self, t: f32) -> String {
        let seconds = (self.start_clock_s + t).rem_euclid(60.0);
        let time = self.clock_str(t);
        if seconds == 0.0 { time } else { format!("{time}:{:02}", seconds.floor() as u32) }
    }
    pub fn parse_t(&self, clock: &str) -> f32 {
        parse_clock(clock).map(|c| c - self.start_clock_s).unwrap_or(0.0)
    }

    pub fn event(&mut self, kind: &str, side: i32, cmd: i32, el: i32, text: String) {
        self.events.push(Event { t: self.t, kind: kind.into(), side, cmd, el, text });
    }

    pub fn rng(&self, a: u64, b: u64) -> Rng {
        Rng::stream(self.seed, a.wrapping_add(self.tick.wrapping_mul(0x1_0000_0001)), b)
    }

    pub fn cmd_centroid(&self, c: usize) -> Option<V2> {
        let mut s = V2::ZERO;
        let mut n = 0.0;
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if el.fighting() {
                s += el.pos * el.men;
                n += el.men;
            }
        }
        if n > 0.0 {
            Some(s * (1.0 / n))
        } else {
            None
        }
    }

    /// A station survives a rout. When no line or entry remains, base it
    /// on the surviving recipients, including those in subordinate commands.
    /// Keep this separate from the fighting centre used to observe an enemy.
    pub(crate) fn station_centroid(&self, c: usize) -> Option<V2> {
        self.cmd_centroid(c).or(self.cmds[c].entry).or_else(|| {
            let (mut sum, mut men) = (V2::ZERO, 0.0);
            for &i in &self.cmds[c].all_elements {
                let e = &self.els[i];
                if e.active() && e.men > 0.0 {
                    sum += e.pos * e.men;
                    men += e.men;
                }
            }
            (men > 0.0).then(|| sum * (1.0 / men))
        })
    }

    /// Fraction of command's initial men currently routing/broken/gone (i.e. not fighting).
    /// (routed_k) share of a command's men (present or gone) in flight: routing or broken, fled off
    /// the map, or slipped away from the rear ranks; casualties and the wounded do not count
    /// (from the bug hunt, /tmp/claude-0/bughunt/morale_2.patch)
    pub fn cmd_fled_frac(&self, c: usize) -> f32 {
        let (mut p0, mut fl) = (0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if !el.counted_for_rout() {
                continue;
            }
            p0 += el.men0;
            if el.state.fleeing() && !el.feigning {
                fl += el.men;
            }
            fl += el.dispersed + el.rear_fled.min(el.absent);
        }
        if p0 > 0.0 { fl / p0 } else { 0.0 }
    }

    /// (routed_k 2) share of a command's men in bodies that broke: a fleeing body counts at its
    /// starting strength, and so does one cut down, captured or gone from the field after breaking
    /// (or destroyed outright); bodies still in the fight add their men fled from the rear ranks
    /// and dispersed. Rallied bodies are back in the fight and do not count.
    pub fn cmd_beaten_frac(&self, c: usize) -> f32 {
        let (mut p0, mut fl) = (0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if !el.counted_for_rout() {
                continue;
            }
            p0 += el.men0;
            let broke = (el.state.fleeing() && !el.feigning) || el.state == MState::Surrendered || (el.state == MState::Gone && el.routed_once) || el.men < 0.5;
            if broke {
                fl += el.men0;
            } else {
                fl += (el.dispersed + el.rear_fled.min(el.absent)).min(el.men0);
            }
        }
        if p0 > 0.0 { (fl / p0).min(1.0) } else { 0.0 }
    }

    /// Share of a command's men giving ground: in flight (feigned flight included) or retiring
    /// under an order to withdraw or feint (Condition::Withdrawing).
    pub fn cmd_withdrawing_frac(&self, c: usize) -> f32 {
        let (mut p0, mut w) = (0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if !el.present && el.state != MState::Gone {
                continue;
            }
            p0 += el.men0;
            if el.active() && (el.state.fleeing() || matches!(el.mode, Mode::Withdraw | Mode::Feint)) {
                w += el.men;
            }
        }
        if p0 > 0.0 { w / p0 } else { 0.0 }
    }

    pub fn cmd_routing_frac(&self, c: usize) -> f32 {
        let cm = &self.cmds[c];
        if cm.men0 <= 0.0 {
            return 0.0;
        }
        let mut fighting = 0.0;
        let mut present0 = 0.0;
        for &e in &cm.all_elements {
            let el = &self.els[e];
            if !el.counted_for_rout() {
                continue;
            }
            present0 += el.men0;
            if el.fighting() || el.pursuing_off_field() {
                fighting += el.men;
            }
        }
        if present0 <= 0.0 {
            return 0.0;
        }
        1.0 - fighting / present0
    }

    /// Casualties of a command as history counts them: killed, wounded and captured. Men who ran
    /// off the field and escaped are not casualties (Cowpens: 110 KIA, 229 WIA, ~600 captured).
    pub fn cmd_losses(&self, c: usize) -> f32 {
        self.cmds[c].all_elements.iter().map(|&e| self.els[e].casualties()).sum()
    }

    /// Casualties of a side (killed + wounded + captured); see `cmd_losses`.
    pub fn side_losses(&self, s: u8) -> f32 {
        self.els.iter().filter(|e| e.side == s).map(|e| e.casualties()).sum()
    }
}

fn udef_style(u: &crate::data::UnitTypeDef) -> AttackStyle {
    if u.skirmisher {
        return AttackStyle::Skirmish;
    }
    match u.kind {
        Kind::Infantry => {
            if u.weapons.is_empty() || u.tags.iter().any(|t| t == "spear" || t == "pike" || t == "heavy_inf" || t == "warband") && !u.tags.iter().any(|t| t == "line_inf") {
                AttackStyle::Shock
            } else if u.tags.iter().any(|t| t == "archer") {
                AttackStyle::Fire
            } else {
                AttackStyle::FireThenCharge
            }
        }
        Kind::Artillery | Kind::Engine => AttackStyle::Fire,
        _ => AttackStyle::Shock,
    }
}


fn initial_orders(oob: &[CommandSpec]) -> Vec<(String, OrderSpec)> {
    let mut out = vec![];
    fn rec(c: &CommandSpec, out: &mut Vec<(String, OrderSpec)>) {
        if let Some(o) = &c.initial {
            out.push((c.id.clone(), o.clone()));
        }
        for ch in &c.children {
            rec(ch, out);
        }
    }
    for c in oob {
        rec(c, &mut out);
    }
    out
}
