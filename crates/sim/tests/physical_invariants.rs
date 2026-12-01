//! Physical invariants (phys.rs) over every battle and micro test, seeds 1 and 2: nothing moves
//! faster than its pace allows (no teleports, leaders included), no two formed bodies stand inside
//! each other, and no formed enemies interpenetrate outside melee.
//!
//! Slow (about 3 minutes in release on 4 cores), so ignored by default:
//!     cargo test --release -p battlesim --test physical_invariants -- --ignored --nocapture
//!
//! Documented exceptions are counted, not failed (phys.rs):
//! - bodies coming onto or leaving the map;
//! - bodies passing through each other's intervals in a relief, and the tail of that passage;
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
    let jobs: Vec<(PathBuf, u64)> = paths.iter().flat_map(|p| [1u64, 2].map(|s| (p.clone(), s))).collect();
    let results = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((p, seed)) = jobs.get(k) else { break };
                let src = std::fs::read_to_string(p).unwrap();
                let sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap();
                let mut w = World::new(sc, Some(*seed)).unwrap();
                w.inv = Some(Default::default());
                w.run_to_end();
                let log = w.inv.take().unwrap();
                results.lock().unwrap().push((p.file_stem().unwrap().to_string_lossy().to_string(), *seed, log));
            });
        }
    });
    let mut res = results.into_inner().unwrap();
    res.sort_by(|a, b| (a.0.clone(), a.1).cmp(&(b.0.clone(), b.1)));
    let mut bad = Vec::new();
    let (mut disp, mut cap, mut lead, mut fr, mut en) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for (name, seed, log) in &res {
        let d: u64 = log.disp_viol.values().sum();
        disp += d;
        cap += log.cap_viol;
        lead += log.leader_viol;
        fr += log.friend_ovl;
        en += log.enemy_in;
        println!("{name:<32} s{seed} disp {d} cap {} leader {} friend {} enemy {} exempt {:?}", log.cap_viol, log.leader_viol, log.friend_ovl, log.enemy_in, log.exempt);
        if log.violations() > 0 {
            bad.push(format!("{name} s{seed}: {}", log.summary()));
        }
    }
    println!("TOTAL runs {} disp {disp} cap {cap} leader {lead} friend_ovl {fr} enemy_in {en}", res.len());
    assert!(bad.is_empty(), "physical invariant violations:\n{}", bad.join("\n"));
}
