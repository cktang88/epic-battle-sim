//! A fresh rout can surrender when the nearest opponent bars the way home.
use battlesim::{geom::V2, world::MState, World};
use serde_json::json;

fn field() -> World {
    with_enemies(1)
}

fn with_enemies(count: usize) -> World {
    let scenario = json!({
        "name":"Blocked retreat","libraries":["ancient"],"era":"ancient",
        "start":"09:00","duration_h":1,"dt":2,"map":{"width":1000,"height":1000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"fug","name":"Fugitives","side":"a","units":[
                {"type":"roman_legionary","men":100,"at":[500,500],"facing":0}]},
            {"id":"foe","name":"Line","side":"b","units":[
                {"type":"roman_legionary","men":100,"count":count,"at":[500,530],"facing":0}]}
        ]
    });
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    // Same low draw as surrender_contact, with the normal hazard and time step.
    w.seed = 12788;
    w.tick = 60;
    w.t = 120.0;
    w.els[0].state = MState::Routing;
    w.els[0].rout_t = w.t;
    w.els[1].width = 80.0;
    w.els[1].depth = 8.0;
    w
}

fn check(w: &mut World, expected: MState) {
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].nearest_enemy.unwrap().0, 1);
    w.surrender_phase();
    assert_eq!(w.els[0].state, expected);
}

#[test]
fn nearest_line_must_close_both_obliques() {
    check(&mut field(), MState::Surrendered);
    for shift in [-18.0, 18.0] {
        // The centre ray still crosses the ranks. One 45-degree ray misses.
        let mut w = field();
        w.els[1].pos.x += shift;
        check(&mut w, MState::Routing);
    }
    // A shorter line turned end-on leaves space on both sides.
    let mut w = field();
    w.els[1].width = 40.0;
    w.els[1].facing = std::f32::consts::FRAC_PI_2;
    check(&mut w, MState::Routing);
}

#[test]
fn proximity_and_strength_still_matter() {
    let mut w = field();
    w.els[1].men = 39.0;
    check(&mut w, MState::Routing);
    let mut w = field();
    w.els[1].pos.y = 570.0;
    w.els[1].width = 160.0;
    check(&mut w, MState::Routing);
}

#[test]
fn flight_and_surrender_use_the_same_refuge() {
    let north = (V2::new(500.0, 250.0), 50.0, false);
    let south = (V2::new(500.0, 750.0), 50.0, false);
    let mut w = field();
    w.sides[0].refuge = Some(north);
    check(&mut w, MState::Routing);
    w.movement_phase();
    assert!(w.els[0].pos.y < 500.0);

    let mut w = field();
    w.sides[0].refuge = Some(north);
    let cmd = w.els[0].cmd;
    w.cmds[cmd].refuge = Some(south);
    check(&mut w, MState::Surrendered);

    // The fugitives enter camp after 10 m, before the enemy line at 26 m.
    let mut w = field();
    w.tun.refuge_safe_k = 1.0;
    w.sides[0].refuge = Some((V2::new(500.0, 560.0), 50.0, false));
    check(&mut w, MState::Routing);
}

#[test]
fn safe_camp_can_be_reached_on_an_oblique_even_if_the_direct_way_is_blocked() {
    let mut w = field();
    w.tun.refuge_safe_k = 1.0;
    w.sides[0].refuge = Some((V2::new(500., 560.), 50., false));
    // The middle ray hits the line before camp. The right oblique reaches
    // safety at 16 m and would not cross the line until 27 m.
    w.els[1].pos.y = 514.;
    w.els[1].facing = 26.565_f32.to_radians();
    check(&mut w, MState::Routing);
}

#[test]
fn second_enemy_beyond_safe_camp_cannot_block_entry() {
    let mut w = with_enemies(2);
    w.tun.refuge_safe_k = 1.0;
    w.sides[0].refuge = Some((V2::new(560., 500.), 50., false));
    w.els[1].pos = V2::new(485., 500.);
    w.els[2].pos = V2::new(530., 490.);
    for e in &mut w.els[1..] {
        e.width = 8.;
        e.depth = 8.;
    }
    check(&mut w, MState::Routing);
}
