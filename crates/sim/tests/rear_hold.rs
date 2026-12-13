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

#[test]
fn only_the_extra_fear_of_being_turned_falls_harder_on_the_rear() {
    use battlesim::geom::Aspect::{Flank, Front, Rear};

    // One morale step, independent of movement, charge checks and the RNG.
    // The actual rear is nine times the size of the fighting ranks.
    let step = |aspect, split: f32, struck: bool| {
        let mut w = battlesim::World::from_json(include_str!("../../../scenarios/tests/rear_dissolves.json")).unwrap();
        w.rebuild_grid();
        w.tun.band_fear_k = split;
        w.tun.m_push = 0.12; // exercise the optional shove term too
        let e = &mut w.els[0];
        if aspect != Front {
            e.threat_flank = aspect as u8;
            e.threat_men = 0.5 * e.men;
            e.threat_by.push((2, e.threat_men));
        }
        if struck {
            e.loss_rate = 0.02;
            e.suppression = 0.8;
            e.push_tick = 0.25;
            e.fear_tick = 10.0;
        }
        w.morale_phase();
        let e = &w.els[0];
        assert!(e.rear_men > e.front_men && e.front_men > 0.0);
        (e.morale_front(), e.morale_rear(), e.morale, e.mdbg[2] * w.dt / 60.0)
    };

    let plain = step(Front, 2.0, true);
    assert!(plain.0 < plain.1, "frontal blows should fall harder on the front");
    assert_eq!(plain.3, 0.0);
    for aspect in [Flank, Rear] {
        assert_eq!(step(aspect, 2.0, false), step(Front, 2.0, false), "no harm to amplify");
        let (front, rear, mean, fear) = step(aspect, 2.0, true);
        let neutral = step(aspect, 1.0, true);
        assert_eq!(neutral.0, neutral.1);
        assert!((neutral.2 - mean).abs() < 1e-6, "the split must conserve the weighted mean");
        let (front_drop, rear_drop) = (plain.0 - front, plain.1 - rear);
        assert!(front_drop > 0.0 && (rear_drop - 2.0 * front_drop).abs() < 1e-6,
            "{aspect:?} fear should cost the rear twice as much, got {rear_drop} vs {front_drop}");
        assert!((plain.2 - mean - fear).abs() < 1e-6, "charge only the increment to fear");
    }
    assert!((step(Rear, 2.0, true).3 - 2.0 * step(Flank, 2.0, true).3).abs() < 1e-6);
}
