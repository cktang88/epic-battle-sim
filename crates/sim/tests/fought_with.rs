//! Script signals can depend on a particular encounter between two command trees.
use battlesim::{geom::V2, scenario::Condition, World};
use serde_json::{json, Value};

fn encounter(command: &str, enemy: &str, face: Option<&str>) -> Value {
    json!({"fought_with": {"command": command, "enemy": enemy, "on": face}})
}

fn setup() -> Value {
    let body = |id: &str, at: [u32; 2]| json!({
        "id": id, "name": id,
        "units": [{"type": "roman_legionary", "men": 100, "ranks": 10,
                   "formation": "manipular", "at": at, "facing": 0}]
    });
    let mut reserve = body("reserve", [200, 800]);
    reserve["side"] = json!("a");
    json!({
        "name": "Contact signal", "libraries": ["ancient"], "era": "ancient",
        "start": "07:00", "duration_h": 0.05, "dt": 2, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "wing", "name": "Wing", "side": "a", "children": [body("unit", [500, 519])]},
            reserve,
            {"id": "line", "name": "Line", "side": "b", "children": [body("target", [500, 500])]},
            {"id": "other", "name": "Other", "side": "b", "children": [body("other_unit", [800, 300])]}
        ],
        "script": [{
            "to": "reserve", "order": {"kind": "hold", "immediate": true},
            "when": encounter("wing", "other", None),
            "sourced_when": {"all": [
                encounter("wing", "line", None),
                {"any": [encounter("wing", "line", Some("flank_or_rear"))]}
            ]}
        }]
    })
}

fn seen(w: &World, command: &str, enemy: &str, face: Option<&str>) -> bool {
    let condition: Condition = serde_json::from_value(encounter(command, enemy, face)).unwrap();
    w.eval_cond(&condition)
}

#[test]
fn brief_contact_with_the_enemy_rear_survives_until_the_next_script_poll() {
    // The two 18 m deep bodies both face north, with a 1 m gap. Only the
    // defender sees a rear contact. Both commands own their bodies via children.
    let mut w = World::from_json(&setup().to_string()).unwrap();
    assert!(!seen(&w, "wing", "line", None));
    w.step();
    assert!(seen(&w, "wing", "line", None));
    assert!(seen(&w, "wing", "line", Some("rear")));
    assert!(!seen(&w, "wing", "line", Some("flank")));
    assert!(!seen(&w, "wing", "other", None));
    assert!(!w.script[0].fired);
    let i = w.cmds[w.cmd_ix["unit"]].elements[0];
    w.els[i].pos = V2::new(500.0, 780.0);
    w.fid = Default::default();
    w.advance(8.0);
    assert!(w.els[i].contacts.is_empty());
    assert!(w.script[0].fired);
}

#[test]
fn frontal_melee_does_not_trigger_a_flank_or_rear_signal() {
    let mut s = setup();
    s["oob"][2]["children"][0]["units"][0]["facing"] = json!(180);
    let mut w = World::from_json(&s.to_string()).unwrap();
    w.advance(10.0);
    assert!(seen(&w, "wing", "line", Some("front")));
    assert!(!seen(&w, "wing", "line", Some("flank_or_rear")));
    assert!(!w.script[0].fired);
}

#[test]
fn arrival_can_watch_a_flank_contact_without_an_order_or_checkpoint() {
    let mut s = setup();
    s["script"] = json!([]);
    s["oob"][0]["children"][0]["units"][0]["at"] = json!([519, 500]);
    s["oob"][0]["children"][0]["units"][0]["facing"] = json!(270);
    s["oob"][1]["arrive"] = s["start"].clone();
    s["oob"][1]["leader"] = json!({"name":"Visitor","with":"wing","leads_from_front":true});
    s["oob"][1]["arrive_when"] = encounter("wing", "line", Some("flank"));
    let mut w = World::from_json(&s.to_string()).unwrap();
    let reserve = w.cmd_ix["reserve"];
    assert!(w.recorded_position(reserve).is_none());
    assert!(w.recorded_leader_position(reserve).is_none());
    w.step();
    assert!(w.recorded_position(reserve).is_none());
    assert!(w.recorded_leader_position(reserve).is_none());
    assert!(!w.cmds[reserve].arrived);
    assert!(seen(&w, "wing", "line", Some("flank_or_rear")));
    assert!(!seen(&w, "wing", "line", Some("rear")));
    w.step();
    assert!(w.cmds[reserve].arrived);
}

#[test]
fn invalid_pairs_and_faces_are_rejected_in_nested_and_alternate_conditions() {
    for (condition, problem) in [
        (encounter("missing", "line", None), "missing"),
        (encounter("wing", "unknown", None), "unknown"),
        (encounter("wing", "reserve", None), "enemies"),
        (encounter("wing", "line", Some("typo")), "typo"),
    ] {
        for key in ["when", "sourced_when"] {
            let mut s = setup();
            s["script"][0][key] = json!({"any": [{"all": [condition]}]});
            let err = World::from_json(&s.to_string()).err().expect("invalid condition");
            assert!(err.contains("fought_with") && err.contains(problem), "{err}");
        }
    }
}
