//! A flank detachment watches a mixed wing ride out towards the main body.
use battlesim::{geom::V2, world::MState, World};
use serde_json::{json, Value};

fn setup() -> Value {
    let horse = |men: i32, x: i32, y: i32| json!({
        "type":"indian_cav", "men":men, "at":[x,y], "ranks":6, "facing":0
    });
    json!({
        "name":"Watching the wing", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":1800,"height":1000,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":270},
                 {"id":"b","name":"B","retreat_bearing":90}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","units":[
                horse(120,900,500), horse(180,700,500),
                {"type":"indian_chariot","men":180,"at":[750,250],"facing":0}]},
            {"id":"main","name":"Main","side":"b","units":[horse(300,1500,500)]},
            {"id":"watch","name":"Flank","side":"b","units":[horse(60,300,500),horse(300,1600,750)]},
            {"id":"reserve","name":"Reserve","side":"a","arrive":"09:30","units":[horse(600,800,900)]}
        ],
        "script":[{
            "to":"watch","order":{"kind":"attack","target":"wing"},
            "when":{"departed_toward":{"command":"wing","enemy":"main",
                                         "observer":"watch","kind":"horse","frac":0.5}}
        }]
    })
}

fn seen(w: &World) -> bool {
    w.eval_cond(w.script[0].entry.when.as_ref().unwrap())
}

fn east(w: &mut World, i: usize, x: f32) {
    w.els[i].pos.x = x;
    w.els[i].facing = 90_f32.to_radians();
    w.els[i].vel = V2::new(2., 0.);
}

#[test]
fn the_last_rank_must_clear_the_original_wing_and_still_be_advancing() {
    let mut w = World::from_json(&setup().to_string()).unwrap();
    // The two squadrons face north at deployment. The eastern edge of
    // their combined line belongs to the smaller one, even once it leaves.
    let edge = w.els[0].pos.x + w.els[0].width / 2.;
    w.els[0].state = MState::Gone;
    w.els[0].present = false;
    east(&mut w, 1, 700.);
    assert!(!seen(&w), "turning on the spot");
    east(&mut w, 1, 820.);
    assert!(!seen(&w), "past the squadron's own start only");
    east(&mut w, 1, edge + 2.);
    assert!(!seen(&w), "centre clear, last rank still inside");
    east(&mut w, 1, 1050.);
    assert!(seen(&w));
    w.els[3].pos.x = 150.;
    assert!(!seen(&w), "the enemy is now to the west");
    w.els[3].pos.x = 1500.;
    east(&mut w, 1, 1700.);
    assert!(!seen(&w), "the squadron has gone past its opponent");
    east(&mut w, 1, 1050.);
    for velocity in [V2::ZERO, V2::new(-2., 0.), V2::new(0., 2.)] {
        w.els[1].vel = velocity;
        assert!(!seen(&w), "velocity {velocity:?}");
    }
}

#[test]
fn count_only_standing_riders_against_the_original_mounted_strength() {
    let mut w = World::from_json(&setup().to_string()).unwrap();
    east(&mut w, 2, 1200.); // chariots of the watched wing
    let reserve = w.cmd_ix["reserve"];
    w.cmds[reserve].arrived = true;
    w.els[6].present = true;
    east(&mut w, 6, 1150.); // horse of another command
    assert!(!seen(&w));

    east(&mut w, 0, 1200.);
    east(&mut w, 1, 1050.);
    w.els[1].state = MState::Routing;
    assert!(!seen(&w), "120 of the original 300 horse");
    w.els[1].state = MState::Steady;
    w.els[1].men = 29.;
    assert!(!seen(&w));
    w.els[1].men = 30.;
    assert!(seen(&w), "exactly half of the original horse");
}

#[test]
fn a_standing_observer_behind_the_riders_must_see_the_move() {
    let mut w = World::from_json(&setup().to_string()).unwrap();
    east(&mut w, 1, 1050.);
    assert!(seen(&w), "one witness behind suffices");
    w.els[4].pos.x = w.els[1].pos.x - w.els[1].depth / 2. - 1.;
    assert!(!seen(&w), "the observer still straddles the rear");
    w.els[4].pos.x = 300.;
    w.env.fog_vis = 150.;
    assert!(!seen(&w));
    w.env.fog_vis = 4000.;
    w.els[4].state = MState::Broken;
    assert!(!seen(&w), "the other observer is ahead of the riders");
    w.els[4].state = MState::Steady;
    w.els[3].state = MState::Routing;
    assert!(!seen(&w), "no standing enemy to ride toward");

    let mut spec = setup();
    spec["map"]["heights"] = json!([{"type":"hill","c":[600,500],"r":[60,100],"h":30}]);
    let mut w = World::from_json(&spec.to_string()).unwrap();
    east(&mut w, 1, 1050.);
    assert!(!seen(&w), "the ridge blocks the rear observer");
    w.els[4].pos = V2::new(800., 500.);
    assert!(seen(&w), "the observer has crossed the ridge");
}

#[test]
fn missing_commands_are_rejected_when_loading_the_order() {
    for key in ["command", "enemy", "observer"] {
        let mut spec = setup();
        spec["script"][0]["when"]["departed_toward"][key] = json!("unknown");
        let err = World::from_json(&spec.to_string()).err().expect("unknown command");
        assert!(err.contains("unknown") && err.contains("departed_toward"), "{err}");
    }
}

#[test]
fn reject_unobservable_departures() {
    for (key, value) in [
        ("enemy", json!("reserve")), ("observer", json!("wing")),
        ("kind", json!("unknown")), ("kind", json!("foot")),
        ("frac", json!(0.)), ("frac", json!(1.01)),
    ] {
        let mut spec = setup();
        spec["script"][0]["when"]["departed_toward"][key] = value;
        let err = World::from_json(&spec.to_string()).err().expect("invalid departure");
        assert!(err.contains("departed_toward"), "{err}");
    }
}
