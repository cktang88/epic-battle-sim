//! Movement: pace, terrain cost, slope, mud, fatigue, horse wind, wheeling,
//! formation changes, friendly spacing, enemy contact, rout flight.

use crate::data::Kind;
use crate::geom::{wrap_angle, V2};
use crate::terrain::Terrain;
use crate::world::*;
use crate::fmath::DetMath;

// Shared with morale's existing wind recovery rule. The gait bands in
// docs/research/params/horses.md §§1, 7 put a trot near 4 m/s and a canter near 6.
pub(crate) const HORSE_RECOVERY_MPS: f32 = 4.0;
const CANTER_MPS: f32 = 6.0;
// The same estimate used for the ride out in a wing pursuit.
const CANTER_WIND: f32 = 0.25;

/// Progress along the requested direction is used to compare alternatives.
/// A slide carries the actual step to execute if this candidate wins.
struct StepProbe {
    progress: f32,
    by_friend: bool,
    slide: Option<V2>,
    oncoming: bool,
}

impl StepProbe {
    fn limits(&self) -> (f32, bool) {
        (self.progress, self.by_friend)
    }

    fn travel(&self, dir: V2, limit: f32) -> V2 {
        self.slide.filter(|_| limit == self.progress).unwrap_or(dir * limit)
    }
}

const GALLOP_M: f32 = 150.0;
pub(crate) const ABOUT_FACE_RAD: f32 = 1.9;
const ABOUT_FACE_SPEED: f32 = 0.3;

fn mounted_charge_pace(e: &Element, gap: f32, pursuit_canter: bool) -> u8 {
    if e.walk_up > 0.0 {
        0
    } else if (gap < GALLOP_M || pursuit_canter) && e.blown < 0.9 { 2 } else { 1 }
}

fn terrain_look(e: &Element) -> f32 {
    e.depth * 0.5 + 3.0
}

fn ground_speed(speed: f32, cost: f32, slope_factor: f32) -> f32 {
    speed / cost.max(0.3) * slope_factor
}

struct TurnStep {
    facing_before: f32,
    about_cost: f32,
}

impl World {
    fn speed_at_pace(&self, i: usize, pace: u8, mounted: bool, canter: bool) -> f32 {
        let e = &self.els[i];
        let ut = &self.reg.unit_types[e.ut];
        let f = &self.reg.formations[e.form];
        let mut speed = match pace {
            0 => ut.walk,
            1 => ut.walk * 1.44, // quick step 108 vs ordinary 75 paces/min
            _ => ut.run,
        };
        let fleeing = e.state.fleeing() && !e.feigning;
        // Out of reach, a mounted fugitive has already selected a walk above.
        if fleeing && (!mounted || pace == 2) {
            speed = ut.run * if mounted { 0.6 } else { 0.85 };
        } else if e.act == Act::Pursuing && !matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) && self.tun.foot_pursuit_k > 0.0 {
            // foot chasing foot runs no faster than the men it chases, who have thrown away
            // shields and packs: it cuts down only those slowed, blocked or spent. The killing in
            // a rout is the horsemen's (du Picq, Battle Studies; Austerlitz bug hunt: formed
            // Allied foot outran French fugitives and did a third of the French losses)
            speed = ut.run * 0.85;
        }
        if pace == 2 && !mounted {
            // running draws on a reserve that fatigue depletes: spent men can only walk
            let run = speed;
            let walk = ut.walk * if fleeing { 1.1 } else { 1.0 };
            speed = walk + (run - walk).max(0.0) * (1.0 - e.fatigue).max(0.0).dpowf(1.5);
            speed *= f.speed.max(0.05).max(if fleeing { 0.8 } else { 0.0 });
        } else {
            speed *= f.speed.max(0.05) * (1.0 - 0.5 * e.fatigue);
        }
        if canter {
            speed = speed.min(CANTER_MPS.max(ut.walk * 1.44));
        }
        if mounted && e.blown > 0.8 {
            speed = speed.min(ut.walk * 1.6);
        }
        if e.state == MState::Shaken && !fleeing {
            speed *= 0.9;
        }
        speed
    }

    /// Nominal opening stride toward a fugitive, before collision or deflection.
    /// A formed about-face leaves the same footprint but costs most of the step.
    pub(crate) fn cavalry_pursuit_step(&self, i: usize, quarry: usize, army: bool) -> V2 {
        let e = &self.els[i];
        let to = self.els[quarry].pos - e.pos;
        let dir = to.norm();
        let gap = e.obb().gap(&self.els[quarry].obb());
        // A voluntary start is already within galloping distance.
        let pace = mounted_charge_pace(e, gap, army);
        let mut speed = self.speed_at_pace(i, pace, true, army && pace == 2 && gap >= GALLOP_M);
        let probe = e.pos + dir * terrain_look(e);
        let cost = self.terrain.move_cost(probe, e.kind, false, true, self.env.wet);
        let slope = self.terrain.slope_along(e.pos, dir);
        speed = ground_speed(speed, cost, Terrain::slope_factor(slope, e.kind));
        let f = &self.reg.formations[e.form];
        if !f.all_round && f.file_w < 2.0 && wrap_angle(dir.bearing() - e.facing).abs() > ABOUT_FACE_RAD {
            speed *= ABOUT_FACE_SPEED;
        }
        dir * (speed * self.dt).min(to.len())
    }

    /// Stake-carrying units that stand still out of contact plant a band of stakes just before their
    /// front (cells repainted as `stakes` terrain), once per halt.
    fn plant_stakes(&mut self) {
        let Some(sk) = self.reg.terrain_id("stakes") else { return };
        let sk = sk as u8;
        let dt = self.dt;
        for i in 0..self.els.len() {
            let e = &self.els[i];
            if !e.stakes || !e.active() || e.state.fleeing() {
                continue;
            }
            if e.vel.len() > 0.1 || e.melee_any {
                self.els[i].halt_s = 0.0;
                continue;
            }
            if self.els[i].halt_s < 0.0 {
                continue;
            }
            self.els[i].halt_s += dt;
            if self.els[i].halt_s < self.tun.stake_plant_s {
                continue;
            }
            self.els[i].halt_s = -1.0;
            let ob = self.obbs[i];
            let cell = self.terrain.cell;
            let n = ((2.0 * ob.hw) / cell).ceil().max(1.0) as i32;
            for k in 0..=n {
                let u = -ob.hw + (2.0 * ob.hw) * k as f32 / n as f32;
                let p = ob.c + ob.right * u + ob.fwd * (ob.hd + 3.0);
                if self.terrain.in_bounds(p) {
                    let ix = self.terrain.idx(p);
                    let cur = self.terrain.kind[ix] as usize;
                    if !self.terrain.defs[cur].water && self.terrain.defs[cur].foot < 50.0 {
                        self.terrain.kind[ix] = sk;
                        self.terrain.version += 1;
                    }
                }
            }
            let name = self.els[i].name.clone();
            self.event("stakes", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name} plant their stakes"));
        }
    }

    pub fn movement_phase(&mut self) {
        self.plant_stakes();
        let mut turns: Vec<TurnStep> = if self.tun.turn_commit_k > 0.0 {
            self.els.iter().map(|e| TurnStep { facing_before: e.facing, about_cost: 0.0 }).collect()
        } else {
            Vec::new()
        };
        let dt = self.dt;
        let dtm = dt / 60.0;
        let n = self.els.len();
        let wet = self.env.wet;
        let mut recoiled: Vec<usize> = vec![];
        let mut router_passes = Vec::new();
        if self.tun.screen_pass_k > 0.0 {
            self.screen_pass();
        }
        if self.tun.horse_lane_k > 0.0 {
            self.horse_lanes();
        }
        // (phys.rs) friends standing inside each other draw apart before anyone marches: stepping
        // out comes first in the tick's pace (a charging body's whole pace would go on the charge)
        self.resolve_friend_overlaps(false);
        // Some changes of formation finish inside the loop even in flight. Decide
        // eligibility once so both crowds use the same status with their tick-start
        // footprints. A change pending or in progress waits until the next full tick.
        let spreading = (self.tun.flee_clear_k >= 2.0).then(|| {
            self.els.iter().enumerate().map(|(i, e)| {
                e.ph.fleeing0 && self.fugitive_crowd(i) && !e.feigning
                    && e.form_left == 0.0 && self.reg.formations[e.form].formed_order()
                    && (e.kind == Kind::Cavalry || (self.tun.flee_clear_k >= 3.0 && e.kind == Kind::Infantry && self.foot_clear_to_spread(i)))
            }).collect::<Vec<_>>()
        });
        // Reinforcements are already in the grid. Only pursuers added below are missing.
        let returns_start = self.arrive_new.len();
        for i in 0..n {
            // (flee_off_k) a pursuer that followed fugitives off the map rides back onto it
            // (phys.rs) ... when the ground where it rides back on is clear
            // (return_fix_k) it comes back wholly on the map, as an arriving reinforcement does
            // (arrive_inside_k): left where it rode off, straddling the edge, its cells were held on
            // the field while its box was not, and two such bodies' cells closed on each other
            // (Austerlitz s2 t 35194, 21e Ligne 1/3 and 13e Legere 3/3 at x ~13,190 of 13,200)
            if self.tun.return_fix_k > 0.0 && self.els[i].off_until > 0.0 && self.t >= self.els[i].off_until && !self.els[i].present {
                let e = &self.els[i];
                let r = 0.5 * e.width.max(e.depth) + 1.0;
                let (w, h) = (self.terrain.width, self.terrain.height);
                let p = V2::new(e.pos.x.clamp(r, (w - r).max(r)), e.pos.y.clamp(r, (h - r).max(r)));
                let shift = p - e.pos;
                if shift.len2() > 1e-6 {
                    self.move_unplaced(i, shift);
                    self.els[i].goal += shift;
                }
            }
            if self.els[i].off_until > 0.0 && self.t >= self.els[i].off_until && !self.els[i].present && self.return_clear(i, &self.arrive_new[returns_start..]) {
                if crate::dbg_env("BSIM_DEBUG_OCC").is_some() {
                    let e = &self.els[i];
                    eprintln!("offmap_return t={:.0} {} st={:?} mode={:?} pos ({:.1},{:.1}) f {:.0} w {:.1} d {:.1} new {:?}", self.t, e.name, e.state, e.mode, e.pos.x, e.pos.y, e.facing.to_degrees(), e.width, e.depth,
                        self.arrive_new.iter().map(|&j| (self.els[j].name.clone(), self.obbs_gap_dbg(i, j))).collect::<Vec<_>>());
                }
                let e = &mut self.els[i];
                e.off_until = 0.0;
                e.present = true;
                e.act = Act::Idle;
                e.charge = None;
                self.arrive_new.push(i);
            }
            if !self.els[i].active() {
                continue;
            }
            // (phys.rs) the rest of a step back, a lull or a recoil, walked over the following ticks
            self.apply_pending(i);
            {
                let e = &mut self.els[i];
                if e.recoil && e.recoil_t > 0.0 && self.t >= e.recoil_t {
                    e.recoil = false;
                    e.recoil_t = 0.0;
                    if e.mode == Mode::Hold && !e.state.fleeing() {
                        recoiled.push(i);
                    }
                }
            }
            let e = &mut self.els[i];
            e.mv_speed = 0.0;
            // ---- formation change
            // A charge or morale check can scatter a battalion even on the
            // last tick of forming square. Abandon the drill on the ground
            // already reached, without issuing a new formation to fugitives.
            let square_lost = e.state.fleeing() && e.form_left != 0.0 && e.form_target != e.form
                && self.reg.formations[e.form_target].id == "square";
            if square_lost {
                e.form_target = e.form;
                e.form_left = 0.0;
            }
            if self.els[i].form_left < 0.0 {
                let tgt = self.els[i].form_target;
                let t = self.form_change_s(i, tgt);
                let mut c = self.els[i].clone();
                c.form = tgt;
                c.ranks = match c.spawn_ranks { Some((f, r)) if f == tgt => r.max(1.0), _ => self.reg.formations[tgt].ranks.max(1.0) };
                self.recompute_dims(&mut c);
                let e = &mut self.els[i];
                e.form_left = t;
                e.phs.fw0 = e.width;
                e.phs.fd0 = e.depth;
                e.phs.fwt = c.width;
                e.phs.fdt = c.depth;
                e.phs.ft = t;
                e.phs.fwait = 0.0;
            }
            if self.els[i].form_left > 0.0 {
                // (phys.rs) the footprint changes as the files and ranks march to their new places,
                // from the old to the new over the change time about the body's centre, and only
                // where there is room for it: a body that finds its new ground held waits for it
                // (at most the change time again, then gives the change up)
                let e = &self.els[i];
                let left = (e.form_left - dt).max(0.0);
                let p = if e.phs.ft > 0.0 { 1.0 - left / e.phs.ft } else { 1.0 };
                let (w, d) = (e.phs.fw0 + (e.phs.fwt - e.phs.fw0) * p, e.phs.fd0 + (e.phs.fdt - e.phs.fd0) * p);
                let ft = &self.reg.formations[e.form_target];
                let formed_as = e.fighting() && e.men > 0.0 && e.kind != Kind::Artillery && (ft.formed_order() || self.reg.formations[e.form].formed_order());
                let mut abandoned = false;
                if self.reshape_to(i, w, d, formed_as) {
                    self.els[i].form_left -= dt;
                } else {
                    let e = &mut self.els[i];
                    e.phs.fwait += dt;
                    if e.phs.fwait > e.phs.ft.max(30.0) {
                        e.form_target = e.form;
                        e.form_left = 0.0;
                        abandoned = true;
                    }
                }
                let e = &mut self.els[i];
                if e.form_left <= 0.0 && !abandoned {
                    e.form_left = 0.0;
                    e.form = e.form_target;
                    e.ranks = match e.spawn_ranks { Some((f, r)) if f == e.form => r.max(1.0), _ => self.reg.formations[e.form].ranks.max(1.0) };
                    // (the ranks a defile doubled were those of the old formation: the new one
                    // stands at its own, with none to give back -- Waterloo s1, 1er Ligne 2/2
                    // deepened at a defile in column, deployed into line3 and then 'restored' it
                    // rank by rank to a 271 x 1.0 m line one man deep at 13:47; thin_bodies_report.md)
                    e.phs.defile = 0.0;
                    let mut c = e.clone();
                    self.recompute_dims(&mut c);
                    let fa = self.formed_body(i);
                    self.reshape_to(i, c.width, c.depth, fa);
                    let e = &mut self.els[i];
                    e.seg = [0.0; NSEG];
                    let fid = self.reg.formations[e.form].id.clone();
                    if fid == "square" {
                        let name = e.name.clone();
                        let (sd, cm) = (e.side as i32, e.cmd as i32);
                        self.event("formed_square", sd, cm, i as i32, format!("{name} forms square"));
                    }
                }
                if self.els[i].form_left > 0.0 && !self.els[i].state.fleeing() {
                    self.els[i].vel = V2::ZERO;
                    continue;
                }
            }
            if !square_lost && self.tick % 15 == (i as u64 % 15) && self.els[i].form_left <= 0.0 {
                if self.lat_body(i) {
                    self.defile_restore(i);
                }
                let mut c = self.els[i].clone();
                self.recompute_dims(&mut c);
                let fa = self.formed_body(i);
                self.reshape_to(i, c.width, c.depth, fa);
            }
            // (path_k) The 100 m threshold starts a search. A detour can still have
            // corners left when its destination is close as the crow flies.
            let e = &self.els[i];
            let g0 = e.via.front().copied().unwrap_or(e.goal);
            // Skirmish orders leave their explicit waypoints in via. A detour around
            // the screen's own line lasts only for this advance to the same goal.
            let screen_leg = if self.tun.skirm_advance_k > 0.0 && e.mode == Mode::Skirmish && !e.route.is_empty() {
                let keep = self.outward_screen(i) && e.via.is_empty() && e.route_for.dist(g0) <= e.obb().radius().max(20.0);
                if !keep {
                    self.els[i].route.clear();
                }
                keep
            } else {
                false
            };
            let e = &self.els[i];
            let can_route = self.tun.path_k > 0.0
                && !e.state.fleeing()
                && matches!(e.act, Act::Moving)
                && matches!(e.mode, Mode::Move | Mode::Attack | Mode::Withdraw | Mode::Leave | Mode::Rally)
                && !e.closing;
            let routed = can_route && (e.pos.dist(g0) > 100.0 || e.route.len() > 1 && e.route_for.dist(g0) <= e.obb().radius().max(20.0));
            if routed {
                self.update_route(i, g0);
            }
            let e = &self.els[i];
            let ut = &self.reg.unit_types[e.ut];
            let f = &self.reg.formations[e.form];
            let (retreat, refuge) = self.retreat_route(i);
            let to_refuge = refuge.map(|(p, r, _)| e.pos.dist(p) > r).unwrap_or(false);
            // (line_charge_k) the facing a formed body closing with the enemy front keeps: square
            // to the face before it (set below), instead of its direction of march
            let mut sq_want: Option<f32> = None;
            let mut camp_step = false; // a short lateral walk inside a refuge, keeping the same facing
            let pursuit_canter = (self.tun.army_pursuit_k > 0.0 && e.act == Act::Pursuing && e.army_pursuit && matches!(e.kind, Kind::Cavalry | Kind::Chariot))
                // (wing_pursuit_k) and horse driving off beaten horse, as far as its horses last
                || (e.act == Act::Pursuing && self.wing_pursuit(i));
            let formed_line = !f.all_round && f.file_w < 2.0 && !e.state.fleeing() && !matches!(e.kind, Kind::Elephant | Kind::Chariot | Kind::Artillery | Kind::Engine);
            // ---- choose destination and pace
            let (dest, pace): (Option<V2>, u8) = match (e.state, e.act) {
                (_, Act::Rampage) => (Some(e.pos + e.rampage_dir * 100.0), 2),
                (MState::Routing | MState::Broken, _) if !e.feigning => {
                    // fugitives run until they feel safe, then drift rearward and stop
                    let near_d = e.nearest_enemy.map(|x| x.1).unwrap_or(1e9);
                    let mut away = retreat;
                    let mut threat = V2::ZERO;
                    if let Some((j, d)) = e.nearest_enemy {
                        if d < 300.0 {
                            threat = (e.pos - self.els[j as usize].pos).norm();
                            away = (away + threat).norm();
                        }
                    }
                    // (flee_clear_k) for the open ground, clear of formed enemies (tactics.rs clear_flight)
                    let away = if self.tun.flee_clear_k > 0.0 { self.clear_flight(i, retreat, threat) } else { away };
                    let since = self.t - e.rout_t;
                    // (fug_interval_k) round a formed friend in the way, into the interval (tactics.rs)
                    let away = if self.tun.fug_interval_k > 0.0 { self.interval_heading(i, away) } else { away };
                    let at_camp = self.tun.refuge_safe_k > 0.0 && !to_refuge && matches!(refuge, Some((_, _, false))) && !e.melee_any;
                    let step = spreading.as_deref().and_then(|eligible| self.spread_fugitives(i, away, at_camp, eligible));
                    let run = || Some(e.pos + step.unwrap_or(away * 200.0));
                    if at_camp {
                        // (refuge_safe_k) in the camp: they stop among their own (Xen. Hell. 6.4.14)
                        let next = step.map(|d| e.pos + d).filter(|x| refuge.is_some_and(|(p, r, _)| x.dist(p) <= r));
                        if next.is_some() {
                            camp_step = true;
                            sq_want = Some(e.facing);
                        }
                        (next, 0)
                    } else if to_refuge {
                        // still short of the camp / ships: keep going, at a walk once out of reach
                        (run(), if near_d > 450.0 && since > 120.0 { 0 } else { 2 })
                    } else if near_d > 900.0 && since > 180.0 {
                        // (phys.rs) ... but not on a formed body's ground: they walk out of it first
                        match self.on_ground_of(i, true) {
                            Some(v) => (Some(e.pos + v.norm() * 50.0), 0),
                            None => (None, 0),
                        }
                    } else if near_d > 450.0 && since > 120.0 {
                        (run(), 0)
                    } else {
                        (run(), 2)
                    }
                }
                (MState::Rallying | MState::Surrendered | MState::Gone, _) => (None, 0),
                (_, Act::Melee | Act::Lull | Act::Firing) => (None, 0),
                (_, Act::Charging) | (_, Act::Pursuing) => match e.charge {
                    Some(t) => {
                        let tp = self.els[t as usize].pos;
                        let d = e.obb().gap(&self.els[t as usize].obb());
                        let pace = if matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) {
                            // (army_pursuit_k) horse riding down a beaten army keeps a canter between
                            // its gallops (see `canter` below)
                            mounted_charge_pace(e, d, pursuit_canter)
                        } else if d < self.tun.inf_charge_dist || e.act == Act::Pursuing {
                            2
                        } else {
                            1
                        };
                        // (line_charge_k) a formed body runs straight at the enemy face across its
                        // own frontage, square to it, inclining (oblique step, at most 1:3) only as
                        // far as it must to cover that face and never toward a neighbour in line;
                        // it does not converge on the enemy body's centre (Polybius 15.13-14;
                        // Hdt 6.111-112; line_dressing.md)
                        // (barred_k) a charge held up by its own neighbour (it ran at the enemy body's
                        // centre, off to one side) closes instead on the enemy face before its own
                        // frontage, as line_charge_k: it does not stand short of the enemy behind a friend
                        // (a friend before its own front is another matter: it presses on its back)
                        let byfr = self.tun.barred_k > 0.0 && e.kind == Kind::Infantry && e.charge_byfr > 0.0 && e.act == Act::Charging && formed_line && !self.els[t as usize].state.fleeing() && !self.friend_ahead(i);
                        // (barred_hold_k) horse as well: a body in close order whose gallop its own
                        // neighbour holds up, as foot's run
                        let byfr = byfr || self.tun.barred_hold_k > 0.0 && self.tun.barred_k > 0.0 && e.kind == Kind::Cavalry && e.charge_byfr > 0.0 && e.act == Act::Charging && formed_line && !self.els[t as usize].state.fleeing() && !self.friend_ahead(i);
                        let lc = if (self.tun.line_charge_k > 0.0 || byfr) && e.act == Act::Charging && formed_line && !self.els[t as usize].state.fleeing() { self.square_to(i, t as usize) } else { None };

                        if let Some((b, u, l)) = lc {
                            let fwd = V2::from_bearing(b);
                            let right = fwd.perp();
                            let ahead = d.max(0.0) + 5.0;
                            let need = u.signum() * (u.abs() - (0.5 * e.width - l).abs()).max(0.0);
                            let mut lat = need.clamp(-ahead / 3.0, ahead / 3.0);
                            let dr = self.dressing(i, fwd, right);
                            if (lat > 0.0 && !dr.free_r) || (lat < 0.0 && !dr.free_l) {
                                lat = 0.0;
                            }
                            sq_want = Some(b);
                            (Some(e.pos + fwd * ahead + right * lat), pace)
                        } else {
                            (Some(tp), pace)
                        }
                    }
                    None => (None, 0),
                },
                // (face_k) halted to form front against a threat on its march
                (_, Act::Idle) if e.front_hold => (None, 0),
                // (sup_hold_k) halted at its station behind a friend across its way
                (_, Act::Idle) if e.sup_hold && e.mode == Mode::Attack => (None, 0),
                // (march_hold_k) ... and on a move, withdraw or hold march
                (_, Act::Idle) if e.sup_hold && self.tun.march_hold_k > 0.0 => (None, 0),
                (_, Act::Milling) => (Some(e.goal), 0),
                (_, Act::Evading) => (Some(e.goal), 2),
                _ => {
                    // (close_k) closing an interval: the men side-step along the front, no wheel
                    if e.closing {
                        sq_want = Some(e.goal_facing);
                    }
                    // (screen_pass_k) light troops giving way to their own line step back through
                    // it facing the enemy, as men retiring a few paces do; they do not face about
                    if e.screen_back.is_some() {
                        sq_want = Some(e.goal_facing);
                    }
                    // (line_charge_k) closing on the enemy front at a walk: the front turns square
                    // to the face before it as it comes within charge distance
                    if self.tun.line_charge_k > 0.0 && formed_line && e.mode == Mode::Attack && e.act == Act::Moving && e.via.is_empty() {
                        if let Some((j, d)) = e.front_enemy {
                            // (axis_keep_k) not onto a foe it has let go off its ordered axis
                            let let_go = self.tun.axis_keep_k > 0.0 && crate::geom::wrap_angle((self.els[j as usize].pos - e.pos).bearing() - e.axis).abs() > std::f32::consts::FRAC_PI_4;
                            if d < 2.0 * self.tun.inf_charge_dist && !self.els[j as usize].state.fleeing() && !let_go {
                                sq_want = self.square_to(i, j as usize).map(|s| s.0);
                            }
                        }
                    }
                    // round_flank swept this sidestep with the original
                    // facing. Wheeling here invalidates that clearance.
                    if e.flank_step && e.act == Act::Moving {
                        sq_want = Some(e.facing);
                    }
                    let g = e.via.front().copied().unwrap_or(e.goal);
                    let reach = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
                    let g = match e.route.front() {
                        Some(&p) if screen_leg || routed && e.route_for.dist(g) <= reach.max(20.0) => p,
                        _ => g,
                    };
                    let pace = match e.mode {
                        Mode::Feint => 2,
                        Mode::Withdraw | Mode::Leave => e.pace.max(1),
                        _ => e.pace,
                    };
                    (Some(g), pace)
                }
            };
            let mounted = f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
            let tracked = false;
            // (ha_evade) horse archers keeping their distance from foot need only a canter (~6 m/s,
            // 4.4-7.5: horses.md), twice a running legionary's pace and a gait a horse keeps up for
            // many minutes; galloping away each time foot comes on would blow the horses within
            // three minutes (gallop_blow_s) and leave them to be caught at a walk
            let canter = (self.tun.ha_evade > 0.0 && e.act == Act::Evading && pace == 2 && self.horse_archer_kind(i, false) && !self.ha_cav_near(i))
                || (pursuit_canter && pace == 2 && e.charge.map(|t| e.obb().gap(&self.els[t as usize].obb()) >= GALLOP_M).unwrap_or(false));
            let fleeing = e.state.fleeing() && !e.feigning;
            let mut speed = self.speed_at_pace(i, pace, mounted, canter);
            let Some(dest) = dest else {
                // stationary: turn to goal facing / target
                let face_to = match e.target {
                    Some(t) if e.act == Act::Firing || e.mode == Mode::Hold || e.mode == Mode::Bombard => {
                        let b = (self.els[t as usize].pos - e.pos).bearing();
                        // (line_face_k) a formed body turns square to the face of the enemy body
                        // before it, not onto its centre (Polybius 18.29; audit F9)
                        let b = if self.tun.line_face_k > 0.0 && f.file_w < 2.0 { self.square_to(i, t as usize).map(|s| s.0).unwrap_or(b) } else { b };
                        // (turn_commit_k) a formed body in line shoots at a target within its fire
                        // arc from the line's front, it does not wheel onto each target's centre:
                        // each body of a line turned to its own nearest foe stood the line in a
                        // zigzag (facing_jitter_report.md)
                        let keep = self.tun.turn_commit_k > 0.0 && f.file_w < 2.0 && crate::geom::wrap_angle(b - e.goal_facing).abs() <= self.tun.fire_arc_deg.to_radians();
                        if keep || self.tun.x_a > 0.0 && e.mode == Mode::Hold && crate::geom::wrap_angle(b - e.goal_facing).abs() > self.tun.fire_arc_deg.to_radians() { e.goal_facing } else { b }
                    }
                    _ => self.stationary_facing(i),
                };
                let turn = self.turn_rate(i);
                let all_round = f.all_round;
                let about = self.about_face_ok(i, face_to);
                let kl = self.klisis_ok(i, face_to);
                let e = &mut self.els[i];
                // locked in hand contact a close-order body cannot wheel (see below)
                let locked = e.act == Act::Melee || e.melee_any || (!e.contacts.is_empty() && f.file_w < 2.0);
                if !all_round && !locked {
                    if f.file_w >= 2.0 && self.tun.loose_turn_clear > 0.0 && self.tun.ltc_pivot > 0.0 {
                        self.loose_turn(i, face_to, turn, dt);
                    } else if let Some(sg) = kl {
                        // (klisis_k) a deep body faces to the flank by files where it stands
                        self.klisis(i, sg);
                    } else if about {
                        // (front_k) more than a right angle off: the men face about where they stand
                        let e = &mut self.els[i];
                        e.facing = wrap_angle(e.facing + std::f32::consts::PI);
                    } else {
                        let f0 = e.facing;
                        e.turn_toward(face_to, turn, dt);
                        let f1 = e.facing;
                        if (f.file_w >= 2.0 && !self.turn_clear(i, f0, f1)) || !self.friend_turn_clear(i, f0, f1) {
                            self.els[i].facing = f0;
                        }
                        // (line_change_k) a line with no room to wheel to its front ploys into its column
                        if self.els[i].facing == f0 && self.els[i].facing != face_to {
                            self.line_change(i, f0, face_to, turn, dt);
                        }
                    }
                }
                let e = &mut self.els[i];
                e.vel = V2::ZERO;
                self.relax_segments(i);
                self.give_way(i, true);
                continue;
            };
            let to = dest - e.pos;
            let dist = to.len();
            // (via_reach_k) a waypoint is passed once under the footprint, or, held up by friends,
            // within the body's half-diagonal of it
            if self.tun.via_reach_k > 0.0 && dist >= 3.0 && e.via.front().map(|v| v.dist(dest) < 0.01).unwrap_or(false) {
                // A local detour starts from rest after waiting behind a
                // friend. The old velocity says nothing about whether the
                // new leg is blocked. A wide line can be within one radius
                // of the turn yet still have its entire flank to clear.
                let held = e.vel.len() < 0.1 && dist < e.obb().radius()
                    && (e.via.len() <= e.ordered_via || self.collide_len(i, to * (1.0 / dist), 0.5) < 0.05);
                if e.obb().contains(dest) || held {
                    self.els[i].pass_waypoint();
                    continue;
                }
            }
            // (phys.rs) its place within its own footprint's half-diagonal and the ground toward it
            // held by a formed body it cannot enter (a friend standing on part of it): the body is
            // at its place, as a waypoint is passed when so held (via_reach_k). It halts there and
            // dresses to its front; it does not tread on the spot, facing about each time the place
            // shifts behind it (Austerlitz s1, Galicia Musketeers 2/2, 09:02-09:38: Moving at
            // 0.01 m/s, an about-face every ~40 s)
            let ordered = self.ordered_march(i);
            let station = matches!(e.mode, Mode::Move | Mode::Hold) && e.act == Act::Moving;
            let held_at = self.tun.via_reach_k > 0.0
                && self.tun.unjam_k > 0.0
                && dist >= 3.0
                && e.via.is_empty()
                && e.route.is_empty()
                && !e.state.fleeing()
                && dist < 0.5 * (e.width * e.width + e.depth * e.depth).sqrt()
                && self.formed_body(i)
                && self.collide_len(i, to * (1.0 / dist), 0.5) < 0.05;
            // (lattice_k 3) a formed friend holds the ground by its cells, which collide_len does not
            // read: the body made no way toward its place over the last tick, its cells' fit included
            // (the march step's cells walk and the fit draws the frame back as far). Gaugamela s1, the
            // Peloponnesian hoplites set 5 m off their place stood 'Moving' toward it, faced about
            // (-151 deg), 06:45 to the end, 0.15 m a step made and given back each tick.
            let held_at = held_at || {
                let e = &self.els[i];
                self.tun.via_reach_k > 0.0
                    && self.tun.unjam_k > 0.0
                    && self.lat_body(i)
                    && dist >= 3.0
                    && e.via.is_empty()
                    && e.route.is_empty()
                    && !e.state.fleeing()
                    && dist < 0.5 * (e.width * e.width + e.depth * e.depth).sqrt()
                    && if station {
                        // Waiting for a slot is reversible. Last tick's speed
                        // says nothing about whether that slot is now open.
                        !self.station_clear(i, to * (1.0 / dist))
                    } else {
                        (e.phs.last_march || e.phs.last_moving)
                            && e.phs.last_net.dot(to * (1.0 / dist)) < 0.05
                    }
            };
            // update_route kept this corner because cutting to the next leg
            // would cross an obstacle. Approach the point itself, using the
            // same point equality tolerance as the route pop below.
            let corner = routed && e.route.len() > 1 && e.route.front() == Some(&dest);
            let arrival = if corner || camp_step { 0.01 } else { 3.0 };
            if dist < arrival || held_at {
                let e = &mut self.els[i];
                e.vel = V2::ZERO;
                e.closing = false;
                if e.route.front().map(|p| p.dist(dest) < 0.01).unwrap_or(false) {
                    e.route.pop_front();
                    continue;
                }
                if let Some(point) = e.via.front() {
                    // A pursuit or evasion can reach its own destination
                    // while an entirely different ordered turn is pending.
                    if point.dist(dest) < 0.01 {
                        e.pass_waypoint();
                    }
                    // At the refuge the evasion is finished even though the
                    // ordered march is not. Leaving Evading set here causes
                    // the screen to renew the same escape on every decision.
                    if e.act == Act::Evading {
                        e.evade_left = 0.0;
                        e.act = Act::Idle;
                    }
                    continue;
                }
                e.pursue_spent = false; // back on its station
                match e.mode {
                    Mode::Hold if station => e.act = Act::Idle,
                    Mode::Move | Mode::Withdraw => {
                        if e.act != Act::Charging && e.act != Act::Pursuing && e.act != Act::Milling && e.act != Act::Evading {
                            if held_at && e.mode == Mode::Withdraw && e.recoil {
                                // As in march_hold, reform where the recoil was stopped.
                                // A Hold on the blocked point would turn the riders back
                                // toward it each time they try to dress their ranks.
                                e.goal = e.pos;
                            }
                            e.mode = Mode::Hold;
                            e.act = Act::Idle;
                            if e.recoil && e.recoil_t <= 0.0 {
                                // re-form before coming on again. Waterloo: 6-15 charges on the squares in
                                // about 2 h (melee_dynamics.md) is an 8-20 min cycle; less the ~3-4 min
                                // ride back and forward, about 5 min to dress ranks and blow the horses.
                                e.recoil_t = self.t + 300.0;
                            }
                        }
                    }
                    _ => {}
                }
                if e.act == Act::Evading {
                    e.evade_left = 0.0;
                    e.act = Act::Idle;
                }
                let gf = e.goal_facing;
                let locked = e.melee_any || !e.contacts.is_empty();
                let free = f.all_round || f.file_w >= 2.0 || !locked;
                let turn = self.turn_rate(i);
                // locked in hand contact a close-order body cannot wheel (see below)
                if let Some(sg) = self.klisis_ok(i, gf).filter(|_| free) {
                    // (klisis_k) a deep body faces to the flank by files where it stands
                    self.klisis(i, sg);
                } else if free && self.about_face_ok(i, gf) {
                    let e = &mut self.els[i];
                    e.facing = wrap_angle(e.facing + std::f32::consts::PI);
                } else if free {
                    let f0 = self.els[i].facing;
                    self.els[i].turn_toward(gf, turn, dt);
                    if !self.friend_turn_clear(i, f0, self.els[i].facing) {
                        self.els[i].facing = f0;
                    }
                    // (line_change_k) a line with no room to wheel to its front ploys into its column
                    if self.els[i].facing == f0 && self.els[i].facing != gf {
                        self.line_change(i, f0, gf, turn, dt);
                    }
                }
                self.relax_segments(i);
                self.give_way(i, true);
                continue;
            }
            let dir = to * (1.0 / dist);
            // terrain & slope
            let look = terrain_look(e);
            // At a turn, the next step ends at the corner even when the
            // usual look ahead would fall on the cliff beyond it.
            let probe = e.pos + dir * if corner { look.min(dist) } else { look };
            // the map edge is no obstacle to a body marching off the field in order (Leonidas'
            // dismissed allies). Fugitives stay on the map: the historical pursuit ran on for
            // kilometres beyond any battlefield map (Pydna, Zama), and the edge stands in for that
            // ground where pursuers keep catching them. An off-map pursuit model would replace this.
            // (flee_off_k) ... nor to fugitives: they run off the field (the pursuit beyond it is
            // flee_off_pursuit's)
            // (map_edge_k) ... nor to a broken army's body marching off under the general retreat (retreat_off_k)
            let retreat_off = self.tun.map_edge_k > 0.0 && self.tun.retreat_off_k > 0.0 && !fleeing && e.mode == Mode::Withdraw && self.sides[e.side as usize].broken;
            let exiting = (e.mode == Mode::Leave && !fleeing || fleeing && self.tun.flee_off_k > 0.0 || retreat_off) && !self.terrain.in_bounds(probe);
            let cost = if exiting { 1.0 } else { self.terrain.move_cost(probe, e.kind, tracked, mounted, wet) };
            let kind = e.kind;
            let cost_at = |w: &World, p: V2| w.terrain.move_cost(p, kind, tracked, mounted, wet);
            let slope = self.terrain.slope_along(e.pos, dir);
            let sf = Terrain::slope_factor(slope, e.kind);
            let mut step_dir = dir;
            let mut cost_used = cost;
            if cost >= 99.0 {
                // A march that started inside 100 m has had no search. Only ask for
                // one when the usual probe hits an obstacle before a passable goal.
                // The same cooldown applies even when there is no way round.
                if can_route && !routed && self.t >= e.route_t && dist > look && cost_at(self, dest) < 99.0 {
                    let route = self.plan_route(i, dest);
                    let e = &mut self.els[i];
                    e.set_route(route, dest, self.t);
                    if e.route.len() > 1 {
                        e.vel = V2::ZERO;
                        continue;
                    }
                }
                let e = &self.els[i];
                // try to slide around the obstacle
                let mut found = false;
                for ang in [0.6f32, -0.6, 1.2, -1.2, 1.8, -1.8] {
                    let d2 = V2::from_bearing(dir.bearing() + ang);
                    let p2 = e.pos + d2 * (e.depth * 0.5 + 3.0);
                    let c2 = self.terrain.move_cost(p2, e.kind, tracked, mounted, wet);
                    if c2 < 99.0 {
                        step_dir = d2;
                        cost_used = c2;
                        found = true;
                        break;
                    }
                }
                // (phys.rs) a body standing on ground it cannot be on (driven into the sea or onto a
                // cliff before the ground stopped it) makes for the nearest ground it can stand on
                if !found && cost_at(self, e.pos) >= 99.0 {
                    'out: for r in [0.5f32, 1.0, 2.0, 4.0] {
                        for k in 0..16 {
                            let d2 = V2::from_bearing(k as f32 * std::f32::consts::PI / 8.0);
                            let p2 = e.pos + d2 * (r * (e.depth * 0.5 + 3.0));
                            let c2 = cost_at(self, p2);
                            if c2 < 99.0 {
                                step_dir = d2;
                                cost_used = c2;
                                found = true;
                                break 'out;
                            }
                        }
                    }
                }
                if !found {
                    let e = &mut self.els[i];
                    e.vel = V2::ZERO;
                    if fleeing {
                        // trapped against water/cliff: men are cut down or surrender
                        e.cohesion = 0.0;
                    }
                    continue;
                }
            }
            let e = &self.els[i];
            speed = ground_speed(speed, cost_used, sf);
            // Men under a march or quick-step order keep to an effort they can sustain, not to a
            // speed: on soft ground, uphill and under heavy armour they slow down until the energy
            // cost falls back to it (self_paced_effort.md). A charge is near-maximal effort: the ground
            // decides how fast that gets them, and above critical power it spends the W' reserve.
            if !mounted && !fleeing && e.kind == Kind::Infantry {
                let (eta, sink) = ground_energetics(&self.terrain, e.pos, wet, self.env.w.snow_cm);
                let effort = match pace {
                    0 => crate::physio::EFFORT_MARCH,
                    1 => crate::physio::EFFORT_QUICK,
                    _ => crate::physio::EFFORT_CHARGE,
                };
                let (load, limb) = (ut.load_kg, ut.limb_load_kg);
                let target = effort * crate::physio::man_p_max(e.quality) * crate::physio::capacity(e.core, e.dehyd);
                let ve = crate::physio::effort_speed(crate::physio::MAN_KG, load, limb, slope, eta, sink, target, speed.max(0.05));
                speed = speed.min(ve);
            }
            // dressing ranks: a formed body that has got ahead of its neighbours in the line checks
            // its pace until they come up, so a line advances as a line (line_dressing.md)
            // On an ordered approach the final battle line may lie across
            // the route. Dressing on that axis before the last bend slows
            // the head of a column for the very files it must clear.
            if e.ordered_via == 0 && !fleeing && f.file_w < 2.0 && !f.all_round && e.mode == Mode::Attack && e.act == Act::Moving && e.contacts.is_empty() && !e.melee_any && !self.resupply_due(i) {
                let fwd = V2::from_bearing(e.axis);
                let dr = self.dressing(i, fwd, fwd.perp());
                if dr.lead > 3.0 {
                    speed *= (1.0 - (dr.lead - 3.0) / 20.0).clamp(0.15, 1.0);
                }
            }
            let e = &self.els[i];
            // facing: wheel toward movement direction (formed bodies only advance where they face)
            // (turn_commit_k) a formed body a few paces from its place steps there keeping its front
            // (the side and back steps), it does not wheel toward each step
            let step_keep = self.tun.turn_commit_k > 0.0 && formed_line && e.act == Act::Moving && dist < crate::tactics::STEP_KEEP_M;
            let want = if step_keep && sq_want.is_none() { e.goal_facing } else { sq_want.unwrap_or(step_dir.bearing()) };
            let diff = wrap_angle(want - e.facing).abs();
            let turn = self.turn_rate(i);
            let all_round = f.all_round;
            let loose = f.file_w >= 2.0 || f.mounted && f.file_w >= 2.0;
            // (fug_solid_k) a fugitive crowd turns its men, not its ground, into a formed enemy
            let fug_turn = fleeing && self.tun.fug_solid_k > 0.0;
            let pivot = loose && !fug_turn && self.tun.loose_turn_clear > 0.0 && self.tun.ltc_pivot > 0.0;
            if pivot {
                self.loose_turn(i, want, 1.2, dt);
            } else if fug_turn {
                self.fugitive_turn(i, want, 1.2, dt);
            }
            let (f, ut) = (&self.reg.formations[self.els[i].form], &self.reg.unit_types[self.els[i].ut]);
            let e = &self.els[i];
            let loose_turn_ok = if pivot || fug_turn {
                false // turned above
            } else if fleeing || loose {
                let f0 = e.facing;
                let f1 = wrap_angle(f0 + wrap_angle(want - f0).clamp(-1.2 * dt, 1.2 * dt));
                self.turn_clear(i, f0, f1) && self.loose_room(i, f0, f1)
            } else {
                true
            };
            // (retire_face_k) a formed body falling back under orders while an enemy's points still
            // hold it (pedem: combat.rs pedem_referre) steps back facing that enemy at its walk -- the
            // pedem_referre step, ut.walk x formation speed x (1 - fatigue/2) -- and faces about only
            // once it is clear (tactics.rs pedem_hold). Morgan: the militia 'kept up a Fire by
            // Regiments retreating'; Livy 8.8.9 'pedem referentes'.
            // A beaten-off assault also withdraws in order. Its feigned flight
            // skips pedem_hold, so use live contacts to tell when it is clear.
            let held = if e.repulsed { !e.contacts.is_empty() } else { e.pedem.is_some() };
            let backstep = self.tun.retire_face_k > 0.0 && !fleeing && !loose && !all_round && held && e.mode == Mode::Withdraw;
            let back_v = ut.walk * f.speed.max(0.05) * (1.0 - 0.5 * e.fatigue);
            let kl = if backstep || fleeing || loose || all_round { None } else { self.klisis_ok(i, want) };
            let e = &mut self.els[i];
            if backstep {
                speed = speed.min(back_v);
            } else if fleeing || loose {
                // individuals simply turn and go
                if loose_turn_ok {
                    e.turn_toward(want, 1.2, dt);
                }
            } else if let Some(sg) = kl {
                // (klisis_k) a deep body faces to the flank by files where it stands
                self.klisis(i, sg);
                speed *= 0.3;
            } else if diff > ABOUT_FACE_RAD && !all_round {
                // formed body: about-face (each man turns in place) costs a moment, not a wheel
                if crate::dbg_env("BSIM_DEBUG_EL").map(|n| n == e.name).unwrap_or(false) {
                    eprintln!("about-face t={:.0} {} act={:?} mode={:?} dest=({:.0},{:.0}) contacts={}", self.t, e.name, e.act, e.mode, dest.x, dest.y, e.contacts.len());
                }
                e.facing = crate::geom::wrap_angle(e.facing + std::f32::consts::PI);
                let before = e.cohesion;
                e.cohesion = (e.cohesion - 0.01).max(0.0);
                if let Some(turn) = turns.get_mut(i) {
                    turn.about_cost = before - e.cohesion;
                }
                speed *= ABOUT_FACE_SPEED;
            } else if !all_round && !loose && (e.melee_any || !e.contacts.is_empty()) {
                // a close-order body locked in hand contact cannot wheel: the pivot flank is held
                // by the enemy and the outer files cannot march round (Polybius 18.30.4, the
                // phalanx cannot face about once engaged); it fights to its front
            } else if !all_round {
                let f0 = e.facing;
                e.turn_toward(want, turn, dt);
                let tried = self.els[i].facing;
                if !self.friend_turn_clear(i, f0, tried) {
                    self.els[i].facing = f0;
                }
                if self.els[i].ordered_via > 0 && self.yield_at_bend(i, tried, step_dir * (speed * dt).min(dist)) {
                    speed = 0.0;
                }
                let e = &mut self.els[i];
                let d2 = wrap_angle(want - e.facing).abs();
                if d2 > 0.5 {
                    speed *= (1.0 - d2 / 1.6).max(0.1);
                }
            }
            // (phys.rs) a body in the tail of a passage of lines first walks clear of the line it
            // stands in (resolve_friend_overlaps), then marches on
            let step = if self.els[i].phs.tail { 0.0 } else { (speed * dt).min(dist) };
            let e = &self.els[i];
            // don't walk into enemies: stop at contact
            let next = e.pos + step_dir * step;
            let old = e.pos;
            let _ = next;
            let mut step_dir = step_dir;
            let initial_dir = step_dir;
            let probe = self.probe_step(i, old, step_dir, step, fleeing, loose, true);
            let (blk_step, blocked_by_friend) = probe.limits();
            // (step_room_k) clear_step looks at the footprint where the step ends; the step itself
            // (phys.rs displace) is stopped at the first contact along its path (a long stride sliding
            // past a friend's corner, swept: sweep_k) and held off a wall by the footprint's corners
            // (edge_ground_k), where the march's own look ahead tests the centre alone. A body whose
            // last step made no way asks the step's own test: stopped by a formed friend, it is held
            // up by that friend (the way round, the halt and barred_k below); stopped by a wall, it
            // goes round it as the centre does at an impassable cell above. Else it stood 'Moving'
            // at 0 m/s for hours, every path check clear (Austerlitz s1: 5e Chasseurs 3.6 h against
            // the corner of Walther's dragoons behind it; Waterloo s6: 9e Cuirassiers 3.6 h at La
            // Haye Sainte's buildings; stuck_report.md)
            let (mut blk_step, mut blocked_by_friend) = (blk_step, blocked_by_friend);
            let mut walled = false;
            if self.tun.step_room_k > 0.0 && !fleeing && !blocked_by_friend && blk_step > 0.0 && self.els[i].vel.len() < 0.1 * speed {
                let (l, by) = self.step_room(i, step_dir, blk_step);
                if l < blk_step - 1e-3 {
                    match by {
                        Some(true) => {
                            blk_step = l;
                            blocked_by_friend = true;
                        }
                        None if l < 0.1 * speed * dt => {
                            blk_step = l;
                            walled = true;
                        }
                        _ => {}
                    }
                }
            }
            let byfr0 = self.els[i].charge_byfr;
            if self.tun.barred_k > 0.0 {
                let e = &mut self.els[i];
                e.charge_byfr = if blocked_by_friend && e.act == Act::Charging && blk_step < 0.3 * speed * dt { e.charge_byfr + dt } else { 0.0 };
            }
            let mut step = blk_step;
            let mut slide = probe.slide.filter(|_| step == probe.progress && step > 1e-3);
            let can_sidestep = self.tun.unjam_k > 0.0 && blocked_by_friend && !fleeing
                && (!loose || matches!(self.els[i].kind, Kind::Chariot | Kind::Elephant))
                && self.tun.line_room_k >= 2.0;
            let meeting = ordered && can_sidestep && probe.oncoming;
            if meeting {
                let fwd = V2::from_bearing(self.els[i].facing);
                let along = probe.travel(initial_dir, step).dot(fwd);
                if along < 0.1 * speed * dt {
                    // The assigned slot stays on the other side of the
                    // oncoming line. Steering back toward it here would
                    // cancel the previous sidestep before the lines passed.
                    step = 0.0;
                    slide = None;
                }
            }
            // (line_room_k >= 2) a formed body held up by a formed friend in its way goes round it
            // by the oblique step -- each man half-faces, up to 45 deg, and marches on without the
            // body wheeling (line_dressing.md: oblique step, body turned 45 deg) -- through an
            // interval wide enough for its front (the quincunx: intervals equal to a maniple's
            // front, Polybius 15.9.7, line_relief.md; battalion intervals of 8 toises = 15.6 m,
            // Reglement 1791 Titre I, drill_manuals_1791_1792.md 2.2) or round the end of the
            // friend's line. Closed intervals (a phalanx, Cannae's deepened maniples, Polyb.
            // 3.113.3) leave no way through, and it halts behind, in support. Which way is open
            // is the footprint geometry (clear_step); the only number is the drill's 45 deg.
            // (A body already going round keeps its oblique -- last tick's heading -- and looks for
            // a way afresh every GW_STRIDE ticks: a performance stride.)
            let pv = self.els[i].vel;
            let a_prev = if pv.len() > 0.05 { wrap_angle(pv.bearing() - step_dir.bearing()) } else { 0.0 };
            let going_round = a_prev.abs() > 0.2 && a_prev.abs() < 0.9;
            let search = self.tick % GW_STRIDE == i as u64 % GW_STRIDE;
            if !meeting && blocked_by_friend && !fleeing && (!loose || matches!(self.els[i].kind, Kind::Chariot | Kind::Elephant)) && self.tun.line_room_k >= 2.0 && step < 0.3 * speed * dt && (going_round || search) {
                let mut best = step;
                let mut nb: Vec<u32> = Vec::new();
                let r = crate::geom::Obb::new(old, self.els[i].facing, self.els[i].width, self.els[i].depth).radius() + 2.0 * speed * dt + 5.0;
                self.grid.query(old, r, |j| nb.push(j));
                let all = [a_prev, 0.3927f32, -0.3927, 0.7854, -0.7854];
                let tries: &[f32] = if search { if going_round { &all } else { &all[1..] } } else { &all[..1] };
                for &ang in tries {
                    let base = if ordered { initial_dir } else { step_dir };
                    let d2 = V2::from_bearing(base.bearing() + ang);
                    let candidate = self.clear_step_in(i, old, d2, speed * dt, false, false, false, &nb, true);
                    let (s2, slide2) = self.step_room_min(i, d2, candidate);
                    let actual = slide2.unwrap_or(d2 * s2);
                    let progress = if ordered { actual.dot(initial_dir) } else { s2 * ang.dcos() };
                    if progress > best + 0.1 * speed * dt {
                        best = progress;
                        step = s2;
                        step_dir = d2;
                        slide = slide2;
                    }
                }
            }
            // (phys.rs) still held up by a formed friend with no way round ahead (two bodies marching
            // head on, each standing in the other's way; or a line too long to oblique past): it
            // side-steps to its right, at half its pace, without turning -- two bodies meeting head
            // on each step to their own right and pass (the rule of the road); one held by a
            // standing line edges along it until it clears its end or an interval. Else the two stood
            // nose to nose 'Moving' at 0 m/s (Austerlitz s1, Galicia Musketeers 2/2 and Yaroslavl
            // Musketeers 1/2, 09:35-10:20)
            if can_sidestep && step < 0.1 * speed * dt {
                let right = step_dir.perp();
                // Use the formation's right in opposing traffic. Steering
                // each rank back toward its assigned slot before the other
                // line passes would send it into the next rank in the queue.
                let oncoming = meeting;
                let first = if oncoming {
                    V2::from_bearing(self.els[i].facing).perp()
                } else if slide.is_some_and(|m| m.dot(right) < 0.0) {
                    -right
                } else { right };
                for d2 in [first, -first] {
                    if oncoming && d2 != first { break; }
                    let candidate = self.probe_step(i, old, d2, 0.5 * speed * dt, false, false, true);
                    let (s2, slide2) = self.step_room_min(i, d2, candidate);
                    if s2 > step + 0.05 {
                        step = s2;
                        step_dir = d2;
                        slide = slide2;
                        break;
                    }
                }
            }
            // (step_room_k) held off a wall by its ranks: round it, by the same turns as the centre's
            // slide round an impassable cell (above), the first that the step's own test lets through
            if walled {
                let full = if self.els[i].phs.tail { 0.0 } else { (speed * dt).min(dist) };
                for ang in [0.6f32, -0.6, 1.2, -1.2, 1.8, -1.8] {
                    let d2 = V2::from_bearing(step_dir.bearing() + ang);
                    let candidate = self.probe_step(i, old, d2, full, false, false, true);
                    let (s2, slide2) = self.step_room_min(i, d2, candidate);
                    if s2 > step + 0.1 * speed * dt {
                        slide = slide2;
                        step = s2;
                        step_dir = d2;
                        break;
                    }
                }
            }
            if let Some(delta) = slide.filter(|_| step > 1e-3) {
                step = delta.len();
                step_dir = delta * (1.0 / step);
            }
            // (barred_hold_k) a charge is held up as a march is (march_hold_k, sup_hold_k's standing):
            // by a formed friend, the way it has made toward the enemy body it charges since the hold
            // began under a tenth of its pace, the face before its front, the oblique and the
            // side-step tried. Over the hold, not tick by tick: a side-step one way and back the next
            // makes way on one tick and none in all (Waterloo s1, 1er Ligne 1/2 at Hougoumont's wall
            // 42 min). Measured to the enemy body, not to the point run at: that moves onto the face
            // before its front once held.
            if self.tun.barred_hold_k > 0.0 && self.tun.barred_k > 0.0 {
                let tp = self.els[i].charge.map(|t| self.els[t as usize].pos).unwrap_or(dest);
                let left = tp.dist(old + step_dir * step);
                let e = &mut self.els[i];
                if blocked_by_friend && e.act == Act::Charging {
                    if byfr0 <= 0.0 {
                        e.byfr_d = tp.dist(old);
                    }
                    e.charge_byfr = byfr0.max(0.0) + dt;
                    if e.byfr_d - left > 0.1 * speed * e.charge_byfr {
                        e.charge_byfr = 0.0;
                    }
                } else {
                    e.charge_byfr = 0.0;
                }
            }
            // (march_hold_k) a march held up by a formed friend after the oblique and the side-step
            // have been tried: its way made toward its goal under the tenth of a walk that sup_hold_k
            // counts as standing (a side-step along the friend's front makes none)
            let byfr_prev = self.els[i].march_byfr;
            if self.tun.march_hold_k > 0.0 {
                let e = &mut self.els[i];
                e.march_byfr = if blocked_by_friend && !fleeing && step * step_dir.dot(dir) < 0.1 * speed * dt { e.march_byfr + dt } else { 0.0 };
                // (march_hold_k >= 2) the way made over the hold, measured from where the body stood at the
                // start of each tick to its destination, not the step proposed this tick: a step that the
                // friends' ground undoes after the move (the overlap resolve) makes none (Agincourt s4 with
                // obj_done_k 5 + sup pair: the right wedge's 1 'Moving' 0.54 m a tick into wedge 2 and put
                // back each tick, 12:40 to dark, the hold never counted)
                if self.tun.march_hold_k >= 2.0 {
                    if blocked_by_friend && !fleeing {
                        if e.march_d < 0.0 {
                            e.march_d = dist;
                        }
                        e.march_byfr = byfr_prev + dt;
                        if e.march_d - dist > 0.1 * speed * e.march_byfr {
                            e.march_byfr = 0.0;
                            e.march_d = dist;
                        }
                    } else {
                        e.march_d = -1.0;
                    }
                }
            }
            // a fugitive held up by a formed body -- its own side's, or an enemy across its line of
            // flight -- looks for a way round it; only one hemmed in on every side is caught where
            // it stands (Cannae, Polybius 3.116)
            if fleeing && step < 0.3 * speed * dt && !camp_step {
                // (flee_round_k) a crowd going round an obstacle keeps to the side it took: the men
                // stream along it to its end (last tick's heading off the direct line, a_prev). Trying
                // the two sides afresh each tick sent the body left one tick and right the next, and
                // it stood "fleeing" where it was (Hastings s4: 49 min against its own knights)
                let s = if a_prev > 0.0 { 1.0f32 } else { -1.0 };
                let keep = self.tun.flee_round_k > 0.0 && a_prev.abs() > 0.2;
                let tries = if keep { [0.7 * s, 1.4 * s, 2.1 * s, -0.7 * s, -1.4 * s, -2.1 * s] } else { [0.7f32, -0.7, 1.4, -1.4, 2.1, -2.1] };
                for ang in tries {
                    let d2 = V2::from_bearing(step_dir.bearing() + ang);
                    let (s2, _) = self.clear_step(i, old, d2, speed * dt * 0.7, fleeing, loose);
                    if s2 > step + 0.5 {
                        step = s2;
                        step_dir = d2;
                        break;
                    }
                }
            }
            // (press_k) fugitives hemmed in on every side run into the mass before them: the ground
            // they cannot cover closes up their ranks (compression_crush.md 4: deaths in the mass
            // during routs; Polyb. 3.116, the circle "more and more contracted")
            // Hemmed in by the enemy, that is: a fugitive crowd held up by its own formed bodies
            // looks for a way round them or carries them away (blocked_by_friend).
            if fleeing && self.tun.press_k > 0.0 && self.els[i].kind == Kind::Infantry && !blocked_by_friend && step < 0.3 * speed * dt {
                let blocked = speed * dt - step;
                let slack = self.press_slack(i);
                let e = &mut self.els[i];
                e.packed = (e.packed + blocked / slack).min(1.0);
            }
            if let Some(nm) = crate::dbg_env("BSIM_DEBUG_MV") {
                let e = &self.els[i];
                if (nm == "1" || e.name.contains(nm)) && self.tick % 30 == 0 {
                    eprintln!("mv t={:.0} {} mode={:?} act={:?} pos=({:.0},{:.0}) f={:.0} dest=({:.0},{:.0}) via={} pace={} cost={:.2} sf={:.2} speed={:.2} blk={:.2} byfr={} step={:.2} dir={:.0}", self.t, e.name, e.mode, e.act, e.pos.x, e.pos.y, e.facing.to_degrees(), dest.x, dest.y, e.via.len(), pace, cost_used, sf, speed, blk_step, blocked_by_friend, step, step_dir.bearing().to_degrees());
                }
            }
            // (phys.rs) the march works out the body's speed for this tick with the ground ahead
            let sc = if self.els[i].ph.cap < 0.0 { self.speed_cap(i) } else { self.els[i].ph.cap };
            self.els[i].ph.cap = sc.max(speed);
            let so_on = self.ha_standoff_on(i) || (self.tun.jav_horse > 0.0 && self.jav_horse_kind(i));
            // (phys.rs) the step is a displacement like any other: within the tick's pace, and
            // stopped at contact with a formed body
            let want = step;
            // (lattice_k 3) a defile closed on one flank only: the body takes the oblique step
            // (half-left or half-right, 45 degrees off its front: the drill books' oblique march,
            // Règlement 1791 [S]) away from that flank toward the open passage
            if !fleeing && want > 0.0 && self.lat_body(i) {
                let (a, b) = self.defile_sides(i, self.els[i].pos, step_dir, self.els[i].width, want.max(1.0));
                if a != b {
                    let away = if a { step_dir.perp() * -1.0 } else { step_dir.perp() };
                    let d2 = (step_dir + away) * std::f32::consts::FRAC_1_SQRT_2;
                    if self.ground_len(i, d2, want) >= want {
                        step_dir = d2;
                    }
                }
            }
            let achieved = self.displace(i, step_dir * step, crate::phys::Cause::March);
            let step = achieved.len();
            // (lattice_k 3) held at a defile: the body doubles into depth to pass it
            if !fleeing && self.lat_body(i) {
                self.defile_deepen(i, step_dir, want);
            }
            let e = &mut self.els[i];
            e.vel = if ordered {
                achieved * (1.0 / dt)
            } else {
                step_dir * (step / dt)
            };
            if !self.terrain.in_bounds(e.pos) {
                // (retreat_off_k) a body of a broken army in the general retreat marches off the field
                let off = self.tun.retreat_off_k > 0.0 && e.mode == Mode::Withdraw && self.sides[e.side as usize].broken;
                if fleeing || e.mode == Mode::Leave || off {
                    let left = (e.mode == Mode::Leave || off) && !fleeing;
                    if fleeing && self.tun.flee_off_k > 0.0 {
                        self.flee_off_pursuit(i);
                    }
                    let e = &mut self.els[i];
                    if !left {
                        e.dispersed += e.men;
                        e.men = 0.0;
                    } else {
                        e.left = true;
                    }
                    e.state = MState::Gone;
                    e.present = false;
                    continue;
                }
                e.pos = old;
                self.move_undo(i, old, None);
            }
            let f = &self.reg.formations[self.els[i].form];
            let e = &mut self.els[i];

            // ---- fatigue, cohesion, wind
            let moved = step;
            let td = self.terrain.def_at(e.pos);
            // energy budget inputs (physio.rs)
            let (eta, sink) = ground_energetics(&self.terrain, e.pos, wet, self.env.w.snow_cm);
            e.mv_speed = moved / dt;
            e.mv_grade = slope;
            e.mv_eta = eta;
            e.mv_sink = sink;
            if moved > 0.05 {
                // broken ground disorders a moving body toward a level set by the ground and the
                // formation's sensitivity; officers and file closers keep re-dressing the ranks, so
                // the loss does not accumulate without limit
                // calibrated so a sarissa phalanx on rocky ground falls to ~0.3 ("useless", Polybius 18.31)
                // while ordinary line infantry stays workable at ~0.7
                let cap = (1.0 - td.disorder * f.rough_sens * 20.0 * (1.3 - 0.5 * e.drill.min(1.3))).clamp(0.15, 1.0);
                // (footing_k) the ground's disorder as its wetness makes it (terrain.rs disorder_at)
                let cap = if self.terrain.footing { (1.0 - self.terrain.disorder_at(e.pos, wet) * f.rough_sens * 20.0 * (1.3 - 0.5 * e.drill.min(1.3))).clamp(0.15, 1.0) } else { cap };
                if e.cohesion > cap {
                    e.cohesion = (e.cohesion - (e.cohesion - cap) * (0.5 * dtm).min(1.0)).max(cap);
                }
                if pace == 2 && mounted {
                    // a loose swarm has no ranks to lose at the gallop (horse archers, Cossacks)
                    let loose_k = if so_on && f.file_w >= 2.0 { 0.2 } else { 1.0 };
                    e.cohesion = (e.cohesion - self.tun.gallop_cohesion_per_100m * moved / 100.0 * (1.3 - 0.5 * e.drill.min(1.3)) * loose_k).max(0.0);
                    // A fugitive may be trying to run while moving at a trot under the
                    // blown cap. Charge wind for the step actually made. Recovery remains
                    // in morale_phase, which reads the preceding step's velocity.
                    let flight = fleeing && self.tun.flight_wind_k > 0.0;
                    let wind = if flight && e.mv_speed < HORSE_RECOVERY_MPS {
                        0.0
                    } else if canter || (flight && e.mv_speed <= CANTER_MPS) {
                        CANTER_WIND
                    } else {
                        1.0
                    };
                    e.blown = (e.blown + wind * dt / self.tun.gallop_blow_s).min(1.0);
                } else if pace == 2 && !fleeing {
                    e.cohesion = (e.cohesion - 0.02 * moved / 100.0).max(0.0);
                }
                if e.act == Act::Charging {
                    e.charge_dist += moved;
                }
            }
            self.relax_segments(i);
            // friendly spacing (routers barge through, disordering friends)
            if self.tun.line_room_k >= 2.0 && !fleeing {
                self.give_way(i, false);
            } else if fleeing && self.tun.router_pass_k > 0.0 && self.tun.router_geo_k >= 2.0 {
                // A friend later in the march loop has not taken this tick's step yet.
                // Keep the same eligible fugitives and their order for the relative sweep.
                router_passes.push(i);
            } else {
                self.separate(i, fleeing);
            }
        }
        // (turn_commit_k) no counter-turn before the last turn is dressed
        if self.tun.turn_commit_k > 0.0 {
            self.turn_hysteresis(&turns);
        }
        // (phys.rs) friends standing inside each other draw apart, always
        self.resolve_friend_overlaps(true);
        for i in router_passes {
            if self.els[i].active() {
                self.separate(i, true);
            }
        }
        // Only pursuers were added during movement. They keep the same
        // approach progress as a chase that ended on the field.
        for k in returns_start..self.arrive_new.len() {
            self.rejoin_after_pursuit(self.arrive_new[k], false);
        }
        // fallen back and re-formed: take up the command's order again
        for i in recoiled {
            self.rejoin_order(i);
        }
    }

    /// (turn_commit_k) A body standing or marching in order (not fleeing, charging, pursuing,
    /// evading or in hand contact) does not turn back against the turn it last made, nor face about
    /// again, until that turn has been dressed: TURN_DRESS_S after it ended (Dundas 1788: once begun
    /// a movement is completed before another commences). A counter-turn this tick is undone
    /// (where the old facing's ground is clear) and the body makes its step with its front kept:
    /// the side or back step of the drill books, for the few paces of a station kept or an interval
    /// closed. Before this, bodies holding a line re-aimed each 2 s tick at whatever their step or
    /// target pointed to, and swung back and forth 5-180 deg (facing_jitter_report.md).
    fn turn_hysteresis(&mut self, turns: &[TurnStep]) {
        use crate::tactics::TURN_DRESS_S;
        let pi = std::f32::consts::PI;
        for (i, turn) in turns.iter().enumerate().take(self.els.len()) {
            let (f0, f1) = (turn.facing_before, self.els[i].facing);
            let d = wrap_angle(f1 - f0);
            if d.abs() < 1e-4 {
                continue;
            }
            let e = &self.els[i];
            let free = e.active()
                && !e.state.fleeing()
                && matches!(e.act, Act::Idle | Act::Moving | Act::Firing)
                && !e.melee_any
                && e.contacts.is_empty()
                && !self.reg.formations[e.form].all_round
                && !matches!(e.kind, Kind::Artillery | Kind::Engine);
            if crate::dbg_env("BSIM_DEBUG_JIT").map(|n| self.els[i].name == n).unwrap_or(false) {
                let e = &self.els[i];
                eprintln!("THY t {:.0} {} d {:.1} free {} act {:?} charge {:?} melee {} contacts {} fleeing {} sign {} lock {:.0}", self.t, e.name, d.to_degrees(), free, e.act, e.charge, e.melee_any, e.contacts.len(), e.state.fleeing(), e.turn_sign, e.turn_lock_t);
            }
            if !free {
                self.els[i].turn_sign = 0;
                continue;
            }
            // an about-face (sign 2) or a turn to the right (+1) or left (-1)
            let about = d.abs() > pi - 0.05;
            let sign: i8 = if about { 2 } else if d > 0.0 { 1 } else { -1 };
            let last = self.els[i].turn_sign;
            let counter = self.t < self.els[i].turn_lock_t && last != 0 && ((sign == 2 && last == 2) || (sign != 2 && last != 2 && sign == -last));
            if counter && self.friend_turn_clear(i, f1, f0) && self.turn_clear(i, f1, f0) {
                self.els[i].facing = f0;
                // Only a marching about-face paid this cost. Keep any
                // separate loss from the step itself or the ground.
                self.els[i].cohesion += turn.about_cost;
                continue;
            }
            let e = &mut self.els[i];
            e.turn_sign = sign;
            e.turn_lock_t = self.t + TURN_DRESS_S;
        }
    }

    /// How far body i can step from `old` along `dir` (up to `step`) before touching a body that
    /// stops it, and whether a friendly body was what stopped it.
    /// - Enemies stop everyone, except that pursuers run through fleeing enemies.
    /// - A fugitive cannot run through a formed close-order body of its own side: the men in it
    ///   stand in the way and the fugitives are held against them (Hdt 7.223, the Persians driven
    ///   on from behind, trampled and pushed into the sea; Ammianus 31.13, packed so close "it
    ///   became impossible for us to escape by forcing a path through them"). Loose-order bodies on
    ///   either side filter through.
    /// (flee_off_k) Fugitive body `r` leaves the map. Every enemy body pursuing it (or charging it)
    /// follows it off for
    /// the rest of its pursuit (its pursuit limit less the ground already covered from where it set
    /// out), cutting the fugitives down at its present pursuit rate (pursuit_cas) for as long as that
    /// takes at the fugitives' speed; it is then away from the field for that time and the ride back
    /// at its walk (a sourced speed), and returns where it left the map to its command's order.
    /// Sustained paces of pursuer `p` and fugitive `r` over a long pursuit (flee_off_pursuit): foot
    /// at the walk once its wind is gone, horse at the trot it can hold (1.6 walks).
    fn sustained_paces(&self, p: usize, r: usize) -> (f32, f32) {
        let pace = |i: usize| {
            let u = &self.reg.unit_types[self.els[i].ut];
            if matches!(self.els[i].kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) { u.walk * 1.6 } else { u.walk }
        };
        (pace(p), pace(r))
    }

    /// (offmap_pool_k) Sustained pace of body `i` over the ground at `at` (the ground the stream
    /// left the map by, which goes on beyond it): sustained_paces' foot walk or horse trot, divided
    /// by the ground's movement cost for that kind of troops (terrain.rs).
    pub(crate) fn offmap_pace(&self, i: usize, at: V2) -> f32 {
        let e = &self.els[i];
        let u = &self.reg.unit_types[e.ut];
        let mounted = matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        let pace = if mounted { u.walk * 1.6 } else { u.walk };
        let at = V2::new(at.x.clamp(1.0, self.terrain.width - 1.0), at.y.clamp(1.0, self.terrain.height - 1.0));
        let cost = self.terrain.move_cost(at, e.kind, false, mounted, self.env.wet).clamp(1.0, 10.0);
        pace / cost
    }

    /// (offmap_pool_k) The pursuit of the fugitives who have left the map, over `secs`: every body
    /// riding down a local stream cuts down its fugitives at its own pursuit rate, spread over the
    /// stream's bodies by their numbers, each body's share at the catch of the pair (1 - v_fugitive /
    /// v_pursuer at the sustained paces over the ground they left by: horse chasing foot catches
    /// most, foot chasing foot at the same walk catches none). The losses are booked to each
    /// fugitive body, and so to its command, as pursuit losses (killed, wounded, captured as in
    /// combat::casualties). The pursuit ends at its time (its limit, or dark) or when the stream is gone.
    pub fn offmap_pursuit(&mut self, secs: f32) {
        if self.off_pur.is_empty() || self.off_pool.is_empty() {
            return;
        }
        let (t0, t1) = (self.t - secs, self.t);
        // Project the final step onto its exit edge. Near a corner two
        // streams can be close together yet heading off perpendicular edges.
        // For a step beyond both edges use the larger overshoot.
        let (w, h) = (self.terrain.width, self.terrain.height);
        let edge = |at: V2| {
            let x = at.x.clamp(0.0, w);
            let y = at.y.clamp(0.0, h);
            if (x == 0.0 || x == w) && (at.x - x).abs() >= (at.y - y).abs() {
                (if x == 0.0 { 0 } else { 1 }, y)
            } else {
                (if y == 0.0 { 2 } else { 3 }, x)
            }
        };
        let mut reached = Vec::with_capacity(self.off_pool.len());
        let mut riders = Vec::new();
        let mut boundaries = Vec::new();
        for &(_, quarry, rate, v_p, from, until) in &self.off_pur {
            if t1 <= from || t0 >= until {
                continue;
            }
            // Gone bodies retain their exit positions. Follow the stream at
            // this exit even after the original quarry is exhausted. Troops
            // on a different route cannot share losses or dilute this rate.
            let origin = &self.els[quarry as usize];
            let (exit, along) = edge(origin.pos);
            let first = reached.len();
            let end = t1.min(until);
            for (k, &(r, side, men, v_f, left)) in self.off_pool.iter().enumerate() {
                let closing = v_p - v_f;
                if side != origin.side || men <= 0.0 || closing <= 0.0 {
                    continue;
                }
                let (other, offset) = edge(self.els[r as usize].pos);
                if other != exit || (along - offset).abs() >= crate::tactics::LOCAL_PURSUIT_M {
                    continue;
                }
                // A later body can join while the riders are still local.
                // An earlier one has a head start the riders must close.
                if (left - from) * v_p >= crate::tactics::LOCAL_PURSUIT_M {
                    continue;
                }
                let intercept = from + (from - left).max(0.0) * v_f / closing;
                let start = t0.max(intercept).max(left);
                if start < end {
                    reached.push((start, k, closing / v_p));
                    if start > t0 {
                        boundaries.push(start);
                    }
                }
            }
            if first < reached.len() {
                riders.push((end, rate, first, reached.len()));
                if end < t1 {
                    boundaries.push(end);
                }
            }
        }
        // Split only where a rider reaches another group or stops. All riders
        // share the strengths at the start of each interval. Apply their losses
        // together before the next intercept, including during long finish steps.
        boundaries.sort_unstable_by(f32::total_cmp);
        boundaries.dedup();
        let mut cut = vec![0.0f32; self.off_pool.len()];
        let capture = self.tun.capture_frac * match self.era {
            crate::scenario::Era::Ancient => 0.4,
            crate::scenario::Era::Medieval => 0.6,
            _ => 1.0,
        };
        let mut now = t0;
        for next in boundaries.into_iter().chain(std::iter::once(t1)) {
            for &(end, rate, first, last) in &riders {
                if end <= now {
                    continue;
                }
                let stream = &reached[first..last];
                let total: f32 = stream.iter().filter(|&&(start, _, _)| start <= now)
                    .map(|&(_, k, _)| self.off_pool[k].2).sum();
                if total <= 0.0 {
                    continue;
                }
                let share = rate * (next - now) / total;
                for &(start, k, catch) in stream {
                    if start <= now {
                        cut[k] += share * catch * self.off_pool[k].2;
                    }
                }
            }
            for (k, amount) in cut.iter_mut().enumerate() {
                let (r, side, men, _, _) = self.off_pool[k];
                let c = (*amount).min(men);
                *amount = 0.0;
                if c <= 0.0 {
                    continue;
                }
                self.off_pool[k].2 -= c;
                self.cas_cause[side as usize][crate::combat::Cause::Pursuit as usize] += c;
                let e = &mut self.els[r as usize];
                let cap = c * capture;
                let (dead, wounded) = ((c - cap) * 0.45, (c - cap) * 0.55);
                e.captured += cap;
                e.killed += dead;
                e.wounded += wounded;
                let losses = &mut self.sides[side as usize].offmap_losses;
                losses.captured += cap;
                losses.killed += dead;
                losses.wounded += wounded;
                e.dispersed = (e.dispersed - c).max(0.0);
            }
            now = next;
        }
        self.off_pool.retain(|f| f.2 >= 0.5);
    }

    fn flee_off_pursuit(&mut self, r: usize) {
        if self.tun.offmap_pool_k > 0.0 && self.els[r].men > 0.0 {
            let v_f = self.offmap_pace(r, self.els[r].pos);
            self.off_pool.push((r as u32, self.els[r].side, self.els[r].men, v_f, self.t));
        }
        let v_r = self.els[r].vel.len().max(0.5);
        // Army pursuit can select a fugitive anywhere in sight. Only a
        // local chase transfers into its stream at the exit. A distant
        // pursuer remains on the field and handles the lost quarry at its
        // next decision, just as when the quarry rallies. Check the actual
        // exit point. Long fronts can touch even when the stream taking the
        // fugitives off the field is a long way from the pursuing unit.
        let at = self.els[r].pos;
        let exit = V2::new(at.x.clamp(0.0, self.terrain.width), at.y.clamp(0.0, self.terrain.height));
        let mut pursuers: Vec<usize> = Vec::new();
        for (p, e) in self.els.iter().enumerate() {
            if e.fighting() && e.side != self.els[r].side && matches!(e.act, Act::Pursuing | Act::Charging)
                && e.charge == Some(r as u32) && e.pos.dist(exit) < crate::tactics::LOCAL_PURSUIT_M
            {
                pursuers.push(p);
            }
        }
        for p in pursuers {
            // one still riding at them sets out on the pursuit from here
            let ran = if self.els[p].act == Act::Pursuing { self.els[p].pos.dist(self.els[p].pursue_origin) } else { 0.0 };
            let rest = (self.pursuit_limit(p) - ran).max(0.0);
            if rest <= 0.0 || self.els[r].men < 1.0 {
                continue;
            }
            // (wing_pursuit_k) horse driving off beaten horse rides on at the canter until its
            // horses are blown (the pursuit's own stop, blown 0.95; a canter winds them at a quarter
            // of the gallop's rate, gallop_blow_s), not to an ordered distance, and never past dark
            let wing = self.wing_pursuit(p);
            let canter_v = {
                let u = &self.reg.unit_types[self.els[p].ut];
                u.run.min(CANTER_MPS.max(u.walk * 1.44))
            };
            let wing_t = if wing { ((0.95 - self.els[p].blown).max(0.0) * self.tun.gallop_blow_s / CANTER_WIND).min(self.env.dark_in(self.t)) } else { 0.0 };
            // (army_pursuit_k) the pursuit of a beaten army runs on until dark
            let t_off = if wing { wing_t } else if rest.is_finite() { rest / v_r } else { self.env.dark_in(self.t) };
            if t_off <= 0.0 {
                continue;
            }
            // only the fugitives it can overtake: 1 - v_fugitive / v_pursuer (pursuit_catch; horse
            // chasing horse at the same pace catches few)
            // A beaten army's pursuit runs for hours: neither side keeps the pace it had at the
            // edge. Fugitives on foot fall to a walk once their wind is gone, the horse goes on at
            // the trot it can hold (the blown-horse pace of pursuit_catch, 1.6 walks), so the catch
            // is taken at those sustained paces, not at the instant's sprint and blown state.
            let catch = if self.tun.army_pursuit_k > 0.0 && !rest.is_finite() {
                let (v_p, v_f) = self.sustained_paces(p, r);
                (1.0 - v_f / v_p.max(0.3)).clamp(0.0, 1.0)
            } else if self.tun.army_pursuit_k > 0.0 {
                self.pursuit_catch(p, r)
            } else {
                1.0
            };
            if self.tun.offmap_pool_k > 0.0 {
                // (offmap_pool_k) the quarry identifies the local stream at the exit.
                let rate = self.pursuit_cas(p, r, 1) / self.dt;
                let v_p = self.offmap_pace(p, self.els[r].pos);
                let t0 = self.t;
                let side = self.els[r].side;
                if std::env::var("BSIM_DEBUG_PURSUIT").is_ok() {
                    eprintln!("off-map pursuer t={:.0} {} -> side {} stream (via {}) rate={:.2}/s v={:.2} for {:.0}s", self.t, self.els[p].name, side, self.els[r].name, rate, v_p, t_off);
                }
                self.off_pur.push((p as u32, r as u32, rate, v_p, t0, self.t + t_off));
            } else {
                let cas = (self.pursuit_cas(p, r, 1) / self.dt * t_off * catch).min(self.els[r].men);
                if std::env::var("BSIM_DEBUG_PURSUIT").is_ok() {
                    eprintln!("off-map pursuit t={:.0} {} -> {} rest={:.0} t_off={:.0} exp_cas={:.1}", self.t, self.els[p].name, self.els[r].name, rest, t_off, cas);
                }
                // The immediate settlement can also book packed losses as melee.
                let e = &self.els[r];
                let before = (e.killed, e.wounded, e.captured);
                self.pursuit_kill(p, r, cas);
                let e = &self.els[r];
                let losses = &mut self.sides[e.side as usize].offmap_losses;
                losses.killed += e.killed - before.0;
                losses.wounded += e.wounded - before.1;
                losses.captured += e.captured - before.2;
            }
            let walk = self.reg.unit_types[self.els[p].ut].walk.max(0.5);
            // (wing_pursuit_k) the ride out was at the canter; the blown horses get their wind
            // back on the walk home (blown_recover_s, on the move)
            let (out_v, back_wind) = if wing { (canter_v, true) } else { (v_r, false) };
            let recover = self.tun.blown_recover_s.max(1.0);
            // An entire chase can cross the edge between recall polls.
            // Record its quarry now, before removing the rider's charge.
            self.note_pursuit(p, r);
            let e = &mut self.els[p];
            e.off_until = self.t + t_off + (out_v * t_off) / walk;
            if back_wind {
                e.blown = (0.95 - (out_v * t_off) / walk / recover).max(0.0);
            }
            e.army_pursuit = false;
            e.present = false;
            e.act = Act::Idle;
            e.charge = None;
            e.vel = V2::ZERO;
        }
    }

    /// (front_k) Does formed foot body i, standing more than a right angle (the marching
    /// about-face's 1.9 rad) off the facing it wants, face about man by man (Asclepiodotus 10.1
    /// metabole; Caesar BG 1.25)? The footprint does not move, so it needs no room. Not a sarissa
    /// phalanx (Polybius 18.26.4, 18.30.4), not horse (which wheels), not a body in hand contact.
    fn about_face_ok(&self, i: usize, want: f32) -> bool {
        if self.tun.front_k <= 0.0 {
            return false;
        }
        // (cav_about_k) ranked horse faces about by threes (or fours), as foot does man by man
        if self.tun.cav_about_k > 0.0 {
            let e = &self.els[i];
            let f = &self.reg.formations[e.form];
            if e.kind == Kind::Cavalry && f.mounted && !f.all_round && f.file_w < 2.0 && f.id != "mounted_wedge"
                && !e.melee_any && e.contacts.is_empty() && !e.state.fleeing() && wrap_angle(want - e.facing).abs() > 1.9
            {
                return true;
            }
        }
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        e.kind == Kind::Infantry
            && !f.all_round
            && f.file_w < 2.0
            && f.id != "sarissa_phalanx"
            && !e.melee_any
            && e.contacts.is_empty()
            && !e.state.fleeing()
            && wrap_angle(want - e.facing).abs() > 1.9
    }

    /// (klisis_k) Does formed foot body i, deeper than its front and out of contact, face to the
    /// flank man by man toward `want` (more than half a right angle, at most the about-face's 1.9
    /// rad off, and within 22.5 deg of the front its order gave)? Returns the quarter turn's sign.
    fn klisis_ok(&self, i: usize, want: f32) -> Option<f32> {
        if self.tun.klisis_k <= 0.0 {
            return None;
        }
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let d = wrap_angle(want - e.facing);
        let ok = e.kind == Kind::Infantry
            && !f.all_round
            && f.file_w < 2.0
            && e.depth > e.width
            && !e.melee_any
            && e.contacts.is_empty()
            && !e.state.fleeing()
            && e.form_left <= 0.0
            // a word of command given at the halt (Asclepiodotus 10.1-2: the men face where they
            // stand; the Libyans faced, then charged, Polybius 3.115.9): not a column on the march
            // or at the charge changing its way, nor one held up on it (Cynoscephalae s1: peltasts mid-charge and a
            // 32-deep syntagma pair on the march turned a quarter at a stroke, into lines facing
            // off their way)
            && e.vel.len() < 0.2
            && !matches!(e.act, Act::Moving | Act::Charging)
            && d.abs() > std::f32::consts::FRAC_PI_4
            && d.abs() <= 1.9
            // a facing is a word of command (Asclepiodotus 10.1): toward the front its order gave
            // (the axis), not a step of its march round a friend or onto one enemy body
            && wrap_angle(want - e.axis).abs() < std::f32::consts::FRAC_PI_8;
        if ok { Some(d.signum()) } else { None }
    }

    /// (klisis_k) The quarter turn by files: the facing turns a right angle, the files become the
    /// ranks and the front the old depth, on the same ground.
    fn klisis(&mut self, i: usize, sign: f32) {
        let fw = self.reg.formations[self.els[i].form].file_w.max(0.1);
        let e = &mut self.els[i];
        // A veto after swapping front and depth would restore only the
        // bearing. Keep the entire old footprint while dressing in place.
        if self.tun.klisis_k >= 2.0 && self.tun.turn_commit_k > 0.0
            && matches!(e.act, Act::Idle | Act::Firing) && self.t < e.turn_lock_t
            && e.turn_sign == -(sign as i8)
        {
            return;
        }
        let files = (e.width / fw).round().max(1.0);
        e.facing = wrap_angle(e.facing + sign * std::f32::consts::FRAC_PI_2);
        std::mem::swap(&mut e.width, &mut e.depth);
        e.ranks = files;
        e.phs.defile = 0.0;
        e.seg = [0.0; NSEG];
        e.cohesion = (e.cohesion - 0.01).max(0.0);
        if self.tun.klisis_k >= 2.0 {
            self.mark_klisis(i, sign);
        }
    }

    /// (line_change_k) Body i, standing, has had its wheel from f0 toward `want` refused for want of
    /// room among its friends (friend_turn_clear). A battalion that deployed out of its column to fire
    /// and now stands in that line on a station laid out for the column (the columns of a division at
    /// deploying distance, a battalion front or less apart), with the fire fight over (no enemy still
    /// standing within twice its fire reach), ploys back into the column it was ordered in, on the same
    /// centre ('ployer le bataillon en colonne serrée', Règlement du 1er août 1791, École de bataillon
    /// art. 71-85; the column of manoeuvre, the line for fire: drill_manuals_1791_1792.md 2.3); the
    /// column then wheels on its own short front. Austerlitz s2 (obj_done_k 5 + sup_mutual_k 2 +
    /// sup_cycle_k 1): 28e Ligne 1/3-3/3, 97 m lines in 3 ranks on stations 40-53 m apart, faced -38,
    /// 73 and 95 vs their front 30 from 12:30 to dark, each one's wheel refused by the others.
    /// And a pike phalanx more than the about-face's 1.9 rad off its front countermarches (below).
    /// At 2 also: a wide line (front at least four times its depth) changes front by subdivisions
    /// where the line at the new front on the same centre cuts no deeper into a formed friend than it
    /// does now -- the platoons wheel each on its own short front and march into the new line, so the
    /// room it needs is that of the new line, not the sweep of the whole front about its centre
    /// ('changement de front', 1791 art. 619-620, by platoon wheel; drill_manuals_1791_1792.md 2.4).
    fn line_change(&mut self, i: usize, f0: f32, want: f32, turn: f32, dt: f32) {
        if self.tun.line_change_k <= 0.0 {
            return;
        }
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        if e.kind != Kind::Infantry || f.all_round || f.file_w >= 2.0 || e.act != Act::Idle || e.melee_any || !e.contacts.is_empty() || e.state.fleeing() || e.form_left > 0.0 {
            return;
        }
        let base = e.base_form;
        let reach = 2.0 * self.effective_range(i);
        let fight_over = e.nearest_enemy.map(|(j, d)| d > reach || self.els[j as usize].state.fleeing()).unwrap_or(true);
        if base != e.form && e.form_target != base && fight_over && !self.reg.formations[base].all_round && self.reg.unit_formations[e.ut].contains(&base) && self.width_in_k(i, Some(base), true) < e.width - 0.5 {
            let e = &mut self.els[i];
            e.form_target = base;
            e.form_left = -1.0;
            return;
        }
        // a phalanx of pikes, whose men do not face about one by one (the file leaders would stand at
        // the rear, the sarissas of the rear ranks over the front), reverses its front by the
        // countermarch: each file leader turns and leads his file back through its own ground, so the
        // front comes about with its leaders still in front (Asclepiodotus, Tactics 10, the exeligmoi:
        // Macedonian, Laconian and Cretan or Persian, this last on the same ground; Aelian, Tactica 27).
        // Hydaspes s3 (obj_done_k 5 + sup_mutual_k 2 + sup_cycle_k 1): Antigenes' taxis 1 halted 26 m
        // short of its place beside taxis 2 facing -11 from 10:20 to dark, its line facing 180; its
        // wheel through 169 deg refused by the hypaspists and taxis 2 beside it
        if f.id == "sarissa_phalanx" && wrap_angle(want - f0).abs() > 1.9 {
            let e = &mut self.els[i];
            e.facing = wrap_angle(e.facing + std::f32::consts::PI);
            return;
        }
        if self.tun.line_change_k >= 2.0 && e.width >= 4.0 * e.depth && self.friend_turn_clear(i, f0, want) {
            self.els[i].turn_toward(want, turn, dt);
        }
    }

    /// Two files rounding a common waypoint can block each other's turn.
    /// If both sidle along the next leg at the same reduced pace, neither
    /// ever gets space to wheel. Let the one nearer the waypoint move clear.
    /// Distance to the same point gives the queue a strict ordering. Recheck
    /// the real obstruction each tick, including whether the leader can move.
    fn yield_at_bend(&self, i: usize, tried: f32, step: V2) -> bool {
        let e = &self.els[i];
        let Some(&next) = e.via.front() else { return false };
        if e.via.len() != e.ordered_via || e.act != Act::Moving
            || !matches!(e.mode, Mode::Move | Mode::Attack) || !self.holder(i)
        {
            return false;
        }
        let cur = e.obb();
        let turned = crate::geom::Obb::new(e.pos, tried, e.width, e.depth);
        let remaining = (next - e.pos).len2();
        self.cmds[e.cmd].elements.iter().any(|&j| {
            let o = &self.els[j];
            if j == i || !o.fighting() || o.act != Act::Moving || o.via.front() != Some(&next)
                || o.via.len() != o.ordered_via || (next - o.pos).len2() >= remaining || o.vel.dot(next - o.pos) <= 0.0
                || !self.solid_for(i, j, self.passing_lines(i))
            {
                return false;
            }
            let other = o.obb();
            if (o.pos - e.pos).len2() > (cur.radius() + other.radius() + step.len()).powi(2) {
                return false;
            }
            if tried != e.facing && turned.gap(&other) < cur.gap(&other).min(0.0) - 1e-4 {
                return true;
            }
            // Even after we have turned, don't immediately take up the
            // clearance the leader still needs for its next wheel.
            let delta = wrap_angle((next - o.pos).bearing() - o.facing);
            let limit = self.turn_rate(j) * self.dt;
            let wheel = crate::geom::Obb::new(o.pos, o.facing + delta.clamp(-limit, limit), o.width, o.depth);
            let after = crate::geom::Obb { c: e.pos + step, ..cur };
            wheel.gap(&after) < other.gap(&after).min(0.0) - 1e-4
        })
    }

    /// (line_room_k) May formed body i turn from facing f0 to f1? Not if the turned footprint would
    /// cut into a formed friend that the present one is clear of: a block standing in a line
    /// cannot pivot about its centre without its ends running into its neighbours (the men of the
    /// end files would have to stand where the next block's men stand). Always true when off.
    fn friend_turn_clear(&self, i: usize, f0: f32, f1: f32) -> bool {
        if f0 == f1 {
            return true;
        }
        // (phys.rs) a formed body turns only where its wheeling flank has room; (fug_solid_k) a
        // fugitive crowd's ground swings into no formed enemy body; (occ_k) beasts wheel only where
        // they keep off their friends' ground
        if self.holder(i) || (self.tun.fug_solid_k > 0.0 && self.fugitive_crowd(i)) {
            return self.turn_room(i, f0, f1);
        }
        if !self.loose_room(i, f0, f1) {
            return false;
        }
        if self.tun.line_room_k <= 0.0 {
            return true;
        }
        let e = &self.els[i];
        if self.reg.formations[e.form].file_w >= 2.0 || e.state.fleeing() || !matches!(e.kind, Kind::Infantry | Kind::Cavalry) {
            return true;
        }
        let cur = crate::geom::Obb::new(e.pos, f0, e.width, e.depth);
        let new = crate::geom::Obb::new(e.pos, f1, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(e.pos, cur.radius() + 5.0, |j| nb.push(j));
        !nb.iter().any(|&j| {
            let j = j as usize;
            let o = &self.els[j];
            if j == i || o.side != e.side || !o.active() || o.state.fleeing() || !matches!(o.kind, Kind::Infantry | Kind::Cavalry) {
                return false;
            }
            if self.reg.formations[o.form].file_w >= 2.0 || matches!(o.mode, Mode::Withdraw | Mode::Leave) {
                return false;
            }
            let ob = o.obb();
            let gn = new.gap(&ob);
            gn < 0.0 && gn < cur.gap(&ob) - 0.05
        })
    }

    /// (line_room_k) How far body i can be displaced along `dir` (pushed back, stepping back after a
    /// bout) before it runs into a formed friend or an enemy: a body driven onto its own supports
    /// is crammed against them (`room_behind`), it does not pass into their ground. `d` when off.
    pub(crate) fn room_step(&self, i: usize, dir: V2, d: f32) -> f32 {
        if self.tun.line_room_k <= 0.0 || d <= 0.0 {
            return d;
        }
        let e = &self.els[i];
        let loose = self.reg.formations[e.form].file_w >= 2.0;
        self.clear_step(i, e.pos, dir, d, e.state.fleeing(), loose).0
    }

    /// (line_room_k >= 2) A formed foot or horse body that occupies ground with men in it: close
    /// order, not fleeing (fugitives barge through, `separate`), not passing another line by
    /// withdrawal (the relief through the intervals, Polybius 15.13-14, Livy 8.8.9).
    fn holds_ground(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.fighting() && matches!(e.kind, Kind::Infantry | Kind::Cavalry | Kind::Chariot | Kind::Elephant) && self.reg.formations[e.form].file_w < 2.0 && !self.passing_lines(i)
    }

    /// (line_room_k) Body i is passing another line and may go through its ground: at level 1 any
    /// body withdrawing or leaving the field; at level 2 only a body relieved in the passage of
    /// lines (relieve_lines), whose files pass through the open files and intervals of the line
    /// behind (Livy 8.8.9 "in intervalla ordinum"; Polybius 18.30.6-8, three feet between men).
    /// Any other withdrawal or retreat in order goes round its friends like any other march.
    pub(crate) fn passing_lines(&self, i: usize) -> bool {
        self.passing_base(i) || self.els[i].phs.tail
    }

    /// passing_lines without the tail of a passage (phys.rs: a body whose passage ended while it
    /// still stood in the other line's ground goes on passing until it is clear of it)
    pub(crate) fn passing_base(&self, i: usize) -> bool {
        let e = &self.els[i];
        // (resupply) shooters going back to the carts pass through their own lines as skirmishers do,
        // when they are in open order; a formed block of archers goes back like any formed body,
        // through the intervals or round the end of the line (phys.rs; the passage of lines,
        // line_relief.md)
        if self.resupply_due(i) && !self.reg.formations[e.form].formed_order() {
            return true;
        }
        // (screen_pass_k) light troops falling back through their own line coming up behind them
        if e.screen_back.is_some() || e.lane_pass {
            return true;
        }
        if self.tun.line_room_k >= 2.0 {
            // (relief_iv_k) a relieved body falls back through the gap its reliever left: it passes
            // through nobody
            (e.relief_back.is_some() && self.tun.relief_iv_k <= 0.0) || e.mode == Mode::Leave
        } else {
            matches!(e.mode, Mode::Withdraw | Mode::Leave)
        }
    }

    /// (screen_pass_k) Light troops formed before their own line give way to it when it comes up
    /// behind them to close with the enemy (Vegetius 2.17 'revertebantur ad suos et post eos
    /// stabant', 'excipiebant autem proelium gravis armatura'; Polybius 15.9.9-10; William of
    /// Poitiers II.17 'qui posteriores fuere fiunt primi'): they fall back straight through it, a
    /// passage of lines (`passing_base`), to stand just behind its rear rank, and take up their
    /// order again once there (or if the passage is cut short: broken, caught in hand contact).
    /// (horse_lane_k) Formed foot opens lanes for its own horse going in to the charge: the horse
    /// passes through it (a passage of lines, `passing_base`) while it stands in or against the
    /// foot's ground with its front towards it. Siborne 1848 p. 414 [V], the Union Brigade at
    /// Pack's brigade: 'it passed through the latter as well, and as quickly as it could: in some
    /// instances intervals were made for the Dragoons by the wheeling of companies; in others, by
    /// that of subdivisions or of sections: but generally the passage was effected in rather an
    /// irregular manner'; p. 494, the Prussian hussars 'moved through the intervals of the
    /// Infantry, and formed up in front'.
    pub(crate) fn horse_lanes(&mut self) {
        let n = self.els.len();
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        for i in 0..n {
            let on = {
                let e = &self.els[i];
                e.kind == Kind::Cavalry
                    && e.fighting()
                    && !e.state.fleeing()
                    && !e.melee_any
                    && e.mode == Mode::Attack
                    && matches!(e.act, Act::Moving | Act::Charging)
                    && e.style == crate::scenario::AttackStyle::Shock
                    && self.reg.formations[e.form].file_w < 2.0
            };
            if !on {
                self.els[i].lane_pass = false;
                continue;
            }
            let e = &self.els[i];
            let ib = e.obb();
            let fwd = V2::from_bearing(e.facing);
            nb.clear();
            self.grid.query(e.pos, ib.radius() + 80.0, |k| nb.push(k));
            let mut hit = false;
            for &k in &nb {
                let k = k as usize;
                let o = &self.els[k];
                if k == i || o.side != e.side || o.kind != Kind::Infantry || !self.formed_body(k) || o.state.fleeing() || o.melee_any || !o.contacts.is_empty() {
                    continue;
                }
                let g = ib.gap(&o.obb());
                // (in its ground, or against it with the foot ahead of its front)
                // (a horse brought to a stand in the foot's ground is not passing it: it walks out
                // by the tail of the passage, phs.tail)
                if (g < 0.0 && e.vel.len() > 0.5) || (g >= 0.0 && g <= 2.0 && (o.pos - e.pos).dot(fwd) > 0.0) {
                    hit = true;
                    break;
                }
            }
            self.els[i].lane_pass = hit;
        }
    }

    fn screen_pass(&mut self) {
        let n = self.els.len();
        for j in 0..n {
            let Some(b) = self.els[j].screen_back else { continue };
            let e = &self.els[j];
            let done = !e.fighting() || e.state.fleeing() || e.mode != Mode::Withdraw || e.melee_any || e.pos.dist(b) < 3.0;
            if done {
                self.els[j].screen_back = None;
                if self.els[j].fighting() && !self.els[j].state.fleeing() && self.els[j].mode == Mode::Withdraw {
                    self.rejoin_order(j);
                }
            }
        }
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        for j in 0..n {
            let e = &self.els[j];
            if e.screen_back.is_some() || !self.reg.unit_types[e.ut].skirmisher || !self.formed_body(j) || e.state.fleeing() {
                continue;
            }
            if e.melee_any || !e.contacts.is_empty() || matches!(e.mode, Mode::Withdraw | Mode::Leave | Mode::Feint) || self.passing_lines(j) || e.relief_back.is_some() {
                continue;
            }
            let jb = e.obb();
            nb.clear();
            self.grid.query(e.pos, jb.radius() + 60.0, |k| nb.push(k));
            let mut by: Option<usize> = None;
            for &i in &nb {
                let i = i as usize;
                let o = &self.els[i];
                if i == j || o.side != e.side || !self.formed_body(i) || o.state.fleeing() || self.passing_lines(i) {
                    continue;
                }
                // (a line going in to close: not light troops, not a shooting attack)
                if o.mode != Mode::Attack || !matches!(o.act, Act::Moving | Act::Charging) || self.reg.unit_types[o.ut].skirmisher || matches!(o.style, crate::scenario::AttackStyle::Fire | crate::scenario::AttackStyle::Skirmish) {
                    continue;
                }
                if o.melee_any || !o.contacts.is_empty() {
                    continue;
                }
                let fwd = V2::from_bearing(o.facing);
                let ahead = (e.pos - o.pos).dot(fwd);
                if ahead <= 0.0 {
                    continue;
                }
                // (its next steps, a metre on, would carry its front into them)
                let ob = o.obb();
                if ob.gap(&jb) > 1.0 {
                    continue;
                }
                let nxt = crate::geom::Obb::new(o.pos + fwd * 1.0, o.facing, o.width, o.depth);
                if nxt.gap(&jb) >= 0.0 {
                    continue;
                }
                by = Some(i);
                break;
            }
            let Some(i) = by else { continue };
            let o = &self.els[i];
            let fwd = V2::from_bearing(o.facing);
            let ahead = (e.pos - o.pos).dot(fwd);
            let back = e.pos - fwd * (ahead + 0.5 * (o.depth + e.depth) + 1.0);
            let (tw, th) = (self.terrain.width, self.terrain.height);
            if back.x < 0.0 || back.y < 0.0 || back.x > tw || back.y > th {
                continue;
            }
            if crate::dbg_env("BSIM_DEBUG_GIVE").is_some() {
                eprintln!("screen t={:.0} {} gives way to {}", self.t, e.name, o.name);
            }
            let (n1, n2) = (e.name.clone(), o.name.clone());
            let (side, c) = (e.side as i32, e.cmd as i32);
            let facing = e.facing;
            let e = &mut self.els[j];
            e.screen_back = Some(back);
            e.mode = Mode::Withdraw;
            e.act = Act::Moving;
            e.goal = back;
            e.slot = back;
            e.clear_waypoints();
            e.route.clear();
            e.charge = None;
            e.goal_facing = facing;
            self.event("screen_pass", side, c, j as i32, format!("{n1} fall back through {n2} coming up behind them"));
        }
    }

    /// (line_room_k >= 2) Formed friends standing on each other's ground step apart: two bodies of
    /// men cannot stand on the same ground, and whoever is not held by the enemy gives way to the
    /// one that is (a body locked in hand contact cannot move off; Polyb. 18.30.4). Each moves out
    /// along the shortest way out of the other (the minimum translation axis), the two sharing the
    /// overlap when neither or both are locked, at no more than its walk (men side-step at a walk,
    /// ut.walk), and only as far as no enemy or other formed friend is in the way (clear_step). A
    /// body standing at its place keeps the ground it was moved to (as a body driven back holds
    /// where it now stands, combat.rs push). This replaces `separate`'s gentle push of 0.75 m a
    /// tick, which had no physical basis, and applies to bodies at rest too (separate ran only for
    /// bodies on the move, so two halted bodies overlapping stayed so: Zama, the recalled hastati).
    fn give_way(&mut self, i: usize, at_rest: bool) {
        if self.tun.line_room_k < 2.0 {
            return;
        }
        // a body at rest is looked at every GW_STRIDE ticks (staggered), moving its walk for the
        // whole interval: the same rate, at a quarter of the cost
        // (phys.rs: a body found on a friend's ground is looked at every tick until it is clear, so
        // that it walks clear at its pace rather than in strides)
        let hot = self.els[i].phs.gw_hot;
        self.els[i].phs.gw_hot = false;
        let stride = if at_rest && !hot { GW_STRIDE } else { 1 };
        if at_rest && !hot && self.tick % GW_STRIDE != i as u64 % GW_STRIDE {
            return;
        }
        if !self.holds_ground(i) {
            return;
        }

        let e = &self.els[i];
        let locked = |o: &Element| o.melee_any || !o.contacts.is_empty();
        let li = locked(e);
        let ob = e.obb();
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(e.pos, ob.radius() + 5.0, |j| nb.push(j));
        let mut mv = V2::ZERO;
        for &j in &nb {
            let j = j as usize;
            if j == i || self.els[j].side != e.side || !self.holds_ground(j) {
                continue;
            }
            let o = &self.els[j];
            let (g, ax) = ob.gap_axis(&o.obb());
            if g >= 0.0 {
                continue;
            }
            // (lattice_k 3) formed friends stand on each other's ground where their cells do: the
            // boxes are only the cells' fit, and the boxes' overlap would walk a body clear of its
            // friend's box long after its men stood clear of his (Waterloo s1: 18,700 idle steps)
            // (shallower than CELL_SETTLE the lattice step parts their cells itself; deeper, they
            // step out to touching)
            let lp = self.lat_pair(i, j);
            let (g, clear) = if lp { (self.lattice_gap(i, j, V2::ZERO) + crate::lattice::CELL_SETTLE, crate::lattice::CELL_SETTLE + 0.02) } else { (g, 0.5) };
            // (and a formed body whose cells are its body with a square: the cells against the box)
            let (g, clear) = if !lp && self.lat_mixed(i, j) { (self.mixed_gap(i, j) + crate::lattice::CELL_SETTLE, crate::lattice::CELL_SETTLE + 0.02) } else { (g, clear) };
            if g >= 0.0 {
                continue;
            }
            let share = match (li, locked(o)) {
                (true, false) => 0.0,
                (false, true) => 1.0,
                _ => 0.5,
            };
            // out to the contact clearance clear_step keeps (0.5 m)
            mv += ax * ((clear - g) * share);
        }
        let want = mv.len();

        if want < 1e-3 {
            return;
        }
        let dir = mv * (1.0 / want);
        let d = want.min(self.reg.unit_types[e.ut].walk * self.dt * stride as f32);
        // (phys.rs) the way out is checked by displace: stopped only by ground it would enter or go
        // deeper into. clear_step stopped any step within 0.5 m of an enemy, even straight along its
        // front, so a body touching the enemy could never step out of a friend's ground (Hastings:
        // the Breton archers and knights wedged into each other before the English line)
        let d = self.displace(i, dir * d, crate::phys::Cause::GiveWay).len();
        if d <= 0.0 {
            return;
        }
        self.els[i].phs.gw_hot = true;
        let e = &mut self.els[i];
        if at_rest && e.mode == Mode::Hold {
            e.goal += dir * d;
            e.slot += dir * d;
        }
    }

    /// Check the path the body will take. A slide can be longer than its
    /// progress along the requested heading, even after the path is clipped.
    fn step_room_min(&self, i: usize, dir: V2, probe: StepProbe) -> (f32, Option<V2>) {
        if self.tun.step_room_k <= 0.0 {
            return (probe.progress, probe.slide);
        }
        let Some(delta) = probe.slide else {
            let s = probe.progress;
            return (if s > 0.0 { s.min(self.step_room(i, dir, s).0) } else { s }, None);
        };
        let len = delta.len();
        if len < 1e-6 {
            return (0.0, None);
        }
        let heading = delta * (1.0 / len);
        let room = self.step_room(i, heading, len).0;
        if room >= len {
            return (probe.progress, Some(delta));
        }
        let slide = heading * room;
        (slide.dot(dir).max(0.0), Some(slide))
    }

    fn obbs_gap_dbg(&self, i: usize, j: usize) -> f32 {
        let (a, b) = (&self.els[i], &self.els[j]);
        crate::geom::Obb::new(a.pos, a.facing, a.width, a.depth).gap(&crate::geom::Obb::new(b.pos, b.facing, b.width, b.depth))
    }

    pub(crate) fn clear_step(&self, i: usize, old: V2, dir: V2, step: f32, fleeing: bool, loose: bool) -> (f32, bool) {
        self.probe_step(i, old, dir, step, fleeing, loose, false).limits()
    }

    #[allow(clippy::too_many_arguments)]
    fn probe_step(&self, i: usize, old: V2, dir: V2, step: f32, fleeing: bool, loose: bool, march: bool) -> StepProbe {
        let e = &self.els[i];
        let me_obb = crate::geom::Obb::new(old + dir * step, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(old, me_obb.radius() + step + 5.0, |j| nb.push(j));
        // (return_fix_k) bodies come onto the field this tick are not in the grid yet (as collide_len)
        if self.tun.return_fix_k > 0.0 {
            nb.extend(self.arrive_new.iter().map(|&j| j as u32).filter(|&j| j as usize != i));
        }
        self.clear_step_in(i, old, dir, step, fleeing, loose, false, &nb, march)
    }

    /// (abreast_room_k) clear_step for formed body i driven back along `dir`, with the formed friends
    /// that stand abreast of it in its line passed over: any friend that is not behind it, i.e. whose
    /// centre is not both behind i's rear half-depth and within i's frontage, on i's own axis (the
    /// bend_k test of room_behind), and any body the step does not close on. Ranks behind, obstacles and
    /// bodies in the way still stop the step.
    pub(crate) fn clear_step_abreast(&self, i: usize, old: V2, dir: V2, step: f32, loose: bool) -> f32 {
        let e = &self.els[i];
        let me_obb = crate::geom::Obb::new(old + dir * step, e.facing, e.width, e.depth);
        let cur_obb = crate::geom::Obb::new(old, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(old, me_obb.radius() + step + 5.0, |j| nb.push(j));
        if self.tun.return_fix_k > 0.0 {
            nb.extend(self.arrive_new.iter().map(|&j| j as u32).filter(|&j| j as usize != i));
        }
        // abreast on the body's own axis: the push may come at a slant, the line stands square
        let rear_fwd = e.obb().fwd;
        nb.retain(|&j| {
            let o = &self.els[j as usize];
            let rel = e.pos - o.pos;
            let behind = rel.dot(rear_fwd) > 0.5 * e.depth && rel.dot(V2::new(-rear_fwd.y, rear_fwd.x)).abs() < 0.5 * e.width;
            let abreast = j as usize != i && o.side == e.side && o.active() && !o.state.fleeing() && !behind;
            // nor is it stopped by a body, friend or enemy, the step does not close on: the enemy
            // pressing its front or lapping its flank does not hold it in place as it draws back
            let ob = self.obb_of(j as usize);
            let opens = j as usize != i && ob.gap(&me_obb) >= ob.gap(&cur_obb) - 0.01;
            !abreast && !opens
        });
        self.clear_step_nb(i, old, dir, step, false, loose, &nb).0
    }

    /// clear_step over a given neighbour list (every body within the footprint's radius + step +
    /// 5 m of `old`), so that several directions can be tried on one grid query.
    #[allow(clippy::too_many_arguments)]
    fn clear_step_nb(&self, i: usize, old: V2, dir: V2, step: f32, fleeing: bool, loose: bool, nb: &[u32]) -> (f32, bool) {
        self.clear_step_in(i, old, dir, step, fleeing, loose, false, nb, false).limits()
    }

    /// (loose_gw_k) How far loose body i, stepping out of a crowd of friends (phys.rs uncrowd), can
    /// go along `dir` without stepping onto the ground of a formed friend it does not already stand
    /// on: clear_step with those friends solid, as press_wall_k makes a friend in the press (the
    /// friends it stands among it is stepping out of: uncrowd's room count decides that way).
    pub(crate) fn clear_step_giveway(&self, i: usize, old: V2, dir: V2, step: f32) -> f32 {
        let e = &self.els[i];
        let me_obb = crate::geom::Obb::new(old + dir * step, e.facing, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(old, me_obb.radius() + step + 5.0, |j| nb.push(j));
        nb.extend(self.arrive_new.iter().map(|&j| j as u32));
        nb.sort_unstable();
        nb.dedup();
        self.clear_step_in(i, old, dir, step, false, true, true, &nb, false).progress
    }

    #[allow(clippy::too_many_arguments)]
    fn clear_step_in(&self, i: usize, old: V2, dir: V2, step: f32, fleeing: bool, loose: bool, gw: bool, nb: &[u32], march: bool) -> StepProbe {
        let e = &self.els[i];
        let side = e.side;
        let me_obb = crate::geom::Obb::new(old + dir * step, e.facing, e.width, e.depth);
        let cur_obb = crate::geom::Obb::new(old, e.facing, e.width, e.depth);
        let mut step = step;
        let mut by_friend = false;
        let mut lat_room = false;
        let mut oncoming = false;
        let mut slide = None;
        for &j in nb {
            let j = j as usize;
            if j == i {
                continue;
            }
            let o = &self.els[j];
            if !o.active() {
                continue;
            }
            // (line_room_k) a formed body cannot march through a formed friend: its men (horses,
            // elephants, chariots) stand on that ground. It halts behind it, in support, unless one
            // of the two is passing the
            // other's line (withdrawing, as the hastati through the intervals: Polybius 15.13-14,
            // Livy 8.8) -- the ground in the press is taken by whoever stands on it
            // (elephants and chariots, though spaced wide, do not file through a friend's ranks nor
            // let a friend through theirs: an animal or a car with its team is not a man stepping
            // into a file interval; cav_eleph_report.md, Hydaspes, Cynoscephalae)
            let big = |k: Kind| matches!(k, Kind::Chariot | Kind::Elephant);
            let room = self.tun.line_room_k > 0.0
                && o.side == side
                && !fleeing
                && (!loose || big(e.kind))
                && matches!(e.kind, Kind::Infantry | Kind::Cavalry | Kind::Chariot | Kind::Elephant)
                && matches!(o.kind, Kind::Infantry | Kind::Cavalry | Kind::Chariot | Kind::Elephant)
                && !o.state.fleeing()
                && o.fighting()
                && (self.reg.formations[o.form].file_w < 2.0 || big(o.kind))
                && !self.passing_lines(j)
                && !self.passing_lines(i);
            // (occ_k) between an elephant or chariot body and a friend, the gap is between the ground
            // the beasts stand on: a friend goes through the intervals between beasts, and beasts
            // through the intervals between friends (Polybius 15.12.4; Livy 30.33.1-3; Arrian 3.13.6)
            // (press_wall_k) a formed friend locked in hand contact has no lanes to pass through: its
            // files are closed up on the enemy, so a loose body marching (not fleeing) may not go
            // through its ranks; a passage of lines is made through the intervals before the lines
            // close or in a relief, not through men in the press (Polybius 15.9.9, 15.13.1; Livy
            // 8.8.5-9; phys.rs `transit`: a loose body may cross a line but not stand on it)
            let press_wall = self.tun.press_wall_k > 0.0
                && loose
                && !big(e.kind)
                && !fleeing
                && o.side == side
                && !o.state.fleeing()
                && o.fighting()
                && matches!(o.kind, Kind::Infantry | Kind::Cavalry)
                && self.reg.formations[o.form].file_w < 2.0
                && (o.melee_any || o.lull_left > 0.0)
                && !self.passing_lines(j)
                && !self.passing_lines(i);
            // (loose_gw_k) a loose body giving way out of a crowd of friends steps where its men find
            // room, not onto the ranks of another formed friend: those men stand on that ground
            // (phys.rs `transit`: a loose body may cross a line on the march, not settle on it)
            let gw_wall = gw
                && self.tun.loose_gw_k > 0.0
                && loose
                && !fleeing
                && o.side == side
                && !o.state.fleeing()
                && self.formed_body(j)
                && cur_obb.gap(&self.obb_of(j)) >= 0.0
                && !self.passing_lines(j);
            // (lattice_k 3) a formed friend's ground is its cells, its box only their fit
            let gw_wall = if o.side == side && self.lat_body(j) && !self.lat_body(i) {
                gw && self.tun.loose_gw_k > 0.0 && loose && !fleeing && !o.state.fleeing() && self.obb_cells_gap(j, &cur_obb) >= 0.0 && !self.passing_lines(j)
            } else {
                gw_wall
            };
            let room = room || press_wall;
            let room = room || gw_wall;
            let occ_pair = room && self.tun.occ_k > 0.0 && (big(e.kind) || big(o.kind)) && (self.beast_body(i) || self.beast_body(j));
            let gj = |mine: &crate::geom::Obb| -> f32 {
                if occ_pair {
                    crate::geom::occ_sep(&self.occ_at(i, mine.c), &self.occ(j))
                } else {
                    mine.gap(&self.obb_of(j))
                }
            };
            let gj0 = gj;
            let cells_j = !occ_pair && o.side == side && self.lat_body(j) && !self.lat_body(i);
            let gj = |mine: &crate::geom::Obb| -> f32 { if cells_j { self.obb_cells_gap(j, mine) } else { gj0(mine) } };
            // (lat_mixed_k, lattice_k 3) this body's cells are its body and the friend is formed but
            // not (a square): the step is judged by this body's cells moved by it against the friend's
            // cells, as the invariant and resolve_friend_overlaps judge the pair (mixed_gap), not by
            // the boxes (a 1 m wide remnant of horse whose cells stood 4-12 m before its box walked
            // them into a square, Waterloo s1 1st Life Guards / Brunswick Leib Bn t 18390); the
            // rules are the box rules below
            if self.tun.lat_mixed_k > 0.0 && !occ_pair && o.side == side && self.lat_body(i) && self.lat_mixed(i, j) {
                let solid = (fleeing && !loose && !o.state.fleeing() && o.fighting() && self.reg.formations[o.form].file_w < 2.0) || room;
                if !solid {
                    continue;
                }
                let gc = |mine: &crate::geom::Obb| self.lattice_gap(i, j, mine.c - e.pos);
                let (cur, g) = (gc(&cur_obb), gc(&me_obb));
                if (o.pos - old).dot(dir) <= 0.0 {
                    if room && self.tun.line_room_k >= 2.0 && o.act != Act::Firing && g < 0.0 && g < cur - 0.01 {
                        let s2 = (step * cur.max(0.0) / (cur - g)).min(step);
                        if s2 < step {
                            step = s2;
                            by_friend = true;
                        }
                    }
                    continue;
                }
                if g >= 0.5 || (room && g >= cur - 0.1) {
                    continue;
                }
                let s2 = (cur - 0.5).max(0.0).min(step);
                if s2 < step {
                    step = s2;
                    by_friend = true;
                }
                continue;
            }
            // (lattice_k 3) a formed friend whose cells hold this body's: the dry run of the cells'
            // move below (cell_resolve) says how far the step goes, not the boxes
            if room && o.side == side && self.lat_pair(i, j) {
                lat_room = true;
                continue;
            }
            if o.side == side {
                let solid = (fleeing && !loose && !o.state.fleeing() && o.fighting() && self.reg.formations[o.form].file_w < 2.0) || room;
                // only when running into it (bodies already overlapping may separate). (line_room_k
                // >= 2: also any step that would itself carry the footprint into the friend's -- a
                // body sliding along a turned or long friend whose centre lies behind its heading;
                // a neighbour abreast is not stopped short at the clearance, only at contact)
                if !solid {
                    continue;
                }
                if (o.pos - old).dot(dir) <= 0.0 {
                    // (shooters standing to fire before an advancing line fall back through it,
                    // as the velites through the lanes and intervals, Polybius 15.9.9: the foot
                    // may clip past their corners)
                    if room && self.tun.line_room_k >= 2.0 && o.act != Act::Firing {
                        let (g, cur) = (gj(&me_obb), gj(&cur_obb));
                        if g < 0.0 && g < cur - 0.01 {
                            // stop at contact: the share of the step that keeps the gap >= 0
                            let s2 = (step * cur.max(0.0) / (cur - g)).min(step);
                            if s2 < step {
                                step = s2;
                                by_friend = true;
                            }
                        }
                    }
                    continue;
                }
                // (nothing below acts on a body the moved footprint stays 0.5 m or more clear of)
                if me_obb.surely_clear_of(o.pos, o.width, o.depth, 0.5) {
                    continue;
                }
                if room {
                    // only a step that closes on it: a neighbour abreast (moving with us) or one we
                    // already overlap does not stop us
                    let cur = gj(&cur_obb);
                    let g = gj(&me_obb);
                    if g >= 0.5 || g >= cur - 0.1 {
                        continue;
                    }
                }
            } else if o.state.fleeing() && !fleeing {
                continue; // pursue through routers
            } else if me_obb.surely_clear_of(o.pos, o.width, o.depth, 0.5) {
                continue;
            }
            let g = gj(&me_obb);
            // (sep_out_k) a body already inside another is not held there by it: a step that does not
            // deepen the overlap (it draws out or slides along) is free, as for friends above. Without
            // it a fugitive caught inside an enemy can never leave it (Cynoscephalae s1 t 7436: routed
            // light infantry stood 8 min inside Legio I hastati 7 at the map edge; disposition and
            // fudge reports)
            if self.tun.sep_out_k > 0.0 && g < 0.5 {
                let cur = gj(&cur_obb);
                if cur < 0.0 && g >= cur - 0.01 {
                    continue;
                }
                // A shove can open the gap by only a few centimetres per tick.
                // Inside the approach clearance, let the body give ground if
                // it opens the original separating axis throughout the step.
                // A larger final gap alone could mean it cut across a corner.
                if o.side != side && cur >= 0.0 && g > cur && dir.dot(cur_obb.gap_axis(&self.obb_of(j)).1) > 0.0 {
                    continue;
                }
            }
            if g < 0.5 {
                // shrink step until just touching
                let cur = gj(&cur_obb);
                let s2 = (cur - 0.5).max(0.0).min(step);
                if s2 < step {
                    step = s2;
                    by_friend = o.side == side;
                }
            }
        }
        // (lattice_k 3) the step's cells are moved (dry run) against the formed friends' cells: the
        // body goes as far as its cells make way along the step, bending round what holds them
        if lat_room && step > 1e-3 {
            let pre = old - e.pos;
            let (m, _, blocker) = self.resolve_displacement(i, pre + dir * step, march);
            let s2 = (m - pre).dot(dir).max(0.0);
            if s2 < step - 0.05 {
                if march && self.ordered_march(i) {
                    slide = Some(m - pre);
                    oncoming = blocker.is_some_and(|j| self.opposing_marches(i, j));
                    by_friend = blocker.is_some();
                } else {
                    by_friend = true;
                }
                step = s2;
            }
        }
        StepProbe { progress: step, by_friend, slide, oncoming }
    }

    /// (loose_turn_clear) May element i's footprint turn from facing f0 to f1? Not if the turned
    /// footprint would overlap a standing enemy body that the present one is clear of: the riders
    /// or skirmishers of a loose body turn each on his own ground, they do not swing the body's far
    /// end round like the flank of a close-order line. Always true when the switch is off.
    fn turn_clear(&self, i: usize, f0: f32, f1: f32) -> bool {
        self.turn_clear_at(i, f0, self.els[i].pos, f1).is_none()
    }

    /// (ltc_pivot) Turn loose body i toward bearing `want` at `rate` rad/s: an about-face first when
    /// the turn exceeds a right angle (the same footprint, nothing sweeps), then the remainder as a
    /// rotation about the centre if clear, else about the end nearest the enemy that blocks it if
    /// that is clear, else about the centre stepping back clear of that enemy (up to 20 m) if that is
    /// clear, else no rotation this tick.
    fn loose_turn(&mut self, i: usize, want: f32, rate: f32, dt: f32) {
        if self.tun.fug_solid_k > 0.0 && self.els[i].state.fleeing() {
            self.fugitive_turn(i, want, rate, dt);
            return;
        }
        let f0 = self.els[i].facing;
        let mut f = f0;
        if wrap_angle(want - f).abs() > std::f32::consts::FRAC_PI_2 + 0.05 {
            f = wrap_angle(f + std::f32::consts::PI);
        }
        let step = wrap_angle(want - f).clamp(-rate * dt, rate * dt);
        let f1 = wrap_angle(f + step);
        let pos = self.els[i].pos;
        let Some(block) = self.turn_clear_at(i, f0, pos, f1) else {
            self.els[i].facing = if self.loose_room(i, f0, f1) { f1 } else { f };
            return;
        };
        // wheel about the end of the body nearest the blocking enemy
        let right = V2::from_bearing(f).perp();
        let hw = self.els[i].width * 0.5;
        let s = if (self.els[block].pos - pos).dot(right) >= 0.0 { 1.0 } else { -1.0 };
        let piv = pos + right * (hw * s);
        let off = pos - piv;
        // (phys.rs) the centre of a body wheeling about one end moves the chord of the arc: no more
        // than the body can cover this tick at its pace (chord <= arc = half-width x angle)
        let bl = self.budget_left(i);
        let (step, f1) = if hw * step.abs() > bl { let s2 = step.signum() * bl / hw.max(1e-3); (s2, wrap_angle(f + s2)) } else { (step, f1) };
        let p1 = piv + V2::from_bearing(off.bearing() + step) * off.len();
        if self.terrain.in_bounds(p1) && self.turn_clear_at(i, f0, p1, f1).is_none() {
            let want = p1 - pos;
            let mv = self.displace(i, want, crate::phys::Cause::Pivot);
            if (mv - want).len() < 1e-3 && self.loose_room(i, f0, f1) {
                self.els[i].facing = f1;
            }
            return;
        }
        // ... else step clear of it as the men turn: the turned footprint backed off from the
        // blocking enemy by as much as it would cut into him (at most 20 m, a few seconds' ride)
        let ob = self.els[block].obb();
        let new = crate::geom::Obb::new(pos, f1, self.els[i].width, self.els[i].depth);
        let back = 0.5 - new.gap(&ob) + 0.5;
        let away = (pos - self.els[block].pos).norm();
        let p2 = pos + away * back;
        if back <= 20.0 && back <= bl && self.terrain.in_bounds(p2) && self.turn_clear_at(i, f0, p2, f1).is_none() {
            let want = p2 - pos;
            let mv = self.displace(i, want, crate::phys::Cause::Pivot);
            self.els[i].facing = if (mv - want).len() < 1e-3 && self.loose_room(i, f0, f1) { f1 } else { f };
        } else {
            self.els[i].facing = f;
        }
    }

    /// May loose body i turn from f0 to f1 where it stands? (fug_solid_k >= 2) Not if its turned
    /// ground would enter a formed enemy body (`turn_room`): its men cannot stand among the enemy's
    /// ranks. (occ_k) Nor, for a loose body of men, if the turned ground would leave its men less
    /// room off its formed friends' ranks than they need (`loose_crowded`), or less than they have
    /// now where they are already crowded: the men of the far end cannot wheel onto ground where
    /// the friend's files stand (as `friend_turn_clear` for a close-order body). Always true for
    /// other bodies and with both switches off.
    fn loose_room(&self, i: usize, f0: f32, f1: f32) -> bool {
        if f0 == f1 {
            return true;
        }
        if self.tun.fug_solid_k >= 2.0 && self.loose_enemy_body(i) && !self.turn_room(i, f0, f1) {
            return false;
        }
        if self.tun.occ_k > 0.0 && self.loose_men(i) && !self.state_fleeing(i) {
            let p = self.els[i].pos;
            let r1 = self.loose_room_fp(i, p, f1, false);
            if r1 < 0.0 && r1 < self.loose_room_fp(i, p, f0, false) - 1e-3 {
                return false;
            }
        }
        true
    }

    fn state_fleeing(&self, i: usize) -> bool {
        self.els[i].state.fleeing()
    }

    /// (fug_solid_k) Turn fugitive body i toward bearing `want` at `rate` rad/s. The men of a
    /// broken body turn and run each on his own ground: more than a right angle is an about-face
    /// where they stand (the same ground, nothing sweeps), and the crowd's ground swings round
    /// further only where it enters no formed enemy body (`turn_room`); where it would, the men run
    /// on as they stand, the crowd's ground unturned (its flight is not tied to its facing).
    pub(crate) fn fugitive_turn(&mut self, i: usize, want: f32, rate: f32, dt: f32) {
        let f0 = self.els[i].facing;
        let mut f = f0;
        if wrap_angle(want - f).abs() > std::f32::consts::FRAC_PI_2 + 0.05 {
            f = wrap_angle(f + std::f32::consts::PI);
        }
        let f1 = wrap_angle(f + wrap_angle(want - f).clamp(-rate * dt, rate * dt));
        self.els[i].facing = if self.turn_room(i, f0, f1) { f1 } else { f };
    }

    /// As turn_clear, for the footprint moved to p1 as it turns: the first enemy body the new
    /// footprint would overlap that the present one is clear of, or None.
    fn turn_clear_at(&self, i: usize, f0: f32, p1: V2, f1: f32) -> Option<usize> {
        if self.tun.loose_turn_clear <= 0.0 || (f0 == f1 && p1 == self.els[i].pos) {
            return None;
        }
        let e = &self.els[i];
        let fm = &self.reg.formations[e.form];
        if let Some(j) = self.beast_turn_block(i, f0, p1, f1) {
            return Some(j);
        }
        if fm.file_w < 2.0 {
            return None;
        }
        // 2 = mounted loose bodies only (horse swarms); 1 = all loose bodies.
        if self.tun.loose_turn_clear >= 2.0 && !(fm.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot)) {
            return None;
        }
        let cur = crate::geom::Obb::new(e.pos, f0, e.width, e.depth);
        let new = crate::geom::Obb::new(p1, f1, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(p1, cur.radius() + 5.0, |j| nb.push(j));
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if j == i || o.side == e.side || !o.active() || o.state.fleeing() {
                continue;
            }
            // (no sweep unless the new footprint comes within 0.5 m of it)
            if new.surely_clear_of(o.pos, o.width, o.depth, 0.5) {
                continue;
            }
            let ob = self.obb_of(j);
            let (gn, gc) = (new.gap(&ob), cur.gap(&ob));
            // (ltc_pivot) a body already brought up to touching distance (movement stops it 0.5 m
            // short) is not frozen by the last half metre: only a turn that drives the footprint
            // into the enemy (a metre or more deeper than it stands) is a sweep
            let sweep = if self.tun.ltc_pivot > 0.0 { gn < 0.5 && gc >= -0.5 && gn < gc - 1.0 } else { gn < 0.5 && gc >= 0.5 };
            if sweep {
                if crate::dbg_env("BSIM_DEBUG_EL").map(|n| e.name.contains(n)).unwrap_or(false) {
                    eprintln!("ltc-block t={:.0} {} act={:?} f0={:.0} f1={:.0} gap={:.1}->{:.1} vs {} w={:.0} d={:.0}", self.t, e.name, e.act, f0.to_degrees(), f1.to_degrees(), gc, gn, o.name, e.width, e.depth);
                }
                return Some(j);
            }
        }
        None
    }

    /// (occ_k) An elephant or chariot body wheels its beasts only where they keep off its friends'
    /// ground (phys.rs `occ`): the first friend the turned (and moved) beasts would stand deeper in.
    fn beast_turn_block(&self, i: usize, f0: f32, p1: V2, f1: f32) -> Option<usize> {
        if self.tun.occ_k <= 0.0 || !self.beast_body(i) {
            return None;
        }
        let e = &self.els[i];
        let cur = crate::geom::Obb::new(e.pos, f0, e.width, e.depth);
        let new = crate::geom::Obb::new(p1, f1, e.width, e.depth);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(p1, cur.radius() + 5.0, |j| nb.push(j));
        let (mut oc, mut on) = (self.occ(i), self.occ(i));
        oc.b = cur;
        on.b = new;
        for &j in &nb {
            let j = j as usize;
            if j == i || self.els[j].side != e.side || !self.holder(j) || self.passing_lines(j) || new.surely_clear_of(self.els[j].pos, self.els[j].width, self.els[j].depth, 0.0) {
                continue;
            }
            let oj = self.occ(j);
            if crate::geom::occ_sep(&on, &oj) < crate::geom::occ_sep(&oc, &oj).min(0.0) - 1e-4 {
                return Some(j);
            }
        }
        None
    }

    /// Seconds element i takes to change into formation `tgt` (drill, quality, fatigue, order).
    pub(crate) fn form_change_s(&self, i: usize, tgt: usize) -> f32 {
        let f = &self.reg.formations[tgt];
        let e = &self.els[i];
        let t = f.change_s / e.drill.max(0.3) * (1.4 - 0.8 * e.quality) * (1.0 + 0.5 * e.fatigue) * (2.0 - e.cohesion);
        // (form_ground_k) the files of the new formation dress only as well as the ground lets
        // them: the time is divided by the order the target formation can keep there -- the same
        // ground cap the march applies (rough_sens; a sarissa phalanx on rocky ground ~0.3,
        // Polybius 18.31, 18.25.7)
        let t = if self.tun.form_ground_k > 0.0 {
            let td = self.terrain.def_at(e.pos);
            let cap = (1.0 - td.disorder * f.rough_sens * 20.0 * (1.3 - 0.5 * e.drill.min(1.3))).clamp(0.15, 1.0);
            // (footing_k) the ground's disorder as its wetness makes it (terrain.rs disorder_at)
            let cap = if self.terrain.footing { (1.0 - self.terrain.disorder_at(e.pos, self.env.wet) * f.rough_sens * 20.0 * (1.3 - 0.5 * e.drill.min(1.3))).clamp(0.15, 1.0) } else { cap };
            t / cap
        } else {
            t
        };
        t.max(5.0)
    }

    pub(crate) fn turn_rate(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let ut = &self.reg.unit_types[e.ut];
        // pivot wheel: outer flank marches ut.walk*1.3 along an arc of radius = width
        if f.file_w >= 2.0 {
            return 1.0;
        }
        let r = (e.width * 0.5).max(5.0);
        (ut.walk * 1.3 / r * f.turn * (0.6 + 0.4 * e.drill)).clamp(0.003, 1.5)
    }

    fn relax_segments(&mut self, i: usize) {
        let e = &self.els[i];
        if !e.melee_any {
            let k = (-self.dt / 45.0).dexp();
            for s in &mut self.els[i].seg {
                *s *= k;
            }
            return;
        }
        // Box contact stops the march. A free file can still walk back
        // into line. Exponential decay here left the last few centimetres
        // of an empty corner open for minutes. A blocked lap must also
        // unwind when another opponent comes up behind the empty wing.
        if !e.seg.iter().any(|&s| s != 0.0)
            || !e.contacts.iter().any(|&(j, _)| self.files_apart(i, j as usize)) {
            return;
        }
        let step = self.speed_at_pace(i, 0, e.kind == Kind::Cavalry, false) * self.dt;
        let e = &mut self.els[i];
        for (s, occupied) in e.seg.iter_mut().zip(e.seg_engaged) {
            if occupied == 0.0 {
                *s -= s.clamp(-step, step);
            }
        }
    }

    fn separate(&mut self, i: usize, fleeing: bool) {
        let pos = self.els[i].pos;
        let obb = self.els[i].obb();
        let side = self.els[i].side;
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(pos, obb.radius() + 5.0, |j| nb.push(j));
        for j in nb {
            let j = j as usize;
            if j == i {
                continue;
            }
            let o = &self.els[j];
            if o.side != side || !o.active() {
                continue;
            }
            // (the overlap test last: first whether an overlap would do anything)
            if fleeing {
                if o.state.fleeing() {
                    continue;
                }
            } else {
                // (line_room_k) a friend in the press is no passage: formed bodies still keep apart
                let press_ok = self.tun.line_room_k > 0.0 && self.reg.formations[o.form].file_w < 2.0 && self.reg.formations[self.els[i].form].file_w < 2.0;
                if o.state.fleeing() || matches!(o.mode, Mode::Withdraw) || matches!(self.els[i].mode, Mode::Withdraw) || (o.melee_any && !press_ok) {
                    continue; // passage of lines
                }
            }
            if obb.surely_clear_of(o.pos, o.width, o.depth, -0.5) {
                continue;
            }
            let g = obb.gap(&self.obb_of(j));
            if g >= -0.5 {
                continue;
            }
            if fleeing {
                // routers pass through, carrying panic and disorder (Agincourt, Waterloo)
                let dtm = self.dt / 60.0;
                // (router_pass_k) the files the fugitives stand among are out of order (tuning.rs)
                let pass = if self.tun.router_pass_k > 0.0 {
                    let (r, o) = (&self.els[i], &self.els[j]);
                    let f = (r.width / o.width.max(1.0)).min(1.0);
                    let crowd = (r.men / (o.men * f).max(1.0)).min(1.0);
                    let share = f * (-g / o.depth.max(1.0)).min(1.0) * crowd;
                    // (router_geo_k) the share of the friend's ground the fugitives stand on
                    let share = if self.tun.router_geo_k > 0.0 { (obb.overlap_area(&self.obb_of(j)) / (o.width * o.depth).max(1.0)).min(1.0) * crowd } else { share };
                    // (router_geo_k 2) a crowd on the move breaks up every file it runs through, not
                    // only those it stands among at the end of the tick: the friend's ground newly
                    // entered this tick (the router's box swept back over its step, less the ground
                    // it already stood on at the start) comes off the friend's cohesion, so a
                    // passage through or along a body disorders the files crossed in the whole passage
                    // A new arrival has no previous on-field position. Only its
                    // actual overlap counts, never the shift to its entry point.
                    let swept = if self.tun.router_geo_k >= 2.0 && r.ph.present0 && o.ph.present0 {
                        let ob = self.obb_of(j);
                        // (relative to the friend: a formed body that walks into standing fugitives
                        // enters their ground as surely as fugitives running into it)
                        let disp = (r.pos - r.ph.p0) - (o.pos - o.ph.p0);
                        let start = crate::geom::Obb { c: obb.c - disp, ..obb };
                        let (df, dr) = (disp.dot(obb.fwd).abs(), disp.dot(obb.right).abs());
                        let sw = crate::geom::Obb { c: obb.c - disp * 0.5, hd: obb.hd + 0.5 * df, hw: obb.hw + 0.5 * dr, ..obb };
                        ((sw.overlap_area(&ob) - start.overlap_area(&ob)).max(0.0) / (o.width * o.depth).max(1.0)).min(1.0) * crowd
                    } else {
                        0.0
                    };
                    if crate::dbg_env("BSIM_DEBUG_ROUTPASS").is_some() {
                        let ga = (obb.overlap_area(&self.obb_of(j)) / (o.width * o.depth).max(1.0)).min(1.0) * crowd;
                        let old = f * (-g / o.depth.max(1.0)).min(1.0) * crowd;
                        eprintln!("routpass t={:.0} {} [w {:.0} d {:.0} men {:.0} v {:.1}] in {} [w {:.0} d {:.0} men {:.0} coh {:.2}] gap {:.1} crowd {:.2} share old {:.3} area {:.3} swept {:.3}", self.t, r.name, r.width, r.depth, r.men, r.vel.len(), o.name, o.width, o.depth, o.men, o.cohesion, g, crowd, old, ga, swept);
                    }
                    Some((o.cohesion - (1.0 - share)).max(swept).max(0.0))
                } else {
                    None
                };
                let o = &mut self.els[j];
                o.cohesion = (o.cohesion - pass.unwrap_or(0.15 * dtm * 2.0)).max(0.0);
                // the fear of seeing friends run is the contagion term's (morale.rs): an overlapping
                // router is the nearest fleeing friend it counts; only the disorder is extra (the old
                // direct morale write, 0.06/min per router, morale audit #4, was deleted with router_mor_k)
                continue;
            }
            // push i out along centre difference, gently
            let d = (pos - o.pos).norm();
            let d = if d.len2() < 1e-6 { V2::from_bearing(self.els[i].facing).perp() } else { d };
            let push = (-g).min(1.5) * 0.5;
            self.displace(i, d * push, crate::phys::Cause::Separate);
        }
    }
}

/// (line_room_k >= 2) ticks between give-way checks of a body at rest (a performance stride)
const GW_STRIDE: u64 = 4;

/// Energy factors of the ground at p: Pandolf terrain factor (soft ground tends toward bog, 1.8, as
/// it wets; lying snow by depth, Pandolf 1977: 2.5/3.3/4.1 at 15/25/35 cm = 1.3 + 0.08 z) and the
/// yielding-ground cost per metre (physio::sinkage).
pub fn ground_energetics(t: &Terrain, p: V2, wet: f32, snow_cm: f32) -> (f32, f32) {
    let td = t.def_at(p);
    let wet = t.wet_at(p, wet);
    let soft = (wet * td.mud_sens).min(1.0);
    let mut eta = td.eta + (1.8 - td.eta).max(0.0) * soft;
    if snow_cm > 0.0 {
        eta = eta.max(1.3 + 0.08 * snow_cm);
    }
    (eta, crate::physio::sinkage(td.sink, soft))
}

#[cfg(test)]
mod klisis_tests;

#[cfg(test)]
mod clearance_tests {
    use super::*;

    #[test]
    fn a_bent_corner_must_close_before_it_can_push_again() {
        for side in [-1.0, 1.0] {
            let mut w = World::from_json(include_str!("../../../scenarios/tests/push_column_line.json")).unwrap();
            w.tun.bout_end_k = 0.0;
            // An oblique column has yielded on the leading wing. The box
            // still stops at the line, but no occupied files are in reach.
            let col = &mut w.els[0];
            col.facing = std::f32::consts::PI + side * 0.3;
            for (k, bend) in col.seg.iter_mut().enumerate() {
                if (k < NSEG / 2) == (side > 0.0) {
                    *bend = 8.0;
                }
            }
            let a = col.obb();
            let b = w.els[1].obb();
            w.els[1].pos = a.c - b.fwd * (a.proj_extent(b.fwd) + b.hd + 1.0);
            w.rebuild_grid();
            w.lattice_init();
            w.lattice_step();
            assert!(w.lattice_gap(0, 1, V2::ZERO) > 5.0);
            for _ in 0..60 {
                let apart = w.lattice_gap(0, 1, V2::ZERO) >= 2.5;
                w.step();
                assert!(w.els[0].obb().gap(&w.els[1].obb()) >= -0.001);
                if !apart {
                    break;
                }
                for e in &w.els {
                    assert!(e.melee_any && e.contact_w.is_empty());
                    assert_eq!(e.press_recv, 0.0);
                    assert_eq!(e.ground_given, 0.0);
                }
            }
            assert!(w.els.iter().all(|e| e.press_recv > 0.0), "the free wing should dress back into contact");
        }
    }

    #[test]
    fn free_files_redress_by_at_most_one_walk_step_and_finish_small_gaps() {
        let mut w = opposing_lines(8.0);
        w.lattice_init();
        w.lattice_step();
        assert!(w.files_apart(0, 1));
        let step = w.speed_at_pace(0, 0, false, false) * w.dt;
        assert!(step > 0.1 && step < 8.0);
        let e = &mut w.els[0];
        e.melee_any = true;
        e.contacts.push((1, 0));
        e.seg[..5].copy_from_slice(&[0.1, -0.1, 8.0, -8.0, 1.0]);
        e.seg_engaged[4] = 1.0;
        w.relax_segments(0);
        assert_eq!(w.els[0].seg[..5], [0.0, 0.0, 8.0 - step, -8.0 + step, 1.0]);
    }

    fn opposing_lines(gap: f32) -> World {
        let mut w = World::from_json(include_str!("../../../scenarios/tests/hoplite_vs_sparabara.json")).unwrap();
        w.els[1].pos.y = w.els[0].pos.y - 0.5 * (w.els[0].depth + w.els[1].depth) - gap;
        w.rebuild_grid();
        w
    }

    #[test]
    fn small_push_opens_the_gap_without_packing_the_loser() {
        let w = opposing_lines(0.2);
        let back = V2::new(0.0, 1.0);
        let step = 0.04;
        assert_eq!(w.give_free(0, back, step), step);
        assert_eq!(w.bend_step(0, back, step).1, step);
        assert_eq!(w.room_step(0, -back, step), 0.0);
    }

    #[test]
    fn larger_final_gap_does_not_permit_cutting_across_a_corner() {
        let mut w = opposing_lines(0.1);
        w.els[1].pos.x = w.els[0].pos.x + 0.5 * (w.els[0].width + w.els[1].width) - 0.2;
        w.rebuild_grid();
        // The northern gap closes before the eastern one opens.
        assert_eq!(w.room_step(0, V2::new(-1.0, -1.0).norm(), 0.6), 0.0);
    }
}

#[cfg(test)]
mod turn_cost_tests {
    use super::*;

    // A formed body faces north and is asked to move south. While it is
    // dressing a previous about-face, each attempted reversal is cancelled.
    fn march(locked: bool, cohesion: f32) -> (f32, f32) {
        let mut w = World::from_json(include_str!("../../../scenarios/tests/hoplite_vs_sparabara.json")).unwrap();
        w.tun.turn_commit_k = 1.0;
        let e = &mut w.els[0];
        e.act = Act::Moving;
        e.mode = Mode::Move;
        e.goal = e.pos + V2::new(0.0, 80.0);
        e.pace = 0;
        e.cohesion = cohesion;
        e.turn_sign = 2;
        e.turn_lock_t = if locked { w.t + crate::tactics::TURN_DRESS_S } else { w.t };
        w.rebuild_grid();
        w.phys_tick_begin();
        w.movement_phase();
        (w.els[0].facing, w.els[0].cohesion)
    }

    #[test]
    fn cancelled_about_face_preserves_cohesion() {
        for cohesion in [0.8, 0.005] {
            let (facing, after) = march(true, cohesion);
            assert_eq!(facing, 0.0);
            assert_eq!(after, cohesion);
        }
    }

    #[test]
    fn completed_about_face_still_costs_cohesion() {
        let (facing, after) = march(false, 0.8);
        assert!((facing.abs() - std::f32::consts::PI).abs() < 1e-5);
        assert!((after - 0.79).abs() < 1e-6);
    }
}
