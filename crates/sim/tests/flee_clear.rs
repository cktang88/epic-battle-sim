//! Micro test of Tuning::flee_clear_k: fugitives run for the open ground, not onto a formed enemy
//! standing across their line of retreat (Polybius 15.13.9-10 [V], Zama: the beaten first line fell
//! back to the wings and the open plain). A routed hoplite block stands at (1000,1500), its side's
//! rear to the south (+y). A formed enemy block holds 100 m to its north (the threat) and another
//! 200 m to its south, square across its line of retreat. At 0 the flight heading is the mean of
//! "to the rear" and "away from the nearest enemy": south, toward the second block, until that block
//! is the nearer, when the two cancel and the fugitives stand frozen between the two enemies (moved
//! 56 m). At 1 they take the way round the block and get away past it. And where they are ringed in on every side they do not get out
//! (Polybius 3.116 [V], Cannae).

use battlesim::geom::V2;

fn block(id: &str, side: &str, facing: f32, x: f32, y: f32) -> String {
    format!(
        r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.6,"rest":0.9,
          "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"{id}","facing":{facing},"formation":"hoplite_phalanx","ranks":8,"at":[{x},{y}]}}],"initial":{{"kind":"hold","immediate":true}}}}"#
    )
}

fn scenario(foes: &[(f32, f32, f32)]) -> String {
    let mut oob = vec![block("fug", "a", 0.0, 1000.0, 1500.0)];
    for (k, &(f, x, y)) in foes.iter().enumerate() {
        oob.push(block(&format!("foe{k}"), "b", f, x, y));
    }
    format!(
        r#"{{"name":"flee_clear micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":3000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{}],"checkpoints":[]}}"#,
        oob.join(",")
    )
}

/// Run 150 s after routing the fugitive: (closest gap to body `watch` over the run, displacement).
fn run(k: f32, foes: &[(f32, f32, f32)], watch: &str) -> (f32, V2) {
    let mut w = battlesim::World::from_json(&scenario(foes)).unwrap();
    w.tun.flee_clear_k = k;
    let i = w.els.iter().position(|e| e.name == "fug").unwrap();
    let j = w.els.iter().position(|e| e.name == watch).unwrap();
    w.step();
    let p0 = w.els[i].pos;
    w.els[i].state = battlesim::world::MState::Routing;
    w.els[i].morale = 0.05;
    w.els[i].rout_t = w.t;
    let mut gap = f32::MAX;
    while w.t < 150.0 && w.els[i].active() {
        w.step();
        gap = gap.min(w.els[i].obb().gap(&w.els[j].obb()));
    }
    (gap, w.els[i].pos - p0)
}

#[test]
fn fugitives_go_round_an_enemy_across_their_rear() {
    let foes = [(180.0, 1000.0, 1400.0), (0.0, 1000.0, 1700.0)];
    let (g_on, d_on) = run(1.0, &foes, "foe1");
    let (g_off, d_off) = run(0.0, &foes, "foe1");
    eprintln!("closest gap to the block across the rear: flee_clear_k 1 {g_on:.1} m (moved {:.0},{:.0}); 0 {g_off:.1} m (moved {:.0},{:.0})", d_on.x, d_on.y, d_off.x, d_off.y);
    // off (old): stalled short of the block in the rear
    assert!(d_off.y < 100.0, "off: {:?}", d_off);
    // on: round it without running into it, and on past it to the rear
    assert!(g_on > 10.0, "on: {g_on}");
    assert!(d_on.y > 200.0, "on: {:?}", d_on);
}

#[test]
fn fugitives_ringed_in_do_not_get_out() {
    // eight blocks round it at 130 m, each facing in
    let mut foes = Vec::new();
    for k in 0..8 {
        let b = k as f32 * 45.0;
        let v = V2::from_bearing(b.to_radians());
        foes.push((b + 180.0, 1000.0 + 130.0 * v.x, 1500.0 + 130.0 * v.y));
    }
    let (_, d) = run(1.0, &foes, "foe4");
    eprintln!("ringed in: moved {:.0} m", d.len());
    assert!(d.len() < 130.0, "got out: {:?}", d);
}
