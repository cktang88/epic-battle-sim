//! Tracking a moving objective must preserve a timed escape from nearby formed foot.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::{Act, Mode},
    World,
};

fn evading(kind: OrderKind) -> World {
    let mut w = World::from_json(r#"{
        "name":"Moving objective", "libraries":["ancient"], "era":"ancient", "dt":2,
        "start":"08:00", "duration_h":1, "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
          {"id":"light","name":"Light foot","side":"a",
           "units":[{"type":"greek_light","name":"Light","men":200,"formation":"deep_mass",
                     "at":[1000,1300],"facing":0,"ranks":20}]},
          {"id":"line","name":"Line","side":"b",
           "units":[{"type":"greek_hoplite","name":"Line","men":200,"formation":"hoplite_phalanx",
                     "at":[1000,1240],"facing":180,"ranks":8}]},
          {"id":"ally","name":"Ally","side":"a",
           "units":[{"type":"greek_hoplite","name":"Ally","men":200,"formation":"hoplite_phalanx",
                     "at":[1030,1240],"facing":0,"ranks":8}]}
        ]
    }"#).unwrap();
    let order = OrderSpec { kind, target: Some(Target::Named("line".into())), ..Default::default() };
    w.set_order(w.els[0].cmd, order, true);
    w.execute_orders();
    // A flank engagement occupies the nearby enemy. This triggers timed
    // evasion and leaves the separate retirement-through-a-line rule idle.
    w.els[2].pos.x = w.els[1].pos.x + 0.5 * (w.els[1].width + w.els[2].width) + 1.0;
    w.t = w.cmds[w.els[0].cmd].order.as_ref().unwrap().retarget_t - w.dt;
    w.tick = (w.t / w.dt) as u64;
    w.tun.perceive_every = 1;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let e = &w.els[0];
    assert_eq!(e.act, Act::Evading);
    assert!(e.skirm_back.is_none());
    assert!(e.evade_left > w.dt && e.goal.y > e.pos.y);
    w
}

#[test]
fn tracking_updates_the_slot_without_reversing_the_escape() {
    let mut w = evading(OrderKind::Attack);
    let escape = w.els[0].goal;
    let old_slot = w.els[0].slot;
    let start = w.els[0].pos;
    w.els[1].pos = V2::new(1200.0, 200.0);
    w.step();
    let slot = w.els[0].slot;
    assert!(slot.dist(old_slot) > 500.0 && slot.y < w.els[0].pos.y);
    assert_eq!(w.els[0].act, Act::Evading);
    assert_eq!(w.els[0].goal, escape);
    assert!(w.els[0].pos.dist(escape) < start.dist(escape));

    // The updated objective takes over when the evasion timer runs out.
    w.els[0].evade_left = w.dt;
    w.decide();
    assert_eq!(w.els[0].act, Act::Moving);
    assert_eq!(w.els[0].goal, slot);

    w.t = w.cmds[w.els[0].cmd].order.as_ref().unwrap().retarget_t;
    w.els[1].pos.x += 100.0;
    w.execute_orders();
    assert_ne!(w.els[0].slot, slot);
    assert_eq!(w.els[0].goal, w.els[0].slot);
}

#[test]
fn a_new_order_still_redirects_an_evading_body() {
    let mut w = evading(OrderKind::Attack);
    let order = OrderSpec { kind: OrderKind::Withdraw, target: Some(Target::Pos([1300.0, 1500.0])), ..Default::default() };
    w.set_order(w.els[0].cmd, order, true);
    w.execute_orders();
    assert_eq!(w.els[0].mode, Mode::Withdraw);
    assert_eq!(w.els[0].goal, V2::new(1300.0, 1500.0));
}

#[test]
fn shadow_keeps_tracking_its_moving_station() {
    let mut w = evading(OrderKind::Shadow);
    let escape = w.els[0].goal;
    w.els[1].pos.y -= 500.0;
    w.t += w.dt;
    w.execute_orders();
    assert_eq!(w.els[0].mode, Mode::Move);
    assert_ne!(w.els[0].goal, escape);
    assert_eq!(w.els[0].goal, w.els[0].slot);
}
