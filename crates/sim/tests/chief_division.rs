//! The chief's personal division can have its own officers. This affects only
//! army break pressure, independently of the chief's post and the order tree.
use battlesim::{world::MState, World};
use serde_json::{json, Value};

fn fixture() -> Value {
    let mut sc: Value = serde_json::from_str(include_str!("../../../scenarios/tests/last_line_reserve.json")).unwrap();
    sc["sides"][1]["chief"] = json!("sarmy");
    sc
}

// One half of the South army is fleeing. Is its other half a committed
// personal division still standing, or does army break pressure start?
fn pressure(sc: &Value, committed: bool) -> f32 {
    let mut w = World::from_json(&sc.to_string()).unwrap();
    let front = w.cmd_ix["sfront"];
    let reserve = w.cmd_ix["sres"];
    for e in &mut w.els {
        if e.cmd == front {
            e.state = MState::Routing;
        } else if e.cmd == reserve && committed {
            e.engaged_t = w.t;
        }
    }
    w.army_phase();
    w.sides[1].break_pressure_s
}

#[test]
fn officers_and_personal_command_are_independent() {
    let mut sc = fixture();
    assert!(pressure(&sc, true) > 0.0); // the chief's post alone does not establish command
    sc["sides"][1]["chief_division"] = json!(["sres"]);
    assert_eq!(pressure(&sc, true), 0.0);
    assert!(pressure(&sc, false) > 0.0); // a reserve yet to join the fight
    sc["sides"][1]["chief_division"] = json!(["sfront", "sres"]);
    assert!(pressure(&sc, true) > 0.0); // his own division is now half in flight
    sc["sides"][1].as_object_mut().unwrap().remove("chief_division");
    sc["oob"][1]["children"][1].as_object_mut().unwrap().remove("leader");
    assert_eq!(pressure(&sc, true), 0.0); // legacy leaderless branch
}

#[test]
fn division_includes_subordinate_commands() {
    let mut sc = fixture();
    let reserve = sc["oob"][1]["children"][1].take();
    sc["oob"][1]["children"][1] = json!({"id": "group", "name": "Group", "children": [reserve]});
    sc["sides"][1]["chief_division"] = json!(["group"]);
    assert_eq!(pressure(&sc, true), 0.0);
}

#[test]
fn require_descendants_of_the_named_chief() {
    for (chief, ids) in [
        (None, json!(["sres"])),
        (Some("sarmy"), json!([])),
        (Some("sarmy"), json!(["missing"])),
        (Some("sarmy"), json!(["na"])), // enemy
        (Some("sarmy"), json!(["sarmy"])), // chief itself
        (Some("sfront"), json!(["sres"])), // sibling
    ] {
        let mut sc = fixture();
        sc["sides"][1]["chief"] = json!(chief);
        sc["sides"][1]["chief_division"] = ids;
        let err = World::from_json(&sc.to_string()).err().expect("invalid chief division");
        assert!(err.contains("chief_division"), "{err}");
    }
}
