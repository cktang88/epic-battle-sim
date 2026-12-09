//! Micro test of Tuning::respite_k: under contact_rec_k 3 a body at close never recovered the blow
//! terms (losses, being pushed), even in a bout's lull with no blows falling on it. With respite_k 1
//! the share of a tick in which no melee pair strikes the body (1 - blow_duty) is a respite in which
//! the ordinary recovery offsets the blow terms too (Sabin, JRS 90, 2000, pp. 14-16: stepping back to
//! the safety distance lets troops "recover their cohesion and fighting effectiveness"). Two equal
//! lines of legionaries (scenarios/tests/melee_fatigue_lulls.json) run in lockstep with and without
//! it from the first lull (identical before); the body's morale is followed through the lull.

fn world(k: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.respite_k = k;
    // the lull is held at the safety distance (lull_hold_k), so it lasts its length
    w.tun.lull_hold_k = 1.0;
    w
}

#[test]
fn a_lull_gives_the_blows_back() {
    // both run without it to the first lull (identical twins), then one takes the switch
    let (mut a, mut b) = (world(0.0), world(0.0));
    let mut k = None;
    while k.is_none() && a.t < 2700.0 {
        a.step();
        b.step();
        k = a.els.iter().position(|e| e.present && e.lull_left > 10.0 && !e.melee_any && !e.state.fleeing());
    }
    let k = k.expect("no lull");
    a.tun.respite_k = 1.0;
    let (ma0, mb0) = (a.els[k].morale, b.els[k].morale);
    let mut n = 0;
    while a.els[k].lull_left > 0.0 && b.els[k].lull_left > 0.0 && !a.els[k].melee_any && n < 60 {
        a.step();
        b.step();
        n += 1;
    }
    let (ma, mb) = (a.els[k].morale, b.els[k].morale);
    eprintln!("{} through {n} ticks of lull: morale respite_k 1 {ma0:.3} -> {ma:.3}, 0 {mb0:.3} -> {mb:.3}; blow_duty {:.2}", a.els[k].name, a.els[k].blow_duty);
    assert!(n > 3, "lull too short to measure");
    // with no blows falling on it the body gets something back; without the switch it does not
    assert!(ma - ma0 > (mb - mb0) + 1e-3, "respite: {ma0}->{ma} vs {mb0}->{mb}");
}
