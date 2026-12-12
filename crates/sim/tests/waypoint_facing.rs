//! Cannae's recalled horse had to ride south to a waypoint before turning
//! north. A queue at that waypoint repeatedly halted and resumed.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::Act,
    World,
};

fn column(kind: OrderKind, target: [f32; 2], via: Vec<[f32; 2]>) -> World {
    let mut w = World::from_json(r#"{
        "name":"Cavalry queue", "libraries":["ancient"], "era":"ancient", "dt":2,
        "start":"08:00", "duration_h":0.25, "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
          {"id":"horse","name":"Horse","side":"a",
           "units":[{"type":"carthaginian_heavy_cav","men":500,"formation":"cav_line",
                     "at":[1000,900],"facing":180,"ranks":18}]},
          {"id":"ahead","name":"Friend","side":"a",
           "units":[{"type":"carthaginian_heavy_cav","men":500,"formation":"cav_line",
                     "at":[1000,956],"facing":180,"ranks":18}]},
          {"id":"enemy","name":"Enemy","side":"b",
           "units":[{"type":"roman_cav","men":500,"formation":"cav_line",
                     "at":[1000,100],"facing":180,"ranks":18}]}
        ]
    }"#).unwrap();
    w.set_order(w.els[0].cmd, OrderSpec {
        kind,
        target: Some(Target::Pos(target)),
        via,
        facing: Some(0.0),
        ..Default::default()
    }, true);
    w.execute_orders();
    w
}

fn halt(w: &mut World) {
    // Move reaches the support halt after thirty seconds of obstruction.
    w.els[0].march_byfr = 30.;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    assert!(w.els[0].sup_hold);
    assert_eq!(w.els[0].act, Act::Idle);
}

#[test]
fn a_halt_on_an_intermediate_leg_keeps_the_marching_front() {
    for kind in [OrderKind::Attack, OrderKind::Move] {
        let mut w = column(kind, [1000., 300.], vec![[1000., 1150.]]);
        halt(&mut w);
        w.movement_phase();
        assert!(w.els[0].facing.cos() < -0.99);
        assert_eq!(w.els[0].goal_facing, 0.);
        assert_eq!(w.els[0].via.front(), Some(&V2::new(1000., 1150.)));

        // The friend starts moving again. Follow the same leg without an
        // about-face or its cohesion cost.
        w.els[1].vel = V2::new(0., 3.);
        w.decide();
        assert!(!w.els[0].sup_hold);
        assert_eq!(w.els[0].act, Act::Moving);
        let cohesion = w.els[0].cohesion;
        w.movement_phase();
        assert!(w.els[0].facing.cos() < -0.99);
        assert_eq!(w.els[0].cohesion, cohesion);
    }
}

#[test]
fn the_final_station_and_an_ordinary_support_halt_use_the_ordered_front() {
    for kind in [OrderKind::Attack, OrderKind::Move] {
        let mut w = column(kind, [1000., 900.], vec![[1000., 1150.]]);
        halt(&mut w);
        w.movement_phase();
        // Isolate arrival back at the starting point with the leg completed.
        w.els[0].via.clear();
        w.decide();
        assert!(!w.els[0].sup_hold);
        w.movement_phase();
        assert!(w.els[0].facing.cos() > 0.99);

        let mut w = column(kind, [1000., 1150.], vec![]);
        halt(&mut w);
        w.movement_phase();
        assert!(w.els[0].facing.cos() > 0.99);
    }
}

#[test]
fn a_closing_enemy_can_turn_a_halted_column_even_onto_its_final_axis() {
    let mut w = column(OrderKind::Move, [1000., 300.], vec![[1000., 1150.]]);
    w.els[2].pos = V2::new(1000., 760.);
    w.els[2].vel = V2::new(0., 6.);
    halt(&mut w);
    assert!(w.els[0].face_saved.is_some());
    w.movement_phase();
    assert!(w.els[0].facing.cos() > 0.99);
}

#[test]
fn a_distinct_local_facing_still_overrides_the_march() {
    let mut w = column(OrderKind::Attack, [1000., 300.], vec![[1000., 1150.]]);
    halt(&mut w);
    w.els[0].goal_facing = 15f32.to_radians();
    w.movement_phase();
    assert!(w.els[0].facing.cos() > 0.99);
}

#[test]
fn a_local_detour_does_not_replace_the_ordered_front() {
    for kind in [OrderKind::Attack, OrderKind::Move] {
        for via in [vec![], vec![[1000., 1300.]]] {
            let mut w = column(kind, [1000., 300.], via);
            // round_flank inserts an extra point ahead of any ordered legs.
            w.els[0].via.push_front(V2::new(1000., 1150.));
            halt(&mut w);
            w.movement_phase();
            assert!(w.els[0].facing.cos() > 0.99);
        }
    }
}

#[test]
fn clearing_a_detour_and_passing_an_ordered_point_preserve_the_next_leg() {
    let mut w = column(OrderKind::Move, [1000., 300.], vec![[1000., 900.], [1000., 1150.]]);
    // Pass a local point under the footprint, then an ordered one at the centre.
    w.els[0].via.push_front(V2::new(1000., 910.));
    w.els[0].act = Act::Moving;
    w.rebuild_grid();
    w.movement_phase();
    assert_eq!(w.els[0].via.len(), 2);
    w.movement_phase();
    assert_eq!(w.els[0].via.len(), 1);
    halt(&mut w);
    w.movement_phase();
    assert!(w.els[0].facing.cos() < -0.99);
}

#[test]
fn a_replacement_changes_the_route_only_on_distribution() {
    let mut w = column(OrderKind::Move, [1000., 300.], vec![[1000., 1150.]]);
    let c = w.els[0].cmd;
    w.set_order(c, OrderSpec {
        kind: OrderKind::Move,
        target: Some(Target::Pos([1000., 1150.])),
        facing: Some(0.0),
        ..Default::default()
    }, false);
    let ready = w.cmds[c].order.as_ref().unwrap().ready_t;
    // Compare consecutive ticks so a long halt cannot start a fresh detour.
    assert!(ready > w.t + w.dt);
    w.t = ready - w.dt;
    w.execute_orders();
    halt(&mut w);
    w.movement_phase();
    assert!(w.els[0].facing.cos() < -0.99);
    w.t = ready;
    w.execute_orders();
    assert!(w.els[0].via.is_empty());
    halt(&mut w);
    w.movement_phase();
    assert!(w.els[0].facing.cos() > 0.99);
}
