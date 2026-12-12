//! A fight with the field army cannot stand in for reaching the baggage guard.
use battlesim::{fidelity::checkpoint_weight_points, geom::Aspect, World};
use serde_json::json;

#[test]
fn an_earlier_clash_with_the_wrong_command_neither_proves_nor_prevents_a_raid() {
    let scene = json!({
        "name": "Baggage raid", "libraries": ["ancient"], "start": "07:00", "dt": 2,
        "duration_h": 0.1, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "raiders", "name": "Raiders", "side": "a",
             "units": [{"type": "indian_cav", "men": 100, "at": [500, 700], "facing": 0}]},
            {"id": "army", "name": "Army", "side": "b", "children": [
                {"id": "line", "name": "Line",
                 "units": [{"type": "greek_hoplite", "men": 100, "at": [500, 400], "facing": 180}]},
                {"id": "guard", "name": "Baggage guard",
                 "units": [{"type": "greek_light", "men": 100, "at": [500, 200], "facing": 180}]}
            ]}
        ],
        "checkpoints": [
            {"id": "raid", "grade": "B", "kind": "engagement", "aspect": "event",
             "a": "raiders", "b": "guard", "state": "contact_in_window",
             "mode": "non_fleeing_melee", "from": "07:01", "to": "07:03", "sd": 25}
        ]
    });
    let mut w = World::from_json(&scene.to_string()).unwrap();
    let body = |id: &str| w.cmds[w.cmd_ix[id]].elements[0];
    let (horse, line, guard) = (body("raiders"), body("line"), body("guard"));
    let record = |w: &mut World, opponent: usize, fleeing: bool| {
        w.t += 60.;
        w.els[horse].ph.fleeing0 = fleeing;
        w.els[horse].contacts = vec![(opponent as u32, Aspect::Front as u8)];
        w.fid_tick();
        w.hist.t.push(w.t);
    };

    w.hist.t.push(0.);
    record(&mut w, line, false);
    w.hist.cmd_contact_t[w.cmd_ix["raiders"]] = Some(w.t);
    let paired = w.checkpoints.pop().unwrap();
    w.checkpoints.push(serde_json::from_value(json!({
        "id": "raid", "grade": "B", "kind": "contact", "command": "raiders",
        "from": "07:01", "to": "07:03"
    })).unwrap());
    let previous = w.evaluate();
    assert!(previous[0].pass);
    let budget = checkpoint_weight_points(&w.grading, &previous);

    w.checkpoints[0] = paired;
    assert!(!w.evaluate()[0].pass);
    record(&mut w, guard, true);
    assert!(!w.evaluate()[0].pass);
    record(&mut w, guard, false);
    let checks = w.evaluate();
    assert!(checks[0].pass);
    assert_eq!(checks[0].closeness(), 1.);
    assert_eq!(checks[0].aspect, "event");
    assert_eq!(checkpoint_weight_points(&w.grading, &checks), budget);
}
