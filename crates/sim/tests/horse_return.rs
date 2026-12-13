//! Micro tests of Tuning::wing_pursuit_k and recall_rear_k: horse ordered to pursue rides the beaten
//! horse down as far as its horses last, not 500 m; led back, it comes on against the rear of the
//! main fight. World: scenarios/tests/horse_return_rear.json (West horse 4 x 300 beats East horse
//! 2 x 120, which flees east; the foot lines locked 1 km to the west, East foot facing south).

use battlesim::{
    scenario::{OrderKind, OrderSpec, Target},
    world::{Act, MState},
    World,
};

fn world(wing: f32, rear: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/horse_return_rear.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.wing_pursuit_k = wing;
    w.tun.recall_rear_k = rear;
    w.tun.last_stand_k = 1.0;
    w
}

struct Out {
    /// furthest a West horse body got from where its pursuit set out, while pursuing (m)
    ran: f32,
    /// a West horse body followed the fugitives off the map
    off_map: bool,
    /// when the West horse was led back from the pursuit, and the y of the last point on its way
    recall: Option<(f32, Option<f32>)>,
    /// the aspect (0 front, 1 flank, 2 rear) on which the West horse first struck the East foot
    struck: Option<u8>,
}

fn run(wing: f32, rear: f32) -> Out {
    let mut w = world(wing, rear);
    let horse: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("West horse")).collect();
    let c = w.els[horse[0]].cmd;
    let efoot: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("East foot")).collect();
    let mut out = Out { ran: 0.0, off_map: false, recall: None, struck: None };
    let mut seen = 0;
    while w.t < 7200.0 {
        w.step();
        for &i in &horse {
            let e = &w.els[i];
            if e.act == Act::Pursuing {
                out.ran = out.ran.max(e.pos.dist(e.pursue_origin));
            }
            if !e.present && e.off_until > 0.0 {
                out.off_map = true;
            }
        }
        if out.recall.is_some() && out.struck.is_none() {
            for &k in &efoot {
                if let Some(c) = w.els[k].contacts.iter().find(|c| horse.contains(&(c.0 as usize))) {
                    out.struck = Some(c.1);
                }
            }
        }
        for ev in &w.events[seen..] {
            if ev.kind == "recall" && ev.cmd == c as i32 && out.recall.is_none() {
                let o = w.cmds[c].order.as_ref().unwrap();
                out.recall = Some((w.t, o.spec.via.last().map(|p| p[1])));
            }
        }
        seen = w.events.len();
    }
    out
}

#[test]
fn wing_pursuit_rides_on() {
    let off = run(0.0, 0.0);
    let on = run(1.0, 0.0);
    eprintln!("wing_pursuit_k 0: ran {:.0} m off_map {} recall {:?}; 1: ran {:.0} m off_map {} recall {:?}", off.ran, off.off_map, off.recall, on.ran, on.off_map, on.recall);
    assert!(off.ran <= 560.0, "ordered pursuit stops at 500 m: {}", off.ran);
    assert!(on.ran > 600.0 || on.off_map, "wing pursuit rides on: {} m, off map {}", on.ran, on.off_map);
}

#[test]
fn only_rallied_horse_wait_for_a_fresh_attack_order() {
    use battlesim::world::Mode;

    let mut w = world(1.0, 1.0);
    w.tun.rally_recharge = 1.0;
    w.step();
    let c = w.cmd_ix["whorse"];
    let i = w.cmds[c].elements[0];
    let order = w.cmds[c].order.as_ref().unwrap();
    assert_eq!(order.ready_t, 0.0);
    let attack = order.spec.clone();

    // A returning pursuer that never broke takes up the initial attack again.
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Attack);
    assert_eq!(w.els[i].goal, w.els[i].slot);

    // After a real rout the same order is spent, until the commander renews it.
    w.els[i].routs = 1;
    w.els[i].rout_t = w.t;
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Hold);
    assert_eq!(w.els[i].goal, w.els[i].pos);
    w.step();
    w.set_order(c, attack, true);
    w.execute_orders();
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Attack);
}

#[test]
fn a_named_attack_changes_quarry_only_when_distributed() {
    let mut w = world(1.0, 1.0);
    let c = w.cmd_ix["whorse"];
    let old = w.cmd_ix["ehorse"];
    let new = w.cmd_ix["efoot"];
    let i = w.cmds[c].elements[0];
    // Both enemies are beyond ordinary engagement range but close enough
    // to ride for by name. Neither is a local threat forcing the choice.
    for &j in &w.cmds[old].elements {
        w.els[j].pos.x += 700.;
    }
    w.step();
    let selected = |w: &battlesim::World| w.els[i].eng_tgt.map(|j| w.els[j as usize].cmd);
    assert_eq!(selected(&w), Some(old));

    // Replacements can themselves be superseded before distribution.
    for kind in [OrderKind::Attack, OrderKind::Hold, OrderKind::Attack] {
        let target = (kind == OrderKind::Attack).then(|| Target::Named("efoot".into()));
        w.set_order(c, OrderSpec { kind, target, pursue: Some(false), ..Default::default() }, false);
        w.step();
        assert!(!w.cmds[c].order.as_ref().unwrap().distributed);
        assert!(!w.told_not_to_pursue(i));
        assert_eq!(selected(&w), Some(old));
    }
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.step();
    assert!(w.cmds[c].order.as_ref().unwrap().distributed);
    assert!(w.told_not_to_pursue(i));
    assert_eq!(selected(&w), Some(new));

    // A replacement without that prohibition cannot lift it early either.
    w.set_order(c, OrderSpec { kind: OrderKind::Hold, ..Default::default() }, false);
    assert!(w.told_not_to_pursue(i));
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    assert!(!w.told_not_to_pursue(i));
}

#[test]
fn recalling_a_wing_does_not_send_it_straight_at_the_foot_before_the_route_arrives() {
    let mut w = world(1.0, 1.0);
    let c = w.cmd_ix["whorse"];
    let i = w.cmds[c].elements[0];
    let foot = w.cmd_ix["efoot"];
    let quarry = w.cmd_ix["ehorse"];
    w.step();
    for &j in &w.cmds[quarry].elements {
        w.els[j].state = MState::Gone;
        w.els[j].routed_once = true;
    }
    for &j in &w.cmds[foot].elements {
        w.els[j].melee_any = true;
    }
    w.cmds[c].pursued = true;
    w.tick = 5;
    w.t = 10.;
    w.recall_pursuit();
    let o = w.cmds[c].order.as_ref().unwrap();
    let ready = o.ready_t;
    assert!(ready > w.t && !o.distributed && !o.spec.via.is_empty());
    w.step();
    assert!(w.els[i].via.is_empty());
    assert_eq!(w.els[i].eng_tgt, None, "the riders cannot know the new target yet");
    w.t = ready;
    w.step();
    assert!(w.cmds[c].order.as_ref().unwrap().distributed);
    assert!(!w.els[i].via.is_empty());
    assert_eq!(w.els[i].eng_tgt, None, "follow the rear approach first");
}

// One squadron pursues East horse. East foot has already broken and
// the remaining East horse is in a fight that could draw a recall.
fn chase() -> (World, usize, usize, usize) {
    let mut w = world(1.0, 1.0);
    w.execute_orders();
    let c = w.cmd_ix["whorse"];
    let i = w.cmds[c].elements[0];
    let old = w.cmd_ix["ehorse"];
    let j = w.cmds[old].elements[0];
    w.els[j].state = MState::Routing;
    w.els[j].act = Act::Fleeing;
    w.els[j].pos.x = 3100.;
    let other = w.cmds[old].elements[1];
    w.els[other].pos.x = 3000.;
    w.els[other].lull_left = 120.;
    w.els[i].act = Act::Pursuing;
    w.els[i].charge = Some(j as u32);
    w.els[i].pursue_origin = w.els[i].pos;
    for &k in &w.cmds[w.cmd_ix["efoot"]].elements {
        w.els[k].state = MState::Gone;
        w.els[k].routed_once = true;
    }
    (w, c, i, j)
}

fn poll(w: &mut World, t: f32) {
    w.t = t;
    w.tick = (t / w.dt) as u64;
    w.recall_pursuit();
}

fn switch_to_foot(w: &mut World, c: usize, t: f32) -> u64 {
    w.t = t;
    let attack = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Named("efoot".into())), ..Default::default() };
    w.set_order(c, attack, true);
    w.execute_orders();
    w.cmds[c].order.as_ref().unwrap().origin
}

#[test]
fn a_previous_chase_cannot_cancel_the_new_attack() {
    // Cannae seed 1. Orders delivered at 9558, 9648 and 9738 s were
    // each replaced by the first recall poll two seconds later.
    for t in [18., 20.] {
        let (mut w, c, i, _) = chase();
        poll(&mut w, 10.);
        assert!(w.cmds[c].pursued);
        let origin = switch_to_foot(&mut w, c, t);
        // Distribution clears the charge before decide updates the act.
        assert_eq!(w.els[i].charge, None);
        poll(&mut w, t);
        assert!(!w.cmds[c].pursued);
        w.rebuild_grid();
        w.perceive();
        w.decide();
        assert_ne!(w.els[i].act, Act::Pursuing);
        poll(&mut w, t + 2.);
        poll(&mut w, 30.);
        assert_eq!(w.cmds[c].order.as_ref().unwrap().origin, origin);
    }
}

#[test]
fn pursuing_an_unrelated_fugitive_cannot_trigger_recall() {
    let (mut w, c, i, j) = chase();
    let origin = switch_to_foot(&mut w, c, 18.);
    w.els[i].act = Act::Pursuing;
    w.els[i].charge = Some(j as u32);
    poll(&mut w, 20.);
    w.els[i].act = Act::Idle;
    w.els[i].charge = None;
    poll(&mut w, 30.);
    assert_eq!(w.cmds[c].order.as_ref().unwrap().origin, origin);
}

#[test]
fn a_pending_attack_cannot_inherit_a_chase_of_the_same_enemy() {
    let (mut w, c, _, _) = chase();
    let attack = w.cmds[c].order.as_ref().unwrap().spec.clone();
    w.set_order(c, attack, false);
    poll(&mut w, 10.);
    assert!(!w.cmds[c].order.as_ref().unwrap().distributed);
    assert!(!w.cmds[c].pursued);
}

#[test]
fn leaving_the_map_between_polls_records_only_the_assigned_quarry() {
    for assigned in [true, false] {
        let (mut w, c, i, j) = chase();
        if !assigned {
            switch_to_foot(&mut w, c, 2.);
            w.els[i].act = Act::Pursuing;
            w.els[i].charge = Some(j as u32);
        }
        w.els[j].pos.x = w.terrain.width - 0.1;
        w.els[j].facing = 90_f32.to_radians();
        w.els[i].pos.x = w.terrain.width - 60.;
        w.els[i].pos.y = w.els[j].pos.y;
        w.els[i].pursue_origin = w.els[i].pos;
        for e in &mut w.els {
            e.ph.p0 = e.pos;
            e.ph.cap = -1.;
        }
        w.rebuild_grid();
        w.movement_phase();
        assert!(!w.els[i].present && w.els[i].off_until > w.t);
        assert_eq!(w.cmds[c].pursued, assigned);
    }
}

#[test]
fn distant_horse_does_not_leave_with_its_quarry_or_hunt_the_off_map_stream() {
    // Cowpens, seed 1. McCall was still 1 km inland when his quarry left.
    // A rider near the same edge but 1 km along it is just as far from the chase.
    for act in [Act::Pursuing, Act::Charging] {
        for (inland, lateral) in [(1000., 0.), (60., 1000.)] {
            let (mut w, _, i, j) = chase();
            w.tun.flee_off_k = 1.;
            w.tun.offmap_pool_k = 1.;
            w.els[j].pos.x = w.terrain.width - 0.1;
            w.els[j].facing = 90_f32.to_radians();
            w.els[i].act = act;
            w.els[i].pos.x = w.terrain.width - inland;
            w.els[i].pos.y = w.els[j].pos.y + lateral;
            w.els[i].pursue_origin = w.els[i].pos;
            for e in &mut w.els {
                e.ph.p0 = e.pos;
                e.ph.cap = -1.;
            }
            w.rebuild_grid();
            w.movement_phase();
            assert!(!w.els[j].present && w.off_pool.iter().any(|f| f.0 == j as u32), "the quarry must exit");
            assert!(w.els[i].present && w.els[i].off_until == 0., "{act:?} inland={inland} lateral={lateral}");
            assert!(!w.off_pur.iter().any(|p| p.0 == i as u32), "distant {act:?} got off-map pursuit credit");
        }
    }
}

#[test]
fn a_returning_squadron_delays_recall_but_does_not_earn_one_on_its_own() {
    for fresh_chase in [false, true] {
        let (mut w, c, i, _) = chase();
        w.els[i].present = false;
        w.els[i].act = Act::Idle;
        w.els[i].charge = None;
        w.els[i].off_until = 28.;
        let origin = switch_to_foot(&mut w, c, 18.);
        let rider = w.cmds[c].elements[1];
        let quarry = w.cmds[w.cmd_ix["efoot"]].elements[0];
        if fresh_chase {
            w.els[quarry].state = MState::Routing;
            w.els[rider].act = Act::Pursuing;
            w.els[rider].charge = Some(quarry as u32);
        }
        poll(&mut w, 20.);
        assert_eq!(w.cmds[c].pursued, fresh_chase);
        w.els[quarry].state = MState::Gone;
        w.els[rider].act = Act::Idle;
        w.els[rider].charge = None;
        // The old rider is overdue and still waiting at the map edge.
        // A routine retarget must preserve the new rider's pursuit.
        w.t = 110.;
        w.execute_orders();
        poll(&mut w, 110.);
        assert_eq!(w.cmds[c].order.as_ref().unwrap().origin, origin);
        w.els[i].off_until = 0.;
        w.els[i].present = true;
        w.rejoin_order(i);
        poll(&mut w, 120.);
        assert_eq!(w.events.iter().any(|e| e.kind == "recall"), fresh_chase);
    }
}

#[test]
fn recall_comes_on_the_rear() {
    let off = run(1.0, 0.0);
    let on = run(1.0, 1.0);
    eprintln!("recall_rear_k 0: recall {:?} struck {:?}; 1: recall {:?} struck {:?}", off.recall, off.struck, on.recall, on.struck);
    let (_, via) = on.recall.expect("the horse is led back");
    // East foot stands at y 2000 facing south (180): its rear is north, at smaller y
    let y = via.expect("a way round onto the rear");
    assert!(y < 1990.0, "the last waypoint is behind the East line: y {y}");
    assert_eq!(on.struck, Some(2), "it falls on the rear of the locked line");
}

#[test]
fn a_refresh_preserves_the_return_station_but_a_new_order_replaces_it() {
    use battlesim::{geom::V2, scenario::DeployKind, world::Mode};

    let mut w = world(1.0, 1.0);
    w.execute_orders();
    let c = w.cmd_ix["whorse"];
    let wing = w.cmds[c].elements.clone();
    let (here, away) = (wing[0], wing[1]);
    let post = w.els[away].slot;
    for (k, &i) in wing[1..].iter().enumerate() {
        let e = &mut w.els[i];
        e.pos = V2::new(3350.0, 500.0 + 450.0 * k as f32);
        e.present = false;
        e.off_until = 3000.0;
    }
    for &i in &w.cmds[w.cmd_ix["ehorse"]].elements {
        w.els[i].state = MState::Gone;
    }

    // Tracking the original quarry with no live centre must not use the
    // pursuer's exit as its new station. The next rider needs to enter there.
    w.t = w.cmds[c].order.as_ref().unwrap().retarget_t;
    w.execute_orders();
    assert!(post.dist(w.els[away].pos) > 500.0);
    assert_eq!(w.els[away].slot, post);

    // Only the one present squadron should occupy the line layout. The
    // others resume the new destination on return, after distribution.
    let point = V2::new(1800.0, 3000.0);
    let order = OrderSpec {
        kind: OrderKind::Withdraw, deploy: Some(DeployKind::Line),
        target: Some(Target::Pos([point.x, point.y])), ..Default::default()
    };
    w.set_order(c, order, false);
    w.execute_orders();
    assert_eq!(w.els[away].slot, post);
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    assert!(w.els[here].goal.dist(point) < 0.1);
    assert_eq!(w.els[away].mode, Mode::Attack);
    assert_eq!(w.els[away].slot, point);
    w.t = 3000.0;
    w.rebuild_grid();
    w.movement_phase();
    assert!(w.els[away].present);
    assert_eq!(w.els[away].mode, Mode::Withdraw);
    assert_eq!(w.els[away].goal, point);
}

#[test]
fn pursuit_stays_with_reachable_fugitives_at_the_same_exit() {
    let (mut w, _, p, r) = chase();
    let side = w.els[r].side;
    let other = w.cmds[w.cmd_ix["ehorse"]].elements[1];
    let foot = &w.cmds[w.cmd_ix["efoot"]].elements;
    let (early, late) = (foot[0], foot[1]);
    // Riders travelling at 3 m/s follow the quarry off at t=100.
    // The earlier foot has a 100 m head start and needs 50 s to catch.
    w.off_pur.push((p as u32, r as u32, 3., 3., 100., 1000.));
    for (j, lateral, left) in [(r, 0., 100.), (other, 200., 100.), (early, 10., 0.), (late, 0., 200.)] {
        let e = &mut w.els[j];
        e.pos.x = w.terrain.width;
        e.pos.y = 1000. + lateral;
        e.present = false;
        e.state = MState::Gone;
        e.men = 0.;
        e.dispersed = 200.;
        w.off_pool.push((j as u32, side, 200., 1., left));
    }
    // One long step spanning the intercept must allocate the same time
    // before the second group is reached as separate short steps.
    w.t = 151.;
    w.offmap_pursuit(51.);
    // At t=150 there are 100 and 200 left, so they share the next two
    // casualties in the ratio 1:2.
    assert!((w.els[r].dispersed - (100. - 2. / 3.)).abs() < 0.001);
    assert!((w.els[early].dispersed - (200. - 4. / 3.)).abs() < 0.001);
    // Multiple riders must not overdraw the same stream or switch to
    // unrelated fugitives when the original quarry runs out.
    let second = w.cmds[w.cmd_ix["whorse"]].elements[1];
    w.off_pur.push((second as u32, r as u32, 3., 3., 151., 1000.));
    w.t = 500.;
    w.offmap_pursuit(349.);
    for j in [r, early] {
        let e = &w.els[j];
        assert_eq!(e.dispersed, 0.);
        assert!((e.killed + e.wounded + e.captured - 200.).abs() < 0.001);
    }
    let sd = &w.summary().sides[side as usize];
    let off = sd.offmap_losses;
    assert!((off.killed + off.wounded + off.captured - 400.).abs() < 0.001);
    assert!((off.killed - sd.killed).abs() < 0.001);
    assert!((off.wounded - sd.wounded).abs() < 0.001);
    assert!((off.captured - sd.captured).abs() < 0.001);
    assert_eq!(sd.surrendered, 0.);
    w.t = 1000.;
    w.offmap_pursuit(500.);
    for j in [other, late] {
        let e = &w.els[j];
        assert_eq!(e.dispersed, 200.);
        assert_eq!(e.killed + e.wounded + e.captured, 0.);
    }
}

#[test]
fn offmap_riders_share_the_same_survivors_at_each_intercept_and_stop() {
    let simulate = |steps: &[f32], reverse: bool| {
        let (mut w, c, p, r) = chase();
        let other = w.cmds[c].elements[1];
        let early = w.cmds[w.cmd_ix["efoot"]].elements[0];
        for (j, men, left) in [(r, 400., 100.), (early, 200., 0.)] {
            let e = &mut w.els[j];
            e.pos.x = w.terrain.width;
            e.pos.y = 1000.;
            e.present = false;
            e.state = MState::Gone;
            e.men = 0.;
            e.dispersed = men;
            w.off_pool.push((j as u32, e.side, men, 1., left));
        }
        // Both take two per second from r. Only the faster rider reaches
        // the earlier group (t=150). The slower rider stops at t=160.
        w.off_pur.push((p as u32, r as u32, 3., 3., 100., 170.));
        w.off_pur.push((other as u32, r as u32, 4., 2., 100., 160.));
        if reverse {
            w.off_pur.reverse();
        }
        w.t = 100.;
        for &dt in steps {
            w.t += dt;
            w.offmap_pursuit(dt);
        }
        (w.els[r].dispersed, w.els[early].dispersed)
    };
    // At t=150 both groups have 200. The next 40 losses divide 30:10,
    // leaving 170 and 190 to share the last 20.
    let (a, b) = simulate(&[70.], false);
    assert!((a - 170. * 340. / 360.).abs() < 0.001);
    assert!((b - 190. * 340. / 360.).abs() < 0.001);
    assert_eq!((a, b), simulate(&[50., 10., 10.], false));
    assert_eq!((a, b), simulate(&[70.], true));
}

#[test]
fn offmap_pursuit_does_not_cross_a_corner() {
    let (mut w, _, p, r) = chase();
    let other = w.cmds[w.cmd_ix["efoot"]].elements[0];
    let width = w.terrain.width;
    // These exit points are only 14 m apart, one east and one north.
    for (j, x, y) in [(r, width + 1., 10.), (other, width - 10., -1.)] {
        let e = &mut w.els[j];
        e.pos.x = x;
        e.pos.y = y;
        e.present = false;
        e.state = MState::Gone;
        e.men = 0.;
        e.dispersed = 200.;
        w.off_pool.push((j as u32, e.side, 200., 1., 100.));
    }
    w.off_pur.push((p as u32, r as u32, 3., 3., 100., 200.));
    w.t = 150.;
    w.offmap_pursuit(50.);
    assert!((w.els[r].dispersed - 100.).abs() < 0.001);
    assert_eq!(w.els[other].dispersed, 200.);
}
