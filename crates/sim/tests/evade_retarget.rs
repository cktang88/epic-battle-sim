//! Tracking a moving objective must preserve a timed escape from nearby formed troops.
use battlesim::{
    geom::V2,
    scenario::{AttackStyle, OrderKind, OrderSpec, Target},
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
fn a_delivered_order_to_close_supersedes_automatic_evasion_for_that_order_only() {
    let mut w = evading(OrderKind::Attack);
    let c = w.els[0].cmd;
    let order = |style| OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Named("line".into())),
        style,
        ..Default::default()
    };
    w.set_order(c, order(Some(AttackStyle::Shock)), true);
    assert!(w.els[0].evade_left > 0.0, "the order has not reached the body yet");
    w.execute_orders();
    w.decide();
    assert_eq!(w.els[0].evade_left, 0.0);
    assert_eq!(w.els[0].style, AttackStyle::Shock);
    assert_eq!(w.els[0].charge, Some(1));
    w.set_order(c, order(None), true);
    w.execute_orders();
    w.decide();
    assert_eq!(w.els[0].style, AttackStyle::Skirmish);
    assert_eq!(w.els[0].act, Act::Evading);
    assert!(w.els[0].evade_left > 0.0);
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
fn a_new_attack_keeps_the_live_escape_and_installs_the_next_station() {
    let mut w = evading(OrderKind::Attack);
    let escape = w.els[0].goal;
    let start = w.els[0].pos;
    let order = OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Pos([1200.0, 300.0])),
        ..Default::default()
    };
    w.set_order(w.els[0].cmd, order, true);
    w.execute_orders();
    assert!(w.els[0].slot.y < start.y);
    assert_eq!(w.els[0].goal, escape);
    w.step();
    assert!(w.els[0].pos.dist(escape) < start.dist(escape));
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

#[test]
fn mounted_attack_resumes_after_the_timed_escape() {
    check_mounted_escape(false);
}

#[test]
fn a_fresh_mounted_attack_does_not_redirect_the_escape_toward_the_enemy() {
    check_mounted_escape(true);
}

fn check_mounted_escape(replace: bool) {
    // One body from each of Cannae's opposing cavalry wings, using their
    // actual formations and ranks. Only the Numidians have an attack order
    // so that the allied horse can halt and let the escape expire.
    let mut w = World::from_json(r#"{
        "name":"Mounted retarget", "libraries":["ancient"], "era":"ancient", "dt":2,
        "start":"08:00", "duration_h":1, "map":{"width":3000,"height":3000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
          {"id":"car_cav_r","name":"Numidians","side":"a",
           "units":[{"type":"numidian_cav","name":"Numidian horse","men":500,"formation":"cav_loose",
                     "at":[1500,1500],"facing":0,"ranks":18,"experience":0.9,"motivation":0.5,"rest":0.8}]},
          {"id":"rom_cav_l","name":"Allies","side":"b",
           "units":[{"type":"roman_cav","name":"Allied horse","men":530,"formation":"cav_line",
                     "at":[1500,900],"facing":180,"ranks":18,"quality":0.47,"discipline":0.5,"experience":0.35,"rest":0.7}]}
        ]
    }"#).unwrap();
    assert!(w.jav_horse_kind(0));
    let cmd = w.els[0].cmd;
    w.set_order(cmd, OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Named("rom_cav_l".into())),
        pursue: Some(true),
        ..Default::default()
    }, true);
    w.execute_orders();
    let old_slot = w.els[0].slot;
    let start = w.els[0].pos;
    // The allies have closed to a 35 m gap on the last full perception
    // tick before the attack order refreshes. No melee or forced timer.
    let refresh = w.cmds[cmd].order.as_ref().unwrap().retarget_t;
    let every = w.tun.perceive_every.max(1) as u64;
    w.tick = ((refresh / w.dt) as u64 - 1) / every * every;
    w.t = w.tick as f32 * w.dt;
    w.els[1].pos.y = start.y - 0.5 * (w.els[0].depth + w.els[1].depth) - 35.0;
    w.els[1].slot = w.els[1].pos;
    w.els[1].goal = w.els[1].pos;
    w.els[1].vel = V2::new(0.0, 5.0);
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let escape = w.els[0].goal;
    let duration = w.els[0].evade_left;
    assert_eq!(w.els[0].act, Act::Evading);
    assert!(escape.y > start.y && duration > refresh - w.t);

    if replace {
        w.set_order(cmd, OrderSpec {
            kind: OrderKind::Attack,
            target: Some(Target::Named("rom_cav_l".into())),
            ..Default::default()
        }, true);
        w.execute_orders();
        assert_eq!(w.els[0].goal, escape);
        assert_ne!(w.els[0].slot, old_slot);
    }

    let ticks = (duration / w.dt).ceil() as usize;
    for _ in 1..ticks {
        w.step();
        assert_eq!(w.els[0].act, Act::Evading);
        assert_eq!(w.els[0].goal, escape);
    }
    let slot = w.els[0].slot;
    assert!(slot.y > old_slot.y && slot.y < start.y);
    assert!(slot.dist(w.els[1].pos) < 1.0);
    assert!(w.els[0].pos.dist(escape) < start.dist(escape));
    let before_return = w.els[0].pos.dist(slot);
    w.step();
    assert_eq!(w.els[0].evade_left, 0.0);
    assert_eq!(w.els[0].act, Act::Moving);
    assert!(w.els[0].goal.dist(slot) < 1.0);
    w.step();
    assert!(w.els[0].pos.dist(slot) < before_return);
}
