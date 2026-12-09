//! Micro test of Tuning::face_k (change of front: French Reglement 1791 'changement de front';
//! Xenophon Lak. Pol. 11; Caesar BG 1.25). scenarios/tests/face_flank.json: a line marching north
//! is attacked from the east. With the switch it halts and faces the enemy closing on its open
//! flank, and stays faced while he comes on (until the charge is decided); without it, it marches on
//! facing its order's way.

/// The line's facing (degrees) every tick until it is in contact or fleeing, and whether it halted.
fn run(k: f32) -> (Vec<f32>, bool) {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/face_flank.json");
    let mut w = battlesim::World::from_json(&std::fs::read_to_string(p).unwrap()).unwrap();
    w.tun.face_k = k;
    let li = w.els.iter().position(|e| e.name == "Line").unwrap();
    let mut f = Vec::new();
    let mut halted = false;
    while !w.ended && w.t < 720.0 {
        w.step();
        let e = &w.els[li];
        if e.state.fleeing() || !e.contacts.is_empty() {
            break;
        }
        halted |= e.front_hold;
        f.push(e.facing.to_degrees());
    }
    (f, halted)
}

#[test]
fn marching_line_faces_a_flank_threat_and_stays_faced() {
    let (on, h1) = run(1.0);
    let (off, h0) = run(0.0);
    let off_order = |x: &f32| x.abs() > 90.0;
    let first = on.iter().position(off_order);
    eprintln!("face_k 1: halted {h1}, first faced at tick {first:?}, last facing {:?}; 0: halted {h0}, max |facing| {:.1}", on.last(), off.iter().fold(0.0f32, |a, x| a.max(x.abs())));
    assert!(h1, "with face_k the marching line never halted to form front");
    let k = first.expect("with face_k the line never faced the threat");
    // once faced it does not turn its back again while the threat is still coming on
    assert!(on[k..].iter().all(off_order), "the line turned back toward its march: {:?}", &on[k..]);
    assert!(!h0 && off.iter().all(|x| x.abs() < 1.0), "without face_k the line changed front");
}
