//! Micro test of Tuning::second_front_k (formations' `second_front`: end cells re-face to meet a
//! flank threat). scenarios/tests/second_front_legion.json: a legion pinned in front and taken in
//! flank faces about in two divisions and fights on (Caesar BG 1.25-26); second_front_phalanx.json:
//! a phalanx cannot turn (Polybius 18.26.4), so the switch changes nothing for it.

/// Seconds from the start until the first formed body of side 0 routs (None: never), and the world's
/// state digest at the end (positions of every body) for an identity check.
fn run(name: &str, k: f32) -> (Option<f32>, Vec<(f32, f32)>) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.second_front_k = k;
    let mut rout = None;
    while !w.ended && w.t < 3600.0 {
        w.step();
        if rout.is_none() && w.els.iter().any(|e| e.present && e.side == 0 && e.state.fleeing()) {
            rout = Some(w.t);
        }
    }
    (rout, w.els.iter().map(|e| (e.pos.x, e.pos.y)).collect())
}

#[test]
fn legion_faces_about_phalanx_cannot() {
    let (on, _) = run("second_front_legion.json", 1.0);
    let (off, _) = run("second_front_legion.json", 0.0);
    eprintln!("legion rout: second_front_k 1 {on:?}, 0 {off:?}");
    let off = off.expect("without second_front_k the flanked legion should break");
    // with it the legion fights on in two divisions far longer (BG 1.26: 'long and vigorously')
    assert!(on.map(|t| t > off + 600.0).unwrap_or(true), "legion rout {on:?} vs {off}");
    let (pon, pos_on) = run("second_front_phalanx.json", 1.0);
    let (poff, pos_off) = run("second_front_phalanx.json", 0.0);
    eprintln!("phalanx rout: 1 {pon:?}, 0 {poff:?}");
    assert_eq!(pon, poff, "the phalanx cannot face about: the switch must change nothing");
    assert_eq!(pos_on, pos_off);
}
