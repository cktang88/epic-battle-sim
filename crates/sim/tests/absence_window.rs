//! An explicit no-contact claim and participation in the same window are opposites.
use battlesim::{geom::Aspect, scenario::Cmds, scenario::EngState, World};
use serde_json::json;

fn encounter() -> World {
    let scenario = json!({
        "name": "Brief contact", "libraries": ["ancient"], "start": "08:00",
        "duration_h": 0.1, "dt": 2, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "left", "name": "Left", "side": "a",
             "units": [{"type": "roman_legionary", "men": 100, "at": [500, 700], "facing": 0}]},
            {"id": "right", "name": "Right", "side": "b",
             "units": [{"type": "roman_legionary", "men": 100, "at": [500, 300], "facing": 180}]}
        ],
        "checkpoints": [
            {"id": "absent", "kind": "engagement", "a": "left", "b": "right",
             "state": "not_engaged", "from": "08:00", "to": "08:02", "sd": 10}
        ]
    });
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    w.hist.t.push(0.);
    w.t = 60.;
    w.els[0].contacts.push((1, Aspect::Front as u8));
    w.els[1].contacts.push((0, Aspect::Flank as u8));
    w.fid_tick();
    w.hist.t.extend([60., 120.]);
    w
}

#[test]
fn one_tick_refutes_absence_but_preserves_duration_credit() {
    let check = &encounter().evaluate()[0];
    assert!(!check.pass);
    // One occupied history minute divided by ten minutes of uncertainty.
    assert!((check.value - 0.1).abs() < 1e-6);
    assert!((check.closeness() - (-0.005_f32).exp()).abs() < 1e-5);
}

#[test]
fn absence_and_participation_use_the_same_inclusive_ticks_and_filters() {
    let w = encounter();
    for (from, to, face, absent) in [
        ("08:00", "08:00:59", "flank", true),
        ("08:00", "08:01", "flank", false),
        ("08:01", "08:01", "flank", false),
        ("08:01", "08:02", "flank", false),
        ("08:01:01", "08:02", "flank", true),
        ("08:00", "08:02", "rear", true),
    ] {
        let passes = |state| {
            w.engagement_check(
                &Cmds::One("left".into()), &Cmds::One("right".into()), state,
                &Some(from.into()), &Some(to.into()), &None, 10., &None, &Some(face.into()),
            ).0
        };
        assert_eq!(passes(EngState::NotEngaged), absent, "{from}–{to} {face}");
        assert_eq!(passes(EngState::ContactInWindow), !absent, "{from}–{to} {face}");
    }
}
