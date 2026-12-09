//! Micro test of Tuning::klisis_k (Asclepiodotus 10.2 klisis: the men of a deep block face to the
//! flank one by one where they stand; Polybius 3.115.9-10, the Libyans at Cannae). On
//! scenarios/tests/klisis_block.json three 30-rank blocks stand 1 m apart and the middle one is
//! ordered to face 90 deg to its right: with the switch it does so on its own ground (its old depth
//! becomes its front); without it the block can only wheel about its centre, which its neighbours
//! refuse, and it never faces.

fn run(k: f32) -> (f32, f32, f32, f32) {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/klisis_block.json");
    let mut w = battlesim::World::from_json(&std::fs::read_to_string(p).unwrap()).unwrap();
    w.tun.klisis_k = k;
    let mut worst = f32::MAX;
    while !w.ended && w.t < 300.0 {
        w.step();
        let b: Vec<_> = w.els.iter().map(|e| e.obb()).collect();
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                worst = worst.min(b[i].gap(&b[j]));
            }
        }
    }
    let m = w.els.iter().find(|e| e.name == "Block 1").unwrap();
    (m.facing.to_degrees(), m.width, m.depth, worst)
}

#[test]
fn deep_block_faces_flank_by_files() {
    let (f1, w1, d1, g1) = run(1.0);
    let (f0, w0, d0, g0) = run(0.0);
    eprintln!("klisis_k 1: facing {f1:.1} w {w1:.1} d {d1:.1} gap {g1:.2}; 0: facing {f0:.1} w {w0:.1} d {d0:.1} gap {g0:.2}");
    assert!((f1 - 90.0).abs() < 1.0, "with klisis the block faces {f1}");
    assert!(w1 > d1, "its front is now its old depth: w {w1} d {d1}");
    assert!(f0.abs() < 1.0, "without it the wheel is refused: facing {f0}");
    assert!(g1 > -0.25 && g0 > -0.25, "blocks overlap: {g1} / {g0}");
}
