//! A prohibition spans every eligible tick, including a fight already in progress.
use battlesim::{fidelity::EngMin, World};
use serde_json::{json, Value};

fn scenario(checkpoints: Value) -> Result<World, String> {
    let spec = json!({
        "name": "Command contact windows", "libraries": ["ancient"],
        "start": "08:00", "duration_h": 0.1, "dt": 2,
        "map": {"width": 1000, "height": 1000},
        "sides": [{"id":"a","name":"A","retreat_bearing":180},
                  {"id":"b","name":"B","retreat_bearing":0}],
        "oob": [
            {"id":"early","name":"Early opponent","side":"b"},
            {"id":"army","name":"Army","side":"a","children":[
                {"id":"wing","name":"Wing","units":[
                    {"type":"roman_legionary","men":100,"at":[500,700],"facing":0}
                ]},
                {"id":"reserve","name":"Reserve"}
            ]},
            {"id":"late","name":"Late opponent","side":"b"}
        ],
        "checkpoints": checkpoints
    });
    World::from_json(&spec.to_string())
}

#[test]
fn a_real_run_logs_late_melee_even_without_engagement_checks() {
    let spec = json!({
        "name": "Continuous contact", "libraries": ["ancient"], "seed": 1,
        "start": "08:00", "duration_h": 0.05, "dt": 2,
        "map": {"width": 1000, "height": 1000},
        "sides": [{"id":"a","name":"A","retreat_bearing":180},
                  {"id":"b","name":"B","retreat_bearing":0}],
        "oob": [
            {"id":"left","name":"Left","side":"a","units":[
                {"type":"roman_legionary","men":500,"at":[500,505],"facing":0}]},
            {"id":"right","name":"Right","side":"b","units":[
                {"type":"roman_legionary","men":500,"at":[500,495],"facing":180}]}
        ],
        "checkpoints": [
            {"id":"early","kind":"contact","command":"left","to":"08:00:02"},
            {"id":"late","kind":"contact","command":"left","never":true,
             "from":"08:00:03","to":"08:00:06"}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.run_to_end();
    let results = w.evaluate();
    assert!(!w.fid.pairs.is_empty());
    assert!(results[0].pass && results[0].event_s == Some(2.));
    assert!(!results[1].pass && results[1].event_s == Some(4.));
}

#[test]
fn a_previous_contact_does_not_mask_a_continuing_or_later_fight() {
    let mut w = scenario(json!([
        {"id":"during","kind":"contact","command":"army","never":true,"from":"08:00:11","to":"08:00:20"},
        {"id":"between_ticks","kind":"contact","command":"wing","never":true,"from":"08:00:11","to":"08:00:11"},
        {"id":"gap","kind":"contact","command":"army","never":true,"from":"08:00:15","to":"08:00:39"},
        {"id":"again","kind":"contact","command":"army","never":true,"from":"08:00:15","to":"08:00:40"},
        {"id":"after","kind":"contact","command":"wing","never":true,"from":"08:00:41"},
        {"id":"before","kind":"contact","command":"wing","never":true,"to":"08:00:02"},
        {"id":"positive","kind":"contact","command":"army","from":"08:00:15","to":"08:00:40"},
        {"id":"anytime","kind":"contact","command":"army","never":true}
    ])).unwrap();
    let (early, wing, late) = (w.cmd_ix["early"] as u16, w.cmd_ix["wing"] as u16, w.cmd_ix["late"] as u16);
    w.hist.t = vec![0., 60.];
    w.hist.cmd_contact_t[w.cmd_ix["army"]] = Some(2.);
    w.hist.cmd_contact_t[wing as usize] = Some(2.);
    w.fid.pairs.insert((early, wing), vec![
        EngMin { m: 1, mask: 1, t0: 2., t1: 14., w: 0. },
        EngMin { m: 1, mask: 2, t0: 20., t1: 22., w: 0. },
    ]);
    w.fid.pairs.insert((wing, late), vec![EngMin { m: 1, mask: 1, t0: 40., t1: 40., w: 0. }]);
    let r = w.evaluate();
    for (i, violation) in [(0, 12.), (3, 40.), (5, 2.), (7, 2.)] {
        assert!(!r[i].pass && r[i].closeness() < 1., "{:?}", r[i]);
        assert_eq!(r[i].event_s, Some(violation));
    }
    for i in [1, 2, 4] {
        assert!(r[i].pass && r[i].closeness() == 1., "{:?}", r[i]);
        assert_eq!(r[i].event_s, None);
    }
    // Positive command contact still dates the first encounter.
    assert!(!r[6].pass);
    assert_eq!(r[6].event_s, Some(2.));
}

#[test]
fn invalid_subjects_cannot_earn_full_credit_for_an_absence() {
    for (check, reason) in [
        (json!({"id":"bad","kind":"leader_killed","command":"army","never":true}), "has no leader"),
        (json!({"id":"bad","kind":"no_break_in_formation","command":"wing","formation":"typo"}), "unknown formation"),
        (json!({"id":"bad","kind":"engagement","state":"not_engaged","a":[],"b":"late"}), "empty engagement group"),
        (json!({"id":"bad","kind":"engagement","state":"not_engaged","a":"wing","b":[]}), "empty engagement group"),
        (json!({"id":"bad","kind":"engagement","state":"not_engaged","a":"wing","b":"reserve"}), "opposing sides"),
    ] {
        let err = scenario(json!([check])).err().expect("invalid checkpoint accepted");
        assert!(err.contains("checkpoint bad") && err.contains(reason), "{err}");
    }
}
