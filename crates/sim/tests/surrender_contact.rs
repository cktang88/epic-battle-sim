//! Perception records geometric contact before combat and morale can break either side.
//! A fleeing enemy stays on that list for pursuit but cannot take a surrender.
use battlesim::{world::MState, World};
use serde_json::json;

const FOOT: &str = "roman_legionary";

// Body 1 touches the subject's front. Other enemies supply real nearby strength.
fn field(unit: &str, reserves: &[[i32; 2]]) -> World {
    let mut foes = vec![json!({"type":FOOT,"men":100,"at":[500,400],"facing":180})];
    for at in reserves {
        foes.push(json!({"type":FOOT,"men":100,"at":at,"facing":180}));
    }
    let spec = json!({
        "name":"Surrender contacts","libraries":["ancient"],"era":"ancient",
        "start":"09:00","duration_h":1,"dt":2,"map":{"width":1000,"height":1000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"subject","name":"Subject","side":"a","units":[
                {"type":unit,"men":100,"at":[500,500],"facing":0}]},
            {"id":"foes","name":"Foes","side":"b","units":foes}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    // First surrender draw for body 0 on this tick is 0.00000578. Every
    // eligible control below surrenders without changing the hazard or dt.
    w.seed = 12788;
    w.tick = 60;
    w.t = 120.0;
    let separation = (w.els[0].depth + w.els[1].depth) * 0.5 + 1.0;
    w.els[1].pos.y = 500.0 - separation;
    w.els[0].state = MState::Routing;
    w.els[0].rout_t = 0.0;
    w
}

fn survey(w: &mut World, count: usize) {
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].contacts.len(), count);
    assert!(w.els[0].contacts.iter().any(|&(j, _)| j == 1));
}

fn check(mut w: World, state: MState) {
    let contacts = w.els[0].contacts.clone();
    w.surrender_phase();
    let e = &w.els[0];
    assert_eq!(e.contacts, contacts, "keep raw contacts for other consumers");
    assert_eq!(e.state, state);
    let taken = if state == MState::Surrendered { 100.0 } else { 0.0 };
    assert_eq!(e.surrendered, taken);
    assert_eq!(e.captured, taken);
    assert_eq!(e.men, 100.0 - taken);
    assert_eq!((e.killed, e.wounded), (0.0, 0.0));
    assert_eq!(w.sides[0].surrender_captured, taken);
    assert_eq!(w.sides[0].surrender_killed, 0.0);
}

#[test]
fn only_two_fighting_faces_hem_in_a_wavering_body() {
    for enemy in [MState::Steady, MState::Routing, MState::Broken] {
        let mut w = field(FOOT, &[[500, 550]]);
        w.els[0].state = MState::Wavering;
        w.els[2].pos.y = 500.0 + (w.els[0].depth + w.els[2].depth) * 0.5 + 1.0;
        w.els[1].state = enemy;
        survey(&mut w, 2);
        assert_ne!(w.els[0].contacts[0].1, w.els[0].contacts[1].1);
        if enemy == MState::Steady {
            check(w, MState::Surrendered);
        } else {
            check(w, MState::Wavering);
        }
    }
}

#[test]
fn broken_contact_cannot_catch_spent_foot_or_pin_blocked_horse() {
    // Foot has a clear retreat. Horse has an enemy blocking the way south.
    for (unit, reserve_y) in [(FOOT, 452), ("greek_cav", 548)] {
        for enemy in [MState::Steady, MState::Routing, MState::Gone] {
            let mut w = field(unit, &[[500, reserve_y]]);
            w.els[0].fatigue = 0.95;
            survey(&mut w, 1);
            w.els[1].state = enemy; // lost after perception in this tick
            if enemy == MState::Steady {
                check(w, MState::Surrendered);
            } else {
                check(w, MState::Routing);
            }
        }
    }
}

#[test]
fn cut_off_foot_surrenders_alive_with_or_without_a_fighting_contact() {
    let ring = [[500,456], [531,469], [544,500], [531,531], [500,544], [469,531], [456,500], [469,469]];
    for enemy in [MState::Steady, MState::Broken] {
        let mut w = field(FOOT, &ring);
        survey(&mut w, 1);
        w.els[1].state = enemy;
        assert!(w.cut_off(0));
        check(w, MState::Surrendered);
    }
}
