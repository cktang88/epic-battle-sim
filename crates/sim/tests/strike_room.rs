//! Micro test of Tuning::strike_room_k: men packed closer than their weapon's room do not all strike.
//! World: scenarios/tests/strike_room_gauls.json (2,000 Gauls in a deep mass at 0.8 m a file, 100 m
//! front, against 540 hastati at 1.8 m, 90 m front). The legionaries' losses over the first five
//! minutes of hand contact fall with the Gauls' striking files: 0.8 / 1.8 of them at level 1.

fn hastati_lost(strike_room: f32) -> (f32, f32) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/strike_room_gauls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.strike_room_k = strike_room;
    let h = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("Hastati")).unwrap();
    let g = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("Gauls")).unwrap();
    while w.t < 900.0 && !w.els[h].melee_any {
        w.step();
    }
    assert!(w.els[h].melee_any, "the lines meet");
    let (h0, g0) = (w.els[h].men, w.els[g].men);
    let t0 = w.t;
    while w.t < t0 + 300.0 {
        w.step();
    }
    (h0 - w.els[h].men, g0 - w.els[g].men)
}

#[test]
fn packed_swordsmen_strike_by_their_room() {
    let (h0, g0) = hastati_lost(0.0);
    let (h1, g1) = hastati_lost(1.0);
    eprintln!("5 min of contact: strike_room_k 0: hastati lost {h0:.1}, Gauls {g0:.1}; 1: hastati {h1:.1}, Gauls {g1:.1}");
    assert!(h0 > 0.0);
    let r = h1 / h0;
    assert!(r < 0.75 && r > 0.25, "Gaul blows fall with their striking files (0.8/1.8 = 0.44): ratio {r:.2}");
}
