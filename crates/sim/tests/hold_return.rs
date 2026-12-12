//! Cowpens seed 3. A company returning after a pursuit can see a foe
//! beyond the line's ordered firing range. It still has a station to regain.
use battlesim::{
    scenario::{OrderKind, OrderSpec, Target},
    world::{Act, Mode},
    World,
};

fn company(foe: &str, distance: f32, advance: f32) -> World {
    let spec = r#"{
        "name":"Return to the line", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"07:00", "duration_h":0.25, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
            {"id":"line","name":"Line","side":"a","doctrine":{"preset":"continental_line"},
             "units":[{"type":"continental","men":97,"formation":"awi_line","facing":180,"at":[800,500]}],
             "initial":{"kind":"hold","immediate":true}},
            {"id":"foe","name":"Foe","side":"b",
             "units":[{"type":"FOE","men":97,"facing":0,"at":[800,1100]}],
             "initial":{"kind":"hold","immediate":true}}
        ]}"#.replace("FOE", foe);
    let mut w = World::from_json(&spec).unwrap();
    w.execute_orders();
    if advance > 0.0 {
        w.els[0].pos.y += advance;
        w.rejoin_order(0);
    }
    w.els[1].pos.y = w.els[0].pos.y + distance;
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].mode, Mode::Hold);
    assert_eq!(w.els[0].target, Some(1));
    w.decide();
    w
}

#[test]
fn returning_company_advances_toward_its_station_when_ordered_to_hold_fire() {
    let mut w = company("continental", 100.0, 530.0);
    assert!(!w.compute_fire(0).fired);
    assert_eq!(w.els[0].act, Act::Moving);
    let slot = w.els[0].slot;
    for _ in 0..20 {
        w.step();
    }
    assert!(w.els[0].pos.dist(slot) < 530.0);
}

#[test]
fn returning_company_halts_to_fire_on_a_close_threat() {
    let mut w = company("continental", 50.0, 530.0);
    assert_eq!(w.els[0].act, Act::Firing);
    assert!(w.compute_fire(0).fired);
    let pos = w.els[0].pos;
    w.movement_phase();
    assert_eq!(w.els[0].pos, pos);
}

#[test]
fn a_company_already_at_its_station_stays_there() {
    let mut w = company("continental", 100.0, 0.0);
    assert!(!w.compute_fire(0).fired);
    let pos = w.els[0].pos;
    w.movement_phase();
    assert_eq!(w.els[0].pos, pos);
}

#[test]
fn a_nearby_mounted_threat_overrides_the_ordered_volley_range() {
    let w = company("light_dragoon_awi", 100.0, 530.0);
    assert_eq!(w.els[0].act, Act::Firing);
    assert!(w.compute_fire(0).fired);
}

fn pending_attack(w: &mut World) -> f32 {
    let c = w.cmd_ix["line"];
    let attack = OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Pos([800.0, 1300.0])),
        ..Default::default()
    };
    w.set_order(c, attack, false);
    w.execute_orders();
    let order = w.cmds[c].order.as_ref().unwrap();
    assert!(!order.distributed && order.ready_t > w.t);
    order.ready_t
}

#[test]
fn the_company_returns_until_its_new_attack_order_arrives() {
    let mut w = company("continental", 100.0, 530.0);
    let slot = w.els[0].slot;
    let ready = pending_attack(&mut w);
    w.decide();
    assert_eq!(w.els[0].target, Some(1));
    assert_eq!(w.els[0].act, Act::Moving);
    for _ in 0..20 {
        w.step();
    }
    assert!(w.t < ready);
    assert_eq!(w.els[0].mode, Mode::Hold);
    assert_eq!(w.els[0].goal, slot);
    assert!(w.els[0].pos.dist(slot) < 530.0);

    w.t = ready;
    w.execute_orders();
    assert_eq!(w.els[0].mode, Mode::Attack);
    assert_eq!(w.els[0].order_t, ready);
    assert_ne!(w.els[0].slot, slot);
}

#[test]
fn a_pending_attack_does_not_turn_a_local_rally_into_a_hold_march() {
    let mut w = company("continental", 100.0, 530.0);
    let (slot, facing) = (w.els[0].slot, w.els[0].facing);
    w.apply_to_element(0, &OrderSpec { kind: OrderKind::Rally, ..Default::default() }, slot, facing);
    pending_attack(&mut w);
    w.decide();
    assert_eq!(w.els[0].mode, Mode::Rally);
    assert_eq!(w.els[0].act, Act::Firing);
}
