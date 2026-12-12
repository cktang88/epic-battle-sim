//! A surrender is a disposition of the surviving men, separate from the
//! preceding combat losses. Preserve the cause ledger for actual combat.
use battlesim::{
    combat::Cause,
    geom::V2,
    scenario::{OrderKind, OrderSpec},
    world::MState,
    World,
};

const LINE: &str = include_str!("../../../scenarios/tests/close_interval.json");

#[test]
fn an_order_takes_survivors_alive_once() {
    let mut w = World::from_json(LINE).unwrap();
    w.casualties(0, 10.0, Cause::Melee, 0.0);
    let before = w.els[0].clone();
    let order = OrderSpec { kind: OrderKind::Surrender, ..Default::default() };
    for _ in 0..2 {
        w.apply_to_element(0, &order, before.pos, before.facing);
    }
    assert_eq!(w.els[0].state, MState::Surrendered);
    assert_eq!(w.els[0].killed, before.killed);
    assert_eq!(w.sides[0].surrender_killed, 0.0);
    assert_eq!(w.sides[0].surrender_captured, before.men);
    assert_eq!(w.cas_cause[0].iter().sum::<f32>(), 10.0);
}

#[test]
fn surrender_deaths_and_captures_reconcile_without_combat_hits() {
    let mut w = World::from_json(LINE).unwrap();
    let foe = w.els.len() - 1;
    w.els[foe].pos = w.els[0].pos + V2::new(0.0, -10.0);
    w.els[0].state = MState::Routing;
    w.els[0].fatigue = 1.0;
    w.els[0].contacts.push((foe as u32, 0));
    let men = w.els[0].men;
    w.rebuild_grid();
    // Exercise only the surrender phase with a trapped, exhausted body.
    for tick in 1..=600 {
        w.tick = tick;
        w.t = 60.0 + tick as f32 * w.dt;
        w.surrender_phase();
        if w.els[0].state == MState::Surrendered {
            break;
        }
    }
    assert_eq!(w.els[0].state, MState::Surrendered);
    let s = &w.sides[0];
    assert!(s.surrender_killed > 0.0 && s.surrender_captured > 0.0);
    assert!((s.surrender_killed + s.surrender_captured - men).abs() < 0.001);
    assert_eq!(s.surrender_killed, w.summary().sides[0].killed);
    assert_eq!(s.surrender_captured, w.summary().sides[0].captured);
    assert_eq!(w.cas_cause[0].iter().sum::<f32>(), 0.0);
}
