//! A rout can precede surrender in one tick. A feint can end by order without a rout.
use battlesim::{world::MState, World};
use serde_json::{json, Value};

fn field(script: Value) -> World {
    let scenario = json!({
        "name":"Surrender events", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":1000,"height":1000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"line","name":"Line","side":"a","units":[
                {"type":"roman_legionary","men":100,"at":[500,500],"facing":0}]},
            {"id":"foes","name":"Foes","side":"b","units":[
                {"type":"roman_legionary","men":100,"at":[500,100],"facing":180},
                {"type":"roman_legionary","men":100,"at":[500,900],"facing":0}]}
        ],
        "script":script
    });
    World::from_json(&scenario.to_string()).unwrap()
}

fn transitions(w: &World) -> Vec<(f32, &str)> {
    w.events.iter()
        .filter(|e| e.el == 0 && matches!(e.kind.as_str(), "rout" | "surrender"))
        .map(|e| (e.t, e.kind.as_str()))
        .collect()
}

#[test]
fn fresh_rout_precedes_surrender_when_the_retreat_is_blocked() {
    let mut w = field(json!([]));
    // The first surrender draw for body 0 at this tick is below the normal hazard.
    w.seed = 12788;
    w.tick = 60;
    w.t = 120.0;
    w.els[0].morale = 0.0;
    w.els[0].cohesion = 0.05;
    // The nearest opponent touches the front. The other blocks flight south.
    let gap = 0.5 * (w.els[0].depth + w.els[1].depth) + 1.0;
    w.els[1].pos.y = 500.0 - gap;
    w.els[2].pos.y = 550.0;
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].nearest_enemy.unwrap().0, 1);
    assert!(w.els[0].contacts.iter().any(|&(i, _)| i == 1));
    assert_eq!(w.els[0].state, MState::Steady);

    w.morale_phase();

    assert_eq!(transitions(&w), [(w.t, "rout"), (w.t, "surrender")]);
    let e = &w.els[0];
    assert_eq!(e.state, MState::Surrendered);
    assert_eq!((e.men, e.surrendered, e.captured), (0.0, 100.0, 100.0));
    assert_eq!((e.killed, e.wounded, w.sides[0].surrender_killed), (0.0, 0.0, 0.0));
    assert_eq!(w.cas_cause[0].iter().sum::<f32>(), 0.0);
}

#[test]
fn scripted_surrender_ends_a_feint_once_without_a_rout() {
    let mut w = field(json!([
        {"at":"09:00:10","to":"line","order":{"kind":"feint","immediate":true}},
        {"at":"09:00:20","to":"line","order":{"kind":"surrender","immediate":true}},
        {"at":"09:00:30","to":"line","order":{"kind":"surrender","immediate":true}}
    ]));
    for _ in 0..5 {
        w.step();
    }
    assert!(w.els[0].feigning);
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(transitions(&w), [(20.0, "surrender")]);
    let e = &w.els[0];
    assert_eq!(e.state, MState::Surrendered);
    assert!(!e.feigning);
    assert_eq!((e.killed, e.captured, w.sides[0].surrender_captured), (0.0, 100.0, 100.0));
}
