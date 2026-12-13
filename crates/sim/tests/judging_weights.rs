//! Exercise the per-run closeness that feeds the weighted score, using synthetic observations.
use battlesim::{
    fidelity::{checkpoint_weight_points, weighted_fidelity, EngMin},
    geom::V2, world::Disposition, CheckResult, World,
};
use serde_json::json;

fn scene() -> serde_json::Value {
    json!({
        "name": "Scoring fixture", "start": "08:00", "duration_h": 1,
        "map": {"width": 1000, "height": 1000, "cell": 20},
        "sides": [
            {"id": "a", "name": "A", "retreat_bearing": 180},
            {"id": "b", "name": "B", "retreat_bearing": 0}
        ],
        "oob": [
            {"id": "left", "name": "Left", "side": "a"},
            {"id": "right", "name": "Right", "side": "b"}
        ],
        "checkpoints": []
    })
}

fn fixture(checkpoints: serde_json::Value) -> World {
    let mut scenario = scene();
    scenario["checkpoints"] = checkpoints;
    World::from_json(&scenario.to_string()).unwrap()
}

fn assert_credit(result: &CheckResult, expected: f32) {
    let actual = 2.0_f32.powf(-result.err);
    assert!(
        (actual - expected).abs() < 1e-6,
        "{} earned {actual}, expected {expected}",
        result.id
    );
}

#[test]
fn killed_captured_excludes_wounded_and_uses_the_requested_sample() {
    let mut w = fixture(json!([
        {"id":"all","kind":"losses","side":"a","min":0.55,"max":0.95},
        {"id":"both","kind":"losses","side":"a","count":"killed_captured","min":0.55,"max":0.95},
        {"id":"dead","kind":"losses","side":"a","count":"killed","absolute":true},
        {"id":"prisoners","kind":"losses","side":"a","count":"captured","absolute":true},
        {"id":"command","kind":"losses","command":"right","count":"killed_captured","absolute":true,"at":"08:01"},
        {"id":"ratio","kind":"loss_ratio","a":"a","b":"right","count":"killed_captured","at":"08:01"},
        {"id":"total_ratio","kind":"loss_ratio","a":"a","b":"right","count":"casualties"}
    ]));
    w.sides[0].men0 = 100.0;
    w.hist.t = vec![0.0, 60.0, 120.0];
    // At the end 32 killed + 10 captured + 26 wounded. Only all casualties
    // reach the lower bound of the illustrative 55–95% band.
    w.hist.side_killed[0] = vec![0.0, 16.0, 32.0];
    w.hist.side_captured[0] = vec![0.0, 4.0, 10.0];
    w.hist.side_losses[0] = vec![0.0, 30.0, 68.0];
    w.hist.cmd_killed[1] = vec![0.0, 2.0, 5.0];
    w.hist.cmd_captured[1] = vec![0.0, 3.0, 4.0];
    w.hist.cmd_losses[1] = vec![0.0, 10.0, 34.0];
    let r = w.evaluate();
    assert!(r[0].pass && !r[1].pass);
    assert_eq!(r[0].value, 0.68);
    assert_eq!(r[1].value, (r[2].value + r[3].value) / 100.0);
    assert_eq!((r[2].value, r[3].value), (32.0, 10.0));
    assert_eq!(r[4].value, 5.0);
    assert_eq!(r[5].value, 4.0);
    assert_eq!(r[6].value, 2.0);
}

#[test]
fn invalid_loss_counts_are_rejected_for_totals_and_ratios() {
    for check in [
        json!({"id":"bad","kind":"losses","side":"a","count":"killed_capture"}),
        json!({"id":"bad","kind":"loss_ratio","a":"left","b":"b","count":"killed_capture"}),
    ] {
        let mut scenario = scene();
        scenario["checkpoints"] = json!([check]);
        let err = World::from_json(&scenario.to_string()).err().unwrap();
        assert!(err.contains("checkpoint bad: unknown count 'killed_capture'"), "{err}");
    }
}

#[test]
fn disposition_uses_the_gaussian_tail_beyond_two_sigma() {
    let mut w = fixture(json!([{
        "id": "centre", "kind": "disposition", "command": "left", "at": "08:00",
        "pos": [100, 200], "pos_sd": 100
    }]));
    w.hist.t.push(0.0);
    w.hist.cmd_disp[0].push(Some(Disposition::default()));
    w.hist.cmd_pos[0].push(Some(V2::new(400.0, 200.0)));
    let check = &w.evaluate()[0];
    assert_eq!(check.value, 3.0);
    assert_credit(check, (-4.5_f32).exp());
}

#[test]
fn absent_command_earns_no_position_credit() {
    let mut w = fixture(json!([
        {"id": "centre", "kind": "disposition", "command": "left", "at": "08:00", "pos": [100, 200]},
        {"id": "point", "kind": "position", "command": "left", "at": "08:00", "pos": [100, 200]}
    ]));
    w.hist.t.push(0.0);
    w.hist.cmd_disp[0].push(None);
    w.hist.cmd_pos[0].push(None);
    for check in &w.evaluate()[..2] {
        assert!(!check.pass);
        assert_credit(check, 0.0);
    }
}

#[test]
fn engagement_uses_the_same_gaussian_for_a_three_sigma_miss() {
    let mut w = fixture(json!([{
        "id": "meeting", "kind": "engagement", "a": "left", "b": "right",
        "state": "first_contact", "at": "08:07", "sd": 2
    }]));
    w.hist.t = (0..=7).map(|m| m as f32 * 60.0).collect();
    w.fid.pairs.insert(
        (0, 1),
        vec![EngMin { m: 1, mask: 1, t0: 60.0, ..Default::default() }],
    );
    let check = &w.evaluate()[0];
    assert_eq!(check.value, 3.0);
    assert_credit(check, (-4.5_f32).exp());
}

#[test]
fn every_hard_violation_reduces_credit() {
    let mut w = fixture(json!([]));
    for count in [0, 1, 15, 16, 99] {
        w.fid.phys[0] = f64::from(count);
        assert_credit(&w.physical_checks()[0], 1.0 / (1 + count) as f32);
    }
}

#[test]
fn soft_physical_checks_use_the_full_gaussian() {
    let mut w = fixture(json!([]));
    // 30% facing away with a 10% tolerance and 15% melee gaps with a 5% tolerance.
    w.fid.phys[5] = 30.0;
    w.fid.phys[6] = 15.0;
    w.fid.phys_den[5] = 100.0;
    w.fid.phys_den[6] = 100.0;
    for check in &w.physical_checks()[5..] {
        assert_credit(check, (-4.5_f32).exp());
    }
}

#[test]
fn shape_cannot_hide_a_misplaced_centre() {
    let mut w = fixture(json!([
        {"id":"block","kind":"disposition","command":"left","at":"08:00",
         "pos":[100,100],"pos_sd":100,"front":100,"depth":20,"facing":0}
    ]));
    w.hist.t.push(0.0);
    w.hist.cmd_disp[0].push(Some(Disposition { front: 100., depth: 20., ..Default::default() }));
    w.hist.cmd_pos[0].push(Some(V2::new(300., 100.)));
    let r = w.evaluate();
    assert!(!r[0].pass);
    assert_credit(&r[0], (-2.0_f32).exp());
}

#[test]
fn winner_labels_leave_observations_and_objective_evidence_unchanged() {
    for expected in [None, Some("a"), Some("b")] {
        let mut checks = vec![
            json!({"id":"meeting","grade":"A","kind":"contact","command":"left"}),
            json!({"id":"collapse","grade":"A","kind":"army_breaks","side":"a"}),
        ];
        if let Some(side) = expected {
            checks.insert(1, json!({"id":"victory","grade":"A","kind":"winner","side":side}));
        }
        let mut w = fixture(json!(checks));
        w.grading.physical = 0.0;
        w.sides[0].broken_t = Some(60.0);
        let ids: Vec<_> = w.checkpoints.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["meeting", "collapse"]);
        for (winner, label) in [(Some(0), Some("a")), (Some(1), Some("b")), (None, None)] {
            w.winner = winner;
            assert_eq!(w.summary().winner.as_deref(), label);
            let results = w.evaluate();
            assert!(results.iter().all(|r| r.id != "victory"));
            assert_eq!(results[0].id, "meeting");
            assert_eq!(results[1].id, "collapse");
            assert!(!results[0].pass && results[1].pass);
            // Each aspect has a single grade-A observation. A winner label
            // would double the evidence for the objective if it survived.
            let points = checkpoint_weight_points(&w.grading, &results);
            assert_eq!(&points[..2], &[50.0, 50.0]);
            assert_eq!(weighted_fidelity(&points, results.iter().map(CheckResult::closeness)), 50.0);
        }
    }
}

#[test]
fn legacy_winner_fields_and_ids_are_validated_before_filtering() {
    for (checks, reason) in [
        (json!([{"id":"win","kind":"winner","side":"missing"}]), "unknown side"),
        (json!([{"id":"win","kind":"winner","side":"a","grade":"A+"}]), "unknown grade"),
        (json!([{"id":"win","kind":"winner","side":"a","aspect":"objectve"}]), "unknown aspect"),
        (json!([{"id":"win","kind":"winner","side":"a"},
                {"id":"win","kind":"army_breaks","side":"b"}]), "duplicate"),
    ] {
        let mut s = scene();
        s["checkpoints"] = checks;
        let error = World::from_json(&s.to_string()).err().expect("invalid winner accepted");
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn first_contact_obeys_kind_face_and_both_edges_within_one_minute() {
    let mut w = fixture(json!([
        {"id":"early","kind":"engagement","a":"left","b":"right","state":"first_contact",
         "from":"08:00:12","to":"08:00:40","at":"08:00:12","sd":0.5},
        {"id":"flank","kind":"engagement","a":"left","b":"right","state":"first_contact",
         "on":"flank","at":"08:00:25","sd":0.5},
        {"id":"absent","kind":"engagement","a":"left","b":"right","state":"not_engaged",
         "from":"08:00:18","to":"08:00:38","sd":0.5},
        {"id":"contact","kind":"engagement","a":"left","b":"right","state":"engaged",
         "from":"08:00","to":"08:01","sd":0.5}
    ]));
    w.hist.t = vec![0.,60.];
    w.fid.pairs.insert((0,1), vec![
        EngMin { m:1, mask:2, t0:2., t1:2., w:0. },
        EngMin { m:1, mask:1, t0:8., t1:16., w:0. },
        EngMin { m:1, mask:33, t0:40., t1:40., w:0. }
    ]);
    let results = w.evaluate();
    assert_eq!(results[0].value, 0.0);
    assert_eq!(results[1].value, 0.5);
    assert_eq!(results[2].value, 0.0);
    assert_eq!(results[3].value, 0.0);
}

#[test]
fn the_open_end_of_a_forbidden_window_is_not_an_escape_route() {
    let mut w = fixture(json!([{
        "id":"hold","kind":"army_breaks","side":"a","never":true,"to":"09:00"
    }]));
    w.sides[0].broken_t = Some(0.0);
    assert_credit(&w.evaluate()[0], 0.25);
}

#[test]
fn malformed_weighting_and_empty_observations_are_rejected() {
    for cp in [
        json!({"kind":"disposition","command":"left","at":"08:01"}),
        json!({"kind":"disposition","command":"left","at":"08:01","pos":[0,0],"pos_sd":0}),
        json!({"kind":"position","command":"left","at":"08:00:65","pos":[0,0]}),
        json!({"kind":"position","command":"left","at":"08:00:05:45","pos":[0,0]}),
        json!({"kind":"contact","command":"left","from":"08:10","to":"08:05"}),
    ] {
        let mut cp = cp;
        cp["id"] = "bad".into();
        let mut scene = scene();
        scene["checkpoints"] = json!([cp]);
        assert!(World::from_json(&scene.to_string()).is_err(), "{scene}");
    }
    for weights in [json!({"objective":-1}), json!({"objectve":3})] {
        let mut scene = scene();
        scene["grading"] = weights;
        assert!(World::from_json(&scene.to_string()).is_err());
    }
}

#[test]
fn a_zone_prohibition_applies_only_in_its_window() {
    let mut s = scene();
    s["zones"] = json!([{"id":"rise","shape":"rect","c":[100,100],"size":[40,40]}]);
    s["checkpoints"] = json!([
        {"id":"early","kind":"zone_held","zone":"rise","side":"a","never":true,"from":"08:00","to":"08:01"},
        {"id":"late","kind":"zone_held","zone":"rise","side":"a","never":true,"at":"08:02"},
        {"id":"before","kind":"zone_held","zone":"rise","side":"b","at":"08:01:30"}
    ]);
    let mut w = World::from_json(&s.to_string()).unwrap();
    w.hist.t = vec![0.,60.,120.];
    w.hist.zone_owner[0] = vec![-1,1,0];
    let results = w.evaluate();
    assert!(results[0].pass && !results[1].pass && results[2].pass);
}
