//! Control of a hill and the arrival of the division assigned to it can happen separately.
use battlesim::{scenario::Condition, world::MState, World};
use serde_json::{json, Value};

fn setup() -> Value {
    let foot = |men: i32, x: i32| json!({
        "type":"greek_hoplite", "men":men, "at":[x,500], "ranks":8, "facing":0
    });
    json!({
        "name":"Occupy the hill", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1000,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":270},
                 {"id":"b","name":"B","retreat_bearing":90}],
        "zones":[{"id":"hill","shape":"circle","c":[700,500],"r":200}],
        "oob":[
            {"id":"division","name":"Division","side":"a","children":[
                {"id":"brigade","name":"Brigade","children":[
                    {"id":"lead","name":"Lead","units":[foot(200,200)]},
                    {"id":"rear","name":"Rear","units":[foot(400,400)]}
                ]}
            ]},
            {"id":"ally","name":"Ally","side":"a","units":[foot(600,700)]},
            {"id":"enemy","name":"Enemy","side":"b","units":[foot(100,1300)]}
        ],
        "script":[{"to":"division","order":{"kind":"hold"},
                   "when":{"zone_secured":{"zone":"hill","command":"division"}}}]
    })
}

fn unit(w: &World, cmd: &str) -> usize {
    w.cmds[w.cmd_ix[cmd]].elements[0]
}

fn secured(w: &World) -> bool {
    w.eval_cond(w.script[0].entry.when.as_ref().unwrap())
}

#[test]
fn a_previous_owner_needs_more_than_three_quarters_of_the_current_occupants() {
    let mut w = World::from_json(&setup().to_string()).unwrap();
    let held = Condition::ZoneHeld { zone: "hill".into(), side: "a".into() };
    let (ally, rear, enemy) = (unit(&w, "ally"), unit(&w, "rear"), unit(&w, "enemy"));
    w.els[ally].pos.x = 1100.;
    w.update_zones();
    assert!(w.eval_cond(&held), "the empty hill keeps its last owner");
    assert!(!secured(&w));

    w.els[rear].pos.x = 600.;
    w.els[rear].men = 300.;
    w.els[enemy].pos.x = 850.;
    w.update_zones();
    assert!(w.eval_cond(&held));
    assert!(!secured(&w), "300 of 400 is exactly 75%");
    w.els[enemy].men = 99.;
    assert!(secured(&w), "300 of 399 controls the hill");

    w.els[rear].pos.x = 400.;
    w.update_zones();
    assert!(!w.eval_cond(&held));
    w.els[rear].pos.x = 600.;
    assert!(secured(&w), "live control can precede the next ownership update");
}

#[test]
fn the_script_waits_for_half_the_original_division_including_grandchildren() {
    let mut w = World::from_json(&setup().to_string()).unwrap();
    let (lead, rear) = (unit(&w, "lead"), unit(&w, "rear"));
    w.run_script();
    assert!(!w.script[0].fired, "a different friendly command holds the hill alone");
    w.els[lead].pos.x = 550.;
    w.els[rear].pos.x = 850.;
    w.els[rear].state = MState::Routing;
    assert!(!secured(&w), "only 200 of the original 600 are standing");
    w.els[rear].state = MState::Steady;
    w.els[rear].men = 99.;
    w.run_script();
    assert!(!w.script[0].fired, "299 of 600");
    w.els[rear].men = 100.;
    w.run_script();
    assert!(w.script[0].fired, "the default half is inclusive");
}

#[test]
fn a_full_strength_requirement_excludes_absent_units_and_ignores_routed_opposition() {
    let mut sc = setup();
    sc["script"][0]["when"]["zone_secured"] = json!({"zone":"hill","command":"lead","frac":1.0});
    let mut w = World::from_json(&sc.to_string()).unwrap();
    let (lead, ally, enemy) = (unit(&w, "lead"), unit(&w, "ally"), unit(&w, "enemy"));
    w.els[lead].pos.x = 550.;
    w.els[lead].present = false;
    assert!(!secured(&w));
    w.els[lead].present = true;
    w.els[enemy].pos.x = 850.;
    assert!(secured(&w), "the friendly formation helps control the hill");
    w.els[ally].pos.x = 1100.;
    assert!(!secured(&w), "200 against 100");
    w.els[enemy].state = MState::Broken;
    assert!(secured(&w));
    w.els[lead].men = 199.;
    assert!(!secured(&w));
}

#[test]
fn invalid_zone_command_and_fraction_are_rejected_even_inside_a_nested_condition() {
    for (key, value) in [
        ("zone", json!("unknown")), ("command", json!("unknown")),
        ("frac", json!(0)), ("frac", json!(-0.5)), ("frac", json!(1.01)),
    ] {
        let mut sc = setup();
        let when = &mut sc["script"][0]["when"];
        when["zone_secured"][key] = value;
        *when = json!({"all":[when.take()]});
        let err = World::from_json(&sc.to_string()).err().expect("invalid zone_secured");
        assert!(err.contains("zone_secured"), "{err}");
    }
}
