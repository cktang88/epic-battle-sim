//! Surrender accounts for the remaining men once, separately from earlier
//! combat losses, including men already captured in pursuit.
use battlesim::{
    combat::Cause,
    geom::V2,
    scenario::{Era, OrderKind, OrderSpec},
    world::MState,
    World,
};

const LINE: &str = include_str!("../../../scenarios/tests/close_interval.json");

fn spent_line(era: Era) -> World {
    let mut w = World::from_json(LINE).unwrap();
    // Hold the bodies and geometry fixed while varying the era rule.
    w.era = era;
    // Body 0's surrender draw is 0.00000578, below every era's hazard here.
    w.seed = 12788;
    w.tick = 60;
    w.t = 120.0;
    w.casualties(0, 10.0, Cause::Melee, 0.0);
    w.casualties(0, 20.0, Cause::Pursuit, 0.0);
    assert!(w.els[0].killed > 0.0 && w.els[0].wounded > 0.0 && w.els[0].captured > 0.0);
    assert_eq!(w.els[0].surrendered, 0.0);
    assert_eq!(w.sides[0].surrender_captured, 0.0);

    let foe = w.els.len() - 1;
    w.els[foe].pos = w.els[0].pos + V2::new(0.0, -10.0);
    w.els[0].state = MState::Routing;
    w.els[0].rout_t = 0.0;
    w.els[0].fatigue = 1.0;
    w.els[0].contacts.push((foe as u32, 0));
    w.rebuild_grid();
    w
}

#[test]
fn surrender_cannot_take_an_absent_unit_prisoner() {
    let mut w = World::from_json(LINE).unwrap();
    w.els[0].present = false;
    let before = w.els[0].clone();
    w.t = 60.0;
    let order = OrderSpec { kind: OrderKind::Surrender, ..Default::default() };
    w.apply_to_element(0, &order, before.pos, before.facing);
    let e = &w.els[0];
    assert_eq!((e.state, e.men, e.order_t), (before.state, before.men, before.order_t));
    assert_eq!((e.surrendered, e.captured, w.sides[0].surrender_captured), (0.0, 0.0, 0.0));
    assert!(w.events.iter().all(|ev| ev.kind != "surrender"));
}

#[test]
fn ordered_and_spontaneous_surrender_take_every_survivor_once_in_every_era() {
    for era in [Era::Ancient, Era::Medieval, Era::EarlyModern, Era::Napoleonic, Era::Acw] {
        for order_first in [true, false] {
            let mut w = spent_line(era);
            let before = w.els[0].clone();
            let causes = w.cas_cause.clone();
            let order = OrderSpec { kind: OrderKind::Surrender, ..Default::default() };
            if order_first {
                w.apply_to_element(0, &order, before.pos, before.facing);
            } else {
                w.surrender_phase();
            }
            assert_eq!(w.els[0].state, MState::Surrendered, "{era:?}, order_first={order_first}");
            let events = w.events.len();
            // Repeat both paths, including another survey of the same contacts.
            w.surrender_phase();
            w.apply_to_element(0, &order, before.pos, before.facing);
            w.surrender_phase();

            assert_eq!(w.events.len(), events, "duplicate surrender event");
            let e = &w.els[0];
            assert_eq!(e.state, MState::Surrendered);
            assert_eq!(e.men, 0.0);
            assert_eq!(e.surrendered, before.men);
            assert_eq!(e.captured, before.captured + before.men);
            assert_eq!((e.killed, e.wounded), (before.killed, before.wounded));
            assert_eq!(w.sides[0].surrender_killed, 0.0);
            assert_eq!(w.sides[0].surrender_captured, before.men);
            assert_eq!(w.sides[1].surrender_captured, 0.0);
            assert_eq!(w.cas_cause, causes);
            let summary = w.summary();
            let side = &summary.sides[0];
            assert_eq!(side.captured, e.captured);
            assert_eq!((side.killed, side.wounded), (before.killed, before.wounded));
            assert!((side.killed + side.wounded + side.captured - before.men0).abs() < 0.001);
        }
    }
}

#[test]
fn a_later_command_surrender_adds_only_bodies_still_in_the_line() {
    let mut w = spent_line(Era::Ancient);
    let cmd = w.els[0].cmd;
    let survivors: f32 = w.cmds[cmd].elements.iter().map(|&i| w.els[i].men).sum();
    let already_captured = w.els[0].captured;
    w.surrender_phase();
    assert_eq!(w.els[0].state, MState::Surrendered);
    assert!(w.sides[0].surrender_captured < survivors);
    for _ in 0..2 {
        let order = OrderSpec { kind: OrderKind::Surrender, ..Default::default() };
        w.set_order(cmd, order, true);
        w.execute_orders();
        assert!(w.cmds[cmd].elements.iter().all(|&i| w.els[i].state == MState::Surrendered));
        assert_eq!(w.sides[0].surrender_captured, survivors);
        assert_eq!(w.sides[0].surrender_killed, 0.0);
        assert!((w.summary().sides[0].captured - survivors - already_captured).abs() < 0.001);
    }
}
