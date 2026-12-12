//! The troops already facing a line cannot announce a different force arriving on its flank.
use battlesim::{geom::V2, scenario::Condition, world::MState, World};
use serde_json::{json, Value};

fn setup() -> Value {
    let foot = |id: &str, y: i32| json!({
        "id":id, "name":id, "units":[
            {"type":"continental", "men":100, "formation":"awi_line", "at":[500,y], "facing":0}
        ]
    });
    json!({
        "name":"Flank approach", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"07:00", "duration_h":1, "dt":2, "map":{"width":1000,"height":1000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
            {"id":"line","name":"Line","side":"a","children":[foot("company",500)]},
            {"id":"front","name":"Front","side":"b","children":[foot("nearby",520)]},
            {"id":"wing","name":"Wing","side":"b","children":[foot("turning",850)]}
        ],
        "script":[{
            "to":"line","order":{"kind":"hold","immediate":true},
            "when":{"any":[{"enemy_near":{"command":"line","enemy":"wing","dist":90,"gap":50}}]}
        }]
    })
}

#[test]
fn only_the_named_wing_can_release_the_order_in_either_distance_mode() {
    let any: Condition = serde_json::from_value(json!({
        "enemy_near":{"command":"line","dist":90,"gap":50}
    })).unwrap();
    assert!(serde_json::to_value(&any).unwrap()["enemy_near"].get("enemy").is_none());
    for mode in [0.0, 1.0] {
        let mut w = World::from_json(&setup().to_string()).unwrap();
        w.tun.near_gap = mode;
        assert!(w.eval_cond(&any));
        w.run_script();
        assert!(!w.script[0].fired);

        // A 70 m centre distance is inside the old radius but outside the 50 m gap.
        let i = w.cmds[w.cmd_ix["turning"]].elements[0];
        w.els[i].pos = V2::new(500., 570.);
        let cue = w.script[0].entry.when.as_ref().unwrap();
        assert_eq!(w.eval_cond(cue), mode == 0.0);
        w.els[i].pos.y = 460.;
        w.els[i].state = MState::Routing;
        assert!(!w.eval_cond(cue));
        w.els[i].state = MState::Steady;
        w.run_script();
        assert!(w.script[0].fired);
    }
}

#[test]
fn opponent_arm_and_arrival_filters_must_hold_together() {
    let mut spec = setup();
    spec["oob"][0]["children"][0]["initial"] = json!({
        "kind":"withdraw","target":[500,400],"immediate":true
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.execute_orders();
    let witness = w.cmds[w.cmd_ix["company"]].elements[0];
    let enemy = w.cmds[w.cmd_ix["turning"]].elements[0];
    let cue = |kind: &str| serde_json::from_value(json!({
        "enemy_near":{"command":"company","enemy":"wing","kind":kind,
                      "reached_only":true,"dist":90,"gap":50}
    })).unwrap();
    w.els[enemy].pos = V2::new(500., 460.);
    assert!(!w.eval_cond(&cue("foot")), "the company is still on its way");
    w.els[witness].pos = w.els[witness].slot;
    w.els[enemy].pos = w.els[witness].pos + V2::new(0., 20.);
    assert!(w.eval_cond(&cue("foot")));
    assert!(!w.eval_cond(&cue("horse")));
}

#[test]
fn nested_orders_and_arrivals_validate_both_commands() {
    for (command, enemy, problem) in [
        ("missing", "wing", "missing"),
        ("line", "typo", "typo"),
        ("line", "company", "enemies"),
    ] {
        let invalid = json!({"all":[{"any":[{"enemy_near":{
            "command":command,"enemy":enemy,"dist":90
        }}]}]});
        for key in ["when", "sourced_when", "arrive_when"] {
            let mut spec = setup();
            if key == "arrive_when" {
                spec["oob"][1][key] = invalid.clone();
            } else {
                spec["script"][0][key] = invalid.clone();
            }
            let err = World::from_json(&spec.to_string()).err().expect("invalid command pair");
            assert!(err.contains("enemy_near") && err.contains(problem), "{err}");
        }
    }
}
