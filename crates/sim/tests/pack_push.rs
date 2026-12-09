//! Micro test of Tuning::pack_push_k: packing (press_k) takes a foot body's arm room, its blows,
//! but not its weight in the shove (Fruin 1993: in a crowd the leaning forces add down the file,
//! compression_crush.md 4; Polybius 3.115.5). Two identical worlds (scenarios/tests/
//! melee_fatigue_lulls.json, equal lines of legionaries head on) are stepped to the first hand
//! contact; on the next tick one of them has a fighting body packed to 0.8. Its push on that tick
//! (`press_out`) is compared with the unpacked twin's.

fn world(pack_push: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.pack_push_k = pack_push;
    w
}

/// The push of the first body in hand contact on the tick after contact, unpacked and packed 0.8.
fn push_unpacked_packed(pack_push: f32) -> (f32, f32) {
    let (mut a, mut b) = (world(pack_push), world(pack_push));
    let mut k = None;
    while k.is_none() && a.t < 3600.0 {
        a.step();
        b.step();
        // a body fighting to its front with room to strike (not already packed)
        k = a.els.iter().position(|e| e.present && e.melee_any && e.press_out > 0.0 && e.packed < 0.05);
    }
    let k = k.expect("no contact");
    // a few more ticks so the fight is settled, the twins still identical
    for _ in 0..5 {
        a.step();
        b.step();
    }
    a.els[k].packed = 0.0;
    b.els[k].packed = 0.8;
    a.step();
    b.step();
    (a.els[k].press_out, b.els[k].press_out)
}

#[test]
fn packing_takes_blows_not_weight() {
    let (u1, p1) = push_unpacked_packed(1.0);
    let (u0, p0) = push_unpacked_packed(0.0);
    eprintln!("pack_push_k 1: push unpacked {u1:.2} packed {p1:.2}; pack_push_k 0: {u0:.2} {p0:.2}");
    assert!(u1 > 0.0 && u0 > 0.0);
    // on: the packed body leans on the enemy as hard as before
    assert!((p1 / u1 - 1.0).abs() < 1e-3, "pack_push_k 1: {p1} vs {u1}");
    // off (old): the push falls with 1 - packed
    assert!((p0 / u0 - 0.2).abs() < 0.02, "pack_push_k 0: {p0} vs {u0}");
}
