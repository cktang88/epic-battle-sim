//! Element-level perception and decision making: the "NCO brain".
//! Target selection, auto-square vs cavalry, skirmisher evasion, attack
//! styles (shock / fire / fire-then-charge), morale-gated stalls,
//! disobedient pursuit, feigned flights and elephant rampages.

use crate::data::{FireMode, Kind};
use crate::geom::{aspect_obb, wrap_angle, Aspect, Obb, V2};
use crate::scenario::AttackStyle;
use crate::world::*;
use crate::fmath::DetMath;

/// (turn_commit_k) Seconds a body that has wheeled to a new front stands on it to halt and dress
/// before it may wheel again: the words "Halt -- Dress" and the files dressing on the markers set out
/// on the new direction (Règlement 1791 art. 619-620, jalonneurs; Dundas 1792). No timed source was
/// found; 20 s is an estimate of two words of command and one dressing (facing_jitter_report.md).
pub(crate) const TURN_DRESS_S: f32 = 20.0;
/// (turn_commit_k) A formed body this close to its place steps there keeping its front.
pub(crate) const STEP_KEEP_M: f32 = 10.0;
/// Local pursuit can pass from one fleeing body to the next within this
/// gap. Seeing fugitives farther away can start a chase across the map.
pub(crate) const LOCAL_PURSUIT_M: f32 = 120.0;
/// (flee_clear_k) Look equally far for enemies on the original bearing and both detours.
const FLIGHT_LOOK_M: f32 = 300.0;
/// Distance ahead at which fleeing infantry look for a gap in friendly ranks.
const INTERVAL_LOOK_M: f32 = 100.0;
/// A flank threat within this gap requires attention even from a supporting line.
const FLANK_THREAT_M: f32 = 150.0;

impl World {
    /// (fug_interval_k) The way a fugitive body takes past a formed friend across its line of flight:
    /// round the nearer clear flank into the interval beside it, not through its ranks. A
    /// formed body that sees fugitives coming keeps them out (Polybius 15.13.9 [V]: Hannibal "did
    /// not allow the survivors in their flight to mix with his own men", levelling spears, so that
    /// they "were obliged to retreat towards the wings and the open ground beyond", 15.13.10), and
    /// lines were drawn up with intervals for the men in front to fall back through (Livy
    /// 8.8.9-12 [V]). Looks one run of 30 s ahead (100 m at a fugitive's 3.3 m/s). `away` is
    /// unchanged when the whole front can run straight through. A detour can take them along
    /// the line, never back towards the enemy.
    pub fn interval_heading(&self, i: usize, away: V2) -> V2 {
        let e = &self.els[i];
        let me = self.obb_of(i);
        let (side, look) = (away.perp(), INTERVAL_LOOK_M);
        // Project the ground ahead onto the line across the flight. An outer file can run
        // through a friend's ranks even once the centre has passed its flank, so allow the
        // full frontage on the flight bearing (cannae_yield_report.md §6).
        let mut spans = Vec::new();
        self.grid.query(e.pos, look + me.radius(), |j| {
            let j = j as usize;
            let o = &self.els[j];
            if j == i || o.side != e.side || !o.active() || o.state.fleeing() {
                return;
            }
            let f = &self.reg.formations[o.form];
            if f.file_w >= 2.0 || f.all_round {
                return;
            }
            let b = self.obb_of(j);
            let rel = b.c - e.pos;
            let front = rel.dot(away) - b.proj_extent(away);
            let lat = rel.dot(side);
            let half = b.proj_extent(side) + me.hw;
            if front > look + me.hd || lat.abs() > look + half {
                return;
            }
            // One tip of an oblique line can already lie behind us. It still bars the
            // way if we are closing on it and the swept frontage crosses its ranks.
            if front <= 0.0 {
                let flight = Obb { fwd: away, right: side, ..me };
                let sweep = Obb { c: e.pos + away * (0.5 * look), hd: me.hd + 0.5 * look, ..flight };
                if b.contains(e.pos) || flight.gap_axis(&b).1.dot(away) >= 0.0 || sweep.gap(&b) >= 0.0 {
                    return;
                }
            }
            spans.push((lat - half, lat + half, front));
        });
        // Adjacent blocks with less than a frontage between them form one obstacle. Take
        // the nearer end of the span across our path, leaving a genuine interval open.
        spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut spans = spans.into_iter().peekable();
        while let Some((lo, mut hi, mut front)) = spans.next() {
            while let Some((_, end, near)) = spans.next_if(|s| s.0 < hi) {
                hi = hi.max(end);
                front = front.min(near);
            }
            if lo < 0.0 && hi > 0.0 {
                // When neither end is in sight, keep the last step's lateral direction.
                // Otherwise each newly visible block can send them back the way they came.
                let drift = e.vel.dot(side);
                let take_lo = if -lo > look && hi > look && drift != 0.0 { drift < 0.0 } else { -lo <= hi };
                // Clear the flank before reaching the near face. A turning corner can
                // reach one half-diagonal ahead. If already closer, move along the face.
                let forward = away * (front - me.radius()).max(0.0);
                let flank = |lat| (side * lat + forward).norm();
                let (near, far) = if take_lo { (lo, hi) } else { (hi, lo) };
                let first = flank(near);
                // Keep clear_flight's open ground when the nearer wing leads into an enemy.
                // A shorter enemy horizon here can send them back and forth at its edge.
                if self.tun.flee_clear_k > 0.0 {
                    let foes = self.flight_foes(i);
                    let clear = |h| Self::flight_clearance(e.pos, h, &foes);
                    let reach = clear(first);
                    if reach < FLIGHT_LOOK_M && reach < clear(away) {
                        let other = flank(far);
                        if clear(other) > reach {
                            return other;
                        }
                    }
                }
                return first;
            }
        }
        away
    }

    // (flee_clear_k 3) Keep the existing flight path in a press, on the way
    // to a refuge, or close enough to a friendly line to seek its intervals.
    pub(crate) fn foot_clear_to_spread(&self, i: usize) -> bool {
        let e = &self.els[i];
        if e.melee_any || self.cmds[e.cmd].refuge.or(self.sides[e.side as usize].refuge).is_some() {
            return false;
        }
        let me = self.obb_of(i);
        !self.grid.query_any(e.pos, INTERVAL_LOOK_M + me.radius(), |j| {
            let j = j as usize;
            self.els[j].side == e.side && self.formed_body(j) && me.gap(&self.obb_of(j)) <= INTERVAL_LOOK_M
        })
    }

    // (flee_clear_k 2 horse, 3 also foot) Close-order crowds may mix on a tight turn.
    // Let the two sides of that overlap open out as ground becomes available.
    // Work from tick-start centres so a body moved first gets no preference.
    pub(crate) fn spread_fugitives(&self, i: usize, away: V2, stopped: bool, eligible: &[bool]) -> Option<V2> {
        let e = &self.els[i];
        if !eligible[i] || e.melee_any {
            return None;
        }
        let side = away.perp();
        let me = Obb::new(e.ph.p0, e.ph.f0, e.ph.w0, e.ph.d0);
        // Split the missing frontage equally. For coincident centres the
        // lower element ID takes the left. A blocked side can stay put.
        let mut drift = 0.0;
        self.grid.query(me.c, me.radius(), |j| {
            let j = j as usize;
            let o = &self.els[j];
            if i == j || !eligible[j] || o.side != e.side || o.kind != e.kind {
                return;
            }
            let other = Obb::new(o.ph.p0, o.ph.f0, o.ph.w0, o.ph.d0);
            let lat = (me.c - other.c).dot(side);
            let short = (if stopped { me.proj_extent(side) + other.proj_extent(side) } else { me.hw + other.hw }) - lat.abs();
            if short > 0.0 && me.gap(&other) < 0.0 {
                drift += 0.5 * short * if lat > 0.0 || lat == 0.0 && i > j { 1.0 } else { -1.0 };
            }
        });
        if drift.abs() < 0.05 {
            return None;
        }
        // A walk for a halted crowd, up to a 45-degree oblique for a running one.
        let advance = if stopped { 0.0 } else { drift.abs().max(self.reg.unit_types[e.ut].walk * self.dt) };
        let h = (away * advance + side * drift).norm();
        let len = e.depth * 0.5 + 3.0;
        if !self.terrain.in_bounds(e.pos + h * len) || self.ground_len(i, h, len) < len
            || self.clear_step(i, e.pos, h, len, true, false).0 < len {
            return None;
        }
        // A deep column's probe can land beyond a whole cliff cell. Check
        // the oblique through the gap before giving up a clear forward path.
        if e.kind == Kind::Infantry && self.terrain.traverse(e.pos, e.pos + h * len).iter().any(|&(x, y)| {
            self.terrain.move_cost(self.terrain.center_of(x, y), e.kind, false, self.reg.formations[e.form].mounted, self.env.wet) >= 99.0
        }) {
            return None;
        }
        let foes = self.flight_foes(i);
        if Self::flight_clearance(e.pos, h, &foes) < Self::flight_clearance(e.pos, away, &foes) {
            return None;
        }
        // Do not close more rapidly on a flanking enemy, even if the centre ray misses.
        if foes.iter().any(|b| {
            let to = b.c - e.pos;
            let limit = if stopped { 0.0 } else { away.dot(to).max(0.0) };
            h.dot(to) > limit
        }) {
            return None;
        }
        Some(h * if stopped { drift.abs() } else { 200.0 })
    }

    fn flight_foes(&self, i: usize) -> Vec<Obb> {
        let e = &self.els[i];
        let a = e.pos;
        let pad = 0.5 * e.width.min(60.0) + 10.0;
        let mut foes = Vec::new();
        self.grid.query(a, FLIGHT_LOOK_M + self.grid.max_r, |j| {
            let j = j as usize;
            let o = &self.els[j];
            if o.side == e.side || !o.fighting() || o.men <= 0.0 || !o.present {
                return;
            }
            let mut b = self.obb_of(j);
            if b.c.dist(a) > FLIGHT_LOOK_M + b.hw + b.hd + pad {
                return;
            }
            b.hw += pad;
            b.hd += pad;
            foes.push(b);
        });
        foes
    }

    fn flight_clearance(a: V2, h: V2, foes: &[Obb]) -> f32 {
        let end = a + h * FLIGHT_LOOK_M;
        let mut clear = FLIGHT_LOOK_M;
        for b in foes {
            if let Some((t0, _)) = b.seg_span(a, end) {
                // (within its reach already: it shuts only the ways toward the body)
                let t0 = if t0 <= 0.0 && h.dot(b.c - a) <= 0.0 { 1.0 } else { t0 };
                clear = clear.min(t0 * FLIGHT_LOOK_M);
            }
        }
        clear
    }

    /// (flee_clear_k) The heading fugitive body i runs on: of 16 bearings round `safe` (the line to
    /// its refuge, else its side's rear), the one that best combines keeping to that line, leading
    /// away from `threat` (unit vector away from the nearest enemy, or zero) and running clear of
    /// formed enemy bodies within 300 m (each box widened by the fugitives' half-frontage and 10 m).
    /// With no formed enemy within reach it is `safe` itself. Where every way is shut the least shut
    /// is taken: the fugitives press on into the enemy and are cut down there.
    pub fn clear_flight(&self, i: usize, safe: V2, threat: V2) -> V2 {
        let a = self.els[i].pos;
        let foes = self.flight_foes(i);
        if foes.is_empty() || safe.len2() < 1e-6 {
            return safe;
        }
        let b0 = safe.bearing();
        let mut best = (f32::MIN, safe);
        for k in 0..16 {
            // 0, +22.5, -22.5, +45, ... deg: ties keep the bearing nearer the line of safety
            let off = ((k + 1) / 2) as f32 * if k % 2 == 1 { 1.0 } else { -1.0 } * std::f32::consts::PI / 8.0;
            let h = V2::from_bearing(b0 + off);
            let clear = Self::flight_clearance(a, h, &foes);
            let score = h.dot(safe) + 0.5 * h.dot(threat) + 3.0 * clear / FLIGHT_LOOK_M;
            if score > best.0 + 1e-4 {
                best = (score, h);
            }
        }
        best.1
    }

    pub fn rebuild_grid(&mut self) {
        self.grid.clear();
        self.obbs = self.els.iter().map(|e| e.obb()).collect();
        self.obb_keys = self.els.iter().map(obb_key).collect();
        for (i, e) in self.els.iter().enumerate() {
            if e.active() {
                let r = 0.5 * (e.width * e.width + e.depth * e.depth).sqrt();
                self.grid.insert(i as u32, e.pos, r);
            }
        }
    }

    /// `self.els[j].obb()`, without the trigonometry when the body has neither moved, turned nor
    /// changed shape since the last grid rebuild (the box is then the one built there, bit for bit).
    #[inline]
    pub fn obb_of(&self, j: usize) -> crate::geom::Obb {
        let e = &self.els[j];
        match self.obb_keys.get(j) {
            Some(k) if *k == obb_key(e) => self.obbs[j],
            _ => e.obb(),
        }
    }

    pub fn max_range(&self, ei: usize) -> f32 {
        let e = &self.els[ei];
        let mut r: f32 = 0.0;
        for (k, &(wi, _)) in self.reg.unit_weapons[e.ut].iter().enumerate() {
            if e.ammo[k] > 0.0 {
                r = r.max(self.reg.weapons[wi].range);
            }
        }
        r
    }

    /// (no_pursue_k) The body's command is under an order that explicitly forbids pursuit
    /// (`"pursue": false`, as distinct from an order that says nothing).
    pub fn told_not_to_pursue(&self, ei: usize) -> bool {
        let cmd = &self.cmds[self.els[ei].cmd];
        self.tun.no_pursue_k > 0.0 && cmd.order.is_some() && cmd.distributed_pursue == Some(false)
    }

    fn leave_beaten_foe(&self, tc: usize, kind: crate::scenario::OrderKind, pursue: Option<bool>) -> bool {
        self.tun.no_pursue_k > 0.0 && pursue == Some(false)
            && kind == crate::scenario::OrderKind::Attack && self.cmd_fled_frac(tc) >= 0.5
    }

    /// (no_pursue_k) Command `c` is under an order not to pursue, and the enemy command it was sent
    /// against by name is beaten: half or more of its men in flight or gone (routed_k's measure).
    /// What is left of it (its rallying remnant, wherever that has run to) is not to be followed.
    pub fn foe_beaten_off(&self, c: usize) -> bool {
        if self.tun.no_pursue_k <= 0.0 {
            return false;
        }
        let Some(o) = self.cmds[c].order.as_ref() else { return false };
        let Some(crate::scenario::Target::Named(n)) = o.spec.target.as_ref() else { return false };
        match self.cmd_ix.get(n) {
            Some(&tc) if self.cmds[tc].side != self.cmds[c].side => self.leave_beaten_foe(tc, o.spec.kind, o.spec.pursue),
            _ => false,
        }
    }

    /// (barred_k) A formed friend close before body `i`'s own front, across its frontage: a body held up
    /// there is pressing on that friend's back (combat.rs press_friend), not stuck beside a neighbour.
    pub fn friend_ahead(&self, i: usize) -> bool {
        self.friend_ahead_in(i, self.tun.barred_hold_k > 0.0)
    }

    /// friend_ahead; with `pressed` (barred_hold_k) only a friend body `i` presses on: one in hand
    /// contact, `i` being close-order foot in attack (combat.rs press_friend).
    pub fn friend_ahead_in(&self, i: usize, pressed: bool) -> bool {
        let e = &self.els[i];
        let press = e.kind == Kind::Infantry && self.reg.formations[e.form].file_w < 2.0 && e.mode == Mode::Attack;
        let fwd = V2::from_bearing(e.facing);
        let right = fwd.perp();
        let me = e.obb();
        let mut found = false;
        self.grid.query(e.pos, me.radius() + 40.0, |k| {
            let k = k as usize;
            let o = &self.els[k];
            if found || k == i || o.side != e.side || !o.fighting() || !self.formed_body(k) {
                return;
            }
            // (barred_hold_k) only a friend in hand contact is pressed on; a friend standing or held
            // up itself before its front bars it as a neighbour does
            if pressed && !(press && (o.melee_any || !o.contacts.is_empty() || o.lull_left > 0.0)) {
                return;
            }
            let rel = o.pos - e.pos;
            if rel.dot(fwd) > 0.0 && rel.dot(right).abs() < 0.5 * (e.width + o.width) && me.gap(&o.obb()) < 3.0 {
                // ahead of its front rather than beside it: its centre lies beyond our front edge
                if rel.dot(fwd) > 0.5 * e.depth {
                    found = true;
                }
            }
        });
        found
    }

    /// (barred_k) The enemy body that bars foot `i`'s missiles: within `close_fire_m` (gap) of a
    /// formed enemy facing it, every missile it has left being a stand-off weapon (range > 60 m)
    /// that combat.rs will not loose there (Hdt 9.62). None when it has a weapon it can still use.
    pub fn bows_barred(&self, i: usize) -> Option<usize> {
        let e = &self.els[i];
        if self.tun.barred_k <= 0.0 || self.tun.close_fire_m <= 0.0 || e.kind != Kind::Infantry || e.melee_any || e.lull_left > 0.0 || e.state.fleeing() {
            return None;
        }
        // (throw_close_k) line foot with thrown weapons (javelin, pilum) throws them in the last rush
        // and closes with the sword: "pilis missis ... gladiis destrictis in eos impetum fecerunt"
        // (Caesar, BG 1.25.2-3); the Celts and Iberians at Cannae fought with the sword (Polybius
        // 3.114.2-3). It does not stand at a few paces throwing for half an hour. Skirmishers keep their
        // own stand-off (jav_hover and the light troops' rules).
        let throw_close = self.tun.throw_close_k > 0.0 && !self.reg.unit_types[e.ut].skirmisher;
        let mut any = false;
        let mut thrown_only = true;
        for (k, &(wi, _)) in self.reg.unit_weapons[e.ut].iter().enumerate() {
            if e.ammo[k] <= 0.0 {
                continue;
            }
            let w = &self.reg.weapons[wi];
            if w.class != crate::data::DamageClass::Missile || (w.range <= 60.0 && !throw_close) {
                return None;
            }
            thrown_only &= w.range <= 60.0;
            any = true;
        }
        if !any {
            return None;
        }
        let j = e.target.map(|t| t as usize).or(e.nearest_enemy.map(|x| x.0 as usize))?;
        let t = &self.els[j];
        if !t.active() || t.state.fleeing() || matches!(t.kind, Kind::Artillery | Kind::Engine) || self.reg.formations[t.form].file_w >= 2.0 {
            return None;
        }
        if e.obb().gap(&t.obb()) >= self.tun.close_fire_m || (e.pos - t.pos).dot(V2::from_bearing(t.facing)) <= 0.0 {
            return None;
        }
        // (hold_station_k) a wall on a hold order throws from its station and receives the attack
        if self.tun.hold_station_k > 0.0 && thrown_only && e.mode == Mode::Hold && t.mode == Mode::Attack {
            return None;
        }
        Some(j)
    }

    /// (barred_k) Foot whose bows are barred (bows_barred) does not stand there. Line foot with a hand
    /// weapon closes to hand contact: the Persians with spara, short spear and dagger (Hdt 7.61) at
    /// Plataea "dropped their bows" and met the Spartans (Hdt 9.62); the English archers at Agincourt
    /// left their bows and fell on the French with hatchets, swords and mallets (agincourt_review.md,
    /// Curry [S]; melee_tempo_medieval.md).
    /// Skirmishers (Cretan bowmen, slingers), who fight in open order and do not stand to a formed
    /// enemy, step back out of its lunge to `close_fire_m` and shoot again.
    pub fn barred_act(&mut self, i: usize) {
        let Some(j) = self.bows_barred(i) else { return };
        let gap = self.els[i].obb().gap(&self.els[j].obb()).max(0.0);
        let shield = !self.reg.unit_types[self.els[i].ut].skirmisher;
        let to = (self.els[j].pos - self.els[i].pos).norm();
        let back = self.tun.close_fire_m - gap + 2.0;
        let e = &mut self.els[i];
        let fwd = V2::from_bearing(e.facing);
        let dir = if fwd.dot(to) > 0.5 { fwd } else { to };
        e.act = Act::Moving;
        e.charge = None;
        e.goal = if shield { e.pos + dir * (gap + 1.0) } else { e.pos - dir * back };
    }

    pub fn foot_bowman(&self, ei: usize) -> bool {
        let e = &self.els[ei];
        e.kind == Kind::Infantry
            && self.reg.unit_weapons[e.ut].iter().any(|&(wi, _)| {
                let w = &self.reg.weapons[wi];
                w.class == crate::data::DamageClass::Missile && w.range > 1.5 * self.tun.inf_charge_dist
            })
    }

    /// Directional missile infantry outside the close threats handled by bows_barred.
    fn foot_archer(&self, i: usize) -> bool {
        let e = &self.els[i];
        let weapons = &self.reg.unit_weapons[e.ut];
        e.kind == Kind::Infantry && !self.reg.formations[e.form].all_round && !e.melee_any
            && e.nearest_enemy.is_some_and(|(_, r)| r >= self.tun.close_fire_m)
            && !weapons.is_empty() && weapons.iter().all(|&(wi, _)| {
                let w = &self.reg.weapons[wi];
                w.class == crate::data::DamageClass::Missile && w.range > 60.0
            })
    }

    /// A horse-archer body: mounted, in loose order, with a bow loosed on the move and arrows left.
    pub fn is_horse_archer(&self, ei: usize) -> bool {
        self.horse_archer_kind(ei, true)
    }

    /// (resupply) Body `i` has shot its quivers empty and has a supply point with loads left.
    pub fn resupply_due(&self, i: usize) -> bool {
        let e = &self.els[i];
        // (art_resupply_k) guns do not go back for ammunition: the waggons come up to them
        if matches!(e.kind, Kind::Artillery | Kind::Engine) {
            return false;
        }
        self.tun.resupply > 0.0 && e.supply_at.is_some() && e.supply_left > 0.0 && !e.ammo.is_empty() && e.ammo.iter().all(|&a| a <= 0.0)
    }

    /// As is_horse_archer; `need_ammo` false also counts a body that has shot its quivers empty.
    pub fn horse_archer_kind(&self, ei: usize, need_ammo: bool) -> bool {
        let e = &self.els[ei];
        if e.kind != Kind::Cavalry || self.reg.formations[e.form].file_w < 2.0 {
            return false;
        }
        self.reg.unit_weapons[e.ut].iter().enumerate().any(|(k, &(wi, _))| {
            let w = &self.reg.weapons[wi];
            // a bow that outranges the foot's charge: javelin horse (Numidians) must ride inside it
            // to throw, and are not horse archers in this sense
            w.fire_on_move && w.class == crate::data::DamageClass::Missile && w.range > 1.5 * self.tun.inf_charge_dist && (e.ammo[k] > 0.0 || !need_ammo)
        })
    }

    /// (jav_horse) A javelin light-horse body: mounted, in loose order, a skirmisher whose missiles
    /// are thrown on the move but do not outrange a charge (not a horse archer). Numidians.
    pub fn jav_horse_kind(&self, ei: usize) -> bool {
        let e = &self.els[ei];
        if e.kind != Kind::Cavalry || self.reg.formations[e.form].file_w < 2.0 || !self.reg.unit_types[e.ut].skirmisher {
            return false;
        }
        let thrown = self.reg.unit_weapons[e.ut].iter().any(|&(wi, _)| {
            let w = &self.reg.weapons[wi];
            w.fire_on_move && w.class == crate::data::DamageClass::Missile
        });
        thrown && !self.horse_archer_kind(ei, false)
    }

    /// (jav_horse) Is enemy body `j` a formed body javelin horse skirmishes with rather than fights
    /// hand to hand: close-order horse or chariots, or foot, not running and not itself a swarm.
    fn jav_formed(&self, j: usize) -> bool {
        let o = &self.els[j];
        !o.state.fleeing() && match o.kind {
            Kind::Cavalry | Kind::Chariot => self.reg.formations[o.form].file_w < 2.0,
            Kind::Infantry => true,
            _ => false,
        }
    }

    /// Does the ha_standoff rule set apply to body i? (ha_bow_only: horse archers only.)
    pub fn ha_standoff_on(&self, i: usize) -> bool {
        self.tun.ha_standoff > 0.0 && (self.tun.ha_bow_only <= 0.0 || self.horse_archer_kind(i, false))
    }

    /// (skirm_retire_k) Seconds between shots of body i's quickest missile weapon with ammunition
    /// left (weapon `rof`, shots a minute): the time it takes to finish a cast before turning.
    /// 0 for a body with no missiles.
    pub fn skirm_reload_s(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let mut best: f32 = 0.0;
        for (k, &(wi, _)) in self.reg.unit_weapons[e.ut].iter().enumerate() {
            let w = &self.reg.weapons[wi];
            if e.ammo[k] > 0.0 && w.range > 0.0 && w.rof > 0.0 {
                best = best.max(w.rof);
            }
        }
        if best > 0.0 { 60.0 / best } else { 0.0 }
    }

    /// (skirm_retire_k) Is a formed close-order foot enemy, not in flight, within `r` m of body i?
    fn skirm_foe_near(&self, i: usize, r: f32) -> bool {
        let e = &self.els[i];
        let mut near = false;
        self.grid.query(e.pos, r, |j| {
            let o = &self.els[j as usize];
            if !near && o.side != e.side && o.fighting() && o.men > 0.0 && !o.state.fleeing() && o.kind == Kind::Infantry
                && !self.reg.unit_types[o.ut].skirmisher && self.reg.formations[o.form].formed_order() && o.pos.dist(e.pos) < r
            {
                near = true;
            }
        });
        near
    }

    /// (skirm_retire_k) Is enemy j screened from body i by a formed friend standing across the
    /// way between them: nearer i than j along the line to j, and covering i's place on it.
    fn skirm_screened(&self, i: usize, j: usize) -> bool {
        let e = &self.els[i];
        let to = self.els[j].pos - e.pos;
        let dist = to.len();
        if dist < 1.0 {
            return false;
        }
        let dir = to * (1.0 / dist);
        let perp = V2::new(-dir.y, dir.x);
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(e.pos, dist.min(400.0), |k| nb.push(k));
        nb.iter().any(|&k| {
            let k = k as usize;
            let f = &self.els[k];
            if k == i || f.side != e.side || !f.fighting() || f.men <= 0.0 || f.state.fleeing() || !matches!(f.kind, Kind::Infantry | Kind::Cavalry) {
                return false;
            }
            if self.reg.unit_types[f.ut].skirmisher || !self.reg.formations[f.form].formed_order() {
                return false;
            }
            let rel = f.pos - e.pos;
            let along = rel.dot(dir);
            // its half-extent across the line to j
            let fwd = V2::from_bearing(f.facing);
            let half = 0.5 * (f.width * fwd.perp().dot(perp).abs() + f.depth * fwd.dot(perp).abs());
            along > 0.0 && along < dist && rel.dot(perp).abs() < half
        })
    }

    /// A screen remains missile foot after its last cast (Polybius 3.113-114). With no cast
    /// left to finish, skirm_reload_s is zero and the withdrawal threshold is charge distance.
    fn missile_screen(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.kind == Kind::Infantry
            && (self.reg.unit_types[e.ut].skirmisher || self.reg.formations[e.form].file_w >= 2.0)
            && self.reg.unit_weapons[e.ut].iter().any(|&(wi, _)| self.reg.weapons[wi].range > 0.0)
    }

    /// (skirm_retire_k) Is body i loose-order missile foot (a skirmisher, or foot in loose order
    /// with missiles) that formed close-order foot is coming on at? Then its route back: a gate
    /// just before its own line (the nearest formed friends behind it, and those level with
    /// them) at an interval of that line or past its flank, the nearest that lets its front
    /// through (a narrower interval is passed in file, at a cost), and the point 25 m behind the
    /// line beyond it, where it re-forms (Polybius 3.113-114, 15.9.9; Livy 22.47, 30.33;
    /// Asclepiodotus 6.1). No gate when it is already at the line; with no line behind it, 180 m
    /// straight away. None = not threatened (or not such a body, or in hand contact with horse,
    /// elephants or chariots, which it cannot outrun).
    pub fn skirm_retire_goal(&self, i: usize) -> Option<(Option<V2>, V2)> {
        let e = &self.els[i];
        if !self.missile_screen(i) || (e.ordered_assault && e.mode == Mode::Attack)
            || e.state.fleeing() || !e.fighting() || matches!(e.mode, Mode::Withdraw | Mode::Leave | Mode::Feint) {
            return None;
        }
        // caught by horse: no escape by running (cavalry evasion is the other rule's)
        if e.contacts.iter().any(|c| !matches!(self.els[c.0 as usize].kind, Kind::Infantry)) {
            return None;
        }
        let reload = self.skirm_reload_s(i);
        let me = self.obbs[i];
        let mut threat = V2::ZERO;
        let mut hit = false;
        let mut nb: Vec<u32> = Vec::new();
        let reach = self.tun.inf_charge_dist + 8.0 * reload + 0.5 * (e.width + e.depth);
        self.grid.query(e.pos, reach + 150.0, |j| nb.push(j));
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if o.side == e.side || !o.fighting() || o.men <= 0.0 || o.state.fleeing() || o.kind != Kind::Infantry {
                continue;
            }
            if self.reg.unit_types[o.ut].skirmisher || !self.reg.formations[o.form].formed_order() {
                continue;
            }
            let gap = me.gap(&self.obbs[j]).max(0.0);
            // its pace toward me now: the march until it launches its charge, the run in it
            let to_me = (e.pos - o.pos).norm();
            let v_close = o.vel.dot(to_me).max(0.0);
            let charging = o.charge == Some(i as u32) || o.act == Act::Charging && v_close > 0.3;
            let v = if charging { v_close.max(self.reg.unit_types[o.ut].run) } else { v_close };
            let d_w = self.tun.inf_charge_dist + v * reload;
            if gap >= d_w {
                continue;
            }
            let touching = e.contacts.iter().any(|c| c.0 as usize == j);
            // a formed friend standing across the way between us covers me: the light troops
            // stand behind their line (Polybius 15.9.9), they do not keep running from it
            if !touching && self.skirm_screened(i, j) {
                continue;
            }
            // coming on: moving my way, or charging me, or already inside its charge distance
            // and free to launch it (not held in a fight of its own)
            let closing = v_close > 0.3 || charging;
            let free = !o.melee_any && o.contacts.is_empty();
            if touching || closing || (free && gap < self.tun.inf_charge_dist) {
                threat = threat + to_me * (1.0 + (d_w - gap) / d_w.max(1.0));
                hit = true;
            }
        }
        if !hit {
            return None;
        }
        let away = if threat.len() > 1e-6 { threat.norm() } else { V2::from_bearing(e.facing + std::f32::consts::PI) };
        let side = V2::new(-away.y, away.x);
        // its own line behind it: the formed friends back along the line of retreat
        let mut friends: Vec<(f32, f32, f32, f32)> = Vec::new(); // (along, half along, lateral, half across)
        nb.clear();
        self.grid.query(e.pos, 500.0, |j| nb.push(j));
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if j == i || o.side != e.side || !o.fighting() || o.men <= 0.0 || o.state.fleeing() || !matches!(o.kind, Kind::Infantry | Kind::Cavalry) {
                continue;
            }
            if self.reg.unit_types[o.ut].skirmisher || !self.reg.formations[o.form].formed_order() {
                continue;
            }
            let rel = o.pos - e.pos;
            let fwd = V2::from_bearing(o.facing);
            let ha = 0.5 * (o.depth * fwd.dot(away).abs() + o.width * fwd.perp().dot(away).abs());
            let hx = 0.5 * (o.depth * fwd.dot(side).abs() + o.width * fwd.perp().dot(side).abs());
            let (al, la) = (rel.dot(away), rel.dot(side));
            if al + ha > 0.0 && al < 450.0 && la.abs() - hx < 300.0 {
                friends.push((al, ha, la, hx));
            }
        }
        // the line: the nearest friend behind, and those standing level with it
        let Some(&first) = friends.iter().filter(|f| f.0 - f.1 > -0.5 * e.depth && (f.2.abs() - f.3) < 150.0).min_by(|a, b| (a.0 - a.1).partial_cmp(&(b.0 - b.1)).unwrap()) else {
            return Some((None, e.pos + away * 180.0));
        };
        let mut line: Vec<&(f32, f32, f32, f32)> = friends.iter().filter(|f| (f.0 - first.0).abs() < first.1 + f.1 + 15.0).collect();
        let front = line.iter().map(|f| f.0 - f.1).fold(f32::MAX, f32::min);
        let back = line.iter().map(|f| f.0 + f.1).fold(f32::MIN, f32::max);
        // The first line fixes how far back to re-form. A second line may
        // block the file between the gate and the space needed to re-form.
        // Choose an opening clear for the whole leg.
        if self.fit_loose_screen(i) {
            let rear = back + 25.0 + e.depth;
            line.clear();
            line.extend(friends.iter().filter(|f| f.0 + f.1 >= front && f.0 - f.1 <= rear));
        }
        // its intervals and flanks: the lateral spans the line leaves open
        let mut spans: Vec<(f32, f32)> = line.iter().map(|f| (f.2 - f.3, f.2 + f.3)).collect();
        spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut merged: Vec<(f32, f32)> = Vec::new();
        for sp in spans {
            match merged.last_mut() {
                Some(m) if sp.0 <= m.1 + 1.0 => m.1 = m.1.max(sp.1),
                _ => merged.push(sp),
            }
        }
        let hw = 0.5 * e.width;
        let mut opens: Vec<(f32, f32)> = vec![(f32::MIN, merged[0].0), (merged[merged.len() - 1].1, f32::MAX)];
        for k in 1..merged.len() {
            opens.push((merged[k - 1].1, merged[k].0));
        }
        // the lateral place to pass at: in an opening, as near its own place (0) as the opening
        // lets its front through; an interval narrower than its front is passed in file (the
        // velites through the lanes, Polybius 15.9.9), at a cost of the ground its front overlaps
        let mut best = (f32::MAX, 0.0f32);
        for (a, b) in opens {
            let w = b - a;
            let lat = if w >= 2.0 * hw + 16.0 { 0.0f32.clamp(a + hw + 8.0, b - hw - 8.0) } else { 0.5 * (a + b) };
            if w < 3.0 {
                continue;
            }
            let cost = lat.abs() + 2.0 * (2.0 * hw + 16.0 - w).max(0.0);
            if cost < best.0 {
                best = (cost, lat);
            }
        }
        let lat = best.1;
        let fin = e.pos + side * lat + away * (back + 25.0 + 0.5 * e.depth);
        // well clear of its line it first falls back across to the opening, stopping as far
        // before the line as its front could reach turned (so its files, turned along the way,
        // sweep no friend), then goes straight back through it, aligned with the way of
        // withdrawal; nearer, the gate is just before the line
        let reach = hw + 0.5 * e.depth + 8.0;
        let gate_al = if front - reach >= 0.0 { front - reach } else { front - 0.5 * e.depth - 8.0 };
        let gate = if gate_al >= 0.0 && lat.abs() > 2.0 || gate_al > 2.0 { Some(e.pos + side * lat + away * gate_al) } else { None };
        Some((gate, fin))
    }

    /// (ha_evade) Where a horse-archer body rides when formed foot is within its charge reach (or is
    /// charging it): the point some way off, among the directions from straight away to square across,
    /// that leaves it furthest from all the enemy foot, inside the field and on ground horses can ride.
    /// Riding back along a line straight away from one cohort leads into the next one or into a
    /// corner; the swarm instead slides round the flank of the column (Plutarch, Crassus 24-25: the
    /// Parthians "rode round" the square and kept it under fire from all sides). None = not threatened.
    pub fn ha_evade_goal(&self, i: usize) -> Option<V2> {
        let e = &self.els[i];
        let me = self.obbs[i];
        let keep = 1.2 * self.tun.inf_charge_dist;
        let mut foot: Vec<usize> = Vec::new();
        let mut threat = V2::ZERO;
        let mut threatened = false;
        let els = &self.els;
        let side = e.side;
        let mut near: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(e.pos, 500.0 + me.radius(), |id| near.push(id));
        for &j in &near {
            let j = j as usize;
            let o = &els[j];
            if o.side == side || !o.active() || o.state.fleeing() {
                continue;
            }
            // (ha_evade_cav) close-order horse (not another swarm) is a threat too; it reaches farther
            let band = self.tun.ha_band > 0.0;
            let horse = (self.tun.ha_evade_cav > 0.0 || band)
                && ((o.kind == Kind::Cavalry && self.reg.formations[o.form].file_w < 2.0) || (band && o.kind == Kind::Chariot));
            if o.kind != Kind::Infantry && !horse {
                continue;
            }
            foot.push(j);
            let g = me.gap(&self.obbs[j]);
            let charging_me = o.charge == Some(i as u32) || (o.act == Act::Charging && o.vel.dot(e.pos - o.pos) > 0.0);
            // (ha_band) horse that is not coming on is shot at, not fled from, until it is within
            // the reach of a sudden dash; horse closing on us is fled from at twice our reach
            let closing = o.vel.dot((e.pos - o.pos).norm()) > 1.0;
            let reach = if horse && band && !closing && !charging_me { keep } else if horse { 2.0 * keep } else { keep };
            if g < reach || (charging_me && g < 2.0 * reach) {
                threatened = true;
                threat = threat + (e.pos - o.pos).norm() * (1.0 / (g.max(5.0)));
            }
        }
        if !threatened {
            return None;
        }
        let away = if threat.len() > 1e-6 { threat.norm() } else { V2::from_bearing(e.facing + std::f32::consts::PI) };
        let ride = keep + 160.0;
        let (mut best, mut best_s) = (None, f32::MIN);
        for k in -4i32..=4 {
            let ang = k as f32 * 0.4; // 0..+-92 degrees off straight away
            let (c, s) = (ang.dcos(), ang.dsin());
            let dir = V2::new(away.x * c - away.y * s, away.x * s + away.y * c);
            let p = e.pos + dir * ride;
            let ob = crate::geom::Obb::new(p, e.facing, e.width, e.depth);
            let mut clear = f32::MAX;
            for &j in &foot {
                // where the foot will be by the time we have ridden there and turned (about 40 s):
                // riding straight back before an advancing line only puts off the reckoning
                let mut fo = self.obbs[j];
                fo.c = fo.c + els[j].vel * 40.0;
                clear = clear.min(ob.gap(&self.obbs[j]).min(ob.gap(&fo)));
                // ... and not through the intervals of the enemy line on the way
                for t in [0.35f32, 0.7] {
                    let mid = crate::geom::Obb::new(e.pos + dir * (ride * t), e.facing, e.width, e.depth);
                    clear = clear.min(mid.gap(&self.obbs[j]) + 20.0);
                }
            }
            // stay on the field: penalise corners of the footprint off the map, and being driven
            // against its edge (a swarm pinned against an obstacle can be caught)
            let off = ob.corners().iter().filter(|c| !self.terrain.in_bounds(**c)).count() as f32;
            // room to go on riding this way before the field ends: a swarm that keeps falling straight
            // back before an advancing line is soon pinned; it slips round the line's flank while
            // there is still room (the Parthians rode round Crassus' square, Crassus 24.4)
            let room = {
                let tx = if dir.x > 1e-3 { (self.terrain.width - e.pos.x) / dir.x } else if dir.x < -1e-3 { e.pos.x / -dir.x } else { 1e9 };
                let ty = if dir.y > 1e-3 { (self.terrain.height - e.pos.y) / dir.y } else if dir.y < -1e-3 { e.pos.y / -dir.y } else { 1e9 };
                tx.min(ty) - me.radius()
            };
            let off = off + ((700.0 - room) / 250.0).clamp(0.0, 2.5);
            let td = self.terrain.def_at(V2::new(p.x.clamp(0.0, self.terrain.width - 1.0), p.y.clamp(0.0, self.terrain.height - 1.0)));
            let bad_ground = if td.horse >= 4.0 { 200.0 } else { 0.0 };
            // keep to the line of retreat already chosen: a swarm that swings from one flank to the
            // other at each look goes nowhere
            let keep_line = if e.act == Act::Evading && e.goal.dist(e.pos) > 20.0 { 60.0 * dir.dot((e.goal - e.pos).norm()).max(0.0) } else { 0.0 };
            let score = clear.min(400.0) - 150.0 * off - bad_ground - 5.0 * ang.abs() + keep_line;
            if score > best_s {
                best_s = score;
                best = Some(p);
            }
        }
        best
    }

    /// (ha_evade_cav) Is close-order enemy horse within 300 m of horse-archer body i? Then it
    /// evades at the gallop: a canter does not outrun charging horse.
    pub fn ha_cav_near(&self, i: usize) -> bool {
        if self.tun.ha_evade_cav <= 0.0 {
            return false;
        }
        let e = &self.els[i];
        let me = self.obbs[i];
        let mut near: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(e.pos, 300.0 + me.radius(), |id| near.push(id));
        near.iter().any(|&j| {
            let o = &self.els[j as usize];
            o.side != e.side && o.active() && !o.state.fleeing() && o.kind == Kind::Cavalry
                && self.reg.formations[o.form].file_w < 2.0 && me.gap(&self.obbs[j as usize]) < 300.0
        })
    }

    /// Cached LOS factor between two elements (refreshed every 20 s).
    pub fn los_between(&mut self, a: usize, b: usize) -> f32 {
        let key = if a < b { (a as u32, b as u32) } else { (b as u32, a as u32) };
        if let Some(&(t, v)) = self.los_cache.get(&key) {
            if self.t - t < 20.0 {
                return v;
            }
        }
        let ea = &self.els[a];
        let eb = &self.els[b];
        let ha = self.reg.unit_types[ea.ut].eye;
        let hb = self.reg.unit_types[eb.ut].eye;
        let v = self.terrain.los_k(ea.pos, ha, eb.pos, hb, self.tun.los_own_k > 0.0);
        self.los_cache.insert(key, (self.t, v));
        v
    }

    /// Share (0..1) of body i's frontage that has a clear flat-trajectory line of fire to body j.
    /// Musket balls, roundshot and canister cannot pass through friends (musket_fire.md,
    /// artillery.md), but a line of fire that passes over their heads -- guns on a rise, or a
    /// shot over a lower body in front -- is clear, and a wide line is only masked where a friend
    /// actually stands in front of it. Rays from five points across i's front to the matching
    /// points of j; each ray is blocked where it passes inside a friendly body below head height.
    pub fn fire_clear(&self, i: usize, j: usize, near: &[u32]) -> f32 {
        self.fire_clear_arc(i, j, near, 0.0)
    }

    /// (traj_k) Height H (m) of the shot's arc above the muzzle-target chord at mid-range for the
    /// weapon body i would fire at range r, or None when that fire is not masked by friends
    /// (howitzer shell or an indirect weapon in range: lobbed at high elevation). Canister in range
    /// is what a gun fires (as compute_fire): a flat cone, H = 0.
    pub fn fire_arc(&self, i: usize, r: f32) -> Option<f32> {
        let e = &self.els[i];
        let ws = &self.reg.unit_weapons[e.ut];
        let mut h = 0.0f32;
        let mut canister = false;
        for (k, &(wi, _)) in ws.iter().enumerate() {
            let w = &self.reg.weapons[wi];
            if e.ammo[k] <= 0.0 || r > w.range {
                continue;
            }
            if w.mode == FireMode::Shell || w.indirect || (w.lob && self.tun.mask_missile > 0.0) {
                return None;
            }
            if w.mode == FireMode::Canister && r <= w.range * 0.9 {
                canister = true;
            }
        }
        if canister {
            return Some(0.0);
        }
        for (k, &(wi, _)) in ws.iter().enumerate() {
            let w = &self.reg.weapons[wi];
            if e.ammo[k] > 0.0 && r <= w.range && w.mv > 0.0 {
                h = h.max(Self::arc_height(w.mv, r));
            }
        }
        Some(h)
    }

    /// Maximum ordinate (m) of a flat trajectory of range r at muzzle velocity v, above the chord
    /// (vacuum parabola, g R^2 / 8 v^2; air drag raises it at long range -- conservative).
    pub fn arc_height(v: f32, r: f32) -> f32 {
        9.81 * r * r / (8.0 * v * v).max(1.0)
    }

    /// fire_clear for a shot whose path rises `arc` m above the chord at mid-range (traj_k).
    pub fn fire_clear_arc(&self, i: usize, j: usize, near: &[u32], arc: f32) -> f32 {
        self.fire_clear_rays(i, j, near, arc, false)
    }

    /// fire_clear_arc; `facing` (mask_missile): each of i's files shoots at the part of j
    /// straight before it (its point of j's front nearest along j's line), not at the matching
    /// fraction of j's whole width -- against a wide enemy the matched rays slant across the
    /// neighbouring friendly bodies (maniples beside a maniple, Pydna) that do not mask it.
    pub fn fire_clear_rays(&self, i: usize, j: usize, near: &[u32], arc: f32, facing: bool) -> f32 {
        let (ei, ej) = (&self.els[i], &self.els[j]);
        let (oi, oj) = (self.obbs[i], self.obbs[j]);
        let side = ei.side;
        let traj = self.tun.traj_k > 0.0;
        let exact = self.tun.mask_exact > 0.0;
        // (traj_k) a gun's muzzle is at trunnion height (~1.1 m), not a standing man's eye
        let muzzle = if traj && matches!(ei.kind, Kind::Artillery | Kind::Engine) { 1.1 } else { self.reg.unit_types[ei.ut].eye };
        let za = self.terrain.elev_at(ei.pos) + muzzle;
        let zb = self.terrain.elev_at(ej.pos) + 0.6 * self.reg.unit_types[ej.ut].eye;
        // only friends whose box comes near the line between the two bodies can mask it (prefilter:
        // at gun ranges hundreds of friends are in the query radius, a handful lie across the line)
        let (ca, cb) = (oi.c, oj.c);
        let reach = oi.hw.max(oj.hw);
        let friends: Vec<usize> = near
            .iter()
            .map(|&k| k as usize)
            .filter(|&k| {
                k != i && k != j && self.els[k].side == side && self.els[k].active() && crate::geom::dist_point_segment(self.obbs[k].c, ca, cb) < self.obbs[k].radius() + reach
                    // (facing) only a friend standing between, i.e. nearer the enemy than the
                    // shooter, masks him: not the next body in the same line, crowded beside him
                    && (!facing || self.obbs[k].gap(&oj) + 2.0 < oi.gap(&oj))
            })
            .collect();
        if friends.is_empty() {
            return 1.0;
        }
        const N: usize = 5;
        let mut clear = 0;
        for r in 0..N {
            let u = (r as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let a = oi.c + oi.right * (u * oi.hw);
            let b = if facing {
                oj.c + oj.right * (a - oj.c).dot(oj.right).clamp(-oj.hw, oj.hw)
            } else {
                oj.c + oj.right * (u * oj.hw * oj.right.dot(oi.right).signum())
            };
            let len = a.dist(b);
            let n = (len / 6.0).ceil().max(1.0) as i32;
            // per friend, only the samples inside its bounding circle can be masked: walk those
            // (chord of the circle on the ray) instead of testing every friend at every sample
            let ab = b - a;
            let len2 = (len * len).max(1e-6);
            let blocked = friends.iter().any(|&k| {
                let ob = &self.obbs[k];
                if exact {
                    // (mask_exact) where the ray actually crosses the friend's box: entry, middle and
                    // exit (the shot's height, chord plus a concave arc, is lowest at an end of the crossing)
                    let Some((t0, t1)) = ob.clip_segment(a, b) else { return false };
                    let eye = self.reg.unit_types[self.els[k].ut].eye + 0.5;
                    return [t0, 0.5 * (t0 + t1), t1].iter().any(|&t| {
                        let p = a.lerp(b, t);
                        if oi.contains(p) || oj.contains(p) {
                            return false;
                        }
                        let (lift, disp) = if traj { (4.0 * arc * t * (1.0 - t), 0.5 + 0.002 * t * len) } else { (0.0, 0.0) };
                        za + (zb - za) * t + lift < self.terrain.elev_at(p) + eye + disp
                    });
                }
                let rad = ob.radius();
                let t0 = (ob.c - a).dot(ab) / len2;
                let perp2 = (ob.c - a.lerp(b, t0)).len2();
                if perp2 > rad * rad {
                    return false;
                }
                let h = ((rad * rad - perp2).sqrt()) / len.max(1e-3);
                let s_lo = (((t0 - h) * n as f32).floor() as i32).max(1);
                let s_hi = (((t0 + h) * n as f32).ceil() as i32).min(n - 1);
                let eye = self.reg.unit_types[self.els[k].ut].eye + 0.5;
                (s_lo..=s_hi).any(|s| {
                    let t = s as f32 / n as f32;
                    let p = a.lerp(b, t);
                    if oi.contains(p) || p.dist(ob.c) > rad {
                        return false;
                    }
                    // the line passes over a friend whose heads are below it (0.5 m clearance)
                    // (traj_k: along the shot's arc, clearing heads by 1 m + 2 mrad of vertical dispersion)
                    let (lift, disp) = if traj { (4.0 * arc * t * (1.0 - t), 0.5 + 0.002 * t * len) } else { (0.0, 0.0) };
                    ob.contains(p) && za + (zb - za) * t + lift < self.terrain.elev_at(p) + eye + disp
                })
            });
            if !blocked {
                clear += 1;
            }
        }
        clear as f32 / N as f32
    }

    /// Line of fire from `i` to its target `j`, with the friends near the line queried afresh.
    pub fn target_clear_now(&self, i: usize, j: usize) -> f32 {
        self.target_clear_arc(i, j, 0.0)
    }

    /// target_clear_now for a shot rising `arc` m above the chord (traj_k).
    pub fn target_clear_arc(&self, i: usize, j: usize, arc: f32) -> f32 {
        self.target_clear_rays(i, j, arc, false)
    }

    pub fn target_clear_rays(&self, i: usize, j: usize, arc: f32, facing: bool) -> f32 {
        let (e, t) = (&self.els[i], &self.els[j]);
        let mut nb: Vec<u32> = Vec::with_capacity(64);
        self.grid.query(e.pos.lerp(t.pos, 0.5), e.pos.dist(t.pos) * 0.5 + e.width + 30.0, |k| nb.push(k));
        self.fire_clear_rays(i, j, &nb, arc, facing)
    }

    /// Re-facing cells (subunits.md phase 2): end segments wheel back to meet a threat on that
    /// flank and the rear ranks face about to meet one behind, while the rest keeps the front -- up
    /// to four fronts at once. The legion "faced about" in two divisions (Caesar BG 1.25) and formed
    /// the orbis (BG 4.37, 5.33); a phalanx cannot (Polybius 18.26.4), formation `second_front` = 0.
    /// A cell wheels at the drill-book wheeling pace (below), scaled by second_front x drill.
    /// A disordered or fleeing body cannot, and its turned cells fall back into line.
    fn update_second_front(&mut self, i: usize, dt: f32) {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let sf = f.second_front * self.tun.second_front_k;
        if sf <= 0.0 && e.turned == [0.0; 2] && e.turned_rear == 0.0 {
            return;
        }
        // ... and a body pressed on three sides or more is being crushed into a contracting mass, not
        // re-forming: at Cannae "the circle became more and more contracted" and the enclosed men
        // were killed where they stood (Polybius 3.116; flank_attack_break.md, conduct/cannae.md)
        let mut sides_in_contact = [false; 4];
        for &(j, _) in &e.contacts {
            // by where the enemy is, not by which way our cells now face it
            let geo = aspect_obb(&self.obbs[i], &self.obbs[j as usize]);
            let k = if geo == Aspect::Front { 3 } else { self.threat_dir(i, j as usize, geo) };
            sides_in_contact[k] = true;
        }
        let mut crushed = sides_in_contact.iter().filter(|&&b| b).count() >= 3;
        // packed in: engaged in front with friendly bodies pressed against both sides -- the army at
        // Adrianople was too crowded to turn: "so crowded together that hardly anyone could pull out his sword" (Ammianus 31.13; compression_crush.md)
        if sides_in_contact[3] && !crushed {
            let (me, right, side) = (self.obbs[i], self.obbs[i].right, e.side);
            let (mut l, mut r) = (false, false);
            self.grid.query(e.pos, me.radius() + 20.0, |k| {
                let k = k as usize;
                if k == i {
                    return;
                }
                let f = &self.els[k];
                if f.side == side && f.active() && !f.state.fleeing() && self.obbs[k].gap(&me) < 3.0 {
                    if (f.pos - me.c).dot(right) < 0.0 { l = true } else { r = true }
                }
            });
            crushed = l && r;
        }
        let able = sf > 0.0 && !f.all_round && !e.state.fleeing() && e.cohesion > 0.4 && e.form_left <= 0.0 && !crushed;
        let mut g = [0.0f32; 3];
        if able {
            for k in 0..2 {
                if e.threat_w[k] > 0.0 {
                    g[k] = crate::world::World::segs_to_face(e.width, e.threat_w[k]);
                }
            }
            // both flanks cannot take more than the whole line; the front keeps what is left
            let tot = g[0] + g[1];
            if tot > NSEG as f32 {
                g[0] *= NSEG as f32 / tot;
                g[1] *= NSEG as f32 / tot;
            }
            if e.threat_w[2] > 0.0 {
                g[2] = 1.0;
            }
            // (sf_locked_k) a segment locked with the enemy to its front does not wheel: only the
            // part of the line not committed turns, counted from each end up to the first engaged
            // segment (Caesar BG 1.25: the third line faced about while the first two fought on;
            // Polybius 18.30.4: the files pressing from behind 'render it impossible for the front
            // ranks to face about'; Thuc. 5.71-72, Mantinea: the engaged line's ordered shift failed;
            // second_front.md). The rear ranks may still face about (g[2]).
            if self.tun.sf_locked_k > 0.0 {
                for k in 0..2 {
                    let mut free = 0.0f32;
                    for s in 0..NSEG {
                        let idx = if k == 0 { s } else { NSEG - 1 - s };
                        if e.seg_engaged_prev[idx] > 0.5 {
                            break;
                        }
                        free += 1.0;
                    }
                    g[k] = g[k].min(free);
                }
            }
        }
        // a segment wheels a quarter-turn on its inner end: the outer file walks pi/2 x its width at
        // the wheeling pace, 120 paces of 30 in a minute (Dundas 1788 [V-OCR]: "the pace in all
        // wheelings") = 1.52 m/s; the rear ranks face about in about the same time. Scaled by the
        // formation's capacity and the unit's drill (no ancient source gives a cadence).
        let segw = (e.width / NSEG as f32).max(2.0);
        let wheel_s = std::f32::consts::FRAC_PI_2 * segw / 1.52;
        let rate = sf.min(1.0) * e.drill.max(0.3) / wheel_s * dt;
        // turning cells that are themselves locked in melee breaks the line up: as the ring closed at
        // Cannae the Romans fought "no longer in line, yet singly, or in maniples" (Polybius 3.116,
        // compression_crush.md [V]); segments not in contact wheel freely (the uncommitted part of
        // the line, BG 1.25). Rear ranks are not in the fight and face about without the cost.
        // PROVISIONAL magnitude (second_front_cost per engaged segment turned), less for better troops.
        let q = e.quality;
        // (the last tick's: this one's melee has not run yet, and seg_engaged is cleared at the
        // tick's start, so the engaged-segment cost never applied)
        let eng = e.seg_engaged_prev;
        // ... and turning under fire costs order too: at Leuthen the Austrian lines turned 90 degrees
        // under fire and the flank collapsed (flanking_dynamics.md 2)
        let under_fire = e.incoming_tick > 0.0;
        let e = &mut self.els[i];
        let mut cost = 0.0;
        for k in 0..2 {
            let old = e.turned[k];
            let d = (g[k] - old).clamp(-rate, rate);
            e.turned[k] += d;
            if d > 0.0 {
                // the segments swept by this turn, counted from that end
                let (a, b) = (old, old + d);
                for s in 0..NSEG {
                    let ov = ((s as f32 + 1.0).min(b) - (s as f32).max(a)).max(0.0);
                    if ov > 0.0 {
                        let idx = if k == 0 { s } else { NSEG - 1 - s };
                        cost += ov * if under_fire { 1.0 } else { eng[idx] };
                    }
                }
            }
        }
        let d = (g[2] - e.turned_rear).clamp(-rate / 2.0, rate / 2.0);
        e.turned_rear += d;
        if cost > 0.0 {
            let c0 = e.cohesion;
            e.cohesion = (e.cohesion - self.tun.second_front_cost * cost * (1.3 - 0.6 * q)).max(0.0);
            e.coh_acc[4] += c0 - e.cohesion;
        }
    }

    pub fn perceive(&mut self) {
        // Check every pair against the current footprints, even on ticks
        // between full surveys or while either body is attending to a third.
        // A lull stops the blows immediately. Its first tick does not prove
        // that the step back found enough room for a new approach.
        self.melee_bouts.retain(|&(i, j)| {
            let (a, b) = (&self.els[i as usize], &self.els[j as usize]);
            let gap = self.obbs[i as usize].gap(&self.obbs[j as usize]);
            let keep = a.fighting() && b.fighting() && gap <= crate::combat::MELEE_BREAK_GAP_M;
            if !keep && crate::dbg_env("BSIM_DEBUG_CHARGE") == Some("bouts") {
                eprintln!("bout t={:.0} pair={i},{j} end gap={gap:.2} fighting={}", self.t, a.fighting() && b.fighting());
            }
            keep
        });
        let n = self.els.len();
        let every = self.tun.perceive_every.max(1) as u64;
        let full = self.tick % every == 0;
        let mut near_buf: Vec<u32> = Vec::with_capacity(64);
        let mut cands: Vec<(f32, u32)> = Vec::with_capacity(16);
        // what the neighbour loop reads first of every body in reach, packed (none of it changes
        // during perception), so that bodies passed over cost no walk through their records
        let snap: Vec<PerceiveSnap> = self.els.iter().map(|e| PerceiveSnap { pos: e.pos, width: e.width, depth: e.depth, side: e.side, active: e.active(), fleeing: e.state.fleeing(), routing: e.state.fleeing() && !e.feigning, kind: e.kind }).collect();
        for i in 0..n {
            if !self.els[i].active() {
                // a body gone, surrendered or off the field is in contact with nobody: its list is not
                // left as it stood when it went (Cannae snapshots showed 21-34 such bodies 'in contact'
                // for four hours)
                self.els[i].contacts.clear();
                continue;
            }
            // contacts every tick (cheap)
            let me_obb = self.obbs[i];
            let side = self.els[i].side;
            let my_r = me_obb.radius();
            near_buf.clear();
            let qr = if full { self.max_range(i).max(700.0) } else { my_r + 60.0 };
            let pos = self.els[i].pos;
            self.grid.query(pos, qr, |id| near_buf.push(id));
            let mut contacts: Vec<(u32, u8)> = vec![];
            let mut surprised = false;
            let mut nearest: Option<(u32, f32)> = None;
            let mut threat_cav = 1e9f32;
            let mut threat_flank = 0u8;
            let mut threat_men = 0.0f32;
            let mut threat_by: Vec<(u32, f32)> = vec![];
            let mut best_target: Option<(u32, f32)> = None;
            let mut nf_cands: Vec<(f32, u32)> = Vec::new();
            let mut front: Option<(u32, f32)> = None;
            // (frame_k) the frontal corridor is measured across the body's own front, the frame
            // `behind` and the fire arc already use; 0 = across its order's axis of advance
            // (turn_commit_k) ... the front it holds or is wheeling to (its goal facing), not this
            // tick's facing: else each tick of a wheel toward one foe moved the corridor onto the
            // other, and the body swung between them (Pharsalus s1, 3rd line centre 2: march
            // target swapping between two cohorts 80 m apart on alternate ticks, facing -3/-11)
            let fr_f = if self.tun.turn_commit_k > 0.0 { self.els[i].goal_facing } else { self.els[i].facing };
            let axis_r = if self.tun.frame_k > 0.0 { V2::from_bearing(fr_f).perp() } else { V2::from_bearing(self.els[i].axis).perp() };
            let fr_face = V2::from_bearing(fr_f);
            let my_half_w = self.els[i].width * 0.5;
            let my_depth = self.els[i].depth;
            let rng_max = self.max_range(i);
            let face = V2::from_bearing(self.els[i].facing);
            let all_round = self.reg.formations[self.els[i].form].all_round;
            let is_art = matches!(self.els[i].kind, Kind::Artillery | Kind::Engine);
            let no_cb = is_art && self.tun.art_husband_k > 0.0 && self.cmds[self.els[i].cmd].doctrine.guns_on_troops == Some(true);
            // (art_objective_k) guns ordered to fire on the troops at the attack's objective
            let objective = if is_art && self.tun.art_objective_k > 0.0 && self.els[i].mode == Mode::Bombard { self.els[i].fire_on } else { None };
            // flat-trajectory weapons (musket balls, roundshot, canister) cannot fire through their own men
            // (mask_missile) ... nor can crossbows, javelins and bolts; bows and slings can (lobbed,
            // see fire_arc), so a body armed with them still chooses as before
            let mask_mis = self.tun.mask_missile > 0.0 && self.tun.traj_k > 0.0;
            // ... a body whose only flat missiles are bows, javelins and the like (no firearms)
            let mask_mis_only = mask_mis && !self.reg.unit_weapons[self.els[i].ut].iter().any(|&(w, _)| {
                matches!(self.reg.weapons[w].class, crate::data::DamageClass::Ballistic | crate::data::DamageClass::Roundshot)
            });
            let flat = self.reg.unit_weapons[self.els[i].ut].iter().any(|&(w, _)| {
                let wd = &self.reg.weapons[w];
                matches!(wd.class, crate::data::DamageClass::Ballistic | crate::data::DamageClass::Roundshot) || (mask_mis && wd.class == crate::data::DamageClass::Missile)
            });
            let arc_cos = (self.tun.fire_arc_deg.to_radians() * if is_art { 1.4 } else { 1.0 }).dcos();
            // (ha_shot) a horse archer turns in the saddle and shoots to either side and over the
            // croup as he rides away: "the Parthians shot as they fled" (Plutarch, Crassus 24.6)
            let fire_all_round = all_round || (self.tun.ha_shot > 0.0 && self.is_horse_archer(i));
            let mut friends_k: Option<Vec<u32>> = None;
            let mut screens: Option<Vec<(V2, f32, f32, u8, u32)>> = None;
            let fog_low = self.env.w.fog_below.is_some();
            let los_seen = self.tun.los_perceive > 0.0;
            let eye_i = self.reg.unit_types[self.els[i].ut].eye;
            let vis_i = if full { self.env.vis_range(self.terrain.elev_at(pos)) } else { 1e9 };
            // strongest threat or contact off the front, per direction [left, right, rear]: its
            // frontage (what the cells must turn to meet) and weight
            let (mut th_w, mut th_men) = ([0.0f32; 3], [0.0f32; 3]);
            for &j in near_buf.iter() {
                let j = j as usize;
                if j == i {
                    continue;
                }
                let os = &snap[j];
                if os.side == side || !os.active {
                    continue;
                }
                let oobb = self.obbs[j];
                // (engage_k) a pair standing off at the safety distance stays in contact up to
                // 2 x bout_step_m apart (the same face-to-face distance as morale's at_close)
                let keep_off = self.tun.engage_k > 0.0 && !os.fleeing && !self.els[i].state.fleeing() && self.standoff_pair(i, j);
                let reach = if keep_off { 2.0 * self.tun.bout_step_m } else { 2.5 };
                // (between full surveys only contact matters)
                if !full && me_obb.surely_apart_obb(&oobb, reach) {
                    continue;
                }
                // A full survey of a body known to be too far off to change anything already found
                // (not in contact, no flank threat, out of range, no nearer than the nearest and the
                // best front score so far, no closer horse threat) skips the exact gap: `lb` is a
                // lower bound on it. Not with los_perceive, whose cache each pair visit updates.
                if full && !los_seen {
                    let dc = oobb.c - me_obb.c;
                    let lb = (dc.dot(me_obb.fwd).abs() - me_obb.hd).max(dc.dot(me_obb.right).abs() - me_obb.hw) - oobb.radius() - 0.1;
                    let skip = if os.routing {
                        lb >= 60.0
                    } else {
                        lb >= FLANK_THREAT_M
                            && lb > rng_max
                            && nearest.map(|x| lb >= x.1).unwrap_or(false)
                            && (!matches!(os.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) || lb >= 600.0 || lb >= threat_cav)
                            && front.map(|x| {
                                let lat_excess = ((os.pos - pos).dot(axis_r).abs() - my_half_w - os.width * 0.5).max(0.0);
                                let behind = (-(os.pos - pos).dot(fr_face) - my_depth * 0.5).max(0.0);
                                lb + 2.5 * (lat_excess + behind) >= x.1
                            }).unwrap_or(false)
                    };
                    if skip {
                        continue;
                    }
                }
                let o = &self.els[j];
                let gap = me_obb.gap(&oobb);
                if gap < 2.5 && self.tun.screen_k > 0.0 && !os.fleeing {
                    // (screen_k) hand strokes with an enemy first seen only inside 60 m: surprise,
                    // taken once per pair
                    let mut fs = self.first_seen.lock().unwrap();
                    let v = fs.entry((i as u32, j as u32)).or_insert(0.0);
                    if *v >= 0.0 {
                        if *v <= 60.0 {
                            surprised = true;
                        }
                        *v = -1.0;
                    }
                }
                if gap < reach {
                    // an enemy body striking the junction between us and an adjacent friendly body
                    // meets two fronts, not a naked flank
                    let asp = self.line_aspect(i, j);
                    contacts.push((j as u32, asp as u8));
                    let geo = if all_round { Aspect::Front } else { aspect_obb(&me_obb, &oobb) };
                    if geo != Aspect::Front && !o.state.fleeing() {
                        let k = self.threat_dir(i, j, geo);
                        if o.men > th_men[k] {
                            th_w[k] = o.width;
                            th_men[k] = o.men;
                        }
                    }
                }
                if !full {
                    continue;
                }
                // an enemy hidden by fog or darkness is not seen until it is upon us (Austerlitz:
                // Soult's columns climbed the Pratzen unseen in the valley fog; Cynoscephalae: the
                // armies blundered into each other in the mist, Polybius 18.20); bodies in contact
                // still feel each other
                if gap > vis_i.min(if fog_low { self.env.vis_range(self.terrain.elev_at(o.pos)) } else { 1e9 }) {
                    continue;
                }
                // ... nor one hidden by the ground: a crest, a wood or a village between us. Frederick's
                // army marched round the Austrian left behind a line of low hills, unseen, while his
                // horse demonstrated against their right (Duffy, Prussia's Glory; Leuthen 1757);
                // Wellington's reverse slopes. Bodies close by are always seen.
                if los_seen && gap > 60.0 && !{
                    // ground changes slowly: re-test a pair every 30 s. Out of sight is not out of
                    // mind: an enemy seen within the last few minutes that has not moved far from
                    // where it was seen is still known to be there (a line behind a crest, Wellington's
                    // reverse slope); one that has marched off behind the hills is lost (Leuthen)
                    let key = (i as u32, j as u32);
                    let mut c = self.seen_cache.lock().unwrap();
                    let e = c.entry(key).or_insert((-1e9, 0.0, -1e9, o.pos));
                    if self.t - e.0 >= 30.0 {
                        e.0 = self.t;
                        e.1 = self.terrain.los_k(pos, eye_i, o.pos, self.reg.unit_types[o.ut].eye, self.tun.los_own_k > 0.0);
                    }
                    if e.1 >= 0.15 {
                        e.2 = self.t;
                        e.3 = o.pos;
                    }
                    e.1 >= 0.15 || (self.t - e.2 < self.tun.los_memory_s && o.pos.dist(e.3) < 150.0)
                } {
                    continue;
                }
                // (screen_k) ... nor one standing behind its own side's bodies as high as the sight
                // line (Caesar's six cohorts behind his horse, Plut. Pomp. 69.3)
                if self.tun.screen_k > 0.0 && gap > 60.0 {
                    let eye_j = self.reg.unit_types[o.ut].eye;
                    // (the bodies that could screen, packed once per body surveyed: centre, bounding
                    // radius + 1 m, eye height, side, index; the same tests as before, in the same order
                    // of bodies, on a compact list)
                    let scr = screens.get_or_insert_with(|| {
                        near_buf
                            .iter()
                            .filter(|&&k| snap[k as usize].active && !snap[k as usize].fleeing)
                            .map(|&k| {
                                let b = &self.obbs[k as usize];
                                (b.c, b.radius() + 1.0, self.reg.unit_types[self.els[k as usize].ut].eye, snap[k as usize].side, k)
                            })
                            .collect::<Vec<(V2, f32, f32, u8, u32)>>()
                    });
                    let hmin = eye_i.min(eye_j);
                    let hidden = scr.iter().any(|&(c, rr, h, sd, k)| {
                        if k as usize == j || sd != os.side || h < hmin {
                            return false;
                        }
                        // (the sight line passes outside the screen's bounding circle, 1 m margin
                        // for rounding: no span; exact)
                        if c.x < pos.x.min(o.pos.x) - rr || c.x > pos.x.max(o.pos.x) + rr || c.y < pos.y.min(o.pos.y) - rr || c.y > pos.y.max(o.pos.y) + rr {
                            return false;
                        }
                        let (sd, cd) = (o.pos - pos, c - pos);
                        let sl2 = sd.dot(sd);
                        let t = if sl2 > 0.0 { (cd.dot(sd) / sl2).clamp(0.0, 1.0) } else { 0.0 };
                        let q = cd - sd * t;
                        if q.dot(q) > rr * rr {
                            return false;
                        }
                        match self.obbs[k as usize].seg_span(pos, o.pos) {
                            // the line's height where it leaves the screen, nearest the target
                            Some((_, t1)) if t1 < 0.999 => h >= eye_i + (eye_j - eye_i) * t1,
                            _ => false,
                        }
                    });
                    if hidden {
                        continue;
                    }
                    self.first_seen.lock().unwrap().entry((i as u32, j as u32)).or_insert(gap);
                } else if self.tun.screen_k > 0.0 {
                    self.first_seen.lock().unwrap().entry((i as u32, j as u32)).or_insert(gap);
                }
                if o.state.fleeing() && !o.feigning {
                    // routers are pursuit targets, not threats
                    if nearest.map(|x| gap.max(0.0) < x.1).unwrap_or(true) && gap < 60.0 {
                        nearest = Some((j as u32, gap.max(0.0)));
                    }
                    continue;
                }
                let d = gap.max(0.0);
                // how far the enemy lies outside my frontal corridor (troops engage what is in front of them)
                let lat_excess = ((o.pos - pos).dot(axis_r).abs() - my_half_w - o.width * 0.5).max(0.0);
                // ... and what is before them, not behind (an enemy past the front rank is no target
                // for the advance; it is a flank or rear threat, handled below)
                let behind = (-(o.pos - pos).dot(fr_face) - self.els[i].depth * 0.5).max(0.0);
                let fscore = d + 2.5 * (lat_excess + behind);
                // A screened fight must not displace an eligible second choice.
                // Keep measuring threats and fire opportunities independently.
                let nearer = nearest.map(|x| d < x.1).unwrap_or(true);
                let better_front = front.map(|x| fscore < x.1).unwrap_or(true);
                if (nearer || better_front) && !self.screened_relief_fight(i, j, d) {
                    if nearer {
                        nearest = Some((j as u32, d));
                    }
                    if better_front {
                        front = Some((j as u32, fscore));
                    }
                }
                if matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) && d < 600.0 {
                    // approaching? (velocity toward me, or charging me)
                    let to_me = (pos - o.pos).norm();
                    let closing = o.vel.dot(to_me) > 0.5 || o.charge == Some(i as u32);
                    if closing || d < 120.0 {
                        threat_cav = threat_cav.min(d);
                    }
                }
                // light skirmishers cannot charge home on formed close-order foot -- they evade it
                // (Polybius 6.21-22 on the velites; charge_nerve.md) -- so a screen that has drifted
                // behind or beside a formed body harasses it with missiles (counted as unanswered
                // fire) but does not take it in flank or rear
                // (only asked of a body close enough to threaten a flank)
                let skirm_vs_formed = || -> bool {
                    let skirm_vs_formed = o.kind == Kind::Infantry && self.reg.unit_types[o.ut].skirmisher && self.els[i].cohesion > 0.5 && self.reg.formations[self.els[i].form].file_w < 2.0;
                    // (ha_flank) the same holds for horse archers riding round formed foot: they shoot
                    // into its flanks (unanswered fire) but do not charge home on it -- at Carrhae the
                    // square was shot at from all sides for hours and broke only when the mailed lancers
                    // charged (Plutarch, Crassus 25.4-27; Dio 40.22.2-3) -- unless they are charging it
                    let skirm_vs_formed = skirm_vs_formed
                        || (self.tun.ha_flank > 0.0
                            && self.els[i].kind == Kind::Infantry
                            && o.charge != Some(i as u32)
                            && self.els[i].cohesion > 0.5
                            && self.reg.formations[self.els[i].form].file_w < 2.0
                            && self.horse_archer_kind(j, false));
                    skirm_vs_formed
                };
                if d < FLANK_THREAT_M && !all_round && !skirm_vs_formed() {
                    let asp = aspect_obb(&me_obb, &oobb);
                    if asp != Aspect::Front {
                        // a flank is only threatened if the enemy is oriented on it and no friendly
                        // body stands between (a covered flank is the neighbour's front)
                        let mut facing_me = V2::from_bearing(o.facing).dot((pos - o.pos).norm()) > 0.3 || o.charge == Some(i as u32);
                        // ... and coming on: an enemy standing off our flank to throw or shoot is a
                        // missile threat (suppression / unanswered fire), not a flank attack; the
                        // flank is lost to a body that closes on it (Pharsalus: Pompeian cohorts in
                        // the intervals of Caesar's line threw pila but did not take it in flank)
                        // horsemen free of contact are not outflanked by foot they can outride
                        if self.ha_standoff_on(i) && matches!(self.els[i].kind, Kind::Cavalry) && self.reg.unit_types[self.els[i].ut].skirmisher && o.kind == Kind::Infantry && gap > 30.0 {
                            facing_me = false;
                        }
                        // (jav_horse) a javelin swarm free of contact has no flank to turn: its riders
                        // face as they please, and it outrides the horse or foot behind it
                        if self.tun.jav_horse > 0.0 && !self.els[i].melee_any && self.jav_horse_kind(i)
                            && self.reg.unit_types[o.ut].run < self.reg.unit_types[self.els[i].ut].run {
                            facing_me = false;
                        }
                        if self.tun.flank_closing > 0.0 && facing_me && o.charge != Some(i as u32) && gap > 10.0 {
                            // (relative motion: a mass pressing on past a standing enemy that faces
                            // its flank is closing on it all the same -- Cannae, Polybius 3.115)
                            facing_me = (o.vel - self.els[i].vel).dot((pos - o.pos).norm()) > 0.3;
                        }
                        // ... and free to make it: a body locked in combat with another of ours cannot
                        // wheel off its own foe onto our flank (Sabin, The Face of Roman Battle: once
                        // lines were locked, manoeuvre was over; du Picq: the decisive flank attack is
                        // made by troops not themselves engaged), and a body standing in an interval
                        // of our line, itself taken in flank or rear by our bodies, is between two
                        // fronts -- it threatens us no more than we threaten it (Pharsalus: Pompey's
                        // cohorts stood to receive the charge, BC 3.92, and the intervals of the
                        // triplex acies were not gaps in the line)
                        let ff = self.tun.flank_free as u32;
                        if facing_me && o.charge != Some(i as u32) && ff != 0 {
                            // (each test only as far as needed: they are pure, and any one suffices)
                            let fixed = || {
                                ff & 1 != 0
                                    && o.contacts.iter().any(|&(k, _)| {
                                        let f = &self.els[k as usize];
                                        k as usize != i && f.side == side && !f.state.fleeing()
                                    })
                            };
                            // (geometry, not the enemy's own perception: two bodies each reading the
                            // other as exposed would cancel and re-arm tick by tick)
                            let exposed = || {
                                ff & 2 != 0
                                    && !self.reg.formations[o.form].all_round
                                    && self.grid.query_any(o.pos, o.width.max(o.depth) * 0.5 + 60.0, |k| {
                                        let k = k as usize;
                                        let f = &snap[k];
                                        k != i && f.side == side && f.active && !f.fleeing && f.kind != Kind::Artillery && !self.obbs[k].surely_apart_obb(&oobb, 30.0) && self.obbs[k].gap(&oobb) < 30.0 && aspect_obb(&oobb, &self.obbs[k]) != Aspect::Front
                                    })
                            };
                            // flag 8: a body facing us head-on (within 45 deg of opposite to our own
                            // front) is a frontal foe standing off our corner -- a reserve behind its
                            // own line, the next cohort of the line we fight -- and its advance would
                            // meet our front, not our side; to take us in flank it must first wheel
                            // (aspect_of already calls a diagonal-front body frontal on contact)
                            let head_on = ff & 8 != 0 && V2::from_bearing(o.facing).dot(face) < -0.7;
                            // flag 16: a body with its own formed line between it and us is a reserve
                            // standing behind that line; it cannot reach our flank without passing
                            // through or round its own men (the mirror of our own covered rear; the
                            // Roman second and third lines, Polybius 6.21-23)
                            // (a reserve waits: a body shooting or fighting is part of the fighting
                            // line, whatever stands before it -- Agincourt's archers behind their
                            // own wedges)
                            let screened = || {
                                ff & 16 != 0
                                    && o.contacts.is_empty()
                                    && !matches!(o.act, Act::Firing | Act::Melee | Act::Lull)
                                    && near_buf.iter().any(|&k| {
                                        let k = k as usize;
                                        let f = &snap[k];
                                        k != j && f.side == o.side && f.active && !f.fleeing && f.kind == o.kind
                                            && !self.obbs[k].surely_apart_obb(&me_obb, gap * 0.7)
                                            && self.obbs[k].gap(&me_obb) < gap * 0.7
                                            && crate::geom::dist_point_segment(f.pos, pos, o.pos) < 0.5 * (f.width + o.width)
                                            // (in front of it, overlapping its frontage: a line before a
                                            // reserve, not the next body along the same line)
                                            && {
                                                let (of, d) = (V2::from_bearing(o.facing), f.pos - o.pos);
                                                d.dot(of) > 0.5 * (o.depth + f.depth) + 5.0 && d.dot(of.perp()).abs() < 0.5 * (o.width + f.width)
                                            }
                                    })
                            };
                            if crate::dbg_env("BSIM_DEBUG_EL").map(|n| n.split('|').any(|x| x == self.els[i].name)).unwrap_or(false) {
                                let (fixed, exposed, screened) = (fixed(), exposed(), screened());
                                if fixed || exposed || head_on || screened {
                                    eprintln!("   flank threat dropped on {} from {} fixed={} exposed={} head_on={} screened={} gap={:.0} t={:.0}", self.els[i].name, o.name, fixed, exposed, head_on, screened, gap, self.t);
                                    facing_me = false;
                                }
                            } else if head_on || fixed() || exposed() || screened() {
                                facing_me = false;
                            }
                        }
                        // a flank resting on an adjacent friendly body (a continuous line) is not in
                        // the air; for the rear, a friendly body between us and the threat covers it
                        let side_sign = (o.pos - pos).dot(me_obb.right).signum();
                        if facing_me && friends_k.is_none() {
                            // friends around: built once per body, not per threat (their gap to us is
                            // worked out where it is asked for)
                            friends_k = Some(
                                near_buf
                                    .iter()
                                    .filter(|&&k| {
                                        let f = &snap[k as usize];
                                        k as usize != i && f.side == side && f.active && !f.fleeing
                                    })
                                    .copied()
                                    .collect::<Vec<u32>>(),
                            );
                        }
                        let cover_gap = if self.tun.flank_interval > 0.0 { 30f32.max(self.els[i].width) } else { 30.0 };
                        let covered = facing_me
                            && friends_k.as_ref().unwrap().iter().any(|&k| {
                                let f = &self.els[k as usize];
                                if asp == Aspect::Flank {
                                    // anchored on an adjacent friend, or a friend stands between us and the threat on that side
                                    // (an interval no wider than our own front is part of the line: an
                                    // enemy that enters it is itself between two fronts -- the
                                    // cohort intervals of the triplex acies)
                                    (f.pos - pos).dot(me_obb.right).signum() == side_sign
                                        && ((!self.obbs[k as usize].surely_apart_obb(&me_obb, cover_gap) && self.obbs[k as usize].gap(&me_obb) < cover_gap)
                                            || (!self.obbs[k as usize].surely_apart_obb(&oobb, gap * 0.9) && self.obbs[k as usize].gap(&oobb) < gap * 0.9))
                                } else {
                                    !self.obbs[k as usize].surely_apart_obb(&oobb, gap * 0.7) && self.obbs[k as usize].gap(&oobb) < gap * 0.7 && (f.pos - pos).dot(o.pos - pos) > 0.0
                                }
                            });
                        if facing_me && !covered {
                            if crate::dbg_env("BSIM_DEBUG_EL").map(|n| n.split('|').any(|x| x == self.els[i].name)).unwrap_or(false) {
                                eprintln!("   flank threat on {} from {} asp={:?} gap={:.0} t={:.0} oface={:.0} opos=({:.0},{:.0}) omode={:?} oact={:?}", self.els[i].name, o.name, asp, gap, self.t, o.facing.to_degrees(), o.pos.x, o.pos.y, o.mode, o.act);
                            }
                            let k = self.threat_dir(i, j, asp);
                            if o.men > th_men[k] {
                                th_w[k] = o.width;
                                th_men[k] = o.men;
                            }
                            if !self.turned_covers(i, j, asp) {
                                // (met face on by cells turned to it: no threat)
                                // (line_threat_k) behind the body but before its army's front is the enemy
                                // line it was sent against, not a threat to its line of retreat (tuning.rs)
                                let ahead = self.tun.line_threat_k > 0.0 && (o.pos - pos).dot(self.sides[side as usize].retreat) < 0.0;
                                threat_flank = threat_flank.max(if asp == Aspect::Rear && !ahead { 2 } else { 1 });
                                // (flag 4: the weight of a threat that is not coming on fades with its
                                // distance -- a body standing 100 m off the flank is a danger to watch,
                                // one closing or at push of pike a danger now; du Picq, Battle Studies
                                // I.2: it is the threat of the blow, the enemy coming on, that unnerves)
                                let imm = if self.tun.flank_free as u32 & 4 != 0 && o.charge != Some(i as u32) && gap > 20.0 && (o.vel - self.els[i].vel).dot((pos - o.pos).norm()) <= 0.3 {
                                    (1.0 - 0.8 * (gap - 20.0) / 130.0).max(0.2)
                                } else {
                                    1.0
                                };
                                threat_men += imm * o.men * crate::combat::fighting_order(o.cohesion);
                                threat_by.push((j as u32, imm * o.men * crate::combat::fighting_order(o.cohesion)));
                            }
                        }
                    }
                }
                // fire target selection
                if rng_max > 0.0 && d <= rng_max {
                    let dir = (o.pos - pos).norm();
                    let in_arc = fire_all_round || dir.dot(face) >= arc_cos;
                    // (art_husband_k) guns under orders "not to engage with artillery" leave the
                    // enemy's batteries alone (Duncan II App. A pp. 452-453)
                    let in_arc = in_arc && !(no_cb && o.kind == Kind::Artillery);
                    if in_arc {
                        // prefer closest; threatening cavalry and close infantry get priority
                        let mut score = d + 1.5 * lat_excess;
                        if matches!(o.kind, Kind::Cavalry | Kind::Elephant | Kind::Chariot) && d < 300.0 {
                            score *= 0.6;
                        } else if let Some(p) = objective {
                            // (art_objective_k) the body most nearly between the guns and the objective
                            score += o.pos.dist(p);
                        }
                        if o.kind == Kind::Artillery && !is_art {
                            score *= 1.3;
                        }
                        // the (costly) line-of-fire test only for a candidate that would be chosen:
                        // same result as testing every candidate (the best clear one wins)
                        if flat {
                            cands.push((score, j as u32));
                        } else {
                            // (los_pick_k) kept, for the next-best choice when the best is out of sight
                            if self.tun.los_pick_k > 0.0 && full {
                                nf_cands.push((score, j as u32));
                            }
                            if best_target.map(|b| score < b.1).unwrap_or(true) {
                                best_target = Some((j as u32, score));
                            }
                        }
                    }
                }
            }
            // (los_pick_k) every candidate in score order (flat fire: all are in `cands`; otherwise in
            // `nf_cands`), for the line-of-sight test made below; `true` = flat (line of fire tested)
            let mut los_cands: Vec<(f32, u32, bool)> = Vec::new();
            if self.tun.los_pick_k > 0.0 && full {
                los_cands.extend(cands.iter().map(|c| (c.0, c.1, true)));
                los_cands.extend(nf_cands.iter().map(|c| (c.0, c.1, false)));
                // stable: equal scores keep encounter order, as the choice above
                los_cands.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            // flat-trajectory fire: the best-scored candidate with a clear line, testing the (costly)
            // line of fire in score order only until one passes -- same choice as testing them all
            if !cands.is_empty() {
                // stable: equal scores keep encounter order, as the one-pass search did
                cands.sort_by(|a, b| a.0.total_cmp(&b.0));
                best_target = if self.tun.traj_k > 0.0 {
                    // (traj_k) the line of fire of the weapon that would be used at that range
                    cands
                        .iter()
                        .find(|c| {
                            let r = self.obbs[i].gap(&self.obbs[c.1 as usize]).max(1.0);
                            match self.fire_arc(i, r) {
                                None => true,
                                Some(h) => self.fire_clear_rays(i, c.1 as usize, &near_buf, h, mask_mis_only) >= 0.2,
                            }
                        })
                        .map(|c| (c.1, c.0))
                } else {
                    cands.iter().find(|c| self.fire_clear(i, c.1 as usize, &near_buf) >= 0.2).map(|c| (c.1, c.0))
                };
                cands.clear();
            }
            // LOS on chosen target (only on full ticks)
            // front_enemy keeps the true gap distance as its value
            let front = front.map(|(j, _)| (j, me_obb.gap(&self.obbs[j as usize]).max(0.0)));
            if let Some(nm) = crate::dbg_env("BSIM_DEBUG_EL") {
                if nm.split('|').any(|x| x == self.els[i].name) && full {
                    let cs: Vec<String> = contacts.iter().map(|&(j, a)| format!("{}:{}", self.els[j as usize].name, a)).collect();
                    let fe = front.map(|(j, d)| format!("{}@{:.0}", self.els[j as usize].name, d)).unwrap_or("-".into());
                    let ch = self.els[i].charge.map(|j| self.els[j as usize].name.clone()).unwrap_or("-".into());
                    let g = self.els[i].goal;
                    eprintln!("dbg t={:.0} {} turned={:?}/{:.2} thw={:?} threat_flank={} contacts={:?} front={} charge={} goal=({:.0},{:.0}) act={:?} face={:.0} pos=({:.0},{:.0}) w={:.0} d={:.0} men={:.0} mode={:?}", self.t, nm, self.els[i].turned, self.els[i].turned_rear, self.els[i].threat_w, threat_flank, cs, fe, ch, g.x, g.y, self.els[i].act, self.els[i].facing.to_degrees(), self.els[i].pos.x, self.els[i].pos.y, self.els[i].width, self.els[i].depth, self.els[i].men, self.els[i].mode);
                }
            }
            // (engage_k) in clash with any of them, or only standing off
            let clash_any = if self.tun.engage_k > 0.0 { contacts.iter().any(|c| !self.standoff_pair(i, c.0 as usize)) } else { !contacts.is_empty() };
            let e = &mut self.els[i];
            e.contacts = contacts;
            e.clash_any = clash_any;
            if surprised {
                e.surprise_left = self.tun.surprise_s;
            }
            // a threat seen on one side stays something to face for a while (60 s half-life), so a
            // body taken at a corner does not unwind the cells turned to one face because the
            // enemy now reads as being on the other
            let keep = if full { (-(self.dt * every as f32) / 87.0).dexp() } else { 1.0 };
            for k in 0..3 {
                let v = (e.threat_w[k] * keep).max(th_w[k]);
                e.threat_w[k] = if v < 1.0 { 0.0 } else { v };
            }
            if full {
                e.nearest_enemy = nearest;
                e.front_enemy = front;
                e.threat_cav = threat_cav;
                e.threat_flank = threat_flank;
                e.threat_men = threat_men;
                e.threat_by = threat_by;
                e.target = best_target.map(|b| b.0);
            }
            e.melee_any = !e.contacts.is_empty();
            if full {
                if let Some(t) = self.els[i].target {
                    let mut pick = (self.los_between(i, t as usize) >= 0.15).then_some(t);
                    // A foot archer can see farther than the order to open fire, and farther
                    // sideways than any file can shoot. Prefer a shot, keeping the first visible
                    // target to face if none bears. Leave close threats to bows_barred.
                    let archers = los_cands.len() > 1 && self.foot_archer(i);
                    let bears = |world: &Self, c: u32| {
                        if !archers {
                            return true;
                        }
                        let j = c as usize;
                        let r = me_obb.gap(&world.obbs[j]).max(1.0);
                        world.fire_frontage(&me_obb, &world.obbs[j], r) > 0.0 && !world.holds_fire(i, j, r, false)
                    };
                    if self.tun.los_pick_k > 0.0 && pick.is_none_or(|c| !bears(self, c)) {
                        // Earlier candidates already failed the flat line-of-fire test.
                        let from = los_cands.iter().position(|c| c.1 == t).map(|p| p + 1).unwrap_or(0);
                        for &(_, c, fl) in &los_cands[from..] {
                            let usable = bears(self, c);
                            if !usable && pick.is_some() {
                                continue;
                            }
                            if fl {
                                let r = self.obbs[i].gap(&self.obbs[c as usize]).max(1.0);
                                let ok = if self.tun.traj_k > 0.0 {
                                    match self.fire_arc(i, r) {
                                        None => true,
                                        Some(h) => self.fire_clear_rays(i, c as usize, &near_buf, h, mask_mis_only) >= 0.2,
                                    }
                                } else {
                                    self.fire_clear(i, c as usize, &near_buf) >= 0.2
                                };
                                if !ok {
                                    continue;
                                }
                            }
                            if self.los_between(i, c as usize) >= 0.15 {
                                pick = Some(c);
                                if usable {
                                    break;
                                }
                            }
                        }
                    }
                    self.els[i].target = pick;
                }
            }
        }
        // can_reply: does the element have any weapon able to reach its nearest enemy?
        for i in 0..n {
            let e = &self.els[i];
            if !e.active() {
                continue;
            }
            let r = self.max_range(i);
            let reply = match e.nearest_enemy {
                Some((_, d)) => r >= d || e.melee_any,
                None => true,
            };
            self.els[i].can_reply = reply;
        }
    }

    /// Element decisions for this tick.
    pub fn decide(&mut self) {
        let n = self.els.len();
        if self.tun.cof_k > 0.0 && self.tick % self.tun.perceive_every.max(1) as u64 == 0 {
            self.command_fronts();
        }
        for i in 0..n {
            if !self.els[i].active() {
                continue;
            }
            let mut rng = self.rng(i as u64, 0xDEC1);
            let st = self.els[i].state;
            let kind = self.els[i].kind;
            let ut = self.els[i].ut;
            let udef_skirm = self.reg.unit_types[ut].skirmisher;
            // timers
            let dt = self.dt;
            {
                let e = &mut self.els[i];
                e.flank_step = false;
                e.mill_left = (e.mill_left - dt).max(0.0);
                e.lull_left = (e.lull_left - dt).max(0.0);
                e.evade_left = (e.evade_left - dt).max(0.0);
                if e.evade_left <= 0.0 && e.mode == Mode::Hold {
                    if let Some(h) = e.x_home.take() {
                        e.goal = h;
                    }
                }
                e.breach_left = (e.breach_left - dt).max(0.0);
                e.flank_hit_left = (e.flank_hit_left - dt).max(0.0);
                e.charge_bonus = (e.charge_bonus - dt / 60.0).max(0.0);
            }
            self.update_second_front(i, dt);
            if st.fleeing() {
                // (eleph_open_k) a broken elephant is a bolting beast, not a crowd of men making for
                // the rear: it runs from what hurts it onto open ground (eleph_open_bearing)
                if self.tun.eleph_open_k > 0.0 && kind == Kind::Elephant && self.els[i].act != Act::Rampage && !self.els[i].feigning {
                    let pos = self.els[i].pos;
                    let away = match self.els[i].nearest_enemy {
                        Some((j, _)) if (pos - self.els[j as usize].pos).len() > 1.0 => (pos - self.els[j as usize].pos).bearing(),
                        _ => V2::from_bearing(self.els[i].facing + std::f32::consts::PI).bearing(),
                    };
                    let b = self.eleph_open_bearing(i, away).unwrap_or(away);
                    let e = &mut self.els[i];
                    e.act = Act::Rampage;
                    e.rampage_dir = V2::from_bearing(b);
                }
                let e = &mut self.els[i];
                e.charge = None;
                if e.feigning {
                    continue;
                }
                e.act = if e.act == Act::Rampage { Act::Rampage } else { Act::Fleeing };
                continue;
            }
            if st == MState::Rallying {
                self.els[i].act = Act::Idle;
                self.els[i].charge = None;
                continue;
            }
            // elephants rampage when maddened (wounded, routing nearby, low morale)
            if kind == Kind::Elephant {
                let e = &self.els[i];
                let mad = (e.morale < 0.35) as i32 as f32 * 0.08 + e.loss_rate * 2.0 + e.fear_tick * 0.002;
                // (eleph_crew_k) the beasts go out of hand when their riders are down: the body runs
                // amok once most of its beasts have lost theirs (men are riders: men/men0 left). The
                // fright the beasts take (the trumpets at Zama, Polybius 15.12.1-2; low heart) still
                // sets them off; their wounds now come through the riders' loss, not the loss rate
                let amok = if self.tun.eleph_crew_k > 0.0 {
                    let fright = (e.morale < 0.35) as i32 as f32 * 0.08 + e.fear_tick * 0.002;
                    e.men < 0.5 * e.men0 || rng.chance(fright * dt / 60.0 * 6.0)
                } else {
                    rng.chance(mad * dt / 60.0 * 6.0)
                };
                if e.act != Act::Rampage && amok {
                    let mut ang = rng.range(-3.14, 3.14);
                    // (rampage_away) the beasts turn from what hurts them: away from the nearest
                    // enemy, and so back through their own ranks (Arrian 5.17; Polybius 15.12)
                    if self.tun.rampage_away > 0.0 {
                        if let Some((j, _)) = self.els[i].nearest_enemy {
                            let away = self.els[i].pos - self.els[j as usize].pos;
                            if away.len() > 1.0 {
                                ang = away.bearing() + rng.range(-1.05, 1.05);
                                // (eleph_open_k) ... and where the ground before them is open
                                if self.tun.eleph_open_k > 0.0 {
                                    if let Some(b) = self.eleph_open_bearing(i, away.bearing()) {
                                        ang = b;
                                    }
                                }
                            }
                        }
                    }
                    let ee = &mut self.els[i];
                    ee.act = Act::Rampage;
                    ee.rampage_dir = V2::from_bearing(ang);
                    ee.state = MState::Routing;
                    ee.rout_t = self.t;
                    let name = ee.name.clone();
                    self.event("rampage", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name}: elephants run amok"));
                    continue;
                }
            }
            // (ha_disengage) horse archers touched by foot only ride out of reach
            if self.els[i].melee_any && self.tun.ha_disengage > 0.0 && self.tun.ha_evade > 0.0 && !self.els[i].state.fleeing() && self.horse_archer_kind(i, false) {
                let foot_only = self.els[i].contacts.iter().all(|c| self.els[c.0 as usize].kind == Kind::Infantry);
                if foot_only {
                    if let Some(goal) = self.ha_evade_goal(i) {
                        let e = &mut self.els[i];
                        if e.act != Act::Evading {
                            e.cohesion = (e.cohesion - 0.05).max(0.0);
                        }
                        e.evade_left = e.evade_left.max(2.0 * self.dt);
                        e.goal = goal;
                        e.act = Act::Evading;
                        e.charge = None;
                        continue;
                    }
                }
            }
            // (jav_horse) javelin horse touched by formed foot or close-order horse rides off: it is
            // faster and has no ranks to keep, and does not stand to fight (Polybius 3.116.5)
            if self.els[i].melee_any && self.tun.jav_horse > 0.0 && self.jav_horse_kind(i) && !self.els[i].contacts.is_empty()
                && self.els[i].contacts.iter().all(|c| self.jav_formed(c.0 as usize))
            {
                let pos = self.els[i].pos;
                let mut away = V2::ZERO;
                for c in &self.els[i].contacts {
                    away = away + (pos - self.els[c.0 as usize].pos).norm();
                }
                let goal = self.ha_evade_goal(i).unwrap_or_else(|| {
                    let a = if away.len() > 1e-6 { away.norm() } else { V2::from_bearing(self.els[i].facing + std::f32::consts::PI) };
                    pos + a * 200.0
                });
                let e = &mut self.els[i];
                if e.act != Act::Evading {
                    e.cohesion = (e.cohesion - 0.05).max(0.0);
                }
                e.evade_left = e.evade_left.max(30.0);
                e.goal = goal;
                e.act = Act::Evading;
                e.charge = None;
                continue;
            }
            // (skirm_retire_k) loose missile foot falls back before formed foot coming on, through
            // the intervals of its own line or round its flank, and re-forms behind it, even out of a
            // skirmish melee (Polybius 3.113-114, 15.9.9; Livy 22.47, 30.33)
            let ordered_back = self.tun.skirm_retire_k > 0.0 && kind == Kind::Infantry
                && matches!(self.els[i].mode, Mode::Withdraw | Mode::Leave | Mode::Feint);
            // An order can redirect a screen already breaking off a skirmish. It must
            // keep moving until clear, unless formed foot or a mounted enemy catches it.
            let e = &self.els[i];
            let breaking_off = ordered_back && e.skirm_back.is_some() && matches!(e.act, Act::Evading | Act::Moving)
                && e.melee_any && e.contacts.iter().all(|c| {
                    let o = &self.els[c.0 as usize];
                    o.kind == Kind::Infantry && self.reg.formations[o.form].file_w >= 2.0
                });
            if ordered_back {
                // The order supplies the route and pace. Keep the retirement marked only
                // through continuous light-foot contact, then release it.
                let e = &mut self.els[i];
                if e.skirm_back.is_some() {
                    e.skirm_back = breaking_off.then_some(e.goal);
                    e.skirm_gate = None;
                    e.evade_left = 0.0;
                }
            } else if self.tun.skirm_retire_k > 0.0 {
                let horse = self.els[i].contacts.iter().any(|c| !matches!(self.els[c.0 as usize].kind, Kind::Infantry));
                let (fin, gate, act, pos) = (self.els[i].skirm_back, self.els[i].skirm_gate, self.els[i].act, self.els[i].pos);
                if let Some(fin) = fin {
                    // the gate is passed once reached or once the body stands beyond it
                    let at_gate = gate.map_or(false, |g| {
                        let d = (fin - g).norm();
                        let r = pos - g;
                        r.len() < 4.0 || r.dot(d) > 2.0 && r.dot(d.perp()).abs() < 4.0
                    });
                    if !horse && !matches!(act, Act::Evading | Act::Moving) && !at_gate && self.skirm_foe_near(i, 300.0) && self.skirm_retire_goal(i).is_none() {
                        // re-formed behind its line: it stays there while formed foot is near, and
                        // does not march back out through its own ranks (Polybius 15.9.9)
                        let e = &mut self.els[i];
                        e.goal = fin;
                        e.act = Act::Idle;
                        e.charge = None;
                        continue;
                    } else if horse || (act != Act::Evading && !at_gate) || (act != Act::Evading && self.skirm_retire_goal(i).is_some()) {
                        let e = &mut self.els[i];
                        e.skirm_back = None;
                        e.skirm_gate = None;
                    } else {
                        let flank = if self.tun.skirm_advance_k > 0.0 { self.evade_flank(i, fin) } else { None };
                        let e = &mut self.els[i];
                        if at_gate {
                            e.skirm_gate = None;
                        } else if let Some((side, landing)) = flank {
                            e.skirm_gate = Some(side);
                            e.skirm_back = Some(landing);
                        }
                        e.goal = e.skirm_gate.unwrap_or(fin);
                        e.evade_left = e.evade_left.max(2.0 * self.dt);
                        e.act = Act::Evading;
                        e.charge = None;
                        continue;
                    }
                }
                if let Some((gate, fin)) = self.skirm_retire_goal(i) {
                    let e = &mut self.els[i];
                    if e.act != Act::Evading && e.melee_any {
                        // breaking off a fight costs order (as ha_disengage)
                        e.cohesion = (e.cohesion - 0.05).max(0.0);
                    }
                    e.skirm_back = Some(fin);
                    e.skirm_gate = gate;
                    e.evade_left = e.evade_left.max(2.0 * self.dt);
                    e.goal = gate.unwrap_or(fin);
                    e.act = Act::Evading;
                    e.charge = None;
                    continue;
                }
            }
            // (remnant_k) held only by fugitives, a body ordered off goes
            let remnant_free = self.tun.remnant_k > 0.0
                && self.els[i].melee_any
                && matches!(self.els[i].mode, Mode::Withdraw | Mode::Move | Mode::Leave)
                && self.els[i].contacts.iter().all(|c| self.els[c.0 as usize].state.fleeing());
            if self.els[i].melee_any && !remnant_free && !breaking_off {
                // in contact: fight (melee.rs). Charging continues into melee.
                let e = &mut self.els[i];
                if self.tun.engage_k > 0.0 {
                    // (engage_k) standing off every enemy it touches: a lull of its own fights
                    e.act = if e.clash_any { Act::Melee } else { Act::Lull };
                } else if e.lull_left <= 0.0 {
                    e.act = Act::Melee;
                }
                // squares and phalanxes don't chase; pursuit handled after rout
                continue;
            }
            // formation reaction: auto-square against cavalry
            let doctrine_sq = self.cmds[self.els[i].cmd].doctrine.auto_square.unwrap_or(false);
            if kind == Kind::Infantry && doctrine_sq {
                if let Some(sq) = self.reg.formation("square") {
                    let allowed = self.reg.unit_formations[ut].contains(&sq);
                    let e = &mut self.els[i];
                    if allowed && e.threat_cav < 400.0 && e.form != sq && e.form_target != sq && !st.fleeing() {
                        e.form_target = sq;
                        e.form_left = -1.0;
                        e.cav_clear_s = 0.0;
                    } else if e.form == sq && e.base_form != sq {
                        if e.threat_cav > 700.0 {
                            e.cav_clear_s += dt;
                            if e.cav_clear_s > 90.0 && e.form_target == sq {
                                e.form_target = e.base_form;
                                e.form_left = -1.0;
                            }
                        } else {
                            e.cav_clear_s = 0.0;
                        }
                    }
                }
            }
            // (ha_evade) horse archers ride clear of formed foot before it can reach them, whatever their
            // orders: Crassus' light troops and legionaries could not come to grips, "the Parthians
            // shot as they fled" (Plutarch, Crassus 24.4-6); foot that charges a swarm finds nothing
            if self.tun.ha_evade > 0.0 && self.horse_archer_kind(i, false) {
                if let Some(goal) = self.ha_evade_goal(i) {
                    let face = self.els[i].target.map(|t| (self.els[t as usize].pos - self.els[i].pos).bearing());
                    let e = &mut self.els[i];
                    e.evade_left = e.evade_left.max(2.0 * self.dt);
                    e.goal = goal;
                    e.act = Act::Evading;
                    e.charge = None;
                    if let Some(b) = face {
                        e.goal_facing = b;
                    }
                    continue;
                }
            }
            // skirmisher evasion of close-order troops & cavalry
            let assault = self.els[i].ordered_assault && self.els[i].mode == Mode::Attack;
            if !assault && (udef_skirm || self.els[i].style == AttackStyle::Skirmish) {
                // (ha_band) horse archers answer horse and chariots through ha_evade_goal above
                let band_ha = self.tun.ha_band > 0.0 && self.tun.ha_evade > 0.0 && self.horse_archer_kind(i, false);
                if let Some((j, d)) = self.els[i].nearest_enemy.filter(|&(j, _)| !(band_ha && matches!(self.els[j as usize].kind, Kind::Cavalry | Kind::Chariot))) {
                    let o = &self.els[j as usize];
                    let heavy = matches!(o.kind, Kind::Cavalry | Kind::Elephant | Kind::Chariot) || !self.reg.unit_types[o.ut].skirmisher;
                    let mut evade_d = if matches!(o.kind, Kind::Cavalry | Kind::Chariot) { 200.0 } else { 70.0 };
                    // (jav_horse) javelin horse rides in to throw: it flees a formed body only when that
                    // comes on at it within twice its throwing range, and outruns it (Polybius 3.116.5)
                    if self.tun.jav_horse > 0.0 && self.jav_horse_kind(i) && self.jav_formed(j as usize) {
                        let me = &self.els[i];
                        let charging_me = o.charge == Some(i as u32) || (o.act == Act::Charging && o.vel.dot(me.pos - o.pos) > 0.0);
                        let closing = o.vel.dot((me.pos - o.pos).norm()) > 1.0;
                        let reach = 2.0 * self.max_range(i).max(25.0);
                        evade_d = if charging_me || closing { reach } else { 0.5 * reach.min(40.0) };
                    }
                    let td = self.terrain.def_at(self.els[i].pos);
                    let walled = self.tun.x_evade > 0.0 && (self.terrain.fortified_at(self.els[i].pos) > 0.05 || td.horse >= 4.0 && matches!(o.kind, Kind::Cavalry | Kind::Chariot));
                    // (cv_evade_k) a mounted skirmisher outruns only slower horse; from horse as
                    // fast as itself there is no escape by speed, and it stands and fights
                    let cant_outrun = self.tun.cv_evade_k > 0.0 && kind == Kind::Cavalry && matches!(o.kind, Kind::Cavalry | Kind::Chariot)
                        && !(self.reg.unit_types[ut].run > self.reg.unit_types[o.ut].run && self.els[i].blown < 0.8);
                    // A screen already ordered back from foot keeps its ordered destination.
                    let retiring = ordered_back && o.kind == Kind::Infantry && self.missile_screen(i);
                    if heavy && d < evade_d && !o.state.fleeing() && !walled && !cant_outrun && !retiring {
                        let away = (self.els[i].pos - o.pos).norm();
                        let x2 = self.tun.x_evade >= 2.0;
                        // (jav_horse) the swarm rides off clear of all the enemy and of the field's
                        // edge (ha_evade_goal), and comes again after a short ride
                        let jav = self.tun.jav_horse > 0.0 && self.jav_horse_kind(i);
                        let jgoal = if jav && self.els[i].evade_left <= 0.0 { self.ha_evade_goal(i) } else { None };
                        let e = &mut self.els[i];
                        if e.evade_left <= 0.0 {
                            if x2 && e.mode == Mode::Hold && e.x_home.is_none() {
                                e.x_home = Some(e.goal);
                            }
                            e.evade_left = if jav { 25.0 } else { 60.0 };
                            e.goal = jgoal.unwrap_or(e.pos + away * 180.0);
                            e.act = Act::Evading;
                        }
                    }
                }
            }
            if self.els[i].evade_left > 0.0 {
                continue;
            }
            if self.els[i].mill_left > 0.0 {
                self.els[i].act = Act::Milling;
                continue;
            }
            // (army_pursuit_k) the enemy army has broken: horse and light foot go after its fugitives
            if self.tun.army_pursuit_k > 0.0 && self.sides[self.els[i].side as usize].pursuing && self.els[i].act != Act::Pursuing && self.env.light > 0.0 {
                let e = &self.els[i];
                let light_foot = kind == Kind::Infantry && self.reg.unit_types[e.ut].skirmisher;
                let never = matches!(self.cmds[e.cmd].doctrine.pursuit, Some(crate::scenario::PursuitPolicy::Never));
                let held = e.contacts.iter().any(|c| !self.els[c.0 as usize].state.fleeing());
                let busy = e.charge.map(|c| !self.els[c as usize].state.fleeing()).unwrap_or(false);
                let gated = self.tun.pursuit_gate_k > 0.0 && self.pursuit_halted(i);
                // (recall_k) not again from a pursuit run out to its limit while the battle goes on
                let gated = gated || (self.tun.recall_k > 0.0 && e.pursue_spent && self.foe_fighting(e.side));
                // (no_pursue_k) nor a body whose order says in so many words not to pursue
                let never = never || self.told_not_to_pursue(i);
                if (matches!(kind, Kind::Cavalry | Kind::Chariot) || light_foot) && !never && !held && !busy && !gated && !e.state.fleeing() && e.state != MState::Wavering {
                    // the nearest fugitive of a broken army within sight (fog and light)
                    let (pos, side) = (e.pos, e.side);
                    let vis = self.env.vis_range(self.terrain.elev_at(pos));
                    let mut best: Option<(u32, f32)> = None;
                    for (k, o) in self.els.iter().enumerate() {
                        // (refuge_safe_k) not into the beaten army's camp (Xen. Hell. 6.4.14)
                        if o.side != side && o.active() && o.state.fleeing() && !o.feigning && self.sides[o.side as usize].broken && !(self.tun.refuge_safe_k > 0.0 && self.in_own_refuge(k)) {
                            let d = o.pos.dist(pos);
                            if d < vis && best.map(|b| d < b.1).unwrap_or(true) && !self.shuns_quarry(i, k) {
                                best = Some((k as u32, d));
                            }
                        }
                    }
                    if let Some((j, _)) = best.filter(|&(j, _)| !self.pursuit_step_blocked(i, j as usize, true)) {
                        {
                            let e = &mut self.els[i];
                            e.act = Act::Pursuing;
                            e.target = Some(j);
                            e.charge = Some(j);
                            e.pursue_origin = e.pos;
                            e.pursue_ok = true;
                            e.army_pursuit = true;
                            continue;
                        }
                    }
                }
            }
            // pursuit temptation (disobedience) when routers / feigners are near
            if let Some((j, d)) = self.els[i].nearest_enemy {
                let o = &self.els[j as usize];
                if o.state.fleeing() && d < LOCAL_PURSUIT_M && self.els[i].act != Act::Pursuing
                    && !matches!(kind, Kind::Artillery | Kind::Engine) && !self.pursuit_start_blocked(i, j as usize)
                {
                    let disc = self.els[i].discipline;
                    let aggr = self.cmds[self.els[i].cmd].leader.as_ref().map(|l| l.spec.aggression).unwrap_or(0.5);
                    // obedience of the commander to the order he was given (scenario leader spec)
                    let obey = self.cmds[self.els[i].cmd].leader.as_ref().filter(|l| l.alive).map(|l| l.spec.obedience).unwrap_or(0.5);
                    let exp = self.els[i].experience;
                    let pursue_ok = self.els[i].pursue_ok;
                    let cav = matches!(kind, Kind::Cavalry | Kind::Chariot);
                    let form_sticky = self.reg.formations[self.els[i].form].all_round;
                    let policy = self.cmds[self.els[i].cmd].doctrine.pursuit;
                    let free = matches!(policy, Some(crate::scenario::PursuitPolicy::Free));
                    // (no_pursue_k) an order that says in so many words not to pursue ("pursue": false)
                    // binds as the 'never' doctrine does: only the men's temptation against their
                    // leader's obedience takes them after the routed (Hdt. 6.113: the victorious wings
                    // "suffered the routed to fly"; Gesta Henrici Quinti 13: the English stood and took
                    // prisoners). Without it a 'limited' army doctrine overrode the explicit order.
                    let told = self.told_not_to_pursue(i);
                    let free = free && !told;
                    let never = matches!(policy, Some(crate::scenario::PursuitPolicy::Never)) || told;
                    // a limited pursuit is a follow-up to secure one's own victory: a body ordered to hold
                    // its ground follows up only a foe it was itself fighting, not routers passing by
                    // while the enemy's main body is still to come (Agincourt: the English line stood
                    // as the French horse fled; conduct/agincourt.md)
                    let my_foe = self.els[i].contacts.iter().any(|c| c.0 == j) || self.els[i].melee_any;
                    // (move_follow_k) nor does a body marching where it was sent (a move order: to
                    // re-form, change front, take post), which is not its follow-up of a beaten foe
                    let holding = self.els[i].mode == Mode::Hold || (self.tun.move_follow_k > 0.0 && self.els[i].mode == Mode::Move);
                    // the move is its command's order, not a relieving line under an attack order
                    // stepping up to the interval in Move mode (command.rs relief), which keeps the
                    // follow-up of the beaten foe in front of it (circ_leuctra_report.md 11.3)
                    let holding = holding && !(self.els[i].mode == Mode::Move && self.cmds[self.els[i].cmd].order.as_ref().map_or(true, |o| o.spec.kind != crate::scenario::OrderKind::Move));
                    let ordered = pursue_ok || free || (!told && matches!(policy, Some(crate::scenario::PursuitPolicy::Limited)) && (!holding || my_foe));
                    // veterans keep their ranks (Caesar's cohorts; Cromwell's horse rallied where Rupert's
                    // pursued) and levies break them (the fyrd at Hastings). PROVISIONAL weights: the
                    // sources give the direction, not the size (rates_audit.md).
                    let temptation = (1.0 - disc) * (1.0 - 0.6 * exp) * (0.35 + 0.65 * aggr) * if cav { 1.8 } else { 1.0 } * if o.feigning { 1.6 } else { 1.0 };
                    let p_min = if ordered { 0.9 } else if never { (temptation * 0.4 * (1.0 - obey)).min(0.6) } else { temptation.min(0.95) };
                    if !form_sticky && rng.chance(1.0 - (1.0 - p_min).dpowf(dt / 60.0 * 4.0)) {
                        let e = &mut self.els[i];
                        e.act = Act::Pursuing;
                        e.target = Some(j);
                        e.charge = Some(j);
                        e.pursue_origin = e.pos;
                        if ordered && !free {
                            e.pursue_ok = true;
                        }
                        let name = e.name.clone();
                        self.event(
                            "pursuit",
                            self.els[i].side as i32,
                            self.els[i].cmd as i32,
                            i as i32,
                            if ordered { format!("{name} pursues") } else { format!("{name} breaks ranks to pursue!") },
                        );
                        continue;
                    }
                }
            }
            if self.els[i].act == Act::Pursuing {
                // stop when target gone, too far, or exhausted
                let e = &self.els[i];
                let keep = e.charge.map(|t| {
                    let o = &self.els[t as usize];
                    // (refuge_safe_k) a pursuit ends where the fugitives reach their camp: the
                    // victors do not go in after them unless sent (Xen. Hell. 6.4.14; Caesar BC 3.95,
                    // the Pompeian camp taken only when Caesar urged his men on)
                    o.active() && o.state.fleeing() && !self.shuns_quarry(i, t as usize)
                        && !(self.tun.refuge_safe_k > 0.0 && self.in_own_refuge(t as usize))
                }).unwrap_or(false);
                let far = e.pos.dist(e.pursue_origin) > self.pursuit_limit(i) || (e.army_pursuit && self.env.light <= 0.0);
                // pursuers check before a fresh, formed enemy line (they will not run onto bayonets in disorder)
                let fresh_ahead = self.fresh_line_at(i, self.obb_of(i));
                // (pursuit_gate_k) its quarry gone (rallied, surrendered, off the field), a pursuer
                // goes on after the next fugitive at hand as one pursuit, its distance counted from
                // where the pursuit set out, instead of halting and setting out afresh
                let next = e.nearest_enemy.filter(|&(j, _)| !self.shuns_quarry(i, j as usize));
                let mut keep = keep;
                if !keep && self.tun.pursuit_gate_k > 0.0 {
                    if let Some((j, d)) = next {
                        let o = &self.els[j as usize];
                        if d < LOCAL_PURSUIT_M && o.active() && o.state.fleeing() && !o.feigning && !(self.tun.refuge_safe_k > 0.0 && self.in_own_refuge(j as usize)) {
                            keep = true;
                        }
                    }
                }
                let e = &self.els[i];
                if !keep || far || fresh_ahead || e.fatigue > 0.85 || e.blown > 0.95 {
                    if crate::dbg_env("BSIM_DEBUG_RECALL").is_some() && matches!(kind, Kind::Cavalry | Kind::Chariot) {
                        eprintln!("pursuit end t={:.0} {} keep={} far={} fresh={} fat={:.2} blown={:.2} ran={:.0} wing={} [ok={} army={} order_pursue={:?} quarry={:?}]", self.t, e.name, keep, far, fresh_ahead, e.fatigue, e.blown, e.pos.dist(e.pursue_origin), self.wing_pursuit(i), e.pursue_ok, e.army_pursuit, self.cmds[e.cmd].order.as_ref().map(|o| o.spec.pursue), e.charge.map(|t| (self.els[t as usize].name.clone(), self.els[t as usize].state, self.cmd_beaten_frac(self.els[t as usize].cmd))));
                    }
                    let e = &mut self.els[i];
                    e.army_pursuit = false;
                    // (pursuit_anchor_k) run out to its limit: it goes back and re-forms first
                    if far {
                        e.pursue_spent = true;
                    }
                    e.act = Act::Idle;
                    e.charge = None;
                    // pursuers re-form (disobedient ones are scattered and take longer) and return to
                    // their command's standing order
                    if !e.pursue_ok {
                        e.cohesion = (e.cohesion - 0.15).max(0.0);
                    }
                    self.rejoin_after_pursuit(i, fresh_ahead);
                } else {
                    // retarget nearest router
                    if let Some((j, _)) = next {
                        if self.els[j as usize].state.fleeing() {
                            self.els[i].charge = Some(j);
                        }
                    }
                    continue;
                }
            }
            // feint: after running the distance, turn on pursuers
            if self.els[i].mode == Mode::Feint {
                let shoot = self.tun.feint_shoot > 0.0 && self.horse_archer_kind(i, true);
                let e = &mut self.els[i];
                e.feigning = true;
                if e.pos.dist(e.goal) < 20.0 {
                    e.feigning = false;
                    e.mode = Mode::Attack;
                    e.style = if shoot { AttackStyle::Skirmish } else { AttackStyle::Shock };
                    e.engage_r = 500.0;
                    e.goal = e.pos;
                    let name = e.name.clone();
                    let how = if shoot { "shoots down" } else { "charges" };
                    self.event("feint_turn", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name} turns about and {how} its pursuers"));
                }
                self.els[i].act = Act::Moving;
                continue;
            }
            // volleys-then-retire (Cowpens militia, Hastings?)
            if let Some(n) = self.els[i].volleys_then_retire {
                // (nobay_k >= 2) the order meant to be gone before the bayonets came: reached by them
                // with volleys still unfired, the body retires as ordered instead of standing to them
                // (Morgan: 'a Fire by Regiments retreating agreable to their Orders'; Mackenzie: they
                // 'gave way on all quarters, and were pursued to their continentals'; Tuning::nobay_k)
                // (it is free to go once it has stepped back out of the points: combat.rs pedem_referre)
                let reached = self.tun.nobay_k >= 2.0 && self.els[i].pedem.map(|w| self.nobay_held(i, w as usize, Aspect::Front) > 0.0).unwrap_or(false);
                if self.els[i].volleys >= n || reached {
                    let e = &mut self.els[i];
                    e.volleys_then_retire = None;
                    e.mode = Mode::Withdraw;
                    if let Some(r) = e.retire_to {
                        e.goal = r;
                    }
                    let name = e.name.clone();
                    let how = if reached && e.volleys < n { "gives way before the bayonets and retires as ordered" } else { "fires its volleys and retires as ordered" };
                    self.event("retire", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name} {how}"));
                    continue;
                }
            }
            // (pedem_k) a body that has given ground before a pike hedge keeps at the points' length
            // while the hedge stands before it, facing it: it does not walk back into the points,
            // and closes again only when the hedge comes apart (combat.rs pedem_referre)
            if self.pedem_hold(i) {
                continue;
            }
            // ---- mode behaviour
            let mode = self.els[i].mode;
            match mode {
                Mode::Attack => self.decide_attack(i, &mut rng),
                Mode::Hold | Mode::Bombard | Mode::Rally => {
                    let e = &self.els[i];
                    let to_station = self.tun.hold_march_k > 0.0 && !e.closing && !e.melee_any
                        && (!e.via.is_empty() || e.pos.dist(e.goal) > 3.0);
                    // A formed company rejoining its Hold station after a pursuit
                    // can see a target far beyond its ordered volley range. Do not
                    // pin it there in Firing when discipline forbids a shot (Cowpens).
                    let hold_fire = to_station && mode == Mode::Hold && kind == Kind::Infantry && !udef_skirm
                        && self.cmds[e.cmd].order.as_ref().is_some_and(|o| {
                            // set_order replaces the command's record before distribution.
                            // Until then a local Hold still owns its assigned station.
                            if o.distributed { o.spec.kind == crate::scenario::OrderKind::Hold } else { e.goal == e.slot }
                        })
                        && e.target.is_some_and(|j| {
                            let r = e.obb().gap(&self.els[j as usize].obb()).max(1.0);
                            self.holds_fire(i, j as usize, r, false)
                        });
                    let e = &mut self.els[i];
                    e.charge = None;
                    e.act = if e.target.is_some() && !hold_fire { Act::Firing } else if to_station { Act::Moving } else { Act::Idle };
                    // wheel to face a close threat in front sector or flank
                    if let Some((j, d)) = e.nearest_enemy {
                        if d < 250.0 {
                            let o = self.els[j as usize].pos;
                            let e = &mut self.els[i];
                            let b = (o - e.pos).bearing();
                            // (hold_wheel_k) not in the press or a bout's lull, nor toward an enemy
                            // already before its own frontage: a deep block standing in a line wheels
                            // only to meet a threat off its front ("a formed line wheels only at the
                            // halt, not in the press"); turning on the centre of whatever enemy is
                            // nearest swings it out of the line and into a neighbour's flank
                            let within = (o - e.pos).dot(V2::from_bearing(e.facing).perp()).abs() <= e.width * 0.5
                                && (o - e.pos).dot(V2::from_bearing(e.facing)) > 0.0;
                            let pinned = self.tun.hold_wheel_k > 0.0 && (e.melee_any || e.lull_left > 0.0 || within);
                            if self.tun.front_k <= 0.0 && self.tun.x_b <= 0.0 && !pinned && wrap_angle(b - e.goal_facing).abs() < 1.6 {
                                e.goal_facing = b;
                            }
                        }
                    }
                    // (close_k) close the interval a departed neighbour left
                    if self.tun.close_k > 0.0 {
                        self.close_interval(i);
                    }
                    // (front_k) stand on the standing order's front; turn off it only toward a real
                    // threat, judged from that front (see Tuning::front_k)
                    if self.tun.front_k > 0.0 {
                        let e = &self.els[i];
                        if !(e.melee_any || e.lull_left > 0.0) {
                            let home = e.axis;
                            let want = self.front_threat(i, home).unwrap_or(home);
                            if self.tun.turn_commit_k > 0.0 {
                                self.commit_front(i, want);
                            } else {
                                self.els[i].goal_facing = want;
                            }
                        }
                    }
                                    // (barred_k) bows barred at a lunge's distance: close or step back
                    self.barred_act(i);
                    self.march_hold(i);

                }
                Mode::Move | Mode::Withdraw | Mode::Leave => {
                    let e = &mut self.els[i];
                    e.act = Act::Moving;
                    e.charge = None;
                    self.retire_round(i);
                    self.march_hold(i);
                }
                Mode::Skirmish => {
                    let e = &mut self.els[i];
                    e.style = AttackStyle::Skirmish;
                    self.decide_attack(i, &mut rng);
                    let e = &self.els[i];
                    if self.outward_screen(i) && e.via.is_empty() && e.route.is_empty() {
                        if let Some((a, b)) = self.line_round(i, e.goal) {
                            let e = &mut self.els[i];
                            e.route.extend([a, b]);
                            e.route_for = e.goal;
                        }
                    }
                }
                Mode::Feint => {}
            }
            if self.tun.deploy_k > 0.0 {
                self.deploy_choice(i);
            }
            if self.tun.limber_k > 0.0 {
                self.limber_choice(i);
            }
            if self.tun.face_k > 0.0 {
                self.change_front(i);
            }
        }
    }

    /// (cof_k) The formed bodies of command `c` that stand in its line on its Hold order: free to
    /// take part in a change of front (close order, not all-round, not marching by waypoints, not
    /// passing back through the lines).
    fn cof_bodies(&self, c: usize) -> Vec<usize> {
        self.cmds[c]
            .all_elements
            .iter()
            .copied()
            .filter(|&k| {
                let e = &self.els[k];
                let f = &self.reg.formations[e.form];
                e.fighting() && e.men > 0.0 && e.mode == Mode::Hold && matches!(e.kind, Kind::Infantry | Kind::Cavalry) && f.file_w < 2.0 && !f.all_round && e.via.is_empty() && e.relief_back.is_none()
            })
            .collect()
    }

    /// (cof_k) Command-level change of front (see Tuning::cof_k). For each command holding its own
    /// Hold order: find the most urgent threat off its line's front; the leader orders the change,
    /// which reaches the line after his order time; then the part of the line free to turn takes
    /// its place on the new front.
    fn command_fronts(&mut self) {
        for c in 0..self.cmds.len() {
            let Some(o) = self.cmds[c].order.as_ref() else { continue };
            if !o.distributed || o.spec.kind != crate::scenario::OrderKind::Hold || o.spec.from_parent || !self.cmds[c].arrived {
                self.cmds[c].cof_at = -1.0;
                continue;
            }
            if self.sides[self.cmds[c].side as usize].broken || self.t < self.cmds[c].cof_busy {
                continue;
            }
            let front = o.facing;
            let origin = o.origin;
            if self.cmds[c].cof_home.map(|h| h.0 != origin).unwrap_or(false) {
                self.cmds[c].cof_home = None;
            }
            let bodies = self.cof_bodies(c);
            let mut plan = if bodies.is_empty() { None } else { self.cof_threat(c, &bodies, front).and_then(|b| self.cof_wing(c, &bodies, front, b).map(|w| (b, w))) };
            // the threat gone, the line goes back to its standing order's front ("close up ... and
            // then face to the front", Asclepiodotus xii.8) -- the whole line, if no enemy before
            // its present front holds it and none threatens the old front's flanks
            if plan.is_none() && !bodies.is_empty() {
                if let Some((_, home)) = self.cmds[c].cof_home {
                    if wrap_angle(home - front).abs() > 1e-3 && self.cof_threat(c, &bodies, home).is_none() {
                        if let Some(w) = self.cof_wing(c, &bodies, front, home).filter(|w| w.1) {
                            plan = Some((home, w));
                        }
                    }
                }
            }
            let Some((new_front, (wing, whole))) = plan else {
                self.cmds[c].cof_at = -1.0;
                continue;
            };
            if self.cmds[c].cof_at < 0.0 {
                // the leader sees it and gives the word: his order time, as set_order
                let base = self.base_processing_min(self.cmds[c].depth);
                let (skill, caution) = self.lead(c).filter(|l| l.alive).map(|l| (l.spec.skill, l.spec.caution)).unwrap_or((0.3, 0.5));
                let mut delay = base * (1.5 - skill) * (0.7 + 0.6 * caution) * 60.0;
                if self.cmds[c].leaderless_until > self.t {
                    delay += self.cmds[c].leaderless_until - self.t;
                }
                self.cmds[c].cof_at = self.t + delay;
                continue;
            }
            if self.t < self.cmds[c].cof_at {
                continue;
            }
            self.cmds[c].cof_at = -1.0;
            let mut back = false;
            if whole {
                match self.cmds[c].cof_home {
                    Some((_, h)) if wrap_angle(h - new_front).abs() < 1e-3 => {
                        self.cmds[c].cof_home = None;
                        back = true;
                    }
                    None => self.cmds[c].cof_home = Some((origin, front)),
                    _ => {}
                }
            }
            self.cof_execute(c, &wing, whole, back, front, new_front);
        }
    }

    /// (cof_k) The line's frame: centroid, front direction, right, lateral extent (lo, hi) and the
    /// line's front face along its front.
    fn cof_frame(&self, bodies: &[usize], front: f32) -> (V2, V2, V2, f32, f32, f32) {
        let fwd = V2::from_bearing(front);
        let right = fwd.perp();
        let (mut cs, mut mm) = (V2::ZERO, 0.0f32);
        for &k in bodies {
            cs += self.els[k].pos * self.els[k].men;
            mm += self.els[k].men;
        }
        let cen = cs * (1.0 / mm.max(1e-3));
        let (mut lo, mut hi, mut face) = (f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for &k in bodies {
            let e = &self.els[k];
            let x = (e.pos - cen).dot(right);
            lo = lo.min(x - 0.5 * e.width);
            hi = hi.max(x + 0.5 * e.width);
            face = face.max((e.pos - cen).dot(fwd) + 0.5 * e.depth);
        }
        (cen, fwd, right, lo, hi, face)
    }

    /// (cof_k) The wheeling pace of a set of bodies: the quick step (pace 1 in movement, ordinary x
    /// 1.44), the slowest body's.
    fn cof_pace(&self, bodies: &[usize]) -> f32 {
        bodies.iter().map(|&k| self.reg.unit_types[self.els[k].ut].walk * 1.44).fold(f32::INFINITY, f32::min).max(0.1)
    }

    /// (cof_k) The bearing of the most urgent threat off command c's front, if any. A threat is an
    /// enemy body, not fleeing, seen, within 400 m of the line and not screened from it by friends,
    /// level with the line or behind it and outside the 60 deg front sector (one before the line's
    /// front face is met on the front, or refused by the end bodies one by one: front_threat),
    /// free (not in melee), coming on toward the line, standing within its charge distance or
    /// shooting into it from within its effective range when the line can reply, fronting the line
    /// (facing it within 60 deg), and
    /// that could close on the line at its own run sooner than the line could wheel onto it (the
    /// outer end marches |angle| x the line's length at the quick step): one further off can be met
    /// when it comes. Urgency is that time to close.
    fn cof_threat(&self, c: usize, bodies: &[usize], front: f32) -> Option<f32> {
        let side = self.cmds[c].side;
        let (cen, fwd, _right, lo, hi, face_x) = self.cof_frame(bodies, front);
        let len = (hi - lo).max(1.0);
        let v_wheel = self.cof_pace(bodies);
        let vis = self.env.vis_range(self.terrain.elev_at(cen));
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(cen, 0.5 * len + 450.0, |j| nb.push(j));
        let mut best: Option<(f32, f32)> = None;
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if o.side == side || !o.fighting() || o.men <= 0.0 || matches!(o.kind, Kind::Artillery | Kind::Engine) {
                continue;
            }
            let rel = o.pos - cen;
            let b = rel.bearing();
            if rel.dot(fwd) - 0.5 * o.depth > face_x || wrap_angle(b - front).abs() <= 60f32.to_radians() {
                continue;
            }
            let mut near: Option<(usize, f32)> = None;
            for &k in bodies {
                let g = self.obbs[k].gap(&self.obbs[j]).max(0.0);
                if near.map(|x| g < x.1).unwrap_or(true) {
                    near = Some((k, g));
                }
            }
            let Some((k, gap)) = near else { continue };
            if gap > 400.0 || gap > vis || self.screened(k, j) {
                continue;
            }
            // a threat by what it does, not guessed intent (as change_front and front_threat): it
            // comes on toward the line (horse faster than its walk), or stands within its charge
            // distance; one locked in a fight with someone else is not free to come
            if o.melee_any || o.act == Act::Melee {
                continue;
            }
            let horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
            let v_close = o.vel.dot((self.els[k].pos - o.pos).norm()).max(0.0);
            let coming = if horse { v_close > self.reg.unit_types[o.ut].walk } else { v_close > 0.3 };
            let charge_r = if horse { self.tun.cav_charge_dist } else { self.tun.inf_charge_dist };
            // ... or shoots into the line from where it stands, and the line can answer it (fire is a
            // threat to face only for men who can reply: change_front, front_threat)
            let fire = gap < self.answerable_fire_range(self.max_range(k), j, gap);
            if !coming && !fire && gap > charge_r {
                continue;
            }
            // ... and it fronts the line: troops come on at what is before their own front; a body
            // marching across the line's flank toward something else is not attacking it
            if wrap_angle((self.els[k].pos - o.pos).bearing() - o.facing).abs() > 60f32.to_radians() {
                continue;
            }
            let t_close = gap / self.reg.unit_types[o.ut].run.max(0.5);
            let turn = wrap_angle(b - front).abs();
            let turn = if turn > 110f32.to_radians() { std::f32::consts::PI - turn } else { turn };
            if t_close > turn * len / v_wheel {
                continue;
            }
            if best.map(|x| t_close < x.0).unwrap_or(true) {
                best = Some((t_close, b));
            }
        }
        if crate::dbg_env("BSIM_DEBUG_COF").map(|n| n == self.cmds[c].id).unwrap_or(false) {
            eprintln!("cof t={:.0} {} front={:.0} len={:.0} threat={:?}", self.t, self.cmds[c].id, front.to_degrees(), len, best.map(|x| (x.0 as i32, x.1.to_degrees() as i32)));
        }
        best.map(|x| x.1)
    }

    /// (cof_k) The part of command c's line that turns onto the new front `nf`: the bodies from the
    /// threatened end of the line inward that are not pinned to their own front -- an enemy before
    /// a body's frontage that could close on it while it turned (within charge distance plus its
    /// run over the body's own turn, as change_front) holds it there (Polybius 18.26.4). The whole
    /// line if none is pinned (true); otherwise the free wing, which is refused: thrown back on its
    /// inner end (Dundas 1788's refused flank; second_front.md). None if the threatened end itself
    /// is pinned.
    fn cof_wing(&self, c: usize, bodies: &[usize], front: f32, nf: f32) -> Option<(Vec<usize>, bool)> {
        let side = self.cmds[c].side;
        let (cen, fwd, right, _lo, _hi, _face) = self.cof_frame(bodies, front);
        let threat_right = (V2::from_bearing(nf)).dot(right) >= 0.0;
        let mut order: Vec<(f32, usize)> = bodies.iter().map(|&k| ((self.els[k].pos - cen).dot(right), k)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        if threat_right {
            order.reverse();
        }
        let v_wheel = self.cof_pace(bodies);
        let turn = wrap_angle(nf - front).abs();
        let turn = if turn > 110f32.to_radians() { std::f32::consts::PI - turn } else { turn };
        let mut wing = Vec::new();
        let mut done = 0;
        for &(_, k) in &order {
            let e = &self.els[k];
            // already standing on the new front (a wing refused before)
            if wrap_angle(e.axis - nf).abs() < 30f32.to_radians() {
                done += 1;
                continue;
            }
            let t_turn = turn * e.width / v_wheel;
            let mut pinned = false;
            self.grid.query(e.pos, 0.5 * e.width + 450.0, |j| {
                let j = j as usize;
                if pinned {
                    return;
                }
                let o = &self.els[j];
                if o.side == side || !o.fighting() || o.men <= 0.0 || matches!(o.kind, Kind::Artillery | Kind::Engine) {
                    return;
                }
                let rel = o.pos - e.pos;
                if rel.dot(fwd) <= 0.0 || rel.dot(right).abs() > 0.5 * (e.width + o.width) {
                    return;
                }
                let horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
                let charge_r = if horse { self.tun.cav_charge_dist } else { self.tun.inf_charge_dist };
                let gap = self.obbs[k].gap(&self.obbs[j]).max(0.0);
                if gap < charge_r + self.reg.unit_types[o.ut].run * t_turn {
                    pinned = true;
                }
            });
            if pinned {
                break;
            }
            wing.push(k);
        }
        if wing.is_empty() {
            return None;
        }
        let whole = wing.len() + done == bodies.len() && done == 0;
        Some((wing, whole))
    }

    /// (cof_k) Put the turning part of command c's line on the new front: each body's place is its
    /// present one wheeled about the pivot -- the threatened end for the whole line (1791 art.
    /// 619-620, the base subdivision), the wing's inner end for a refused wing -- after facing about
    /// for a threat in the rear; the bodies march there by movement at the quick step.
    fn cof_execute(&mut self, c: usize, wing: &[usize], whole: bool, back: bool, front: f32, new_front: f32) {
        let mut turn = wrap_angle(new_front - front);
        let about = turn.abs() > 110f32.to_radians();
        let base_front = if about { wrap_angle(front + std::f32::consts::PI) } else { front };
        if about {
            turn = wrap_angle(new_front - base_front);
        }
        let (cen, _fwd, right, _lo, _hi, _face) = self.cof_frame(wing, base_front);
        // the end of the wing on the side it turns toward (the threatened flank) for the whole
        // line; the other end for a refused wing
        // (back to the standing front: about the same end it wheeled on, so the line returns to its
        // ground)
        let toward = if ((turn >= 0.0) == whole) != back { 1.0 } else { -1.0 };
        let mut pivot_x = if toward > 0.0 { f32::NEG_INFINITY } else { f32::INFINITY };
        for &k in wing {
            let e = &self.els[k];
            let x = (e.pos - cen).dot(right) + toward * 0.5 * e.width;
            pivot_x = if toward > 0.0 { pivot_x.max(x) } else { pivot_x.min(x) };
        }
        let pivot = cen + right * pivot_x;
        let (s, co) = turn.dsin_cos();
        let rot = |d: V2| V2::new(d.x * co - d.y * s, d.x * s + d.y * co);
        if crate::dbg_env("BSIM_DEBUG_FACE").is_some() {
            eprintln!("COF t={:.0} cmd={} front {:.0} -> {:.0} about={} whole={} bodies={} pivot=({:.0},{:.0})", self.t, self.cmds[c].id, front.to_degrees(), new_front.to_degrees(), about, whole, wing.len(), pivot.x, pivot.y);
        }
        let mut far = 0.0f32;
        for &k in wing {
            let slot = pivot + rot(self.els[k].pos - pivot);
            let dpos = pivot + rot(self.els[k].dpos - pivot);
            far = far.max(slot.dist(self.els[k].pos));
            let e = &mut self.els[k];
            e.goal = slot;
            e.slot = slot;
            e.goal_facing = new_front;
            e.axis = new_front;
            e.face_saved = None;
            e.pace = 1;
            e.dpos = dpos;
            e.dface = wrap_angle(e.dface + new_front - front);
        }
        // the whole line: the order's front and station follow, down to the sub-commands holding
        // under it. A refused wing leaves the command's front where it was.
        if whole {
            let mut stack = vec![c];
            while let Some(k) = stack.pop() {
                if let Some(o) = self.cmds[k].order.as_mut() {
                    if k == c || o.spec.from_parent {
                        o.facing = new_front;
                        o.spec.facing = Some(new_front.to_degrees());
                        if k == c {
                            o.target_pos = pivot + rot(o.target_pos - pivot);
                        }
                    }
                }
                stack.extend(self.cmds[k].children.iter().copied());
            }
        }
        self.cmds[c].cof_busy = self.t + far / self.cof_pace(wing) + 30.0;
        let side = self.cmds[c].side as i32;
        let what = if whole { "changes front" } else { "refuses its flank" };
        self.event("change_front", side, c as i32, -1, format!("{} {} to {:.0}", self.cmds[c].name, what, new_front.to_degrees().rem_euclid(360.0)));
    }

    /// (deploy_k) The formation the doctrine prescribes for what body i is doing now: the
    /// `fire_formation` (battalion line) to give fire or to receive an attack, the
    /// `assault_formation` to go in with the bayonet, and the ordered formation (column of
    /// manoeuvre) once the enemy is beyond reach. The change starts when the enemy can come within
    /// fire range in the time the change takes (see Tuning::deploy_k).
    fn deploy_choice(&mut self, i: usize) {
        let e = &self.els[i];
        if e.kind != Kind::Infantry || e.state.fleeing() || e.melee_any || e.lull_left > 0.0 || e.style == AttackStyle::Skirmish {
            return;
        }
        if matches!(e.mode, Mode::Skirmish | Mode::Feint | Mode::Leave | Mode::Withdraw) || e.form_left > 0.0 || e.form_target != e.form {
            return;
        }
        let (fc, fb) = (&self.reg.formations[e.form], &self.reg.formations[e.base_form]);
        // squares are the auto_square reaction's; loose bodies skirmish
        if fc.all_round || fb.all_round || fb.file_w >= 2.0 || fc.file_w >= 2.0 {
            return;
        }
        let doc = &self.cmds[e.cmd].doctrine;
        let ok = |n: &Option<String>| n.as_deref().and_then(|n| self.reg.formation(n)).map(|f| self.reg.type_form(e.ut, f)).filter(|f| self.reg.unit_formations[e.ut].contains(f));
        let (fire_f, mut ass_f) = (ok(&doc.fire_formation), ok(&doc.assault_formation));
        // a body ordered into a column of attack of its own (d'Erlon's columns by battalion at
        // Waterloo) assaults in that column, not in the doctrine's default one
        if fb.push_depth && !fb.all_round {
            ass_f = Some(e.base_form);
        }
        if fire_f.is_none() && ass_f.is_none() {
            return;
        }
        // horse about: no deploying into a line (the square reaction, or the column, meets it)
        if e.threat_cav < 400.0 {
            return;
        }
        let Some((j, _)) = e.nearest_enemy.filter(|&(j, _)| !self.els[j as usize].state.fleeing()) else {
            return;
        };
        let j = j as usize;
        let o = &self.els[j];
        let d = self.obbs[i].gap(&self.obbs[j]).max(0.0);
        // reach of the firefight: our fire range or the enemy foot's, whichever is longer; plus the
        // ground the enemy closes while the change is made
        let fr_self = doc.fire_range.unwrap_or_else(|| self.effective_range(i));
        let fr_en = if o.kind == Kind::Infantry { self.effective_range(j) } else { 0.0 };
        let u = (e.pos - o.pos).norm();
        let v_close = o.vel.dot(u).max(0.0);
        let t_chg = self.form_change_s(i, fire_f.or(ass_f).unwrap());
        let reach = fr_self.max(fr_en) + v_close * t_chg;
        let near = d <= reach;
        // back into the column of manoeuvre only when the march still to make is long enough for
        // the column's faster step to repay re-forming twice (into column now, into line again on
        // arrival): (d - reach) * (1/v_cur - 1/v_col) > 2 * t_change
        let far = {
            let walk = self.reg.unit_types[e.ut].walk.max(0.1);
            let (v_cur, v_col) = (walk * fc.speed.max(0.05), walk * fb.speed.max(0.05));
            let t_back = self.form_change_s(i, e.base_form);
            v_col > v_cur && (d - reach) * (1.0 / v_cur - 1.0 / v_col) > 2.0 * t_back
        };
        let enemy_horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        let want = match (e.act, e.mode) {
            // a column halted inside charge distance fires as it stands: deploying there opens it
            // to the bayonet for the minutes the change takes: "if once the operation is begun, the
            // line must be completely formed before any other movement can commence" (Dundas 1788,
            // drill_manuals_1791_1792.md D4); columns caught close stood and fired from column
            // (march_and_deployment.md S9: it was "more common to halt, deploy ... and decide the
            // contest with firepower", deploying being done short of the enemy)
            (Act::Firing, _) if d < self.tun.inf_charge_dist => None,
            (Act::Firing, _) => fire_f,
            (Act::Charging, _) => None,
            (Act::Moving | Act::Idle, Mode::Attack) if near && !enemy_horse => {
                if e.style == AttackStyle::Shock { ass_f } else { fire_f }
            }
            (Act::Idle, Mode::Hold | Mode::Bombard | Mode::Rally) if near && !enemy_horse => fire_f,
            (Act::Moving | Act::Idle, _) if far => Some(e.base_form),
            _ => None,
        };
        // room to deploy: a body widening into a line needs the ground beside it clear of the
        // friends abreast of it -- the Reglement's columns stood at deploying distance for this
        // (8 toises between battalions in line, 1791 Titre I; drill_manuals_1791_1792.md). Where a
        // neighbour stands too close, the column stays a column beside the deployed line: the
        // ordre mixte arises from the ground, not from a script
        let want = want.filter(|&f| {
            let w_new = self.width_in_k(i, Some(f), true);
            if w_new <= e.width + 0.5 {
                return true;
            }
            let fwd = V2::from_bearing(e.facing);
            let mut room = true;
            self.grid.query(e.pos, w_new + 60.0, |k| {
                let k = k as usize;
                let n = &self.els[k];
                if k == i || n.side != e.side || !n.active() || n.state.fleeing() || self.reg.formations[n.form].file_w >= 2.0 {
                    return;
                }
                let r = n.pos - e.pos;
                if r.dot(fwd).abs() < 0.5 * (e.depth + n.depth) + 5.0 && r.dot(fwd.perp()).abs() < 0.5 * (w_new + n.width) {
                    room = false;
                }
            });
            room
        });
        if let Some(f) = want {
            if f != e.form {
                if crate::dbg_env("BSIM_DEBUG_EL").map(|n| e.name.contains(n)).unwrap_or(false) {
                    eprintln!("deploy t={:.0} {} act={:?} mode={:?} d={:.0} reach={:.0} {} -> {}", self.t, e.name, e.act, e.mode, d, reach, self.reg.formations[e.form].id, self.reg.formations[f].id);
                }
                let e = &mut self.els[i];
                e.form_target = f;
                e.form_left = -1.0;
            }
        }
    }

    /// (face_k) Change of front: a formed body, idle or marching, wheels to face an enemy body that
    /// threatens it -- within its reach (charge distance, or effective fire range) or able to come
    /// within it while the wheel is made -- unless that enemy is already across its own frontage
    /// or on a side a neighbour in line covers (see Tuning::face_k).
    fn change_front(&mut self, i: usize) {
        // a body halted to form front stays halted while the threat it faced is still there: the
        // exits below that find it already faced (or pinned by that enemy before its frontage)
        // keep the halt; only the threat gone (or no longer one) lets the march go on. Else it
        // marched off with its back to the enemy it had just faced and wheeled again the next tick
        // (micro test face_k.rs: struck in the rear mid-turn)
        let held = self.els[i].front_hold;
        self.els[i].front_hold = false;
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let formed = f.file_w < 2.0 && !f.all_round && matches!(e.kind, Kind::Infantry | Kind::Cavalry);
        let eligible = formed
            && !e.state.fleeing()
            && !e.melee_any
            && e.lull_left <= 0.0
            && e.form_left <= 0.0
            && e.charge.is_none()
            && matches!(e.act, Act::Idle | Act::Moving)
            && !matches!(e.mode, Mode::Withdraw | Mode::Leave | Mode::Feint | Mode::Skirmish)
            // (front_k) a body on a standing order (hold, bombard, rally) meets threats from its
            // standing front by front_k; judged here from its last facing as well, the front
            // ratcheted round with each enemy (Hastings s1: the English wall's bodies wheeling to
            // each Norman division in turn, hundreds of ticks each)
            && !(self.tun.front_k > 0.0 && matches!(e.mode, Mode::Hold | Mode::Bombard | Mode::Rally))
            && e.style != AttackStyle::Skirmish;
        if !eligible {
            // (countermarching for the threat it halted for: the halt holds through it)
            if held && self.els[i].form_left > 0.0 && !self.els[i].state.fleeing() {
                self.keep_front_hold(i, held);
            }
            return;
        }
        let (pos, side, facing) = (e.pos, e.side, e.facing);
        let turn = self.turn_rate(i).max(1e-3);
        // fire is a threat to face only for a body that can answer it: men who cannot shoot back
        // gain nothing by turning to the guns or the skirmishers (they stand, or go in)
        let reply_range = self.max_range(i);
        let fwd = V2::from_bearing(facing);
        let (my_w, my_mode) = (e.width, e.mode);
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(pos, 700.0, |j| nb.push(j));
        let mut best: Option<(f32, usize, f32, f32, f32)> = None; // (score, j, bearing, gap, v_close)
        let mut pinned = false;
        let ref_f = if held { self.els[i].face_saved.unwrap_or(facing) } else { facing };
        let face_gap = self.els[i].face_gap;
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if o.side == side || !o.active() || o.state.fleeing() || matches!(o.kind, Kind::Artillery | Kind::Engine) {
                continue;
            }
            let gap = self.obbs[i].gap(&self.obbs[j]).max(0.0);
            let horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
            let charge_r = if horse { self.tun.cav_charge_dist } else { self.tun.inf_charge_dist };
            let fire = self.answerable_fire_range(reply_range, j, gap);
            let reach = charge_r.max(fire);
            // A step into a neighbouring melee is no closing speed to
            // project over a long wheel. A marching line would otherwise
            // countermarch at each surge and face about again in the lull.
            if my_mode == Mode::Move && e.kind == Kind::Infantry && o.kind == Kind::Infantry
                && gap > reach && self.formed_body(j) && o.charge != Some(i as u32) && o.target != Some(i as u32)
                && o.contacts.iter().any(|&(k, _)| self.els[k as usize].side == side && self.formed_body(k as usize))
            {
                continue;
            }
            let v_close = o.vel.dot((pos - o.pos).norm()).max(0.0);
            // an enemy threatening across its own frontage pins it to that front: it meets him there
            // and does not wheel away to another (Polybius 18.26.4; second fronts are
            // update_second_front's, by formation)
            let rel = o.pos - pos;
            // (front_k) horse at a walk pins only by its fire
            let walking_horse = self.tun.front_k > 0.0 && horse && v_close <= self.reg.unit_types[o.ut].walk;
            let (reach_p, v_pin) = if walking_horse { (fire, 0.0) } else { (reach, v_close) };
            if gap < reach_p + v_pin * (std::f32::consts::FRAC_PI_2 / turn) && rel.dot(fwd) > 0.0 && rel.dot(fwd.perp()).abs() <= 0.5 * (my_w + o.width) {
                pinned = true;
                break;
            }
            let b = match self.square_to(i, j) {
                Some((sb, _, _)) if self.tun.line_face_k > 0.0 => sb,
                _ => (o.pos - pos).bearing(),
            };
            // a body halted for a threat judges it from the facing it would march off on again
            // (its order's, saved when it halted): judged from the facing it has turned to, the
            // turn it no longer needs takes the enemy out of reach, the march resumes, and it
            // faces about again the next tick (micro test face.rs)
            let t_turn = wrap_angle(b - ref_f).abs() / turn;
            // a body standing off is a threat only by its fire, and only to men who can answer it;
            // its charge threatens once it comes on (observable closing, not guessed intent)
            // (front_k) horse threatens only when it comes on faster than its own walk (a trot)
            let closing = if self.tun.front_k > 0.0 && horse { v_close > self.reg.unit_types[o.ut].walk } else { v_close > 0.3 };
            let reach = if closing { reach } else { fire };
            let score = gap - reach - v_close * t_turn;
            // (a body halted for a threat keeps it while that enemy is no farther off than when it
            // halted plus its charge run, from where it can still come home: one swinging round to its flank stops closing for a moment, and the march
            // resumed with its back to it, then halted again the next tick)
            let score = if held && gap <= face_gap + charge_r { score.min(-1e-3) } else { score };
            if score < 0.0 && best.map(|x| score < x.0).unwrap_or(true) {
                best = Some((score, j, b, gap, v_close));
            }
        }
        if pinned {
            // Turning our back now would trigger a countermarch against
            // the same closing threat on the next survey. Keep the order
            // for when the approach ends. Withdrawals can still disengage.
            if !held && e.kind == Kind::Infantry && e.act == Act::Moving && !e.closing
                && self.march_leg(i).is_some_and(|d| wrap_angle(d.bearing() - facing).abs() > crate::movement::ABOUT_FACE_RAD)
            {
                let e = &mut self.els[i];
                e.face_saved.get_or_insert(e.goal_facing);
                e.goal_facing = facing;
                e.face_gap = 0.0;
                self.keep_front_hold(i, true);
            } else {
                self.keep_front_hold(i, held);
            }
            return;
        }
        let Some((_, j, b, gap, v_close)) = best else {
            // threat gone: back to the ordered facing
            let e = &mut self.els[i];
            if let Some(g) = e.face_saved.take() {
                if e.mode != Mode::Attack {
                    // (front_k) back to the standing order's front
                    e.goal_facing = if self.tun.front_k > 0.0 { e.axis } else { g };
                }
            }
            return;
        };
        if wrap_angle(b - facing).abs() < 30f32.to_radians() {
            self.keep_front_hold(i, held);
            return;
        }
        let e = &self.els[i];
        let o = &self.els[j];
        let rel = o.pos - pos;
        let lat = rel.dot(fwd.perp());
        // (a) already before its own frontage: the line's to fight, to its front
        if rel.dot(fwd) > 0.0 && lat.abs() <= 0.5 * (e.width + o.width) {
            self.keep_front_hold(i, held);
            return;
        }
        // (b) on a side covered by a neighbour in line (interval no wider than own width)
        let mut covered = false;
        if lat.abs() > 0.5 * e.width {
            let (w, dep, kind, my_axis) = (e.width, e.depth, e.kind, e.axis);
            self.grid.query(pos, w * 2.0 + 60.0, |k| {
                let k = k as usize;
                let n = &self.els[k];
                if k == i || n.side != side || n.kind != kind || !n.fighting() || n.state.fleeing() {
                    return;
                }
                let fnb = &self.reg.formations[n.form];
                // a neighbour in the same line: the same order front (axis), whatever way it has
                // turned to meet its own enemy. By its facing, one body wheeling uncovered its
                // neighbours and the wheel ran down the line (Hastings s1: the English wall's
                // bodies wheeling piecemeal toward each Norman division, hundreds of ticks each)
                if fnb.file_w >= 2.0 || fnb.all_round || V2::from_bearing(n.axis).dot(V2::from_bearing(my_axis)) < 0.866 {
                    return;
                }
                let r = n.pos - pos;
                let nl = r.dot(fwd.perp());
                let interval = nl.abs() - 0.5 * (w + n.width);
                if nl * lat > 0.0 && r.dot(fwd).abs() < 0.5 * (dep + n.depth) + 10.0 && interval <= w {
                    covered = true;
                }
            });
        }
        if covered {
            return;
        }
        // a marching body forms front only against an enemy closing on it or within charge distance
        let horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        let charge_r = if horse { self.tun.cav_charge_dist } else { self.tun.inf_charge_dist };
        let moving = e.act == Act::Moving;
        // a marching body (Move order) forms front only against an enemy closing on it or within
        // charge distance; a body attacking presses on (its quarry is chosen in decide_attack)
        if moving && (my_mode != Mode::Move || !(v_close > 0.3 || gap < charge_r)) {
            return;
        }
        if crate::dbg_env("BSIM_DEBUG_EL").map(|n| e.name.contains(n)).unwrap_or(false) {
            eprintln!("front t={:.0} {} act={:?} faces {} gap={:.0} vclose={:.1} {:.0}->{:.0}", self.t, e.name, e.act, o.name, gap, v_close, facing.to_degrees(), b.to_degrees());
        }
        let e = &mut self.els[i];
        if e.face_saved.is_none() {
            e.face_saved = Some(e.goal_facing);
        }
        e.goal_facing = b;
        if moving {
            e.front_hold = true;
            e.act = Act::Idle;
            e.face_gap = gap;
            // a foot body on the march facing about more than a right angle countermarches by files
            // (Xen. Lak. Pol. 11.8, the best men kept to the enemy; Asclepiodotus 10, exeligmos):
            // each file leader walks back the length of his file, so it is re-forming for depth /
            // walk seconds (form_left: halted, struck at the forming rate), faced the new way once
            // the files have walked through
            if e.kind == Kind::Infantry && wrap_angle(b - facing).abs() > std::f32::consts::FRAC_PI_2 && e.form_left <= 0.0 {
                let t = e.depth / self.reg.unit_types[e.ut].walk.max(0.5);
                // (cmarch_room_k) the countermarch reverses the files in their own ground; a turn
                // whose box would enter a formed body is the exact reversal, the rest a wheel
                let nf = if self.tun.cmarch_room_k > 0.0 && !self.turn_room(i, facing, b) { wrap_angle(facing + std::f32::consts::PI) } else { b };
                let e = &mut self.els[i];
                e.facing = nf;
                e.form_target = e.form;
                e.form_left = t;
                e.phs.fw0 = e.width;
                e.phs.fd0 = e.depth;
                e.phs.fwt = e.width;
                e.phs.fdt = e.depth;
                e.phs.ft = t;
                e.phs.fwait = 0.0;
            }
        } else if held {
            // still wheeling to the threat it halted for
            e.front_hold = true;
            e.act = Act::Idle;
        }
    }

    /// (face_k) Keep the halt of a body that halted to form front (`held`): the order's march
    /// (decide) would set it moving again this tick.
    fn keep_front_hold(&mut self, i: usize, held: bool) {
        if held {
            let e = &mut self.els[i];
            e.front_hold = true;
            if e.act == Act::Moving {
                e.act = Act::Idle;
            }
        }
    }

    /// (close_k) A formed body standing on its order whose neighbour toward its command's centre
    /// (the standard: the middle body of the line) has gone sidesteps toward the centre, along its
    /// front and without wheeling, until it stands at the interval it was drawn up at
    /// (Asclepiodotus xii.8 "close up to the right, and then face to the front"). The 3 m
    /// tolerance is the dressing tolerance of line_dressing.md.
    fn close_interval(&mut self, i: usize) {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let ok = f.file_w < 2.0
            && !f.all_round
            && matches!(e.kind, Kind::Infantry | Kind::Cavalry)
            && e.interval >= 0.0
            && !e.state.fleeing()
            && !e.melee_any
            && e.contacts.is_empty()
            && e.lull_left <= 0.0
            && e.form_left <= 0.0
            && !e.front_hold
            && e.target.is_none()
            && e.act == Act::Idle
            // (close_fix_k b) a body under way to close its interval is not at its goal: that is
            // what it is closing
            && (e.pos.dist(e.goal) < 3.0 || ((self.tun.close_fix_k as u32 & 2) != 0 && e.closing));
        if !ok {
            let e = &mut self.els[i];
            if e.closing {
                // called off: halt where it stands
                e.closing = false;
                e.goal = e.pos;
            }
            return;
        }
        if e.closing {
            // under way (cleared on arrival)
            if (self.tun.close_fix_k as u32 & 2) != 0 {
                self.els[i].act = Act::Moving;
            }
            return;
        }
        let fwd = V2::from_bearing(e.axis);
        let right = fwd.perp();
        let (pos, depth, width, side, axis) = (e.pos, e.depth, e.width, e.side, e.axis);
        let root = |mut c: usize| -> usize {
            while let Some(p) = self.cmds[c].parent {
                c = p;
            }
            c
        };
        let my_root = root(e.cmd);
        // the standing line: formed bodies of its side abreast of it on the same front
        let mut line: Vec<(f32, f32, bool)> = Vec::new(); // (lateral, width, same army)
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(pos, 600.0, |k| nb.push(k));
        for &k in &nb {
            let k = k as usize;
            let o = &self.els[k];
            if o.side != side || !o.fighting() {
                continue;
            }
            let fo = &self.reg.formations[o.form];
            if fo.file_w >= 2.0 || fo.all_round || V2::from_bearing(o.facing).dot(fwd) < 0.7 {
                continue;
            }
            let d = o.pos - pos;
            if d.dot(fwd).abs() > 0.5 * (depth + o.depth) + 10.0 {
                continue;
            }
            line.push((d.dot(right), o.width, root(o.cmd) == my_root));
        }
        let mut us: Vec<f32> = line.iter().filter(|x| x.2).map(|x| x.0).collect();
        if us.len() < 2 {
            return;
        }
        us.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let uc = us[us.len() / 2];
        if uc.abs() < 1.0 {
            return; // it stands at the standard
        }
        let dir = uc.signum();
        let Some(&(un, wn, _)) = line.iter().filter(|x| x.0 * dir > 0.5).min_by(|a, b| (a.0 * dir).partial_cmp(&(b.0 * dir)).unwrap()) else { return };
        let gap = un.abs() - 0.5 * (width + wn);
        let excess = gap - self.els[i].interval;
        if excess <= 3.0 {
            return;
        }
        // only a gap a body has left: one of its side was drawn up in it and has gone (routed,
        // fallen, or gone off elsewhere) -- not an interval the order left open
        // (close_fix_k a) ... the bodies that have left the field altogether too (routed off the map,
        // destroyed, surrendered, marched off): the grid holds only bodies on the field, so a gap
        // whose body ran off the map was never closed (Hastings s1-4: Fyrd (western shires) 5
        // routed off at 10:05-10:10 and Fyrd 4 stood 48 m off Fyrd 6 for the rest of the day)
        if (self.tun.close_fix_k as u32 & 1) != 0 {
            nb.extend((0..self.els.len() as u32).filter(|&k| {
                let o = &self.els[k as usize];
                o.side == side && (o.state.out() || o.left)
            }));
        }
        let mut left = false;
        for &k in &nb {
            let k = k as usize;
            let o = &self.els[k];
            // (a body that has itself closed up stands off its slot by the ground it closed)
            // a body on its way to its slot under a new order has not left the line
            let gone = !o.fighting() || o.closing || (o.pos.dist(o.slot) >= 3.0 && o.goal.dist(o.slot) >= 3.0 && !matches!(o.mode, Mode::Move | Mode::Attack));
            if k == i || o.side != side || !gone {
                continue;
            }
            let d = o.slot - pos;
            let u = d.dot(right) * dir;
            if d.dot(fwd).abs() < 0.5 * (depth + o.depth) + 10.0 && u > 0.0 && u < un.abs() && wrap_angle(o.axis - axis).abs() < 0.8 {
                left = true;
                break;
            }
        }
        if !left {
            return;
        }
        // A neighbour wheeling to meet an attack no longer qualifies as
        // an aligned destination above. Its men still occupy the line.
        // Test the strip swept by a sidestep before ordering it, even if
        // some other body really has vacated its original station.
        let sweep = Obb {
            c: pos + right * (dir * excess * 0.5),
            right, fwd, hw: (width + excess) * 0.5, hd: depth * 0.5,
        };
        for &k in &nb {
            let k = k as usize;
            let o = &self.els[k];
            if k != i && o.side == side && o.fighting() && self.formed_body(k)
                && (o.pos - pos).dot(right) * dir > 0.0 && sweep.gap(&self.obb_of(k)) < -0.01 {
                return;
            }
        }
        let e = &mut self.els[i];
        e.goal = pos + right * (dir * excess);
        e.closing = true;
        e.act = Act::Moving;
    }

    /// (front_k) Is enemy `j` screened from body `i` by a formed friend standing across the line
    /// between them (the segment from i's centre to j's centre crosses the friend's footprint)?
    pub(crate) fn screened(&self, i: usize, j: usize) -> bool {
        self.screening_friend(i, j).is_some()
    }

    /// A queue on an ordered intermediate leg keeps its marching front. Dressing on
    /// the destination's axis at every brief halt can reverse the column
    /// twice, once to halt and once to resume (Cannae, Hasdrubal's horse).
    /// A local sidestep around a friend is a detour off the line. Keep the
    /// ordered facing there and on arrival, and honour a local change of front.
    pub(crate) fn stationary_facing(&self, i: usize) -> f32 {
        let e = &self.els[i];
        if e.act == Act::Idle && e.sup_hold && e.ordered_via > 0 && e.via.len() == e.ordered_via
            && matches!(e.mode, Mode::Move | Mode::Attack)
            && !e.front_hold && e.face_saved.is_none() && e.goal_facing == e.axis
        {
            e.facing
        } else {
            e.goal_facing
        }
    }

    /// A march order survives a temporary support halt. Use its active
    /// leg, since a sidestep or a halt gives no useful approach velocity.
    fn march_leg(&self, i: usize) -> Option<V2> {
        let e = &self.els[i];
        if e.mode != Mode::Move || e.melee_any || e.state.fleeing() || !(e.act == Act::Moving || e.sup_hold) {
            return None;
        }
        let d = e.route.front().or(e.via.front()).copied().unwrap_or(e.goal) - e.pos;
        (d.len() >= 3.0).then(|| d.norm())
    }

    pub(crate) fn opposing_marches(&self, i: usize, j: usize) -> bool {
        self.march_leg(i).zip(self.march_leg(j)).is_some_and(|(a, b)| a.dot(b) < -0.5)
    }

    /// (march_hold_k) The sup_hold_k halt for a body marching under a move, withdraw or hold order:
    /// held up for half a minute by a formed friend standing across its way within its support gap
    /// (else touching, within the 3 m dressing tolerance), the way round it shut, it halts there, Idle. A recoil after a charge is then
    /// where it was going (behind its supports) and re-forms there, as on arriving (movement.rs).
    fn march_hold(&mut self, i: usize) {
        if self.tun.march_hold_k <= 0.0 || self.tun.sup_hold_k <= 0.0 {
            return;
        }
        let was = self.els[i].sup_hold;
        self.els[i].sup_hold = false;
        let e = &self.els[i];
        // (it halts once its march has stood held for half a minute, the oblique and the side-step
        // tried, as a charge held up behind its own neighbour stands down (barred_k); halted, it
        // stands while the friend stands)
        if !was && e.march_byfr < 30.0 {
            return;
        }
        if e.act != Act::Moving || e.mode == Mode::Leave || e.state.fleeing() || e.melee_any || !self.formed_body(i) || self.passing_lines(i) {
            return;
        }
        let to = e.via.front().copied().unwrap_or(e.goal);
        if e.pos.dist(to) < 3.0 {
            return;
        }
        let Some((k, gap)) = self.friend_across_way(i, to) else { return };
        // Two opposing marches have to clear one another. A body moving
        // towards us also has low forward velocity, but it cannot serve
        // as a stationary line of support.
        if self.ordered_march(i) && self.lat_pair(i, k) {
            // A neighbouring file abreast can also intersect the
            // diagonal to our slot. It is no line ahead of us.
            let fwd = self.obbs[i].fwd;
            let abreast = (self.els[k].pos - e.pos).dot(fwd).abs() < self.obbs[i].hd;
            if self.opposing_marches(i, k) || (abreast && self.march_leg(i).is_some() && self.march_leg(k).is_some()) {
                self.els[i].hold_off_t = -1.0;
                return;
            }
        }
        // (as sup_hold_k: it stands only behind a friend that stands; sup_cycle_k: not in a ring)
        let ahead = (to - self.els[i].pos).norm();
        let standing = self.els[k].vel.dot(ahead) < 0.1;
        let kf = self.els[k].facing;
        let ring = self.tun.sup_cycle_k > 0.0 && {
            let (mut c, mut n) = (k, 0);
            while c != i && n < 32 && self.els[c].sup_hold && (self.els[c].sup_on as usize) < self.els.len() {
                c = self.els[c].sup_on as usize;
                n += 1;
            }
            c == i
        };
        // (sup_mutual_k) nor behind a friend held up by itself
        let ring = ring || self.mutual_block(i, k);
        let t = self.t;
        // (sup_line_k) halted behind a friend that is not its line (another command's body at its own
        // post), half a minute more and it marches round that body's nearer open flank, as it would
        // round any obstacle on its road: a waypoint beside the friend, then on to its goal
        // (a body re-dressing on its own station under a hold or a withdrawal is not marching on an
        // objective: it stands behind the friend as before)
        let off_line = self.tun.sup_line_k > 0.0 && matches!(self.els[i].mode, Mode::Attack | Mode::Move) && !self.line_ahead(i, k);
        if off_line && standing && !ring && was && self.els[i].hold_off_t >= 0.0 && t - self.els[i].hold_off_t >= 30.0 {
            if let Some(p) = self.round_flank(i, k, to).filter(|p| self.els[i].via.front().map(|f| f.dist(*p) > 5.0).unwrap_or(true)) {
                let e = &mut self.els[i];
                e.via.push_front(p);
                e.hold_off_t = -1.0;
                return;
            }
        }
        // (march_hold_k >= 2) the friend it halts behind is of its own command and stands on its own place
        let k_placed = self.els[k].cmd == self.els[i].cmd && self.els[k].act == Act::Idle && self.els[k].pos.dist(self.els[k].goal) < 0.5 * self.els[k].width.dhypot(self.els[k].depth);
        let k_reach = 0.5 * (self.els[k].width.dhypot(self.els[k].depth) + self.els[i].width.dhypot(self.els[i].depth));
        let k_pos = self.els[k].pos;
        let e = &mut self.els[i];
        if !standing || ring || gap > e.sup_gap.max(0.0) + 3.0 {
            e.hold_off_t = -1.0;
            return;
        }
        if !off_line {
            e.hold_off_t = -1.0;
        } else if !was || e.hold_off_t < 0.0 {
            e.hold_off_t = t;
        }
        e.act = Act::Idle;
        e.sup_hold = true;
        e.sup_on = k as u32;
        e.march_byfr = 0.0;
        // (sup_mutual_k >= 2) halted within half its own diagonal of its goal it is on its station, as a
        // march held there arrives (movement.rs): it dresses on the friend it stands by and faces as that
        // friend faces, not along the way it came (Hydaspes s3 with sup_cycle_k: Antigenes' taxis 1 stood
        // 26 m short of its place beside taxis 2 from 10:20 to dark facing -11 while its line faced 180)
        if self.tun.sup_mutual_k >= 2.0 && e.via.is_empty() && e.pos.dist(e.goal) < 0.5 * e.width.dhypot(e.depth) {
            e.goal_facing = kf;
        }
        // (march_hold_k >= 2) halted behind a friend of its own command that stands on its own place, its
        // own place lying just beyond that friend (within the two bodies' half-diagonals of it): it is on its
        // station in the command's array as far as the ground lets it, takes it where it stands and faces as
        // that friend faces, not along its way (Agincourt s4: the right wedge's 1 and 3, sent by a 'keep'
        // move to places 21-31 m behind wedge 2's, stood 'Moving' 31-46 m short facing about to dark)
        if self.tun.march_hold_k >= 2.0 && k_placed && e.via.is_empty() && e.goal.dist(k_pos) < k_reach {
            e.goal = e.pos;
            e.goal_facing = kf;
        }
        if e.mode == Mode::Withdraw && e.recoil {
            e.mode = Mode::Hold;
            e.goal = e.pos;
            e.clear_waypoints();
            e.route.clear();
            if e.recoil_t <= 0.0 {
                e.recoil_t = t + 300.0;
            }
        }
    }

    /// (sup_line_k) Friend `k` is the line body `i` supports: of its own command, or drawn up ahead of
    /// it before its own frontage (deployed_ahead, and where they were drawn up no further apart across
    /// the front than the two bodies' widths: the line before it, offset by an interval as the lines of a
    /// quincunx are -- the principes behind the hastati's intervals, Livy 8.8.9-10 -- not a body drawn up
    /// ahead somewhere else)
    fn line_ahead(&self, i: usize, k: usize) -> bool {
        let (e, o) = (&self.els[i], &self.els[k]);
        if o.cmd == e.cmd {
            return true;
        }
        // (sup_pass_k) another command's body holding its post is not a line going forward
        if self.tun.sup_pass_k > 0.0 && o.mode == Mode::Hold && matches!(e.mode, Mode::Attack | Mode::Move) {
            return false;
        }
        let across = V2::from_bearing(e.dface).perp();
        e.deployed_ahead(o) && (o.dpos - e.dpos).dot(across).abs() < e.width + o.width
    }

    /// (sup_line_k) A point beside formed friend `k`'s flank, level with body `i` (a side-step), from which body
    /// `i` can march on to `to` past it: the friend's extent across the way plus `i`'s own and the 3 m
    /// dressing tolerance (line_dressing.md). The nearer flank first, then the other; a point on
    /// impassable ground or on a formed friend's footprint is no way round.
    fn round_flank(&self, i: usize, k: usize, to: V2) -> Option<V2> {
        let e = &self.els[i];
        let d = to - e.pos;
        if d.len() < 1e-3 {
            return None;
        }
        let (oa, ob) = (&self.obbs[i], &self.obbs[k]);
        let blocker = &self.els[k];
        // The support check tests speed along our approach. A troop
        // crossing it or returning to its Hold station can satisfy that
        // check too. Only merge troops standing at their own posts.
        let holding = |j: usize| {
            let f = &self.els[j];
            j != i && f.mode == Mode::Hold && matches!(f.act, Act::Idle | Act::Firing)
                && !f.closing && f.via.is_empty() && f.pos.dist(f.goal) <= 3.0 && f.vel.len() < 0.1
        };
        // Sidestep along the rear of a holding line. A step normal to
        // an oblique approach can lead straight into its next file.
        let held_line = holding(k) && self.formed_body(i)
            && d.dot(ob.fwd).abs() > d.dot(ob.right).abs();
        let n = if held_line { ob.right } else { d.norm().perp() };
        let ext = |o: &Obb| o.proj_extent(n);
        let mut lo = -ext(ob);
        let mut hi = ext(ob);
        // A flank inside a standing line is only an exit when our front
        // fits the interval. Otherwise we would sidestep behind the next
        // body and pick the same closed interval from its opposite side.
        if held_line {
            let mut grew = true;
            while grew {
                grew = false;
                for &j in &self.cmds[blocker.cmd].elements {
                    let o = &self.obbs[j];
                    if j == k || !holding(j) || !self.formed_body(j) || self.passing_lines(j)
                        || (o.c - ob.c).dot(ob.fwd).abs() >= o.proj_extent(ob.fwd) + ob.hd {
                        continue;
                    }
                    let x = (o.c - ob.c).dot(n);
                    let (l, r) = (x - ext(o), x + ext(o));
                    if l - hi < e.width && lo - r < e.width && (l < lo || r > hi) {
                        lo = lo.min(l);
                        hi = hi.max(r);
                        grew = true;
                    }
                }
            }
        }
        let lat = (e.pos - ob.c).dot(n);
        let off = 2.0 * ext(oa) + 3.0;
        let (left, right) = (lo - off - lat, hi + off - lat);
        let flanks = if left.abs() < right.abs() { [left, right] } else { [right, left] };
        let mounted = matches!(e.kind, Kind::Cavalry);
        // the way there and the point itself, its own footprint swept at quarter steps, must be free of
        // impassable ground and of formed friends (else it stands behind the friend, as before)
        for shift in flanks {
            // sideways first, level with where it stands, out beyond the friend's flank: from there its
            // road to its goal runs past the friend
            // (the waypoint set out by its own extent beyond that: a waypoint is passed once it lies
            // under the footprint, via_reach_k, so the centre comes to rest where the body is clear)
            let p = e.pos + n * shift;
            let leg = p - e.pos;
            let mut clear = true;
            for q in [0.25f32, 0.5, 0.75, 1.0] {
                let c = e.pos + leg * q;
                if self.terrain.move_cost(c, e.kind, false, mounted, self.env.wet) >= 99.0 {
                    clear = false;
                    break;
                }
                // (it side-steps as it stands, without turning: movement.rs's side-step)
                let bx = crate::geom::Obb::new(c, e.facing, e.width, e.depth);
                self.grid.query(c, oa.radius() + 60.0, |j| {
                    let j = j as usize;
                    // (along the friend it goes round it brushes past its rear rank: that friend
                    // counts only at the point beyond its flank)
                    if j != i && (j != k || q >= 1.0) && self.els[j].side == e.side && self.formed_body(j) && bx.gap(&self.obbs[j]) < 0.0 {
                        clear = false;
                    }
                });
                if !clear {
                    break;
                }
            }
            // A whole line can put the flank many terrain cells away.
            // Sweep the centre and each marching file along the sidestep
            // before committing to a leg that the lattice cannot take.
            if clear && held_line {
                let mut files = Vec::new();
                if self.ordered_march(i) {
                    self.cell_obbs(i, &mut files);
                }
                let terrain = &self.terrain;
                clear = std::iter::once(e.pos).chain(files.iter().map(|b| b.c)).all(|from| {
                    let end = from + leg;
                    let passable = |q| terrain.move_cost(q, e.kind, false, mounted, self.env.wet) < 99.0;
                    passable(end) && terrain.traverse(from, end).into_iter().skip(1)
                        .all(|(x, y)| passable(terrain.center_of(x, y)))
                });
            }
            if clear {
                return Some(p);
            }
        }
        None
    }

    /// A wing sent to take a flank can find its nearest enemy already
    /// engaged at the corner of the two lines. Look for room beside the
    /// friend ahead, even when another company screens the actual fight.
    /// A normal support keeps its place behind that friend.
    fn flank_past_screen(&self, i: usize, j: usize, screen: Option<usize>) -> Option<V2> {
        let (e, o) = (&self.els[i], &self.els[j]);
        if e.mode != Mode::Attack || e.kind != Kind::Infantry || !self.formed_body(i)
            || !e.via.is_empty() || e.melee_any || !e.contacts.is_empty() || self.passing_lines(i)
            || !self.formed_body(j) || o.kind != Kind::Infantry || o.charge == Some(i as u32)
            || !o.contacts.iter().any(|&(f, _)| self.formed_body(f as usize))
        {
            return None;
        }
        let enemy = &self.obbs[j];
        let (side, ahead) = enemy.local(e.pos);
        if let Some(k) = screen {
            // If our outside lane closes, wait behind the screen. Taking
            // the opposite exit would send us back across the same front.
            return self.round_flank(i, k, o.pos)
                .filter(|p| (*p - e.pos).dot(enemy.right) * side >= 0.0);
        }
        // The ray to the enemy's centre clears the corner before the men
        // are level with its flank. Charging now would hit the front again.
        // Stay a turning radius outside the end until the files can turn in.
        let offset = enemy.hw + self.obbs[i].radius() + 3.0;
        if e.charge.is_some() || ahead <= 3.0 || side.abs() < offset {
            return None;
        }
        let to = o.pos + enemy.right * (side.signum() * offset);
        let leg = to - e.pos;
        let sweep = Obb::new((to + e.pos) * 0.5, leg.bearing(), e.width, leg.len() + e.depth);
        let blocked = self.grid.query_any(sweep.c, sweep.radius() + 60.0, |f| {
            let f = f as usize;
            f != i && f != j && self.formed_body(f) && sweep.gap(&self.obbs[f]) < 0.0
        });
        (!blocked).then_some(to)
    }

    /// A reserve may close the route once the first gate has been passed.
    /// Stay with the men and try a parallel file beside that reserve.
    fn evade_flank(&self, i: usize, fin: V2) -> Option<(V2, V2)> {
        let e = &self.els[i];
        // A pinned screen keeps its current leg. Use the same 5 cm tolerance
        // as movement's held_at, but count sideways progress too. A screen
        // turning at a gate must finish that leg before it can pick another.
        if e.act != Act::Evading || e.skirm_gate.is_some() || !self.fit_loose_screen(i)
            || e.melee_any || !e.contacts.is_empty() || !e.phs.last_march || e.phs.last_net.len() >= 0.05 {
            return None;
        }
        let path = fin - e.pos;
        if path.len() < 3.0 {
            return None;
        }
        // Only a friend at the screen can trigger the retry. A stationary
        // tick with a distant friend ahead says nothing about the opening.
        let (k, gap) = self.friend_across_way(i, fin)?;
        if gap > 0.25 || self.relief_passing(k) {
            return None;
        }
        let gate = self.round_flank(i, k, fin)?;
        let landing = gate + path;
        // A sidestep can brush the blocking friend's rear rank (round_flank).
        // Check the other formed lines and enemies along both legs and the
        // blocker too on the final leg. The lattice still holds all the men.
        for (from, to, block) in [(e.pos, gate, Some(k)), (gate, landing, None)] {
            let leg = to - from;
            let sweep = Obb::new((from + to) * 0.5, leg.bearing(), e.width, e.depth + leg.len());
            if sweep.corners().iter().any(|p| !self.terrain.in_bounds(*p))
                || self.terrain.traverse(from, to).iter().any(|&(x, y)| {
                    self.terrain.move_cost(self.terrain.center_of(x, y), e.kind, false, false, self.env.wet) >= 99.0
                })
            {
                return None;
            }
            let mut clear = true;
            self.grid.query(sweep.c, sweep.radius() + 60.0, |j| {
                let j = j as usize;
                let o = &self.els[j];
                if j != i && Some(j) != block && o.fighting() && !o.state.fleeing()
                    && (o.side != e.side || self.formed_body(j))
                    && sweep.gap(&self.obbs[j]) < 0.0 {
                    clear = false;
                }
            });
            if !clear {
                return None;
            }
        }
        Some((gate, landing))
    }

    /// Keep the frame with the men through evasion, re-forming and firing.
    /// Relief and ordered retirement retain their own passage rules.
    fn fit_loose_screen(&self, i: usize) -> bool {
        self.fit_screen_frame(i) && self.els[i].kind == Kind::Infantry
    }

    /// Mounted skirmishers share the physical fit, but retain their own
    /// attack routes, standoff and evasion decisions.
    pub(crate) fn fit_screen_frame(&self, i: usize) -> bool {
        let e = &self.els[i];
        self.tun.skirm_advance_k > 0.0 && self.tun.lattice_k >= 3.0
            && self.loose_men(i) && (self.missile_screen(i) || (self.tun.skirm_advance_k >= 2.0 && self.jav_horse_kind(i)))
            && !matches!(e.mode, Mode::Withdraw | Mode::Leave | Mode::Feint)
            && !self.relief_passing(i) && !e.state.fleeing()
    }

    /// A loose missile screen going out under its own skirmish order.
    /// Relief, retirement and evasion have their own passage rules.
    pub(crate) fn outward_screen(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.mode == Mode::Skirmish && e.act == Act::Moving && e.skirm_back.is_none() && self.fit_loose_screen(i)
    }

    /// (retire_round_k) A body falling back under orders whose way to its retirement point is crossed
    /// by a formed friendly line without an interval as wide as its front takes the way round the
    /// end of that line (Tuning::retire_round_k): two waypoints beside the end, before the line's
    /// front and past its rear.
    fn retire_round(&mut self, i: usize) {
        if self.tun.retire_round_k <= 0.0 {
            return;
        }
        let e = &self.els[i];
        if e.mode != Mode::Withdraw || e.state.fleeing() || !e.via.is_empty() || !self.formed_body(i) || self.passing_lines(i) || e.pos.dist(e.goal) < 3.0 {
            return;
        }
        let to = e.goal;
        if let Some((a, b)) = self.line_round(i, to) {
            let e = &mut self.els[i];
            e.via.push_back(a);
            e.via.push_back(b);
            let name = e.name.clone();
            self.event("retire_round", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name} retires round the end of its own line"));
        }
    }

    /// (retire_round_k) The two waypoints round the nearer end (by the whole way to `to`) of the
    /// formed friendly line across body `i`'s way to `to`, or None (no line across, the point not
    /// beyond the line, or neither end passable).
    pub(crate) fn line_round(&self, i: usize, to: V2) -> Option<(V2, V2)> {
        // the line is friends standing at their posts: a friend itself marching or falling back is
        // not a line to go round (the march's own rules keep the two apart)
        let standing = |j: usize| {
            let o = &self.els[j];
            !matches!(o.mode, Mode::Withdraw | Mode::Leave | Mode::Feint) && o.act != Act::Moving && !o.state.fleeing()
        };
        let (k, _) = self.friend_across_way(i, to)?;
        if !standing(k) {
            return None;
        }
        let e = &self.els[i];
        let d = to - e.pos;
        let len = d.len();
        let dir = d * (1.0 / len);
        let n = dir.perp();
        let ext = |o: &crate::geom::Obb, u: V2| o.right.dot(u).abs() * o.hw + o.fwd.dot(u).abs() * o.hd;
        let oa = self.obbs[i];
        // A loose screen turns along each leg. Its half-diagonal covers
        // the whole turn at either corner regardless of its initial facing.
        let (ra, rd) = if self.outward_screen(i) { (oa.radius(), oa.radius()) } else { (ext(&oa, n), ext(&oa, dir)) };
        // an interval narrower than the body's front is no way through (the drill passes a line only
        // through openings as wide as the passing body's front)
        let front = e.width;
        let side = e.side;
        let mut cand: Vec<usize> = Vec::new();
        self.grid.query(e.pos, oa.radius() + len + 300.0, |j| {
            let j = j as usize;
            if j != i && self.els[j].side == side && self.formed_body(j) && !self.passing_lines(j) && standing(j) && (self.obbs[j].c - e.pos).dot(dir) > 0.0 {
                cand.push(j);
            }
        });
        let mut line = vec![k];
        let mut grew = true;
        while grew {
            grew = false;
            for &j in &cand {
                if !line.contains(&j) && line.iter().any(|&m| self.obbs[m].gap(&self.obbs[j]) < front) {
                    line.push(j);
                    grew = true;
                }
            }
        }
        let (mut lo, mut hi, mut a0, mut a1) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
        for &m in &line {
            let o = &self.obbs[m];
            let rel = o.c - e.pos;
            let (cl, ca) = (rel.dot(n), rel.dot(dir));
            let (xl, xa) = (ext(o, n), ext(o, dir));
            lo = lo.min(cl - xl);
            hi = hi.max(cl + xl);
            a0 = a0.min(ca - xa);
            a1 = a1.max(ca + xa);
        }
        // the point must lie beyond the line (a place in the line itself is not gone round to)
        if len < a1 + rd {
            return None;
        }
        let mounted = matches!(e.kind, Kind::Cavalry);
        let mut best: Option<(f32, V2, V2)> = None;
        for lat in [hi + ra + 3.0, lo - ra - 3.0] {
            let a = e.pos + n * lat + dir * (a0 - rd - 3.0).max(0.0);
            let b = e.pos + n * lat + dir * (a1 + rd + 3.0);
            let mut ok = true;
            for p in [(e.pos + a) * 0.5, a, (a + b) * 0.5, b] {
                if self.terrain.move_cost(p, e.kind, false, mounted, self.env.wet) >= 99.0 {
                    ok = false;
                    break;
                }
            }
            if ok {
                for p in [a, b] {
                    let bx = crate::geom::Obb::new(p, e.facing, e.width, e.depth);
                    self.grid.query(p, oa.radius() + 60.0, |j| {
                        let j = j as usize;
                        if j != i && self.els[j].side == side && self.formed_body(j) && !self.passing_lines(j) && bx.gap(&self.obbs[j]) < 0.0 {
                            ok = false;
                        }
                    });
                }
            }
            if !ok {
                continue;
            }
            let l = e.pos.dist(a) + a.dist(b) + b.dist(to);
            if best.map(|x| l < x.0).unwrap_or(true) {
                best = Some((l, a, b));
            }
        }
        best.map(|x| (x.1, x.2))
    }

    /// (sup_mutual_k) Friend `k`, marching, has body `i` standing across its own way (to the next
    /// point of its route, else its waypoint, else its goal): `i` is not behind `k` but before it,
    /// and halting there holds both for good. The two-body case of sup_cycle_k's ring, with the
    /// friend held by the march's own block rather than by a halt.
    pub(crate) fn mutual_block(&self, i: usize, k: usize) -> bool {
        if self.tun.sup_mutual_k <= 0.0 {
            return false;
        }
        let ek = &self.els[k];
        if ek.act != Act::Moving || ek.sup_hold || ek.state.fleeing() {
            return false;
        }
        let tk = ek.route.front().or(ek.via.front()).copied().unwrap_or(ek.goal);
        self.friend_across_way(k, tk).map(|(m, _)| m == i).unwrap_or(false)
    }

    /// (sup_hold_k) The nearest formed friend standing across body `i`'s way to `to`, and the gap
    /// to it: a friend ahead along the way whose footprint overlaps `i`'s on the axis across the way
    /// (the footprint swept toward `to` would meet it; bodies passing each other's lines in a
    /// relief go through the intervals and do not count).
    pub(crate) fn friend_across_way(&self, i: usize, to: V2) -> Option<(usize, f32)> {
        let e = &self.els[i];
        let d = to - e.pos;
        let len = d.len();
        if len < 1e-3 {
            return None;
        }
        let dir = d * (1.0 / len);
        let n = dir.perp();
        let ext = |o: &crate::geom::Obb| o.right.dot(n).abs() * o.hw + o.fwd.dot(n).abs() * o.hd;
        let oa = &self.obbs[i];
        let ra = ext(oa);
        let side = e.side;
        let mut best: Option<(usize, f32)> = None;
        self.grid.query(e.pos, oa.radius() + len + 60.0, |k| {
            let k = k as usize;
            if k == i || self.els[k].side != side || !self.formed_body(k) || self.passing_lines(k) {
                return;
            }
            let ob = &self.obbs[k];
            let rel = ob.c - e.pos;
            if rel.dot(dir) <= 0.0 || rel.dot(n).abs() >= ra + ext(ob) {
                return;
            }
            let gap = oa.gap(ob).max(0.0);
            if gap <= len && best.map(|b| gap < b.1).unwrap_or(true) {
                best = Some((k, gap));
            }
        });
        best
    }

    /// (front_k, charge_screen_k) The formed friend standing across the line from body `i`'s centre
    /// to enemy `j`'s centre nearest to `i`, if any.
    pub(crate) fn screening_friend(&self, i: usize, j: usize) -> Option<usize> {
        self.screening_friend_where(i, j, |_| true)
    }

    fn screening_friend_where(&self, i: usize, j: usize, eligible: impl Fn(usize) -> bool) -> Option<usize> {
        let (a, b) = (self.els[i].pos, self.els[j].pos);
        let side = self.els[i].side;
        let mid = (a + b) * 0.5;
        let r = a.dist(b) * 0.5 + 30.0;
        let mut hit: Option<(usize, f32)> = None;
        self.grid.query(mid, r, |k| {
            let k = k as usize;
            if k == i || k == j {
                return;
            }
            let o = &self.els[k];
            if o.side != side || !o.fighting() || self.reg.formations[o.form].file_w >= 2.0 || !eligible(k) {
                return;
            }
            // segment a-b against the friend's box (in its frame)
            let (u0, v0) = self.obbs[k].local(a);
            let (u1, v1) = self.obbs[k].local(b);
            let (hw, hd) = (0.5 * o.width, 0.5 * o.depth.max(1.0));
            let mut t0 = 0.0f32;
            let mut t1 = 1.0f32;
            for (p0, p1, h) in [(u0, u1, hw), (v0, v1, hd)] {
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
            if hit.map(|h| t0 < h.1).unwrap_or(true) {
                hit = Some((k, t0));
            }
        });
        hit.map(|h| h.0)
    }

    /// (limber_k) Guns limber to move and unlimber to fire: a battery with ground to cover limbers
    /// when moving limbered saves more than the two changes cost -- d (1/v_unlimbered - 1/v_limbered)
    /// > t_limber + t_unlimber, speeds from the formations (`speed`, the battery's handspike crawl
    /// floored at 5% of a walk as in movement) and times from `form_change_s` -- and unlimbers
    /// into its ordered formation once it has arrived or must fire.
    fn limber_choice(&mut self, i: usize) {
        let e = &self.els[i];
        if !matches!(e.kind, Kind::Artillery) || e.form_left != 0.0 || e.state.fleeing() || e.melee_any {
            return;
        }
        let Some(lim) = self.reg.formation("limbered") else { return };
        let base = e.base_form;
        if base == lim || !self.reg.unit_formations[e.ut].contains(&lim) {
            return;
        }
        let moving = matches!(e.act, Act::Moving) && (e.target.is_none() || self.tun.limber_fix_k > 0.0);
        let d = e.pos.dist(e.via.front().copied().unwrap_or(e.goal));
        let want = if e.form == base && moving {
            let vb = self.reg.formations[base].speed.max(0.05);
            let vl = self.reg.formations[lim].speed.max(0.05);
            let t = self.form_change_s(i, lim) + self.form_change_s(i, base);
            if d / self.reg.unit_types[e.ut].walk.max(0.1) * (1.0 / vb - 1.0 / vl) > t { Some(lim) } else { None }
        } else if e.form == lim && (!moving || d < 3.0) {
            Some(base)
        } else {
            None
        };
        if let Some(f) = want {
            let e = &mut self.els[i];
            e.form_target = f;
            e.form_left = -1.0;
        }
    }

    /// (pursuit_gate_k) A pursuit begun now would be called off at once by the pursuit stop in
    /// `decide`: a fresh, formed enemy within 60 m (horse) / 90 m (foot), exhausted men, blown
    /// horses.
    pub(crate) fn pursuit_halted(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.fatigue > 0.85 || e.blown > 0.95 || self.fresh_line_at(i, self.obb_of(i))
    }

    /// A rout can be followed as part of an attack only if orders allow it.
    /// Disobedience is rolled separately in `decide`.
    pub(crate) fn may_follow_rout(&self, i: usize, quarry: usize) -> bool {
        let e = &self.els[i];
        let never = matches!(self.cmds[e.cmd].doctrine.pursuit, Some(crate::scenario::PursuitPolicy::Never));
        !self.told_not_to_pursue(i) && (e.pursue_ok || !never) && !self.pursuit_start_blocked(i, quarry)
    }

    /// A bolting elephant still scatters horses (Polybius 15.12.2–6).
    /// The close-threat exception in decide_attack lets them fight when
    /// caught. It does not make the beast a quarry for voluntary pursuit.
    fn shuns_quarry(&self, i: usize, quarry: usize) -> bool {
        self.tun.cav_shun_eleph > 0.0 && self.els[i].kind == Kind::Cavalry && self.els[quarry].kind == Kind::Elephant
    }

    /// The same limits apply whether a body sees a fugitive or breaks its
    /// own opponent just short of contact. Army pursuit has its own recall rule.
    fn pursuit_start_blocked(&self, i: usize, quarry: usize) -> bool {
        let e = &self.els[i];
        // Until back at its station a spent body cannot reset its origin
        // and resume the same pursuit. Nor does one retiring on orders turn.
        (e.pursue_spent && (self.tun.pursuit_anchor_k > 0.0 || self.tun.pursuit_gate_k > 0.0))
            || (self.tun.retire_k > 0.0 && matches!(e.mode, Mode::Withdraw | Mode::Leave))
            || self.shuns_quarry(i, quarry)
            || (self.tun.refuge_safe_k > 0.0 && self.in_own_refuge(quarry))
            || (self.tun.pursuit_gate_k > 0.0 && self.pursuit_halted(i))
            || self.pursuit_step_blocked(i, quarry, false)
    }

    /// Horse just outside the check distance can otherwise start a chase, cross
    /// it in one stride, turn back to orders and immediately start again.
    fn pursuit_step_blocked(&self, i: usize, quarry: usize, army: bool) -> bool {
        if self.tun.pursuit_gate_k <= 0.0 || self.els[i].kind != Kind::Cavalry {
            return false;
        }
        let mut next = self.obb_of(i);
        next.c += self.cavalry_pursuit_step(i, quarry, army);
        self.fresh_line_at(i, next)
    }

    fn fresh_line_at(&self, i: usize, me: Obb) -> bool {
        let e = &self.els[i];
        let r = if matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) { 60.0 } else { 90.0 };
        // The grid pads for the other body's radius only. A rider's check
        // must also cover its own footprint and a gap along both box axes,
        // even if the next stride puts the line in another grid cell.
        let search = if e.kind == Kind::Cavalry && self.tun.pursuit_gate_k > 0.0 {
            me.radius() + std::f32::consts::SQRT_2 * r
        } else { r };
        self.grid.query_any(me.c, search, |id| {
            let o = &self.els[id as usize];
            o.side != e.side && o.active() && !o.state.fleeing() && o.cohesion > 0.55 && o.morale > 0.45 && self.obb_of(id as usize).gap(&me) < r
        })
    }

    /// How far body `p` pursues from where it set out: an ordered (limited) pursuit 500 m, a free
    /// or disobedient one 1800 m (the pursuit limits of the pursuit code above).
    pub(crate) fn pursuit_limit(&self, p: usize) -> f32 {
        let e = &self.els[p];
        // (recall_k) a beaten army is ridden down until dark only once none of it still fights
        if e.army_pursuit && !(self.tun.recall_k > 0.0 && self.foe_fighting(e.side)) {
            return f32::INFINITY;
        }
        // (wing_pursuit_k) horse driving off beaten horse: as far as its horses last
        if self.wing_pursuit(p) {
            return f32::INFINITY;
        }
        let free = matches!(self.cmds[e.cmd].doctrine.pursuit, Some(crate::scenario::PursuitPolicy::Free));
        if e.pursue_ok && !free { 500.0 } else { 1800.0 }
    }

    /// (eleph_open_k) The bearing a maddened beast `i` bolts on, running from the pain (`away`):
    /// of the bearings within a right angle of `away`, in steps of 15 degrees, the one nearest to
    /// it along which its own width of ground is clear of every formed body, friend or foe, for
    /// the 100 m of a rampage step (movement.rs `Act::Rampage`). A panicking animal runs where it
    /// can run: from the trumpets and the missiles, round a wall of men and onto the open ground
    /// on the wings. With no clear way, None: it goes straight back through whatever stands there.
    /// Polybius 15.12.2 [V]: at the Roman trumpets "some of the animals took fright and at once
    /// turned tail and rushed back upon the Numidians" (the Carthaginian left-wing horse);
    /// 15.12.4, others bolted through the lanes or out to the flank; Livy 30.33.13-16: the beasts
    /// on the left turned on the Moors and Numidians, others, driven out of the lanes, onto the
    /// Carthaginian horse of the right wing. Arrian 5.17.5-7 (Hydaspes): hemmed in by the horse
    /// all round, with no open ground, they trampled their own men.
    pub(crate) fn eleph_open_bearing(&self, i: usize, away: f32) -> Option<f32> {
        let e = &self.els[i];
        let (pos, side, w) = (e.pos, e.side, e.width.max(4.0));
        let run = 100.0f32;
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(pos, run + 60.0, |j| nb.push(j));
        let step = 15.0f32.to_radians();
        for k in 0..=6 {
            for sgn in [1.0f32, -1.0] {
                if k == 0 && sgn < 0.0 {
                    continue;
                }
                let b = away + sgn * k as f32 * step;
                let dir = V2::from_bearing(b);
                let lane = crate::geom::Obb::new(pos + dir * (0.5 * run + 0.5 * e.depth), b, w, run);
                let blocked = nb.iter().any(|&j| {
                    let j = j as usize;
                    let o = &self.els[j];
                    j != i && o.active() && !o.state.fleeing() && !(o.side == side && o.kind == Kind::Elephant) && lane.gap(&self.obbs[j]) < 0.0
                });
                if !blocked {
                    return Some(b);
                }
            }
        }
        None
    }

    /// (wing_pursuit_k) Is body `p` horse on an ordered pursuit of beaten horse: its quarry a
    /// fleeing mounted body whose command is beaten (half its men in flight or gone, the
    /// recall's and the scenario triggers' measure)? Such a pursuit has no ordered distance: it
    /// runs while the horses last (Xenophon Hell. 5.3.1-2; Polybius 15.12.6, 15.14.7).
    pub(crate) fn wing_pursuit(&self, p: usize) -> bool {
        if self.tun.wing_pursuit_k <= 0.0 {
            return false;
        }
        let e = &self.els[p];
        if !e.pursue_ok || e.army_pursuit || !matches!(e.kind, Kind::Cavalry | Kind::Chariot) {
            return false;
        }
        // the commander's own order to pursue (`pursue: true`), not a doctrine's follow-up
        if self.cmds[e.cmd].order.is_none() || self.cmds[e.cmd].distributed_pursue != Some(true) {
            return false;
        }
        let Some(t) = e.charge else { return false };
        let o = &self.els[t as usize];
        o.side != e.side && o.state.fleeing() && matches!(o.kind, Kind::Cavalry | Kind::Chariot) && self.cmd_beaten_frac(o.cmd) >= 0.5
    }

    /// (front_k) The bearing a formed body standing on front `home` turns to for a real threat, if
    /// any: an enemy within charge distance of it, one that can reach it while it turns
    /// (gap < reach + v_close x t_turn), or fire it can answer; horse only when it comes on faster
    /// than its own walk. Only threats within the old Hold sector (1.6 rad of the front, 250 m) and
    /// not already across its own frontage (that one it meets on its front). The most urgent wins.
    /// (line_keep_k) Enemy `j` stands across the front of a formed friend `k` of the same line:
    /// `k`'s flank abuts body `i` (gap < 5 m, a man's interval plus the slack of the dressing) and
    /// it faces as `i`'s standing front does (within 0.8 rad). The neighbour meets that enemy on its
    /// own front; `i` keeps its front. In a held line each file faces its own front and relies on
    /// its neighbour's shield to cover its open side (Thuc. 5.71.1); facing movements are drill
    /// commands executed by the whole unit on the word of command, not by one part of a line on
    /// its own (Asclepiodotus 10.1-4; Arrian, Tactica 21), and the line's order is to keep its
    /// place and not leave the ranks ("ordinem servate", Maurice, Strategikon 12.B.16). The
    /// English at Hastings stood so close that the dead could hardly fall (William of Poitiers
    /// 2.21-22): a block does not turn its back on the Normans in front to face the men fighting
    /// the block beside it.
    fn neighbour_fronts(&self, i: usize, j: usize, home: f32, nb: &[u32]) -> bool {
        let e = &self.els[i];
        let o = &self.els[j];
        nb.iter().any(|&k| {
            let k = k as usize;
            if k == i || self.els[k].side != e.side || !self.formed_body(k) || self.els[k].state.fleeing() {
                return false;
            }
            let f = &self.els[k];
            if wrap_angle(f.facing - home).abs() > 0.8 || self.obbs[i].gap(&self.obbs[k]) > 5.0 {
                return false;
            }
            let fw = V2::from_bearing(f.facing);
            let rel = o.pos - f.pos;
            rel.dot(fw) > 0.0 && rel.dot(fw.perp()).abs() <= 0.5 * (f.width + o.width)
        })
    }

    // A diagonal approach may already be covered two or more bodies down
    // the line. Extend only through formed troops standing abreast on Hold.
    // Stop at an open interval, using the same 5 m slack as neighbour_fronts.
    fn held_frontage(&self, i: usize, home: f32, nb: &[u32]) -> (f32, f32) {
        let e = &self.els[i];
        let front = V2::from_bearing(home);
        let right = front.perp();
        let mut span = (-0.5 * e.width, 0.5 * e.width);
        loop {
            let before = span;
            for &k in nb {
                let k = k as usize;
                let f = &self.els[k];
                if k == i || f.side != e.side || f.mode != Mode::Hold || !self.formed_body(k)
                    || !matches!(f.act, Act::Idle | Act::Firing | Act::Melee | Act::Lull)
                    || wrap_angle(f.facing - home).abs() > 0.8 {
                    continue;
                }
                let d = f.pos - e.pos;
                if d.dot(front).abs() >= 0.5 * (e.depth + f.depth) {
                    continue;
                }
                let x = d.dot(right);
                let r = self.obbs[k].proj_extent(right);
                if x - r <= span.1 + 5.0 && x + r >= span.0 - 5.0 {
                    span = (span.0.min(x - r), span.1.max(x + r));
                }
            }
            if span == before {
                return span;
            }
        }
    }

    /// (turn_commit_k) Set a holding body's front to `want`, unless it turned to another front less
    /// than the wheel's time plus TURN_DRESS_S ago (see Tuning::turn_commit_k).
    fn commit_front(&mut self, i: usize, want: f32) {
        let e = &self.els[i];
        let cur = e.goal_facing;
        if wrap_angle(want - cur).abs() < 0.02 {
            self.els[i].goal_facing = want;
            return;
        }
        if self.t < e.front_lock_t {
            return;
        }
        let wheel_s = wrap_angle(want - e.facing).abs() / self.turn_rate(i).max(1e-3);
        let e = &mut self.els[i];
        e.goal_facing = want;
        e.front_lock_t = self.t + wheel_s + TURN_DRESS_S;
    }

    fn front_threat(&self, i: usize, home: f32) -> Option<f32> {
        let e = &self.els[i];
        let (pos, side, width) = (e.pos, e.side, e.width);
        let turn = self.turn_rate(i).max(1e-3);
        let reply_range = self.max_range(i);
        let hf = V2::from_bearing(home);
        let mut frontage = None;
        let mut best: Option<(f32, f32)> = None;
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(pos, 400.0, |j| nb.push(j));
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if o.side == side || !o.active() || o.state.fleeing() || matches!(o.kind, Kind::Artillery | Kind::Engine) {
                continue;
            }
            let gap = self.obbs[i].gap(&self.obbs[j]).max(0.0);
            if gap > 250.0 {
                continue;
            }
            let rel = o.pos - pos;
            // across its own front: met on the standing front
            if rel.dot(hf) > 0.0 && rel.dot(hf.perp()).abs() <= 0.5 * (width + o.width) {
                continue;
            }
            let b = match self.square_to(i, j) {
                Some((sb, _, _)) if self.tun.line_face_k > 0.0 => sb,
                _ => rel.bearing(),
            };
            if wrap_angle(b - home).abs() >= 1.6 {
                continue;
            }
            // screened: a formed friend stands across the way between them (the enemy must go
            // through or round it first) -- the neighbour in line covers that side
            if self.screened(i, j) {
                continue;
            }
            if self.tun.line_keep_k > 0.0 && self.neighbour_fronts(i, j, home, &nb) {
                continue;
            }
            let horse = matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
            let v_close = o.vel.dot((pos - o.pos).norm()).max(0.0);
            let coming = if horse { v_close > self.reg.unit_types[o.ut].walk } else { v_close > 0.3 };
            let charge_r = if horse { self.tun.cav_charge_dist } else { self.tun.inf_charge_dist };
            // (turn_commit_k) the turn reckoned from the standing front, not this tick's facing
            let from = if self.tun.turn_commit_k > 0.0 { home } else { e.facing };
            let t_turn = wrap_angle(b - from).abs() / turn;
            let fire = self.answerable_fire_range(reply_range, j, gap);
            let reach = (if coming { charge_r + v_close * t_turn } else { 0.0 }).max(self.tun.inf_charge_dist).max(fire);
            let score = gap - reach;
            if score < 0.0 && best.map(|x| score < x.0).unwrap_or(true) {
                if self.tun.line_keep_k > 0.0 && e.mode == Mode::Hold && self.formed_body(i) && rel.dot(hf) > 0.0 {
                    let (lo, hi) = *frontage.get_or_insert_with(|| self.held_frontage(i, home, &nb));
                    let x = rel.dot(hf.perp());
                    if lo <= x && x <= hi {
                        continue;
                    }
                }
                best = Some((score, b));
            }
        }
        best.map(|x| x.1)
    }

    /// The nearest fighting element of the enemy command this element's command was ordered to
    /// attack by name, within `range` m.
    fn ordered_target_el(&self, i: usize, range: f32) -> Option<usize> {
        let cmd = &self.cmds[self.els[i].cmd];
        let (tc, kind) = cmd.distributed_foe?;
        if cmd.order.is_none() || self.leave_beaten_foe(tc, kind, cmd.distributed_pursue) {
            return None;
        }
        let pos = self.els[i].pos;
        self.cmds[tc]
            .all_elements
            .iter()
            .copied()
            .filter(|&k| self.els[k].fighting() && self.els[k].side != self.els[i].side)
            .map(|k| (k, self.els[k].pos.dist(pos)))
            .filter(|&(_, d)| d < range)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// (relief_k) The nearest formed foot body of `i`'s own command standing between `i` and enemy
    /// `j` across `i`'s frontage, when `i` is formed foot of a line-relief doctrine.
    pub(crate) fn covering_friend(&self, i: usize, j: usize) -> Option<usize> {
        let e = &self.els[i];
        if e.kind != Kind::Infantry || self.cmds[e.cmd].doctrine.relief != Some(true) || self.reg.formations[e.form].file_w >= 2.0 {
            return None;
        }
        let to = self.els[j].pos - e.pos;
        let dist = to.len();
        let ax = to.norm();
        let mut best: Option<(usize, f32)> = None;
        for &k in &self.cmds[e.cmd].elements {
            if k == i {
                continue;
            }
            let o = &self.els[k];
            if !o.fighting() || o.kind != Kind::Infantry || o.mode == Mode::Withdraw || o.relief_back.is_some() || self.reg.formations[o.form].file_w >= 2.0 {
                continue;
            }
            // (relief_beaten_k) a front body that has failed -- wavering, or stalled short of the
            // enemy -- out of hand contact and not in a lull covers nobody: the line behind comes up
            // and takes over the fight
            if self.tun.relief_beaten_k > 0.0 && !o.melee_any && o.lull_left <= 0.0 && (o.state == MState::Wavering || o.stalled) {
                continue;
            }
            // a body of a line drawn up ahead of it (not a neighbour of its own line that has got
            // ahead), or anyone ahead once it has been relieved
            if !(e.relieved || e.deployed_ahead(o)) {
                continue;
            }
            let rel = o.pos - e.pos;
            let along = rel.dot(ax);
            // a body standing behind an interval is covered too: each front body covers half an
            // interval as wide as its own front on either side (the quincunx, intervals equal to the
            // maniple's front, Polybius 15.9.7; "gaps covered by deterrence", Sabin p. 15; cf.
            // flank_interval)
            if along < 0.5 * (e.depth + o.depth) || along >= dist || rel.dot(ax.perp()).abs() >= 0.5 * e.width + o.width {
                continue;
            }
            if best.map(|(_, a)| along < a).unwrap_or(true) {
                best = Some((k, along));
            }
        }
        // ... and only if that line has intervals to come up through: an interval at least half the
        // supporting body's front, as the line was drawn up (files close from open order, 6 ft a man, to close order, 3 ft:
        // Polybius 18.30.6-8). With the intervals closed up the lines are one deep mass and the rear
        // ranks lean on the front instead ("placing the maniples closer together than was formerly the
        // usage", Cannae, Polybius 3.113.3; the weight of the legions, 3.115)
        let (k, _) = best?;
        (self.interval_beside(k) >= 0.5 * e.width).then_some(k)
    }

    /// (relief_k) The interval at which body `k` was drawn up in its line: the narrower of the lateral
    /// gaps to the nearest formed foot of its side drawn up in the same line (deployment positions,
    /// along k's deployed front); infinite if it stood alone.
    pub(crate) fn interval_beside(&self, k: usize) -> f32 {
        let o = &self.els[k];
        let ax = V2::from_bearing(o.dface);
        let (mut left, mut right) = (f32::INFINITY, f32::INFINITY);
        for (m, n) in self.els.iter().enumerate() {
            if m == k || n.side != o.side || n.kind != Kind::Infantry || self.reg.formations[n.base_form].file_w >= 2.0 {
                continue;
            }
            let rel = n.dpos - o.dpos;
            if rel.dot(ax).abs() >= 0.5 * (n.depth + o.depth) {
                continue;
            }
            let lat = rel.dot(ax.perp());
            let gap = lat.abs() - 0.5 * (n.width + o.width);
            if lat > 0.0 {
                right = right.min(gap);
            } else {
                left = left.min(gap);
            }
        }
        left.min(right)
    }

    /// (pedem_k) Body i gave ground before hedge w (combat.rs pedem_referre): while w still holds it
    /// off (pedem_hedge) and stands within reach of it -- the hedge's own reach plus the step it
    /// takes in a tick at its walk -- it stands, faced to w, at the points' length. When the hedge
    /// comes apart, turns away or falls back it is free again (Plut. Aem. 20.7-9: the Romans went
    /// in where the phalanx opened). Only for bodies sent to attack; a holding body stands anyway.
    fn pedem_hold(&mut self, i: usize) -> bool {
        let Some(w) = self.els[i].pedem else { return false };
        let w = w as usize;
        let e = &self.els[i];
        // (retire_face_k) a body falling back under orders keeps the mark while the points that held it
        // are within their charge of it (inf_charge_dist), so it goes on stepping back facing them
        // (movement.rs); it faces about once they are farther, or no longer a hedge
        if self.tun.retire_face_k > 0.0 && e.mode == Mode::Withdraw && !e.state.fleeing() {
            if !self.pedem_hedge(i, w) || self.obbs[i].gap(&self.obbs[w]) > self.tun.inf_charge_dist {
                self.els[i].pedem = None;
            }
            return false;
        }
        if self.tun.pedem_k <= 0.0 || e.mode != Mode::Attack || e.state.fleeing() || !self.pedem_hedge(i, w) {
            self.els[i].pedem = None;
            return false;
        }
        let o = &self.els[w];
        let reach = self.reg.unit_types[o.ut].reach + self.reg.unit_types[o.ut].walk * 1.44 * self.dt;
        if self.obbs[i].gap(&self.obbs[w]) > reach {
            self.els[i].pedem = None;
            return false;
        }
        let to = (o.pos - e.pos).bearing();
        let e = &mut self.els[i];
        e.act = Act::Idle;
        e.charge = None;
        e.goal = e.pos;
        e.goal_facing = to;
        true
    }

    /// A support in a deep mass cannot wheel through its own engaged line
    /// to take up a distant fight off the axis of its assigned attack.
    /// With open intervals, covering_friend still sets the relief station.
    fn screened_relief_fight(&self, i: usize, j: usize, gap: f32) -> bool {
        let (e, o) = (&self.els[i], &self.els[j]);
        if gap < FLANK_THREAT_M || gap >= e.engage_r || e.kind != Kind::Infantry || e.mode != Mode::Attack
            || self.tun.charge_screen_k <= 0.0 || self.tun.relief_k <= 0.0 || self.cmds[e.cmd].doctrine.relief != Some(true)
            || !matches!(e.style, AttackStyle::Shock | AttackStyle::FireThenCharge) || !self.formed_body(i)
            || e.seek_flanks || !e.via.is_empty() || e.charge.is_some() || e.melee_any || e.relief_for.is_some()
            || o.charge == Some(i as u32) || o.vel.dot((e.pos - o.pos).norm()) > 0.5 || gap <= self.max_range(j)
            || wrap_angle((o.pos - e.pos).bearing() - e.axis).abs() <= std::f32::consts::FRAC_PI_4
        {
            return false;
        }
        let Some((foe, crate::scenario::OrderKind::Attack)) = self.cmds[e.cmd].distributed_foe else { return false };
        if self.cmds[foe].all_elements.contains(&j) || self.ordered_target_el(i, f32::MAX).is_none() {
            return false;
        }
        // Perception refreshes contact lists in element order. Use this tick's
        // footprints so a first contact counts whichever side is surveyed first.
        self.cmds[e.cmd].elements.iter().any(|&k| {
            let f = &self.els[k];
            f.kind == Kind::Infantry && e.deployed_ahead(f) && self.formed_body(k)
                && f.mode != Mode::Withdraw && !self.passing_lines(k)
                && !self.obbs[k].surely_apart_obb(&self.obbs[j], 2.5) && self.obbs[k].gap(&self.obbs[j]) < 2.5
                && self.obbs[k].seg_span(e.pos, o.pos).is_some()
        }) && self.covering_friend(i, j).is_none()
    }

    /// A friend fighting behind the advance can block a charge at its
    /// opponent without blocking the march to our station. Exclude that
    /// fight when picking a target, so another threat can still take priority.
    fn screened_fight_behind(&self, i: usize, j: usize) -> bool {
        let (e, o) = (&self.els[i], &self.els[j]);
        if self.tun.charge_screen_k <= 0.0 || e.kind != Kind::Infantry || e.mode != Mode::Attack
            || !matches!(e.style, AttackStyle::Shock | AttackStyle::FireThenCharge) || !self.formed_body(i)
            || self.cmds[e.cmd].distributed_foe.is_some() || self.cmds[e.cmd].doctrine.relief == Some(true)
            || !e.via.is_empty() || e.charge.is_some() || e.melee_any || !e.contacts.is_empty()
            || o.contacts.is_empty() || o.charge == Some(i as u32) || o.target == Some(i as u32)
        {
            return false;
        }
        let leg = e.slot - e.pos;
        // Use the whole frontage, not just a centre lying behind our flank.
        let behind = |k: usize| (self.els[k].pos - e.pos).dot(leg) + self.obbs[k].proj_extent(leg) < 0.0;
        // A closer support may also cross the sight line. Look for the
        // screen in contact before selecting the nearest qualifying body.
        leg.len2() > e.engage_r * e.engage_r && behind(j)
            && self.screening_friend_where(i, j, |k| behind(k) && o.contacts.iter().any(|c| c.0 as usize == k)).is_some()
    }

    /// Horse sent to a distant point need not turn back for an idle enemy
    /// they are already leaving behind. Use the delivered station and named
    /// foe, since the next order may still be with the leader.
    fn riding_past(&self, i: usize, j: usize, gap: f32, reach: f32) -> bool {
        let (e, o) = (&self.els[i], &self.els[j]);
        if e.kind != Kind::Cavalry || e.style != AttackStyle::Shock || e.mode != Mode::Attack
            || self.cmds[e.cmd].distributed_foe.is_some() || !e.via.is_empty()
            || e.charge.is_some() || e.melee_any || !e.contacts.is_empty()
            || o.mode != Mode::Hold || o.act != Act::Idle || o.vel.len() >= 0.1
            || o.charge.is_some() || o.target.is_some()
        {
            return false;
        }
        let leg = e.slot - e.pos;
        // Preserve the close threat and wheel clearance of a named attack,
        // and any enemy that can already fire on the passing riders.
        leg.len2() > reach * reach && (o.pos - e.pos).dot(leg) <= 0.0
            && gap > 60.0 + self.obbs[i].radius() && gap > self.max_range(j)
    }

    /// A missile screen can retire several times without routing. Following
    /// each retirement as a fresh advance would carry formed foot arbitrarily
    /// far past the ground it was sent to take. Keep the reach of the
    /// delivered station even while the screen pauses between withdrawals.
    fn screen_beyond_objective(&self, i: usize, j: usize, gap: f32) -> bool {
        let (e, o) = (&self.els[i], &self.els[j]);
        if gap < 80.0 || e.kind != Kind::Infantry || e.mode != Mode::Attack || e.style == AttackStyle::Skirmish
            || self.cmds[e.cmd].distributed_foe.is_some() || !e.via.is_empty()
            || e.charge.is_some() || e.melee_any || !e.contacts.is_empty()
            || o.charge == Some(i as u32) || o.target == Some(i as u32) || o.ordered_assault
            || !self.formed_body(i) || !self.missile_screen(j)
        {
            return false;
        }
        // Intercept troops on the way to the station. Only decline an
        // approach that takes us farther away from it.
        (e.slot - e.pos).dot(o.pos - e.pos) <= 0.0
            && Obb::new(e.slot, e.axis, e.width, e.depth).gap(&self.obbs[j]) >= e.engage_r
    }

    /// Judge a halt from the footprint the battery will have once deployed
    /// and facing the other body. The deeper travel formation can put the
    /// same two centres inside the engagement radius on the march and outside
    /// it at the halt, causing endless formation changes (Austerlitz #220).
    fn deployment_gap(&self, i: usize, j: usize, gap: f32) -> f32 {
        let e = &self.els[i];
        if e.kind != Kind::Artillery || self.tun.limber_k <= 0.0 || self.reg.formations[e.base_form].limbered
            || !matches!(e.style, AttackStyle::Fire | AttackStyle::Skirmish)
        {
            return gap;
        }
        let (width, depth) = self.battery_dims(e, e.base_form);
        let other = &self.obbs[j];
        Obb::new(e.pos, (other.c - e.pos).bearing(), width, depth).gap(other).max(0.0)
    }

    fn decide_attack(&mut self, i: usize, rng: &mut crate::rng::Rng) {
        let previous = self.els[i].eng_tgt.take();
        let kind = self.els[i].kind;
        let st = self.els[i].state;
        // (lull_hold_k) in a bout's lull foot keeps the safety distance it stepped back to
        if self.tun.lull_hold_k > 0.0 && kind == Kind::Infantry && self.els[i].lull_left > 0.0 && !self.els[i].melee_any && !st.fleeing() {
            let e = &mut self.els[i];
            e.charge = None;
            e.act = Act::Lull;
            return;
        }
        // (resupply) missile men sent to shoot who have emptied their quivers go back to the carts
        // (camels) for a fresh load, then come on again (Tuning::resupply). Only those ordered to
        // shoot: men sent in to fight hand to hand when their arrows are spent (Agincourt) do not.
        if self.resupply_due(i) && matches!(self.els[i].style, AttackStyle::Fire | AttackStyle::Skirmish) && matches!(st, MState::Steady | MState::Shaken) && !self.els[i].melee_any {
            let sp = self.els[i].supply_at.unwrap();
            let near = self.els[i].nearest_enemy;
            // they go back in loose order, through the intervals of their own lines, as skirmishers
            // fall back through the line (Polybius 15.9.9: the velites through the lanes)
            let loose = self.reg.unit_formations[self.els[i].ut].iter().copied().find(|&f| self.reg.formations[f].file_w >= 2.0);
            if let Some(lf) = loose {
                let e = &mut self.els[i];
                if e.form != lf && e.form_target != lf && e.form_left <= 0.0 {
                    e.form_target = lf;
                    e.form_left = -1.0;
                }
            }
            let e = &mut self.els[i];
            e.charge = None;
            e.clear_waypoints();
            if e.pos.dist(sp) > 20.0 {
                e.act = Act::Moving;
                e.goal = sp;
            } else {
                e.act = Act::Idle;
                e.goal = e.pos;
                if let Some((j, _)) = near {
                    let jp = self.els[j as usize].pos;
                    let e = &mut self.els[i];
                    e.goal_facing = (jp - e.pos).bearing();
                }
            }
            return;
        }
        let engage_r = if matches!(kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) { self.els[i].engage_r.max(600.0) } else { self.els[i].engage_r };
        // choose enemy to close with
        // formed troops close with the enemy to their front; fall back to whoever is nearest
        // (cav_shun_eleph) horsemen do not choose a quarry among or beside the enemy's elephants:
        // the horses will not go near them (Arrian 5.11.4; 5.16.2: Alexander would not attack the
        // centre where the elephants stood but rode against the wing), so a rider picks what he can
        // reach; whatever is already upon him (< 80 m) he fights regardless
        let shun_r = self.tun.cav_shun_eleph;
        let my_side = self.els[i].side;
        let shunned = |j: usize| -> bool {
            if shun_r <= 0.0 || kind != Kind::Cavalry {
                return false;
            }
            if self.els[j].kind == Kind::Elephant {
                return true;
            }
            self.els.iter().enumerate().any(|(k, o)| o.kind == Kind::Elephant && o.side != my_side && o.fighting() && self.obbs[k].gap(&self.obbs[j]) < shun_r)
        };
        // (pursuit_anchor_k) a fleeing body near it is not an enemy upon it: following it is a
        // pursuit, under the pursuit rules and their limit, unless it is in hand contact
        let chase_is_pursuit = self.tun.pursuit_anchor_k > 0.0;
        // A shrinking frontage can move an edge centimetres past the
        // engagement boundary without either centre moving. Keep an existing
        // halt within the march's 3 m arrival tolerance only for the same
        // visible opponent. First acquisition and the separate stop distance
        // below still use their original limits.
        let e = &self.els[i];
        let halted_on = previous.filter(|&j| e.kind == Kind::Artillery && self.tun.limber_k > 0.0
            && !self.reg.formations[e.base_form].limbered && e.mode == Mode::Attack && e.style == AttackStyle::Fire
            && e.act == Act::Firing && e.target == Some(j) && e.via.is_empty() && e.pos.dist(e.goal) < 3.0);
        let pick = |c: Option<(u32, f32)>| c.filter(|&(j, d)| {
            let j = j as usize;
            if self.els[j].state.fleeing() {
                // The close-enemy fallback must not start a new charge at a
                // fugitive the body just had to let go.
                d <= 2.0 || (d < 80.0 && !chase_is_pursuit && self.may_follow_rout(i, j))
            } else {
                let reach = if halted_on == Some(j as u32) { engage_r + 3.0 } else { engage_r };
                d < 80.0 || (self.deployment_gap(i, j, d) < reach && !shunned(j)
                    && !self.riding_past(i, j, d, engage_r) && !self.screened_fight_behind(i, j)
                    && !self.screen_beyond_objective(i, j, d))
            }
        });
        let mut tgt = pick(self.els[i].front_enemy).or_else(|| pick(self.els[i].nearest_enemy));
        // Do not abandon an open charge to wait behind a friendly line
        // merely because that line's opponent is now a little nearer.
        if let (Some((near, d)), Some(old)) = (tgt, e.charge) {
            if near != old && self.tun.charge_screen_k > 0.0 && kind == Kind::Infantry
                && e.act == Act::Charging && e.mode == Mode::Attack && e.style == AttackStyle::Shock
                && !e.seek_flanks && self.cmds[e.cmd].doctrine.relief != Some(true)
                && d > 2.5 && d < 1.5 * self.tun.inf_charge_dist && e.contacts.is_empty()
                && self.els[near as usize].charge != Some(i as u32)
                && self.els[old as usize].fighting()
            {
                let ahead = self.els[old as usize].pos - e.pos;
                let gap = self.obbs[i].gap(&self.obbs[old as usize]).max(0.0);
                if gap < self.tun.inf_charge_dist && ahead.dot(V2::from_bearing(e.facing)) > 0.0
                    && self.screening_friend(i, near as usize).is_some()
                    && self.screening_friend(i, old as usize).is_none()
                {
                    tgt = pick(Some((old, gap))).or(tgt);
                }
            }
        }
        // (seize_k) on its objective with nobody in sight: the enemy still holding it, unseen
        // (a body that went on from its place at an unseen enemy keeps going at it while its
        // objective is the same, within its engagement reach of it: else, once 15 m on, it lost the enemy it could not see, marched
        // back to its place, seized again, and so on, facing about every few seconds -- Austerlitz
        // s1, Galicia Musketeers 2/2, 09:02-09:38, 'Moving' at 0.01 m/s)
        let seizing = self.tun.unjam_k > 0.0 && self.els[i].seize_slot.map(|p| p.dist(self.els[i].slot) < 1.0).unwrap_or(false);
        let mut seized: Option<Option<V2>> = None;
        if tgt.is_none() && self.tun.seize_k > 0.0 && (self.els[i].pos.dist(self.els[i].slot) < 15.0 || seizing && self.els[i].pos.dist(self.els[i].slot) < engage_r) && self.els[i].style != AttackStyle::Skirmish {
            let mut nb: Vec<u32> = Vec::new();
            self.grid.query(self.els[i].pos, engage_r + 50.0, |j| nb.push(j));
            for &j in &nb {
                let o = &self.els[j as usize];
                if o.side == my_side || !o.active() || o.state.fleeing() || shunned(j as usize) {
                    continue;
                }
                let d = self.obbs[i].gap(&self.obbs[j as usize]).max(0.0);
                if self.deployment_gap(i, j as usize, d) < engage_r && tgt.map(|(_, b)| d < b).unwrap_or(true)
                    && !self.screened_relief_fight(i, j as usize, d)
                    && !self.screen_beyond_objective(i, j as usize, d) {
                    tgt = Some((j, d));
                }
            }
            let slot = self.els[i].slot;
            seized = Some(tgt.map(|_| slot));
        }
        // horsemen sent against a named enemy ride for it, not for whatever is nearest -- the
        // Companions' charge was aimed at Darius (Arrian 3.14), not at the light horse skirmishing on
        // the way -- unless an enemy is already upon them
        if matches!(kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) {
            if let Some(oj) = self.ordered_target_el(i, 1500.0).filter(|&oj| !shunned(oj)) {
                // ...or enemy horse is riding at them: a body charged in the flank on the way is
                // ridden down (Leuthen: Driesen's reserve met Lucchesi's counter-attack first)
                let close = tgt
                    .map(|(j, d)| {
                        let o = &self.els[j as usize];
                        d < 60.0
                            || (d < 250.0
                                && matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant)
                                && o.vel.len() > 1.0
                                && o.vel.dot((self.els[i].pos - o.pos).norm()) > 0.5 * o.vel.len())
                    })
                    .unwrap_or(false);
                if !close {
                    // (recall_rear_k) horse the recall leads round the end of a line rides its way
                    // round and charges from behind, not at the first body of that line it comes
                    // within charge distance of (Polybius 15.14.7: Laelius and Masinissa "fell on
                    // Hannibal's men from the rear"): no target until the route is ridden. Only the
                    // recall's route: a scenario's waypoints keep the old rule (Austerlitz s1)
                    // An enemy within the sweep of its own wheel (its half-diagonal) is upon it:
                    // it fights there rather than wheel into it toward the next waypoint
                    let sweep = 0.5 * self.els[i].width.dhypot(self.els[i].depth);
                    let upon = tgt.map(|(_, d)| d < 60.0 + sweep).unwrap_or(false);
                    if self.tun.recall_rear_k > 0.0 && !self.els[i].via.is_empty() && self.cmds[self.els[i].cmd].rear_route && !upon {
                        tgt = None;
                    } else {
                        let d = self.obbs[i].gap(&self.obbs[oj]).max(0.0);
                        tgt = Some((oj as u32, d));
                    }
                }
            }
        }
        // The extended mounted search is for the attack. Once the opposing
        // wing has broken, an order to pursue it is not a new attack order
        // against a different line. Keep the normal local response radius
        // while waiting for the recall or another distributed order.
        if matches!(kind, Kind::Cavalry | Kind::Chariot) && self.tun.wing_pursuit_k > 0.0 {
            let rider = &self.els[i];
            let cmd = &self.cmds[rider.cmd];
            if rider.mode == Mode::Attack && cmd.distributed_pursue == Some(true)
                && tgt.is_some_and(|(j, d)| d >= rider.engage_r.max(80.0) && self.els[j as usize].fighting())
            {
                if let Some((foe, crate::scenario::OrderKind::Attack)) = cmd.distributed_foe {
                    let wing = &self.cmds[foe].all_elements;
                    if !wing.is_empty() && wing.iter().all(|&j| {
                        matches!(self.els[j].kind, Kind::Cavalry | Kind::Chariot) && !self.els[j].fighting()
                    }) {
                        tgt = None;
                    }
                }
            }
        }
        // (unwilling_stick_k) men without the will to fight go where they are sent and no further:
        // a body that would not press an attack home (will_to_close < 1 against a steady enemy) does
        // not take up a fight with any enemy but the one it was ordered against, unless that enemy
        // is upon it -- in hand contact or charging it (Hdt. 9.67: the king's Greeks "fought badly
        // on purpose"; Xen. Hell. 6.4.15, Paus. 9.13.9: the allies at Leuctra without heart for the
        // fight, "giving way wherever the enemy attacked them")
        if self.tun.unwilling_stick_k > 0.0 && self.els[i].mode == Mode::Attack {
            if let Some((j, d)) = tgt {
                let j = j as usize;
                let ordered = self.ordered_target_el(i, f32::MAX);
                let upon = d < 2.0 || self.els[j].charge == Some(i as u32) || self.els[i].contacts.iter().any(|c| c.0 as usize == j);
                if ordered.map(|oj| oj != j).unwrap_or(false) && !upon && self.will_to_close(i, j) < 1.0 {
                    let oj = ordered.unwrap();
                    let d = self.obbs[i].gap(&self.obbs[oj]).max(0.0);
                    tgt = Some((oj as u32, d));
                }
            }
        }
        // (order_stick) keep to the ordered objective (see Tuning::order_stick / order_stick_mode):
        // bit 1 -- foot sent at a point or a named enemy are not drawn off by enemy horse that is
        //          not upon them, nor by a fleeing body not in contact: they march on the objective,
        //          and fight the horse only if it stands and the fronts meet;
        // bit 2 -- (points) any enemy neither in the path to the point nor upon us is ignored;
        // bit 4 -- foot ordered against a named enemy seek it out, as horse already do.
        let mut stick_pt: Option<V2> = None;
        let mut stick_nocharge = false;
        let sm = self.tun.order_stick_mode as u32;
        let foot = !matches!(kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        if self.tun.order_stick > 0.0 && foot && self.els[i].mode == Mode::Attack && self.els[i].style != AttackStyle::Skirmish {
            let close_r = self.tun.order_stick;
            let upon = |c: Option<(u32, f32)>| c.map(|(j, d)| d < close_r && !self.els[j as usize].state.fleeing() || d < 2.0).unwrap_or(false);
            // a body foot cannot make stand: horse riding about, or men already running
            let elusive = |c: Option<(u32, f32)>| {
                c.map(|(j, d)| {
                    let o = &self.els[j as usize];
                    (o.state.fleeing() && d >= 2.0) || (matches!(o.kind, Kind::Cavalry | Kind::Chariot) && d >= close_r)
                })
                .unwrap_or(false)
            };
            let tspec = self.cmds[self.els[i].cmd].order.as_ref().and_then(|o| o.spec.target.as_ref());
            let named = tspec.map(|t| matches!(t, crate::scenario::Target::Named(_))).unwrap_or(false);
            let point = tspec.map(|t| matches!(t, crate::scenario::Target::Pos(_))).unwrap_or(false);
            if named {
                if let Some(oj) = self.ordered_target_el(i, 1500.0) {
                    let other = tgt.map(|(j, _)| j as usize != oj).unwrap_or(true);
                    if other && ((sm & 4 != 0 && !upon(tgt)) || (sm & 1 != 0 && (tgt.is_none() || elusive(tgt)))) {
                        let d = self.obbs[i].gap(&self.obbs[oj]).max(0.0);
                        tgt = Some((oj as u32, d));
                    }
                }
            } else if point && self.els[i].pos.dist(self.els[i].slot) > 100.0 {
                let (pos, slot, w) = (self.els[i].pos, self.els[i].slot, self.els[i].width);
                if let Some((j, _)) = tgt {
                    let o = &self.els[j as usize];
                    let ax = (slot - pos).norm();
                    let rel = o.pos - pos;
                    let in_path = !o.state.fleeing() && rel.dot(ax) > 0.0 && rel.dot(ax) < pos.dist(slot) && rel.dot(ax.perp()).abs() < 0.5 * w;
                    if sm & 2 != 0 && !in_path && !upon(tgt) {
                        tgt = None;
                    } else if sm & 1 != 0 && elusive(tgt) {
                        if o.state.fleeing() {
                            tgt = None;
                        } else {
                            // march on; the horse is fought only if it stands in the way
                            stick_pt = Some(slot);
                            stick_nocharge = true;
                        }
                    }
                }
            }
        }
        if let Some(ss) = seized {
            self.els[i].seize_slot = ss;
        }
        let was_held = self.els[i].sup_hold;
        self.els[i].sup_hold = false;
        self.els[i].eng_tgt = tgt.map(|t| t.0);
        let Some((j, d)) = tgt else {
            // nobody within reach: resume the advance on the ordered objective (a firefight or
            // charge may have overwritten the goal with the spot where it was fought)
            let e = &mut self.els[i];
            if e.via.is_empty() {
                e.goal = e.slot;
            }
            // (sup_hold_k) a formed friend standing across its way: it closes up behind it to its
            // station (its support gap, else touching, within the 3 m dressing tolerance of
            // line_dressing.md) and stands there, Idle, until the friend goes on or the way is clear
            if self.tun.sup_hold_k > 0.0 && self.formed_body(i) && !self.passing_lines(i) {
                let e = &self.els[i];
                let to = e.via.front().copied().unwrap_or(e.goal);
                if e.pos.dist(to) >= 3.0 {
                    if let Some((k, gap)) = self.friend_across_way(i, to) {
                        // (a friend marching on ahead is followed at its pace, Moving: the support
                        // stands only behind a friend that stands, 0.1 m/s being under a tenth of a
                        // walk, drill_paces.md)
                        let ahead = (to - self.els[i].pos).norm();
                        let standing = self.els[k].vel.dot(ahead) < 0.1;
                        let kf = self.els[k].facing;
                        // (sup_line_k) the line it supports -- its own command's body, or one drawn
                        // up before it -- it stands behind; any other friend, once it has stood behind
                        // it half a minute, it marches round by that body's nearer open flank if the
                        // way there is free (round_flank), else it goes on standing
                        let off_line = self.tun.sup_line_k > 0.0 && !self.line_ahead(i, k);
                        // (sup_cycle_k) friend behind friend back to itself: a ring, not a queue
                        let ring = self.tun.sup_cycle_k > 0.0 && {
                            let (mut c, mut n) = (k, 0);
                            while c != i && n < 32 && self.els[c].sup_hold && (self.els[c].sup_on as usize) < self.els.len() {
                                c = self.els[c].sup_on as usize;
                                n += 1;
                            }
                            c == i
                        };
                        let standing = standing && !ring;
                        // (sup_mutual_k) nor behind a friend held up by itself
                        let standing = standing && !self.mutual_block(i, k);
                        if off_line && standing && was_held && self.els[i].sup_on == k as u32 && self.els[i].hold_off_t >= 0.0 && self.t - self.els[i].hold_off_t >= 30.0 {
                            if let Some(p) = self.round_flank(i, k, to).filter(|p| self.els[i].via.front().map(|f| f.dist(*p) > 5.0).unwrap_or(true)) {
                                let e = &mut self.els[i];
                                e.via.push_front(p);
                                e.hold_off_t = -1.0;
                                e.act = Act::Moving;
                                e.charge = None;
                                return;
                            }
                        }
                        let t = self.t;
                        if crate::dbg_env("BSIM_DEBUG_EL").map(|n| self.els[i].name.contains(n)).unwrap_or(false) {
                            let e = &self.els[i];
                            eprintln!("suphold t={:.0} {} to=({:.0},{:.0}) via={} k={} gap={:.1} sup_gap={:.1} standing={} off_line={} held={}", t, e.name, to.x, to.y, e.via.len(), self.els[k].name, gap, e.sup_gap, standing, off_line, was_held);
                        }
                        // (sup_cycle_k >= 2) the waypoint it is held short of is held by friends: the friend
                        // across its way, or one it stands behind in turn, stands on it (within its own
                        // half-diagonal). A turning point of the road taken up by the column's head is
                        // passed by the files behind from where they stand, as a waypoint held up by
                        // friends is passed within the body's own half-diagonal (via_reach_k): the march
                        // goes on to its next leg (Thermopylae s3, obj_done_k 5 + sup pair: Immortals 2 and
                        // 3 stood 11:10 to dark short of the waypoint (2600,385) that Immortals 4 and 8
                        // stood on at their own goals, facing away from their line)
                        if self.tun.sup_cycle_k >= 2.0 && standing && gap <= self.els[i].sup_gap.max(0.0) + 3.0 && self.els[i].via.front().map(|v| v.dist(to) < 0.01).unwrap_or(false) {
                            let (mut c, mut n, mut held) = (k, 0, false);
                            loop {
                                let o = &self.els[c];
                                if o.pos.dist(to) < 0.5 * o.width.dhypot(o.depth) {
                                    held = true;
                                    break;
                                }
                                if !o.sup_hold || n >= 32 || (o.sup_on as usize) >= self.els.len() || o.sup_on as usize == i {
                                    break;
                                }
                                c = o.sup_on as usize;
                                n += 1;
                            }
                            if held {
                                let e = &mut self.els[i];
                                e.pass_waypoint();
                                e.act = Act::Moving;
                                e.charge = None;
                                return;
                            }
                        }
                        let e = &mut self.els[i];
                        if standing && gap <= e.sup_gap.max(0.0) + 3.0 {
                            if !off_line {
                                e.hold_off_t = -1.0;
                            } else if !was_held || e.sup_on != k as u32 || e.hold_off_t < 0.0 {
                                e.hold_off_t = t;
                            }
                            e.act = Act::Idle;
                            e.sup_hold = true;
                            e.sup_on = k as u32;
                            e.charge = None;
                            if self.tun.front_k > 0.0 && !e.melee_any {
                                e.goal_facing = e.axis;
                            }
                            // (sup_mutual_k >= 2) within half its own diagonal of its goal: on its station (above)
                            if self.tun.sup_mutual_k >= 2.0 && e.via.is_empty() && e.pos.dist(e.goal) < 0.5 * e.width.dhypot(e.depth) {
                                e.goal_facing = kf;
                            }
                            return;
                        }
                    }
                }
            }
            let e = &mut self.els[i];
            // (sup_hold_k) Moving while it is still short of its goal by more than the march's own
            // arrival tolerance (3 m); not Idle while it walks the last 15 m
            let arrive = if self.tun.sup_hold_k > 0.0 { 3.0 } else { 15.0 };
            // (the march goes by its waypoints, then to the goal: movement.rs steps the body to
            // `via.front()`, and passes a waypoint only once it is there (via_reach_k). A body with a
            // waypoint still ahead is marching however near the goal lies; idle_label_report.md)
            e.act = if !e.via.is_empty() || e.pos.dist(e.goal) > arrive { Act::Moving } else { Act::Idle };
            e.charge = None;
            // (front_k) the fight over, it re-forms on its order's front
            if self.tun.front_k > 0.0 && !e.melee_any {
                e.goal_facing = e.axis;
            }
            return;
        };
        let j = j as usize;
        // (relief_k) a supporting line: while a formed body of its own command stands between it and
        // the enemy it keeps station behind that body, at the gap it was drawn up at, instead of
        // closing -- held "back outside javelin range at first" and "insulated from the wearing-out
        // process" (Sabin JRS 2000 p. 15-16); the triarii wait kneeling under the standards (Livy
        // 8.8.10). It comes into the fight by relieving the body in front (World::relieve_lines) or
        // when that body is gone.
        if self.tun.relief_k > 0.0 && d > self.tun.bout_step_m {
            if let Some(k) = self.covering_friend(i, j) {
                let ax = (self.els[j].pos - self.els[i].pos).norm();
                let (ko, e) = (&self.els[k], &self.els[i]);
                let clear = (ko.pos - e.pos).dot(ax) - 0.5 * (ko.depth + e.depth);
                let gap = if e.sup_gap > 0.0 { e.sup_gap } else { clear.max(self.tun.bout_step_m) };
                let e = &mut self.els[i];
                e.sup_gap = gap;
                e.goal = e.pos + ax * (clear - gap);
                e.charge = None;
                // (a body with a waypoint ahead marches on to it: movement.rs steps it to
                // `via.front()`, not to this station, so it is Moving, not Idle; Pompey's horse
                // riding round to its waypoint at 2.4 m/s behind its own foot, Pharsalus s2
                // 30:00-35:00, was labelled Idle here; idle_label_report.md)
                e.act = if !e.via.is_empty() || (clear - gap).abs() > 3.0 { Act::Moving } else { Act::Idle };
                return;
            }
        }
        self.els[i].sup_gap = 0.0;
        let doctrine = self.cmds[self.els[i].cmd].doctrine.clone();
        let mut style = self.els[i].style;
        // Perception can retain a front_enemy behind a hill while rejecting it as a
        // target (Hydarnes and the Phocians). Keep station when screened. An
        // outstanding waypoint still takes precedence over the station in movement.
        let e = &self.els[i];
        // At Hastings a hidden body stops the advance, but the visible target
        // can still be beyond the order to open fire. Keep it in view. A target
        // within range may still need a turn to bring the files to bear.
        let open_fire = e.target.is_some_and(|t| {
            let t = t as usize;
            t == j || !self.foot_archer(i) || !self.holds_fire(i, t, self.obbs[i].gap(&self.obbs[t]).max(1.0), false)
        });
        let fire_or_wait = if open_fire { Act::Firing } else if !e.via.is_empty() { Act::Moving } else { Act::Idle };
        // Wavering troops won't close; Shaken ones may stall into a firefight
        if st == MState::Wavering {
            let e = &mut self.els[i];
            // (it does not close, but a body still short of a waypoint of its order marches on to
            // it: movement.rs steps it to `via.front()`, so it is Moving, not Idle; Pompey's horse,
            // Wavering, rode to its waypoint at 2.4 m/s labelled Idle, Pharsalus s2 30:00-35:00;
            // idle_label_report.md)
            e.act = fire_or_wait;
            e.goal = e.pos;
            e.charge = None;
            return;
        }
        if st == MState::Shaken && style == AttackStyle::Shock && d < 200.0 {
            let disc = self.els[i].discipline;
            if !self.els[i].stalled && rng.chance((1.0 - disc) * 0.4 * self.dt / 60.0 * 3.0) {
                self.els[i].stalled = true;
                let name = self.els[i].name.clone();
                self.event("stall", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{name} halts under fire and will not close"));
            }
        }
        if self.els[i].stalled {
            style = AttackStyle::Fire;
            // (unwilling_k) men without the will to close who have halted short of an enemy do
            // not take the charge up again while that enemy stands firm: the check stands for the
            // face-off (falter_once_k's 30 min); they press on only once it is shaken (Hdt. 7.233,
            // the Thebans went over "when they saw the Persian side prevailing")
            let (ft, ftt) = (self.els[i].falter_tgt as usize, self.els[i].falter_t);
            let standing = ft < self.els.len() && self.t - ftt < 1800.0 && self.els[ft].active() && self.will_to_close(i, ft) < 1.0;
            if st == MState::Steady && !standing && rng.chance(0.02 * self.dt) {
                self.els[i].stalled = false;
            }
        }
        let has_missiles = self.max_range(i) > 0.0;
        // formations that cannot charge (pike phalanx, shield wall) close at a steady pace and
        // fight by pressure: no charge, no break-before-contact, no impact
        let can_charge = self.reg.formations[self.els[i].form].can_charge;
        let charge_d = if !can_charge {
            -1.0
        } else {
            match kind {
                Kind::Cavalry | Kind::Chariot | Kind::Elephant => self.tun.cav_charge_dist,
                _ => self.tun.inf_charge_dist,
            }
        };
        let charge_d = if stick_nocharge { -1.0 } else { charge_d };
        let fire_range = doctrine.fire_range.unwrap_or_else(|| self.effective_range(i));
        let halt_gap = self.deployment_gap(i, j, d);
        let opos = self.els[j].pos;
        let tgt_state = self.els[j].state;
        let tgt_cohesion = self.els[j].cohesion;
        let tgt_steady = self.steadiness(j);
        let my_steady = self.steadiness(i);
        // (order_stick) an enemy met in the path is closed with on the way to the ordered point:
        // the body keeps its axis on the point instead of wheeling onto the enemy's centre
        let mut adv = self.advance_goal(i, stick_pt.filter(|_| d >= charge_d.max(self.tun.order_stick)).unwrap_or(opos));
        if self.els[i].seek_flanks {
            if let Some((p, face)) = self.flank_approach(i, j) {
                adv = p;
                self.els[i].goal_facing = face;
            }
        }
        let foot_quarry = !self.els[j].state.fleeing() && !matches!(self.els[j].kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        // horse archers against foot shoot from beyond its charge, inside their bowshot
        // (ha_bow_only) the stand-off is the horse archer's: javelin horse must close to throw
        let standoff = self.ha_standoff_on(i);
        // (ha_band) ... and against horse and chariots too: they shoot from the bowshot band
        let band_quarry = self.tun.ha_band > 0.0 && !self.els[j].state.fleeing() && self.is_horse_archer(i);
        let ha = kind == Kind::Cavalry && style == AttackStyle::Skirmish && has_missiles && standoff && (foot_quarry || band_quarry);
        let band_empty = self.tun.ha_band > 0.0 && !self.els[j].state.fleeing();
        let ha_empty = self.tun.ha_evade > 0.0 && (foot_quarry || band_empty) && !has_missiles && self.horse_archer_kind(i, false);
        let ha_keep = (0.5 * fire_range).max(1.2 * self.tun.inf_charge_dist);
        let ha_fire = (0.8 * self.max_range(i)).max(ha_keep * 1.2);
        let fire_range = if ha { fire_range.max(ha_fire) } else { fire_range };
        // (jav_horse) javelin horse with its javelins thrown hovers near a formed body, a threat it
        // must watch, without riding in on it (Polybius 3.116.5: "attacking from all sides")
        let jav_hover = self.tun.jav_horse > 0.0 && !has_missiles && self.jav_horse_kind(i) && self.jav_formed(j);
        // (refuse_max) horse thrown back again and again by a hedge that still stands is not
        // thrown at it once more: it waits beyond its reach for the hedge to be shaken
        if self.hedge_holds(i, j) {
            let reach = self.max_range(j).max(0.0);
            let off = (charge_d * 1.5).max(reach + 40.0);
            let away = (self.els[i].pos - opos).norm();
            let half_d = self.els[j].depth * 0.5;
            let e = &mut self.els[i];
            e.charge = None;
            if d < off - 20.0 {
                e.act = Act::Moving;
                e.goal = opos + away * (off + half_d);
            } else {
                e.act = Act::Idle;
                e.goal = e.pos;
            }
            e.goal_facing = (opos - e.pos).bearing();
            return;
        }
        // (line_face_k) a formed body shooting at the enemy body before it faces square to that
        // body's face, not onto its centre (see Tuning::line_face_k)
        let fire_face = match self.square_to(i, j) {
            Some((b, _, _)) if self.tun.line_face_k > 0.0 && self.reg.formations[self.els[i].form].file_w < 2.0 => b,
            _ => (opos - self.els[i].pos).bearing(),
        };
        let charge_clear = self.tun.charge_clear_k > 0.0;
        let nerve_once = self.tun.nerve_once_k > 0.0;
        let stall_hold = self.tun.stall_hold_k > 0.0 && self.els[i].stalled;
        // (charge_screen_k) a formed friend stands across the way to the body it would charge
        // (not for the lines of a relief doctrine: their supports keep station and pass through the
        // intervals by covering_friend and relieve_lines)
        let relief_line = self.cmds[self.els[i].cmd].doctrine.relief == Some(true);
        let screen = if self.tun.charge_screen_k > 0.0 && !relief_line && d < charge_d * 1.5 && matches!(style, AttackStyle::Shock | AttackStyle::FireThenCharge) {
            let screen = self.screening_friend(i, j).filter(|&k| !(self.tun.horse_lane_k > 0.0 && kind == Kind::Cavalry && self.els[k].kind == Kind::Infantry && style == AttackStyle::Shock));
            if self.els[i].seek_flanks {
                if let Some(p) = self.flank_past_screen(i, j, screen) {
                    let e = &mut self.els[i];
                    e.flank_step = screen.is_some();
                    e.charge = None;
                    e.act = Act::Moving;
                    e.goal = p;
                    return;
                }
            }
            screen.map(|k| {
                // ground it can close up through: only to a friend standing before its own front
                let fwd = V2::from_bearing(self.els[i].axis);
                let rel = self.els[k].pos - self.els[i].pos;
                let ahead = rel.dot(fwd) > 0.0 && rel.dot(fwd.perp()).abs() < 0.5 * (self.els[i].width + self.els[k].width);
                if ahead { self.obbs[i].gap(&self.obbs[k]) } else { 0.0 }
            })
        } else {
            None
        };
        let e = &mut self.els[i];
        if let Some(room) = screen {
            // ... it cannot charge through its own men: it waits in order behind them, facing the
            // enemy, until they clear the way (or it is moved round through an interval by its
            // advance once the friend has gone); a charge is a run at an enemy in the open, and a
            // body halted in a charge it cannot make stood frozen in it (Leuctra s1: the Theban
            // column 11 min Charging behind its own horse)
            // It keeps its own front, closes up behind them along it at its advance (Moving) while
            // there is ground between, and stands (Idle) once it is up to them, within the 3 m
            // dressing tolerance (line_dressing.md, as close_interval)
            e.charge = None;
            // (a supporting line keeps its own distance behind the line ahead, sup_gap: the
            // relief passes through it, line_relief.md)
            e.goal_facing = e.axis;
            let keep = e.sup_gap.max(0.0) + 2.0;
            if room > keep + 1.0 {
                e.act = Act::Moving;
                e.goal = e.pos + V2::from_bearing(e.axis) * (room - keep);
            } else {
                e.act = Act::Idle;
                e.goal = e.pos;
            }
            return;
        }
        // (axis_keep_k) formed foot does not follow a foe that has drawn off its ordered axis onto
        // its flank: that is a change of front, by word of command (tuning.rs)
        if self.tun.axis_keep_k > 0.0
            && kind == Kind::Infantry
            && !self.els[i].seek_flanks
            && self.reg.formations[self.els[i].form].file_w < 2.0
            && !self.reg.formations[self.els[i].form].all_round
            && matches!(style, AttackStyle::Shock | AttackStyle::FireThenCharge)
            && crate::geom::wrap_angle((opos - self.els[i].pos).bearing() - self.els[i].axis).abs() > std::f32::consts::FRAC_PI_4
            && self.els[j].charge != Some(i as u32)
            && !self.els[j].contacts.iter().any(|c| c.0 as usize == i)
            && {
                // A blocked charge can step back round a friend. That opens the gap
                // even against a standing foe, cancelling and restarting the charge
                // on successive ticks. Only count our progress toward the foe.
                let toward = (opos - self.els[i].pos).norm();
                let closing = self.els[i].vel.dot(toward).max(0.0);
                self.els[j].vel.dot(toward) - closing > 0.2
            }
        {
            if crate::dbg_env("BSIM_DEBUG_AXISKEEP").is_some() {
                eprintln!("axis_keep t={:.0} {} lets {} go (off axis {:.0} deg, d {:.0})", self.t, self.els[i].name, self.els[j].name, crate::geom::wrap_angle((opos - self.els[i].pos).bearing() - self.els[i].axis).to_degrees(), d);
            }
            let e = &mut self.els[i];
            e.charge = None;
            e.goal_facing = e.axis;
            e.act = Act::Moving;
            e.goal = e.pos + V2::from_bearing(e.axis) * 20.0;
            return;
        }
        // (barred_k) a charge held up behind its own neighbour for half a minute, with no enemy face
        // before its own frontage to close on instead (movement.rs), stands down: the body halts in order on its
        // own front, and runs in again only after a minute (the friend may have moved) -- it does not
        // stand frozen in a charge it cannot make
        // (foot only: horse held up in its gallop is still carried on by it, and draws off by its own rules)
        let stand_down = self.tun.barred_k > 0.0
            && kind == Kind::Infantry
            && matches!(style, AttackStyle::Shock | AttackStyle::FireThenCharge)
            && !self.els[i].melee_any
            && self.els[i].contacts.is_empty();
        let trigger = stand_down && self.els[i].charge_byfr >= 30.0 && self.els[i].act == Act::Charging && self.square_to(i, j).is_none() && !self.friend_ahead(i);
        // (barred_hold_k) horse too: its own rules (the refusal, wall_walk_k, the recoil from a static
        // melee) end only a charge that reaches the enemy, and none a gallop its own squadrons hold
        // short of it (Waterloo s2 Guard Lancers 1.9 h 'Charging' at 0 m/s; stuck_report.md). And
        // held counts once the face before its front has been tried (movement.rs), so a face there
        // is no reason to stay in the charge (Waterloo s6, 2e Ligne 2/2 3.7 h at Hougoumont)
        let stand_down = stand_down
            || self.tun.barred_hold_k > 0.0
                && self.tun.barred_k > 0.0
                && kind == Kind::Cavalry
                && matches!(style, AttackStyle::Shock | AttackStyle::FireThenCharge)
                && !self.els[i].melee_any
                && self.els[i].contacts.is_empty();
        let trigger = trigger || self.tun.barred_hold_k > 0.0 && stand_down && self.els[i].charge_byfr >= 30.0 && self.els[i].act == Act::Charging && !self.friend_ahead(i);
        if trigger || (stand_down && self.t - self.els[i].charge_down_t < 60.0) {
            let t = self.t;
            let e = &mut self.els[i];
            if trigger {
                e.charge_down_t = t;
            }
            e.charge = None;
            e.charge_byfr = 0.0;
            e.act = Act::Idle;
            e.goal = e.pos;
            // (it keeps its front, as a body waiting behind its own men does, below `screen`)
            e.goal_facing = e.axis;
            return;
        }
        // (recharge_k) Neither an expired impact timer nor switching the
        // target of a run creates room to charge a front still in this bout.
        let rush_spent = self.tun.recharge_k > 0.0
            && kind == Kind::Infantry
            && (self.melee_bouts.contains(&(i.min(j) as u32, i.max(j) as u32))
                || self.els[i].impact_tgt == j as u32 && self.t - self.els[i].impact_t < self.tun.bout_lull_s);
        let e = &mut self.els[i];
        if rush_spent && matches!(style, AttackStyle::Shock | AttackStyle::FireThenCharge) && d < charge_d * 1.5 {
            e.charge = None;
            e.act = Act::Moving;
            e.goal = opos;
            return;
        }
        match style {
            AttackStyle::Shock => {
                if e.charge == Some(j as u32) && d > charge_d * 2.0 {
                    e.charge = None; // target outran us: re-form the advance
                }
                // (charge_clear_k) a charge at another body is over once that body is no longer the
                // one it closes with: it is advancing on this one now (charged again below if near)
                // (nerve_once_k) the run that passed its test goes in on whichever body is before it
                let keep_nerve = nerve_once && e.act == Act::Charging && e.charge.is_some() && e.charge != Some(j as u32) && e.charge_decided;
                if charge_clear && e.charge.is_some() && e.charge != Some(j as u32) {
                    e.charge = None;
                }
                if d < charge_d {
                    if e.charge != Some(j as u32) {
                        e.charge = Some(j as u32);
                        e.charge_dist = 0.0;
                        e.charge_decided = keep_nerve;
                        e.walk_up = 0.0;
                    }
                    e.act = Act::Charging;
                } else {
                    e.act = Act::Moving;
                    e.goal = adv;
                }
            }
            AttackStyle::Skirmish if has_missiles && kind == Kind::Cavalry && standoff && d < ha_keep && foot_quarry => {
                // horse archers keep foot at bowshot: when it comes within half their range they ride
                // back out and shoot again -- "the Parthians shot as they retired ... the Romans could
                // neither close with them nor escape" (Plutarch, Crassus 24.5-25.1; Ammianus 25.1)
                let away = (e.pos - opos).norm();
                e.act = Act::Evading;
                e.evade_left = 20.0;
                e.goal = opos + away * ha_fire;
                e.goal_facing = (opos - e.pos).bearing();
                e.charge = None;
            }
            AttackStyle::Fire | AttackStyle::Skirmish => {
                if has_missiles && halt_gap <= fire_range {
                    e.act = fire_or_wait;
                    e.goal = e.pos;
                    e.goal_facing = fire_face;
                    e.charge = None;
                    // (barred_k) bows barred at a lunge's distance: close or step back
                    self.barred_act(i);
                } else if !has_missiles && ha_empty {
                    // (ha_evade) horse archers who have shot their quivers empty do not ride in on the
                    // foot with their light swords: they fall back out of its reach to refill from
                    // the camel train and come again (Plutarch, Crassus 25.1)
                    let back = (e.pos - opos).norm();
                    e.act = if d < 300.0 { Act::Moving } else { Act::Idle };
                    e.goal = if d < 300.0 { e.pos + back * (320.0 - d) } else { e.pos };
                    e.charge = None;
                } else if jav_hover {
                    let back = (e.pos - opos).norm();
                    e.goal_facing = (opos - e.pos).bearing();
                    e.charge = None;
                    if d < 60.0 {
                        e.act = Act::Moving;
                        e.goal = e.pos + back * (90.0 - d);
                    } else if d > 120.0 {
                        e.act = Act::Moving;
                        e.goal = adv;
                    } else {
                        e.act = Act::Idle;
                        e.goal = e.pos;
                    }
                } else if !has_missiles && stall_hold {
                    // (stall_hold_k) shock troops that have stalled ("halt under fire and will not
                    // close") and have nothing to shoot with stand where they are, facing the enemy
                    e.act = Act::Idle;
                    e.goal = e.pos;
                    e.goal_facing = fire_face;
                    e.charge = None;
                } else if !has_missiles {
                    e.act = Act::Moving;
                    e.goal = adv;
                } else {
                    e.act = Act::Moving;
                    e.goal = adv;
                }
            }
            AttackStyle::FireThenCharge => {
                let n = doctrine.volleys_before_charge.unwrap_or(2);
                // charge only once the enemy wavers, we clearly have the upper hand, or the firefight drags on
                // the commander's order fixes the volleys; whether the charge goes home is the contest of nerve
                let _ = (tgt_state, tgt_cohesion, tgt_steady, my_steady);
                // (charge_clear_k) as in Shock: a charge at a body no longer the one it closes with,
                // or at one that has drawn off beyond twice the charge distance, is over
                let keep_nerve = nerve_once && e.act == Act::Charging && e.charge.is_some() && e.charge != Some(j as u32) && e.charge_decided && d <= charge_d * 1.5 * 2.0;
                if charge_clear && e.charge.is_some() && (e.charge != Some(j as u32) || d > charge_d * 1.5 * 2.0) {
                    e.charge = None;
                }
                let ready = e.volleys >= n;
                if ready || e.charge == Some(j as u32) || !has_missiles {
                    if d < charge_d * 1.5 {
                        if e.charge != Some(j as u32) {
                            e.charge = Some(j as u32);
                            e.charge_dist = 0.0;
                            e.charge_decided = keep_nerve;
                            e.walk_up = 0.0;
                        }
                        e.act = Act::Charging;
                    } else {
                        e.act = Act::Moving;
                        e.goal = adv;
                    }
                } else if d <= fire_range.min(100.0) {
                    e.act = fire_or_wait;
                    e.goal = e.pos;
                    e.goal_facing = fire_face;
                } else {
                    e.act = Act::Moving;
                    e.goal = adv;
                }
            }
        }
    }

    /// Where a formed body advancing on `opos` actually marches: straight along its axis of advance,
    /// inclining at most ~1:3 (oblique step / half-wheel). Lines keep their intervals instead of
    /// converging on the nearest enemy. Loose troops, guns and anything with the enemy beside or
    /// behind it head straight for the target.
    fn advance_goal(&self, i: usize, opos: V2) -> V2 {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        if f.file_w >= 2.0 || f.all_round || matches!(e.kind, Kind::Artillery | Kind::Engine | Kind::Elephant) {
            return opos;
        }
        let fwd = V2::from_bearing(e.axis);
        let right = fwd.perp();
        let rel = opos - e.pos;
        let along = rel.dot(fwd);
        if along < 30.0 {
            // at close quarters a formed body closes straight on what is before its own frontage;
            // following up a foe it has pushed back, it advances where it faces rather than
            // wheeling after him (a formed line wheels only at the halt, not in the press)
            let face = V2::from_bearing(e.facing);
            let ahead = rel.dot(face);
            let across_front = rel.dot(face.perp()).abs() <= e.width * 0.5 + 10.0;
            // A flank threat behind the ordered line can stay beside us even after
            // we turn about. Projecting its centre into our own ranks makes a
            // blocked advance look complete and turns us straight back to the
            // ordered front. Keep the same real objective across that reversal.
            let beside = along < 0.0 && !across_front && ahead <= 0.5 * e.depth;
            if ahead < 0.0 || beside || (across_front && self.tun.close_dress_k <= 0.0) {
                return opos;
            }
            // (close_dress_k) an enemy already before our frontage is closed with by advancing
            // straight on: a line in the press does not side-step along the front to centre itself on
            // one enemy body -- that opens intervals to the neighbours (line_dressing.md; Asclepiodotus
            // xii.11) into which the enemy's next body walks and takes the flank
            return e.pos + face * ahead.max(3.0);
        }
        let mut lat = rel.dot(right).clamp(-along / 3.0, along / 3.0);
        // dressing: a body with a neighbour abreast in the line conforms to the line and marches
        // straight on its axis (docs/research/params/line_dressing.md); only a body with no
        // neighbour on the side it would oblique toward steers onto its own target
        let Dress { free_l, free_r, .. } = self.dressing(i, fwd, right);
        if (lat > 0.0 && !free_r) || (lat < 0.0 && !free_l) {
            lat = 0.0;
        }
        e.pos + fwd * along + right * lat
    }

    /// (line_face_k / line_charge_k) The face of enemy body j that body i stands before -- the face
    /// whose line i's centre lies furthest beyond -- when that face lies across i's own frontage
    /// (their extents along the face overlap). Returns (bearing square to that face, i.e. facing
    /// into it; signed lateral offset from i's centre to the face's centre along
    /// V2::from_bearing(bearing).perp(); half-length of the face). None when i's centre is inside j
    /// or the face is wholly off i's frontage: j is then beside i, not before it.
    pub fn square_to(&self, i: usize, j: usize) -> Option<(f32, f32, f32)> {
        let (e, o) = (&self.els[i], &self.els[j]);
        // a loose swarm has no face to square up to: its men stand where they please
        if self.reg.formations[o.form].file_w >= 2.0 {
            return None;
        }
        let ob = o.obb();
        let rel = e.pos - ob.c;
        let mut best = (f32::MIN, 0u8);
        for k in 0..4u8 {
            let (n, _, h, _) = ob.face(k);
            let s = rel.dot(n) - h;
            if s > best.0 {
                best = (s, k);
            }
        }
        if best.0 < 0.0 {
            return None;
        }
        let (n, t, _, l) = ob.face(best.1);
        // i's half-extent along the face
        let me = e.obb();
        let ext = me.hw * me.right.dot(t).abs() + me.hd * me.fwd.dot(t).abs();
        if rel.dot(t).abs() >= l + ext {
            return None;
        }
        let face = -n;
        Some((face.bearing(), (ob.c - e.pos).dot(face.perp()), l))
    }

    /// Dressing on the line (docs/research/params/line_dressing.md): whether body i may oblique
    /// (left, right) — false on a side where a formed friendly body of its kind stands abreast in
    /// line — and how far (m) it is ahead of those neighbours along its own facing ("Dress ranks!",
    /// Asclepiodotus xii.11: a body ahead of the line checks its pace until the line comes up).
    pub fn dressing(&self, i: usize, fwd: V2, right: V2) -> Dress {
        let e = &self.els[i];
        let mut d = Dress { free_l: true, free_r: true, lead: 0.0 };
        let face = V2::from_bearing(e.facing);
        let (mut sum, mut n) = (0.0f32, 0u32);
        let r = e.width * 0.5 + 80.0;
        self.grid.query(e.pos, r, |j| {
            let j = j as usize;
            let f = &self.els[j];
            if j == i || f.side != e.side || !f.fighting() || f.state.fleeing() || f.kind != e.kind {
                return;
            }
            let rel = f.pos - e.pos;
            let fl = rel.dot(fwd);
            let lt = rel.dot(right);
            let gap = lt.abs() - 0.5 * (e.width + f.width);
            if fl.abs() < 0.5 * (e.depth + f.depth) + 10.0 && gap < 40.0 {
                if lt > 0.0 { d.free_r = false } else { d.free_l = false }
                // only bodies facing the same way share a line to dress on; (dress_abreast_k) and only
                // those abreast of it, not one of its own file or column, in its rear or ahead
                let abreast = self.tun.dress_abreast_k <= 0.0 || gap > -0.25 * e.width.min(f.width);
                // (dress_line_k) and only those drawn up in its own line, not the line behind or ahead
                let abreast = abreast && (self.tun.dress_line_k <= 0.0 || !(e.deployed_ahead(f) || f.deployed_ahead(e)));
                if V2::from_bearing(f.facing).dot(face) > 0.9 && abreast {
                    sum += -rel.dot(face);
                    n += 1;
                }
            }
        });
        if n > 0 {
            d.lead = sum / n as f32;
        }
        d
    }

    /// The line considers incoming fire a reason to turn only if it can answer
    /// this opponent. The nearest enemy can be a different, closer body.
    fn answerable_fire_range(&self, reply_range: f32, j: usize, gap: f32) -> f32 {
        if reply_range > 0.0 && gap <= reply_range {
            self.effective_range(j)
        } else {
            0.0
        }
    }

    /// Range at which this element prefers to open fire.
    pub fn effective_range(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let mut r: f32 = 0.0;
        for (k, &(wi, _)) in self.reg.unit_weapons[e.ut].iter().enumerate() {
            if e.ammo[k] <= 0.0 {
                continue;
            }
            let w = &self.reg.weapons[wi];
            let eff = match w.mode {
                FireMode::Direct => Self::half_hit_range(w),
                _ => w.range * 0.8,
            };
            r = r.max(eff);
        }
        // poorly disciplined troops open fire too early
        r * (1.0 + (0.6 - e.discipline).max(0.0))
    }

    /// Where to go to take enemy body j in flank through an interval in its line, if one is open:
    /// the space beside one of j's ends must be free of j's friends (its neighbour there has hung
    /// back or is absent). While still in front of j's line the body first moves to a point ahead of
    /// the gap, so it enters the interval instead of marching into j's front. Returns (point,
    /// facing toward j's flank).
    pub fn flank_approach(&self, i: usize, j: usize) -> Option<(V2, f32)> {
        let me = &self.els[i];
        let o = &self.els[j];
        if self.reg.formations[o.form].all_round || o.state.fleeing() {
            return None;
        }
        let ob = o.obb();
        let right = ob.right;
        let fwd = V2::from_bearing(o.facing);
        let off = o.width * 0.5 + me.width * 0.5 + 2.0;
        let mut best: Option<(V2, f32)> = None;
        for s in [-1.0f32, 1.0] {
            let p = o.pos + right * (s * off);
            // free: no other body of j's side overlapping the space my body would fill there
            let probe = crate::geom::Obb::new(p, o.facing, me.width, o.depth.max(me.depth));
            let blocked = self.els.iter().enumerate().any(|(k, f)| {
                k != j && f.side == o.side && f.active() && !f.state.fleeing() && !probe.surely_clear_of(f.pos, f.width, f.depth, 3.0) && self.obb_of(k).gap(&probe) < 3.0
            });
            if blocked {
                continue;
            }
            let d = me.pos.dist(p);
            if best.map(|b| d < b.1).unwrap_or(true) {
                best = Some((p, d));
            }
        }
        let (p, _) = best?;
        let ahead = (me.pos - o.pos).dot(fwd) > o.depth * 0.5 + 5.0;
        let lateral = (me.pos - p).dot(right).abs();
        let target = if ahead && lateral > me.width * 0.5 { p + fwd * (o.depth * 0.5 + me.depth + 10.0) } else { p };
        let face = (o.pos - p).bearing();
        Some((target, face))
    }
}

/// A body's place in the line it is dressing on (see `World::dressing`).
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub free_l: bool,
    pub free_r: bool,
    /// metres this body stands ahead of its abreast neighbours along its facing (negative: behind)
    pub lead: f32,
}

#[inline]
fn obb_key(e: &Element) -> [u32; 5] {
    [e.pos.x.to_bits(), e.pos.y.to_bits(), e.facing.to_bits(), e.width.to_bits(), e.depth.to_bits()]
}

/// What `perceive`'s neighbour loop reads first of a body.
struct PerceiveSnap {
    pos: V2,
    width: f32,
    depth: f32,
    side: u8,
    active: bool,
    fleeing: bool,
    /// fleeing and not feigning
    routing: bool,
    kind: Kind,
}

#[cfg(test)]
mod advance_tests {
    use super::*;

    #[test]
    fn horse_ride_past_a_distant_hold_but_meet_a_live_threat() {
        use crate::scenario::{OrderKind, OrderSpec, Target};
        let mut w = World::from_json(include_str!("../../../scenarios/tests/horse_return_rear.json")).unwrap();
        let c = w.cmd_ix["whorse"];
        let i = w.cmds[c].elements[0];
        let j = w.cmds[w.cmd_ix["ehorse"]].elements[0];
        // Isolate the two riders. Turning the whole line through 180 degrees
        // puts a stationary neighbour across the path to the new station.
        for (k, e) in w.els.iter_mut().enumerate() {
            e.present = k == i || k == j;
        }
        let attack = |target| OrderSpec { kind: OrderKind::Attack, target: Some(target), ..Default::default() };
        w.set_order(c, attack(Target::Pos([2350., 3300.])), true);
        w.execute_orders();
        w.rebuild_grid();
        assert!(w.els[i].pos.dist(w.els[i].slot) > 600.);
        // A nearby holding troop behind our line of advance is the only candidate.
        let choose = |w: &mut World, gap| {
            w.els[i].front_enemy = Some((j as u32, gap));
            w.els[i].nearest_enemy = Some((j as u32, gap));
            let mut rng = w.rng(0, 0);
            w.decide_attack(i, &mut rng);
            w.els[i].eng_tgt
        };
        assert_eq!(choose(&mut w, 215.), None);
        assert_eq!(w.els[i].act, Act::Moving);
        assert_eq!(w.els[i].goal, w.els[i].slot);
        let named = attack(Target::Named("ehorse".into()));
        w.set_order(c, named.clone(), false);
        assert_eq!(choose(&mut w, 215.), None, "a pending order cannot change the route");
        w.els[j].charge = Some(i as u32);
        assert_eq!(choose(&mut w, 215.), Some(j as u32));
        w.els[j].charge = None;
        w.els[i].charge = None;
        assert_eq!(choose(&mut w, 40.), Some(j as u32));
        w.set_order(c, named, true);
        w.execute_orders();
        assert_eq!(choose(&mut w, 215.), Some(j as u32));
    }

    #[test]
    fn turning_toward_a_flank_threat_does_not_move_the_goal_inside_our_ranks() {
        // Cannae, 09:34:24. The Gauls are northeast of the Roman left.
        let mut w = World::from_json(include_str!("../../../scenarios/tests/hoplite_vs_sparabara.json")).unwrap();
        let e = &mut w.els[0];
        e.width = 29.2;
        e.depth = 57.6;
        e.axis = 170f32.to_radians();
        let start = e.pos;
        let threat = start + V2::new(69.0, -22.8);
        for facing in [std::f32::consts::PI, 0.0] {
            w.els[0].facing = facing;
            let goal = w.advance_goal(0, threat);
            assert!(!w.els[0].obb().contains(goal));
            assert_eq!(goal, threat);
        }
        // Keep the line dressed on a foe who is actually across the front.
        let in_front = start + V2::new(7.0, -22.8);
        assert_eq!(w.advance_goal(0, in_front), V2::new(start.x, in_front.y));
    }
}
