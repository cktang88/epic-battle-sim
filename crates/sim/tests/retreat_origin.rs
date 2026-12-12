//! An army break can issue Withdraw while every recipient is routing.
//! A rallied body must resume that order along the army's retreat bearing.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::{MState, Mode},
    World,
};

const LEVY: &str = include_str!("../../../scenarios/tests/withdraw_no_pursuit.json");
const WINGS: &str = include_str!("../../../scenarios/tests/break_news_far_wing.json");

fn routed(src: &str, word: bool) -> World {
    let mut w = World::from_json(src).unwrap();
    w.tun.break_word_k = if word { 1.0 } else { 0.0 };
    // Just before the final 30-second check of sustained collapse.
    w.t = 180.0;
    w.tick = 90;
    w.sides[1].break_pressure_s = 150.0;
    for e in w.els.iter_mut().filter(|e| e.side == 1) {
        e.state = MState::Routing;
        e.rout_t = 2.0;
        e.routs = 1;
        e.morale = 0.1;
    }
    w
}

fn destination(order: &OrderSpec) -> V2 {
    assert_eq!(order.kind, OrderKind::Withdraw);
    let Some(Target::Pos([x, y])) = &order.target else { panic!("missing retreat position") };
    V2::new(*x, *y)
}

fn dispatch(w: &World, c: usize) -> V2 {
    let msg = w.cmds[c].inbox.iter().find(|m| m.order.kind == OrderKind::Withdraw).unwrap();
    assert!(msg.eta > w.t);
    destination(&msg.order)
}

#[test]
fn independent_commands_keep_the_camp_destination_with_or_without_a_courier() {
    for word in [true, false] {
        let mut w = routed(LEVY, word);
        let c = w.cmd_ix["levy"];
        let camp = V2::new(1200.0, 1800.0);
        w.tun.refuge_safe_k = 1.0;
        w.sides[1].refuge = Some((camp, 120.0, false));
        w.army_phase();
        assert!(w.sides[1].broken);
        let spec = &w.cmds[c].order.as_ref().unwrap().spec;
        assert!(destination(spec).dist(camp) < 0.1);
        assert!(spec.retreat_offset.is_none());
    }
}

#[test]
fn routed_levy_resumes_due_south_after_rally() {
    for word in [true, false] {
        let mut w = routed(LEVY, word);
        let c = w.cmd_ix["levy"];
        let i = w.cmds[c].elements[0];
        // In the recorded case the levy had already run about 400 m.
        w.els[i].pos = V2::new(1698.0, 1339.0);
        assert!(w.cmd_centroid(c).is_none());
        w.army_phase();
        assert!(w.sides[1].broken);
        let expected = V2::new(1698.0, 4339.0);
        assert!(destination(&w.cmds[c].order.as_ref().unwrap().spec).dist(expected) < 0.1);
        w.execute_orders();
        // The levy runs farther south before rallying, then takes up its saved station.
        w.els[i].pos.y += 142.0;
        w.els[i].goal = w.els[i].pos;
        w.els[i].mode = Mode::Rally;
        w.els[i].state = MState::Shaken;
        w.t += 300.0;
        w.rejoin_order(i);
        assert_eq!(w.els[i].mode, Mode::Withdraw);
        assert!(w.els[i].goal.dist(expected) < 0.1);
    }
}

#[test]
fn courier_uses_present_strength_per_wing_when_no_one_is_fighting() {
    let mut w = routed(WINGS, true);
    let (near, far) = (w.cmd_ix["snear"], w.cmd_ix["sfar"]);
    let (a, b) = (w.cmds[near].elements[0], w.cmds[near].elements[1]);
    let (here, away) = (w.cmds[far].elements[0], w.cmds[far].elements[1]);
    w.els[a].men = 120.0;
    w.els[b].men = 240.0;
    w.els[away].present = false;
    let centre = (w.els[a].pos + w.els[b].pos * 2.0) * (1.0 / 3.0);
    let south = V2::new(0.0, 3000.0);
    w.army_phase();
    assert!(w.sides[1].broken);
    assert!(dispatch(&w, near).dist(centre + south) < 0.1);
    assert!(dispatch(&w, far).dist(w.els[here].pos + south) < 0.1);
    assert!(w.cmd_centroid(far).is_none());
}

#[test]
fn fighting_centre_and_safe_refuge_still_take_precedence() {
    let mut w = routed(WINGS, true);
    let (near, far) = (w.cmd_ix["snear"], w.cmd_ix["sfar"]);
    let i = w.cmds[far].elements[0];
    w.els[i].state = MState::Steady;
    w.els[i].morale = 0.8;
    w.tun.refuge_safe_k = 1.0;
    let camp = V2::new(880.0, 1850.0);
    w.cmds[near].refuge = Some((camp, 80.0, false));
    w.army_phase();
    assert!(w.sides[1].broken);
    assert!(dispatch(&w, near).dist(camp) < 0.1);
    assert!(dispatch(&w, far).dist(w.els[i].pos + V2::new(0.0, 3000.0)) < 0.1);
}

#[test]
fn a_wing_away_pursuing_receives_the_retreat_when_it_returns() {
    for word in [true, false] {
        let mut w = routed(WINGS, word);
        let c = w.cmd_ix["sfar"];
        let wing = w.cmds[c].elements.clone();
        for &i in &wing {
            let e = &mut w.els[i];
            e.state = MState::Steady;
            e.morale = 0.9;
            e.routs = 0;
            e.rout_t = 0.0;
        }
        let attack = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Pos([5600.0, 50.0])), ..Default::default() };
        w.set_order(c, attack, true);
        w.execute_orders();
        let return_at = 3000.0;
        for &i in &wing {
            assert_eq!(w.els[i].mode, Mode::Attack);
            w.els[i].present = false;
            w.els[i].off_until = return_at;
        }
        w.army_phase();
        assert!(w.sides[1].broken);
        assert!(w.cmd_centroid(c).is_none());
        if word {
            let p = dispatch(&w, c);
            assert!(p.dist(V2::new(5600.0, 3900.0)) < 0.1);
            // Neither acceptance nor distribution should be telepathic.
            assert_eq!(w.cmds[c].order.as_ref().unwrap().spec.kind, OrderKind::Attack);
            w.t = w.cmds[c].inbox.iter().find(|m| m.order.kind == OrderKind::Withdraw).unwrap().eta;
            w.process_inboxes();
            w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
        }
        w.execute_orders();
        assert_eq!(w.cmds[c].order.as_ref().unwrap().spec.kind, OrderKind::Withdraw);
        for &i in &wing {
            assert!(!w.els[i].present);
            assert_eq!(w.els[i].mode, Mode::Attack);
        }
        assert!(w.t < return_at);
        w.t = return_at;
        w.rebuild_grid();
        w.movement_phase();
        for i in wing {
            let e = &w.els[i];
            assert!(e.present);
            assert_eq!(e.mode, Mode::Withdraw);
            assert!((e.goal.x - e.pos.x).abs() < 2.0);
            assert!((e.goal.y - 3900.0).abs() < 0.1, "stale station {:?}", e.goal);
        }
    }
}

#[test]
fn a_detached_pursuer_gets_an_absolute_refuge_or_its_replacement() {
    for replace in [false, true] {
        let mut w = routed(WINGS, false);
        let c = w.cmd_ix["sfar"];
        let i = w.cmds[c].elements[0];
        let camp = V2::new(4800.0, 2200.0);
        w.tun.refuge_safe_k = 1.0;
        w.cmds[c].refuge = Some((camp, 80.0, false));
        let rider = &mut w.els[i];
        rider.state = MState::Steady;
        rider.routs = 0;
        rider.rout_t = 0.0;
        rider.present = false;
        rider.off_until = 3000.0;
        w.army_phase();
        assert!(w.sides[1].broken);
        w.execute_orders();
        assert_eq!(w.els[i].slot, camp);
        let replacement = V2::new(5000.0, 650.0);
        if replace {
            let order = OrderSpec {
                kind: OrderKind::Move, target: Some(Target::Pos([replacement.x, replacement.y])),
                ..Default::default()
            };
            w.set_order(c, order, true);
            w.execute_orders();
        }
        w.t = 3000.0;
        w.rebuild_grid();
        w.movement_phase();
        let e = &w.els[i];
        assert!(e.present);
        assert_eq!(e.goal, if replace { replacement } else { camp });
        assert_eq!(e.mode, if replace { Mode::Move } else { Mode::Withdraw });
    }
}

#[test]
fn empty_wing_needs_an_entry_point_to_receive_a_directional_order() {
    for entry in [None, Some(V2::new(5300.0, 2200.0))] {
        let mut w = routed(WINGS, true);
        let c = w.cmd_ix["sfar"];
        for &i in &w.cmds[c].elements {
            w.els[i].present = false;
        }
        w.cmds[c].entry = entry;
        w.army_phase();
        assert!(w.sides[1].broken);
        if let Some(p) = entry {
            assert!(dispatch(&w, c).dist(p + V2::new(0.0, 3000.0)) < 0.1);
        } else {
            assert!(w.cmds[c].inbox.iter().all(|m| m.order.kind != OrderKind::Withdraw));
        }
    }
}
