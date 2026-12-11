//! Micro test of Tuning::turn_commit_k (facing_jitter_report.md): two lines of formed foot face each
//! other 140 m apart and shoot it out, the second line's bodies staggered (half a body to the side,
//! 25 m forward and back on alternate bodies), so each body of the first line has its own nearest
//! foe off its centre. A line holding its ground keeps one common front: no body swings back and
//! forth (turn reversals), and the line stays straight (adjacent facings within a few degrees).
//! Before the switch each body re-aimed every 2 s tick at its own nearest foe or threat and the
//! line stood in a zigzag of bodies tilted about +/-20-30 deg, swinging back and forth.

fn scenario() -> String {
    let unit = |name: &str, ty: &str, x: f32, y: f32, facing: f32| {
        format!(r#"{{"type":"{ty}","count":1,"men":300,"name":"{name}","facing":{facing},"formation":"archer_block","ranks":4,"at":[{x},{y}]}}"#)
    };
    let mut a = vec![];
    let mut b = vec![];
    for k in 0..5 {
        let x = 800.0 + 80.0 * k as f32;
        a.push(unit(&format!("archers {k}"), "english_longbowman", x, 1000.0, 0.0));
        let dy = if k % 2 == 0 { -25.0 } else { 25.0 };
        b.push(unit(&format!("slingers {k}"), "balearic_slinger", x + 40.0, 860.0 + dy, 180.0));
    }
    let cmd = |id: &str, side: &str, units: &[String]| {
        format!(
            r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.6,"rest":0.9,
            "units":[{}],"initial":{{"kind":"hold","immediate":true}}}}"#,
            units.join(",")
        )
    };
    format!(
        r#"{{"name":"facing jitter micro","libraries":["ancient","medieval"],"era":"ancient","start":"08:00","duration_h":0.25,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{}],"checkpoints":[]}}"#,
        cmd("english", "a", &a),
        cmd("balearic", "b", &b),
    )
}

/// (reversals per body-hour, worst |facing difference| of adjacent archers over the run in deg)
fn run(k: f32) -> (f32, f32) {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.turn_commit_k = k;
    let arch: Vec<usize> = (0..5).map(|n| w.els.iter().position(|e| e.name == format!("archers {n}")).unwrap()).collect();
    let mut worst = 0.0f32;
    while w.t < w.duration {
        w.step();
        if w.t < 60.0 {
            continue;
        }
        for p in arch.windows(2) {
            let (a, b) = (&w.els[p[0]], &w.els[p[1]]);
            if !a.active() || !b.active() || a.state.fleeing() || b.state.fleeing() {
                continue;
            }
            let d = battlesim::geom::wrap_angle(a.facing - b.facing).abs().to_degrees();
            worst = worst.max(d);
        }
    }
    (w.jitter().rev_per_hr, worst)
}

#[test]
fn a_line_holding_its_ground_keeps_one_straight_front() {
    let (rev, worst) = run(1.0);
    let (rev0, worst0) = run(0.0);
    eprintln!("turn_commit_k 1: {rev:.1} reversals/body-hr, worst adjacent facing diff {worst:.1} deg; 0: {rev0:.1}, {worst0:.1}");
    assert!(rev < 1.0, "bodies swing back and forth: {rev:.1} reversals per body-hour");
    assert!(worst < 5.0, "the line zigzags: adjacent bodies {worst:.1} deg apart");
}
