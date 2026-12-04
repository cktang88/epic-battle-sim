//! The cell lattice (docs/design/lattice.md, `lattice_k` 1): the engine reads nothing back from it,
//! so a battle is the same with it on or off; and the cells of bodies that hold ground against each
//! other never stand on each other (lines touch but never cross), checked every tick on the
//! interpenetration micro tests (bodies passing, pivoting, packed together).

use battlesim::World;

fn run(name: &str, lattice: bool) -> (String, f32) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap();
    let mut t = sc.tuning.clone().unwrap_or_else(|| serde_json::json!({}));
    t.as_object_mut().unwrap().insert("lattice_k".into(), serde_json::json!(if lattice { 1.0 } else { 0.0 }));
    sc.tuning = Some(t);
    let mut w = World::new(sc, Some(1)).unwrap();
    let mut worst = 0.0f32;
    while !w.ended {
        w.step();
        worst = worst.max(w.lattice_max_overlap());
    }
    let s = w.summary();
    let key = format!("{:?} {:?}", s.winner, s.sides.iter().map(|d| (d.killed.to_bits(), d.wounded.to_bits(), d.losses.to_bits())).collect::<Vec<_>>());
    let pos: Vec<u32> = w.els.iter().flat_map(|e| [e.pos.x.to_bits(), e.pos.y.to_bits(), e.facing.to_bits()]).collect();
    (format!("{key} {pos:?}"), worst)
}

#[test]
fn lattice_is_read_by_nothing_and_never_crosses() {
    for name in ["interp_lines_pass.json", "interp_three_block_pivot.json", "interp_cannae_crush.json", "close_interval.json"] {
        let (off, _) = run(name, false);
        let (on, worst) = run(name, true);
        assert_eq!(off, on, "{name}: the lattice changed the battle");
        assert!(worst < 0.6, "{name}: cells of two bodies overlap by {worst} m");
    }
}
