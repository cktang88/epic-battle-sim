//! Micro test of Tuning::obj_next_k: a command whose objective is taken, with every enemy within its
//! commander's look already engaged with friends, goes to the nearest fight ("march to the guns": Soult
//! off the Pratzen onto the Allied left, Duffy, Austerlitz 1805, pp. 130-140) instead of standing on the
//! ground it took; a command with no commander of its own (a corps' guns) is sent on by the one above it.
//! A division stands on the empty point it was sent to; 500 m off a friend is at blows with the only enemy.

const SCN: &str = r#"{
  "name": "Micro: objective taken, the only enemy engaged with a friend",
  "libraries": ["medieval"], "era": "medieval", "start": "10:00", "duration_h": 0.75, "dt": 2,
  "map": {"width": 1200, "height": 1200, "cell": 20},
  "sides": [
    {"id": "a", "name": "A", "retreat_bearing": 180},
    {"id": "b", "name": "B", "retreat_bearing": 0}
  ],
  "oob": [
    {"id": "gen", "name": "General", "side": "a", "leader": {"name": "General", "skill": 0.6}, "children": [
      {"id": "div", "name": "Division", "leader": {"name": "Count", "skill": 0.6},
       "units": [{"type": "norman_infantry", "count": 1, "men": 400, "name": "Division foot", "line": [[260, 560], [340, 560]], "facing": 90, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": [300, 560], "immediate": true}},
      {"id": "guns", "name": "Leaderless",
       "units": [{"type": "norman_infantry", "count": 1, "men": 300, "name": "Leaderless foot", "line": [[260, 760], [340, 760]], "facing": 90, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": [300, 760], "immediate": true}},
      {"id": "fight", "name": "Fight", "leader": {"name": "Thegn", "skill": 0.5},
       "units": [{"type": "norman_infantry", "count": 1, "men": 600, "name": "Fight foot", "line": [[740, 560], [860, 560]], "facing": 180, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": "foe", "immediate": true}}
    ]},
    {"id": "foe", "name": "Foe", "side": "b", "leader": {"name": "Foe", "skill": 0.5},
     "units": [{"type": "fyrd", "count": 1, "men": 900, "name": "Foe fyrd", "line": [[720, 620], [880, 620]], "facing": 0, "formation": "shield_wall", "ranks": 4}],
     "initial": {"kind": "hold", "immediate": true}}
  ]
}"#;

/// Closest approach to the fight before the army breaks. In the control the enemy then
/// pursues the beaten friend towards the division, and the general orders a retreat.
fn run(k: f32) -> (f32, f32) {
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.obj_next_k = k;
    let div = w.els.iter().position(|e| e.name.starts_with("Division")).unwrap();
    let gun = w.els.iter().position(|e| e.name.starts_with("Leaderless")).unwrap();
    let foe = w.els.iter().position(|e| e.name.starts_with("Foe")).unwrap();
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    while w.t < 2400.0 {
        w.step();
        if w.sides[0].broken {
            break;
        }
        d1 = d1.min(w.els[div].pos.dist(w.els[foe].pos));
        d2 = d2.min(w.els[gun].pos.dist(w.els[foe].pos));
    }
    assert!(w.t > 600.0, "the fight must last until the first decision");
    (d1, d2)
}

#[test]
fn a_command_on_a_taken_objective_marches_to_the_guns() {
    let (a0, b0) = run(0.0);
    let (a1, b1) = run(1.0);
    eprintln!("obj_next_k 0: division {a0:.0} m, leaderless {b0:.0} m; 1: division {a1:.0} m, leaderless {b1:.0} m");
    assert!(a0 > 400.0 && b0 > 400.0, "old: both stand on the ground they took");
    assert!(a1 < 150.0, "obj_next_k: the division goes to the fight");
    assert!(b1 < 150.0, "obj_next_k: the leaderless command is sent on by the general");
}

// Run only the command phase. A wing receives an order through the general's staff,
// then passes it through a leaderless group to the division on its objective.
fn on_objective() -> battlesim::World {
    let mut sc: serde_json::Value = serde_json::from_str(SCN).unwrap();
    let children = sc["oob"][0]["children"].take();
    sc["oob"][0]["children"] = serde_json::json!([{
        "id": "wing", "name": "Wing", "leader": {"name": "Duke", "skill": 0.6},
        "children": [{"id": "group", "name": "Group", "children": children}]
    }]);
    sc["script"] = serde_json::json!([{
        "at": "10:12", "to": "wing", "order": {"kind": "withdraw", "target": [300, 1000]}
    }]);
    let mut w = battlesim::World::from_json(&sc.to_string()).unwrap();
    w.execute_orders();
    w
}

fn command_phase(w: &mut battlesim::World, at: f32) {
    w.t = (at / 60.0).ceil() * 60.0;
    w.tick = (w.t / w.dt) as u64;
    w.run_script();
    w.process_inboxes();
    w.execute_orders();
    w.leader_ai();
}

#[test]
fn a_new_order_takes_precedence_throughout_the_chain() {
    use battlesim::scenario::OrderKind;
    let mut w = on_objective();
    let (wing, group, div) = (w.cmd_ix["wing"], w.cmd_ix["group"], w.cmd_ix["div"]);
    w.t = w.script[0].at_s;
    w.run_script();
    let courier = &w.cmds[wing].inbox[0];
    assert!(!courier.lost);
    let eta = courier.eta;
    // The division finishes its attack in the last decision minute before receipt.
    // A competing courier sent now would reach the division after the wing accepts.
    command_phase(&mut w, eta - 60.0);
    assert!(w.t < eta);
    assert!(w.cmds[div].inbox.is_empty(), "another attack sent while the courier travels");

    command_phase(&mut w, eta);
    let origin = w.cmds[wing].order.as_ref().unwrap().origin;
    for c in [wing, group] {
        let order = w.cmds[c].order.as_ref().unwrap();
        assert!(!order.distributed && order.origin == origin);
        assert!(w.cmds[div].inbox.is_empty(), "another attack sent during processing");
        let ready = order.ready_t;
        command_phase(&mut w, ready);
    }
    let received = w.cmds[div].order.as_ref().unwrap();
    assert_eq!(received.origin, origin);
    assert_eq!(received.spec.kind, OrderKind::Withdraw);
}

#[test]
fn a_follow_up_already_on_the_road_cannot_override_a_later_withdrawal() {
    use battlesim::scenario::{OrderKind, Target};
    for arrives_first in [true, false] {
        let mut w = on_objective();
        let (wing, group, div) = (w.cmd_ix["wing"], w.cmd_ix["group"], w.cmd_ix["div"]);
        let issued = w.script[0].at_s;
        command_phase(&mut w, issued - 60.0);
        assert!(!w.cmds[div].inbox[0].lost);
        // Delay the real follow-up rider until the wing accepts the withdrawal, or
        // until that order has passed through the group to the division itself.
        w.cmds[div].inbox[0].eta = f32::INFINITY;
        command_phase(&mut w, issued);
        let eta = w.cmds[wing].inbox[0].eta;
        command_phase(&mut w, eta);
        let origin = w.cmds[wing].order.as_ref().unwrap().origin;
        if arrives_first {
            w.cmds[div].inbox[0].eta = w.t;
            w.process_inboxes();
            let follow_up = w.cmds[div].order.as_ref().unwrap();
            assert!(matches!(&follow_up.spec.target, Some(Target::Named(n)) if n == "foe"));
            assert!(follow_up.ready_t > w.t, "the division still needs to process it");
        }
        for c in [wing, group] {
            let ready = w.cmds[c].order.as_ref().unwrap().ready_t;
            command_phase(&mut w, ready);
        }
        if !arrives_first {
            w.cmds[div].inbox[0].eta = w.t;
            w.process_inboxes();
        }
        let received = w.cmds[div].order.as_ref().unwrap();
        assert_eq!(received.spec.kind, OrderKind::Withdraw);
        assert_eq!(received.origin, origin);
        assert!(!w.sent_on.contains_key(&div));
    }
}

fn check_follow_up_delivery(w: &mut battlesim::World, div: usize) {
    use battlesim::scenario::Target;
    let rider = w.cmds[div].inbox.iter().find(|m| m.objective_origin.is_some() && !m.lost)
        .expect("division was not sent onward");
    assert!(matches!(&rider.order.target, Some(Target::Named(n)) if n == "foe"));
    assert!(!w.sent_on.contains_key(&div), "the new aim must wait for delivery");
    w.t = rider.eta;
    w.process_inboxes();
    assert_eq!(w.sent_on.get(&div).map(String::as_str), Some("foe"));
}

fn point_attack(count: usize) -> (battlesim::World, usize) {
    let mut sc: serde_json::Value = serde_json::from_str(SCN).unwrap();
    sc["oob"][0]["children"][0]["units"][0]["count"] = count.into();
    let mut w = battlesim::World::from_json(&sc.to_string()).unwrap();
    w.execute_orders();
    let div = w.cmd_ix["div"];
    for &i in &w.cmds[div].elements {
        let e = &mut w.els[i];
        e.pos = e.slot;
        e.act = battlesim::world::Act::Idle;
    }
    (w, div)
}

#[test]
fn a_distant_support_halt_or_temporary_goal_does_not_take_a_place() {
    for support in [true, false] {
        let (mut w, div) = point_attack(1);
        let e = &mut w.els[w.cmds[div].elements[0]];
        e.pos.y += 400.0;
        e.sup_hold = support;
        if !support {
            e.goal = e.pos;
        }
        command_phase(&mut w, 660.0);
        assert!(w.cmds[div].inbox.is_empty(), "support={support}");
    }
}

#[test]
fn distant_supports_can_count_with_an_arrived_body_but_not_a_pursuer() {
    use battlesim::world::Act;
    for action in [Act::Idle, Act::Pursuing] {
        let (mut w, div) = point_attack(2);
        w.els[w.cmds[div].elements[0]].act = action;
        let support = &mut w.els[w.cmds[div].elements[1]];
        support.pos.y += 400.0;
        support.sup_hold = true;
        command_phase(&mut w, 660.0);
        if action == Act::Idle {
            check_follow_up_delivery(&mut w, div);
        } else {
            assert!(w.cmds[div].inbox.is_empty());
        }
    }
}

#[test]
fn a_clear_field_still_requires_an_arrival_past_the_last_waypoint() {
    use battlesim::{geom::V2, scenario::OrderKind, world::MState};
    for pending in [false, true] {
        let (mut w, div) = point_attack(1);
        w.els[w.cmds[w.cmd_ix["foe"]].elements[0]].state = MState::Gone;
        let e = &mut w.els[w.cmds[div].elements[0]];
        e.sup_hold = true;
        if pending {
            e.via.push_back(V2::new(500.0, 560.0));
            e.ordered_via = 1;
        }
        command_phase(&mut w, 660.0);
        if pending {
            assert!(w.cmds[div].inbox.is_empty());
        } else {
            assert_eq!(w.cmds[div].inbox[0].order.kind, OrderKind::Hold);
        }
    }
}

#[test]
fn a_defeated_named_enemy_has_no_ground_to_reach() {
    use battlesim::{scenario::OrderKind, world::{Act, MState}};
    let (mut w, _) = point_attack(1);
    let fight = w.cmd_ix["fight"];
    w.els[w.cmds[w.cmd_ix["foe"]].elements[0]].state = MState::Gone;
    let e = &mut w.els[w.cmds[fight].elements[0]];
    e.pos.y = e.slot.y + 400.0;
    e.goal = e.pos;
    e.act = Act::Idle;
    w.t = 660.0;
    w.tick = (w.t / w.dt) as u64;
    w.leader_ai();
    assert_eq!(w.cmds[fight].inbox[0].order.kind, OrderKind::Hold);
}

#[test]
fn a_future_plan_or_lost_courier_does_not_hold_the_division() {
    for lost in [false, true] {
        let mut w = on_objective();
        let (wing, div) = (w.cmd_ix["wing"], w.cmd_ix["div"]);
        let issued = w.script[0].at_s;
        if lost {
            w.t = issued;
            w.run_script();
            w.cmds[wing].inbox[0].lost = true;
        }
        command_phase(&mut w, if lost { issued } else { issued - 60.0 });
        check_follow_up_delivery(&mut w, div);
    }
}

#[test]
fn an_older_undistributed_order_does_not_hold_a_newer_attack() {
    let mut w = on_objective();
    let (group, div) = (w.cmd_ix["group"], w.cmd_ix["div"]);
    let attack = w.cmds[div].order.as_ref().unwrap().spec.clone();
    w.t = w.script[0].at_s - 60.0;
    w.set_order(group, Default::default(), false);
    w.set_order(div, attack, true);
    let now = w.t;
    command_phase(&mut w, now);
    assert!(!w.cmds[group].order.as_ref().unwrap().distributed);
    check_follow_up_delivery(&mut w, div);
}

#[test]
fn a_new_attack_on_the_same_enemy_keeps_its_own_aim() {
    use battlesim::{geom::V2, scenario::{OrderKind, OrderSpec, Target}};

    for rider_first in [false, true] {
        let mut sc: serde_json::Value = serde_json::from_str(SCN).unwrap();
        sc["map"]["width"] = 2000.into();
        sc["oob"][1]["units"][0]["count"] = 2.into();
        let mut w = battlesim::World::from_json(&sc.to_string()).unwrap();
        w.tun.aim_k = 0.0; // isolate the near-part aim from the frontage adjustment
        let (div, foe) = (w.cmd_ix["div"], w.cmd_ix["foe"]);
        let (near, far) = (w.cmds[foe].elements[0], w.cmds[foe].elements[1]);
        w.els[near].pos = V2::new(800.0, 620.0);
        w.els[far].pos = V2::new(1600.0, 620.0);
        assert!(w.els[near].pos.dist(w.els[far].pos) > w.els[near].engage_r);
        let whole = w.cmd_centroid(foe).unwrap();
        w.execute_orders();
        command_phase(&mut w, 660.0);

        let rider = &w.cmds[div].inbox[0];
        assert!(!rider.lost && matches!(&rider.order.target, Some(Target::Named(t)) if t == "foe"));
        let (eta, follow_up) = (rider.eta, rider.objective_origin.unwrap());
        if rider_first {
            w.t = eta;
            w.process_inboxes();
            w.t = w.cmds[div].order.as_ref().unwrap().ready_t;
            w.execute_orders();
            let order = w.cmds[div].order.as_ref().unwrap();
            assert_eq!(order.origin, follow_up);
            assert!(order.target_pos.dist(w.els[near].pos) < 0.1);
        }

        // A fresh order names the whole command, even when the old rider
        // has been sent to the nearer body of that very same command.
        let attack = OrderSpec {
            kind: OrderKind::Attack, target: Some(Target::Named("foe".into())),
            immediate: true, ..Default::default()
        };
        w.send_order(Some(w.cmd_ix["gen"]), div, attack, String::new());
        w.execute_orders();
        let explicit = w.cmds[div].order.as_ref().unwrap();
        let (origin, first_aim) = (explicit.origin, explicit.target_pos);
        assert!(origin > follow_up);
        if !rider_first {
            w.t = eta;
            w.process_inboxes();
        }
        let order = w.cmds[div].order.as_ref().unwrap();
        assert_eq!(order.origin, origin);
        assert!(first_aim.dist(whole) < 0.1, "rider_first={rider_first}: {first_aim:?} vs {whole:?}");
        w.t = w.t.max(order.retarget_t);
        w.execute_orders();
        assert!(w.cmds[div].order.as_ref().unwrap().target_pos.dist(whole) < 0.1);
    }
}
