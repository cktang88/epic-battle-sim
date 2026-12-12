//! Check historical observations against a known trajectory, independent of movement AI.
use battlesim::{geom::V2, world::Disposition, World};
use serde_json::json;

fn recorded_world(checkpoints: serde_json::Value) -> World {
    let scenario = json!({
        "name": "Position history", "start": "08:00", "duration_h": 0.025,
        "map": {"width": 500, "height": 500},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180}],
        "oob": [{"id": "wing", "name": "Wing", "side": "a", "leader": {"name": "Leader"}}],
        "checkpoints": checkpoints
    });
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    // The final interval is only 30 s. The leader travels independently of the wing.
    w.t = 90.0;
    w.hist.t = vec![0.0, 60.0, 90.0];
    w.hist.cmd_pos[0] = vec![Some(V2::new(100.0, 300.0)), Some(V2::new(160.0, 180.0)), Some(V2::new(190.0, 120.0))];
    w.hist.leader_pos[0] = vec![Some(V2::new(100.0, 350.0)), Some(V2::new(220.0, 290.0)), Some(V2::new(280.0, 260.0))];
    let shape = |bearing: f32, front, depth, spread: f32| {
        Some(Disposition { facing: bearing.to_radians(), front, depth, spread: spread.to_radians() })
    };
    w.hist.cmd_disp[0] = vec![shape(350.0, 100.0, 20.0, 0.0), shape(10.0, 140.0, 40.0, 12.0), shape(20.0, 160.0, 50.0, 18.0)];
    w
}

#[test]
fn command_and_leader_use_elapsed_seconds_between_actual_samples() {
    let w = recorded_world(json!([
        {"id":"wing", "kind":"position", "command":"wing", "at":"08:00:15", "pos":[115,270], "tol":1},
        {"id":"leader", "kind":"position", "command":"wing", "leader":true, "at":"08:01:10", "pos":[240,280], "tol":1}
    ]));
    assert_eq!(w.parse_t("08:01:10"), 70.0);
    for result in &w.evaluate()[..2] {
        assert!(result.pass && result.value.abs() < 1e-4, "{result:?}");
    }
}

#[test]
fn disposition_interpolates_the_shape_and_turns_through_north() {
    let w = recorded_world(json!([
        {"id":"turn", "kind":"disposition", "command":"wing", "at":"08:00:30",
         "pos":[130,240], "pos_sd":1, "facing":0, "facing_sd":1,
         "front":120, "front_sd":1, "depth":30, "depth_sd":1, "spread_sd":12}
    ]));
    let results = w.evaluate();
    let turn = &results[0];
    assert!(turn.pass, "{turn:?}");
    assert_eq!(turn.z.len(), 5);
    for (name, z) in &turn.z {
        // Spread is measured against zero, so the interpolated 6° contributes 0.5 sigma.
        let expected = if name == "spread" { 0.5 } else { 0.0 };
        assert!((z - expected).abs() < 1e-4, "{name}: {turn:?}");
    }
}

#[test]
fn a_partial_recording_does_not_extend_its_first_or_last_position() {
    let mut w = recorded_world(json!([
        {"id":"before", "kind":"position", "command":"wing", "at":"08:00", "pos":[100,300]},
        {"id":"after", "kind":"disposition", "command":"wing", "at":"08:01:30", "pos":[190,120]}
    ]));
    w.hist.t = vec![2.0, 62.0, 88.0];
    for result in &w.evaluate()[..2] {
        assert!(!result.pass && result.value == -1.0, "{result:?}");
    }
}

#[test]
fn missing_samples_block_interpolation_but_leave_exact_observations_available() {
    let mut w = recorded_world(json!([
        {"id":"leaving", "kind":"position", "command":"wing", "at":"08:00:30", "pos":[130,240]},
        {"id":"returning", "kind":"disposition", "command":"wing", "at":"08:01:15", "pos":[175,150]},
        {"id":"absent_leader", "kind":"position", "command":"wing", "leader":true, "at":"08:01:15", "pos":[250,275]},
        {"id":"start", "kind":"position", "command":"wing", "at":"08:00", "pos":[100,300]},
        {"id":"end", "kind":"position", "command":"wing", "at":"08:01:30", "pos":[190,120]}
    ]));
    w.hist.cmd_pos[0][1] = None;
    w.hist.cmd_disp[0][1] = None;
    w.hist.leader_pos[0][1] = None;
    let results = w.evaluate();
    for result in &results[..3] {
        assert!(!result.pass && result.value == -1.0, "{result:?}");
    }
    for result in &results[3..5] {
        assert!(result.pass && result.value == 0.0, "{result:?}");
    }
}

#[test]
fn a_change_of_population_is_not_a_march_between_the_two_centres() {
    let mut w = recorded_world(json!([
        {"id":"mixed","kind":"position","command":"wing","at":"08:00:30","pos":[130,240]},
        {"id":"mixed_shape","kind":"disposition","command":"wing","at":"08:00:30","pos":[130,240]},
        {"id":"flight","kind":"position","command":"wing","at":"08:01","pos":[160,180]},
        {"id":"leader","kind":"position","command":"wing","leader":true,"at":"08:00:30","pos":[160,320]}
    ]));
    w.hist.cmd_disp[0][1] = None;
    let r = w.evaluate();
    assert!(!r[0].pass && !r[1].pass);
    assert!(r[2].pass && r[3].pass);
}

#[test]
fn recording_uses_elapsed_minutes_and_retains_one_final_state() {
    let mut w = recorded_world(json!([]));
    w.hist.t.clear();
    w.t = 0.;
    w.dt = 7.;
    w.duration = 420.;
    w.run_to_end();
    assert_eq!(w.hist.t, [0.,63.,126.,182.,245.,301.,364.,420.]);
}
