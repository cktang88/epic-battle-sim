//! A deep column presses a thinner sword line: the line gives ground in order, it does not break at once
//! (Polybius 3.115.5-7 [V]: the Celts and Iberians stood a short time, then gave way 'overpowered by the
//! weight of the heavy-armed lines'; Livy 22.47.5 [V]). The Gauls' push counts the files that can use the
//! long cutting sword (strike_room_k, Polybius 3.114.2-3 [V], strike_w 1.8 m), not every 0.8 m file of
//! their mass. docs/research/audit/cannae_yield_report.md.

/// (metres the Gauls' front gave in 10 min of contact, whether they still stood formed 5 min in)
fn gauls_give(strike_room: f32) -> (f32, bool) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/crescent_yield.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.strike_room_k = strike_room;
    let h = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("Hastati")).unwrap();
    let g = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("Gauls")).unwrap();
    while w.t < 1200.0 && !w.els[h].melee_any {
        w.step();
    }
    assert!(w.els[h].melee_any, "the lines meet");
    let (y0, t0) = (w.els[g].pos.y, w.t);
    let mut formed_5 = false;
    while w.t < t0 + 600.0 {
        w.step();
        if (w.t - t0 - 300.0).abs() < 1.0 {
            formed_5 = !w.els[g].state.fleeing();
        }
    }
    // the Romans stand at greater y (700 against 560): the ground the Gauls give is -y
    (y0 - w.els[g].pos.y, formed_5)
}

#[test]
fn thin_sword_line_gives_ground_to_deep_column() {
    let (d0, _) = gauls_give(0.0);
    let (d1, formed) = gauls_give(1.0);
    eprintln!("10 min of contact: Gauls' front gave {d0:.1} m (strike_room_k 0), {d1:.1} m (1); formed at 5 min: {formed}");
    assert!(formed, "the line stands a while before it gives way (Polybius 3.115.5)");
    assert!(d1 > 5.0, "the thinner line gives ground to the deep column: {d1:.1} m");
    // no faster than men can step back facing the enemy: well under a walk (1.3 m/s, phys.rs) over 10 min
    assert!(d1 < 0.25 * 1.3 * 600.0, "it gives ground in order, not in flight: {d1:.1} m");
    assert!(d1 > d0, "the yield comes from the sword room: {d0:.1} -> {d1:.1} m");
}
