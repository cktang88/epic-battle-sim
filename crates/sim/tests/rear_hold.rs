//! Micro test of Tuning::rear_hold_k (Goldsworthy, War in History 4, 1997: unless the rear ranks
//! turned the front could not escape; du Picq; Polybius 18.30.4). scenarios/tests/
//! melee_fatigue_lulls.json, equal lines of legionaries at grips: once a fighting body is in hand
//! contact its front band's morale is held under the rout threshold while its rear band stays above
//! it. With the switch the body does not break while its rear holds; without it, it breaks at once.

fn ticks_to_rout(k: f32) -> Option<u32> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let mut w = battlesim::World::from_json(&std::fs::read_to_string(p).unwrap()).unwrap();
    w.tun.rear_hold_k = k;
    let mut b = None;
    while w.t < 3600.0 && b.is_none() {
        w.step();
        b = w.els.iter().position(|e| e.present && e.melee_any && e.band && e.rear_men > 0.0);
    }
    let b = b.expect("no banded body in contact");
    for n in 0..60u32 {
        let th = w.tun.th_rout;
        let e = &mut w.els[b];
        // front band under the rout threshold, rear band well above it
        e.morale = 0.6;
        e.mor_df = th - 0.15 - 0.6;
        e.mor_dr = 0.0;
        w.step();
        if w.els[b].state.fleeing() {
            return Some(n);
        }
    }
    None
}

#[test]
fn front_cannot_run_while_the_rear_holds() {
    let on = ticks_to_rout(1.0);
    let off = ticks_to_rout(0.0);
    eprintln!("rear_hold_k 1: routed after {on:?} ticks; 0: {off:?}");
    assert!(off.is_some(), "without rear_hold_k the body should break with its front");
    assert!(on.is_none(), "with rear_hold_k the body broke while its rear held: {on:?}");
}
