//! Compare historical claims against synthetic trajectories, without running a battle.
use battlesim::{geom::V2, world::Disposition, World};
use serde_json::{json, Value};

fn scenario(checks: Value) -> Value {
    json!({
        "name":"Relationships", "start":"08:00", "duration_h":1,
        "map":{"width":4000,"height":4000},
        "sides":[{"id":"a","name":"Army","retreat_bearing":180}],
        "oob":[{"id":"centre","name":"Centre","side":"a","leader":{"name":"Chief"}},
               {"id":"west","name":"First wing","side":"a"},
               {"id":"east","name":"Second wing","side":"a"}],
        "checkpoints":checks
    })
}

fn observed(checks: Value) -> World {
    let mut w = World::from_json(&scenario(checks).to_string()).unwrap();
    w.hist.t = vec![0., 60.];
    for (i, x) in [1500., 1300., 1700.].into_iter().enumerate() {
        w.hist.cmd_pos[i] = vec![Some(V2::new(x, 1000.)), Some(V2::new(x + 800., 1200.))];
        w.hist.cmd_disp[i] = vec![Some(Disposition::default()); 2];
    }
    w.hist.leader_pos[0] = vec![Some(V2::new(1500., 1100.)), Some(V2::new(2300., 1300.))];
    w
}

fn check(relation: Value) -> Value {
    json!({"id":"shape", "kind":"disposition","command":"centre","at":"08:00:30",
           "relation":relation,"pos":[10,20],"pos_sd":100,"facing":0,"facing_sd":20})
}

#[test]
fn common_translation_and_reference_order_do_not_change_a_between_claim() {
    let mut w = observed(json!([check(json!({"kind":"between","a":"west","b":"east","axis":"x"}))]));
    for _ in 0..2 {
        let result = &w.evaluate()[0];
        assert!(result.pass && result.closeness() == 1.0, "{result:?}");
        assert!(result.z.iter().any(|(k,z)| k == "map" && *z > 10.));
        w.hist.cmd_pos.swap(1, 2);
        for p in w.hist.cmd_pos.iter_mut().flatten().flatten() {
            p.x += 300.;
        }
    }
    w.hist.cmd_pos[0] = w.hist.cmd_pos[2].iter().map(|x| x.map(|p| p + V2::new(200.,0.))).collect();
    let result = &w.evaluate()[0];
    assert!(!result.pass && (result.closeness() - (-2.0f32).exp()).abs() < 1e-6);
}

#[test]
fn a_signed_offset_detects_a_mirror_even_at_the_same_distance() {
    let mut w = observed(json!([check(json!({"kind":"offset","reference":"west",
        "x":[0,null],"y":[-10,10],"within_m":250}))]));
    assert!(w.evaluate()[0].pass);
    w.hist.cmd_pos.swap(1, 2);
    let result = &w.evaluate()[0];
    assert!(!result.pass && result.value == 2.0);
    for p in w.hist.cmd_pos[1].iter_mut().flatten() { p.x -= 650.; }
    let result = &w.evaluate()[0];
    assert!(!result.pass && result.value == 2.0); // 450 m away, 200 m over the cap
}

#[test]
fn leader_moves_with_a_supported_centre_and_never_borrows_an_old_reference() {
    let mut w = observed(json!([{
        "id":"leader","kind":"position","command":"centre","leader":true,
        "pos":[10,20],"tol":100,"at":"08:00:30",
        "relation":{"kind":"near","reference":"centre","within_m":100}
    }]));
    assert!(w.evaluate()[0].pass);
    w.hist.cmd_disp[0][1] = None;
    let r = &w.evaluate()[0];
    assert!(!r.pass && r.closeness() == 0.0);
    assert_eq!(r.z.len(), 1);
    assert_eq!(r.z[0].0, "map");
}

#[test]
fn a_sector_constrains_only_the_supported_axes_and_preserves_shape() {
    let mut w = observed(json!([check(json!({"kind":"sector","x":[1400,2000],"y":[1100,1100]}))]));
    assert_eq!(w.evaluate()[0].closeness(), 1.);
    for p in w.hist.cmd_pos[0].iter_mut().flatten() { p.y += 50.; }
    assert!(w.evaluate()[0].pass); // inferred line within one sigma
    for d in w.hist.cmd_disp[0].iter_mut().flatten() { d.facing = 90.0_f32.to_radians(); }
    assert!(!w.evaluate()[0].pass);
    w.hist.cmd_disp[0].fill(None);
    assert_eq!(w.evaluate()[0].closeness(), 0.0);
}

#[test]
fn invalid_references_and_empty_or_reversed_intervals_fail_at_load() {
    for rel in [
        json!({"kind":"near","reference":"missing","within_m":100}),
        json!({"kind":"near","reference":"centre","within_m":100}),
        json!({"kind":"near","reference":"west","within_m":0}),
        json!({"kind":"between","a":"west","b":"west","axis":"x"}),
        json!({"kind":"sector","x":[1,-1]}),
        json!({"kind":"sector","x":[null,null]}),
        json!({"kind":"offset","reference":"west","z":[1,2]}),
        json!({"kind":"offset","reference":"west"}),
    ] {
        let scene = scenario(json!([check(rel)]));
        assert!(World::from_json(&scene.to_string()).is_err(), "{scene}");
    }
}

#[test]
fn eliminating_the_formation_or_never_having_an_event_cannot_improve_the_score() {
    let mut w = observed(json!([
        {"id":"line","kind":"disposition","command":"centre","at":"08:00",
         "pos":[1500,1000],"pos_sd":50,"facing":90,"facing_sd":30},
        {"id":"break","kind":"army_breaks","side":"a","from":"08:00","to":"08:01"}
    ]));
    let r = w.evaluate();
    assert!(r[0].closeness() > 0.);
    assert_eq!(r[1].closeness(), 0.);
    w.hist.cmd_disp[0].fill(None);
    w.sides[0].broken_t = Some(5500.);
    let changed = w.evaluate();
    assert_eq!(changed[0].closeness(), 0.);
    assert!(changed[1].closeness() > r[1].closeness());
}

#[test]
fn distance_uncertainty_does_not_make_the_wrong_side_a_pass() {
    let w = observed(json!([{
        "id":"reserve","kind":"disposition","command":"centre","at":"08:00:30",
        "relation":{"kind":"offset","reference":"east","x":[137,137]},
        "pos_sd":500
    }]));
    let r = &w.evaluate()[0];
    assert!(r.value < 1.0 && !r.pass);
}

#[test]
fn crossing_a_retreat_marker_in_flight_is_not_an_orderly_withdrawal() {
    // Livy 44.40.8, Pydna. The Paelignians retreat 230 m in the reconstruction.
    let mut w = observed(json!([
        {"id":"withdrawal","kind":"disposition","command":"centre","at":"08:01",
         "pos":[1500,1230],"pos_sd":200},
        {"id":"location","kind":"position","command":"centre","at":"08:01",
         "pos":[1500,1230],"tol":200}
    ]));
    w.hist.cmd_pos[0][1] = Some(V2::new(1500., 1000.));
    let before = w.evaluate()[0].closeness();
    assert!(before > 0.5 && before < 0.52);
    w.hist.cmd_pos[0][1] = Some(V2::new(1500., 1230.));
    assert!(w.evaluate()[0].pass);
    w.hist.cmd_disp[0][1] = None;
    let r = w.evaluate();
    assert!(!r[0].pass && r[0].closeness() == 0.0);
    assert_eq!(r[0].z, vec![("pos".to_owned(), 0.)]);
    assert!(r[1].pass);
}
