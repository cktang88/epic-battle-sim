//! Morale, cohesion, panic contagion, rout, rally and army-level collapse.
//! State machine & coefficients from docs/research/morale_cohesion.md.

use crate::data::Kind;
use crate::geom::{smoothstep, Aspect, V2};
use crate::scenario::OrderKind;
use crate::world::*;
use crate::fmath::DetMath;

impl World {
    fn leader_aura(&self, ei: usize) -> f32 {
        let e = &self.els[ei];
        let mut best: f32 = 0.0;
        let mut c = Some(e.cmd);
        let mut hops = 0;
        while let Some(ci) = c {
            if let Some(l) = self.lead(ci) {
                if l.alive && !l.fled {
                    let r = l.spec.radius.unwrap_or(match self.era {
                        crate::scenario::Era::Ancient | crate::scenario::Era::Medieval => 300.0,
                        _ => 450.0,
                    });
                    let d = l.pos.dist(e.pos);
                    if d < r {
                        let v = l.spec.charisma * if l.spec.leads_from_front { 1.5 } else { 1.0 } * (1.0 - 0.15 * hops as f32);
                        best = best.max(v);
                    }
                }
            }
            c = self.cmds[ci].parent;
            hops += 1;
        }
        best
    }

    /// Leadership effectiveness multiplier (Dupuy): 0.85 leaderless/out of reach .. 1.15 superb commander present.
    pub fn leadership(&self, ei: usize) -> f32 {
        let e = &self.els[ei];
        let mut best: f32 = 0.0;
        let mut c = Some(e.cmd);
        let mut hops = 0;
        while let Some(ci) = c {
            if hops > 2 {
                break;
            }
            if let Some(l) = self.lead(ci) {
                if l.alive && !l.fled {
                    let r = l.spec.radius.unwrap_or(400.0) * (0.7 + 0.6 * l.spec.skill);
                    if l.pos.dist(e.pos) < r || hops == 0 && self.cmds[ci].leaderless_until <= self.t {
                        best = best.max(l.spec.skill * (1.0 - 0.2 * hops as f32));
                    }
                }
            }
            c = self.cmds[ci].parent;
            hops += 1;
        }
        0.85 + 0.3 * best
    }

    /// The shallowest command under (and including) `root` that has a leader (breadth-first).
    /// (helpless_geo_k) The share of body i's men within reach of an enemy's blows: on each face in
    /// contact, the files (front, rear) or ranks (flank) the enemy frontage covers, to the depth the
    /// body itself fights (its formation's melee_ranks), over all its men (files x ranks).
    pub fn helpless_exposed(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let mut len = [0.0f32; 3];
        for c in e.contacts.iter() {
            let o = &self.els[c.0 as usize];
            if !o.state.fleeing() {
                len[(c.1 as usize).min(2)] += o.width;
            }
        }
        let (fw, rd) = (f.file_w.max(0.1), f.rank_d.max(0.1));
        let files = (e.width / fw).max(1.0);
        let ranks = e.ranks.max(1.0);
        let mr = f.melee_ranks.max(1.0).min(ranks);
        let men = len[0].min(e.width) / fw * mr + len[2].min(e.width) / fw * mr + len[1].min(e.depth) / rd * mr.min(files);
        (men / (files * ranks)).clamp(0.0, 1.0)
    }

    pub fn chief_of(&self, root: usize) -> Option<usize> {
        // (chief_k) the commander-in-chief named by the scenario, from the sources
        if self.tun.chief_k > 0.0 {
            if let Some(c) = self.sides[self.cmds[root].side as usize].chief {
                return Some(c);
            }
        }
        if self.tun.x_chief >= 2.0 {
            // experiment: the leader the side is named after ("English (Harold)")
            let sname = &self.sides[self.cmds[root].side as usize].name;
            if let (Some(a), Some(b)) = (sname.find('('), sname.find(')')) {
                let tok = sname[a + 1..b].split(|c: char| c == '&' || c == ',').next().unwrap_or("").trim().split_whitespace().next().unwrap_or("").to_lowercase();
                if tok.len() >= 3 {
                    let mut best: Option<(usize, usize)> = None;
                    let mut q = std::collections::VecDeque::from([root]);
                    while let Some(c) = q.pop_front() {
                        if let Some(l) = &self.cmds[c].leader {
                            let n = l.spec.name.to_lowercase();
                            if n.contains(&tok) && !n.contains("'s ") && !n.contains("' ") && best.map(|b| n.len() < b.1).unwrap_or(true) {
                                best = Some((c, n.len()));
                            }
                        }
                        q.extend(self.cmds[c].children.iter().copied());
                    }
                    if let Some((c, _)) = best {
                        return Some(c);
                    }
                }
            }
        }
        if self.tun.x_chief > 0.0 {
            // experiment: the shallowest level of the tree that has leaders; among them the most
            // eminent (charisma, then skill), not the first listed
            let mut level = vec![root];
            while !level.is_empty() {
                let best = level.iter().copied().filter(|&c| self.cmds[c].leader.is_some()).max_by(|&a, &b| {
                    let (la, lb) = (&self.cmds[a].leader.as_ref().unwrap().spec, &self.cmds[b].leader.as_ref().unwrap().spec);
                    (la.charisma + 0.01 * la.skill).total_cmp(&(lb.charisma + 0.01 * lb.skill))
                });
                if best.is_some() {
                    return best;
                }
                level = level.iter().flat_map(|&c| self.cmds[c].children.iter().copied()).collect();
            }
            return None;
        }
        let mut q = std::collections::VecDeque::from([root]);
        while let Some(c) = q.pop_front() {
            if self.cmds[c].leader.is_some() {
                return Some(c);
            }
            q.extend(self.cmds[c].children.iter().copied());
        }
        None
    }

    pub fn morale_phase(&mut self) {
        let dt = self.dt;
        let dtm = dt / 60.0;
        let n = self.els.len();
        let tun = self.tun.clone();
        // routing positions for contagion
        // enemy elephants (horses fear them)
        let elephants: Vec<(u8, V2, V2, usize)> = self.els.iter().enumerate().filter(|(_, e)| (e.fighting() || (tun.eleph_open_k > 0.0 && e.active() && e.act == Act::Rampage)) && e.kind == Kind::Elephant).map(|(k, e)| (e.side, e.pos, e.vel, k)).collect();
        let mut new_routs: Vec<usize> = vec![];
        let mut rejoin: Vec<usize> = vec![];
        let mut release: Vec<usize> = vec![];
        let mut elite_back: Vec<(usize, f32, V2)> = vec![];
        let mut friend_seen: Vec<f32> = vec![1.0; n];
        // (phys.rs) fugitives standing on a formed body's ground cannot re-form there
        let no_room: Vec<bool> = (0..n).map(|i| self.els[i].state.fleeing() && self.on_ground_of(i, true).is_some()).collect();
        // a fleeing body does not re-form while enemy fugitives are running through it either: the
        // files cannot be dressed among the men of the other side, and once re-formed it would stand
        // in ranks round them (the physical invariant fug_in)
        let no_room: Vec<bool> = no_room.into_iter().enumerate().map(|(i, r)| r || (self.els[i].state.fleeing() && self.enemy_fugitives_in(i))).collect();
        // (refuge_safe_k) bodies inside their own camp
        let in_refuge: Vec<bool> = if tun.refuge_safe_k > 0.0 { (0..n).map(|i| self.in_own_refuge(i)).collect() } else { Vec::new() };
        // (chief_rally_k) the routing body the commander-in-chief is with, on each side
        let mut chief_with: Vec<bool> = vec![false; n];
        if tun.chief_rally_k > 0.0 {
            for s in 0..self.sides.len() {
                if self.sides[s].broken {
                    continue;
                }
                let Some(c) = self.sides[s].root_cmd.and_then(|r| self.chief_of(r)) else { continue };
                let Some(l) = self.lead(c) else { continue };
                if !l.alive || l.fled || l.pos == V2::ZERO || !l.spec.leads_from_front {
                    continue;
                }
                if let Some(b) = self.leader_with(l.pos, s as u8) {
                    chief_with[b] = true;
                }
            }
        }
        // (repulse_k) where a beaten-off assault would fall back to re-form: bodies of foot attacking an
        // enemy that holds its ground, at the rally distance from it (Tuning::repulse_k)
        let repulse_goal: Vec<Option<V2>> = (0..n)
            .map(|i| {
                let e = &self.els[i];
                if tun.repulse_k <= 0.0 || e.mode != Mode::Attack || !e.fighting() || e.feigning || e.threat_flank != 0 {
                    return None;
                }
                if matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) || e.losses() >= 0.25 * e.men0 {
                    return None;
                }
                let (j, d) = e.nearest_enemy?;
                let mut foes: Vec<usize> = e.contacts.iter().map(|c| c.0 as usize).collect();
                foes.push(j as usize);
                let holds = foes.iter().all(|&k| {
                    let o = &self.els[k];
                    o.mode == Mode::Hold && !matches!(o.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant) && !matches!(o.act, Act::Charging | Act::Pursuing)
                });
                if !holds {
                    return None;
                }
                // At hand contact a wide line's centre may lie almost abeam of the
                // files holding us. Open the gap along the axis on which we measure
                // it, so the recoil clears the front instead of crossing its length.
                if e.contacts.contains(&(j, Aspect::Front as u8)) {
                    let (a, b) = (self.obb_of(i), self.obb_of(j as usize));
                    let (gap, away) = a.gap_axis(&b);
                    // At a corner the widest gap can be between the end files.
                    // If the near edge is ahead of our centre, open the gap
                    // between fronts even when the last files are abreast.
                    if away.dot(a.right).abs() > away.dot(a.fwd).abs() {
                        let ahead = (b.c - a.c).dot(a.fwd) - a.hd - b.proj_extent(a.fwd);
                        if ahead > -a.hd {
                            return Some(e.pos - a.fwd * (tun.rally_clear_m - ahead).max(0.0));
                        }
                    }
                    return Some(e.pos + away * (tun.rally_clear_m - gap).max(0.0));
                }
                let o = self.els[j as usize].pos;
                let away = if e.pos.dist(o) > 1.0 { (e.pos - o).norm() } else { self.sides[e.side as usize].retreat };
                Some(e.pos + away * (tun.rally_clear_m - d).max(0.0))
            })
            .collect();
        // A pursuer catches a beaten assault in hand contact. Once clear of
        // the original fight, the recoil can also run into a standing enemy
        // across its way (Cowpens, 7th Foot). Check the withdrawal step so
        // a brush along a flank or contact opening behind it stays harmless.
        let repulse_caught: Vec<bool> = (0..n)
            .map(|i| {
                let e = &self.els[i];
                if !e.repulsed || !e.melee_any {
                    return false;
                }
                if e.contacts.iter().any(|&(j, _)| {
                    let o = &self.els[j as usize];
                    o.mode != Mode::Hold || matches!(o.act, Act::Charging | Act::Pursuing)
                }) {
                    return true;
                }
                if !e.repulse_clear || e.mode != Mode::Withdraw {
                    return false;
                }
                let dir = (e.goal - e.pos).norm();
                let (step, friend) = self.clear_step(i, e.pos, dir, 0.5, false, false);
                step < 0.05 && !friend && e.contacts.iter().any(|&(j, _)| {
                    let j = j as usize;
                    self.els[j].fighting() && self.obb_of(i).gap_axis(&self.obb_of(j)).1.dot(dir) < -1e-3
                })
            })
            .collect();
        self.deliver_news();
        // the neighbour survey below reads a few fields of many bodies: a compact copy of them, so
        // that it does not walk the large element records. Iteration i changes only body i, so
        // its entry is refreshed before the next survey (the survey sees what it saw before).
        let mut nbs: Vec<NbSnap> = self.els.iter().map(NbSnap::of).collect();
        for i in 0..n {
            if i > 0 {
                nbs[i - 1] = NbSnap::of(&self.els[i - 1]);
            }
            if !self.els[i].active() {
                continue;
            }
            self.band_reconcile(i);
            let aura = self.leader_aura(i);
            let side = self.els[i].side;
            let demor = self.sides[side as usize].demoralization;
            // (break_news_k) the army's demoralization acts on a body as it has heard it, by sight
            // or by word, and fading (Tuning::break_news_k)
            let demor = if tun.break_news_k > 0.0 && tun.army_news <= 0.0 {
                self.els[i].heard_demor(self.t, tun.demor_decay_s)
            } else if tun.break_word_k > 0.0 && self.sides[side as usize].broken && self.t < self.els[i].brk_heard_t {
                // (break_word_k) the +0.8 the break added acts on a body only once the news reached it
                (demor - 0.8).max(0.0)
            } else {
                demor
            };
            let side_bad = self.sides[side as usize].bad_frac;
            // supports: a fighting friendly behind us, not in contact
            let mut support = false;
            let mut line_men = 0.0f32;
            let contagion: f32;
            let pos = self.els[i].pos;
            let back = -V2::from_bearing(self.els[i].facing);
            // Panic spreads in proportion to how much of what a man can see is running: the
            // (distance-weighted) fleeing fraction of friendly men around him. This is independent
            // of how the army is divided into elements.
            let mut horse_fear = 0.0;
            if self.els[i].kind == Kind::Cavalry {
                if tun.horse_fear_k > 0.0 {
                    // (horse_fear_k) only elephants coming at the horses, or in among them, frighten
                    // them into flight; the fear falls off over the last 200 m of their approach
                    let my_vel = self.els[i].vel;
                    for &(s, p, v, k) in &elephants {
                        // (eleph_open_k) a bolting beast is a stampede to any horse it bears down on,
                        // its own side's too (Polybius 15.12.2 [V]; Livy 30.33.14-16)
                        if s == side && !(tun.eleph_open_k > 0.0 && self.els[k].act == Act::Rampage) {
                            continue;
                        }
                        let d = p.dist(pos);
                        let touching = self.els[i].contacts.iter().any(|c| c.0 as usize == k);
                        let f = if touching {
                            1.0
                        } else if d < 200.0 {
                            let dir = (pos - p) * (1.0 / d.max(1.0));
                            let closing = (v - my_vel).dot(dir);
                            smoothstep(0.2, 1.0, closing) * (1.0 - d / 200.0).max(0.0).sqrt()
                        } else {
                            0.0
                        };
                        horse_fear = f32::max(horse_fear, 0.15 * tun.horse_fear_k.min(1.0) * f);
                    }
                } else {
                    for &(s, p, _, _) in &elephants {
                        if s != side && p.dist(pos) < 200.0 {
                            horse_fear = 0.15;
                        }
                    }
                }
            }
            // one neighbour survey for both: friends running within the contagion radius, and a
            // fighting friend standing behind us (not in contact) within 350 m
            {
                let r = tun.m_contagion_r;
                let (mut seen, mut fleeing) = (self.els[i].men.max(10.0), 0.0f32);
                let nbs = &nbs;
                let (sup_lat, my_w) = (tun.support_lateral > 0.0, self.els[i].width);
                // centre distances only (d < r, d < 350): no padding for body size needed
                // (contag_gap) the contagion distance is body to body: pad the query by both bodies' size
                let cgap = tun.contag_gap > 0.0;
                let my_box = self.obb_of(i);
                let qr = if cgap { r.max(350.0) + my_box.radius() + self.grid.max_r } else { r.max(350.0).min(r.max(300.0) + self.grid.max_r) };
                let this = &*self;
                this.grid.query_centers(pos, qr, |j| {
                    let j = j as usize;
                    if j == i {
                        return;
                    }
                    let o = &nbs[j];
                    if o.side != side {
                        return;
                    }
                    let d = o.pos.dist(pos);
                    let dc = if cgap && o.active { my_box.gap(&this.obb_of(j)).max(0.0) } else { d };
                    if o.active && dc < r {
                        let w = o.men * (1.0 - dc / r);
                        seen += w;
                        if o.fleeing && !o.feigning {
                            fleeing += w;
                        }
                    }
                    // (line_threat_k) friends in order within a front's width: the line this body stands in
                    if o.active && !o.fleeing && o.fighting && d < my_w + o.width {
                        line_men += o.men;
                    }
                    // ... and actually behind us, a second line covering our frontage, not a
                    // neighbour in the same line that happens to stand a few paces back
                    if support || !o.fighting || o.melee_any {
                        return;
                    }
                    let behind_us = !sup_lat || ((o.pos - pos).dot(back.perp())).abs() < 0.5 * (my_w + o.width);
                    if (o.pos - pos).dot(back) > 30.0 && d < 350.0 && behind_us {
                        support = true;
                    }
                });
                contagion = 4.0 * fleeing / seen;
                friend_seen[i] = seen;
            }
            let fb = self.reg.formations[self.els[i].form].morale_bonus;
            // a fleeing mob brushing past the flank is no attack on it
            let contact_flank = self.els[i].contacts.iter().filter(|c| !self.els[c.0 as usize].state.fleeing()).map(|c| c.1).max().unwrap_or(0);
            // the weight of a threat is its fighting power: men in order (a trampled crowd is not an envelopment)
            let flank_contact_by: Vec<(u32, f32)> = if tun.flank_union > 0.0 {
                self.els[i].contacts.iter().filter(|c| c.1 > 0 && !self.els[c.0 as usize].state.fleeing()).map(|c| { let o = &self.els[c.0 as usize]; (c.0, o.men * crate::combat::fighting_order(o.cohesion)) }).collect()
            } else {
                vec![]
            };
            let contact_flank_men: f32 = self.els[i].contacts.iter().filter(|c| c.1 > 0 && !self.els[c.0 as usize].state.fleeing()).map(|c| { let o = &self.els[c.0 as usize]; o.men * crate::combat::fighting_order(o.cohesion) }).sum();
            // depth bands: how each term is shared between the ranks that fight and those that wait
            let (wf_f, wf_r, wb_f, wb_r) = self.band_weights(&self.els[i]);
            // face to face with a formed enemy: in contact, in the lull of a few paces between bouts,
            // or with one standing within that distance (contact_rec_k)
            let at_close = {
                let e = &self.els[i];
                e.melee_any
                    || e.lull_left > 0.0
                    || e.nearest_enemy.map(|(j, d)| d < 2.0 * tun.bout_step_m && !self.els[j as usize].state.fleeing()).unwrap_or(false)
            };
            let melee_r = self.reg.formations[self.els[i].form].melee_ranks.max(1.0);
            let rank_d = self.reg.formations[self.els[i].form].rank_d;
            // (sq_gap_k) the open ground between sub-units, for a body that loses ranks below
            let sub_fd = (self.reg.formations[self.els[i].form].sub_ranks, self.reg.formations[self.els[i].form].sub_gap);
            let sq_gap = tun.sq_gap_k > 0.0 && sub_fd.0 > 0.0 && sub_fd.1 > 0.0;
            let stand = self.last_stand(i);
            // (helpless_geo_k) the share of the body's men within reach of an enemy's blows: on each
            // face in contact, the files (front, rear) or ranks (flank) the enemy frontage covers, to
            // the depth the body itself fights (melee_ranks), over all its men (files x ranks)
            let exposed = if tun.helpless_geo_k > 0.0 { self.helpless_exposed(i) } else { 1.0 };
            if let Some(n) = crate::dbg_env("BSIM_DEBUG_LULL") {
                let e = &self.els[i];
                if e.name.starts_with(n) && !e.state.fleeing() && e.men > 0.0 {
                    let (nn, nd) = e.nearest_enemy.map(|(j, d)| (self.els[j as usize].name.as_str(), d)).unwrap_or(("-", -1.0));
                    let cs: Vec<&str> = e.contacts.iter().map(|c| self.els[c.0 as usize].name.as_str()).collect();
                    eprintln!("lull\t{:.0}\t{}\t{}\t{:.0}\t{}\t{:.1}\t{}\t{:.4}\t{:.1}\t{:.0}\t{:.3}\t{:.3}\t{:.0}\t{:.3}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{:?}", self.t, e.name, e.melee_any as u8, e.lull_left, nn, nd, cs.join("|"), e.morale, e.men, e.men0, e.cas_tick, e.incoming_tick, self.t - e.beaten_t, e.fatigue_front(), e.officers, e.cohesion, e.pos.x, e.pos.y, e.act);
                }
            }
            let e = &mut self.els[i];
            // loss rate (fraction of initial strength per minute), ~5 min window
            let inst = e.cas_tick / e.men0.max(1.0) / dtm;
            let alpha = (dt / 300.0).min(1.0);
            e.loss_rate = e.loss_rate * (1.0 - alpha) + inst * alpha;
            let lr = e.loss_rate;
            // (reserve_foe_k) only its own side's beasts touched it this tick: not engaged
            let (eng0, by_friend) = (e.engaged_t, self.tun.reserve_foe_k > 0.0 && !e.melee_any && e.incoming_tick <= 0.0 && e.cas_tick > 0.0 && e.cas_tick <= e.cas_friend_tick);
            if e.melee_any || e.cas_tick > 0.0 || e.incoming_tick > 0.0 {
                e.engaged_t = self.t;
            }
            if by_friend {
                e.engaged_t = eng0;
            }
            // (breach_once_k) the files have closed again: a new breach is a new shock
            if e.cohesion >= 0.35 {
                e.breach_shk = false;
            }
            let amp = if lr > 0.03 { 1.0 + (lr - 0.03) / 0.03 } else { 1.0 };
            let sens = (1.3 - 0.6 * e.quality - 0.25 * e.experience).max(0.3);
            // Per band (front, rear), terms in the same order as the single-body sum so that with no
            // split (all weights 1) the result is bit-identical. Blow terms (losses, push, shock) load
            // the front; fear terms (flank/rear threat, unanswered fire, contagion) the rear (du Picq:
            // the rear ranks feel the danger without the release of fighting); the rest both alike.
            let fat_b = [e.fatigue_front(), e.fatigue_rear()];
            let wf = [wf_f, wf_r];
            let wb = [wb_f, wb_r];
            let mut drain_b = [0.0f32; 2];
            // (fire_harm) under fire that cannot be answered, the harm received weighs more: the
            // loss, suppression and fear-shock terms x (1 + m_unanswered / m_loss_k), see Tuning
            let unanswered = e.incoming_tick > 0.0 && !e.can_reply;
            let harm_x = if tun.fire_harm > 0.0 && unanswered { 1.0 + tun.m_unanswered / tun.m_loss_k.max(1e-6) } else { 1.0 };
            // (fat_target) fatigue lowers the recovery target instead of draining (mor_relax only)
            let fat_in_target = tun.fat_target > 0.0 && tun.mor_relax > 0.0;
            // (fat_target >= 2) under the additive recovery the same target form: the recovery
            // closes the gap to morale0 at k = m_recover x (1 quiet, 0.25 under fire or in contact)
            // x (0.4 + 0.6 officers) (below), and fatigue lowers where it closes to by
            // (m_fatigue / m_recover) x sens x fatigue, the level the flat drain settled at against
            // the quiet, full-cadre recovery: k (morale0 - off - M) = k (morale0 - M) - k off, a
            // fatigue term of m_fatigue x fatigue scaled by the recovery's own factor. Under fire or
            // face to face the recovery is quartered and so is the pull of fatigue: the flat drain
            // there drove the level it settles at four times lower (an even fight broke a fresh
            // line within half an hour on fatigue alone, melee_unblock_report.md)
            let m_fat = if fat_in_target {
                0.0
            } else if tun.fat_target >= 2.0 {
                // (engage_k) contacts all at standoff are quiet: men recover at the safety distance
                // (engage_k 2, diagnostic: they are not)
                let quiet = e.incoming_tick <= 0.0 && !if tun.engage_k >= 2.0 { e.melee_any } else { e.clash_any };
                tun.m_fatigue * if quiet { 1.0 } else { 0.25 } * (0.4 + 0.6 * e.officers)
            } else {
                tun.m_fatigue
            };
            let loss = tun.m_loss_k * (lr / tun.m_loss_ref) * amp;
            let suppression = tun.m_supp_k * e.suppression.min(1.5);
            for b in 0..2 {
                drain_b[b] = harm_x * (wb[b] * loss + suppression) + m_fat * fat_b[b] + horse_fear;
            }
            let mut drain = loss + suppression + tun.m_fatigue * e.fatigue + horse_fear;
            // threatened / attacked from flank or rear
            let mut flank = e.threat_flank;
            flank = flank.max(contact_flank);
            // a garrison behind walls defends all round and cannot see the panic outside
            let fort = self.terrain.fortified_at(pos);
            // the fear of being taken in flank scales with the weight of the threat against the body
            // threatened: 400 men wheeling onto a 3,700-man column (Leuctra) are not 3,000 falling on
            // a battalion (proportional, like contagion; a flank is decisive when it is a real force)
            let flank_men = if tun.flank_union > 0.0 {
                // (flank_union) one enemy body is one threat: the largest of its three measures
                // (perceived threat, overhang wheeling in, flank contact), summed over enemy bodies
                let mut by: Vec<(u32, f32)> = Vec::with_capacity(e.threat_by.len() + e.wrap_by.len() + flank_contact_by.len());
                for &(k, m) in e.threat_by.iter().chain(e.wrap_by.iter()).chain(flank_contact_by.iter()) {
                    match by.iter_mut().find(|x| x.0 == k) {
                        Some(x) => x.1 = x.1.max(m),
                        None => by.push((k, m)),
                    }
                }
                by.iter().map(|x| x.1).sum()
            } else {
                e.threat_men + e.wrap_men + contact_flank_men
            };
            // (line_threat_k) a threat is weighed against the line it falls on, not one company of it
            let weight = (flank_men / (e.men + if tun.line_threat_k > 0.0 { line_men } else { 0.0 }).max(1.0)).min(1.0);
            // (eleph_flank) an elephant has no flank to be turned (Tuning::eleph_flank)
            let weight = if tun.eleph_flank > 0.0 && e.kind == crate::data::Kind::Elephant { 0.0 } else { weight };
            let flank_term = match flank {
                1 => tun.m_flank,
                2 => tun.m_rear,
                _ => 0.0,
            } * (1.0 - 0.7 * fort) * weight;
            drain += flank_term;
            // (flank_harm) the threat to a flank or rear multiplies the harm the body suffers instead of
            // draining at a flat rate whatever happens: morale_cohesion.md 3, "flank threat x2.0, rear
            // x3.0" on the morale-loss rate (du Picq's turned flank), by the weight of the threat
            let flank_x = if tun.flank_harm > 0.0 {
                let k = match flank { 1 => 1.0, 2 => 2.0, _ => 0.0 } * (1.0 - 0.7 * fort) * weight;
                drain -= flank_term;
                // The extra cost of being turned is fear, even when measured by
                // the blows. Keep the blows on the fighting ranks and share only
                // the increment by fear weights. Both sets average to one.
                for b in 0..2 {
                    drain_b[b] += k * harm_x * wf[b] * (loss + suppression);
                }
                k
            } else {
                for b in 0..2 {
                    drain_b[b] += wf[b] * flank_term;
                }
                0.0
            };
            // (no extra multiplier for being engaged in front as well: a flank attack on an engaged
            // body works through the casualties and disorder it inflicts -- flank_mult/rear_mult in
            // melee -- and surrounded men fought on and were killed in place, Cannae (Polybius
            // 3.116) and the kolonos (Hdt 7.225); flank_attack_break.md)
            let m_unans = tun.m_unanswered;
            // (helpless_k) a body packed in the press, its men with no room to strike (press_k
            // `packed`: their blows and shove fall with 1 - packed), takes the harm it cannot answer
            // as under fire it cannot answer: the same m_unanswered, on the share of men so held, and
            // counted once with the fire term (the larger of the two). Du Picq (Battle Studies, lines
            // 7340-7343): the pike 'exposed him to injury without being able to return blow for blow',
            // which the soldier felt as 'a passive role'; Napoleon via du Picq (7848-7855): 'the
            // instinct of man is not to let himself be killed without defending himself' -- past a
            // point he 'will go either forward or back'. Tuning::helpless_k.
            let unans_fire: f32 = if e.incoming_tick > 0.0 && !e.can_reply && tun.fire_harm <= 0.0 { 1.0 } else { 0.0 };
            let helpless = if tun.helpless_k > 0.0 && e.melee_any && e.kind == Kind::Infantry { e.packed.clamp(0.0, 1.0) * exposed } else { 0.0 };
            let unans_share = unans_fire.max(helpless);
            if unans_share > 0.0 {
                drain += m_unans * unans_share;
                for b in 0..2 {
                    drain_b[b] += wf[b] * m_unans * unans_share;
                }
            }
            // continuing drain while friends in view are running: a rate per routing neighbour, not
            // growing with how many run (morale_cohesion.md 5: 0.02/min while a neighbour routs, halved
            // with a leader present). Saturates once a quarter of what is seen is running.
            let steady = 1.0 - 0.5 * aura.min(1.0);
            let contag_term = tun.m_contagion * contagion.min(1.0) * (1.0 - 0.7 * fort) * steady;
            drain += contag_term;
            // (army_news) no standing army-wide drain: the news of a disaster is a one-time shock
            let army_term = if tun.army_news > 0.0 { 0.0 } else { tun.m_army_drain * demor };
            drain += army_term;
            for b in 0..2 {
                drain_b[b] += wf[b] * contag_term;
                drain_b[b] += army_term;
            }
            // the front sees its own rear melting away: "the contagion of flight spreads from the last
            // ranks to the first" (du Picq, Battle Studies, lines 2948-2950)
            let th_rout_e = tun.th_rout + 0.1 * (0.5 - e.quality) - 0.03 * e.motivation;
            if e.band && e.rear_men > 0.0 && e.morale_rear() < th_rout_e {
                let own = 4.0 * e.rear_men / e.men.max(10.0);
                let extra = (contagion + own).min(1.0) - contagion.min(1.0);
                drain_b[0] += tun.m_contagion * extra * (1.0 - 0.7 * fort) * steady;
            }
            // ground given and then regained is not lost: a line that steps back after a bout and comes
            // on again to the fighting distance (Sabin p. 14) has given nothing (push_ground_k)
            if tun.push_ground_regain > 0.0 && e.ground_given > 0.0 && !e.state.fleeing() {
                let adv = (e.pos - e.gg_pos).dot(V2::from_bearing(e.facing));
                if adv > 0.0 {
                    e.ground_given = (e.ground_given - adv).max(0.0);
                }
            }
            e.gg_pos = e.pos;
            // a respite restores the order and heart lost by giving ground (push_ground_k)
            if e.ground_given > 0.0 && self.t - e.beaten_t > 3.0 * tun.bout_lull_s {
                e.ground_given *= (1.0 - dt / 600.0).max(0.0);
            }
            let mut rec = 0.0;
            // (engage_k) contacts all at standoff are quiet: men recover at the safety distance
            // (engage_k 2, diagnostic: they are not)
            let quiet = e.incoming_tick <= 0.0 && !if tun.engage_k >= 2.0 { e.melee_any } else { e.clash_any };
            // men who went back with wounded drift back to the colours once things are quiet
            if quiet && !e.state.fleeing() && e.absent > 0.0 {
                let back = e.absent * (dtm / 25.0).min(1.0);
                e.absent -= back;
                e.men += back;
            }
            // (mor_relax) gap-closing recovery: rate k toward a target, see Tuning::mor_relax
            let relax = tun.mor_relax > 0.0;
            let (rk, rtarget) = if relax {
                let close = at_close || !quiet;
                let k = tun.rec_k0
                    * (0.4 + 0.6 * e.officers)
                    * (0.5 + e.quality)
                    * (1.0 + aura)
                    * if support { 1.0 + tun.rec_support } else { 1.0 }
                    * (1.0 + fb).max(0.5)
                    * if close { tun.rec_contact } else { 1.0 };
                (k, (e.morale0 + 0.08 * aura).min(1.0))
            } else {
                (0.0, 0.0)
            };
            if relax {
                rec = rk * (rtarget - e.morale);
            } else if e.morale < e.morale0 {
                // officers and sergeants steady the men; without them recovery is slow
                rec += tun.m_recover * (e.morale0 - e.morale) * if quiet { 1.0 } else { 0.25 } * (0.4 + 0.6 * e.officers);
            }
            if !relax {
                rec += tun.m_leader * aura;
                if support {
                    rec += tun.m_support;
                }
                rec += 0.01 * fb + 0.004 * e.motivation;
            }
            // Face to face with the enemy, men do not get back the nerve they have lost: the general's
            // presence and a second line behind steady them (contagion is halved by the aura, the
            // leader's skill lifts their fighting), but confidence is restored by a respite, not
            // while the men who have just beaten them stand a few paces off. Sabin (JRS 90, 2000,
            // p. 15): lines broke from accumulated loss and fatigue over hours; du Picq: the
            // withdrawal that lasts brings terror. Without this a leader aura and a support (0.028/min
            // together) cancel the drain of being driven back bout after bout (0.03/min at s 0.3),
            // and a beaten wing stands at its morale cap for hours. 0 = off.
            // contact_rec_k >= 2: only for a body that is getting the worse of it (driven back in the
            // last few minutes); men who are winning the shove keep their heart
            // contact_rec_k >= 3: recovery still steadies the men against fear (a flank threat,
            // friends running, arrows they cannot answer -- what a leader's presence counters, du
            // Picq), but cannot undo the blows themselves: men being cut down and driven back face
            // to face (the loss and push terms) lose heart whatever their officers do
            let blow_only = tun.contact_rec_k >= 3.0 && at_close && !relax;
            // (win_rec_k) only a body being driven back loses the blows beyond its officers' help
            let blow_only = blow_only && (tun.win_rec_k <= 0.0 || self.t - e.beaten_t < 3.0 * tun.bout_lull_s);
            // (respite_k) the share of this tick in which the body exchanged no blows (no melee pair
            // struck it, or only the flurries' share of the time under safety_k), whoever stands a
            // few paces off; a body being pushed back is not resting
            let respite = if tun.respite_k > 0.0 && blow_only && e.push_tick <= 0.0 { (1.0 - e.blow_duty).clamp(0.0, 1.0) } else { 0.0 };
            // (respite_k 2) in it the blow terms close toward the target at the face-to-face relax rate
            let rk_resp = if respite > 0.0 && tun.respite_k >= 2.0 {
                let k = tun.rec_k0 * (0.4 + 0.6 * e.officers) * (0.5 + e.quality) * (1.0 + aura) * if support { 1.0 + tun.rec_support } else { 1.0 } * (1.0 + fb).max(0.5) * tun.rec_contact;
                (k, (e.morale0 + 0.08 * aura).min(1.0))
            } else {
                (0.0, 0.0)
            };
            let losing = tun.contact_rec_k < 2.0 || self.t - e.beaten_t < 3.0 * tun.bout_lull_s;
            if at_close && losing && tun.contact_rec_k > 0.0 && !blow_only && !relax {
                rec *= (1.0 - tun.contact_rec_k.min(1.0)).max(0.0);
            }
            // instantaneous shock from frightening casualties (artillery, impact, trampling)
            // being driven back: the front rank gives ground, the press from behind falters
            let push = tun.m_push * e.push_tick;
            let blow_weight = [wb[0] + wf[0] * flank_x, wb[1] + wf[1] * flank_x];
            drain += push;
            for b in 0..2 {
                drain_b[b] += blow_weight[b] * push;
            }
            // (screen_k) surprised by an enemy that was not seen coming (morale_cohesion.md 3)
            if e.surprise_left > 0.0 {
                e.surprise_left = (e.surprise_left - dt).max(0.0);
                for b in 0..2 {
                    drain_b[b] *= tun.surprise_mult;
                }
            }
            let _ = drain;
            let shock = (e.fear_tick / e.men.max(1.0)) * tun.m_shock * sens * harm_x;
            {
                // Attribute the increment once, including amplified suppression,
                // push and shock. The base shock remains in the shock column.
                let fl = if tun.flank_harm > 0.0 {
                    flank_x * ((harm_x * (loss + suppression) + push) * sens + shock / dtm)
                } else {
                    flank_term * sens
                };
                e.mdbg = [
                    harm_x * loss * sens,
                    harm_x * suppression * sens,
                    fl,
                    m_unans * unans_share * sens,
                    tun.m_contagion * contagion.min(1.0) * (1.0 - 0.7 * fort) * (1.0 - 0.5 * aura.min(1.0)) * sens,
                    army_term * sens,
                    (m_fat * e.fatigue + horse_fear) * sens,
                    shock / dtm + push * sens,
                    rec,
                ];
                // the drain-by-cause tables count the per-minute terms only in the ticks the body is
                // engaged (in hand contact, shot at, or taking casualties): standing idle, a fatigue
                // or fear term that recovery cancels is not a cause of what breaks it later (the march
                // fatigue of a body waiting for hours on the Hastings crest read as a third of the
                // English drain before routs). Direct hits (ground given, breach, news) come only in
                // a fight and are logged where they happen.
                if e.melee_any || e.incoming_tick > 0.0 || e.cas_tick > 0.0 {
                    for k in 0..9 {
                        e.mdrain_acc[k] += e.mdbg[k] * dtm;
                    }
                }
            }
            if crate::dbg_env("BSIM_DEBUG_MOR").map(|n| n == e.name).unwrap_or(false) && (std::env::var("BSIM_MOR_ALL").is_ok() || (self.t as i64) % 120 == 0) {
                eprintln!("mor t={:.0} m={:.4} mf={:.4} mr={:.4} coh={:.2} push={:.2} rk={:.4} tg={:.3} db={:.4}/{:.4} sens={:.2} fat={:.2}/{:.2} drain={:?}", self.t, e.morale, e.morale_front(), e.morale_rear(), e.cohesion, e.push_tick, rk, rtarget, drain_b[0], drain_b[1], sens, fat_b[0], fat_b[1], e.mdbg.map(|x| (x * 1000.0).round() / 1000.0));
            }
            let cap = (e.morale0 + 0.08 * aura + 0.05).min(1.0);
            let m_old = [e.morale_front(), e.morale_rear()];
            let mut m_b = [0.0f32; 2];
            for b in 0..2 {
                let m = m_old[b];
                let band_shock = blow_weight[b] * shock;
                let m_new = if relax {
                    // (fat_target) the band's own fatigue lowers where it settles (see Tuning)
                    let tg = if fat_in_target { rtarget - tun.m_fatigue / tun.rec_k0.max(1e-6) * sens * fat_b[b] } else { rtarget };
                    m + (rk * (tg - m) - drain_b[b] * sens) * dtm - band_shock
                } else if blow_only {
                    // (helpless_k) the press one can neither yield to nor answer is a blow, not a fear
                    // the leaders' recovery soaks up: the body is being crushed and struck
                    let blow = wb[b] * (loss + push) + wf[b] * m_unans * (unans_share - unans_fire).max(0.0);
                    let other = (drain_b[b] - blow).max(0.0);
                    let m_bo = m - (blow * sens + (other * sens - rec).max(0.0)) * dtm - band_shock;
                    if respite <= 0.0 {
                        m_bo
                    } else if tun.respite_k < 2.0 {
                        // (respite_k 1) in the respite the ordinary recovery offsets the blows too
                        let m_ord = m + (rec - drain_b[b] * sens) * dtm - band_shock;
                        (1.0 - respite) * m_bo + respite * m_ord
                    } else {
                        m_bo + respite * rk_resp.0 * (rk_resp.1 - m).max(0.0) * dtm
                    }
                } else {
                    m + (rec - drain_b[b] * sens) * dtm - band_shock
                };
                // leaders/supports can lift men a little above their baseline, never far
                // (mor_cap_fix) recovery may not lift a band above the cap, but drains always act
                m_b[b] = if m_new > cap && !relax {
                    if tun.mor_cap_fix > 0.0 { m_new.min(m.max(cap)) } else { m.max(cap.min(m_new)).min(m.max(cap)) }
                } else {
                    m_new
                }
                .clamp(0.0, 1.0);
            }
            let (nf, nr) = (e.front_men, e.rear_men);
            if !e.band || nr <= 0.0 || nf <= 0.0 || m_b[0] == m_b[1] {
                e.morale = m_b[0];
                e.mor_df = 0.0;
                e.mor_dr = 0.0;
            } else {
                e.morale = (nf * m_b[0] + nr * m_b[1]) / (nf + nr);
                e.mor_df = m_b[0] - e.morale;
                e.mor_dr = m_b[1] - e.morale;
            }
            // lateral cells: fear from a flank lands on the segments at that end, and morale spreads
            // between neighbouring segments (subunits.md phase 2; neutral unless seg_* tuned)
            if tun.seg_diffuse > 0.0 || e.seg_mor != [0.0; NSEG] {
                let ns = NSEG as f32;
                if tun.seg_diffuse > 0.0 {
                    let kd = (tun.seg_diffuse * (0.3 + 0.7 * e.cohesion) * e.drill.min(1.5) * dtm).min(0.45);
                    let old = e.seg_mor;
                    for k in 0..NSEG {
                        let (a, b) = (if k > 0 { old[k - 1] } else { old[k] }, if k + 1 < NSEG { old[k + 1] } else { old[k] });
                        e.seg_mor[k] = old[k] + kd * (0.5 * (a + b) - old[k]);
                    }
                }
                let mean = e.seg_mor.iter().sum::<f32>() / ns;
                for v in e.seg_mor.iter_mut() {
                    *v = (*v - mean).clamp(-1.0, 1.0);
                }
            }
            // cohesion
            let c0 = e.cohesion;
            e.cohesion = (e.cohesion - e.cas_tick / e.men.max(1.0) * 1.2).max(0.0);
            e.coh_acc[0] += c0 - e.cohesion;
            // (redress_fire_k) the sergeants and file-closers fill the vacancies and dress the ranks
            // and files under fire too, the men's instinct being to bunch (Spring, With Zeal and with
            // Bayonets Only, via warhistory.org 2021 [S]; the dressing commands, Asclepiodotus xii.11
            // [V], line_dressing.md): a halted body out of hand contact re-dresses at the same rate
            // whether or not it is being shot at -- only the press of a melee stops it
            let redress = quiet || (tun.redress_fire_k > 0.0 && !e.melee_any && e.contacts.is_empty() && !e.state.fleeing());
            if redress && e.vel.len() < 0.3 && e.form_left <= 0.0 {
                let regen = self.reg.formations[e.form].regen;
                // (ground_dress_k) files are re-dressed only as well as the ground under them lets:
                // standing on broken ground the order recovers to the ground's cap, not above it --
                // the same cap the march applies (movement.rs: 1 - disorder x rough_sens x 20 x
                // (1.3 - 0.5 drill)); a phalanx halted on a rocky crest is still not a phalanx
                // (Polybius 18.31.5-7: the phalanx needs level, open ground; 18.25.7 Nicanor's column
                // on the broken crest could not form)
                let top = if tun.ground_dress_k > 0.0 {
                    let f = &self.reg.formations[e.form];
                    let td = self.terrain.def_at(e.pos);
                    (1.0 - td.disorder * f.rough_sens * 20.0 * (1.3 - 0.5 * e.drill.min(1.3))).clamp(0.15, 1.0)
                } else {
                    1.0
                };
                if e.cohesion < top {
                    let c0 = e.cohesion;
                    e.cohesion = (e.cohesion + 0.06 * regen * (0.5 + e.drill * 0.5) * dtm).min(top);
                    e.coh_acc[10] += e.cohesion - c0;
                }
            }
            if e.cohesion >= 0.999 {
                e.coh_acc = [0.0; 11];
            }
            e.suppression *= (-dt / 30.0).dexp();
            // fatigue recovery
            // (recovery of strength is in physio.rs)
            let _ = quiet;
            if e.blown > 0.0 && e.vel.len() < crate::movement::HORSE_RECOVERY_MPS {
                e.blown = (e.blown - dt / tun.blown_recover_s * if e.vel.len() < 0.5 { 2.0 } else { 1.0 }).max(0.0);
            }
            // state transitions
            let th_rout = tun.th_rout + 0.1 * (0.5 - e.quality) - 0.03 * e.motivation;
            let st = e.state;
            if e.feigning {
                // feigned flight: looks like a rout but is under control
                if e.repulsed {
                    e.repulse_clear |= e.contacts.is_empty();
                    // (repulse_k) caught in hand contact on the way back: the recoil becomes a rout
                    if repulse_caught[i] {
                        e.feigning = false;
                        e.repulsed = false;
                        e.repulse_clear = false;
                        new_routs.push(i);
                    } else if no_room[i] && e.pos.dist(e.goal) < 20.0 {
                        // standing on a formed friend's ground: no room to re-form, so step on back
                        e.goal = e.pos + self.sides[e.side as usize].retreat * 30.0;
                    } else if !no_room[i] && (e.nearest_enemy.map(|x| x.1 >= tun.rally_clear_m).unwrap_or(true) || e.pos.dist(e.goal) < 20.0) {
                        // clear of the enemy: the officers re-form the ranks (the rally path)
                        let mut rng = crate::rng::Rng::stream(self.seed, i as u64 ^ 0xA12, self.tick);
                        e.feigning = false;
                        e.repulsed = false;
                        e.repulse_clear = false;
                        e.state = MState::Rallying;
                        e.rally_left = rng.range(120.0, 300.0);
                        e.morale = e.morale.max(tun.th_waver + 0.05);
                        e.cohesion = e.cohesion.max(0.3);
                        e.act = Act::Idle;
                        e.goal = e.pos;
                        e.mode = Mode::Rally;
                    }
                }
            } else if !st.fleeing() && st != MState::Rallying {
                // the body breaks when its fighting ranks do -- or when its rear has melted away and
                // the front, left without supports or replacements, wavers
                let mf = e.morale_front();
                let rear_gone = e.band && e.rear_fled > 0.0 && e.rear_men < 0.1 * (e.rear_men + e.rear_fled);
                // (rear_hold_k) the front cannot run while the ranks behind it stand: 'unless the rear
                // ranks themselves turned to flee, the rest of the formation could not escape'
                // (Goldsworthy, The Othismos, Myths and Heresies, War in History 4, 1997); du Picq:
                // flight begins in the rear ranks; Polybius 18.30.4: the files pressing from behind
                // 'render it impossible for the front ranks to face about'. Its front band below
                // the rout threshold, a body whose rear band holds (above it, not melted away) does
                // not break; it fights on at that heart until the rear goes (rear-first dissolution
                // below), so a deeper rear holds it longer.
                // (close-order foot with a real rear: at least as many men behind the fighting ranks as
                // in them; not horse, whose files do not press on one another -- Pharsalus s2, a
                // 4-man horse remnant kept from breaking)
                let front_pinned = tun.rear_hold_k > 0.0
                    && e.band
                    && e.kind == Kind::Infantry
                    && self.reg.formations[e.form].file_w < 2.0
                    && e.rear_men >= e.front_men.max(1.0)
                    && e.morale_rear() >= th_rout
                    && !rear_gone
                    && e.cohesion >= 0.1;
                // (last_stand_k) men resolved to die stand, however low their heart (Hdt. 7.225.3)
                if !stand && mf < th_rout && !front_pinned && e.cohesion >= 0.1 && !rear_gone && repulse_goal[i].is_some() {
                    // (repulse_k) the assault is beaten off: back under control to re-form
                    e.state = MState::Routing;
                    e.feigning = true;
                    e.repulsed = true;
                    e.repulse_clear = e.contacts.is_empty();
                    e.rout_t = self.t;
                    e.routs += 1;
                    e.charge = None;
                    e.mode = Mode::Withdraw;
                    e.act = Act::Moving;
                    e.clear_waypoints();
                    e.goal = repulse_goal[i].unwrap();
                    let name = e.name.clone();
                    let (s, c) = (e.side as i32, e.cmd as i32);
                    self.events.push(Event { t: self.t, kind: "repulsed".into(), side: s, cmd: c, el: i as i32, text: format!("{name} is beaten off and falls back to re-form") });
                } else if !stand && ((mf < th_rout && !front_pinned) || (e.cohesion < 0.1 && mf < tun.th_waver) || (rear_gone && mf < tun.th_waver)) {
                    e.state = MState::Routing;
                    e.rout_t = self.t;
                    e.routs += 1;
                    e.charge = None;
                    new_routs.push(i);
                } else {
                    // rear-first dissolution: men of a rear band whose morale is below the rout
                    // threshold slip away (du Picq: "demoralization and flight began in the rear
                    // ranks"; Caesar BG 2.25), faster the further below; the body loses depth
                    let mr = e.morale_rear();
                    if !stand && e.band && e.rear_men > 0.0 && mr < th_rout {
                        let frac = (tun.band_leave_k * (th_rout - mr) / th_rout.max(0.05) * dtm).min(1.0);
                        let leave = (e.rear_men * frac).min(e.men);
                        let files = e.men / e.ranks.max(1.0);
                        e.rear_men -= leave;
                        e.men -= leave;
                        e.absent += leave;
                        e.rear_fled += leave;
                        if files > 0.0 {
                            e.ranks = (e.ranks - leave / files).max(melee_r.min(e.ranks));
                            e.depth = e.ranks * rank_d;
                            if sq_gap {
                                e.depth += ((e.ranks / sub_fd.0).ceil() - 1.0).max(0.0) * sub_fd.1;
                            }
                        }
                    }
                    // a segment whose own morale is below the rout threshold sheds its files: the
                    // line comes apart from where the fear is, not all at once
                    if !stand && e.seg_mor != [0.0; NSEG] {
                        let per = e.men / NSEG as f32;
                        let mut left = 0.0;
                        for k in 0..NSEG {
                            let ms = (e.morale + e.seg_mor[k]).clamp(0.0, 1.0);
                            if ms < th_rout {
                                let frac = (tun.band_leave_k * (th_rout - ms) / th_rout.max(0.05) * dtm).min(1.0);
                                let leave = (per * frac).min(e.men - left);
                                e.seg_gone[k] += leave;
                                left += leave;
                            }
                        }
                        if left > 0.0 {
                            let f0 = (e.men - left) / e.men.max(1.0);
                            e.men -= left;
                            e.absent += left;
                            if e.band {
                                e.front_men *= f0;
                                e.rear_men *= f0;
                            }
                            // the files that went leave the line shorter
                            e.width = (e.width * f0).max(e.width.min(5.0));
                        }
                    }
                    let h = 0.03;
                    e.state = if e.morale < tun.th_waver - if st == MState::Wavering { -h } else { 0.0 } {
                        MState::Wavering
                    } else if e.morale < tun.th_shaken - if st == MState::Shaken { -h } else { 0.0 } {
                        MState::Shaken
                    } else {
                        MState::Steady
                    };
                    // (rally_k) rallied foot holding since they re-formed (no order since their
                    // rout) go back under the standing order once steady again
                    if tun.rally_k > 0.0 && e.state == MState::Steady && e.mode == Mode::Hold && e.routs > 0 && e.order_t < e.rout_t && !matches!(e.kind, Kind::Cavalry | Kind::Chariot) {
                        release.push(i);
                    }
                }
            } else if st == MState::Routing || st == MState::Broken {
                if e.men < tun.broken_strength * e.men0 || self.t - e.rout_t > tun.broken_after_min * 60.0 {
                    e.state = MState::Broken;
                }
                let enemy_near = e.nearest_enemy.map(|x| x.1 < tun.rally_clear_m).unwrap_or(false) || e.melee_any;
                // (refuge_safe_k) inside its own camp a body re-forms behind its defences while the
                // enemy is not on it (Xen. Hell. 6.4.14: they grounded arms at the camp)
                let enemy_near = enemy_near && !(tun.refuge_safe_k > 0.0 && in_refuge[i] && !e.melee_any);
                // with a refuge, fugitives rally only once there (Pharsalus: to the camp, BC 3.95;
                // Marathon: to the ships, Hdt 6.113); at an embarkation refuge they board and go
                let refuge = self.cmds[e.cmd].refuge.or(self.sides[e.side as usize].refuge);
                let away_from_refuge = refuge.map(|(p, r, _)| e.pos.dist(p) > r).unwrap_or(false);
                if let Some((p, r, true)) = refuge {
                    if e.pos.dist(p) <= r && !e.melee_any {
                        e.embark_s += dt;
                        if e.embark_s >= tun.embark_s {
                            e.left = true;
                            e.state = MState::Gone;
                            e.present = false;
                            continue;
                        }
                    }
                }
                // (chief_rally_k) a routing body the commander-in-chief has ridden into is stopped
                // where it runs: no minimum run and no clear ground needed, only no hand contact
                let stopped = chief_with[i] && st == MState::Routing && !e.melee_any && !e.feigning;
                if (stopped || (!enemy_near && self.t - e.rout_t > tun.rally_min_s)) && !away_from_refuge && !no_room[i] && e.act != Act::Rampage {
                    let mut mult = 1.0;
                    if aura > 0.0 {
                        mult *= 1.0 + 1.5 * aura;
                    }
                    if e.incoming_tick > 0.0 {
                        mult *= 0.3;
                    } else {
                        mult *= 2.0;
                    }
                    if support {
                        mult *= 1.3;
                    }
                    if e.state == MState::Broken {
                        // broken men re-form slowly around surviving officers once safe; a general helps
                        mult *= if aura > 0.3 { 0.3 } else { 0.08 };
                    }
                    mult *= 0.5 + e.quality;
                    if tun.army_news > 0.0 {
                        // (army_news) men rally to an army that still stands: in proportion to the
                        // share of it not lost or fleeing (the old rule: x0.2 once demoralization
                        // passed 1.0, which the army break's +0.8 triggered)
                        mult *= (1.0 - side_bad).max(0.0);
                    } else if demor > 1.0 {
                        mult *= 0.2;
                    }
                    let p = (tun.rally_base * mult * (0.3 + 0.7 * e.officers)).min(0.5) * dtm;
                    let mut rng = crate::rng::Rng::stream(self.seed, i as u64 ^ 0xA11, self.tick);
                    if rng.chance(p) {
                        if tun.elite_rally_k > 0.0 && e.elite_given > 0.0 {
                            let g = e.elite_given * tun.elite_rally_k.min(1.0);
                            e.elite_given = 0.0;
                            elite_back.push((e.side as usize, g, e.pos));
                        }
                        e.state = MState::Rallying;
                        e.rally_left = rng.range(120.0, 300.0);
                        e.morale = tun.th_waver + 0.05;
                        e.cohesion = e.cohesion.max(0.3);
                        e.act = Act::Idle;
                        e.goal = e.pos;
                        e.mode = Mode::Rally;
                        let name = e.name.clone();
                        let (s, c) = (e.side as i32, e.cmd as i32);
                        self.events.push(Event { t: self.t, kind: "rally".into(), side: s, cmd: c, el: i as i32, text: format!("{name} rallies") });
                    }
                }
            } else if st == MState::Rallying {
                e.rally_left -= dt;
                if tun.rally_k > 0.0 && e.morale_front() < th_rout {
                    // (rally_k) a rally that fails is flight again: back to the run it was in (the
                    // rout clock is not restarted; no fresh rout, the men were never re-formed)
                    e.state = if self.t - e.rout_t > tun.broken_after_min * 60.0 { MState::Broken } else { MState::Routing };
                } else if e.rally_left <= 0.0 {
                    // (rally_k) re-formed: its state is what its morale is
                    e.state = if tun.rally_k <= 0.0 {
                        MState::Shaken
                    } else if e.morale < tun.th_waver {
                        MState::Wavering
                    } else if e.morale < tun.th_shaken {
                        MState::Shaken
                    } else {
                        MState::Steady
                    };
                    e.mode = Mode::Hold;
                    rejoin.push(i);
                }
            }
        }
        for (sd, g, at) in elite_back {
            self.sides[sd].demoralization = (self.sides[sd].demoralization - g).max(0.0);
            self.demor_news(sd, at, -g);
        }
        // A blocked body may give up on the same tick it breaks. Its
        // event stream must end in surrender, and a collapse hit must
        // never be applied to prisoners.
        for &i in &new_routs {
            let e = &self.els[i];
            self.event("rout", e.side as i32, e.cmd as i32, i as i32, format!("{} routs!", e.name));
        }
        self.surrender_phase();
        // rallied bodies are led back by their officers under the command's standing order
        for i in rejoin {
            self.rejoin_order(i);
        }
        for i in release {
            self.release_rallied(i);
        }
        // Combat has already emitted a cause-specific event. A body that
        // turned before contact or wheeled away in a horse fight does not
        // take an additional hand-to-hand collapse blow for doing so.
        let combat = std::mem::take(&mut self.combat_routs);
        for (i, collapse) in combat.into_iter().map(|i| (i, false)).chain(new_routs.into_iter().map(|i| (i, true))) {
            if collapse && self.els[i].state != MState::Surrendered {
                self.collapse_hit(i);
            }
            let side = self.els[i].side;
            let pos = self.els[i].pos;
            let elite = self.reg.unit_types[self.els[i].ut].tags.iter().any(|t| t == "guard" || t == "elite") && !self.els[i].not_elite;
            let pre = self.sides.get(side as usize).map(|sd| sd.broken_t.is_none()).unwrap_or(true);
            for k in 0..9 {
                self.rout_drain[(side as usize).min(3)][k] += self.els[i].mdrain_acc[k] as f64;
                if pre {
                    self.rout_drain_pre[(side as usize).min(3)][k] += self.els[i].mdrain_acc[k] as f64;
                }
            }
            if let Some(n) = crate::dbg_env("BSIM_DEBUG_COHROUT") {
                let e = &self.els[i];
                if e.melee_s > 0.0 && e.name.starts_with(&n[..]) {
                    eprintln!("RT side {} pre {} {} melee_min {:.1} low_min {:.1} loss {:.3} coh {:.2} acc {:?}", side, pre, e.name.replace(' ', "_"), e.melee_s / 60.0, e.coh_low_s / 60.0, e.losses() / e.men0.max(1.0), e.cohesion, e.coh_acc.iter().map(|x| (x * 100.0).round() / 100.0).collect::<Vec<_>>());
                }
            }
            // (BSIM_DEBUG_ROUTLOSS) every rout: time, loss share, starting morale, melee minutes and
            // the morale drained while engaged by cause (loss supp flank unans contag army fat push+shock rec)
            if crate::dbg_env("BSIM_DEBUG_ROUTLOSS").is_some() {
                let e = &self.els[i];
                eprintln!("RL\t{:.0}\t{}\t{}\t{:?}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.1}\t{:?}", self.t, side, pre as u8, e.kind, e.name.replace(' ', "_"), e.losses() / e.men0.max(1.0), e.morale0, e.cohesion, e.melee_s / 60.0, e.mdrain_acc.map(|x| (x * 1000.0).round() / 1000.0));
            }
            if pre && self.els[i].melee_s > 0.0 {
                let mut a = self.els[i].coh_acc;
                // [9]: not attributed (the window starts at full order)
                a[9] = (1.0 - self.els[i].cohesion + a[10] - a[..9].iter().sum::<f32>()).max(0.0);
                for k in 0..11 {
                    self.rout_coh_pre[(side as usize).min(3)][k] += a[k] as f64;
                }
            }
            if self.els[i].melee_s > 0.0 {
                let lf = self.els[i].losses() / self.els[i].men0.max(1.0);
                self.rout_melee.push((side, self.els[i].melee_s / 60.0, lf, pre));
            }
            // contagion shock to visible friends
            let r = self.tun.m_contagion_r;
            // (army_news) the elite's flight is news to the whole army (below), not a double local shock
            let shock = self.tun.m_contagion_shock * if elite && self.tun.army_news <= 0.0 { 2.0 } else { 1.0 };
            let rmen = self.els[i].men;
            let rbox = self.obb_of(i);
            for j in 0..n {
                let d = if self.tun.contag_gap > 0.0 {
                    // (contag_gap) from the witness's body to the nearest part of the router's
                    let ej = &self.els[j];
                    if rbox.surely_clear_of(ej.pos, ej.width, ej.depth, r) { f32::MAX } else { rbox.gap(&self.obb_of(j)).max(0.0) }
                } else {
                    self.els[j].pos.dist(pos)
                };
                if j != i && self.els[j].side == side && self.els[j].fighting() && d < r {
                    let q = self.els[j].quality;
                    // the shock is the share of what this witness can see that has just broken
                    let hit = if self.tun.rout_shock_k > 0.0 {
                        // (rout_shock_k) the increment in the share seen broken, S fading over
                        // demor_decay_s: f(S) = min(4 S, 2) saturates once a quarter of what is
                        // seen has run, however many bodies it ran in (as reserve_shock)
                        let f = |x: f32| (4.0 * x).min(2.0);
                        let tau = self.tun.demor_decay_s.max(1.0);
                        let ej = &self.els[j];
                        let s0 = ej.rout_seen * (-(self.t - ej.rout_seen_t).max(0.0) / tau).dexp();
                        let s1 = s0 + rmen * (1.0 - d / r) / friend_seen[j].max(10.0);
                        let ej = &mut self.els[j];
                        ej.rout_seen = s1;
                        ej.rout_seen_t = self.t;
                        shock * (f(s1) - f(s0)) * (1.3 - 0.6 * q)
                    } else {
                        let scale = (4.0 * rmen * (1.0 - d / r) / friend_seen[j].max(10.0)).min(2.0);
                        shock * scale * (1.3 - 0.6 * q)
                    };
                    self.els[j].morale -= hit;
                    // logged with the contagion drain (column 4) so the drain tables show it
                    self.els[j].mdrain_acc[4] += hit;
                    // what the rear ranks see running hits them harder than the front, busy fighting
                    let (wf, wr, _, _) = self.band_weights(&self.els[j]);
                    if wf != 1.0 || wr != 1.0 {
                        self.els[j].mor_df -= hit * (wf - 1.0);
                        self.els[j].mor_dr -= hit * (wr - 1.0);
                    }
                }
            }
            if elite && self.tun.army_news > 0.0 {
                // (army_news) "La Garde recule!": a one-time shock by the share of the army's men in
                // elite bodies that have broken (each body once, however the corps is divided)
                // elite bodies that have broken (each body once, however the corps is divided). Same
                // form and unit as the contagion shock, with the army in place of what a man sees:
                // m_contagion_shock x min(4 x share, 2) (morale_cohesion.md 5: 0.05-0.10 one-time;
                // panic saturates once a quarter of what is seen runs), the increment in the share
                // delivered when it happens.
                if !self.els[i].routed_once {
                    let sd = &mut self.sides[side as usize];
                    let f = |x: f32| (4.0 * x).min(2.0);
                    let s0 = sd.elite_out_share;
                    sd.elite_out_share += self.els[i].men0 / sd.men0.max(1.0);
                    let add = self.tun.m_contagion_shock * (f(sd.elite_out_share) - f(s0));
                    sd.demoralization += add;
                    let r = self.era_sight_r();
                    self.news_shock(side as usize, pos, r, add, 0.0, None, false);
                }
            } else if elite {
                // "La Garde recule!" — the army's confidence rested on its elite
                let frac = self.els[i].men0 / self.sides[side as usize].men0.max(1.0);
                let cap = self.tun.elite_demor_cap;
                if cap > 0.0 && (self.tun.elite_cap_mode < 1.0 || matches!(self.els[i].kind, Kind::Cavalry | Kind::Chariot)) {
                    // (elite_demor_cap) once per body, and a ceiling for the side's whole elite
                    if !self.els[i].routed_once {
                        let sd = &mut self.sides[side as usize];
                        let add = (frac * 8.0).min(0.3).min((cap - sd.elite_demor).max(0.0));
                        sd.elite_demor += add;
                        sd.demoralization += add;
                        // (break_news_k) the army hears of it by sight or by word
                        self.demor_news(side as usize, pos, add);
                    }
                } else if self.tun.elite_rally_k > 0.0 {
                    // (elite_rally_k) counted while the body is out; withdrawn when it rallies
                    if self.els[i].elite_given <= 0.0 {
                        let add = (frac * 8.0).min(0.3);
                        self.els[i].elite_given = add;
                        self.sides[side as usize].demoralization += add;
                        self.demor_news(side as usize, pos, add);
                    }
                } else {
                    self.sides[side as usize].demoralization += (frac * 8.0).min(0.3);
                    self.demor_news(side as usize, pos, (frac * 8.0).min(0.3));
                }
            }
            self.els[i].routed_once = true;
        }
    }

    /// (army_news) One-time news of a disaster (the chief lost, the elite broken) to the bodies of
    /// `side`: full within `r` of where it happened (the distance at which men see their general,
    /// the leader-aura radius) and falling as r/d beyond (collapse_triggers.md:46: "a morale shock
    /// to units near and within sight of the leader, weighted by proximity"). `only` restricts it
    /// to these elements (a subordinate leader's own command). Sensitivity (1.3 - 0.6 q) as for
    /// every other shock.
    pub fn news_shock(&mut self, side: usize, at: V2, r: f32, mor: f32, coh: f32, only: Option<&[usize]>, by_sight: bool) {
        if mor <= 0.0 && coh <= 0.0 {
            return;
        }
        let all: Vec<usize>;
        let list: &[usize] = match only {
            Some(l) => l,
            None => {
                all = (0..self.els.len()).filter(|&j| self.els[j].side as usize == side).collect();
                &all
            }
        };
        let vis = self.tun.news_vis > 0.0 || by_sight;
        let courier = self.era_courier(side as u8).max(0.5);
        for &j in list {
            if !self.els[j].fighting() {
                continue;
            }
            let d = self.els[j].pos.dist(at);
            if vis {
                // (news_vis) seen: full within the sight radius cut by fog or darkness, r/d beyond;
                // not seen (a crest, a wood, fog between): it comes by word, d / courier s later
                let (w, seen) = self.sight_weight(j, at, r);
                let q = self.els[j].quality;
                let (hm, hc) = (mor * w * (1.3 - 0.6 * q), coh * w);
                if seen {
                    let e = &mut self.els[j];
                    e.morale -= hm;
                    // logged with the army drain (column 5) so the drain tables show it
                    e.mdrain_acc[5] += hm;
                    e.cohesion = (e.cohesion - hc).max(0.0);
                    e.coh_acc[5] += hc;
                } else {
                    self.news_q.push((self.t + d / courier, j as u32, hm, hc, 0.0));
                }
                continue;
            }
            let e = &mut self.els[j];
            let w = if d <= r { 1.0 } else { r / d };
            e.morale -= mor * w * (1.3 - 0.6 * e.quality);
            e.mdrain_acc[5] += mor * w * (1.3 - 0.6 * e.quality);
            e.cohesion = (e.cohesion - coh * w).max(0.0);
            e.coh_acc[5] += coh * w;
        }
    }

    /// (break_news_k) News that the army's demoralization has risen (or, negative, fallen) by `add`
    /// at `at` (an elite body broken, the chief fallen or shown alive): a body of `side` hears it
    /// by sight, at once, weighted as news_shock (full within the era's sight radius cut by fog or
    /// darkness, r/d beyond), or else by word, d / courier s later, at the same weight. Each body's
    /// heard level fades with demor_decay_s (Element::heard_demor). Tuning::break_news_k.
    pub fn demor_news(&mut self, side: usize, at: V2, add: f32) {
        if add == 0.0 || self.tun.break_news_k <= 0.0 || self.tun.army_news > 0.0 {
            return;
        }
        let r = self.era_sight_r();
        let courier = self.era_courier(side as u8).max(0.5);
        let tau = self.tun.demor_decay_s;
        for j in 0..self.els.len() {
            if self.els[j].side as usize != side || !self.els[j].active() {
                continue;
            }
            let (w, seen) = self.sight_weight(j, at, r);
            if seen {
                let t = self.t;
                self.els[j].hear_demor(t, tau, add * w);
            } else {
                let d = self.els[j].pos.dist(at);
                self.news_q.push((self.t + d / courier, j as u32, 0.0, 0.0, add * w));
            }
        }
    }

    /// (news_vis / reserve_shock) How much of an event at `at` body j takes in, and whether it sees
    /// it: the weight is 1 within r_eff = min(r, visibility range at j) -- the distance at which men
    /// make out what happens (the leader-aura radius), shortened by fog and darkness (env.vis_range,
    /// as perception) -- and r_eff/d beyond. Seen = within the visibility range with a terrain line
    /// of sight (terrain.los >= 0.15 from the eye height of j's men, the perception test), or
    /// within 60 m (perception: bodies close by are always seen).
    pub fn sight_weight(&self, j: usize, at: V2, r: f32) -> (f32, bool) {
        let e = &self.els[j];
        let d = e.pos.dist(at);
        let vr = self.env.vis_range(self.terrain.elev_at(e.pos));
        let r_eff = r.min(vr).max(1.0);
        let w = if d <= r_eff { 1.0 } else { r_eff / d };
        let eye = self.reg.unit_types[e.ut].eye;
        let seen = d < 60.0 || (d <= vr && self.terrain.los_k(e.pos, eye, at, eye, self.tun.los_own_k > 0.0) >= 0.15);
        (w, seen)
    }

    /// (reserve_shock) Body `i` has just come to blows for the first time. If its command first
    /// came to blows more than a bout (bout_lull_s) after a body it strikes had begun fighting --
    /// the opening clash of two lines is one event, whose elements meet within seconds of each
    /// other, and a late element of a line already fighting is that line -- `i` is a fresh force
    /// thrown in against an engaged line (Caesar BC 3.94, the third line; collapse_triggers.md implication 6): a
    /// one-time shock to the enemy bodies it strikes and to those that see it. Form and unit of
    /// the contagion shock (morale_cohesion.md 5): m_contagion_shock x min(4 S, 2), S = the fresh
    /// men a witness has seen thrown in over the men of its own side around it (the contagion
    /// survey's measure: own side within m_contagion_r, distance-weighted). Each witness keeps its
    /// S and takes only the increment, so a reserve counts the same however it is divided into
    /// elements; S fades with demor_decay_s (the new force becomes the line it fights). Fresh men
    /// are weighted by the witness's sight (sight_weight: full within the sight radius cut by
    /// fog, r/d beyond, unseen = nothing); a body struck takes x flank_mult on its flank,
    /// x rear_mult in its rear (the weight a blow from there carries in melee). x (1.3 - 0.6 q).
    pub fn reserve_shock(&mut self, i: usize) {
        let (side, p, men) = (self.els[i].side, self.els[i].pos, self.els[i].men);
        if self.els[i].state.fleeing() || men <= 0.0 {
            return;
        }
        // when this body's command first came to blows: a late element of a line that is already
        // fighting is part of that line, not a fresh force
        let cmd = self.els[i].cmd;
        let t_cmd = self.cmds[cmd].all_elements.iter().map(|&k| self.els[k].first_melee_t).filter(|&t| t >= 0.0).fold(self.t, f32::min);
        let fought = self.tun.bout_lull_s;
        let struck: Vec<(usize, u8)> = self.els[i]
            .contacts
            .iter()
            .map(|c| c.0 as usize)
            .filter(|&j| {
                let o = &self.els[j];
                o.side != side && o.fighting() && o.first_melee_t >= 0.0 && t_cmd - o.first_melee_t > fought
            })
            .map(|j| (j, self.els[j].contacts.iter().find(|c| c.0 as usize == i).map(|c| c.1).unwrap_or(0)))
            .collect();
        if struck.is_empty() {
            return;
        }
        let enemy_side = self.els[struck[0].0].side;
        let r = self.tun.m_contagion_r;
        let sight = self.era_sight_r();
        let tau = self.tun.demor_decay_s.max(1.0);
        let f = |x: f32| (4.0 * x).min(2.0);
        let n = self.els.len();
        let mut hits: Vec<(usize, f32, f32)> = vec![];
        for j in 0..n {
            let o = &self.els[j];
            if o.side != enemy_side || !o.fighting() {
                continue;
            }
            let (w, a) = if let Some(&(_, a)) = struck.iter().find(|s| s.0 == j) {
                (1.0, a)
            } else {
                let (w, seen) = self.sight_weight(j, p, sight);
                if !seen {
                    continue;
                }
                // a witness sees it strike someone else: no flank of its own is turned
                (w, 0)
            };
            let asp = match a {
                1 => self.tun.flank_mult,
                2 => self.tun.rear_mult,
                _ => 1.0,
            };
            // own men around the witness (itself included), as the contagion survey
            let mut own = o.men.max(10.0);
            for (k, q) in self.els.iter().enumerate() {
                if k == j || q.side != enemy_side || !q.active() {
                    continue;
                }
                let d = q.pos.dist(o.pos);
                if d < r {
                    own += q.men * (1.0 - d / r);
                }
            }
            let s0 = o.fresh_seen * (-(self.t - o.fresh_t).max(0.0) / tau).dexp();
            let s1 = s0 + men * w;
            let hit = self.tun.m_contagion_shock * (f(s1 / own) - f(s0 / own)) * asp * (1.3 - 0.6 * o.quality);
            hits.push((j, s1, hit));
        }
        if crate::dbg_env("BSIM_DEBUG_RESERVE").is_some() {
            let tot: f32 = hits.iter().map(|h| h.2).sum();
            let mx = hits.iter().map(|h| h.2).fold(0.0, f32::max);
            eprintln!("reserve t={:.0} {} men={:.0} struck={} witnesses={} max_hit={:.3} sum_hit={:.2}", self.t, self.els[i].name, men, struck.len(), hits.len(), mx, tot);
        }
        let t = self.t;
        for (j, s1, hit) in hits {
            let e = &mut self.els[j];
            e.fresh_seen = s1;
            e.fresh_t = t;
            e.morale -= hit;
            // logged with the contagion drain (column 4), whose shock form it takes
            e.mdrain_acc[4] += hit;
            let (wf, wr, _, _) = self.band_weights(&self.els[j]);
            if wf != 1.0 || wr != 1.0 {
                self.els[j].mor_df -= hit * (wf - 1.0);
                self.els[j].mor_dr -= hit * (wr - 1.0);
            }
        }
    }

    /// A retreat bearing is relative to the troops receiving the order. If all
    /// are routing, they can still rally and resume it. Using the map origin
    /// would send them diagonally across the field after that rally.
    fn retreat_order(&self, c: usize, immediate: bool) -> Option<crate::scenario::OrderSpec> {
        use crate::scenario::{OrderSpec, Target};
        let cmd = &self.cmds[c];
        let side = &self.sides[cmd.side as usize];
        let mut order = OrderSpec { kind: OrderKind::Withdraw, immediate, ..Default::default() };
        // A safe camp remains an absolute destination (Caesar BC 3.94–95).
        if let Some((camp, _, false)) = cmd.refuge.or(side.refuge).filter(|_| self.tun.refuge_safe_k > 0.0) {
            order.target = Some(Target::Pos([camp.x, camp.y]));
        } else {
            let offset = side.retreat * 3000.0;
            // Only a wholly absent wing needs an exit point as its origin.
            // A pursuer awaiting re-entry must not shift a present line.
            let origin = self.station_centroid(c).or_else(|| {
                let (mut sum, mut men) = (V2::ZERO, 0.0);
                for &i in &cmd.all_elements {
                    let e = &self.els[i];
                    if e.pursuing_off_field() && e.men > 0.0 {
                        sum += e.pos * e.men;
                        men += e.men;
                    }
                }
                (men > 0.0).then(|| sum * (1.0 / men))
            })?;
            let p = origin + offset;
            order.target = Some(Target::Pos([p.x, p.y]));
            order.retreat_offset = Some([offset.x, offset.y]);
        }
        Some(order)
    }

    /// (break_word_k) Side `s`'s army has just broken: its standing +0.8 demoralization is added; the
    /// one-time shock reaches the bodies that see the fugitives' centre now and the rest when the
    /// chief's word reaches their depth-1 command, which then gets the general retreat as an order
    /// (its leader's processing time follows, as for any order). Tuning::break_word_k.
    /// With `news` (break_news_k) the shock is that news' size (m_contagion_shock x min(4 S, 2),
    /// weighted by sight as news_shock for the bodies that see it, whole for those the word
    /// reaches) and it goes into each body's heard level when it arrives, not +0.8 to the side.
    fn break_by_word(&mut self, s: usize, news: Option<f32>) {
        use crate::world::Message;
        if news.is_none() {
            self.sides[s].demoralization += 0.8;
        }
        let (mut sw, mut sp) = (0.0f32, V2::ZERO);
        for e in self.els.iter().filter(|e| e.side as usize == s && e.active() && e.state.fleeing()) {
            sw += e.men;
            sp = sp + e.pos * e.men;
        }
        let root = self.sides[s].root_cmd;
        let chief = root.map(|c| self.leader_pos(c));
        let at = if sw > 0.0 { sp * (1.0 / sw) } else { chief.unwrap_or(V2::ZERO) };
        let courier = self.era_courier(s as u8).max(0.5);
        let skill = root.and_then(|c| self.lead(c).map(|l| l.spec.skill)).unwrap_or(0.5);
        let staff = self.base_processing_min(0) * 0.5 * (1.5 - skill) * 60.0;
        // when the word reaches each command: that of its depth-1 ancestor (the root's own bodies: now)
        let mut heard = vec![self.t; self.cmds.len()];
        for c in 0..self.cmds.len() {
            if self.cmds[c].side as usize != s || self.cmds[c].depth != 1 {
                continue;
            }
            let eta = match chief {
                Some(p) => {
                    let d = p.dist(self.leader_pos(c));
                    self.t + staff + if d < 250.0 { d / 30.0 } else { d / courier }
                }
                None => self.t,
            };
            heard[c] = eta;
            if crate::dbg_env("BSIM_DEBUG_ARMY").is_some() {
                eprintln!("break_word t={:.0} side={} cmd={} chief={:?} leader={:?} eta={:.0}", self.t, s, self.cmds[c].id, chief, self.leader_pos(c), eta);
            }
            let Some(spec) = self.retreat_order(c, false) else { continue };
            self.cmds[c].inbox.push(Message { order: spec, objective_origin: None, eta, lost: false, misread: false, note: "the army is beaten: general retreat (the chief's word)".into() });
        }
        for c in 0..self.cmds.len() {
            if self.cmds[c].side as usize == s && self.cmds[c].depth > 1 {
                let mut k = c;
                while self.cmds[k].depth > 1 {
                    match self.cmds[k].parent {
                        Some(p) => k = p,
                        None => break,
                    }
                }
                heard[c] = heard[k];
            }
        }
        let r = self.era_sight_r();
        for j in 0..self.els.len() {
            if self.els[j].side as usize != s || !self.els[j].fighting() {
                continue;
            }
            let (w, seen) = self.sight_weight(j, at, r);
            let ht = if seen { self.t } else { heard[self.els[j].cmd] };
            // (break_news_k) the break's news: weighted by sight when seen, whole by the chief's word
            let (hm, hd) = match news {
                Some(add) => {
                    let w = if seen { w } else { 1.0 };
                    (add * w * (1.3 - 0.6 * self.els[j].quality), add * w)
                }
                None => (0.15 * (1.3 - 0.6 * self.els[j].quality), 0.0),
            };
            self.els[j].brk_heard_t = ht;
            if ht <= self.t {
                let (t, tau) = (self.t, self.tun.demor_decay_s);
                let e = &mut self.els[j];
                e.morale -= hm;
                e.mdrain_acc[5] += hm;
                if hd > 0.0 {
                    e.hear_demor(t, tau, hd);
                }
            } else {
                self.news_q.push((ht, j as u32, hm, 0.0, hd));
            }
        }
        // the chief's own order lapses (its re-aim must not re-issue an attack down the tree over the
        // retreat on its way); a root with no sub-commands has its bodies with the chief: at once
        for c in 0..self.cmds.len() {
            if self.cmds[c].side as usize == s && self.cmds[c].depth == 0 && !self.cmds[c].children.is_empty() {
                self.cmds[c].order = None;
            }
            if self.cmds[c].side as usize == s && self.cmds[c].depth == 0 && self.cmds[c].children.is_empty() {
                let Some(spec) = self.retreat_order(c, true) else { continue };
                self.set_order(c, spec, true);
            }
        }
    }

    /// (news_vis) deliver news that has reached the bodies it was carried to.
    fn deliver_news(&mut self) {
        if self.news_q.is_empty() {
            return;
        }
        let t = self.t;
        let mut k = 0;
        while k < self.news_q.len() {
            if self.news_q[k].0 <= t {
                let (_, j, hm, hc, hd) = self.news_q.swap_remove(k);
                let tau = self.tun.demor_decay_s;
                let e = &mut self.els[j as usize];
                if hd != 0.0 && e.active() {
                    e.hear_demor(t, tau, hd);
                }
                if e.fighting() {
                    e.morale -= hm;
                    e.mdrain_acc[5] += hm;
                    e.cohesion = (e.cohesion - hc).max(0.0);
                    e.coh_acc[5] += hc;
                }
            } else {
                k += 1;
            }
        }
    }

    /// The default leader-aura radius of this era (leader_aura): how far men see their general.
    pub fn era_sight_r(&self) -> f32 {
        match self.era {
            crate::scenario::Era::Ancient | crate::scenario::Era::Medieval => 300.0,
            _ => 450.0,
        }
    }

    /// Army-level break: fraction lost/routing over threshold, or commander gone + heavy losses.
    pub fn army_phase(&mut self) {
        if self.tick % ((30.0 / self.dt).max(1.0) as u64) != 0 {
            return;
        }
        // (last_line_k) each side's fresh reserve strength: bodies not yet used up and at hand,
        // value-weighted as the army rule's count (Tuning::last_line_k)
        let fresh: Vec<f32> = if self.tun.last_line_k > 0.0 {
            let mut f = vec![0.0f32; self.sides.len()];
            for e in &self.els {
                // formed (steady or shaken: fresh is the men not used up, not the news they heard),
                // close-order foot or horse (skirmishers screen, they hold no line), not threatened
                // in flank or rear (the army rule's reserve test: the packed maniples at Cannae,
                // Polybius 3.116, were no reserve; at Zama the horse's return on the veterans' rear,
                // 15.14.7-8, ends their hold)
                let formed = matches!(e.state, MState::Steady | MState::Shaken);
                let line = matches!(e.kind, Kind::Infantry | Kind::Cavalry) && !self.reg.unit_types[e.ut].skirmisher && e.threat_flank == 0;
                // a reserve, not a body in the fight (Clausewitz IV.9: the fresh reserves, not the
                // 'burnt-out battalions'), and at hand: an enemy within its walk over the break's
                // 180 s persistence plus a 50 m charge. A body looking on from out of reach holds
                // nothing (Cynoscephalae: the head of Nicanor's column, 'formed and looking on',
                // Livy 33.9.4, Polybius 18.25.3, did not keep Philip's beaten army in the field, 18.26)
                let reach = e.contacts.is_empty() && !matches!(e.act, Act::Melee | Act::Lull) && {
                    let r = self.reg.unit_types[e.ut].walk * 180.0 + 50.0;
                    e.nearest_enemy.map_or(false, |(_, d)| d <= r)
                };
                if (e.side as usize) < f.len() && e.fighting() && formed && line && reach && e.men0 > 0.0
                    && (e.men0 - e.men) / e.men0 < self.tun.last_line_fresh
                {
                    f[e.side as usize] += e.men * e.quality.clamp(0.05, 1.0).dpowf(1.5);
                    if crate::dbg_env("BSIM_DEBUG_ARMY") == Some("fresh") && (self.t as i64) % 600 == 0 {
                        eprintln!("fresh t={:.0} side={} cmd={} {} men={:.0} v={:.0}", self.t, e.side, self.cmds[e.cmd].id, e.name, e.men, e.men * e.quality.clamp(0.05, 1.0).dpowf(1.5));
                    }
                }
            }
            f
        } else {
            vec![]
        };
        for s in 0..self.sides.len() {
            // (break_news_k) the side's kept level (display; each body reads what it heard) fades
            if self.tun.army_news <= 0.0 && self.tun.break_news_k > 0.0 {
                self.sides[s].demoralization *= (-30.0 / self.tun.demor_decay_s.max(1.0)).dexp();
            }
            // (chief_rumour_k) he shows himself: alive, with a body of his army out of hand contact
            if self.sides[s].chief_rumour {
                let c = self.sides[s].root_cmd.and_then(|r| self.chief_of(r));
                match c.and_then(|c| self.lead(c).map(|l| (c, l.alive && !l.fled, l.pos, l.spec.name.clone()))) {
                    Some((c, true, lp, name)) => {
                        if let Some(b) = self.leader_with(lp, s as u8) {
                            let e = &self.els[b];
                            if !e.melee_any && e.contacts.is_empty() {
                                self.sides[s].chief_rumour = false;
                                self.event("chief_shown", s as i32, c as i32, b as i32, format!("{name} shows himself alive"));
                                // the news that he lives undoes the news that he fell, for the men still in the
                                // ranks ('they recovered their courage', WP II.17): the same sizes as
                                // leader_lost_shock's for the chief's fall (0.3), reversed; he is in command again
                                if self.tun.army_news <= 0.0 {
                                    let els = self.cmds[c].all_elements.clone();
                                    for k in els {
                                        let e = &mut self.els[k];
                                        if e.fighting() && !e.state.fleeing() {
                                            e.morale = (e.morale + 0.3 * (1.3 - 0.6 * e.quality)).min(1.0);
                                            e.cohesion = (e.cohesion + 0.3 * 0.4).min(1.0);
                                        }
                                    }
                                    self.sides[s].demoralization = (self.sides[s].demoralization - 0.3 * 1.5).max(0.0);
                                    // (break_news_k) the news that he lives goes out as the news that he fell
                                    self.demor_news(s, lp, -0.3 * 1.5);
                                }
                                self.cmds[c].leaderless_until = self.t;
                            }
                        }
                    }
                    _ => self.sides[s].chief_rumour = false,
                }
            }
            if self.sides[s].broken {
                continue;
            }
            // (victor_holds) an army breaks in the face of an enemy that still stands; once every
            // enemy army has broken and is in retreat, the field is held and no general retreat follows
            if self.tun.victor_holds > 0.0 && (0..self.sides.len()).all(|o| o == s || self.sides[o].broken) {
                continue;
            }
            // Weight each body by its military value: an army is beaten when its fighting core is,
            // not when expendable levies or skirmishers run (Morgan *planned* for his militia to go).
            let mut men0 = 0.0;
            let mut bad = 0.0;
            let count_k = self.tun.army_count_k > 0.0;
            // (army_count_k) who is in the count: horse that followed fugitives off the map is still
            // the army's until it returns. Fugitives who boarded at an embarkation refuge are lost
            // to it (Marathon: Hdt 6.113-115); only bodies that left the field by order are not counted
            let skip = |e: &Element| -> bool {
                if count_k {
                    (!e.present && !e.state.out() && !e.pursuing_off_field()) || (e.left && e.embark_s <= 0.0)
                } else {
                    (!e.present && !e.state.out()) || e.left
                }
            };
            for e in &self.els {
                if e.side as usize != s || skip(e) {
                    continue;
                }
                let value = e.quality.clamp(0.05, 1.0).dpowf(1.5);
                men0 += e.men0 * value;
                // men who slipped away from the rear ranks are fugitives to the army, not stragglers
                let mut b = e.losses() + e.rear_fled.min(e.absent);
                if e.state == MState::Broken {
                    b += e.men;
                } else if e.state == MState::Routing && !e.feigning {
                    b += e.men * 0.5;
                }
                // (army_count_k) a body gone from the field (fled off the map, embarked, surrendered)
                // is lost to the army whole, its absent men included
                if count_k && e.state.out() {
                    b = e.men0;
                }
                bad += b * value;
            }
            if men0 <= 0.0 {
                continue;
            }
            let mut frac = bad / men0;
            self.sides[s].bad_frac = frac;
            if std::env::var("BSIM_ARMYLOG").is_ok() {
                // bodies left out of the count: off the map but not out (pursuers chasing off-map), left the field by order
                let (mut off0, mut offb, mut left0, mut gone_abs) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for e in &self.els {
                    if e.side as usize != s { continue; }
                    let value = e.quality.clamp(0.05, 1.0).dpowf(1.5);
                    if !e.present && !e.state.out() && e.off_until > 0.0 { off0 += e.men0 * value; offb += e.losses() * value; }
                    if e.left { left0 += e.men0 * value; }
                    if e.state.out() && !e.left { gone_abs += (e.absent - e.rear_fled.min(e.absent)).max(0.0) * value; }
                }
                let alt = (bad + offb + gone_abs) / (men0 + off0);
                eprintln!("ARMY t={:.0} side={} frac={:.4} alt={:.4} men0v={:.0} off_map_v={:.0} left_v={:.0} gone_absent_uncounted_v={:.0} demor={:.3} press={:.0}", self.t, s, frac, alt, men0, off0, left0, gone_abs, self.sides[s].demoralization, self.sides[s].break_pressure_s);
            }
            // (army_rule) the committed line: bodies engaged (melee, shot at, hit) within the window,
            // or already lost or fleeing; the rest that stand formed and unshaken are the intact
            // reserve. Same value weighting and lost-or-fleeing count as above.
            let mut rule_theta = 0.0f32;
            let mut rule_c0 = 0.0f32;
            // (chief_wing_k) A chief may personally direct troops with officers of their own.
            // Absent a sourced division, infer his command and its leaderless branches as before.
            let mut inferred;
            let mut own_cmd: &[bool] = &[];
            let (mut own_c0, mut own_cb) = (0.0f32, 0.0f32);
            if self.tun.chief_wing_k > 0.0 && self.tun.army_rule > 0.0 {
                if let Some(c) = self.sides[s].root_cmd.and_then(|c| self.chief_of(c)) {
                    if let Some(members) = self.sides[s].chief_division.as_deref().filter(|_| self.sides[s].chief == Some(c)) {
                        own_cmd = members;
                    } else {
                        inferred = vec![false; self.cmds.len()];
                        let mut q = vec![c];
                        while let Some(k) = q.pop() {
                            inferred[k] = true;
                            q.extend(self.cmds[k].children.iter().copied().filter(|&ch| self.cmds[ch].leader.is_none()));
                        }
                        own_cmd = &inferred;
                    }
                }
            }
            if self.tun.army_rule > 0.0 {
                let (mut c0, mut cb, mut cfat, mut res) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                // (reserve_cmd_k) commands with a body already in the fight: their idle bodies are its
                // second echelon, not a reserve held back
                let mut cmd_in: Vec<bool> = vec![false; self.cmds.len()];
                if self.tun.reserve_cmd_k > 0.0 || self.tun.army_commit_k > 0.0 {
                    for e in &self.els {
                        if e.side as usize == s && (e.state.fleeing() || e.state.out() || self.t - e.engaged_t < self.tun.army_window_s) {
                            cmd_in[e.cmd] = true;
                        }
                    }
                }
                // BSIM_DEBUG_ARMY=cmd: the committed strength and lost-or-fleeing share per command
                let mut dbg_cmd: Option<Vec<(f32, f32)>> =
                    if crate::dbg_env("BSIM_DEBUG_ARMY") == Some("cmd") && (self.t as i64) % 600 == 0 { Some(vec![(0.0, 0.0); self.cmds.len()]) } else { None };
                for e in &self.els {
                    if e.side as usize != s || skip(e) {
                        continue;
                    }
                    // (reserve_will_k) a body's worth to the army is also its men's will to fight
                    // (unwilling_k's w; Xen. Hell. 6.4.15): 1 the reserve only, 2 also the committed line
                    let will = if self.tun.reserve_will_k > 0.0 && !(self.tun.driven_k > 0.0 && self.cmds[e.cmd].doctrine.driven == Some(true)) {
                        (1.0 + self.tun.unwilling_k * e.motivation.min(0.0)).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let value = e.quality.clamp(0.05, 1.0).dpowf(1.5) * if self.tun.reserve_will_k >= 2.0 { will } else { 1.0 };
                    let out = e.state.fleeing() || e.state.out() || e.men <= 0.0;
                    // (army_commit_k) the bodies of a command already in the fight are part of its line
                    // (its supports and second echelon, "troops already used", Clausewitz IV.4), counted
                    // in the committed strength with their own losses, even before they touch the enemy
                    let committed = out || self.t - e.engaged_t < self.tun.army_window_s || (self.tun.army_commit_k > 0.0 && cmd_in[e.cmd]);
                    if committed {
                        let b = if self.tun.army_rule >= 2.0 {
                            // (army_rule 2) units broken, as morale_cohesion.md 8 counts them: a body
                            // routing, broken or gone counts whole (its starting strength); one still
                            // standing counts only the men who slipped away from its ranks
                            if out && !e.feigning { e.men0 } else { e.rear_fled.min(e.absent) }
                        } else {
                            let mut b = e.losses() + e.rear_fled.min(e.absent);
                            if e.state == MState::Broken {
                                b += e.men;
                            } else if e.state == MState::Routing && !e.feigning {
                                // (army_rout_k) the rule counts the men lost or fleeing: a routing
                                // body's men are all fleeing (0 = half of them, the old count)
                                b += e.men * if self.tun.army_rout_k > 0.0 { 1.0 } else { 0.5 };
                            }
                            if count_k && e.state.out() {
                                b = e.men0;
                            }
                            b
                        };
                        c0 += e.men0 * value;
                        cb += b.min(e.men0) * value;
                        if own_cmd.get(e.cmd).copied().unwrap_or(false) {
                            own_c0 += e.men0 * value;
                            own_cb += b.min(e.men0) * value;
                        }
                        if dbg_cmd.is_some() {
                            let k = e.cmd;
                            let r = dbg_cmd.as_mut().unwrap();
                            r[k].0 += e.men0 * value;
                            r[k].1 += b.min(e.men0) * value;
                        }
                        cfat += e.men0 * value * e.fatigue.clamp(0.0, 1.0);
                    } else if e.fighting() && matches!(e.state, MState::Steady | MState::Shaken) && e.threat_flank == 0 && e.contacts.is_empty() && !cmd_in[e.cmd]
                        // (reserve_order_k) a body under its command's order to withdraw, falling back
                        // or halted where it was sent, has left the fight, not been held for it: no reserve
                        && !(self.tun.reserve_order_k > 0.0 && self.cmds[e.cmd].order.as_ref().map_or(false, |o| o.spec.kind == OrderKind::Withdraw))
                    {
                        // a reserve is one free to march where the general sends it: not a body
                        // already threatened in flank or rear or touching the enemy (the packed
                        // inner maniples at Cannae, Polybius 3.116, were no reserve)
                        res += e.men * value * if self.tun.reserve_will_k >= 2.0 { 1.0 } else { will };
                    }
                }
                if let Some(r) = &dbg_cmd {
                    let mut v: Vec<String> = vec![];
                    for (k, &(a, b)) in r.iter().enumerate() {
                        if a > 0.0 {
                            v.push(format!("{}:{:.0}/{:.0}", self.cmds[k].id, b, a));
                        }
                    }
                    eprintln!("army_cmd t={:.0} side={} {}", self.t, s, v.join(" "));
                }
                // the army's reserve standing off the map (scenario `reserve_men`), at average value
                res += self.sides[s].reserve_men * if men0 > 0.0 { men0 / self.els.iter().filter(|e| e.side as usize == s).map(|e| e.men0).sum::<f32>().max(1.0) } else { 0.0 };
                if c0 <= 0.0 {
                    // nothing committed yet: no line to break
                    frac = 0.0;
                    rule_theta = 1.0;
                } else {
                    frac = cb / c0;
                    rule_c0 = c0;
                    let fat = cfat / c0;
                    // morale_cohesion.md 8: 25-40% of the front line, lower when exhausted
                    let theta = 0.40 - 0.15 * fat;
                    rule_theta = theta * (1.0 + res / c0);
                }
            }
            // the commander-in-chief: the root command's leader, or, where the scenario puts the
            // general with one of his divisions (Alexander with the Companions, Henry with the
            // centre), the highest leader in the command tree
            let root = self.sides[s].root_cmd.and_then(|c| self.chief_of(c)).and_then(|c| self.lead(c));
            // (chief_rumour_k) believed dead counts as dead until he shows himself
            let root_gone = root.map(|l| !l.alive || l.fled).unwrap_or(false) || self.sides[s].chief_rumour;
            // a stubborn commander-in-chief keeps a battered army in the field longer
            let resolve = root.filter(|l| l.alive && !l.fled && !self.sides[s].chief_rumour).map(|l| 0.85 + 0.3 * l.spec.courage).unwrap_or(0.6);
            let thr = if self.tun.army_rule > 0.0 {
                if self.tun.army_news > 0.0 {
                    self.sides[s].demoralization *= (-30.0 / self.tun.demor_decay_s.max(1.0)).dexp();
                }
                rule_theta * resolve
            } else if self.tun.army_news > 0.0 {
                // (army_news) the kept level only decays; the break is the lost-or-fleeing share
                // against the chief's resolve (morale_cohesion.md 8)
                self.sides[s].demoralization *= (-30.0 / self.tun.demor_decay_s.max(1.0)).dexp();
                self.sides[s].army_break * resolve
            } else {
                self.sides[s].army_break * resolve * (1.0 - 0.3 * self.sides[s].demoralization.min(1.0))
            };
            let _ = root_gone;
            if crate::dbg_env("BSIM_DEBUG_ARMY").is_some() && (self.t as i64) % 600 == 0 {
                eprintln!("army t={:.0} side={} bad_frac={:.3} thr={:.3} resolve={:.2} demor={:.3} chief_gone={}", self.t, s, frac, thr, resolve, self.sides[s].demoralization, root_gone);
            }
            // (army_rule) a force resolved not to retreat orders no general retreat (scenario no_retreat)
            // (noret_all) and under the old rule too: the scenario field is sourced, not a rule detail
            let thr = if (self.tun.army_rule > 0.0 || self.tun.noret_all > 0.0) && self.sides[s].no_retreat { f32::MAX } else { thr };
            // (last_line_k) a fresh line still standing, as strong as the enemy's fresh troops, and the
            // chief there to hold the battle on it: no general retreat yet (Clausewitz IV.9)
            let thr = if self.tun.last_line_k > 0.0 && self.tun.army_rule > 0.0 && !root_gone && !fresh.is_empty() {
                let own = fresh[s];
                let foe: f32 = (0..fresh.len()).filter(|&o| o != s).map(|o| fresh[o]).sum();
                let hold = own >= foe && own >= 0.25 * rule_c0;
                if crate::dbg_env("BSIM_DEBUG_ARMY").map_or(false, |v| v == "ll" || (self.t as i64) % 600 == 0) {
                    eprintln!("last_line t={:.0} side={} fresh={:.0} foe_fresh={:.0} c0={:.0} frac={:.3} thr={:.3} hold={}", self.t, s, own, foe, rule_c0, frac, thr, hold);
                }
                if hold {
                    f32::MAX
                } else {
                    thr
                }
            } else {
                thr
            };
            // (chief_wing_k) the general retreat is the chief's word, judged from what is round him: while
            // he stands and his own division holds (its lost-or-fleeing share under the threshold), he
            // does not give it (Polybius 18.26; William of Poitiers, Gesta Guillelmi II)
            let thr = if self.tun.chief_wing_k > 0.0 && !root_gone && own_c0 > 0.0 && own_cb / own_c0 < thr {
                if crate::dbg_env("BSIM_DEBUG_ARMY").is_some() && (self.t as i64) % 600 == 0 {
                    eprintln!("chief_wing t={:.0} side={} own={:.0}/{:.0} thr={:.3} hold", self.t, s, own_cb, own_c0, thr);
                }
                f32::MAX
            } else {
                thr
            };
            // the break must persist (~3 min) — momentary panics that rally do not end a battle
            if frac > thr {
                self.sides[s].break_pressure_s += 30.0;
            } else {
                self.sides[s].break_pressure_s = (self.sides[s].break_pressure_s - 30.0).max(0.0);
            }
            let thr = if self.sides[s].break_pressure_s >= 180.0 { 0.0 } else { f32::MAX };
            if frac > thr {
                self.sides[s].broken = true;
                self.sides[s].broken_t = Some(self.t);
                // (break_news_k) the break as news: a one-time shock by sight and word from where the
                // army is seen running, and a level that fades (Tuning::break_news_k)
                let news = self.tun.army_news <= 0.0 && self.tun.break_news_k > 0.0;
                let news_add = self.tun.m_contagion_shock * (4.0 * frac.max(0.0)).min(2.0);
                if news {
                    self.sides[s].demoralization += news_add;
                    // (break_word_k) by sight, or by the chief's word (break_by_word)
                    if self.tun.break_word_k <= 0.0 {
                        let (mut sw, mut sp) = (0.0f32, V2::ZERO);
                        for e in self.els.iter().filter(|e| e.side as usize == s && e.active() && e.state.fleeing()) {
                            sw += e.men;
                            sp = sp + e.pos * e.men;
                        }
                        let at = if sw > 0.0 { sp * (1.0 / sw) } else { self.sides[s].root_cmd.and_then(|c| self.cmd_centroid(c)).unwrap_or(V2::ZERO) };
                        let r = self.era_sight_r();
                        self.news_shock(s, at, r, news_add, 0.0, None, true);
                        self.demor_news(s, at, news_add);
                    }
                } else
                // (break_news_k 0) the old standing level: +0.8, never fading
                if self.tun.army_news <= 0.0 {
                    self.sides[s].demoralization += 0.8;
                }
                // (army_pursuit_k) the victor's horse and light foot are let loose on the beaten army
                if self.tun.army_pursuit_k > 0.0 {
                    for v in 0..self.sides.len() {
                        if v != s && !self.sides[v].broken {
                            self.sides[v].pursuing = true;
                        }
                    }
                }
                let name = self.sides[s].name.clone();
                self.event("army_broken", s as i32, -1, -1, format!("The {name} army breaks! ({:.0}% lost or fleeing)", frac * 100.0));
                // (break_word_k) the break and the general retreat go by sight and by the chief's word
                if self.tun.break_word_k > 0.0 && self.tun.army_news <= 0.0 {
                    self.break_by_word(s, if news { Some(news_add) } else { None });
                    continue;
                }
                for e in self.els.iter_mut() {
                    if e.side as usize == s && e.fighting() && !news {
                        e.morale -= 0.15 * (1.3 - 0.6 * e.quality);
                        // logged with the army drain (column 5) so the drain tables show it
                        e.mdrain_acc[5] += 0.15 * (1.3 - 0.6 * e.quality);
                    }
                }
                // general retreat
                for c in 0..self.cmds.len() {
                    if self.cmds[c].side as usize == s && self.cmds[c].depth <= 1 {
                        let Some(spec) = self.retreat_order(c, true) else { continue };
                        self.set_order(c, spec, true);
                    }
                }
            }
        }
    }

    /// (refuge_safe_k) Body `i` stands inside its own side's (or command's) refuge that is a place
    /// to hold, not ships to board: its camp.
    pub(crate) fn in_own_refuge(&self, i: usize) -> bool {
        let e = &self.els[i];
        match self.cmds[e.cmd].refuge.or(self.sides[e.side as usize].refuge) {
            Some((p, r, false)) => e.pos.dist(p) <= r,
            _ => false,
        }
    }

    /// Orders and spontaneous capitulations have the same outcome. Only
    /// survivors still in the ranks surrender. Prior losses stay as recorded.
    pub(crate) fn accept_surrender(&mut self, i: usize) {
        let e = &mut self.els[i];
        if !e.active() || e.men <= 0.0 {
            return;
        }
        let men = e.men;
        e.surrendered = men;
        e.captured += men;
        self.sides[e.side as usize].surrender_captured += men;
        e.men = 0.0;
        e.state = MState::Surrendered;
        e.feigning = false;
        e.repulsed = false;
        e.repulse_clear = false;
        e.charge = None;
        let (side, cmd) = (e.side as i32, e.cmd as i32);
        let text = format!("{} lays down its arms ({men:.0} surrendered)", e.name);
        self.event("surrender", side, cmd, i as i32, text);
    }

    /// The route home, before local avoidance. Movement and surrender
    /// must agree on which way the fugitives are trying to go.
    pub(crate) fn retreat_route(&self, i: usize) -> (V2, Option<(V2, f32, bool)>) {
        let e = &self.els[i];
        let side = &self.sides[e.side as usize];
        let refuge = self.cmds[e.cmd].refuge.or(side.refuge);
        let retreat = match refuge {
            Some((p, r, _)) if e.pos.dist(p) > r * 0.5 => (p - e.pos).norm(),
            _ => side.retreat,
        };
        (retreat, refuge)
    }

    /// A line across the direct retreat still leaves a way out if either of
    /// clear_flight's 45-degree detours within the retreat cone misses its ranks.
    fn bars_direct_retreat(&self, j: usize, pos: V2, retreat: V2, refuge: Option<(V2, f32, bool)>) -> bool {
        let b = self.obb_of(j);
        let across = |h: V2| {
            let Some((lo, hi)) = b.seg_span(pos, pos + h * 120.0) else { return false };
            if hi <= lo {
                return false;
            }
            // Clip each candidate route at its first entry to a safe camp.
            if let Some((p, r, false)) = refuge {
                if self.tun.refuge_safe_k > 0.0 {
                    let closest = pos + h * (p - pos).dot(h).clamp(0.0, lo * 120.0);
                    if closest.dist(p) <= r {
                        return false;
                    }
                }
            }
            true
        };
        across(retreat) && across((retreat + retreat.perp()).norm()) && across((retreat - retreat.perp()).norm())
    }

    /// The expectation of quarter affects willingness to give up. Once
    /// surrender is accepted every remaining soldier becomes a prisoner.
    pub fn surrender_phase(&mut self) {
        use crate::scenario::Era;
        let dtm = self.dt / 60.0;
        let quarter = match self.era {
            Era::Ancient => 0.5,
            Era::Medieval => 0.45,
            _ => 0.85,
        };
        let n = self.els.len();
        let mut give_up = Vec::new();
        for i in 0..n {
            // (last_stand_k) men resolved to die do not give themselves up
            if self.last_stand(i) {
                continue;
            }
            // (refuge_safe_k) men who have reached their own camp are among their own, not cut off
            if self.tun.refuge_safe_k > 0.0 && self.in_own_refuge(i) {
                continue;
            }
            let e = &self.els[i];
            if !e.active() || e.feigning || matches!(e.kind, Kind::Elephant) {
                continue;
            }
            let fleeing = e.state.fleeing();
            // hemmed in = attacked on genuinely different sides, not two neighbours along a line
            // Perception also records fugitives for pursuit. A body can
            // break later in this very tick, before the surrender survey.
            // Only an opponent still fighting can bar a face or take men.
            let sides_mask = e.contacts.iter()
                .filter(|&&(j, _)| self.els[j as usize].fighting())
                .fold(0u8, |m, c| m | (1 << c.1));
            let in_contact = sides_mask != 0;
            // a garrison is not "hemmed in" while its walls hold and it has ammunition
            // (the terrain lookup only for a body that would otherwise be hemmed in)
            let hemmed = e.state == MState::Wavering && sides_mask.count_ones() >= 2 && !(self.terrain.fortified_at(e.pos) > 0.5 && e.ammo.iter().any(|&a| a > 0.05));
            let mounted_self = matches!(e.kind, Kind::Cavalry | Kind::Chariot);
            if !fleeing && !hemmed {
                continue;
            }
            let side = e.side;
            let pos = e.pos;
            let (retreat, refuge) = self.retreat_route(i);
            // A second enemy beyond the camp cannot deny entry either.
            let camp_in_reach = self.tun.refuge_safe_k > 0.0
                && refuge.is_some_and(|(p, r, embark)| !embark && pos.dist(p) <= r + 120.0);
            let mounted = matches!(e.kind, Kind::Cavalry | Kind::Chariot);
            let (mut near, mut blocked, mut cav) = (false, false, false);
            // The initial flight heading bends away from the nearest enemy.
            let my_men = e.men;
            let flight = match e.nearest_enemy {
                Some((j, d)) if d < 300.0 => (retreat + (pos - self.els[j as usize].pos).norm()).norm(),
                _ => retreat,
            };
            let mut enemy_men = 0.0f32;
            let els = &self.els;
            self.grid.query(pos, 150.0, |j| {
                let o = &els[j as usize];
                if o.side == side || !o.fighting() {
                    return;
                }
                let d = o.pos.dist(pos);
                if d < 150.0 {
                    enemy_men += o.men * if matches!(o.kind, Kind::Cavalry | Kind::Chariot) { 2.0 } else { 1.0 };
                }
                if d < 60.0 {
                    near = true;
                }
                // the way out is barred only by a real body standing across the line of flight
                if !blocked && d < 120.0 && o.men > 0.3 * my_men {
                    let bearing = (o.pos - pos).norm();
                    // The adjusted heading can never point at the nearest foe.
                    blocked = if fleeing && (camp_in_reach || e.nearest_enemy.is_some_and(|(k, _)| k == j)) {
                        bearing.dot(retreat) > 0.7 && self.bars_direct_retreat(j as usize, pos, retreat, refuge)
                    } else {
                        bearing.dot(flight) > 0.7
                    };
                }
                if d < 100.0 && matches!(o.kind, Kind::Cavalry | Kind::Chariot) && !mounted {
                    cav = true;
                }
            });
            if !near && !hemmed {
                continue;
            }
            // (cutoff_k) every way of flight barred: surrounded or cut off from the edge of the field
            // (foot: horsemen outrun anything but horsemen and give up only when ridden down and
            // cut off in hand contact, the rule below)
            let cut = self.tun.cutoff_k > 0.0 && fleeing && near && !mounted_self && self.cut_off(i);
            let e = &self.els[i];
            // men surrender to a force that can actually overpower them, not to a passing company
            if enemy_men < 0.4 * e.men {
                continue;
            }
            // horsemen can outrun anything but horsemen: they give up only when ridden down and cut off
            if mounted_self && !(blocked && in_contact) {
                continue;
            }
            // Men give up only when they cannot get away: the way back is barred, horsemen are on
            // foot fugitives, or pursuers are among men too spent to run on. A body that has just
            // broken out of a fight still runs (the first minute of a rout is flight, not surrender).
            let caught = fleeing && in_contact && e.fatigue > 0.85; // too spent to run another step
            let fresh_rout = fleeing && self.t - e.rout_t < 60.0;
            let no_escape = blocked || cav || caught || hemmed || cut;
            if !no_escape || (fresh_rout && !blocked) {
                continue;
            }
            let trapped: f32 = if blocked { 0.35 } else { 0.0 } + if cav { 0.25 } else { 0.0 } + if hemmed { 0.2 } else { 0.0 } + if caught { 0.3 } else { 0.0 };
            // (cutoff_k) every way out barred is the whole of the trap the terms above share out
            let trapped = if cut { trapped.max(1.0) } else { trapped };
            let exhausted = 0.4 + e.fatigue.min(1.0);
            // elite, highly motivated troops (Spartans, the Guard) virtually never lay down their arms
            let resolve = (1.0 - 0.9 * e.quality * e.motivation).max(0.03);
            let hz = quarter * trapped * exhausted * resolve; // per minute
            let mut rng = self.rng(i as u64, 0x5A2E);
            if rng.chance(1.0 - (-hz * dtm).dexp()) {
                if crate::dbg_env("BSIM_DEBUG_SURRENDER").is_some() {
                    eprintln!("surrender {} blocked={blocked} cav={cav} caught={caught} hemmed={hemmed} cut={cut} fat={:.2} enemy_men={enemy_men:.0} men={:.0}", e.name, e.fatigue, e.men);
                }
                give_up.push(i);
            }
        }
        for i in give_up {
            self.accept_surrender(i);
        }
    }
}

/// What morale_phase's neighbour survey reads of a body.
#[derive(Clone, Copy)]
struct NbSnap {
    pos: V2,
    men: f32,
    width: f32,
    side: u8,
    active: bool,
    fleeing: bool,
    feigning: bool,
    fighting: bool,
    melee_any: bool,
}

impl NbSnap {
    #[inline]
    fn of(e: &Element) -> NbSnap {
        NbSnap { pos: e.pos, men: e.men, width: e.width, side: e.side, active: e.active(), fleeing: e.state.fleeing(), feigning: e.feigning, fighting: e.fighting(), melee_any: e.melee_any }
    }
}
