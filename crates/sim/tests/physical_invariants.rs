//! Physical invariants (phys.rs) over every battle and micro test, seeds 1-4, and the 15 battles
//! again under the command-fix switch set (a change of trajectory exposed friend deadlocks): nothing
//! moves faster than its pace allows (no teleports, leaders included), no two friends stand on each
//! other's ground (deeper than 0.25 m at any tick, or at all for longer than a minute: a deadlock),
//! no formed enemies interpenetrate outside melee, and no fugitives stand inside a formed enemy body
//! (footprints shrunk to 0.7, the eval's `rout_thru`, checked every tick: a crowd of fugitives
//! cannot run through men in their ranks; fug_solid_k, rout_thru_report.md). A body's ground is its
//! occupied footprint (phys.rs `occ`): the whole rectangle in close order; an elephant or chariot
//! body's beasts or cars, each on its own elem_w x elem_d with the interval between them free; a
//! loose body of men (skirmish, loose horse, open order) on the ground its close-order friends leave
//! it, at elem_w x elem_d a man (`loose_crowded`; open_order_report.md).
//!
//! Slow (about 5 minutes in release on 4 cores), so ignored by default:
//!     cargo test --release -p battlesim --test physical_invariants -- --ignored --nocapture
//!
//! Documented exceptions are counted, not failed (phys.rs):
//! - bodies coming onto or leaving the map;
//! - bodies passing through each other's intervals in a relief, and the tail of that passage;
//! - a loose body of men marching through a close-order friend's line, or a close-order body moving
//!   onto ground its loose friends stand on (`loose_transit`: the men pass through the intervals);
//! - overlaps the scenario's own layout puts at t = 0 that the set-up fit (spawn_fit_k) does not
//!   separate (bodies placed one behind another closer than their depth).

use battlesim::World;
use std::path::PathBuf;

fn scenarios() -> Vec<PathBuf> {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios"));
    let mut v = Vec::new();
    for dir in [root.clone(), root.join("tests")] {
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            if p.extension().map(|x| x == "json").unwrap_or(false) {
                v.push(p);
            }
        }
    }
    v.sort();
    v
}

#[test]
#[ignore]
fn physical_invariants_all_battles() {
    let paths = scenarios();
    // the command-fix set (command.rs, morale.rs switches): other trajectories, other jams
    const CMD_SET: &str = r#"{"retreat_imm":2,"cascade_k":1,"succ_k":1,"plan_transit":1,"rally_k":1,"contag_gap":1,"chief_k":1}"#;
    let mut jobs: Vec<(PathBuf, u64, Option<&str>)> = paths.iter().flat_map(|p| [1u64, 2, 3, 4].map(|s| (p.clone(), s, None))).collect();
    for p in paths.iter().filter(|p| !p.parent().map(|d| d.ends_with("tests")).unwrap_or(false)) {
        for s in [1u64, 2, 3, 4] {
            jobs.push((p.clone(), s, Some(CMD_SET)));
        }
    }
    let results = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((p, seed, set)) = jobs.get(k) else { break };
                let src = std::fs::read_to_string(p).unwrap();
                let mut sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap();
                sc.map.load_dem(std::path::Path::new(p).parent().unwrap()).unwrap();
                if let Some(set) = set {
                    let mut t = sc.tuning.clone().unwrap_or_else(|| serde_json::json!({}));
                    let over: serde_json::Value = serde_json::from_str(set).unwrap();
                    for (k, v) in over.as_object().unwrap() {
                        t.as_object_mut().unwrap().insert(k.clone(), v.clone());
                    }
                    sc.tuning = Some(t);
                }
                let mut w = World::new(sc, Some(*seed)).unwrap();
                w.inv = Some(Default::default());
                w.run_to_end();
                let log = w.inv.take().unwrap();
                let name = format!("{}{}", p.file_stem().unwrap().to_string_lossy(), if set.is_some() { "+cmd" } else { "" });
                results.lock().unwrap().push((name, *seed, log));
            });
        }
    });
    let mut res = results.into_inner().unwrap();
    res.sort_by(|a, b| (a.0.clone(), a.1).cmp(&(b.0.clone(), b.1)));
    let mut bad = Vec::new();
    let (mut disp, mut cap, mut lead, mut fr, mut en, mut st, mut fg) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for (name, seed, log) in &res {
        let d: u64 = log.disp_viol.values().sum();
        disp += d;
        cap += log.cap_viol;
        lead += log.leader_viol;
        fr += log.friend_ovl;
        en += log.enemy_in;
        st += log.friend_stuck;
        fg += log.fug_in;
        println!("{name:<36} s{seed} disp {d} cap {} leader {} friend {} {:?} stuck {} enemy {} fug_in {} exempt {:?}", log.cap_viol, log.leader_viol, log.friend_ovl, log.friend_cls, log.friend_stuck, log.enemy_in, log.fug_in, log.exempt);
        if log.violations() > 0 {
            bad.push(format!("{name} s{seed}: {}", log.summary()));
        }
    }
    println!("TOTAL runs {} disp {disp} cap {cap} leader {lead} friend_ovl {fr} friend_stuck {st} enemy_in {en} fug_in {fg}", res.len());
    assert!(bad.is_empty(), "physical invariant violations:\n{}", bad.join("\n"));
}

/// The occupied ground of an open-order line (geom.rs `Occ`): a friend's body fits in the interval
/// between two beasts, and stands on a beast's ground when it covers one.
#[test]
fn occ_interval_is_free_ground() {
    use battlesim::geom::{occ_gap_axis, occ_sep, Obb, Occ, OCC_NEAR, V2};
    // three elephants a plethron apart (elephant_line: 30 m files, 8 m rank, 3 x 6 m a beast)
    let line = Occ { b: Obb::new(V2::new(0.0, 0.0), 0.0, 90.0, 8.0), nu: 3, nv: 1, ew: 3.0, ed: 6.0 };
    // a maniple 16 m wide standing in the interval between the first two beasts (centres at -30, 0)
    let maniple = Occ::solid(Obb::new(V2::new(-15.0, 0.0), 0.0, 16.0, 12.0));
    // (5.5 m clear of each beast: reported as at least OCC_NEAR)
    let g = occ_gap_axis(&maniple, &line).0;
    assert!(g >= OCC_NEAR, "the interval is free ground: gap {g}");
    let near = Occ::solid(Obb::new(V2::new(-10.0, 0.0), 0.0, 16.0, 12.0));
    assert!((occ_gap_axis(&near, &line).0 - 0.5).abs() < 1e-3);
    // the same maniple on the middle beast
    let on = Occ::solid(Obb::new(V2::new(0.0, 0.0), 0.0, 16.0, 12.0));
    assert!(occ_gap_axis(&on, &line).0 < -2.0);
    // over two beasts it stands deeper than over one
    let two = Occ::solid(Obb::new(V2::new(-15.0, 0.0), 0.0, 40.0, 12.0));
    assert!(occ_sep(&two, &line) < occ_sep(&on, &line) - 1.0);
    // a close-order footprint is its rectangle
    let a = Occ::solid(Obb::new(V2::new(0.0, 0.0), 0.0, 10.0, 4.0));
    let b = Occ::solid(Obb::new(V2::new(9.0, 0.0), 0.0, 10.0, 4.0));
    assert!((occ_gap_axis(&a, &b).0 + 1.0).abs() < 1e-4);
}
