//! A nearby enemy can remain in front_enemy after terrain removes it from target.
//! The command still has an objective, but the body has nobody it can fire at.
use battlesim::{scenario::AttackStyle, world::Act, World};
use serde_json::json;

fn fixture(hill: bool, friend: bool) -> World {
    let mut spec = json!({
        "name": "Visibility at a ridge", "libraries": ["ancient"], "era": "ancient",
        "start": "06:00", "duration_h": 0.1, "dt": 2,
        "map": {"width": 500, "height": 500, "cell": 5},
        "sides": [
            {"id": "a", "name": "A", "retreat_bearing": 180},
            {"id": "b", "name": "B", "retreat_bearing": 0}
        ],
        "oob": [
            {"id": "rear", "name": "Rear", "side": "a", "leader": {"name": "A", "skill": 0.6},
             "doctrine": {"preset": "persian_archer_line", "fire_range": 150},
             "units": [{"type": "immortal", "name": "Rear", "men": 300, "count": 1,
                        "line": [[220,300],[280,300]], "facing": 0, "formation": "deep_mass", "ranks": 10}],
             "initial": {"kind": "attack", "target": "opposite", "immediate": true}},
            {"id": "opposite", "name": "Opposite", "side": "b", "leader": {"name": "B", "skill": 0.6},
             "units": [{"type": "greek_hoplite", "name": "Opposite", "men": 300, "count": 1,
                        "line": [[220,210],[280,210]], "facing": 180, "formation": "hoplite_phalanx", "ranks": 8}],
             "initial": {"kind": "hold", "immediate": true}}
        ]
    });
    if hill {
        spec["map"]["heights"] = json!([{"type":"hill", "c":[250,255], "r":[40,10], "h":20}]);
    }
    if friend {
        let mut line = spec["oob"][1].clone();
        line["id"] = json!("front");
        line["side"] = json!("a");
        line["units"][0]["line"] = json!([[220,280],[280,280]]);
        line["units"][0]["facing"] = json!(0);
        spec["oob"].as_array_mut().unwrap().push(line);
    }
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.execute_orders();
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].front_enemy.unwrap().0, 1);
    w
}

#[test]
fn blocked_attack_waits_without_crowding_a_friend() {
    let mut w = fixture(true, true);
    let start = w.els[0].pos;
    assert_eq!(w.els[0].target, None);
    w.decide();
    assert_eq!(w.els[0].act, Act::Idle);
    assert_eq!(w.els[0].goal, start);
    w.movement_phase();
    assert!(start.dist(w.els[0].pos) < 0.01);
    assert!(w.els[0].obb().gap(&w.els[2].obb()) > 0.0);
}

#[test]
fn only_a_visible_target_allows_firing() {
    // Isolate visibility from the separate support-line rule for FireThenCharge.
    for style in [AttackStyle::Fire, AttackStyle::Skirmish, AttackStyle::FireThenCharge] {
        for hill in [true, false] {
            let mut w = fixture(hill, false);
            w.els[0].style = style;
            assert_eq!(w.els[0].target, (!hill).then_some(1));
            w.decide();
            let expected = if hill { Act::Idle } else { Act::Firing };
            assert_eq!(w.els[0].act, expected, "{style:?}, hill = {hill}");
        }
    }
}
