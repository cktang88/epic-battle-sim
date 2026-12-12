//! Score surrender orders on the count clock. Both sides already lost men
//! to pursuit, so even the denominator of a ratio depends on the loss type.
use battlesim::{
    combat::Cause,
    fidelity::{checkpoint_weight_points, weighted_fidelity},
    scenario::{CheckTest, OrderKind, OrderSpec, Scenario},
    CheckResult, World,
};
use serde_json::{json, Value};

fn surrender(w: &mut World, command: &str) {
    let order = OrderSpec { kind: OrderKind::Surrender, ..Default::default() };
    w.set_order(w.cmd_ix[command], order, true);
}

fn battle(checkpoints: Value) -> (World, f32, f32) {
    let spec = json!({
        "name":"Surrender ledger","libraries":["ancient"],"era":"ancient",
        "start":"08:00","dt":2,"duration_h":0.025,"map":{"width":2000,"height":2000},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},
                 {"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"army","name":"Army","side":"a","children":[
                {"id":"wing","name":"Wing","children":[
                    {"id":"front","name":"Front","units":[
                        {"type":"roman_legionary","men":100,"at":[400,1700],"facing":0}]},
                    {"id":"reserve","name":"Reserve","units":[
                        {"type":"roman_legionary","men":100,"at":[800,1700],"facing":0}]}
                ]},
                {"id":"centre","name":"Centre","units":[
                    {"type":"roman_legionary","men":200,"at":[1200,1700],"facing":0}]}
            ]},
            {"id":"enemy","name":"Enemy","side":"b","children":[
                {"id":"guard","name":"Guard","units":[
                    {"type":"roman_legionary","men":50,"at":[400,300],"facing":180}]},
                {"id":"rear","name":"Rear","units":[
                    {"type":"roman_legionary","men":60,"at":[800,300],"facing":180}]}
            ]}
        ],
        "grading":{"physical":0},
        "checkpoints":checkpoints
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.step();
    let front = w.cmds[w.cmd_ix["front"]].elements[0];
    let guard = w.cmds[w.cmd_ix["guard"]].elements[0];
    w.casualties(front, 20.0, Cause::Pursuit, 0.0);
    w.casualties(guard, 10.0, Cause::Pursuit, 0.0);
    let (killed, captured) = (w.els[front].killed, w.els[front].captured);
    assert!(killed > 0.0 && captured > 0.0 && w.els[guard].captured > 0.0);
    assert_eq!(w.els[front].surrendered, 0.0);

    surrender(&mut w, "guard");
    w.step(); // 4 s: B has surrendered 40 men
    surrender(&mut w, "front");
    w.step(); // 6 s: A has surrendered 80 men
    assert_eq!(w.els[front].surrendered, 80.0);
    surrender(&mut w, "centre");
    surrender(&mut w, "rear");
    w.run_to_end(); // from 8 s: A has surrendered 280 men and B 100
    (w, killed, captured)
}

fn passed(checks: &[CheckResult], id: &str, expected: f32) {
    let check = checks.iter().find(|c| c.id == id).unwrap();
    assert!(check.pass && (check.value - expected).abs() < 1e-4, "{check:?}");
    assert_eq!(check.closeness(), 1.0);
}

#[test]
fn surrender_is_a_subset_of_captures_and_counts_only_once_in_casualties() {
    let (w, killed, captured) = battle(json!([
        {"id":"before","kind":"losses","side":"a","count":"surrendered","at":"08:00:05","max":0},
        {"id":"pursuit","kind":"losses","command":"wing","count":"captured","at":"08:00:05","absolute":true},
        {"id":"exact","kind":"losses","command":"front","count":"surrendered","at":"08:00:06","absolute":true,"min":80},
        {"id":"after","kind":"losses","side":"a","count":"surrendered","at":"08:00:07","max":0.2},
        {"id":"wing","kind":"losses","command":"wing","count":"surrendered","min":0.4},
        {"id":"army","kind":"losses","command":"army","count":"surrendered","absolute":true},
        {"id":"side","kind":"losses","side":"a","count":"surrendered","absolute":true},
        {"id":"prisoners","kind":"losses","side":"a","count":"captured","absolute":true},
        {"id":"dead","kind":"losses","command":"wing","count":"killed","absolute":true},
        {"id":"total","kind":"losses","side":"a","count":"casualties","absolute":true}
    ]));
    let checks = w.evaluate();
    passed(&checks, "before", 0.0);
    passed(&checks, "pursuit", captured);
    passed(&checks, "exact", 80.0);
    passed(&checks, "after", 0.2);
    passed(&checks, "wing", 0.4);
    passed(&checks, "army", 280.0);
    passed(&checks, "side", 280.0);
    passed(&checks, "prisoners", 280.0 + captured);
    passed(&checks, "dead", killed);
    passed(&checks, "total", 300.0);
}

#[test]
fn no_surrender_is_exactly_zero_and_cannot_establish_a_ratio() {
    let (w, _, _) = battle(json!([
        {"id":"missing","kind":"losses","command":"reserve","count":"surrendered","absolute":true,"min":1},
        {"id":"forbidden","kind":"losses","command":"front","count":"surrendered","max":0},
        {"id":"none","kind":"losses","command":"reserve","count":"surrendered","max":0},
        {"id":"zero_both","kind":"loss_ratio","a":"a","b":"b","count":"surrendered","at":"08:00:02","max":1},
        {"id":"zero_base","kind":"loss_ratio","a":"army","b":"reserve","count":"surrendered","min":2}
    ]));
    let checks = w.evaluate();
    passed(&checks, "none", 0.0);
    for id in ["missing", "forbidden", "zero_both", "zero_base"] {
        let check = checks.iter().find(|c| c.id == id).unwrap();
        assert!(!check.pass && check.closeness() == 0.0, "{check:?}");
        assert!(check.err.is_finite() && check.value.is_finite());
        if check.id.starts_with("zero_") {
            assert!(check.measured.contains("undefined ratio"), "{check:?}");
        }
    }
}

#[test]
fn ratios_score_absolute_surrenders_on_both_sides_at_the_same_completed_tick() {
    let (w, _, _) = battle(json!([
        {"id":"before","kind":"loss_ratio","a":"a","b":"guard","count":"surrendered","at":"08:00:05","max":0},
        {"id":"after","kind":"loss_ratio","a":"wing","b":"b","count":"surrendered","at":"08:00:07","min":2,"max":2},
        {"id":"sides","kind":"loss_ratio","a":"a","b":"b","count":"surrendered","min":2.8},
        {"id":"reverse","kind":"loss_ratio","a":"enemy","b":"wing","count":"surrendered","max":1.25},
        {"id":"miss","kind":"loss_ratio","a":"a","b":"guard","count":"surrendered","min":14}
    ]));
    let checks = w.evaluate();
    passed(&checks, "before", 0.0);
    passed(&checks, "after", 2.0);
    passed(&checks, "sides", 2.8);
    passed(&checks, "reverse", 1.25);
    let miss = checks.iter().find(|c| c.id == "miss").unwrap();
    assert!(!miss.pass && miss.value == 7.0);
    assert!((miss.closeness() - 0.5).abs() < 1e-6);
    // Four full-credit checks and one half-credit check, all equally weighted.
    let points = checkpoint_weight_points(&w.grading, &checks);
    let score = weighted_fidelity(&points, checks.iter().map(CheckResult::closeness));
    assert!((score - 90.0).abs() < 1e-4, "{score}");
}

#[test]
fn thermopylae_scores_theban_surrender_separately_and_preserves_each_checkpoint_budget() {
    let w = World::from_json(include_str!("../../../scenarios/thermopylae.json")).unwrap();
    let id = "thebans_surrendered";
    let cp = w.checkpoints.iter().find(|c| c.id == id).unwrap();
    assert_eq!(cp.grade, "B");
    assert_eq!(cp.aspect(), "surrender");
    assert!(matches!(&cp.test, CheckTest::Losses {
        command: Some(cmd), side: None, count: Some(count), absolute: false, at: None, min, max
    } if cmd == "thebans" && count == "surrendered" && *min == Some(0.5) && *max == Some(1.0)));
    assert!(!w.checkpoints.iter().any(|c| c.id == "thebans_captured"));

    // Allocation needs only the checks and grades. Reconstruct the former
    // single losses aspect, including the Thebans' 2 of 14 evidence points.
    let mut checks = w.evaluate();
    let i = checks.iter().position(|c| c.id == id).unwrap();
    let current = checkpoint_weight_points(&w.grading, &checks);
    let mut former = w.grading.clone();
    former.losses = 1.0;
    checks[i].aspect = "losses".into();
    let previous = checkpoint_weight_points(&former, &checks);
    assert!((current[i] - 100.0 / 16.5 * 2.0 / 14.0).abs() < 1e-6);
    for (check, (new, old)) in checks.iter().zip(current.iter().zip(&previous)) {
        assert!((new - old).abs() < 1e-6, "{}: {old} -> {new}", check.id);
    }
}

#[test]
fn cowpens_scores_a_surrender_in_the_71st_separately_from_all_british_prisoners() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/cowpens.json");
    let w = World::new(Scenario::load(path).unwrap(), None).unwrap();
    let check = |id: &str| w.checkpoints.iter().find(|c| c.id == id).unwrap();
    let regiment = check("cp_71st_surrender");
    assert_eq!(regiment.grade, "C");
    assert_eq!(regiment.aspect(), "surrender");
    assert!(matches!(&regiment.test, CheckTest::Losses {
        command: Some(cmd), side: None, count: Some(count), absolute: true, at: None, min, max: None
    } if cmd == "71st" && count == "surrendered" && *min == Some(1.0)));

    let army = check("cp_br_captured");
    assert_eq!(army.grade, "B");
    assert_eq!(army.aspect(), "losses");
    assert!(matches!(&army.test, CheckTest::Losses {
        side: Some(side), command: None, count: Some(count), absolute: false, at: None, min, max
    } if side == "br" && count == "captured" && *min == Some(0.45) && *max == Some(0.6)));
    let checks = w.evaluate();
    let points = checkpoint_weight_points(&w.grading, &checks);
    for cp in [regiment, army] {
        let i = checks.iter().position(|c| c.id == cp.id).unwrap();
        assert!(points[i] > 0.0, "{} has no weight", cp.id);
    }
}
