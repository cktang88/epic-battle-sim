//! Command & control: historical script -> orders -> couriers (delay, loss)
//! -> leader processing (personality) -> deployment slots -> elements.
//! Leaders also act on their own initiative (Ney, Sickles), hesitate (Ewell),
//! flee (Darius) or die (Harold, Picton), with succession delays.

use crate::data::Kind;
use crate::geom::{wrap_angle, Aspect, V2};
use crate::scenario::*;
use crate::world::*;
use crate::fmath::DetMath;

/// A fire-and-retire order gives the command a second station. Translate its deployment
/// intact at each level of the order tree. At Cowpens the screen fell back on Pickens'
/// line (NPS, Unit 6, conduct/cowpens.md §§3.2, 4.2). Copying one point to each company
/// stacked three 153 m fronts within 3 m of one another at 07:01 in seed 3.
fn retire_slot(point: [f32; 2], target: V2, slot: V2) -> V2 {
    V2::new(point[0], point[1]) + (slot - target)
}

/// Index of the next ordered waypoint when joining a route. The final
/// approach to the destination is excluded. Its straight-line distance
/// can look short across a bend that the whole column still has to take.
fn route_entry(pos: V2, waypoints: &[V2]) -> usize {
    let mut best = (pos.dist(waypoints[0]), 0);
    for (k, leg) in waypoints.windows(2).enumerate() {
        let distance = crate::geom::dist_point_segment(pos, leg[0], leg[1]);
        if distance < best.0 - 1.0 {
            best = (distance, k + 1);
        }
    }
    best.1
}

impl World {
    pub fn era_courier(&self, side: u8) -> f32 {
        let s = self.sides[side as usize].courier;
        if s > 0.0 {
            return s;
        }
        if self.tun.courier_mps > 0.0 {
            return self.tun.courier_mps;
        }
        match self.era {
            Era::Ancient => 3.5,
            Era::Medieval => 4.0,
            Era::EarlyModern | Era::Napoleonic | Era::Acw => 4.5,
        }
    }

    /// Base minutes for a leader at tree depth to turn an order into action.
    pub(crate) fn base_processing_min(&self, depth: u32) -> f32 {
        let (top, mid, low) = match self.era {
            Era::Ancient => (2.0, 1.5, 0.7),
            Era::Medieval => (3.0, 2.0, 1.0),
            Era::EarlyModern => (6.0, 3.5, 1.5),
            Era::Napoleonic => (8.0, 4.0, 1.5),
            Era::Acw => (10.0, 5.0, 2.0),
        };
        (match depth {
            0 => top,
            1 => mid,
            _ => low,
        }) * self.tun.staff_min
    }

    pub(crate) fn leader_pos(&self, c: usize) -> V2 {
        if let Some(l) = self.lead(c) {
            if l.alive && !l.fled && l.pos != V2::ZERO {
                return l.pos;
            }
        }
        if let Some(p) = self.cmd_centroid(c) {
            return p;
        }
        // not arrived yet: entry point
        self.cmds[c].entry.unwrap_or(V2::ZERO)
    }

    /// Issue an order from one command to another, via courier.
    pub fn send_order(&mut self, from: Option<usize>, to: usize, spec: OrderSpec, note: String) {
        self.dispatch_order(from, to, spec, note, None);
    }

    fn send_follow_up(&mut self, from: usize, to: usize, spec: OrderSpec, note: String) {
        let origin = (self.tun.obj_next_k >= 1.0).then(|| {
            self.order_seq += 1;
            self.order_seq
        });
        self.dispatch_order(Some(from), to, spec, note, origin);
    }

    fn dispatch_order(&mut self, from: Option<usize>, to: usize, spec: OrderSpec, note: String, objective_origin: Option<u64>) {
        if spec.immediate {
            if !note.is_empty() {
                self.event("order", self.cmds[to].side as i32, to as i32, -1, format!("{} receives orders: {}", self.cmds[to].name, note));
            }
            self.set_order(to, spec, true);
            return;
        }
        let side = self.cmds[to].side;
        let from = from.or(self.cmds[to].parent);
        let src = from.map(|f| self.leader_pos(f)).unwrap_or_else(|| self.leader_pos(to));
        let dst = self.leader_pos(to);
        let dist = src.dist(dst);
        let courier = self.era_courier(side);
        let issuer_skill = from.and_then(|f| self.lead(f).map(|l| l.spec.skill)).unwrap_or(0.5);
        let staff = match from {
            Some(f) => self.base_processing_min(self.cmds[f].depth) * 0.5 * (1.5 - issuer_skill),
            None => 0.0,
        };
        // Voice/trumpet range: near-instant
        let travel = if dist < 250.0 { dist / 30.0 } else { dist / courier };
        // World::rng already keys by tick. Only another dispatch on this route
        // can advance its stream. The replacement rider uses the next draw.
        if self.courier_tick != self.tick {
            self.courier_routes.clear();
            self.courier_tick = self.tick;
        }
        let sender = from.unwrap_or(to);
        let count = self.courier_routes.entry((sender, to)).or_default();
        let key = ((sender as u64) << 32) | u64::from(*count);
        *count += 1;
        let mut rng = self.rng(0xC0DE ^ to as u64, key);
        let base_loss = match self.era {
            Era::Ancient => 0.01,
            Era::Medieval => 0.02,
            _ => 0.025,
        } * self.tun.order_loss;
        let loss_p = if dist < 250.0 { 0.0 } else { base_loss + 0.01 * (dist / 1000.0) };
        let lost = rng.chance(loss_p);
        let eta = self.t + staff * 60.0 + travel;
        self.cmds[to].inbox.push(Message { order: spec.clone(), objective_origin, eta, lost, misread: false, note: note.clone() });
        if lost {
            self.event("order_lost", side as i32, to as i32, -1, format!("Courier to {} lost ({})", self.cmds[to].name, note));
            // the general sees nothing happen and sends again (important orders often went by
            // several aides at once); the second rider can be lost too
            let notice = (25.0 - 15.0 * issuer_skill) * 60.0;
            let lost2 = rng.chance(loss_p);
            self.cmds[to].inbox.push(Message { order: spec, objective_origin, eta: eta + notice, lost: lost2, misread: false, note: format!("{note} (sent again)") });
        }
    }

    pub fn process_inboxes(&mut self) {
        for c in 0..self.cmds.len() {
            if self.cmds[c].inbox.is_empty() {
                continue;
            }
            let t = self.t;
            let (ready, rest): (Vec<Message>, Vec<Message>) = std::mem::take(&mut self.cmds[c].inbox).into_iter().partition(|m| m.eta <= t);
            self.cmds[c].inbox = rest;
            for m in ready {
                if std::env::var("BSIM_ORDLOG").is_ok() { eprintln!("ORD recv t={:.0} cmd={} kind={:?} eta={:.0} lost={} note={}", t, self.cmds[c].id, m.order.kind, m.eta, m.lost, m.note); }
                if m.lost {
                    continue;
                }
                // A delayed follow-up can cross a newer command on the road. Until the newer
                // order reaches this unit it may still act on the follow-up, but the rider
                // must neither undo a replacement already here nor outrank it under cascade_k.
                if let Some(origin) = m.objective_origin {
                    if self.cmds[c].order.as_ref().is_none_or(|o| o.origin > origin) {
                        continue;
                    }
                }
                // discretionary orders: personality decides
                if m.order.discretionary {
                    let (agg, ini, cau) = self.cmds[c]
                        .leader
                        .as_ref()
                        .map(|l| (l.spec.aggression, l.spec.initiative, l.spec.caution))
                        .unwrap_or((0.5, 0.5, 0.5));
                    let p = (0.2 + 0.6 * agg + 0.3 * ini - 0.6 * cau).clamp(0.05, 0.95);
                    let mut rng = self.rng(0xD15C ^ c as u64, 7);
                    if !rng.chance(p) {
                        self.event(
                            "order_declined",
                            self.cmds[c].side as i32,
                            c as i32,
                            -1,
                            format!("{} judges the discretionary order impracticable ({})", self.leader_name(c), m.note),
                        );
                        continue;
                    }
                }
                if !m.note.is_empty() {
                    self.event("order", self.cmds[c].side as i32, c as i32, -1, format!("{} receives orders: {}", self.cmds[c].name, m.note));
                }
                // Transfer the layout only with an accepted objective follow-up. An explicit
                // order can name the same enemy as one sent earlier (or still on the road).
                let issued_arr = if self.tun.rally_k >= 2.0 && m.objective_origin.is_some()
                    && m.order.kind == OrderKind::Attack && m.order.deploy.is_none()
                    && matches!(m.order.target, Some(Target::Named(_)))
                {
                    self.cmds[c].order.as_mut().filter(|o| o.distributed && o.spec.kind == OrderKind::Attack)
                        .and_then(|o| o.issued_arr.take())
                } else {
                    None
                };
                self.cascade_origin = m.objective_origin;
                self.set_order(c, m.order, false);
                self.cascade_origin = None;
                let accepted = self.cmds[c].order.as_mut().unwrap();
                accepted.issued_arr = issued_arr;
                // Near-group aim belongs to the accepted follow-up. A lost or
                // superseded rider cannot change an attack on the same enemy.
                if m.objective_origin.is_some() && self.tun.obj_done_k >= 5.0 && accepted.spec.kind == OrderKind::Attack {
                    if let Some(Target::Named(n)) = &accepted.spec.target {
                        self.sent_on.insert(c, n.clone());
                    }
                }
            }
        }
    }

    pub fn leader_name(&self, c: usize) -> String {
        self.lead(c).map(|l| l.spec.name.clone()).unwrap_or_else(|| self.cmds[c].name.clone())
    }

    /// A counterattack can begin while part of a withdrawing line is still
    /// coming in. Keep the line it was forming, including the places of late
    /// companies. Their distance from the line is not a deployment interval.
    fn counterattack_line(&mut self, c: usize, spec: &OrderSpec) -> Option<Vec<(i64, V2)>> {
        if spec.kind != OrderKind::Attack || spec.deploy.unwrap_or(DeployKind::Keep) != DeployKind::Keep
            || spec.from_parent || spec.formation.is_some()
        {
            return None;
        }
        let cmd = &self.cmds[c];
        let old = cmd.order.as_ref()?;
        if !old.distributed || old.spec.kind != OrderKind::Withdraw || old.issued_arr.is_none() {
            return None;
        }
        let mut line = cmd.elements.iter().map(|&i| &self.els[i]).filter(|e| e.active());
        let arrived = self.at_order_slot(c, line.next()?);
        if !line.any(|e| self.at_order_slot(c, e) != arrived) {
            return None;
        }
        self.cmds[c].order.as_mut()?.issued_arr.take()
    }

    /// Accept an order: schedule it after the leader's processing time.
    pub fn set_order(&mut self, c: usize, spec: OrderSpec, immediate: bool) {
        // A recall belongs to the order under which the chase took place.
        // Tracking a moving target keeps that order and bypasses set_order.
        self.cmds[c].pursued = false;
        self.cmds[c].rear_route = false;
        let mut delay = 0.0;
        if !immediate {
            let base = self.base_processing_min(self.cmds[c].depth);
            let (skill, caution) = self.lead(c).filter(|l| l.alive).map(|l| (l.spec.skill, l.spec.caution)).unwrap_or((0.3, 0.5));
            delay = base * (1.5 - skill) * (0.7 + 0.6 * caution) * 60.0;
            if self.cmds[c].leaderless_until > self.t {
                delay += self.cmds[c].leaderless_until - self.t;
            }
        }
        if std::env::var("BSIM_ORDLOG").is_ok() {
            let prev = self.cmds[c].order.as_ref().map(|o| format!("{:?}/dist={}/ready={:.0}/tgt={:?}", o.spec.kind, o.distributed, o.ready_t, o.spec.target)).unwrap_or("-".into());
            eprintln!("ORD set t={:.0} cmd={} kind={:?} tgt={:?} imm={} from_parent={} ready={:.0} prev={}", self.t, self.cmds[c].id, spec.kind, spec.target, immediate, spec.from_parent, self.t + delay, prev);
        }
        // Clear the previous attack's aim even when the replacement names the
        // same command. Legacy couriers lack provenance and match by target.
        if self.tun.obj_done_k >= 5.0 {
            let legacy_match = self.tun.obj_next_k < 1.0 && spec.kind == OrderKind::Attack
                && matches!(&spec.target, Some(Target::Named(n)) if self.sent_on.get(&c) == Some(n));
            if !legacy_match {
                self.sent_on.remove(&c);
            }
        }
        self.order_seq += 1;
        let origin = self.cascade_origin.unwrap_or(self.order_seq);
        let keep_arr = self.counterattack_line(c, &spec);
        self.cmds[c].order = Some(ActiveOrder { spec, ready_t: self.t + delay, distributed: false, retarget_t: 0.0, target_pos: V2::ZERO, facing: 0.0, aim_off: None, keep_arr, issued_arr: None, origin });
    }

    pub fn resolve_target(&self, c: usize, t: &Option<Target>) -> Option<V2> {
        match t {
            None => None,
            Some(Target::Pos(p)) => Some(V2::new(p[0], p[1])),
            Some(Target::Named(n)) => {
                if let Some(&ci) = self.cmd_ix.get(n) {
                    return self.cmd_centroid(ci).or_else(|| self.cmds[ci].entry);
                }
                if let Some(z) = self.zones.iter().find(|z| &z.id == n) {
                    let (lo, hi) = z.shape.bbox();
                    return Some((lo + hi) * 0.5);
                }
                        None
            }
        }
    }

    /// (aim_k) the point of enemy command `ci`'s front opposite our centroid `from`: our offset
    /// along its front (perpendicular to its mean facing), clamped to its frontage, at its
    /// centroid's depth
    fn aim_point(&self, ci: usize, centre: V2, from: V2) -> V2 {
        // the enemy line's own frame: along its front, whatever the bearing we see it on
        let right = V2::from_bearing(self.mean_facing(ci)).perp();
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &e in &self.cmds[ci].all_elements {
            let el = &self.els[e];
            if el.fighting() {
                let x = (el.pos - centre).dot(right);
                lo = lo.min(x - 0.5 * el.width);
                hi = hi.max(x + 0.5 * el.width);
            }
        }
        if lo > hi {
            return centre;
        }
        centre + right * (from - centre).dot(right).clamp(lo, hi)
    }

    fn mean_facing(&self, c: usize) -> f32 {
        // (order_face_k) the front of its formed bodies, men-weighted; fugitives face their flight
        if self.tun.order_face_k > 0.0 {
            let mut v = V2::ZERO;
            for &e in &self.cmds[c].all_elements {
                let el = &self.els[e];
                if el.fighting() && el.men > 0.0 {
                    v += V2::from_bearing(el.facing) * el.men;
                }
            }
            if v.len2() >= 1e-6 {
                return v.bearing();
            }
        }
        let mut v = V2::ZERO;
        for &e in &self.cmds[c].all_elements {
            if self.els[e].active() {
                v += V2::from_bearing(self.els[e].facing);
            }
        }
        if v.len2() < 1e-6 {
            0.0
        } else {
            v.bearing()
        }
    }

    /// Distribute ready orders to children.
    pub fn execute_orders(&mut self) {
        for c in 0..self.cmds.len() {
            if !self.cmds[c].arrived {
                continue;
            }
            let Some(o) = &self.cmds[c].order else { continue };
            if o.ready_t > self.t {
                continue;
            }
            let needs_retarget = matches!(o.spec.target, Some(Target::Named(_))) && matches!(o.spec.kind, OrderKind::Attack | OrderKind::Shadow) && o.distributed && self.t >= o.retarget_t;
            if o.distributed && !needs_retarget {
                continue;
            }
            let spec = o.spec.clone();
            self.distribute(c, spec, needs_retarget);
        }
    }

    /// (slot_width_k) Frontage element e will have in formation `fid` (the formation the order puts
    /// it in), when its unit type may take it; else its present frontage.
    pub(crate) fn width_in_k(&self, e: usize, fid: Option<usize>, on: bool) -> f32 {
        let fid = fid.map(|f| self.reg.type_form(self.els[e].ut, f));
        match fid {
            Some(f) if on && f != self.els[e].form && self.reg.unit_formations[self.els[e].ut].contains(&f) => {
                let mut c = self.els[e].clone();
                c.form = f;
                c.ranks = match c.spawn_ranks { Some((sf, r)) if sf == f => r.max(1.0), _ => self.reg.formations[f].ranks.max(1.0) };
                self.recompute_dims(&mut c);
                c.width
            }
            _ => self.els[e].width,
        }
    }

    fn width_in(&self, e: usize, fid: Option<usize>) -> f32 {
        self.width_in_k(e, fid, self.tun.slot_width_k > 0.0)
    }

    fn natural_width_in(&self, c: usize, fid: Option<usize>) -> f32 {
        let mut w = 0.0;
        for &e in &self.cmds[c].elements {
            if self.els[e].active() {
                w += self.width_in(e, fid) + 8.0;
            }
        }
        for &ch in &self.cmds[c].children {
            w += self.natural_width_in(ch, fid) + 20.0;
        }
        w
    }

    fn distribute(&mut self, c: usize, spec: OrderSpec, retarget: bool) {
        if !retarget && std::env::var("BSIM_ORDLOG").is_ok() { eprintln!("ORD dist t={:.0} cmd={} kind={:?} tgt={:?}", self.t, self.cmds[c].id, spec.kind, spec.target); }
        // (chief_leaves) the commander-in-chief rides off the field with this command
        if self.tun.chief_leaves > 0.0 && spec.kind == OrderKind::LeaveField && spec.with_chief == Some(true) {
            let side = self.cmds[c].side as usize;
            if let Some(cc) = self.sides[side].root_cmd.and_then(|r| self.chief_of(r)) {
                if let Some(l) = self.cmds[cc].leader.as_mut().filter(|l| l.alive && !l.fled) {
                    l.fled = true;
                    let name = l.spec.name.clone();
                    self.event("leader_fled", side as i32, cc as i32, -1, format!("{name} leaves the field!"));
                    self.leader_lost_shock(cc, 0.25);
                }
            }
        }
        let deploy = spec.deploy.unwrap_or(DeployKind::Keep);
        // A routed command can still receive stations to rejoin. Use the
        // same definition at both levels of a Keep layout so a targetless
        // Hold cannot marshal all descendants at the map origin.
        let centroid = self.station_centroid(c).unwrap_or(V2::ZERO);
        // (no_pursue_k) sent at an enemy now beaten, with no pursuit: the bodies keep the stations
        // they were last given, on the ground where it was beaten, and do not follow its remnant
        // wherever that has run to (Hdt. 6.113; Gesta Henrici Quinti 13)
        if retarget && self.foe_beaten_off(c) {
            if let Some(o) = self.cmds[c].order.as_mut() {
                o.retarget_t = self.t + 90.0;
            }
            return;
        }
        let tgt = self.resolve_target(c, &spec.target);
        let tgt_whole = tgt;
        // (obj_done_k >= 4) a command attacking an enemy command goes at the part of it before it: the
        // centre of that command's bodies within the reach of its body nearest to us, not the centre of
        // the whole, which for a command scattered over the field (some fighting another of ours, some
        // rallying a kilometre off) is empty ground across the others' fights (Austerlitz s1, obj_done_k
        // 3: Valhubert's and Beker's brigades sent on against Liechtenstein's cuirassiers marched east
        // past the Nassau cuirassiers' melee, 250-400 m behind them, at 10:05, for the centre the
        // Lothringen and dragoon regiments drew 600-2000 m off)
        let tgt = match (&spec.target, tgt) {
            (Some(Target::Named(n)), Some(p)) if self.tun.obj_done_k >= 4.0 && spec.kind == OrderKind::Attack => {
                match self.cmd_ix.get(n).copied().filter(|&ci| self.cmds[ci].side != self.cmds[c].side) {
                    Some(ci) => {
                        let near = self.cmds[ci].all_elements.iter().copied().filter(|&e| self.els[e].fighting()).min_by(|&a, &b| self.els[a].pos.dist(centroid).total_cmp(&self.els[b].pos.dist(centroid)));
                        match near {
                            Some(k) => {
                                let (kp, kr) = (self.els[k].pos, self.els[k].engage_r);
                                let (mut s, mut m) = (V2::ZERO, 0.0f32);
                                for &e in &self.cmds[ci].all_elements {
                                    let el = &self.els[e];
                                    if el.fighting() && el.pos.dist(kp) <= kr {
                                        s += el.pos * el.men;
                                        m += el.men;
                                    }
                                }
                                Some(if m > 0.0 { s * (1.0 / m) } else { kp })
                            }
                            None => Some(p),
                        }
                    }
                    None => Some(p),
                }
            }
            (_, t) => t,
        };
        // (obj_done_k >= 5) the part before it only for a command its commander sent on after it took its
        // objective, against the enemy he sent it against: an attack ordered on a whole enemy command (a
        // wing against the phalanx, a tribune's circuit onto its rear) goes at that command's centre as
        // before (Cynoscephalae, obj_done_k 4 vs 3, seeds 0-3: 81.5 -> 68.0; mac_breaks .97 -> .44)
        let tgt = match (&spec.target, tgt_whole) {
            (Some(Target::Named(n)), Some(p)) if self.tun.obj_done_k >= 5.0 && spec.kind == OrderKind::Attack => {
                if std::env::var("BSIM_ORDLOG").is_ok() {
                    eprintln!("AIM t={:.0} cmd={} tgt={} whole={:.0},{:.0} near={:?} sent_on={}", self.t, self.cmds[c].id, n, p.x, p.y, tgt.map(|q| (q.x as i32, q.y as i32)), self.sent_on.get(&c) == Some(n));
                }
                if self.sent_on.get(&c) == Some(n) { tgt } else { Some(p) }
            }
            _ => tgt,
        };
        // (shadow) the station is short of the shadowed command, on our side of it
        let tgt = match (spec.kind, tgt) {
            (OrderKind::Shadow, Some(p)) => {
                let keep = spec.distance.unwrap_or(self.tun.cav_charge_dist);
                Some(p + (centroid - p).norm() * keep)
            }
            (_, t) => t,
        };
        // (aim_k) a command attacking an enemy command closes on the stretch of its front opposite itself
        let tgt = match (&spec.target, tgt) {
            (Some(Target::Named(n)), Some(p)) if (self.tun.aim_k as u32) & 1 != 0 && spec.kind == OrderKind::Attack => {
                match self.cmd_ix.get(n).copied().filter(|&ci| self.cmds[ci].side != self.cmds[c].side) {
                    Some(ci) => {
                        // fixed on first issue: a retarget follows the enemy without swinging round
                        // to whatever stretch now lies opposite (a wheeling or encircled enemy's
                        // mean facing turns, and the stretch opposite with it)
                        let off = match self.cmds[c].order.as_ref().and_then(|o| o.aim_off) {
                            Some(off) if retarget => off,
                            _ => self.aim_point(ci, p, centroid) - p,
                        };
                        if let Some(o) = self.cmds[c].order.as_mut() {
                            o.aim_off = Some(off);
                        }
                        Some(p + off)
                    }
                    None => Some(p),
                }
            }
            (_, t) => t,
        };
        let shadow_face = match (spec.kind, self.resolve_target(c, &spec.target)) {
            (OrderKind::Shadow, Some(p)) => Some((p - centroid).bearing()),
            _ => None,
        };
        let target = tgt.unwrap_or(centroid);
        let cur_face = self.mean_facing(c);
        let facing = match spec.facing.map(|f| f.to_radians()).or(shadow_face) {
            Some(f) => f,
            None => {
                if (target - centroid).len() > 30.0 {
                    if matches!(spec.kind, OrderKind::Withdraw | OrderKind::LeaveField | OrderKind::Feint) {
                        cur_face
                    } else {
                        (target - centroid).bearing()
                    }
                } else {
                    cur_face
                }
            }
        };
        // (route_march_k) a column marching by a route halts facing along its last leg
        let route_col = self.tun.route_march_k > 0.0 && spec.deploy == Some(DeployKind::Column) && !spec.via.is_empty();
        let facing = match spec.via.last() {
            Some(l) if route_col && spec.facing.is_none() && (target - V2::new(l[0], l[1])).len() > 1.0 => (target - V2::new(l[0], l[1])).bearing(),
            _ => facing,
        };
        // Keep the riders' target in step with the slots and waypoints
        // they receive, even if several orders replace one another in transit.
        self.cmds[c].distributed_foe = match &spec.target {
            Some(Target::Named(n)) => self.cmd_ix.get(n).copied()
                .filter(|&k| self.cmds[k].side != self.cmds[c].side)
                .map(|k| (k, spec.kind)),
            _ => None,
        };
        self.cmds[c].distributed_pursue = spec.pursue;
        {
            let o = self.cmds[c].order.as_mut().unwrap();
            o.distributed = true;
            o.retarget_t = self.t + 90.0;
            o.target_pos = target;
            o.facing = facing;
        }
        if !retarget && !matches!(spec.kind, OrderKind::Hold | OrderKind::Rally) {
            // nothing
        }
        // children slots
        enum Child {
            El(usize),
            Cmd(usize),
        }
        let mut kids: Vec<Child> = vec![];
        for &e in &self.cmds[c].elements {
            if self.els[e].active() {
                kids.push(Child::El(e));
            } else if !retarget && self.els[e].pursuing_off_field() {
                // Keep detached riders out of the formation layout. Reserve
                // the current order's destination for re-entry, replacing
                // any stale attack slot without interrupting the pursuit.
                // A routine update to a moving target is not a new order.
                // Losing that target must not strand riders at the exit.
                let el = &mut self.els[e];
                el.slot = match spec.retreat_offset {
                    Some([dx, dy]) => el.pos + V2::new(dx, dy),
                    None => tgt.unwrap_or(el.pos),
                };
            }
        }
        for &ch in &self.cmds[c].children {
            if self.cmds[ch].arrived {
                kids.push(Child::Cmd(ch));
            }
        }
        if kids.is_empty() {
            return;
        }
        let fwd = V2::from_bearing(facing);
        let right = fwd.perp();
        // A company still returning from a rally behind the new line is not
        // a rear rank. Use the post it is actually rejoining for both its
        // offset and its share of the layout centre. Never move the company
        // or report a different position to command, movement or combat.
        let withdrawing = self.tun.withdraw_slot_k > 0.0 && !retarget && spec.kind == OrderKind::Withdraw
            && deploy == DeployKind::Keep && matches!(spec.target, Some(Target::Pos(_)))
            && kids.len() > 1 && self.cmds[c].children.is_empty();
        let layout_pos = |w: &World, i: usize| -> V2 {
            let e = &w.els[i];
            if withdrawing && e.kind == Kind::Infantry && w.reg.formations[e.base_form].formed_order()
                && e.state == MState::Steady && e.routs > 0 && e.order_t > e.rout_t
                && e.mode == Mode::Hold && e.goal == e.slot && e.via.is_empty()
                && matches!(e.act, Act::Idle | Act::Moving) && e.charge.is_none()
                && !e.closing && !e.melee_any && e.contacts.is_empty()
                && e.pos.dist(e.slot) > 3.0 // same arrival tolerance as Hold in tactics.rs
                && (e.pos - target).dot(fwd) < 0.0 && (e.slot - target).dot(fwd) > 0.0
            {
                e.slot
            } else {
                e.pos
            }
        };
        let centroid = if withdrawing {
            let mut sum = V2::ZERO;
            let mut men = 0.0;
            for &i in &self.cmds[c].elements {
                let e = &self.els[i];
                if e.fighting() {
                    sum += layout_pos(self, i) * e.men;
                    men += e.men;
                }
            }
            if men > 0.0 { sum * (1.0 / men) } else { centroid }
        } else { centroid };
        let kid_pos = |w: &World, k: &Child| -> V2 {
            match k {
                Child::El(e) => layout_pos(w, *e),
                Child::Cmd(ch) => w.station_centroid(*ch).unwrap_or(centroid),
            }
        };
        // (slot_width_k) frontage in the formation the order puts the bodies in, not the one they
        // are in now: a brigade in march column (4 m wide) ordered to form a line of battalion
        // columns (36 m) otherwise gets slots 34 m apart and its columns stand inside each other
        let spec_form = spec.formation.as_deref().and_then(|f| self.reg.formation(f));
        let kid_w = |w: &World, k: &Child| -> f32 {
            match k {
                Child::El(e) => w.width_in(*e, spec_form),
                Child::Cmd(ch) => w.natural_width_in(*ch, spec_form),
            }
        };
        // (keep_dress_k) the across-front shifts (slot index, metres along `right`) that dress a pile
        // among a 'keep' order's bodies into line (dress_pile at the 3 m dressing tolerance): on the
        // order's issue only, among bodies not fighting; nothing on a retarget
        let dress_shift = |w: &World, kids: &[Child], slots: &[V2]| -> Vec<(usize, f32)> {
            let mut ls: Vec<(f32, f32, f32, f32)> = Vec::new();
            let mut ix: Vec<usize> = Vec::new();
            for (n, k) in kids.iter().enumerate() {
                if let Child::El(e) = k {
                    if retarget || w.els[*e].melee_any || !w.els[*e].contacts.is_empty() || !w.els[*e].fighting() {
                        continue;
                    }
                    let r = slots[n] - target;
                    ls.push((r.dot(right), r.dot(fwd), kid_w(w, k), w.els[*e].depth));
                    ix.push(n);
                }
            }
            let lat = dress_pile(&ls, 3.0);
            ix.iter().enumerate().map(|(m, &n)| (n, lat[m] - ls[m].0)).collect()
        };
        let mut slots: Vec<V2> = Vec::with_capacity(kids.len());
        let mut reforming = false;
        match deploy {
            DeployKind::Keep => {
                // rotate the current arrangement about its centroid to the new facing, then translate
                let rot = wrap_angle(facing - cur_face);
                let (s, co) = rot.dsin_cos();
                let rotv = |d: V2| V2::new(d.x * co - d.y * s, d.x * s + d.y * co);
                // (aim_k) an attack puts the head of the arrangement on the objective, not its centroid
                let mut head = 0.0f32;
                if (self.tun.aim_k as u32) & 2 != 0 && spec.kind == OrderKind::Attack && !spec.from_parent {
                    head = f32::NEG_INFINITY;
                    for &e in &self.cmds[c].all_elements {
                        let el = &self.els[e];
                        if el.fighting() {
                            head = head.max(rotv(el.pos - centroid).dot(fwd) + 0.5 * el.depth);
                        }
                    }
                    if !head.is_finite() {
                        head = 0.0;
                    }
                }
                // Check both a counterattack and a rally (rally_k 2) at distribution.
                // A change to loose order or a reinforcement without a station during
                // the commander's processing delay makes the old layout unsafe.
                let order = self.cmds[c].order.as_mut().unwrap();
                let saved = if retarget {
                    order.keep_arr.take()
                } else {
                    let counterattack = order.keep_arr.is_some();
                    order.keep_arr.take().or_else(|| order.issued_arr.take()).filter(|arr| {
                        kids.len() > 1
                            && (counterattack || kids.iter().any(|k| matches!(k, Child::El(i) if self.els[*i].state == MState::Rallying)))
                            && kids.iter().all(|k| {
                                let Child::El(i) = k else { return false };
                                self.reg.formations[self.els[*i].base_form].formed_order()
                                    && arr.iter().any(|x| x.0 == *i as i64)
                            })
                    })
                };
                reforming = !retarget && saved.is_some();
                if self.tun.keep_arr_k > 0.0 || saved.is_some() {
                    // (keep_arr_k) the arrangement is the one the bodies stood in when the order was
                    // given, carried to each new aim point as a whole; re-reading it from where the
                    // bodies stand at every retarget sends a free body on by the whole gap between
                    // the target and a centroid held back by its engaged fellows, again at each
                    // retarget, without bound (Leuctra s1: allied hoplites 1, 13:30-13:46, from
                    // y 1022 to 509, 450 m beyond the Boeotian wing it was sent against)
                    let key = |k: &Child| -> i64 {
                        match k {
                            Child::El(e) => *e as i64,
                            Child::Cmd(ch) => -1 - *ch as i64,
                        }
                    };
                    let mut arr = saved.unwrap_or_default();
                    for k in &kids {
                        let kk = key(k);
                        let local = match arr.iter().find(|x| x.0 == kk) {
                            Some(x) => x.1,
                            None => {
                                let r = rotv(kid_pos(self, k) - centroid);
                                let l = V2::new(r.dot(right), r.dot(fwd) - head);
                                arr.push((kk, l));
                                l
                            }
                        };
                        slots.push(target + right * local.x + fwd * local.y);
                    }
                    // (keep_dress_k) ... and a pile is dressed into line when the arrangement is fixed, on
                    // the order's issue, so the arrangement kept is the dressed one (before 2026-12-09
                    // keep_dress_k never acted under keep_arr_k: the dressing sat in the other branch)
                    if self.tun.keep_dress_k > 0.0 && !retarget {
                        for (n, dx) in dress_shift(self, &kids, &slots) {
                            slots[n] = slots[n] + right * dx;
                            if let Child::El(e) = kids[n] {
                                if let Some(x) = arr.iter_mut().find(|x| x.0 == e as i64) {
                                    x.1.x += dx;
                                }
                            }
                        }
                    }
                    if let Some(o) = self.cmds[c].order.as_mut() {
                        o.keep_arr = Some(arr);
                    }
                } else {
                    for k in &kids {
                        let r = rotv(kid_pos(self, k) - centroid);
                        slots.push(target + r - fwd * head);
                    }
                    if self.tun.keep_dress_k > 0.0 {
                        // (keep_dress_k) a pile is dressed into line, not kept
                        for (n, dx) in dress_shift(self, &kids, &slots) {
                            slots[n] = slots[n] + right * dx;
                        }
                    }
                }
            }
            DeployKind::Line | DeployKind::Echelon | DeployKind::Lines | DeployKind::Column => {
                // order kids left-to-right by their lateral position relative to new facing
                let mut order: Vec<usize> = (0..kids.len()).collect();
                order.sort_by(|&a, &b| {
                    let pa = (kid_pos(self, &kids[a]) - centroid).dot(right);
                    let pb = (kid_pos(self, &kids[b]) - centroid).dot(right);
                    pa.partial_cmp(&pb).unwrap_or(std::cmp::Ordering::Equal)
                });
                let nlines = if deploy == DeployKind::Lines { spec.lines.unwrap_or(2).max(1) as usize } else { 1 };
                let line_gap = spec.line_gap.unwrap_or(if self.era == Era::Ancient { 60.0 } else { 150.0 });
                slots = vec![V2::ZERO; kids.len()];
                if deploy == DeployKind::Column && route_col {
                    // (route_march_k) the column halts on the route: the head at the destination, the
                    // bodies behind strung back along the road they came by, in the order they stand
                    // along it (the body furthest along takes the head)
                    let mut fw: Vec<V2> = spec.via.iter().map(|p| V2::new(p[0], p[1])).collect();
                    fw.push(target);
                    let mut rem = vec![0.0f32; fw.len()];
                    for k in (0..fw.len() - 1).rev() {
                        rem[k] = rem[k + 1] + fw[k].dist(fw[k + 1]);
                    }
                    let to_go = |kid: &Child| -> f32 {
                        let p = kid_pos(self, kid);
                        // A tracking update moves the destination but does
                        // not reissue waypoints the element has passed.
                        if let (true, Child::El(i)) = (retarget, kid) {
                            let mut prev = p;
                            let mut distance = 0.0;
                            for &point in &self.els[*i].via {
                                distance += prev.dist(point);
                                prev = point;
                            }
                            return distance + prev.dist(target);
                        }
                        // Rank by the waypoints this body will actually
                        // receive. A shortcut to any later leg can put the
                        // first arrival in the last slot, blocking the road.
                        let k = route_entry(p, &fw[..spec.via.len()]);
                        p.dist(fw[k]) + rem[k]
                    };
                    let mut by_route: Vec<_> = kids.iter().enumerate().map(|(ki, kid)| (to_go(kid), ki)).collect();
                    by_route.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let back_pts: Vec<V2> = fw.iter().rev().copied().collect();
                    let mut back = 0.0f32;
                    for &(_, ki) in &by_route {
                        let mut s = back;
                        let mut at = None;
                        for k in 0..back_pts.len() - 1 {
                            let l = back_pts[k].dist(back_pts[k + 1]);
                            if s <= l {
                                at = Some(back_pts[k].lerp(back_pts[k + 1], s / l.max(1e-6)));
                                break;
                            }
                            s -= l;
                        }
                        // beyond the route's start: on along its first leg
                        let n = back_pts.len();
                        slots[ki] = at.unwrap_or_else(|| back_pts[n - 1] + (back_pts[n - 1] - back_pts[n - 2]).norm() * s);
                        back += match &kids[ki] {
                            Child::El(e) => self.els[*e].depth + spec.gap.unwrap_or(10.0),
                            Child::Cmd(_) => line_gap,
                        };
                    }
                } else
                if deploy == DeployKind::Column {
                    let mut back = 0.0;
                    for &ki in &order {
                        slots[ki] = target - fwd * back;
                        back += match &kids[ki] {
                            Child::El(e) => self.els[*e].depth + spec.gap.unwrap_or(10.0),
                            Child::Cmd(_) => line_gap,
                        };
                    }
                } else {
                    let per = order.len().div_ceil(nlines);
                    for (li, chunk) in order.chunks(per).enumerate() {
                        let widths: Vec<f32> = chunk.iter().map(|&ki| kid_w(self, &kids[ki])).collect();
                        let sumw: f32 = widths.iter().sum();
                        let n = chunk.len() as f32;
                        let gap = match spec.frontage {
                            Some(f) => ((f - sumw) / (n - 1.0).max(1.0)).max(0.0),
                            None => spec.gap.unwrap_or(10.0),
                        };
                        let total = sumw + gap * (n - 1.0);
                        let mut x = -total * 0.5;
                        for (j, &ki) in chunk.iter().enumerate() {
                            let cx = x + widths[j] * 0.5;
                            let back = li as f32 * line_gap + if deploy == DeployKind::Echelon { j as f32 * line_gap * 0.5 } else { 0.0 };
                            slots[ki] = target + right * cx - fwd * back;
                            x += widths[j] + gap;
                        }
                    }
                }
            }
        }
        // Remember the actual order, including its dress and depth, before the first retarget.
        // A withdrawal ordered into line also has definite posts for a counterattack.
        // Do not learn a Keep layout from a previous rout or from bodies out fighting or pursuing.
        let withdrawal_line = spec.kind == OrderKind::Withdraw && deploy == DeployKind::Line;
        if !retarget && (withdrawal_line || (self.tun.rally_k >= 2.0 && spec.kind == OrderKind::Attack))
            && self.cmds[c].children.is_empty() && kids.len() > 1
        {
            let issued = kids.iter().zip(&slots).map(|(k, slot)| {
                let Child::El(i) = k else { return None };
                let e = &self.els[*i];
                // A repulse can put a body into Rallying without a recorded rout.
                let scattered = e.routs > 0 || e.state.fleeing() || e.state == MState::Rallying
                    || !matches!(e.act, Act::Idle | Act::Moving);
                if e.kind != Kind::Infantry || !self.reg.formations[e.base_form].formed_order()
                    || (deploy == DeployKind::Keep && !reforming && scattered)
                {
                    return None;
                }
                let d = *slot - target;
                Some((*i as i64, V2::new(d.dot(right), d.dot(fwd))))
            }).collect();
            self.cmds[c].order.as_mut().unwrap().issued_arr = issued;
        }
        // (close_k) the interval each body is drawn up at: to the nearest body abreast in these slots
        let mut ivals: Vec<f32> = vec![-1.0; kids.len()];
        if !retarget {
            for a in 0..kids.len() {
                let Child::El(ea) = kids[a] else { continue };
                for b in 0..kids.len() {
                    let Child::El(eb) = kids[b] else { continue };
                    if a == b {
                        continue;
                    }
                    let d = slots[b] - slots[a];
                    if d.dot(fwd).abs() > 0.5 * (self.els[ea].depth + self.els[eb].depth) + 10.0 {
                        continue;
                    }
                    let g = (d.dot(right).abs() - 0.5 * (kid_w(self, &kids[a]) + kid_w(self, &kids[b]))).max(0.0);
                    if ivals[a] < 0.0 || g < ivals[a] {
                        ivals[a] = g;
                    }
                }
            }
        }
        for (ki, (k, slot)) in kids.iter().zip(slots).enumerate() {
            if let Child::El(e) = k {
                if !retarget {
                    self.els[*e].interval = ivals[ki];
                    self.els[*e].closing = false;
                }
            }
            if retarget {
                // tracking a moving enemy only updates where our own bodies are heading; it does not
                // re-issue the order (which would wipe waypoints and subordinates' own later orders)
                if let Child::El(e) = k {
                    // (resupply) not the bodies gone back to the carts for arrows
                    let supplying = self.resupply_due(*e);
                    let el = &mut self.els[*e];
                    if el.repulsed {
                        el.slot = slot;
                        continue;
                    }
                    let shadowing = spec.kind == OrderKind::Shadow && matches!(el.mode, Mode::Move | Mode::Hold);
                    if shadowing {
                        el.mode = Mode::Move;
                        el.goal_facing = facing;
                    }
                    if (el.mode == Mode::Attack || shadowing) && el.via.is_empty() && !supplying {
                        // Attack resumes from the updated slot after timed evasion.
                        // Overwriting goal mid-escape sends the evader running straight
                        // back towards the threat. Shadow uses Move and follows goal.
                        if shadowing || el.act != Act::Evading || el.evade_left <= 0.0 {
                            el.goal = slot;
                        }
                        el.slot = slot;
                        el.axis = facing;
                    }
                }
                continue;
            }
            match k {
                Child::El(e) => self.apply_to_element(*e, &spec, slot, facing),
                Child::Cmd(ch) => {
                    // (cascade_k) a sub-command's own order issued after this one stands
                    let my_origin = self.cmds[c].order.as_ref().map(|o| o.origin).unwrap_or(0);
                    if self.tun.cascade_k > 0.0 && self.cmds[*ch].order.as_ref().map(|o| !o.spec.from_parent && o.origin > my_origin).unwrap_or(false) {
                        if std::env::var("BSIM_ORDLOG").is_ok() { eprintln!("ORD keep t={:.0} cmd={} keeps its own newer order", self.t, self.cmds[*ch].id); }
                        continue;
                    }
                    let mut sub = spec.clone();
                    sub.target = Some(Target::Pos([slot.x, slot.y]));
                    sub.retire_to = spec.retire_to.map(|p| {
                        let r = retire_slot(p, target, slot);
                        [r.x, r.y]
                    });
                    sub.from_parent = true;
                    sub.facing = Some(facing.to_degrees());
                    // a sub-command allotted a stretch of the parent's line forms line on that stretch;
                    // rotating its current arrangement instead would turn a column of march into a deep
                    // file pointed at the enemy (Cynoscephalae: the left came up in column, Polybius 25.6)
                    match deploy {
                        DeployKind::Line | DeployKind::Lines | DeployKind::Echelon => {
                            sub.deploy = Some(DeployKind::Line);
                            sub.frontage = Some(self.natural_width_in(*ch, spec_form));
                        }
                        DeployKind::Column => {
                            sub.deploy = Some(DeployKind::Column);
                            sub.frontage = None;
                        }
                        _ => {
                            sub.deploy = Some(DeployKind::Keep);
                            sub.frontage = None;
                        }
                    }
                    self.cascade_origin = Some(my_origin);
                    if retarget {
                        sub.immediate = true;
                        self.set_order(*ch, sub, true);
                    } else if self.tun.retreat_imm > 0.0 && spec.immediate && (self.tun.retreat_imm < 2.0 || self.sides[self.cmds[c].side as usize].broken) {
                        // (retreat_imm) an immediate order stays immediate down the tree
                        sub.immediate = true;
                        self.set_order(*ch, sub, true);
                    } else {
                        // subordinate processes it after a short delay (voice/ADC)
                        self.set_order(*ch, sub, false);
                    }
                    self.cascade_origin = None;
                }
            }
        }
    }

    pub fn apply_to_element(&mut self, ei: usize, spec: &OrderSpec, slot: V2, facing: f32) {
        let doctrine_style = self.cmds[self.els[ei].cmd].doctrine.attack_style;
        let fid = spec.formation.as_ref().and_then(|f| self.reg.formation(f));
        let ut = self.els[ei].ut;
        let fid = fid.map(|f| self.reg.type_form(ut, f));
        let allowed = fid.map(|f| self.reg.unit_formations[ut].contains(&f)).unwrap_or(false);
        let retreat = self.sides[self.els[ei].side as usize].retreat;
        let e = &mut self.els[ei];
        if e.state.out() || (spec.kind == OrderKind::Surrender && !e.present) {
            return;
        }
        e.order_t = self.t;
        // Rejoin will apply the standing order once the unit has re-formed.
        // Replacing the live recoil goal with the new station can send the
        // retreat back at the enemy or declare it complete in hand contact.
        if e.repulsed && spec.kind != OrderKind::Surrender {
            e.slot = slot;
            return;
        }
        e.goal_facing = facing;
        e.axis = facing;
        e.slot = slot;
        // A battery keeps its halt near the engagement boundary only
        // while following the same order, even if the target stays visible.
        if e.kind == Kind::Artillery {
            e.eng_tgt = None;
        }
        // A fresh order can put the destination on the other side of a cliff
        // even within the old route's retarget tolerance. Tracking a moving
        // target bypasses apply_to_element and keeps the route and cooldown.
        e.route.clear();
        e.route_for = crate::path::UNPLANNED;
        e.route_t = 0.0;
        e.via = spec.via.iter().map(|p| V2::new(p[0], p[1])).collect();
        // (route_march_k) a body whose slot lies on the route (a column halted on the road) leaves
        // off the waypoints beyond it; and a body standing beside the route takes it from the
        // nearest point, not from its start: the waypoints of the legs it is past are dropped when
        // a later leg of the route is nearer to it than the route's first point. A body that has
        // gone on ahead (Hydarnes' Immortals round the Phocian peak) does not march back to the
        // head of the path through the column filing on behind it
        if self.tun.route_march_k > 0.0 && e.via.len() >= 2 {
            let v: Vec<V2> = e.via.iter().copied().collect();
            let on = (0..v.len() - 1).map(|k| (crate::geom::dist_point_segment(slot, v[k], v[k + 1]), k)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, k)) = on {
                if d < 1.0 {
                    e.via.truncate(k + 1);
                }
            }
        }
        if self.tun.route_march_k > 0.0 && e.present && e.via.len() >= 2 {
            // (the route is the waypoints' line: the last leg, from the last waypoint to the body's
            // place, is its approach, not a leg to join)
            let skip = route_entry(e.pos, e.via.make_contiguous());
            e.via.drain(..skip);
        }
        e.ordered_via = e.via.len();
        e.completed_via = false;
        e.pace = match spec.pace.as_deref() {
            Some("quick") => 1,
            Some("run") => 2,
            _ => 0,
        };
        // A general advance can include batteries. Keep their unit default
        // (world.rs udef_style) unless this order specifies a style. Inheriting
        // the infantry's Shock style sends them to an occupied centre forever.
        if e.ordered_assault {
            e.style = AttackStyle::Skirmish;
        }
        e.ordered_assault = spec.kind == OrderKind::Attack && spec.style == Some(AttackStyle::Shock)
            && e.kind == Kind::Infantry && self.reg.unit_types[e.ut].skirmisher;
        if e.ordered_assault {
            e.evade_left = 0.0;
            e.skirm_back = None;
            e.skirm_gate = None;
            if e.act == Act::Evading {
                e.act = Act::Moving;
            }
        }
        // A fresh attack and a tracking update both change the station.
        // Neither may turn a live escape into an advance at evasion speed.
        // Explicit light-foot assaults above cancel the escape first.
        if spec.kind != OrderKind::Attack || e.act != Act::Evading || e.evade_left <= 0.0 {
            e.goal = slot;
        }
        if matches!(e.kind, Kind::Artillery | Kind::Engine) {
            e.style = spec.style.unwrap_or(AttackStyle::Fire);
        } else if self.tun.horse_doctrine_k > 0.0 && e.kind == Kind::Cavalry && !self.reg.unit_types[e.ut].skirmisher {
            // At Cowpens the 17th inherited the infantry's volley requirement
            // and waited for a shot before charging the retiring militia.
            // Restore the mounted default when an explicit order expires.
            let inherited = match doctrine_style {
                Some(AttackStyle::Fire | AttackStyle::FireThenCharge) | None => AttackStyle::Shock,
                Some(style) => style,
            };
            e.style = spec.style.unwrap_or(inherited);
        } else if let Some(s) = spec.style.or(doctrine_style) {
            // skirmishers keep skirmishing unless explicitly told otherwise
            if spec.style.is_some() || e.style != AttackStyle::Skirmish {
                e.style = s;
            }
        }
        e.pursue_ok = spec.pursue.unwrap_or(false);
        e.seek_flanks = spec.seek_flanks;
        e.volleys_then_retire = spec.volleys_then_retire;
        e.retire_to = spec.retire_to.map(|p| {
            // Rejoining the order uses the same slot even if the body has since moved.
            let target = self.cmds[e.cmd].order.as_ref().filter(|o| o.distributed).map_or(slot, |o| o.target_pos);
            retire_slot(p, target, slot)
        });
        e.fire_on = spec.fire_on.map(|p| V2::new(p[0], p[1]));
        e.volleys = 0;
        e.charge = None;
        e.charge_decided = false;
        e.walk_up = 0.0;
        if allowed {
            let f = fid.unwrap();
            e.base_form = f;
            if f != e.form && f != e.form_target {
                e.form_target = f;
                e.form_left = -1.0; // start change at next movement tick
            }
        } else if e.kind == Kind::Artillery && self.reg.formations[e.base_form].limbered
            && matches!(spec.kind, OrderKind::Attack | OrderKind::Bombard)
        {
            // A battery drawn up for travel stays that way until ordered into
            // action. Give limber_choice its deployed formation, leaving the
            // timing of the change to the normal movement and deployment rules.
            if let Some(&base) = self.reg.unit_formations[ut].iter().find(|&&f| {
                let form = &self.reg.formations[f];
                !form.limbered && form.id == self.reg.unit_types[ut].default_formation
            }) {
                e.base_form = base;
            }
        }
        e.mode = match spec.kind {
            OrderKind::Move | OrderKind::Shadow => Mode::Move,
            OrderKind::Attack => Mode::Attack,
            OrderKind::Hold => Mode::Hold,
            OrderKind::Withdraw => Mode::Withdraw,
            OrderKind::Bombard => Mode::Bombard,
            OrderKind::Skirmish => Mode::Skirmish,
            OrderKind::Feint => {
                e.feint_left = spec.distance.unwrap_or(300.0);
                Mode::Feint
            }
            OrderKind::RotateLines => Mode::Hold,
            OrderKind::Rally => Mode::Rally,
            OrderKind::LeaveField => {
                e.goal = e.pos + retreat * 5000.0;
                Mode::Leave
            }
            OrderKind::Surrender => Mode::Hold,
        };
        if spec.kind == OrderKind::Surrender {
            self.accept_surrender(ei);
        } else if e.mode == Mode::Feint {
            e.goal = e.pos + retreat * e.feint_left;
        }
    }

    fn near_witnesses(&self, c: usize, reached_only: bool) -> impl Iterator<Item = usize> + '_ {
        let require_slot = reached_only && self.tun.reached_k > 0.0;
        self.cmds[c].all_elements.iter().copied().filter(move |&i| {
            self.els[i].fighting() && (!require_slot || self.at_order_slot(c, &self.els[i]))
        })
    }

    fn near_centre(&self, c: usize, reached_only: bool) -> Option<V2> {
        if !reached_only || self.tun.reached_k <= 0.0 {
            return self.cmd_centroid(c);
        }
        let mut sum = V2::ZERO;
        let mut men = 0.0;
        for i in self.near_witnesses(c, true) {
            let e = &self.els[i];
            sum += e.pos * e.men;
            men += e.men;
        }
        (men > 0.0).then(|| sum * (1.0 / men))
    }

    /// Both proximity measures and their diagnostics use the same opponents.
    /// An unresolved name in a standalone condition must never widen the query.
    fn near_opponents<'a>(&'a self, c: usize, enemy: Option<&str>, kind: Option<&'a str>) -> impl Iterator<Item = (usize, &'a Element)> + 'a {
        let side = self.cmds[c].side;
        let selected = enemy.map(|id| self.cmd_ix.get(id)
            .map(|&k| self.cmds[k].all_elements.as_slice()).unwrap_or_default());
        self.els.iter().enumerate().filter(move |(j, e)| {
            e.side != side && e.fighting() && arm_is(e.kind, kind) && selected.is_none_or(|ids| ids.contains(j))
        })
    }

    /// (BSIM_DEBUG_NEAR) both measures of an unfiltered enemy_near condition.
    pub fn near_measures(&self, c: usize) -> (f32, f32) {
        self.filtered_near_measures(c, false, None, None)
    }

    fn filtered_near_measures(&self, c: usize, reached_only: bool, enemy: Option<&str>, kind: Option<&str>) -> (f32, f32) {
        let centre = self.near_centre(c, reached_only);
        let mine: Vec<_> = self.near_witnesses(c, reached_only).map(|i| self.obb_of(i)).collect();
        let (mut cen, mut g) = (f32::MAX, f32::MAX);
        for (j, e) in self.near_opponents(c, enemy, kind) {
            if let Some(p) = centre {
                cen = cen.min(e.pos.dist(p));
            }
            let o = self.obb_of(j);
            for m in &mine {
                g = g.min(m.gap(&o));
            }
        }
        (cen, g)
    }

    fn dbg_near(&self, c: &Condition, out: &mut String) {
        match c {
            Condition::EnemyNear { command, dist, gap, enemy, kind, reached_only } => {
                if let Some(&ci) = self.cmd_ix.get(command) {
                    let (a, b) = self.filtered_near_measures(ci, *reached_only, enemy.as_deref(), kind.as_deref());
                    if let Some(id) = enemy {
                        out.push_str(&format!("enemy={id}:"));
                    }
                    out.push_str(&format!("{}:dist{:.0}:gap{:?}:cen{:.0}:rect{:.0};", command, dist, gap, a, b));
                }
            }
            Condition::All(v) | Condition::Any(v) => v.iter().for_each(|x| self.dbg_near(x, out)),
            _ => {}
        }
    }

    /// A brief contact can fall between script polls. Observe the contacts made by
    /// perceive each tick, from the enemy's side so the face belongs to the enemy.
    pub(crate) fn observe_script_contacts(&mut self) {
        if self.script_contacts.is_empty() {
            return;
        }
        for (&(command, enemy), faces) in &mut self.script_contacts {
            let attackers = &self.cmds[command].all_elements;
            for &i in &self.cmds[enemy].all_elements {
                let body = &self.els[i];
                if !body.active() {
                    continue;
                }
                for &(other, face) in &body.contacts {
                    if attackers.contains(&(other as usize)) {
                        *faces |= 1u8 << face;
                    }
                }
            }
        }
    }

    /// Scripted orders whose time/conditions are met get issued.
    pub fn run_script(&mut self) {
        // (`fought`) latch: a command whose bodies are in hand contact has fought
        for c in 0..self.cmds.len() {
            if !self.cmds[c].fought && self.cmds[c].all_elements.iter().any(|&e| self.els[e].melee_any) {
                self.cmds[c].fought = true;
            }
        }
        // (routed_k >= 3) "the source says the body broke, fled or was beaten" is an event: once a
        // command has been beaten that far, a later rally does not undo it (Hydaspes s2: Porus'
        // son's sortie broke at 07:03 and rallied by 07:37, and Alexander's attack, written
        // against the sortie's rout at 07:40, never came)
        if self.tun.routed_k >= 3.0 {
            for c in 0..self.cmds.len() {
                let f = self.cmd_beaten_frac(c);
                if f > self.cmds[c].beaten_peak {
                    self.cmds[c].beaten_peak = f;
                }
            }
        }
        if crate::dbg_env("BSIM_DEBUG_NEAR").is_some() && (self.t / 30.0).floor() != ((self.t - self.dt) / 30.0).floor() {
            for i in 0..self.script.len() {
                if self.script[i].fired || self.t < self.script[i].at_s {
                    continue;
                }
                let mut s = String::new();
                if let Some(c) = &self.script[i].entry.when { self.dbg_near(c, &mut s); }
                if let Some(c) = &self.script[i].entry.sourced_when { s.push('|'); self.dbg_near(c, &mut s); }
                if s.contains("cen") {
                    eprintln!("NEAR t={:.0} idx={} {}", self.t, i, s);
                }
            }
        }
        for i in 0..self.script.len() {
            if self.script[i].fired || self.t < self.script[i].at_s {
                continue;
            }
            // (sourced_k) the condition re-derived from the sources, where the scenario has one
            let when = if self.tun.sourced_k > 0.0 && self.script[i].entry.sourced_when.is_some() { &self.script[i].entry.sourced_when } else { &self.script[i].entry.when };
            let ok = match when {
                None => true,
                Some(c) => self.eval_cond(c),
            };
            if !ok {
                continue;
            }
            self.script[i].fired = true;
            let e = self.script[i].entry.clone();
            if std::env::var("BSIM_ORDLOG").is_ok() {
                let mut rr = String::new();
                if let Some(c) = &e.when { self.dbg_routed(c, &mut rr); self.dbg_near(c, &mut rr); }
                eprintln!("ORD fire t={:.0} idx={} to={} kind={:?} at_s={:.0} routed=[{}]", self.t, i, e.to, e.order.kind, self.script[i].at_s, rr);
            }
            let to = self.cmd_ix[&e.to];
            let from = e.from.as_ref().and_then(|f| self.cmd_ix.get(f).copied());
            let note = if e.note.is_empty() { format!("{:?}", e.order.kind) } else { e.note.clone() };
            self.send_order(from, to, e.order, note);
        }
    }

    fn dbg_routed(&self, c: &Condition, out: &mut String) {
        match c {
            Condition::Routed { command, frac } | Condition::StrengthBelow { command, frac } => {
                if let Some(&ci) = self.cmd_ix.get(command) {
                    let (mut p0, mut fl) = (0.0f32, 0.0f32);
                    for &e in &self.cmds[ci].all_elements {
                        let el = &self.els[e];
                        if !el.counted_for_rout() { continue; }
                        p0 += el.men0;
                        if el.state.fleeing() && !el.feigning { fl += el.men; }
                    }
                    out.push_str(&format!("{}:thr{:.2}:engine{:.3}:fleeing{:.3};", command, frac, self.cmd_routing_frac(ci), fl / p0.max(1.0)));
                }
            }
            Condition::All(v) | Condition::Any(v) => for x in v { self.dbg_routed(x, out) },
            _ => {}
        }
    }

    /// Observe the watched force leaving its deployment, even if its
    /// movement increases the distance to the observer (Hydaspes). A
    /// turn in place, a single scout or fugitives do not move the line.
    fn departed_toward(&self, c: usize, enemy: usize, observer: usize, arm: Option<&str>, frac: f32) -> bool {
        let Some(destination) = self.cmd_centroid(enemy) else { return false };
        let selected = self.cmds[c].all_elements.iter().copied().filter(|&i| arm_is(self.els[i].kind, arm));
        let (mut origin, mut strength) = (V2::ZERO, 0.0);
        for i in selected.clone() {
            let men = self.els[i].men0;
            strength += men;
            origin += self.initial_fronts[i].c * men;
        }
        if strength <= 0.0 {
            return false;
        }
        let forward = (destination - origin * (1.0 / strength)).norm();
        let edge = selected.clone().map(|i| {
            let start = &self.initial_fronts[i];
            start.c.dot(forward) + start.proj_extent(forward)
        }).fold(f32::NEG_INFINITY, f32::max);
        let mut seen = 0.0;
        for i in selected {
            let e = &self.els[i];
            if !e.fighting() || e.vel.dot(forward) <= 0.0 || e.vel.dot(destination - e.pos) <= 0.0 {
                continue;
            }
            let body = self.obb_of(i);
            let rear = e.pos.dot(forward) - body.proj_extent(forward);
            if rear <= edge {
                continue;
            }
            let visibility = self.env.vis_range(self.terrain.elev_at(e.pos));
            if self.cmds[observer].all_elements.iter().any(|&j| {
                let watcher = &self.els[j];
                let witness = self.obb_of(j);
                watcher.fighting() && watcher.pos.dot(forward) + witness.proj_extent(forward) < rear
                    && body.gap(&witness) <= visibility.min(self.env.vis_range(self.terrain.elev_at(watcher.pos)))
                    && self.terrain.los_k(watcher.pos, self.reg.unit_types[watcher.ut].eye,
                        e.pos, self.reg.unit_types[e.ut].eye, self.tun.los_own_k > 0.0) >= 0.15
            }) {
                seen += e.men;
            }
        }
        seen >= strength * frac
    }

    pub fn eval_cond(&self, c: &Condition) -> bool {
        let ci = |n: &str| self.cmd_ix.get(n).copied();
        match c {
            Condition::After { time } => self.t >= self.parse_t(time),
            Condition::DepartedToward { command, enemy, observer, kind, frac } => {
                let (Some(a), Some(b), Some(o)) = (ci(command), ci(enemy), ci(observer)) else { return false };
                self.departed_toward(a, b, o, kind.as_deref(), *frac)
            }
            Condition::ZoneHeld { zone, side } => {
                let si = self.sides.iter().position(|s| &s.id == side).map(|x| x as i8).unwrap_or(-2);
                self.zones.iter().any(|z| &z.id == zone && z.owner == si)
            }
            Condition::ZoneSecured { zone, command, frac } => {
                let Some(c) = ci(command) else { return false };
                let Some(z) = self.zones.iter().find(|z| &z.id == zone) else { return false };
                let cmd = &self.cmds[c];
                let men: f32 = cmd.all_elements.iter().map(|&i| &self.els[i])
                    .filter(|e| e.fighting() && z.shape.contains(e.pos)).map(|e| e.men).sum();
                men > 0.0 && men >= cmd.men0 * frac && self.current_control(z) == Some(cmd.side as usize)
            }
            Condition::StrengthBelow { command, frac } => ci(command).map(|c| 1.0 - self.cmd_routing_frac(c) - self.cmd_losses(c) / self.cmds[c].men0.max(1.0) * 0.0 < *frac).unwrap_or(false),
            Condition::Routed { command, frac } => ci(command)
                .map(|c| {
                    let f = if self.tun.routed_k >= 3.0 {
                        self.cmds[c].beaten_peak.max(self.cmd_beaten_frac(c))
                    } else if self.tun.routed_k >= 2.0 {
                        self.cmd_beaten_frac(c)
                    } else if self.tun.routed_k > 0.0 {
                        self.cmd_fled_frac(c)
                    } else {
                        self.cmd_routing_frac(c)
                    };
                    f >= *frac
                })
                .unwrap_or(false),
            Condition::Withdrawing { command, frac } => ci(command).map(|c| self.cmd_withdrawing_frac(c) >= *frac).unwrap_or(false),
            Condition::Reached { command, frac } if self.tun.reached_k > 0.0 => ci(command).map(|c| self.cmd_reached_frac(c) >= *frac).unwrap_or(false),
            Condition::Reached { command, frac } => ci(command).map(|c| self.cmd_withdrawing_frac(c) >= *frac).unwrap_or(false),
            // (near_gap) the nearest gap between any of the command's bodies and an enemy body
            Condition::EnemyNear { command, dist, gap, enemy, kind, reached_only } if self.tun.near_gap > 0.0 => ci(command)
                .map(|c| {
                    let dist = &gap.unwrap_or(*dist);
                    let mine: Vec<_> = self.near_witnesses(c, *reached_only).map(|i| self.obb_of(i)).collect();
                    self.near_opponents(c, enemy.as_deref(), kind.as_deref()).any(|(j, e)| {
                        let (w, d) = (e.width, e.depth);
                        mine.iter().any(|m| !m.surely_clear_of(e.pos, w, d, *dist) && m.gap(&self.obb_of(j)) < *dist)
                    })
                })
                .unwrap_or(false),
            Condition::EnemyNear { command, dist, enemy, kind, reached_only, .. } => ci(command)
                .and_then(|c| self.near_centre(c, *reached_only).map(|p| (c, p)))
                .map(|(c, p)| self.near_opponents(c, enemy.as_deref(), kind.as_deref()).any(|(_, e)| e.pos.dist(p) < *dist))
                .unwrap_or(false),
            // (near_level_k) enemy_near with a bearing: the enemy level with or past the body's front
            Condition::EnemyLevel { command, gap, kind } => ci(command)
                .map(|c| {
                    let level = self.tun.near_level_k > 0.0;
                    let side = self.cmds[c].side;
                    let mine: Vec<crate::geom::Obb> = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].fighting()).map(|&e| self.obb_of(e)).collect();
                    // the command's front axis: the mean of its bodies' facings (a body turned to meet
                    // horsemen on its outer flank does not turn the line's front)
                    let u = mine.iter().fold(crate::geom::V2::new(0.0, 0.0), |a, m| a + m.fwd).norm();
                    self.els.iter().enumerate().any(|(j, e)| {
                        e.side != side && e.fighting() && arm_is(e.kind, kind.as_deref()) && {
                            let (w, d) = (e.width, e.depth);
                            let o = self.obb_of(j);
                            mine.iter().any(|m| !m.surely_clear_of(e.pos, w, d, *gap) && m.gap(&o) < *gap && (!level || o.corners().iter().map(|&p| (p - m.c).dot(u)).fold(f32::MAX, f32::min) <= m.proj_extent(u)))
                        }
                    })
                })
                .unwrap_or(false),
            Condition::LeaderLost { command } => ci(command).and_then(|c| self.cmds[c].leader.as_ref()).map(|l| !l.alive || (l.fled && !l.promoted)).unwrap_or(false),
            Condition::Engaged { command } => ci(command).map(|c| self.cmds[c].all_elements.iter().any(|&e| self.els[e].melee_any)).unwrap_or(false),
            Condition::Fought { command } => ci(command).map(|c| self.cmds[c].fought).unwrap_or(false),
            Condition::FoughtWith { command, enemy, on } => {
                let Some(pair) = ci(command).zip(ci(enemy)) else { return false };
                let wanted = match on.as_deref() {
                    None => u8::MAX,
                    Some("front") => 1 << Aspect::Front as u8,
                    Some("flank") => 1 << Aspect::Flank as u8,
                    Some("rear") => 1 << Aspect::Rear as u8,
                    Some("flank_or_rear") => (1 << Aspect::Flank as u8) | (1 << Aspect::Rear as u8),
                    _ => return false,
                };
                self.script_contacts.get(&pair).is_some_and(|faces| *faces & wanted != 0)
            }
            Condition::FatigueAbove { command, value } => ci(command)
                .map(|c| {
                    // (fat_front_k) the fighting ranks' own fatigue, not the body mean
                    let front = self.tun.fat_front_k > 0.0;
                    let v: Vec<f32> = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].fighting()).map(|&e| if front { self.els[e].fatigue_front() } else { self.els[e].fatigue }).collect();
                    !v.is_empty() && v.iter().cloned().fold(0.0, f32::max) > *value
                })
                .unwrap_or(false),
            Condition::AmmoBelow { command, frac } => ci(command)
                .map(|c| {
                    let v: Vec<f32> = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].fighting() && !self.els[e].ammo.is_empty()).map(|&e| self.els[e].ammo.iter().cloned().fold(0.0, f32::max)).collect();
                    !v.is_empty() && v.iter().sum::<f32>() / (v.len() as f32) < *frac
                })
                .unwrap_or(false),
            Condition::OnOrder { command, kind } => ci(command)
                .and_then(|c| self.cmds[c].order.as_ref())
                .is_some_and(|o| o.distributed && o.spec.kind == *kind),
            Condition::All(v) => v.iter().all(|c| self.eval_cond(c)),
            Condition::Any(v) => v.iter().any(|c| self.eval_cond(c)),
        }
    }

    /// Keep the arrival threshold and any proximity check at that destination
    /// tied to the same order, waypoints and movement tolerance.
    fn at_order_slot(&self, c: usize, el: &Element) -> bool {
        let Some(o) = self.cmds[c].order.as_ref() else { return false };
        if !matches!(o.spec.kind, OrderKind::Move | OrderKind::Withdraw) || !o.distributed
            || !el.fighting() || el.order_t < o.ready_t || !el.via.is_empty() {
            return false;
        }
        let d = el.pos.dist(el.slot);
        d < 3.0 || (el.vel.len() < 0.1 && d < 0.5 * (el.width * el.width + el.depth * el.depth).sqrt())
    }

    /// (reached_k) Share of command c's men (as `cmd_withdrawing_frac`, of those present or gone)
    /// in formed bodies that received the command's current move or withdraw order and stand at
    /// the destination it gave them: past every waypoint and at the slot, within movement's own
    /// arrival distance (3 m), or halted by a friend at the slot within the body's half-diagonal
    /// (movement.rs, via_reach_k's held test). An attack or hold order has no destination: 0.
    pub fn cmd_reached_frac(&self, c: usize) -> f32 {
        let (mut p0, mut r) = (0.0f32, 0.0f32);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if !el.present && el.state != MState::Gone {
                continue;
            }
            p0 += el.men0;
            if self.at_order_slot(c, el) {
                r += el.men;
            }
        }
        if p0 > 0.0 { r / p0 } else { 0.0 }
    }

    /// (recall_k) Another side than `side` still has a formed body fighting (in hand contact or a
    /// lull of it): the battle is not over for `side`'s pursuers.
    pub fn foe_fighting(&self, side: u8) -> bool {
        self.fight_on.iter().enumerate().any(|(s, &f)| s != side as usize && f)
    }

    /// Only pursuit of the enemy named by the distributed attack can earn
    /// a recall. A leader processing a replacement cannot credit an old
    /// chase to it, even when both orders name the same command.
    pub(crate) fn note_pursuit(&mut self, i: usize, quarry: usize) {
        let c = self.els[i].cmd;
        let cmd = &self.cmds[c];
        if self.tun.recall_k <= 0.0 || cmd.pursued || !cmd.order.as_ref().is_some_and(|o| o.distributed) {
            return;
        }
        if let Some((q, OrderKind::Attack)) = cmd.distributed_foe {
            self.cmds[c].pursued = self.cmds[q].all_elements.contains(&quarry);
        }
    }

    /// (recall_k) The pursuers come back (Tuning::recall_k; command2_report.md 1). Polybius
    /// 15.14.7-8 and Livy 30.35.1: Laelius and Masinissa, "having followed the beaten horse for a
    /// considerable distance", came back from the pursuit and fell on the rear of Hannibal's line.
    /// The pursuit itself ends by the engine's own rules: its limit (500 m ordered, 1800 m free;
    /// for a beaten army, dark, but only once none of it still fights: `pursuit_limit`), the horses
    /// blown (fatigue 0.85, the pursuit's own stop), or the quarry gone. Here, at the command level:
    /// once every body of a command that pursued is back (none pursuing, none off the map), and the
    /// enemy command its order sent it against is beaten (no formed body left), its leader re-forms
    /// it and leads it back to the battle: an attack on the nearest enemy command still fighting,
    /// given with his own processing time (set_order: echelon, skill, caution), once the horses are
    /// no longer blown (Xenophon Hipparchicus ch. 5, Dakyns: pursuit is limited by "your horse's powers").
    /// With no leader alive and on the field nobody rallies it, and it stays where its bodies
    /// re-formed (the Union Brigade at Waterloo, Ponsonby killed and the dragoons "in a state of the
    /// utmost confusion and exhaustion", Siborne 1900 pp. 421-422).
    pub fn recall_pursuit(&mut self) {
        if self.tun.recall_k <= 0.0 {
            return;
        }
        let ns = self.sides.len();
        let mut on = vec![false; ns];
        for e in &self.els {
            if e.fighting() && (e.melee_any || e.lull_left > 0.0) {
                on[e.side as usize] = true;
            }
        }
        self.fight_on = on;
        if self.tick % ((10.0 / self.dt).max(1.0) as u64) != 0 {
            return;
        }
        for c in 0..self.cmds.len() {
            if self.cmds[c].elements.is_empty() || !self.cmds[c].arrived {
                continue;
            }
            // Wait for every rider, including one away on an earlier
            // order. The act can still say Pursuing on the tick distribution
            // clears the charge, before the next decision.
            let mut away = false;
            for k in 0..self.cmds[c].elements.len() {
                let i = self.cmds[c].elements[k];
                let el = &self.els[i];
                if Self::away_in_pursuit(el) {
                    away = true;
                    if el.active() {
                        if let Some(j) = el.charge {
                            self.note_pursuit(i, j as usize);
                        }
                    }
                }
                if away && self.cmds[c].pursued {
                    break;
                }
            }
            if away || !self.cmds[c].pursued {
                continue;
            }
            // the pursuit is over; was its quarry beaten?
            let side = self.cmds[c].side;
            let quarry = match self.cmds[c].order.as_ref() {
                Some(o) if o.distributed && o.spec.kind == OrderKind::Attack && o.ready_t <= self.t => match &o.spec.target {
                    Some(Target::Named(n)) => self.cmd_ix.get(n).copied().filter(|&q| self.cmds[q].side != side),
                    _ => None,
                },
                _ => None,
            };
            if crate::dbg_env("BSIM_DEBUG_RECALL").is_some() {
                let (o, q) = match self.cmds[c].order.as_ref() { Some(o) => (format!("{:?}/{:?}", o.spec.kind, o.spec.target), quarry.map(|q| self.cmd_beaten_frac(q))), None => ("-".into(), None) };
                eprintln!("recall t={:.0} {} back; order {} quarry_beaten={:?} lead={}", self.t, self.cmds[c].id, o, q, self.lead(c).map(|l| l.alive && !l.fled).unwrap_or(false));
            }
            let Some(q) = quarry else {
                self.cmds[c].pursued = false;
                continue;
            };
            // beaten: half its men in flight or gone after breaking (routed_k 2's measure; the
            // compensation-inventory rule for "broke", the half read by the scenario triggers)
            if self.cmd_centroid(q).is_some() && self.cmd_beaten_frac(q) < 0.5 {
                // still standing: the standing order sends them at it again
                self.cmds[c].pursued = false;
                continue;
            }
            // (wing_pursuit_k) an ordered pursuit is not over while any of the beaten quarry is still on
            // the field, in flight or rallied: the standing order (attack it, pursue) holds and the
            // horse rides on after it until it is driven off the field (Polybius 15.12.6)
            if self.tun.wing_pursuit_k > 0.0 && self.cmds[c].order.as_ref().and_then(|o| o.spec.pursue) == Some(true) && self.cmds[q].all_elements.iter().any(|&e| { let o = &self.els[e]; o.active() && o.present && !o.state.out() && o.state != MState::Surrendered }) {
                continue;
            }
            // leader control: someone to sound the rally and lead them back
            if !self.lead(c).map(|l| l.alive && !l.fled).unwrap_or(false) {
                self.cmds[c].pursued = false;
                continue;
            }
            let els: Vec<usize> = self.cmds[c].elements.iter().copied().filter(|&e| self.els[e].fighting()).collect();
            // horse: the recall of a mounted pursuit (foot recalled from a pursuit is the scripted
            // commander's order, Polybius 15.14.1-2, Scipio's bugle)
            let horse = els.iter().filter(|&&e| matches!(self.els[e].kind, Kind::Cavalry | Kind::Chariot)).count();
            if els.is_empty() || 2 * horse <= els.len() {
                self.cmds[c].pursued = false;
                continue;
            }
            // the horses must have their wind back (the pursuit's own stop, tactics.rs)
            if els.iter().any(|&e| self.els[e].fatigue > 0.85 || self.els[e].blown > 0.95) {
                continue;
            }
            let Some(me) = self.cmd_centroid(c) else { continue };
            // the battle: the nearest enemy command, other than the beaten quarry, with a body still
            // fighting (in hand contact or a lull of it). With none, the battle is over here and the
            // command stays under its standing order.
            let mut best: Option<(usize, f32)> = None;
            for k in 0..self.cmds.len() {
                if k == q || self.cmds[k].side == side || self.cmds[k].elements.is_empty() {
                    continue;
                }
                let fighting = self.cmds[k].elements.iter().any(|&e| self.els[e].fighting() && (self.els[e].melee_any || self.els[e].lull_left > 0.0));
                if !fighting {
                    continue;
                }
                let Some(p) = self.cmd_centroid(k) else { continue };
                let d = p.dist(me);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some((k, d));
                }
            }
            self.cmds[c].pursued = false;
            // (recall_rear_k) not the nearest fight but the main one, taken in the rear
            let (best, via) = if self.tun.recall_rear_k > 0.0 { self.main_fight_rear(q, side, me) } else { (best.map(|b| b.0), Vec::new()) };
            let Some(k) = best else { continue };
            let pursue = self.cmds[c].order.as_ref().and_then(|o| o.spec.pursue);
            let spec = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Named(self.cmds[k].id.clone())), via, pursue, ..Default::default() };
            let msg = format!("{} rallies {} from the pursuit and leads it back against {}", self.leader_name(c), self.cmds[c].name, self.cmds[k].name);
            // control: the leader's skill, his men's discipline (with their officers, `discipline`) and
            // their horses' wind. Re-forming takes the leader's processing time over that control: a
            // well-led, disciplined command is back in hand in minutes, one that "gallops at
            // everything" hardly at all within the battle (Wellington to Hill, 18 June 1812, after
            // Maguilla: "the trick our officers of cavalry have acquired, of galloping at everything
            // -- and then galloping back as fast as they galloped on the enemy"; Siborne 1900 pp.
            // 421-422, the Union Brigade in "utmost confusion and exhaustion"; Muir, Tactics and the
            // Experience of Battle, 1998, on rallying cavalry after the charge [S])
            let skill = self.lead(c).map(|l| l.spec.skill).unwrap_or(0.3);
            let n = els.len() as f32;
            let disc = els.iter().map(|&e| self.els[e].discipline).sum::<f32>() / n;
            let fat = els.iter().map(|&e| self.els[e].fatigue).sum::<f32>() / n;
            let control = (skill * disc * (1.0 - fat)).clamp(0.01, 1.0);
            let route = !spec.via.is_empty();
            self.set_order(c, spec, false);
            self.cmds[c].rear_route = route;
            if let Some(o) = self.cmds[c].order.as_mut() {
                o.ready_t = self.t + (o.ready_t - self.t) / control;
            }
            self.event("recall", side as i32, c as i32, -1, msg);
        }
    }

    fn away_in_pursuit(el: &Element) -> bool {
        (el.active() && el.act == Act::Pursuing)
            || (!el.present && el.off_until > 0.0 && !el.state.out())
    }

    /// (recall_rear_k) The main fight for a mounted command of side `side`, at `me`, coming back from
    /// its pursuit of `q`, and the way onto its rear: the enemy command (not `q`) with the most men
    /// in hand contact (in melee or a lull of it), and waypoints that bring the horse round the
    /// end of that command's line on the side it comes from to a point behind it, unless it is
    /// already behind it. Polybius 15.14.7-8 [V], Livy 30.35.1: Laelius and Masinissa, back from
    /// the pursuit, fall on the rear of Hannibal's line while it is locked with the legions.
    fn main_fight_rear(&self, q: usize, side: u8, me: V2) -> (Option<usize>, Vec<[f32; 2]>) {
        let mut best: Option<(usize, f32)> = None;
        for k in 0..self.cmds.len() {
            if k == q || self.cmds[k].side == side || self.cmds[k].elements.is_empty() {
                continue;
            }
            let held: f32 = self.cmds[k].elements.iter().map(|&e| &self.els[e]).filter(|e| e.fighting() && (e.melee_any || e.lull_left > 0.0)).map(|e| e.men).sum();
            if held > 0.0 && best.map(|(_, b)| held > b).unwrap_or(true) {
                best = Some((k, held));
            }
        }
        let Some((k, _)) = best else { return (None, Vec::new()) };
        // the command's front: the mean facing of its formed bodies, weighted by men
        let els: Vec<&Element> = self.cmds[k].elements.iter().map(|&e| &self.els[e]).filter(|e| e.fighting()).collect();
        let n: f32 = els.iter().map(|e| e.men).sum();
        if els.is_empty() || n <= 0.0 {
            return (Some(k), Vec::new());
        }
        let cen = els.iter().fold(V2::ZERO, |a, e| a + e.pos * e.men) * (1.0 / n);
        let fwd = els.iter().fold(V2::ZERO, |a, e| a + V2::from_bearing(e.facing) * e.men);
        if fwd.len() < 1e-3 {
            return (Some(k), Vec::new());
        }
        let fwd = fwd.norm();
        let lat = fwd.perp();
        // its extent behind the centre and along the line, footprints included
        let back = els.iter().map(|e| -(e.pos - cen).dot(fwd) + 0.5 * e.depth).fold(0.0f32, f32::max);
        let half = els.iter().map(|e| (e.pos - cen).dot(lat).abs() + 0.5 * e.width).fold(0.0f32, f32::max);
        // the horse forms up clear of the rear rank: a charge distance off (cav_charge_dist)
        let off = self.tun.cav_charge_dist;
        let rel = me - cen;
        if -rel.dot(fwd) > back + 0.5 * off && rel.dot(lat).abs() < half {
            // already behind the line, within its length: straight at it (off to a side of it, the
            // straight way comes in on its flank: round to the rear point below)
            return (Some(k), Vec::new());
        }
        let sd = if rel.dot(lat) >= 0.0 { 1.0 } else { -1.0 };
        let clamp = |p: V2| [p.x.clamp(10.0, self.terrain.width - 10.0), p.y.clamp(10.0, self.terrain.height - 10.0)];
        let flank = cen + lat * (sd * (half + off));
        let rear = cen - fwd * (back + off) + lat * (sd * 0.5 * half);
        let mut via = Vec::new();
        if rel.dot(fwd) > -back {
            via.push(clamp(flank));
        }
        via.push(clamp(rear));
        (Some(k), via)
    }

    /// (cutoff_k) Is broken body `i` cut off: is every way of flight barred? A way out is a
    /// straight run along one of 16 bearings out of the 150 m the surrender rule surveys (or to the
    /// map's edge, where flight leaves the field). A formed enemy body bars it when it can reach
    /// some point of that run no later than the fugitives: the fugitives at their run, the enemy at
    /// its own closing pace (a gallop for horse, a walk for formed foot, which keeps its order), at
    /// most the fugitives' pace, its front and the fugitives' front taken off the lateral distance. For a pace ratio
    /// k = v_enemy / v_fugitive the earliest such point is found in closed form (the enemy's lead
    /// over the run, k*s - |P(s) - o|, is concave in s). Caesar BC 3.97-98 (the Pompeians on the
    /// hill, cut off by the works and the legions, surrender); Polybius 3.117.8-11 (the Romans
    /// left in the camps at Cannae, taken); Herodotus 7.233 (the Thebans at Thermopylae).
    pub fn cut_off(&self, i: usize) -> bool {
        let e = &self.els[i];
        let (pos, side) = (e.pos, e.side);
        let v_f = self.reg.unit_types[e.ut].run.max(0.5);
        let r_f = 0.5 * e.width;
        let (w, h) = (self.terrain.width, self.terrain.height);
        // the formed enemy bodies, with their closing pace
        let foes: Vec<(V2, f32, f32)> = self
            .els
            .iter()
            .filter(|o| o.side != side && o.fighting() && !o.state.fleeing() && !matches!(o.kind, Kind::Artillery | Kind::Engine))
            .map(|o| {
                let u = &self.reg.unit_types[o.ut];
                let v = if matches!(o.kind, Kind::Cavalry | Kind::Chariot) { u.run } else { u.walk };
                (o.pos, v.max(0.1), 0.5 * o.width + r_f)
            })
            .collect();
        if foes.is_empty() {
            return false;
        }
        let n = 16;
        for b in 0..n {
            let u = V2::from_bearing(b as f32 * std::f32::consts::TAU / n as f32);
            // the run to the edge along u
            let tx = if u.x > 1e-6 { (w - pos.x) / u.x } else if u.x < -1e-6 { -pos.x / u.x } else { f32::INFINITY };
            let ty = if u.y > 1e-6 { (h - pos.y) / u.y } else if u.y < -1e-6 { -pos.y / u.y } else { f32::INFINITY };
            // within the surrender survey's 150 m (surrender_phase): surrounded where the men
            // stand, not headed off somewhere on a run of kilometres
            let s_max = tx.min(ty).clamp(0.0, 150.0);
            let barred = foes.iter().any(|&(o, v_o, reach)| {
                // a formed body closes at no more than the fugitives' own pace: horse able to ride
                // them down is the surrender rule's own `cav` term, not a ring round them
                let k = (v_o / v_f).min(1.0);
                let rel = o - pos;
                let a = rel.dot(u);
                // its front spans across the run: the fronts come off the lateral distance only (an
                // enemy at the fugitives' back does not bar the way away from it)
                let l = (rel.dot(u.perp()).abs() - reach).max(0.0);
                // the point of the run where the enemy's lead k*s - |P(s) - o| is largest
                let s = if k >= 1.0 { s_max } else { (a + l * k / (1.0 - k * k).sqrt()).clamp(0.0, s_max) };
                let d = ((a - s) * (a - s) + l * l).sqrt();
                k * s >= d
            });
            if !barred {
                return false;
            }
        }
        true
    }

    /// Reinforcements arriving on schedule.
    pub fn arrivals(&mut self) {
        // bodies waiting at their entry for their ground to clear come on as it does
        self.arrive_new.clear();
        if !self.arrive_q.is_empty() {
            let q = std::mem::take(&mut self.arrive_q);
            for e in q {
                if self.arrival_clear(e) {
                    self.els[e].present = true;
                    self.arrive_new.push(e);
                    // its command's order is given out again, now with this body on the field
                    let c = self.els[e].cmd;
                    if let Some(o) = self.cmds[c].order.as_mut() {
                        o.distributed = false;
                    }
                } else {
                    self.arrive_q.push(e);
                }
            }
        }
        for c in 0..self.cmds.len() {
            if self.cmds[c].arrived {
                continue;
            }
            if let Some(at) = self.cmds[c].arrive_t {
                if self.t >= at && self.cmds[c].arrive_when.as_ref().map_or(true, |w| self.eval_cond(w)) {
                    self.cmds[c].arrived = true;
                    // a command with an entry point marches onto the field there, keeping its layout
                    if let Some(entry) = self.cmds[c].entry {
                        let els = self.cmds[c].all_elements.clone();
                        let n = els.len().max(1) as f32;
                        let cen = els.iter().fold(V2::ZERO, |a, &e| a + self.els[e].pos) * (1.0 / n);
                        let mut shift = entry - cen;
                        // (arrive_inside_k) keep the whole arriving layout on the map: a body
                        // placed off the edge can never step (move_cost is infinite there)
                        if self.tun.arrive_inside_k > 0.0 {
                            let (w, h) = (self.terrain.width, self.terrain.height);
                            let (mut lo, mut hi) = (V2::new(f32::MAX, f32::MAX), V2::new(f32::MIN, f32::MIN));
                            for &e in &els {
                                if !self.els[e].present {
                                    let r = 0.5 * self.els[e].width.max(self.els[e].depth) + 1.0;
                                    let p = self.els[e].pos + shift;
                                    lo = V2::new(lo.x.min(p.x - r), lo.y.min(p.y - r));
                                    hi = V2::new(hi.x.max(p.x + r), hi.y.max(p.y + r));
                                }
                            }
                            if lo.x < 0.0 { shift.x -= lo.x } else if hi.x > w { shift.x -= hi.x - w }
                            if lo.y < 0.0 { shift.y -= lo.y } else if hi.y > h { shift.y -= hi.y - h }
                        }
                        for &e in &els {
                            if !self.els[e].present {
                                self.move_unplaced(e, shift);
                                self.els[e].goal += shift;
                                self.els[e].slot += shift;
                            }
                        }
                    }
                    // (phys.rs) the bodies march onto the field one after another, each as its ground at
                    // the entry is clear: a column files on behind the bodies already on the road, it
                    // does not appear on top of them (Austerlitz: Davout's divisions arriving at one
                    // entry point stood inside each other)
                    for &e in &self.cmds[c].elements.clone() {
                        self.arrive_q.push(e);
                    }
                    if self.cmds[c].parent.map(|p| self.cmds[p].arrived).unwrap_or(true) || self.cmds[c].depth <= 1 {
                        self.event("arrive", self.cmds[c].side as i32, c as i32, -1, format!("{} arrives on the field", self.cmds[c].name));
                    }
                }
            }
        }
    }

    /// Leader positions; personality-driven behaviour (initiative, flight, hesitation).
    /// Put an element back under its command's standing order (after rallying or a pursuit).
    pub fn rejoin_order(&mut self, i: usize) {
        self.rejoin_order_k(i, false)
    }

    /// Resume the same attack after a pursuit without replaying an approach
    /// this body already completed. The other bodies keep their routes.
    pub fn rejoin_after_pursuit(&mut self, i: usize, fresh_ahead: bool) {
        // Check the old order time before rejoining stamps it with this tick.
        let e = &self.els[i];
        let completed = e.completed_via;
        let trial = self.tun.route_march_k >= 2.0 && fresh_ahead;
        let bypass = self.tun.route_march_k > 0.0 && (completed || trial) && e.mode == Mode::Attack
            && e.order_t < self.t && self.cmds[e.cmd].order.as_ref().is_some_and(|o| {
                if !o.distributed || e.order_t < o.ready_t || o.spec.kind != OrderKind::Attack
                    || o.spec.via.is_empty() || !self.terrain.in_bounds(e.pos) || !self.terrain.in_bounds(e.slot) {
                    return false;
                }
                // Only the optional trial infers a shortcut past an unvisited
                // turn from a fresh line checking pursuit beyond the objective.
                if !completed {
                    let (Some(Target::Pos(_)), [point]) = (&o.spec.target, o.spec.via.as_slice()) else { return false };
                    let beyond = e.pos - o.target_pos;
                    let leg = o.target_pos - V2::new(point[0], point[1]);
                    if beyond.dot(leg) <= 0.0 || beyond.len2() >= leg.len2() {
                        return false;
                    }
                }
                // The rejoining element aims at its own distributed position.
                // Preserve a possible detour to a crossing even on a short leg.
                let mounted = self.reg.formations[e.form].mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot);
                self.terrain.traverse(e.pos, e.slot).iter().all(|&(x, y)| {
                    self.terrain.move_cost(self.terrain.center_of(x, y), e.kind, false, mounted, self.env.wet) < 99.0
                })
            });
        self.rejoin_order(i);
        if bypass && self.els[i].mode == Mode::Attack {
            self.els[i].clear_waypoints();
            self.els[i].completed_via = completed;
        }
    }

    /// (rally_k) `rejoin_order` for rallied foot, held since they re-formed, now steady again: they
    /// go back under the standing order
    pub fn release_rallied(&mut self, i: usize) {
        self.rejoin_order_k(i, true)
    }

    fn rejoin_order_k(&mut self, i: usize, release: bool) {
        let c = self.els[i].cmd;
        if let Some(o) = &self.cmds[c].order {
            // (rally_recharge) horse rallied after its charge was broken does not ride at the enemy
            // again on the order it broke under: it re-forms where it stands until a fresh order
            // reaches its command (Tuning::rally_recharge)
            let e = &self.els[i];
            let mounted = matches!(e.kind, crate::data::Kind::Cavalry | crate::data::Kind::Chariot);
            // (rally_k) rallied foot re-form and hold where they stand until they are steady again,
            // or a fresh order comes (Tuning::rally_k)
            // ... only the rally's own rejoin: once released (an order applied since the rout,
            // order_t > rout_t), a later rejoin -- the end of a pursuit, a recoil, a relief -- takes
            // the standing order up again. Was: the hold re-applied at every later rejoin and, the
            // release needing order_t < rout_t, never lifted (Pharsalus s1 Centre 1st line 3 rallied
            // at 08:07, released 08:08, pursued and held at 08:33 where the pursuit ended, 1-3 km
            // behind its advancing command to the end; detached_rally_report.md)
            let foot_hold = self.tun.rally_k > 0.0 && !mounted && !release && e.order_t < e.rout_t;
            // An immediate initial order and an unset rout_t are both zero. Holding horse that
            // never routed strands the first pursuers back at the map edge, blocking the others
            // from returning and the whole command from being recalled (horse_return.rs).
            let mounted_hold = self.tun.rally_recharge > 0.0 && mounted && e.routs > 0;
            if (foot_hold || mounted_hold) && o.spec.kind == crate::scenario::OrderKind::Attack && o.ready_t <= e.rout_t {
                let e = &mut self.els[i];
                e.mode = Mode::Hold;
                e.goal = e.pos;
                return;
            }
            if o.distributed {
                let (spec, facing) = (o.spec.clone(), o.facing);
                let slot = self.els[i].slot;
                self.apply_to_element(i, &spec, slot, facing);
                return;
            }
        }
        self.els[i].mode = Mode::Hold;
        self.els[i].goal = self.els[i].pos;
        if release {
            self.els[i].order_t = self.t;
        }
    }

    /// Coordinate-wise median of a command's fighting elements (robust to detachments).
    pub fn cmd_median(&self, c: usize) -> Option<V2> {
        let ne = self.cmds[c].all_elements.len();
        let mut xs: Vec<f32> = Vec::with_capacity(ne);
        let mut ys: Vec<f32> = Vec::with_capacity(ne);
        for &e in &self.cmds[c].all_elements {
            let el = &self.els[e];
            if el.fighting() {
                xs.push(el.pos.x);
                ys.push(el.pos.y);
            }
        }
        if xs.is_empty() {
            return self.cmd_centroid(c);
        }
        // the middle value by selection, not a full sort: equal floats are the same value, except
        // -0 and +0, which the stable sort leaves in input order -- with a zero present, sort as before
        let mid = |v: &mut Vec<f32>| -> f32 {
            let k = v.len() / 2;
            if v.iter().any(|&x| x == 0.0) {
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                return v[k];
            }
            *v.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap()).1
        };
        let (mx, my) = (mid(&mut xs), mid(&mut ys));
        Some(V2::new(mx, my))
    }

    /// (chief_rally_k) Where command c's leader rides to rally fugitives: c is its army's
    /// commander-in-chief, alive and not fled, the army has not broken, and a body of the army
    /// (not light troops) is routing: the nearest such body to him.
    pub(crate) fn chief_rally_target(&self, c: usize) -> Option<V2> {
        let side = self.cmds[c].side as usize;
        if self.sides[side].broken || self.sides[side].root_cmd.and_then(|r| self.chief_of(r)) != Some(c) {
            return None;
        }
        let l = self.lead(c)?;
        // (a commander who fights at the head of his men; one who directs from his post behind the
        // line, as Xerxes from his throne (Hdt. 7.212), does not ride in among the fugitives)
        if !l.alive || l.fled || l.pos == V2::ZERO || !l.spec.leads_from_front {
            return None;
        }
        let lp = l.pos;
        // (within the reach of his presence, the radius of his aura (leader_aura): men he can see and
        // who can see and hear him; and not with the pursuers on them (the 30 m of leader_stay_k), where
        // he would be cut down with them rather than stop them)
        let r = l.spec.radius.unwrap_or(match self.era {
            crate::scenario::Era::Ancient | crate::scenario::Era::Medieval => 300.0,
            _ => 450.0,
        });
        self.els
            .iter()
            .filter(|e| e.side as usize == side && e.present && e.men > 0.0 && e.state == MState::Routing && !e.feigning && !self.reg.unit_types[e.ut].skirmisher)
            .filter(|e| e.pos.dist(lp) < r && !e.nearest_enemy.map(|x| x.1 < 30.0).unwrap_or(false))
            .map(|e| (e.pos.dist(lp), e.pos))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    pub fn update_leaders(&mut self) {
        if self.tun.succ_k > 0.0 {
            self.succession();
        }
        for c in 0..self.cmds.len() {
            let Some(l) = self.lead(c) else { continue };
            if !self.cmds[c].arrived || !l.alive || l.fled {
                continue;
            }
            let front = l.spec.leads_from_front;
            let side = self.cmds[c].side;
            let retreat = self.sides[side as usize].retreat;
            let mut best: Option<(V2, f32)> = None;
            if front {
                // the element closest to the enemy (of the sub-command he was posted to, if any)
                let post = l.spec.with.as_ref().and_then(|w| self.cmd_ix.get(w).copied()).unwrap_or(c);
                // (chief_post_k) a mounted commander rides with the horse of his post, where it has any
                let horse_only = self.tun.chief_post_k > 0.0
                    && l.spec.mounted
                    && self.cmds[post].all_elements.iter().any(|&e| self.els[e].fighting() && self.els[e].kind == Kind::Cavalry);
                for &e in &self.cmds[post].all_elements {
                    let el = &self.els[e];
                    // he leads his main body, not the skirmish screen, the chariots or the guns
                    let ut = &self.reg.unit_types[el.ut];
                    if !el.fighting() || ut.skirmisher || matches!(el.kind, Kind::Chariot | Kind::Artillery | Kind::Engine | Kind::Elephant) {
                        continue;
                    }
                    if horse_only && el.kind != Kind::Cavalry {
                        continue;
                    }
                    let d = el.nearest_enemy.map(|x| x.1).unwrap_or(1e9);
                    if best.map(|b| d < b.1).unwrap_or(true) {
                        best = Some((el.pos, d));
                    }
                }
                // (post_stay_k) he stays with the body of his post he is with while it is in the fight
                if self.tun.post_stay_k > 0.0 && best.is_some() && l.pos != V2::ZERO {
                    if let Some(b) = self.leader_with(l.pos, side) {
                        let eb = &self.els[b];
                        let ut = &self.reg.unit_types[eb.ut];
                        let ok = eb.fighting()
                            && self.cmds[post].all_elements.contains(&b)
                            && !ut.skirmisher
                            && !matches!(eb.kind, Kind::Chariot | Kind::Artillery | Kind::Engine | Kind::Elephant)
                            && (!horse_only || eb.kind == Kind::Cavalry);
                        if ok {
                            best = Some((eb.pos, eb.nearest_enemy.map(|x| x.1).unwrap_or(1e9)));
                        }
                    }
                }
            }
            // a commander's post is behind the bulk of his command: use the median position, so a
            // detached column far away does not drag him (Hydarnes' column at Thermopylae)
            let pos = match best {
                Some((p, _)) => Some(p),
                None => self.cmd_median(c).map(|p| p + retreat * if self.cmds[c].depth == 0 { 400.0 } else { 120.0 }).or_else(|| if self.tun.leader_follows <= 0.0 { None } else {
                    // his whole command is in flight: he goes with its largest body and shares its
                    // danger, he does not stand alone on the field (Leonidas fell among his men,
                    // Hdt 7.224)
                    self.cmds[c]
                        .all_elements
                        .iter()
                        .map(|&e| &self.els[e])
                        .filter(|el| el.active() && el.men > 0.0)
                        .max_by(|a, b| a.men.total_cmp(&b.men))
                        .map(|el| el.pos)
                }),
            };
            // (leader_post_clear) a post behind the median of an enveloping army can lie on the enemy.
            // He takes the first post clear of every enemy body: behind the median, the median itself,
            // then the place of one of his own bodies; if none is clear, the one farthest from the enemy
            let pos = match pos {
                Some(p0) if !front && self.tun.leader_post_clear > 0.0 => {
                    let clear = self.tun.leader_post_clear;
                    let gap_at = |p: V2| -> f32 {
                        let pt = crate::geom::Obb::new(p, 0.0, 1.0, 1.0);
                        self.els.iter().filter(|o| o.side != side && o.active() && !o.state.fleeing()).map(|o| o.obb().gap(&pt)).fold(f32::MAX, f32::min)
                    };
                    let mut cands = vec![p0];
                    if let Some(m) = self.cmd_median(c) {
                        cands.push(m);
                    }
                    cands.extend(self.cmds[c].all_elements.iter().map(|&e| &self.els[e]).filter(|el| el.fighting()).map(|el| el.pos));
                    let mut best_p = p0;
                    let mut best_g = f32::MIN;
                    for q in cands {
                        let g = gap_at(q);
                        if g >= clear {
                            best_p = q;
                            break;
                        }
                        if g > best_g {
                            best_g = g;
                            best_p = q;
                        }
                    }
                    Some(best_p)
                }
                other => other,
            };
            if let Ok(nm) = std::env::var("BSIM_DEBUG_LEADER") {
                if self.cmds[c].leader.as_ref().map(|l| l.spec.name.contains(&nm)).unwrap_or(false) && self.tick % 30 == 0 {
                    let near: Vec<String> = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].active() && pos.map(|p| self.els[e].pos.dist(p) < self.els[e].obb().radius() + 25.0).unwrap_or(false)).map(|&e| format!("{}[{:?} men {:.0} d {:.0}]", self.els[e].name, self.els[e].state, self.els[e].men, self.els[e].nearest_enemy.map(|x| x.1).unwrap_or(-1.0))).collect();
                    eprintln!("leader t={:.0} {} pos={:?} best={:?} with={:?}", self.t, self.cmds[c].leader.as_ref().unwrap().spec.name, pos, best.map(|b| b.1), near);
                }
            }
            // (leader_stay_k) a leader cannot ride out of the body he is in while it is locked in a
            // melee (he leads it from the front) or while it is broken with the enemy on it: he is
            // hemmed in by his own men and the enemy, and goes where it goes. Paullus, wounded early,
            // fought on in the encircled mass and was killed there (Livy 22.49); Porus' son fell
            // with some 400 of his horse when Alexander's cavalry broke them (Arrian 5.15.2); the
            // French lords at Agincourt died in the press before the English line (Gesta Henrici
            // ch. 13; Curry 2000).
            if self.tun.leader_stay_k > 0.0 && self.lead(c).map(|l| l.pos != V2::ZERO).unwrap_or(false) {
                let lp = self.lead(c).unwrap().pos;
                if let Some(b) = self.leader_with(lp, side) {
                    let eb = &self.els[b];
                    let pressed = eb.nearest_enemy.map(|x| x.1 < 30.0).unwrap_or(false);
                    // (leader_ride_k) a mounted man in a broken body is held in it only when its way
                    // out is barred (cut_off): otherwise he rides clear ahead of the fugitives, as
                    // Philip got away with a few horse and foot at Cynoscephalae (Polybius 18.26.4-5)
                    // and Pompey rode from the field to his camp at Pharsalus (Caesar BC 3.94.5-96.3);
                    // a man on foot in the front rank goes where his men go
                    let mounted = self.reg.formations[eb.form].mounted || !front || (self.tun.chief_post_k > 0.0 && self.lead(c).map(|l| l.spec.mounted).unwrap_or(false));
                    let ride_out = self.tun.leader_ride_k > 0.0 && (mounted || self.tun.leader_ride_k >= 2.0) && !self.cut_off(b);
                    let held = (front && eb.fighting() && eb.melee_any) || (eb.state.fleeing() && pressed && !ride_out);
                    if held {
                        let q = eb.pos;
                        // (phys.rs) he goes where it goes, at no more than a gallop
                        self.leader_toward(c, q, crate::phys::LEADER_GALLOP);
                        continue;
                    }
                }
                // (leader_stay_k >= 2: elsewhere he rides to his post at a gallop, 8 m/s, rather
                // than jumping to it)
                if self.tun.leader_stay_k >= 2.0 {
                    if let Some(p) = pos {
                        let dt = self.dt;
                        let l = lead_of(&mut self.cmds[c]).unwrap();
                        let d = p - l.pos;
                        let step = (8.0 * dt).min(d.len());
                        if d.len() > 1e-3 {
                            l.pos = l.pos + d.norm() * step;
                        }
                    }
                    continue;
                }
            }
            // (chief_rally_k) the commander-in-chief rides to his men in flight
            if self.tun.chief_rally_k > 0.0 {
                if let Some(q) = self.chief_rally_target(c) {
                    self.leader_toward(c, q, crate::phys::LEADER_GALLOP);
                    continue;
                }
            }
            if let Some(p) = pos {
                let dt = self.dt;
                let l = lead_of(&mut self.cmds[c]).unwrap();
                if front && self.tun.x_c > 0.0 && l.pos != V2::ZERO {
                    // experiment: a leader in the fight stays with the body he is fighting in (he
                    // cannot ride out of a melee or an encirclement), else rides to the front at a canter
                    // (a body that breaks no longer holds him: Philip, seeing his right broken,
                    // got away with a few horse and foot, Polybius 18.26)
                    let lp = l.pos;
                    let post = l.spec.with.as_ref().and_then(|w| self.cmd_ix.get(w).copied()).unwrap_or(c);
                    let mut stay: Option<V2> = None;
                    for &e in &self.cmds[post].all_elements {
                        let el = &self.els[e];
                        if el.fighting() && el.melee_any && el.pos.dist(lp) < el.obb().radius() + 10.0 {
                            stay = Some(el.pos);
                            break;
                        }
                    }
                    match stay {
                        Some(q) => self.leader_toward(c, q, crate::phys::LEADER_GALLOP),
                        None => {
                            let l = lead_of(&mut self.cmds[c]).unwrap();
                            let d = p - l.pos;
                            let step = (6.0 * dt).min(d.len());
                            if d.len() > 1e-3 {
                                l.pos = l.pos + d.norm() * step;
                            }
                        }
                    }
                } else if l.pos == V2::ZERO || front {
                    // (phys.rs) placed at his post on first coming onto the field; after that he
                    // rides to it, at no more than a gallop, never jumping
                    self.leader_toward(c, p, crate::phys::LEADER_GALLOP);
                } else {
                    // he rides to his post (trot ~3 m/s), he does not teleport
                    let d = p - l.pos;
                    let step = (3.0 * dt).min(d.len());
                    if d.len() > 1e-3 {
                        l.pos = l.pos + d.norm() * step;
                    }
                }
            }
        }
    }

    /// A commander sending a unit on after an attack must not issue a competing order while
    /// its replacement is coming down the chain (Morand at 12:38, switch_debug_movement_report.md).
    /// Like plan_transit, this reserves precedence at issue. The unit keeps executing its old
    /// order until delivery. A new local order here would beat the replacement under cascade_k.
    fn objective_order_pending(&self, c: usize, origin: u64) -> bool {
        std::iter::successors(Some(c), |&x| self.cmds[x].parent).any(|x| {
            let cmd = &self.cmds[x];
            cmd.inbox.iter().any(|m| !m.lost && m.objective_origin.is_none_or(|n| n > origin))
                || cmd.order.as_ref().is_some_and(|o| !o.distributed && o.origin > origin)
        })
    }

    /// Every minute: leaders with initiative act; cowards flee.
    pub fn leader_ai(&mut self) {
        if self.tick % ((60.0 / self.dt).max(1.0) as u64) != 0 {
            return;
        }
        for c in 0..self.cmds.len() {
            if !self.cmds[c].arrived {
                continue;
            }
            // (obj_next_k) a command with no commander of its own (a corps' guns) is seen to by the
            // nearest commander above it, for the objective-taken step only
            let own = self.lead(c).is_some();
            let l = if own || self.tun.obj_next_k < 1.0 {
                self.lead(c).cloned()
            } else {
                let mut k = self.cmds[c].parent;
                while let Some(x) = k {
                    if self.lead(x).is_some() {
                        break;
                    }
                    k = self.cmds[x].parent;
                }
                k.and_then(|x| self.lead(x).cloned())
            };
            let Some(l) = l else { continue };
            if !l.alive || l.fled {
                continue;
            }
            let side = self.cmds[c].side;
            // nearest enemy to leader
            let mut near = (1e9f32, usize::MAX);
            for (i, e) in self.els.iter().enumerate() {
                if e.side != side && e.fighting() {
                    let d = e.pos.dist(l.pos);
                    if d < near.0 {
                        near = (d, i);
                    }
                }
            }
            let mut rng = self.rng(0x1EAD ^ c as u64, 3);
            // Flight (Darius at Issus/Gaugamela)
            if own && l.spec.courage < 0.45 && near.0 < 250.0 {
                let p = (0.45 - l.spec.courage) * 0.9 * (1.0 + self.cmd_routing_frac(c));
                if rng.chance(p) {
                    lead_of(&mut self.cmds[c]).unwrap().fled = true;
                    self.event("leader_fled", side as i32, c as i32, -1, format!("{} flees the field!", l.spec.name));
                    self.leader_lost_shock(c, 0.25);
                    continue;
                }
            }
            // Initiative: unordered attacks by aggressive, independent-minded leaders
            let idle = match &self.cmds[c].order {
                None => true,
                // holding, or arrived at the end of a move: a leader executing a march is not idle
                Some(o) => o.ready_t <= self.t && match o.spec.kind {
                    OrderKind::Hold => true,
                    OrderKind::Move => self.cmds[c].all_elements.iter().all(|&e| !self.els[e].fighting() || self.els[e].pos.dist(self.els[e].goal) < 60.0),
                    _ => false,
                },
            };
            // a leader with orders still to come under the plan waits for them: the Persian
            // divisions at Thermopylae attacked at the hour Xerxes set (Hdt 7.223), the tribune at
            // Cynoscephalae acted when he saw the chance he was sent for (Polybius 18.26)
            let planned = {
                let mut chain = vec![];
                let mut k = Some(c);
                while let Some(x) = k {
                    chain.push(self.cmds[x].id.as_str());
                    k = self.cmds[x].parent;
                }
                // (plan_waits >= 2) a wing whose divisions still have orders to come waits too: Ney
                // did not throw the left wing at La Haye Sainte before Napoleon's 13:00 attack
                let in_bag = self.tun.plan_transit > 0.0 && chain_has_mail(self, c);
                in_bag || self.script.iter().any(|sc| {
                    !sc.fired
                        && (chain.contains(&sc.entry.to.as_str())
                            || (self.tun.plan_waits >= 2.0 && {
                                let mut k = self.cmd_ix.get(&sc.entry.to).copied();
                                let mut hit = false;
                                while let Some(x) = k {
                                    if x == c {
                                        hit = true;
                                        break;
                                    }
                                    k = self.cmds[x].parent;
                                }
                                hit
                            }))
                })
            };
            // (obj_taken_k) its attack on a place done -- every fighting body on its goal, standing, no
            // enemy within its engagement reach -- while its commander's own order is to attack and the
            // plan has nothing more for it: the commander sends it on against the nearest enemy still in
            // the field within the reach the leader's own initiative looks (1500 m), by courier from
            // his post. An attack order is "advance on target and engage until it breaks"
            // (OrderKind::Attack); a place with no enemy left on it is no end to the attack the
            // commander ordered (the brigade stood on its objective for hours with the fight 1.5 km
            // off: Austerlitz s1, Valhubert's and Beker's brigades 09:32-14:00, formation_audit_report.md)
            let attack = self.cmds[c].order.as_ref().filter(|o| {
                self.tun.obj_taken_k > 0.0 && o.distributed && o.ready_t <= self.t && o.spec.kind == OrderKind::Attack
                    && self.t - self.cmds[c].last_initiative_t > 600.0
                    && if self.tun.obj_next_k >= 1.0 {
                        !self.objective_order_pending(c, o.origin)
                    } else {
                        !planned && self.cmds[c].inbox.is_empty()
                    }
            });
            if let Some(attack) = attack {
                let done = matches!(attack.spec.target, Some(Target::Pos(_)));
                let par = self.cmds[c].parent.filter(|&p| {
                    self.lead(p).map(|pl| pl.alive && !pl.fled).unwrap_or(false) && self.cmds[p].order.as_ref().map(|o| o.spec.kind == OrderKind::Attack).unwrap_or(false)
                });
                // (obj_taken_k >= 2) the commander who gave the attack order sends it on though he holds himself
                let par = if self.tun.obj_taken_k >= 2.0 && par.is_none() { self.cmds[c].parent.filter(|&p| self.lead(p).map(|pl| pl.alive && !pl.fled).unwrap_or(false)) } else { par };
                // (obj_done_k) a parent with no commander of its own (a grouping of commands, as Pydna's
                // 'rom_main' under Paullus) is commanded by the nearest above it who has one
                let par = if self.tun.obj_done_k > 0.0 && self.tun.obj_taken_k >= 2.0 && par.is_none() {
                    let mut k = self.cmds[c].parent;
                    while let Some(x) = k {
                        if self.lead(x).is_some() {
                            break;
                        }
                        k = self.cmds[x].parent;
                    }
                    k.filter(|&x| self.lead(x).map(|pl| pl.alive && !pl.fled).unwrap_or(false))
                } else {
                    par
                };
                // (obj_done_k >= 2) an attack on an enemy command none of whose bodies still stands in the
                // field (every one broken, fled or gone) has ended as an attack on a place taken does: there
                // is no "until it breaks" left in it (Pydna s3 with footing_k: Ala dextra stood 26-29 bodies
                // Idle under 'Attack Agema' from 16:45 to dark, every Macedonian foot body broken by then)
                let gone_foe = self.tun.obj_done_k >= 2.0 && match &attack.spec.target {
                    Some(Target::Named(n)) => self.cmd_ix.get(n).map(|&tc| self.cmds[tc].side != side && !self.cmds[tc].all_elements.iter().any(|&e| self.els[e].fighting())).unwrap_or(false),
                    _ => false,
                };
                // (obj_done_k >= 3) an attack on a place with no enemy still fighting within the commander's
                // 1500 m look (the same look he sends it on by) is over as well: what is left near it are
                // fugitives and the surrendered, who hold no ground (Pydna s1, obj_done_k 2 with sup_mutual_k and
                // sup_cycle_k: Legio I on 'Attack 2133,2795' 16:15-17:15 with no Macedonian body unbroken from
                // 16:35, every standing maniple with a surrendered or fleeing body within its 300 m reach)
                let clear = self.tun.obj_done_k >= 3.0 && done && {
                    let at = self.cmd_centroid(c).unwrap_or(l.pos);
                    !self.els.iter().any(|o| o.side != side && o.fighting() && self.cmds[o.cmd].arrived && o.pos.dist(at) < 1500.0)
                };
                let done = done || gone_foe;
                if done && par.is_some() {
                    // An ordered mounted pursuit is still part of the assignment.
                    // Ignoring absent pursuers in the vote below let two idle
                    // squadrons speak for all five of Laelius' at Zama. Let
                    // recall_pursuit assemble the wing before a routine follow-up.
                    // Couriers and fresh scripted orders remain authoritative.
                    let awaiting_riders = self.tun.recall_k > 0.0 && attack.spec.pursue == Some(true)
                        && self.cmds[c].elements.iter().any(|&i| {
                            let b = &self.els[i];
                            matches!(b.kind, Kind::Cavalry | Kind::Chariot) && Self::away_in_pursuit(b)
                                && (self.cmds[c].pursued || self.cmds[c].distributed_foe.is_some_and(|(foe, _)| {
                                    // The pursuit can start between the ten-second recall polls.
                                    b.charge.is_some_and(|j| self.cmds[foe].all_elements.contains(&(j as usize)))
                                }))
                        });
                    let els: Vec<usize> = self.cmds[c].elements.iter().copied().filter(|&e| self.els[e].fighting()).collect();
                    // (a body still marching up does not hold the others: every body that stands is on
                    // its goal with no enemy in reach, and they are the greater part of its men [U: half])
                    let mut on = 0.0f32;
                    let mut all = 0.0f32;
                    let mut ok = !els.is_empty();
                    for &e in &els {
                        let b = &self.els[e];
                        // (obj_done_k) a body gone off from the place -- pursuing, or charging or fighting
                        // farther than its engagement reach from its own place on the objective -- neither
                        // holds the others nor counts among them; one stood behind a friend on its way
                        // (sup_hold) with no enemy in reach stands where its place lets it, as on its goal
                        if self.tun.obj_done_k > 0.0 {
                            // (whatever it has near it out there: fugitives and the surrendered are nearest enemies too)
                            if b.act == Act::Pursuing || (!matches!(b.act, Act::Idle | Act::Moving) && b.pos.dist(b.slot) > b.engage_r) {
                                continue;
                            }
                            if b.act == Act::Idle && b.sup_hold && b.via.is_empty() && !b.nearest_enemy.map(|(_, d)| d < b.engage_r).unwrap_or(false) {
                                all += b.men;
                                on += b.men;
                                continue;
                            }
                        }
                        // (obj_done_k >= 3) a body Idle within its own reach of its goal stands on it: the diagonal
                        // of its own footprint (front by depth), so that its ground where it stands and its ground
                        // on the place overlap -- not a fixed 60 m, which is three maniple fronts and a fifth of a
                        // battalion's. With the attack clear (above) no enemy in reach is a foe who holds ground,
                        // and a body still at blows near its place is cutting down fugitives: it neither holds the
                        // others nor counts among them
                        // (obj_done_k >= 4) with the attack clear, a body halted behind a friend of its side stands
                        // where its place lets it whether or not a waypoint of its way there is still ahead of it
                        // (Cannae s1, sup_mutual_k + sup_cycle_k: Gauls E front 9, halted behind front 8 with one
                        // waypoint left, kept the whole of Gauls (east of centre) on 'Attack 2841,1849' from the
                        // Roman army's break at 08:16 to dark; holes 1 -> 179 snapshot-pairs vs obj_done_k 3 alone)
                        if self.tun.obj_done_k >= 4.0 && clear && b.act == Act::Idle && b.sup_hold {
                            all += b.men;
                            on += b.men;
                            continue;
                        }
                        if self.tun.obj_done_k >= 3.0 {
                            let foe_near = !clear && b.nearest_enemy.map(|(_, d)| d < b.engage_r).unwrap_or(false);
                            if foe_near {
                                ok = false;
                            } else if b.act == Act::Idle {
                                all += b.men;
                                if b.via.is_empty() && (b.pos.dist(b.goal) < b.width.dhypot(b.depth) || clear && b.sup_hold) {
                                    on += b.men;
                                } else {
                                    ok = false;
                                }
                            } else if b.act == Act::Moving {
                                all += b.men;
                            } else if !clear {
                                ok = false;
                            }
                            continue;
                        }
                        all += b.men;
                        if b.nearest_enemy.map(|(_, d)| d < b.engage_r).unwrap_or(false) || !matches!(b.act, Act::Idle | Act::Moving) {
                            ok = false;
                        } else if b.act == Act::Idle {
                            if b.pos.dist(b.goal) < 60.0 && b.via.is_empty() {
                                on += b.men;
                            } else {
                                ok = false;
                            }
                        }
                    }
                    // Supports stopped behind friends still count towards the majority, but
                    // a place needs at least one body on its assigned attack slot. A temporary
                    // goal can be where a body stopped, far short of that slot. Defeating a
                    // named enemy has no such geographical condition.
                    let taken = !awaiting_riders && ok && on > 0.5 * all && (gone_foe || els.iter().any(|&e| {
                        let b = &self.els[e];
                        b.act == Act::Idle && b.mode == Mode::Attack && b.order_t >= attack.ready_t
                            && b.via.is_empty() && b.pos.dist(b.slot) < b.width.dhypot(b.depth)
                    }));
                    if taken {
                        let at = self.cmd_centroid(c).unwrap_or(l.pos);
                        let mut best = (1500.0f32, usize::MAX);
                        // (obj_done_k >= 4) the commander sends it on against an enemy no friend is already
                        // fighting -- one at blows, firing or in a lull is engaged with someone of his, as is one a
                        // friend is charging or fighting -- not across the field into another's fight
                        let mut busy = vec![false; if self.tun.obj_done_k >= 4.0 { self.els.len() } else { 0 }];
                        if self.tun.obj_done_k >= 4.0 {
                            for (j, f) in self.els.iter().enumerate() {
                                if f.side != side && matches!(f.act, Act::Melee | Act::Lull | Act::Firing) {
                                    busy[j] = true;
                                }
                                if f.side == side && f.fighting() && matches!(f.act, Act::Melee | Act::Lull | Act::Firing | Act::Charging) {
                                    for t in [f.target, f.charge].into_iter().flatten() {
                                        if (t as usize) < busy.len() {
                                            busy[t as usize] = true;
                                        }
                                    }
                                }
                            }
                        }
                        let mut busy_near = false;
                        let mut best_busy = (1500.0f32, usize::MAX);
                        for (j, o) in self.els.iter().enumerate() {
                            if self.tun.obj_done_k >= 4.0 && o.side != side && o.fighting() && self.cmds[o.cmd].arrived && busy[j] {
                                let d = o.pos.dist(at);
                                busy_near |= d < 1500.0;
                                if d < best_busy.0 {
                                    best_busy = (d, j);
                                }
                                continue;
                            }
                            if o.side != side && o.fighting() && self.cmds[o.cmd].arrived {
                                let d = o.pos.dist(at);
                                if d < best.0 {
                                    best = (d, j);
                                }
                            }
                        }
                        // (obj_next_k) every enemy within his look engaged with friends, and no fugitives at hand
                        // (obj_done_k 6 below): it goes to the nearest of those fights, at the part of the enemy
                        // before it -- march to the guns -- rather than stand on the ground it took
                        let fugitives = self.tun.obj_done_k >= 6.0 && els.iter().any(|&e| {
                            let b = &self.els[e];
                            self.els.iter().any(|o| o.side != side && o.present && o.men > 0.0 && o.state.fleeing() && !o.feigning && o.pos.dist(b.pos) < 120.0 + 0.5 * (b.width + o.width))
                        });
                        if self.tun.obj_next_k >= 1.0 && best.1 == usize::MAX && best_busy.1 != usize::MAX && !fugitives {
                            best = best_busy;
                        }
                        if best.1 != usize::MAX {
                            let p = par.unwrap();
                            let ecmd = self.els[best.1].cmd;
                            self.cmds[c].last_initiative_t = self.t;
                            let pursue = self.cmds[p].order.as_ref().and_then(|o| o.spec.pursue);
                            let spec = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Named(self.cmds[ecmd].id.clone())), pursue, ..Default::default() };
                            let note = format!("objective taken: on against {}", self.cmds[ecmd].name);
                            if self.tun.obj_done_k >= 5.0 && self.tun.obj_next_k < 1.0 {
                                let eid = self.cmds[ecmd].id.clone();
                                self.sent_on.insert(c, eid);
                            }
                            self.event("objective", side as i32, c as i32, -1, format!("{} sends {} on against {}", self.leader_name(p), self.cmds[c].name, self.cmds[ecmd].name));
                            self.send_follow_up(p, c, spec, note);
                            continue;
                        }
                        // (obj_done_k >= 6) nor does it hold while a beaten enemy body still in flight (routing
                        // or broken, not yet surrendered) is within the follow-up reach of one of its bodies
                        // (120 m, the reach at which a body is tempted after routers, tactics.rs): the victors
                        // take the fugitives at hand before they stand (Austerlitz s1-4, obj_done_k 5: St-Hilaire's
                        // brigades held at 12:28-13:10 with broken and routing bodies of the 3rd Column 100-500 m
                        // off; Przybyszewski's column was taken almost whole about Sokolnitz)
                        if (gone_foe || busy_near || clear) && fugitives {
                            continue;
                        }
                        // (obj_done_k >= 2) the enemy it was sent against is gone and none stands within the
                        // reach the commander looks: the attack is over, the command holds its ground
                        if gone_foe {
                            let p = par.unwrap();
                            self.cmds[c].last_initiative_t = self.t;
                            let spec = OrderSpec { kind: OrderKind::Hold, ..Default::default() };
                            self.event("objective", side as i32, c as i32, -1, format!("{}: the enemy before {} is gone; it holds its ground", self.leader_name(p), self.cmds[c].name));
                            self.send_follow_up(p, c, spec, "the enemy before it gone: hold".to_string());
                            continue;
                        }
                        // (obj_done_k >= 4) every enemy within his look is already engaged with friends: it holds
                        // the ground it took rather than march across the field into another's fight
                        if busy_near && !clear {
                            let p = par.unwrap();
                            self.cmds[c].last_initiative_t = self.t;
                            let spec = OrderSpec { kind: OrderKind::Hold, ..Default::default() };
                            self.event("objective", side as i32, c as i32, -1, format!("{}: every enemy near {} is engaged with friends; it holds the ground it took", self.leader_name(p), self.cmds[c].name));
                            self.send_follow_up(p, c, spec, "the enemy near it engaged: hold".to_string());
                            continue;
                        }
                        // (obj_done_k >= 3) the place taken and no enemy still fighting within his look: the attack
                        // is over and the command holds the ground it took
                        if clear {
                            let p = par.unwrap();
                            self.cmds[c].last_initiative_t = self.t;
                            let spec = OrderSpec { kind: OrderKind::Hold, ..Default::default() };
                            self.event("objective", side as i32, c as i32, -1, format!("{}: no enemy stands before {}; it holds the ground it took", self.leader_name(p), self.cmds[c].name));
                            self.send_follow_up(p, c, spec, "no enemy left before it: hold".to_string());
                            continue;
                        }
                    }
                }
            }
            if !own {
                continue;
            }
            if idle && !(planned && self.tun.plan_waits > 0.0) && near.1 != usize::MAX && near.0 < 1500.0 && self.t - self.cmds[c].last_initiative_t > 600.0 {
                let enemy = &self.els[near.1];
                let enemy_vulnerable = matches!(enemy.state, MState::Shaken | MState::Wavering) || enemy.cohesion < 0.6 || enemy.act == Act::Pursuing;
                let my_cav = self.cmds[c].all_elements.iter().filter(|&&e| self.els[e].fighting()).any(|&e| self.els[e].kind == Kind::Cavalry);
                let ai = (l.spec.aggression * l.spec.initiative).dpowf(1.5);
                let mut p = 0.1 * ai * (1.0 - l.spec.obedience) * if enemy_vulnerable { 2.0 } else { 0.3 };
                if my_cav && enemy_vulnerable && near.0 < 1000.0 && l.spec.aggression > 0.6 {
                    p += 0.08 * ai * (1.0 - l.spec.obedience);
                }
                if near.0 > 1000.0 {
                    p *= 0.3;
                }
                if self.cmds[c].depth == 0 {
                    p = 0.0; // army/wing commanders don't throw everything in on a whim
                }
                if rng.chance(p) {
                    self.cmds[c].last_initiative_t = self.t;
                    let ecmd = self.els[near.1].cmd;
                    let spec = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Named(self.cmds[ecmd].id.clone())), pursue: Some(l.spec.aggression > 0.7), ..Default::default() };
                    self.event(
                        "initiative",
                        side as i32,
                        c as i32,
                        -1,
                        format!("{} attacks {} on own initiative", l.spec.name, self.cmds[ecmd].name),
                    );
                    self.set_order(c, spec, false);
                }
            }
            // Caution: halt costly attacks
            if let Some(o) = &self.cmds[c].order {
                if matches!(o.spec.kind, OrderKind::Attack) && o.distributed {
                    let loss = self.cmds[c].all_elements.iter().map(|&e| self.els[e].losses()).sum::<f32>() / self.cmds[c].men0.max(1.0);
                    if loss > 0.25 + 0.4 * (1.0 - l.spec.caution) && rng.chance(0.3 * l.spec.caution) {
                        self.event("halt", side as i32, c as i32, -1, format!("{} halts the costly attack", l.spec.name));
                        let spec = OrderSpec { kind: OrderKind::Hold, ..Default::default() };
                        self.set_order(c, spec, true);
                    }
                }
            }
        }
    }

    pub fn leader_lost_shock(&mut self, c: usize, shock: f32) {
        if self.tun.army_news > 0.0 {
            // (army_news) counted once per body, as news falling off with distance from where the
            // leader fell or rode off (collapse_triggers.md:46; Gesta Guillelmi II.18): the chief's
            // loss reaches the whole army, a subordinate's his own command. The army-break
            // threshold reads the chief's loss through `resolve` (army_phase); no lasting drain.
            // Size: morale_cohesion.md 9.1, leader killed or wounded: morale -0.05, cohesion -0.10
            // for men under him, x how much they leaned on him -- his standing with them, the same
            // charisma x (1.5 leading from the front) that sets his aura -- and x the caller's
            // killed : fled : wounded proportion (shock / 0.3). Fall-off: full within his aura
            // radius (men who saw him fall), r/d beyond (the news, diluted).
            let side = self.cmds[c].side as usize;
            let (at, r, standing) = match self.lead(c) {
                Some(l) => (l.pos, l.spec.radius.unwrap_or(self.era_sight_r()), l.spec.charisma * if l.spec.leads_from_front { 1.5 } else { 1.0 }),
                None => (self.cmd_centroid(c).unwrap_or(V2::ZERO), self.era_sight_r(), 1.0),
            };
            let k = standing * shock / 0.3;
            let chief = self.sides[side].root_cmd.and_then(|r| self.chief_of(r)) == Some(c);
            if chief {
                self.news_shock(side, at, r, 0.05 * k, 0.10 * k, None, false);
            } else {
                let els = self.cmds[c].all_elements.clone();
                self.news_shock(side, at, r, 0.05 * k, 0.10 * k, Some(&els), false);
            }
            let succ = match self.era {
                Era::Ancient | Era::Medieval => 40.0,
                _ => 25.0,
            } * self.tun.succession_min;
            let succ = self.succession_delay(c, succ);
            self.cmds[c].leaderless_until = self.t + succ * 60.0;
            return;
        }
        // (army_news 0) every body of his command, at any distance, loses shock x (1.3 - 0.6q) at
        // once. The callers' sizes (0.3 for a commander-in-chief or a leader killed outright, 0.15
        // for a subordinate, 0.25 fled, 0.05 wounded) carry no source; morale_cohesion.md 9.1's
        // suggestion is 0.05 (army_news uses it, x standing, falling off with distance), and that
        // doc rates all its coefficients low confidence. At Hastings Gyrth's death takes 0.15 off
        // each fyrd block of the west wing in one tick (repulse_report.md).
        let els = self.cmds[c].all_elements.clone();
        if self.tun.leader_news_k > 0.0 {
            // (leader_news_k) the same shock to the same bodies, by sight and by word: full to men
            // who see where he fell within his aura radius, r/d to those who see it from further,
            // and to those who cannot see it only when the word reaches them, d / courier later
            // (Xen. Anab. 1.9.31: Ariaeus 'no sooner perceived the fall of Cyrus than he betook
            // himself to flight, with the whole body of troops under his lead'; 1.10, 2.1.2-3: the
            // Greeks on the other wing 'were in complete ignorance of his death' until messengers
            // came at daybreak). The size is today's, unsourced (see above).
            let (at, r) = match self.lead(c) {
                Some(l) => (l.pos, l.spec.radius.unwrap_or(self.era_sight_r())),
                None => (self.cmd_centroid(c).unwrap_or(V2::ZERO), self.era_sight_r()),
            };
            let side = self.cmds[c].side as usize;
            // (lead_size_k) a subordinate's loss: morale_cohesion.md 9.1's size (see Tuning)
            let chief = self.sides[side].root_cmd.and_then(|rc| self.chief_of(rc)) == Some(c);
            if self.tun.lead_size_k > 0.0 && !chief {
                self.news_shock(side, at, r, 0.05, 0.10, Some(&els), true);
            } else {
            self.news_shock(side, at, r, shock, shock * 0.4, Some(&els), true);
            }
        } else {
            for e in els {
                let q = self.els[e].quality;
                self.els[e].morale -= shock * (1.3 - 0.6 * q);
                // logged with the army drain (column 5) so the drain tables show it
                self.els[e].mdrain_acc[5] += shock * (1.3 - 0.6 * q);
                self.els[e].cohesion -= shock * 0.4;
                self.els[e].coh_acc[5] += shock * 0.4;
            }
        }
        let side = self.cmds[c].side as usize;
        // the commander-in-chief's fall shakes the whole army (wherever the scenario puts him)
        if self.sides[side].root_cmd.and_then(|r| self.chief_of(r)) == Some(c) {
            self.sides[side].demoralization += shock * 1.5;
            // (break_news_k) heard by sight or by word from where he fell, and fading
            let at = match self.lead(c) {
                Some(l) => l.pos,
                None => self.cmd_centroid(c).unwrap_or(V2::ZERO),
            };
            self.demor_news(side, at, shock * 1.5);
        }
        let succ = match self.era {
            Era::Ancient | Era::Medieval => 40.0,
            _ => 25.0,
        } * self.tun.succession_min;
        let succ = self.succession_delay(c, succ);
        self.cmds[c].leaderless_until = self.t + succ * 60.0;
    }

    /// Scripted line relief (OrderKind::RotateLines): swap exhausted front elements with fresh rear
    /// ones on fixed thresholds. No scenario uses it; the doctrine-driven mechanism is
    /// `relieve_lines` (Tuning::relief_k).
    pub fn rotate_lines(&mut self) {
        if self.tick % ((30.0 / self.dt).max(1.0) as u64) != 0 {
            return;
        }
        for c in 0..self.cmds.len() {
            let Some(o) = &self.cmds[c].order else { continue };
            if o.spec.kind != OrderKind::RotateLines || !o.distributed {
                continue;
            }
            let face = V2::from_bearing(o.facing);
            let els: Vec<usize> = self.cmds[c].all_elements.iter().copied().filter(|&e| self.els[e].fighting()).collect();
            if els.len() < 2 {
                continue;
            }
            // front = most forward along facing
            let mut sorted = els.clone();
            sorted.sort_by(|&a, &b| self.els[b].goal.dot(face).partial_cmp(&self.els[a].goal.dot(face)).unwrap());
            let front_line = sorted[0];
            let fe = &self.els[front_line];
            let tired = fe.fatigue > 0.6 || fe.morale < fe.morale0 * 0.75 || fe.men < fe.men0 * 0.6;
            if !tired {
                continue;
            }
            // freshest rear element
            let Some(&fresh) = sorted[1..].iter().filter(|&&e| self.els[e].fatigue < 0.3 && self.els[e].morale > self.els[e].morale0 * 0.85).min_by(|&&a, &&b| self.els[a].fatigue.partial_cmp(&self.els[b].fatigue).unwrap()) else {
                continue;
            };
            let g1 = self.els[front_line].goal;
            let g2 = self.els[fresh].goal;
            self.els[front_line].goal = g2;
            self.els[front_line].mode = Mode::Withdraw;
            self.els[fresh].goal = g1;
            self.els[fresh].mode = Mode::Attack;
            self.els[fresh].engage_r = 150.0;
            let n1 = self.els[front_line].name.clone();
            let n2 = self.els[fresh].name.clone();
            self.event("relief", self.cmds[c].side as i32, c as i32, front_line as i32, format!("{n2} relieves {n1} in the front line"));
        }
    }

    /// (relief_k) Doctrine-driven relief of lines; see Tuning::relief_k and
    /// docs/research/params/line_relief.md. Formulas, not thresholds:
    /// - the front body F "cannot win" when its share of the push contest with the enemy it faces,
    ///   s_F = P_F / (P_F + P_E), is at most one half (Livy 8.8.9: "si hastati profligare hostem non
    ///   possent"); a body behind it, R, takes over when it would fight that enemy better,
    ///   s_R = P_R / (P_R + P_E') > s_F.
    ///   P is `melee_power`'s pressure: men in the front, fatigue of the front band, morale state,
    ///   cohesion, depth, armour. So fatigue, losses, being driven back (cohesion, morale) and the
    ///   freshness of the relievers all enter through the engine's own terms, each counted once.
    /// - the order takes the command's latency: the leader's processing time for his echelon and the
    ///   signal's travel (voice/trumpet within 250 m, else courier), as for any order (send_order).
    /// - the passage is made in a lull (Sabin JRS 2000 p. 14-16; Appian BC 3.68) and only if the
    ///   relievers can march up (quick step) and the front body pass back through the intervals
    ///   before the lull ends; where the lines have no intervals (F's way back or R's way forward
    ///   is covered by other formed friends) the files must open and re-form (the formation's change
    ///   time) for the blocked share of the front.
    /// - relievers are bodies of F's own command drawn up in a line behind F's (deployment geometry),
    ///   standing as supports and not yet relieved themselves: hastati, then principes, then triarii;
    ///   a relieved body follows behind and is not sent in again (Livy 8.8.9-10)
    /// - a `last_reserve` body (triarii) is used only when no other line behind F would do better
    ///   (Livy 8.8.11, "res ad triarios rediit").
    pub fn relieve_lines(&mut self) {
        // relieved bodies falling back: once at their place in the rear line, they take up their
        // command's order again ("hastati sequebantur", Livy 8.8.10)
        for i in 0..self.els.len() {
            let Some(b) = self.els[i].relief_back else { continue };
            let e = &self.els[i];
            if !e.fighting() {
                self.els[i].relief_back = None;
                continue;
            }
            if e.mode != Mode::Withdraw || e.pos.dist(b) < 5.0 {
                self.els[i].relief_back = None;
                self.rejoin_order(i);
            }
        }
        // (relief_iv_k) a reliever in the interval beside F: once it stands there, F falls back
        // straight through the gap it left ("hastati sequebantur", Livy 8.8.10) and the reliever
        // takes up the attack where it stands
        if self.tun.relief_iv_k > 0.0 {
            for r in 0..self.els.len() {
                let Some((f, back)) = self.els[r].relief_for else { continue };
                let f = f as usize;
                let (re, fe) = (&self.els[r], &self.els[f]);
                // given up: the reliever broke, was caught on its way, or has a new order
                if !re.fighting() || re.mode != Mode::Move || (re.melee_any && !re.via.is_empty()) {
                    self.els[r].relief_for = None;
                    continue;
                }
                let at = re.via.is_empty() && (re.pos.dist(re.slot) < 3.0 || (re.vel.len() < 0.1 && re.pos.dist(re.slot) < 0.5 * re.depth));
                if !at {
                    continue;
                }
                let f_on = fe.fighting() && fe.relief_back.is_none() && fe.mode != Mode::Withdraw;
                self.els[r].relief_for = None;
                // F still in its fight: it falls back once its way back is clear of formed friends
                if f_on {
                    let fe = &self.els[f];
                    let ob = crate::geom::Obb::new((fe.pos + back) * 0.5, fe.facing, fe.width, fe.pos.dist(back) + fe.depth);
                    let side = fe.side;
                    let clear = !(0..self.els.len()).any(|k| k != f && k != r && self.els[k].side == side && self.els[k].fighting() && ob.gap(&self.els[k].obb()) < 0.5);
                    if clear {
                        let facing = self.els[f].facing;
                        let e = &mut self.els[f];
                        e.goal = back;
                        e.slot = back;
                        e.mode = Mode::Withdraw;
                        e.clear_waypoints();
                        e.charge = None;
                        e.relief_back = Some(back);
                        e.relieved = true;
                        e.relief_since = -1.0;
                        e.goal_facing = facing;
                        let (n1, n2) = (self.els[f].name.clone(), self.els[r].name.clone());
                        let (side, c) = (self.els[f].side as i32, self.els[f].cmd as i32);
                        self.event("relief", side, c, f as i32, format!("{n2} comes up into the interval beside {n1}, which falls back through the gap"));
                    }
                }
                self.rejoin_order(r);
                let slot = self.els[r].pos;
                let e = &mut self.els[r];
                e.slot = slot;
                e.goal = slot;
            }
        }
        if self.tick % ((30.0 / self.dt).max(1.0) as u64) != 0 {
            return;
        }
        use crate::geom::Aspect;
        // (relief_iv_k) bodies already being relieved, and their relievers, are spoken for
        let pending: Vec<usize> = self.els.iter().filter_map(|e| e.relief_for.map(|(f, _)| f as usize)).collect();
        // formed close-order foot of a relief doctrine (skirmishers in open order are not relieved
        // as lines: they evade, Polybius 15.9.9)
        let relief_on = |w: &World, i: usize| w.cmds[w.els[i].cmd].doctrine.relief == Some(true) && w.reg.formations[w.els[i].form].file_w < 2.0;
        let mut used: Vec<usize> = Vec::new();
        for f in 0..self.els.len() {
            let ok = {
                let e = &self.els[f];
                e.fighting() && e.kind == Kind::Infantry && e.relief_back.is_none() && e.relief_for.is_none() && !pending.contains(&f) && e.mode != Mode::Withdraw && relief_on(self, f) && (e.melee_any || e.lull_left > 0.0) && !used.contains(&f)
            };
            let enemy = if ok { self.els[f].front_enemy.map(|(j, _)| j as usize).filter(|&j| self.els[j].fighting()) } else { None };
            let Some(j) = enemy else {
                self.els[f].relief_since = -1.0;
                continue;
            };
            let w = self.els[f].width.min(self.els[j].width).max(1.0);
            let share = |w0: &World, a: usize| -> f32 {
                let (_, pa) = w0.melee_power(a, j, w, Aspect::Front, Aspect::Front, 1);
                let (_, pe) = w0.melee_power(j, a, w, Aspect::Front, Aspect::Front, 1);
                if pa + pe > 0.0 { pa / (pa + pe) } else { 0.5 }
            };
            let s_f = share(self, f);
            let dbg = std::env::var("BSIM_DEBUG_RELIEF").map(|n| self.els[f].name.starts_with(&n)).unwrap_or(false);
            if dbg {
                eprintln!("relief t={:.0} {} s_F={:.2} lull={:.0} melee={} fat={:.2} mor={:.2}", self.t, self.els[f].name, s_f, self.els[f].lull_left, self.els[f].melee_any, self.els[f].fatigue_front(), self.els[f].morale);
            }
            let fwd = V2::from_bearing(self.els[f].facing);
            let (fpos, fw, fd) = (self.els[f].pos, self.els[f].width, self.els[f].depth);
            // (line_room_k >= 2) Relief at the commander's order: a fresh body sent in to attack the
            // enemy F is fighting, held up close behind F (it cannot march through F's ground), takes
            // F's place by the passage of lines -- "Caesar ordered the third line ... to advance. So,
            // as they had come up fresh and vigorous in place of the exhausted troops" (BC 3.94);
            // "the unexhausted were always taking the place of the exhausted" (BC 1.45); the second
            // line "up ... into the intervals ... to take over the burden of the combat" (Sabin JRS
            // 2000 p. 15-16). The order has been given (to R), so there is no "cannot win" test and
            // no further latency; the passage itself is the same as below: in a lull, through the
            // intervals, only if R would fight that enemy better than F. Without it the body sent
            // in stood idle behind the fight (line_room_k's Pharsalus and Zama losses).
            let mut ordered: Option<(usize, f32, bool)> = None;
            if self.tun.line_room_k >= 2.0 {
                let mut nb: Vec<u32> = Vec::new();
                self.grid.query(fpos, fw + fd + 20.0, |k| nb.push(k));
                for k in nb {
                    let k = k as usize;
                    let o = &self.els[k];
                    if k == f || used.contains(&k) || o.side != self.els[f].side || !o.fighting() || o.kind != Kind::Infantry || o.melee_any || o.lull_left > 0.0 || o.relief_back.is_some() || o.relief_for.is_some() || !relief_on(self, k) {
                        continue;
                    }
                    if o.mode != Mode::Attack || !matches!(o.act, Act::Moving | Act::Charging) {
                        continue;
                    }
                    // (relief_line_k) a body of a line drawn up behind F's, not F's neighbour in line
                    if self.tun.relief_line_k > 0.0 && !o.deployed_ahead(&self.els[f]) {
                        continue;
                    }
                    let rel = fpos - o.pos;
                    let along = rel.dot(fwd);
                    // directly behind F, overlapping its front, and held up against it (the contact
                    // clearance of movement's clear_step, 0.5 m, with a margin of one more)
                    if along < 0.5 * (fd + o.depth) || rel.dot(fwd.perp()).abs() >= 0.5 * (fw + o.width) || o.obb().gap(&self.els[f].obb()) > 1.5 {
                        continue;
                    }
                    if share(self, k) <= s_f {
                        continue;
                    }
                    if ordered.map(|(_, a, _)| along < a).unwrap_or(true) {
                        ordered = Some((k, along, false));
                    }
                }
            }
            if s_f > 0.5 && ordered.is_none() {
                self.els[f].relief_since = -1.0;
                continue;
            }
            // the bodies of F's own command standing behind it and covering its front
            let mut best: Option<(usize, f32, bool)> = None;
            // (relief_line_k) the lines of one legion are one relief, however the orders split them:
            // a line drawn up as its own command under the same parent (Caesar's cohorts at
            // Pharsalus in three lines, each line given its own signal, BC 3.89, 3.94) relieves the
            // line ahead of it as the principes relieve the hastati (Livy 8.8.9-11)
            let fc = self.els[f].cmd;
            let pool: Vec<usize> = if self.tun.relief_line_k >= 2.0 {
                match self.cmds[fc].parent {
                    Some(p) => self.cmds.iter().enumerate().filter(|(ci, c)| *ci == fc || c.parent == Some(p)).flat_map(|(_, c)| c.elements.iter().copied()).collect(),
                    None => self.cmds[fc].elements.clone(),
                }
            } else {
                self.cmds[fc].elements.clone()
            };
            for k in pool {
                if k == f || used.contains(&k) {
                    continue;
                }
                let o = &self.els[k];
                // a body of a sibling line has kept no station gap (its own order placed it): it is a
                // support while it stands clear of the enemy behind F
                let support = o.sup_gap > 0.0 || (o.cmd != fc && self.tun.relief_line_k >= 2.0 && o.contacts.is_empty() && matches!(o.act, Act::Idle | Act::Moving));
                // a fresh line drawn up behind F's, not yet relieved itself (Livy 8.8.9-11: hastati, then
                // principes, then triarii), standing as a support (not already gone forward)
                if !o.fighting() || o.kind != Kind::Infantry || o.melee_any || o.lull_left > 0.0 || o.relief_back.is_some() || o.relief_for.is_some() || o.mode == Mode::Withdraw || !relief_on(self, k) || o.relieved || !o.deployed_ahead(&self.els[f]) || !support {
                    continue;
                }
                let rel = fpos - o.pos;
                let along = rel.dot(fwd);
                // behind F's front or behind half the interval beside it (covering_friend)
                // wholly behind it: a body of another line, not a neighbour staggered in the same one
                if along < 0.5 * (fd + o.depth) || rel.dot(fwd.perp()).abs() >= fw + 0.5 * o.width {
                    continue;
                }
                // it would fight the same enemy better than the body it relieves
                if share(self, k) <= s_f {
                    continue;
                }
                let reserve = self.reg.unit_types[o.ut].last_reserve;
                let better = match best {
                    None => true,
                    Some((_, a, r)) => (r && !reserve) || (r == reserve && along < a),
                };
                if better {
                    best = Some((k, along, reserve));
                }
            }
            let best = if ordered.is_some() { ordered } else { best };
            let Some((r, along, _)) = best else {
                if dbg {
                    eprintln!("   no reliever behind");
                }
                self.els[f].relief_since = -1.0;
                continue;
            };
            if self.els[f].relief_since < 0.0 {
                self.els[f].relief_since = self.t;
            }
            // order latency: the command's leader sees it and signals (send_order's terms)
            let c = self.els[f].cmd;
            let (skill, lpos) = {
                let mut cc = Some(c);
                let mut found = (0.3, self.leader_pos(c));
                while let Some(ci) = cc {
                    if let Some(l) = self.lead(ci).filter(|l| l.alive && !l.fled) {
                        found = (l.spec.skill, self.leader_pos(ci));
                        break;
                    }
                    cc = self.cmds[ci].parent;
                }
                found
            };
            let dist = lpos.dist(fpos);
            let signal = if dist < 250.0 { dist / 30.0 } else { dist / self.era_courier(self.els[f].side) };
            let latency = self.base_processing_min(self.cmds[c].depth) * (1.5 - skill) * 60.0 + signal;
            if self.t - self.els[f].relief_since < latency && ordered.is_none() {
                continue;
            }
            // (relief_iv_k) the relieving body comes up into the interval beside F, at F's line, and
            // F then falls back straight through the gap (Livy 8.8.9-12; Polybius 15.9.7, 18.30.6-8;
            // Sabin JRS 90, 2000, p. 15-16, the supporting line "up smoothly into the intervals";
            // Caesar BC 3.93-94). A reliever standing in F's own file side-steps first, behind the
            // interval (a waypoint at its own line); with no free interval on either side of F there
            // is no relief: no body passes through another's file.
            if self.tun.relief_iv_k > 0.0 {
                let rd = self.els[r].depth;
                let (rpos, rw) = (self.els[r].pos, self.els[r].width);
                let right = fwd.perp();
                let lat = (rpos - fpos).dot(right);
                let first = if lat >= 0.0 { 1.0 } else { -1.0 };
                let (tw, th) = (self.terrain.width, self.terrain.height);
                let mut slot: Option<V2> = None;
                for sgn in [first, -first] {
                    // movement's contact clearance (0.5 m) on each side of the reliever
                    let s_pos = fpos + right * (sgn * (0.5 * (fw + rw) + 1.0)) - fwd * (0.5 * (fd - rd));
                    if s_pos.x < 0.0 || s_pos.y < 0.0 || s_pos.x > tw || s_pos.y > th {
                        continue;
                    }
                    let ob = crate::geom::Obb::new(s_pos, self.els[f].facing, rw, rd);
                    let free = !(0..self.els.len()).any(|k| k != r && k != f && self.els[k].active() && ob.gap(&self.els[k].obb()) < 0.5);
                    if free {
                        slot = Some(s_pos);
                        break;
                    }
                }
                let Some(s_pos) = slot else {
                    if dbg {
                        eprintln!("   R={} no free interval beside F", self.els[r].name);
                    }
                    continue;
                };
                used.push(f);
                used.push(r);
                // F falls back to the reliever's own line, straight behind where it stands
                let back = fpos - fwd * along.max(0.5 * (fd + rd) + 1.0);
                // behind the interval first, at its own line, when it stands off it
                let w = rpos + right * (s_pos - rpos).dot(right);
                let facing = self.els[f].facing;
                let e = &mut self.els[r];
                e.clear_waypoints();
                if w.dist(rpos) > 3.0 && (s_pos - rpos).dot(fwd) > 3.0 {
                    e.via.push_back(w);
                }
                e.goal = s_pos;
                e.slot = s_pos;
                e.mode = Mode::Move;
                e.act = Act::Moving;
                e.charge = None;
                e.sup_gap = 0.0;
                e.relief_since = -1.0;
                e.goal_facing = facing;
                e.relief_for = Some((f as u32, back));
                self.els[f].relief_since = -1.0;
                if dbg {
                    eprintln!("   R={} to the interval beside F at ({:.0},{:.0})", self.els[r].name, s_pos.x, s_pos.y);
                }
                continue;
            }
            // (relief_line_k) the relieving line comes up close behind the line it relieves before the
            // passage (Livy 8.8.9-10: the principes take the place of the hastati as they fall back
            // through the intervals; Sabin JRS 2000 p. 15-16: the supporting line comes up "into the
            // intervals ... to take over the burden of the combat"): a line standing farther back than
            // a bout's step cannot pass in one lull, so it is first brought up to F's back, and the
            // passage is then made in a lull as below (the commander's relief, line_room_k >= 2)
            let rd = self.els[r].depth;
            if self.tun.relief_line_k >= 2.0 && ordered.is_none() && self.els[r].cmd != self.els[f].cmd && along - 0.5 * (fd + rd) > self.tun.bout_step_m {
                used.push(f);
                used.push(r);
                let up = fpos - fwd * (0.5 * (fd + rd) + 1.0);
                // it marches up and halts at F's back (a move, not an attack: it does not run on
                // into F's ranks), ready for the passage
                let e = &mut self.els[r];
                e.goal = up;
                e.slot = up;
                e.mode = Mode::Move;
                e.act = Act::Moving;
                e.clear_waypoints();
                e.charge = None;
                e.sup_gap = 0.0;
                if dbg {
                    eprintln!("   R={} brought up behind F (gap {:.0})", self.els[r].name, along - 0.5 * (fd + rd));
                }
                continue;
            }
            // the passage, in this lull
            let lull = self.els[f].lull_left;
            // (engage_k) a front standing off every enemy it touches is in a lull of its fight
            let lull = if self.tun.engage_k > 0.0 && self.els[f].melee_any && !self.els[f].clash_any { lull.max(self.tun.bout_lull_s) } else { lull };
            // (relief_line_k) a line already up at F's back makes the pause itself: the front ranks
            // step back through it as a bout's step back (Livy 8.8.9-10, the hastati "withdrew
            // slowly" through the principes), so it need not wait for a lull of the fight
            let ready = self.tun.relief_line_k >= 2.0 && self.els[r].cmd != self.els[f].cmd && along - 0.5 * (fd + rd) <= self.tun.bout_step_m;
            let lull = if ready { lull.max(self.tun.bout_lull_s) } else { lull };
            if lull <= 0.0 {
                continue;
            }
            let gap = (along - 0.5 * (fd + rd)).max(0.0);
            let v = (self.reg.unit_types[self.els[r].ut].walk * 1.44).max(0.3); // quick step (movement.rs)
            // intervals: the share of F's front with no friendly body in its way back to R's line
            let mut overlap = 0.0;
            for k in 0..self.els.len() {
                // (relief_pass_k) R itself is not in F's way back: the two bodies are the passage, as F
                // is not counted in R's way forward below (Livy 8.8.9-10, the hastati withdraw through
                // the principes; Polybius 18.30.6-8, a legionary's 3 ft of room on each side lets the
                // files pass). Counting R made every relief by a body standing at F's back -- as the
                // commander's relief requires -- a re-forming of files longer than the lull
                // (Pharsalus s1: blocked 0.6-1.0, 74-119 s against a 90 s lull)
                if k == f || (k == r && self.tun.relief_pass_k > 0.0) {
                    continue;
                }
                let o = &self.els[k];
                if o.side != self.els[f].side || !o.fighting() || o.kind != Kind::Infantry || self.reg.formations[o.form].file_w >= 2.0 {
                    continue;
                }
                let rel = fpos - o.pos;
                let a2 = rel.dot(fwd);
                if a2 <= 0.0 || a2 > along + 0.5 * rd {
                    continue;
                }
                overlap += (0.5 * (fw + o.width) - rel.dot(fwd.perp()).abs()).clamp(0.0, fw.min(o.width));
            }
            // ... and the share of R's front with a friendly body (other than F) in its way forward to
            // F's line: in a quincunx R comes up through the interval beside F; with the intervals
            // closed (Cannae, Polybius 3.113.3) the front line's own bodies stand in its way
            let (rpos, rw) = (self.els[r].pos, self.els[r].width);
            let mut overlap_r = 0.0;
            for k in 0..self.els.len() {
                if k == f || k == r {
                    continue;
                }
                let o = &self.els[k];
                if o.side != self.els[f].side || !o.fighting() || o.kind != Kind::Infantry || self.reg.formations[o.form].file_w >= 2.0 {
                    continue;
                }
                let rel = o.pos - rpos;
                let a2 = rel.dot(fwd);
                if a2 <= 0.0 || a2 > along + 0.5 * fd {
                    continue;
                }
                overlap_r += (0.5 * (rw + o.width) - rel.dot(fwd.perp()).abs()).clamp(0.0, rw.min(o.width));
            }
            let blocked = (overlap / fw).max(overlap_r / rw).min(1.0);
            let pass_s = gap / v + blocked * self.reg.formations[self.els[r].form].change_s;
            if dbg {
                eprintln!("   ordered={} Rdpos=({:.0},{:.0}) Fdpos=({:.0},{:.0}) sup_gap={:.1}", ordered.is_some(), self.els[r].dpos.x, self.els[r].dpos.y, self.els[f].dpos.x, self.els[f].dpos.y, self.els[r].sup_gap);
                eprintln!("   R={} s_R={:.2} latency={:.0} since={:.0} gap={:.0} blocked={:.2} pass={:.0}s lull={:.0}", self.els[r].name, share(self, r), latency, self.els[f].relief_since, gap, blocked, pass_s, lull);
            }
            if pass_s > lull {
                continue;
            }
            used.push(f);
            used.push(r);
            let fgoal = fpos - fwd * along;
            let rgoal = self.els[r].pos + fwd * along;
            let facing = self.els[f].facing;
            {
                let e = &mut self.els[r];
                e.goal = rgoal;
                e.slot = rgoal;
                e.mode = Mode::Attack;
                e.clear_waypoints();
                e.charge = None;
                e.sup_gap = 0.0;
                e.relief_since = -1.0;
                e.goal_facing = facing;
            }
            {
                let e = &mut self.els[f];
                e.goal = fgoal;
                e.slot = fgoal;
                e.mode = Mode::Withdraw;
                e.clear_waypoints();
                e.charge = None;
                e.relief_back = Some(fgoal);
                e.relieved = true;
                e.relief_since = -1.0;
                e.goal_facing = facing;
            }
            let (n1, n2) = (self.els[f].name.clone(), self.els[r].name.clone());
            let side = self.els[f].side as i32;
            self.event("relief", side, c as i32, f as i32, format!("{n2} relieves {n1}, passing through the intervals in a lull"));
        }
    }
}

/// (plan_transit) a scripted order for c, or (plan_waits 2) for a command under it, is with the courier
/// (keep_dress_k) Bodies given as (across, along, width, depth) on an order's front: those whose
/// fronts overlap across it and that stand within two of their own depths + 5 m of one another
/// along it (the same rank, not a second line) are dressed out side by side, each beside the one
/// before it at `interval`, taken left to right; the shift is then re-centred so the line keeps its
/// centre. Returns the new across positions; bodies that overlap nothing are moved only by the
/// re-centring, and nothing at all when no body overlaps.
fn dress_pile(b: &[(f32, f32, f32, f32)], interval: f32) -> Vec<f32> {
    let mut out: Vec<f32> = b.iter().map(|x| x.0).collect();
    let mut ord: Vec<usize> = (0..b.len()).collect();
    ord.sort_by(|&p, &q| b[p].0.partial_cmp(&b[q].0).unwrap_or(std::cmp::Ordering::Equal).then(p.cmp(&q)));
    let mut moved = false;
    for (n, &q) in ord.iter().enumerate() {
        for &p in &ord[..n] {
            let rank = (b[q].1 - b[p].1).abs() < 0.5 * (b[p].3 + b[q].3) + 2.0 * b[p].3.max(b[q].3) + 5.0;
            // ... and footprints that overlap along it too: in one another's ranks, not a column
            let rank = rank && (b[q].1 - b[p].1).abs() < 0.5 * (b[p].3 + b[q].3);
            let need = out[p] + 0.5 * (b[p].2 + b[q].2) + interval;
            if rank && out[q] < need - interval {
                out[q] = need;
                moved = true;
            }
        }
    }
    if moved {
        let shift = (0..b.len()).map(|n| out[n] - b[n].0).sum::<f32>() / b.len() as f32;
        for o in out.iter_mut() {
            *o -= shift;
        }
    }
    out
}

fn chain_has_mail(w: &World, c: usize) -> bool {
    let mut st = vec![c];
    while let Some(x) = st.pop() {
        if w.cmds[x].inbox.iter().any(|m| !m.lost) {
            return true;
        }
        if w.tun.plan_waits >= 2.0 {
            st.extend(w.cmds[x].children.iter().copied());
        }
    }
    false
}


impl World {
    /// Whoever commands `c` now: the appointed leader, or (succ_k) the man who succeeded him.
    #[inline]
    pub fn lead(&self, c: usize) -> Option<&Leader> {
        let cm = &self.cmds[c];
        cm.acting.as_ref().or(cm.leader.as_ref())
    }

    pub fn lead_mut(&mut self, c: usize) -> Option<&mut Leader> {
        lead_of(&mut self.cmds[c])
    }

    /// (succ_k) the succession delay for a leader of `c` just killed: 5 min when his scripted
    /// successor is on the field to take over (command_control.md 3: scripted successor 0-5 min
    /// [E], the upper end), else the unscripted delay `succ` (min) as before.
    fn succession_delay(&self, c: usize, succ: f32) -> f32 {
        let killed = self.lead(c).map(|l| !l.alive).unwrap_or(false);
        if self.tun.succ_k > 0.0 && killed && self.scripted_successor(c).is_some() {
            5.0 * self.tun.succession_min
        } else {
            succ
        }
    }

    /// (succ_k) the command whose leader is the fallen leader's scripted successor, if he is on the
    /// field (alive, at his post) on the same side and is not set over this command.
    fn scripted_successor(&self, c: usize) -> Option<usize> {
        let name = self.lead(c)?.spec.successor.clone()?;
        let side = self.cmds[c].side;
        let mut anc = vec![];
        let mut k = Some(c);
        while let Some(x) = k {
            anc.push(x);
            k = self.cmds[x].parent;
        }
        (0..self.cmds.len()).find(|&x| {
            self.cmds[x].side == side && !anc.contains(&x) && self.cmds[x].arrived && self.lead(x).map(|l| l.alive && !l.fled && l.spec.name.contains(name.as_str())).unwrap_or(false)
        })
    }

    /// (succ_k) the senior subordinate: the leader of the largest sub-command at the shallowest
    /// level under `c` that has one at his post.
    fn senior_subordinate(&self, c: usize) -> Option<usize> {
        let mut level: Vec<usize> = self.cmds[c].children.clone();
        while !level.is_empty() {
            let best = level
                .iter()
                .copied()
                .filter(|&x| self.cmds[x].arrived && self.lead(x).map(|l| l.alive && !l.fled).unwrap_or(false))
                .fold(None::<usize>, |b, x| match b {
                    Some(y) if self.cmds[y].men0 >= self.cmds[x].men0 => Some(y),
                    _ => Some(x),
                });
            if best.is_some() {
                return best;
            }
            level = level.iter().flat_map(|&x| self.cmds[x].children.iter().copied()).collect();
        }
        None
    }

    /// (succ_k) A command whose leader was killed (or moved up to succeed a fallen superior) is
    /// taken over once the succession delay has run: by the scripted successor, else the senior
    /// subordinate, else the command's own senior officer. A subordinate who moves up leaves his
    /// own command to its next in turn at once (the standing chain of command), so the chain
    /// refills from the top down. command_control.md 3 and 5.
    pub fn succession(&mut self) {
        for c in 0..self.cmds.len() {
            let gone = match self.lead(c) {
                Some(l) => !l.alive || l.promoted,
                None => false,
            };
            if !gone || self.t < self.cmds[c].leaderless_until || !self.cmds[c].arrived {
                continue;
            }
            if !self.cmds[c].all_elements.iter().any(|&e| self.els[e].active()) {
                continue;
            }
            // a command left by a man who moved up passes down its own standing chain; the
            // scripted successor is the one named for the leader's fall
            let promoted = self.lead(c).map(|l| l.promoted).unwrap_or(false);
            let from = if promoted { None } else { self.scripted_successor(c) }.or_else(|| self.senior_subordinate(c));
            let fallen_name = self.lead(c).map(|l| l.spec.name.clone()).unwrap_or_default();
            let new = match from {
                Some(x) => {
                    let l = self.lead_mut(x).unwrap();
                    let mut moved = l.clone();
                    l.fled = true;
                    l.promoted = true;
                    self.cmds[x].leaderless_until = self.t;
                    moved.spec.with = None;
                    moved.spec.successor = None;
                    moved
                }
                None => {
                    // no leader under him: the command's own senior officer, unnamed in the sources,
                    // with the engine's leaderless skill (set_order's 0.3) and the scenario format's
                    // default qualities
                    let spec: crate::scenario::LeaderSpec = serde_json::from_value(serde_json::json!({ "name": format!("{} (senior officer)", self.cmds[c].name), "skill": 0.3 })).expect("leader spec");
                    let pos = self.lead(c).map(|l| l.pos).unwrap_or(V2::ZERO);
                    Leader { spec, alive: true, wounded: false, fled: false, pos, killed_t: None, wounded_t: None, promoted: false }
                }
            };
            let side = self.cmds[c].side as i32;
            self.event("leader_succeeds", side, c as i32, -1, format!("{} takes command of {} in place of {}", new.spec.name, self.cmds[c].name, fallen_name));
            self.cmds[c].acting = Some(new);
        }
    }
}

/// `World::lead_mut` on a command alone (so the rest of the world stays borrowable)
pub fn lead_of(cm: &mut Command) -> Option<&mut Leader> {
    if cm.acting.is_some() { cm.acting.as_mut() } else { cm.leader.as_mut() }
}

/// (enemy_near `kind`) Is a body of kind `k` of the arm a trigger names? None: every arm.
pub(crate) fn arm_is(k: Kind, arm: Option<&str>) -> bool {
    match arm {
        None => true,
        Some("foot") => k == Kind::Infantry,
        Some("horse") => k == Kind::Cavalry,
        Some("chariot") => k == Kind::Chariot,
        Some("elephant") => k == Kind::Elephant,
        Some("artillery") => matches!(k, Kind::Artillery | Kind::Engine),
        Some(_) => false,
    }
}
