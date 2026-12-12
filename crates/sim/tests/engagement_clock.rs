//! Exercise the contact recorder itself, including changes within one history sample.
use battlesim::{geom::Aspect, scenario::{Cmds, EngState}, World};
use serde_json::json;

fn fixture() -> World {
    let s = json!({
        "name": "Contact clock", "libraries": ["ancient"], "start": "08:00",
        "duration_h": 0.1, "dt": 2, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "left", "name": "Left", "side": "a",
             "units": [{"type": "roman_legionary", "men": 100, "at": [500, 700], "facing": 0}]},
            {"id": "right", "name": "Right", "side": "b",
             "units": [{"type": "roman_legionary", "men": 100, "at": [500, 300], "facing": 180}]}
        ]
    });
    let mut w = World::from_json(&s.to_string()).unwrap();
    w.hist.t.push(0.0);
    w
}

fn record(w: &mut World, t: f32, face_of_right: Option<Aspect>, shot: bool) {
    w.t = t;
    w.els[0].contacts.clear();
    w.els[1].contacts.clear();
    if let Some(face) = face_of_right {
        w.els[0].contacts.push((1, Aspect::Front as u8));
        w.els[1].contacts.push((0, face as u8));
    }
    if shot {
        w.fid.fire_tick.push((0, 1));
    }
    w.fid_tick();
}

#[test]
fn changing_kind_and_struck_face_keep_separate_times_in_one_minute() {
    let mut w = fixture();
    record(&mut w, 2.0, None, true);
    for t in [8., 10., 12., 14.] {
        record(&mut w, t, Some(Aspect::Front), t == 14.);
    }
    for t in [18., 20., 22.] {
        record(&mut w, t, Some(Aspect::Flank), false);
    }
    record(&mut w, 26., Some(Aspect::Rear), false);
    w.hist.t.push(60.);
    let a = Cmds::One("left".into());
    let b = Cmds::One("right".into());
    let first = |mode, face| w.engagement_series(&a, &b, mode, face).1[1];
    assert_eq!(first(Some("missile"), None), 2.);
    assert_eq!(first(None, None), 8.);
    assert_eq!(first(None, Some("flank")), 18.);
    assert_eq!(first(None, Some("rear")), 26.);
    assert!(!w.engagement_series(&b, &a, None, Some("flank_or_rear")).0[1]);

    // The first tick in a clipped run is the next tick after the opening
    // boundary. The simultaneous hit at 14 s must not leak back into it.
    let from = Some("08:00:11".into());
    let to = Some("08:00:12".into());
    let (_, z, _) = w.engagement_check(&a, &b, EngState::FirstContact, &from, &to, &to, 1., &None, &None);
    assert_eq!(z, 0.);
    let (_, z, _) = w.engagement_check(&a, &b, EngState::NotEngaged, &from, &to, &None, 1., &Some("missile".into()), &None);
    assert_eq!(z, 0.);
}

#[test]
fn later_contact_in_the_same_minute_cannot_satisfy_an_earlier_window() {
    let mut w = fixture();
    record(&mut w, 50., Some(Aspect::Front), false);
    w.hist.t.push(60.);
    let (pass, z, measured) = w.engagement_check(
        &Cmds::One("left".into()), &Cmds::One("right".into()), EngState::Engaged,
        &Some("08:00".into()), &Some("08:00:30".into()), &None, 0.5, &None, &None,
    );
    assert!(!pass && z > 1., "{measured}, z={z}");
}

#[test]
fn lulls_expire_at_three_elapsed_minutes_and_short_windows_are_prorated() {
    let mut w = fixture();
    record(&mut w, 2., Some(Aspect::Front), false);
    w.hist.t.extend([60., 120., 180., 240.]);
    let (a, b) = (Cmds::One("left".into()), Cmds::One("right".into()));
    let (pass, _, _) = w.engagement_check(&a, &b, EngState::Engaged, &Some("08:03:30".into()),
        &Some("08:04".into()), &None, 0.5, &None, &None);
    assert!(!pass);
    let (_, z, _) = w.engagement_check(&a, &b, EngState::NotEngaged, &Some("08:00".into()),
        &Some("08:00:15".into()), &None, 1., &None, &None);
    assert_eq!(z, 0.25);
}

#[test]
fn inclusive_opening_contact_counts_once_without_inheriting_an_earlier_tick() {
    for (times, expected) in [(vec![58.], 0.), (vec![60.], 0.5), (vec![60., 62.], 0.5)] {
        let mut w = fixture();
        for &t in &times {
            if t > 60. { w.hist.t.push(60.); }
            record(&mut w, t, Some(Aspect::Front), false);
        }
        if w.hist.t.len() == 1 { w.hist.t.push(60.); }
        w.hist.t.push(120.);
        let (_, z, message) = w.engagement_check(
            &Cmds::One("left".into()), &Cmds::One("right".into()), EngState::NotEngaged,
            &Some("08:01".into()), &Some("08:01:30".into()), &None, 1., &None, &None);
        assert_eq!(z, expected, "{message}");
    }
}

#[test]
fn participation_requires_a_real_tick_in_the_phase_without_requiring_first_contact() {
    let mut w = fixture();
    for t in [2., 26., 28., 30., 32.] { record(&mut w, t, Some(Aspect::Front), false); }
    w.hist.t.push(60.);
    let check = |a: &str, b: &str, face: Option<String>| {
        w.engagement_check(&Cmds::One("left".into()), &Cmds::One("right".into()),
            EngState::ContactInWindow, &Some(a.into()), &Some(b.into()), &None, 1., &None, &face)
    };
    let (pass, z, _) = check("08:00:24", "08:00:26", None);
    assert!(pass && z == 0.);
    let (pass, z, _) = check("08:00:27", "08:00:27", None);
    assert!(!pass && (z - 1. / 60.).abs() < 1e-6);
    let (pass, z, _) = check("08:00:40", "08:01", None);
    assert!(!pass && (z - 8. / 60.).abs() < 1e-6);
    let (pass, z, _) = check("08:00", "08:01", Some("rear".into()));
    assert!(!pass && z == 4.);
}

#[test]
fn paired_event_clocks_keep_the_sign_of_an_equal_timing_miss() {
    let mut w = fixture();
    for (id, mode) in [("opening", "missile"), ("closing", "melee")] {
        w.checkpoints.push(serde_json::from_value(json!({
            "id":id, "kind":"engagement", "state":"first_contact",
            "a":"left", "b":"right", "mode":mode, "at":"08:00:10", "sd":1
        })).unwrap());
    }
    assert!(w.evaluate()[..2].iter().all(|r| r.event_s.is_none()));
    record(&mut w, 2., None, true);
    record(&mut w, 18., Some(Aspect::Front), false);
    w.hist.t.push(60.);
    let results = w.evaluate();
    assert_eq!(results[0].value, results[1].value);
    assert_eq!(results[0].event_s, Some(2.));
    assert_eq!(results[1].event_s, Some(18.));
}

// Diagnostic for Waterloo's k_cav_squares: a corps includes its battery.
// This synthetic record isolates command membership with mode "any" held
// constant. It cannot identify the pair behind a particular replay's clock.
#[test]
fn battery_hit_starts_parent_clock_before_mounted_leaf_meets_line() {
    let s = json!({
        "name": "Corps contact clocks", "libraries": ["napoleonic"], "era": "napoleonic",
        "start": "08:00", "duration_h": 0.1, "dt": 2, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "corps", "name": "Cavalry corps", "side": "a", "children": [
                {"id": "horse", "name": "Horse", "units": [
                    {"type": "cuirassier", "men": 100, "at": [500, 700], "facing": 0}]},
                {"id": "guns", "name": "Battery", "units": [
                    {"type": "horse_art", "men": 54, "at": [300, 700], "facing": 0}]}
            ]},
            {"id": "division", "name": "Infantry division", "side": "b", "children": [
                {"id": "line", "name": "Line", "units": [
                    {"type": "br_line", "men": 100, "at": [500, 300], "facing": 180}]}
            ]}
        ],
        "checkpoints": [
            {"id": "parents", "kind": "engagement", "a": ["corps"], "b": ["division"],
             "state": "first_contact", "mode": "any", "at": "08:01:34", "sd": 1},
            {"id": "leaves", "kind": "engagement", "a": ["horse"], "b": ["line"],
             "state": "first_contact", "mode": "any", "at": "08:01:34", "sd": 1}
        ]
    });
    let mut w = World::from_json(&s.to_string()).unwrap();
    let element = |id: &str| w.cmds[w.cmd_ix[id]].all_elements[0];
    let (guns, horse, line) = (element("guns"), element("horse"), element("line"));
    w.hist.t.push(0.);
    w.t = 14.;
    w.fid.fire_tick.push((guns as u32, line as u32));
    w.fid_tick();
    w.hist.t.push(60.);
    let early = w.evaluate();
    assert_eq!(early[0].event_s, Some(14.));
    assert_eq!(early[1].event_s, None);

    w.t = 94.;
    w.els[horse].contacts.push((line as u32, Aspect::Front as u8));
    w.els[line].contacts.push((horse as u32, Aspect::Front as u8));
    w.fid_tick();
    w.hist.t.push(120.);
    let results = w.evaluate();
    assert_eq!(results[0].event_s, Some(14.));
    assert_eq!(results[1].event_s, Some(94.));
}
