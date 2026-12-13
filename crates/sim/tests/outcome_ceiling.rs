//! Defining outcomes cap each run independently of the weighted score.
use battlesim::{
    fidelity::{checkpoint_weight_points, outcome_ceiling, weighted_fidelity},
    scenario::Grading,
    CheckResult, World,
};
use serde_json::{json, Value};

fn fixture(grading: Value) -> Result<World, String> {
    let scene = json!({
        "name": "Outcome checks", "duration_h": 1,
        "map": {"width": 1000, "height": 1000},
        "sides": [{"id":"a","name":"A","retreat_bearing":180},
                  {"id":"b","name":"B","retreat_bearing":0}],
        "oob": [{"id":"left","name":"Left","side":"a"},
                {"id":"right","name":"Right","side":"b"}],
        "grading": grading,
        "checkpoints": [
            {"id":"win","kind":"winner","side":"b"},
            {"id":"dead","kind":"losses","side":"a","count":"killed","absolute":true,"min":40000},
            {"id":"prisoners","kind":"losses","side":"a","count":"captured","absolute":true,"min":4000},
            {"id":"combined","kind":"losses","side":"a","count":"killed_captured","min":0.4},
            {"id":"total","kind":"losses","side":"a","max":0.5},
            {"id":"local","kind":"losses","command":"left","count":"casualties","min":0.4},
            {"id":"ratio","kind":"loss_ratio","a":"a","b":"b","min":2},
            {"id":"surrender","kind":"losses","side":"a","count":"surrendered","max":0.1},
            {"id":"missing_bounds","kind":"losses","side":"a"},
            {"id":"reversed","kind":"losses","side":"a","min":0.6,"max":0.5},
            {"id":"negative","kind":"losses","side":"a","min":-0.1},
            {"id":"unscored","kind":"losses","side":"a","max":0.5,"aspect":"setup"}
        ]
    });
    World::from_json(&scene.to_string())
}

#[test]
fn nine_thousand_deaths_against_forty_thousand_caps_either_winner_at_22_5() {
    let mut w = fixture(json!({"outcome_checks":["dead"]})).unwrap();
    w.hist.t.push(0.0);
    w.hist.side_killed[0].push(9000.0);
    let defaults = fixture(json!({})).unwrap().grading;
    for winner in [Some(0), Some(1), None] {
        w.winner = winner;
        let mut checks = w.evaluate();
        assert!(checks.iter().all(|c| c.id != "win"));
        let points = checkpoint_weight_points(&w.grading, &checks);
        let weighted = weighted_fidelity(&points, checks.iter().map(CheckResult::closeness));
        let cap = outcome_ceiling(&w.grading, &checks);
        assert!(weighted > 30.0);
        assert!((weighted.min(cap) - 22.5).abs() < 0.0001);
        assert_eq!(outcome_ceiling(&Grading::default(), &checks), 100.0);
        assert_eq!(outcome_ceiling(&defaults, &checks), 100.0);
        checks.retain(|c| c.id != "dead");
        assert_eq!(outcome_ceiling(&w.grading, &checks), 0.0);
    }
}

#[test]
fn weakest_named_outcome_sets_the_ceiling_for_both_under_and_overestimates() {
    let mut w = fixture(json!({"outcome_checks":["prisoners","combined","total","local"]})).unwrap();
    w.sides[0].men0 = 100000.0;
    w.cmds[w.cmd_ix["left"]].men0 = 100000.0;
    w.hist.t.push(0.0);
    w.hist.side_killed[0].push(40000.0);
    w.hist.side_captured[0].push(1000.0);
    w.hist.side_losses[0].push(80000.0);
    w.hist.cmd_losses[w.cmd_ix["left"]].push(80000.0);
    let cap = |w: &World| outcome_ceiling(&w.grading, &w.evaluate());
    assert_eq!(cap(&w), 25.0);
    w.hist.side_captured[0][0] = 4000.0;
    assert!((cap(&w) - 62.5).abs() < 0.0001);
    w.hist.side_losses[0][0] = 50000.0;
    assert_eq!(cap(&w), 100.0);
    w.hist.side_killed[0][0] = 16000.0;
    assert_eq!(cap(&w), 50.0);
}

#[test]
fn absent_count_and_observed_zero_have_different_outcomes() {
    let mut w = fixture(json!({"outcome_checks":["total"]})).unwrap();
    w.hist.t = vec![0.0, 60.0];
    w.hist.side_losses[0].push(0.0);
    let cap = |w: &World| outcome_ceiling(&w.grading, &w.evaluate());
    // The first tick had no losses. The last has a timestamp only.
    assert_eq!(cap(&w), 0.0);
    let results = w.evaluate();
    let total = results.iter().find(|c| c.id == "total").unwrap();
    assert!(!total.pass && total.value == -1.0);
    w.hist.side_losses[0].push(0.0);
    assert_eq!(cap(&w), 100.0);

    // Deaths alone exceed the lower bound. Combined losses still need a
    // prisoner count at the same tick, even when that count is zero.
    w.grading.outcome_checks = vec!["combined".into()];
    w.sides[0].men0 = 100000.0;
    w.hist.side_killed[0] = vec![0.0, 50000.0];
    w.hist.side_captured[0].push(0.0);
    assert_eq!(cap(&w), 0.0);
    w.hist.side_captured[0].push(0.0);
    assert_eq!(cap(&w), 100.0);
}

#[test]
fn a_missing_ratio_input_is_distinct_from_a_zero_denominator() {
    let mut w = fixture(json!({})).unwrap();
    w.hist.count_t.push(0.0);
    w.hist.side_losses[0].push(100.0);
    let ratio = |w: &World| w.evaluate().into_iter().find(|c| c.id == "ratio").unwrap();
    assert!(ratio(&w).measured.contains("no count observation"));
    w.hist.side_losses[1].push(0.0);
    assert!(ratio(&w).measured.contains("zero casualties"));
    w.hist.side_losses[1][0] = 50.0;
    assert_eq!(ratio(&w).value, 2.0);
    w.hist.side_losses[0].clear();
    assert!(ratio(&w).measured.contains("no count observation"));
}

#[test]
fn outcome_references_must_be_unique_scored_loss_bands() {
    for ids in [
        json!(["unknown"]), json!(["dead","dead"]), json!(["win"]), json!(["ratio"]),
        json!(["surrender"]), json!(["missing_bounds"]), json!(["reversed"]),
        json!(["negative"]), json!(["unscored"]),
    ] {
        let err = fixture(json!({"outcome_checks":ids})).err().unwrap();
        assert!(err.contains("grading.outcome_checks"), "{err}");
    }
    let err = fixture(json!({"losses":0,"outcome_checks":["dead"]})).err().unwrap();
    assert!(err.contains("positive aspect weight"), "{err}");
}
