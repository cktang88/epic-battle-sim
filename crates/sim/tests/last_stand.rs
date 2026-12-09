//! Micro test of Tuning::last_stand_k: men of a command whose doctrine sets `last_stand` neither rout
//! nor give themselves up, however low their morale (Hdt. 7.220-225). World:
//! scenarios/tests/melee_fatigue_lulls.json (equal lines of legionaries head on) with the South
//! line's doctrine given `last_stand`; once the lines are locked, a South body's morale is held at 0.

use battlesim::world::MState;

fn south_body_state(last_stand: f32) -> (MState, bool) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let old = r#"{"id": "b", "name": "South line", "retreat_bearing": 180, "doctrine": {"preset": "roman_manipular", "relief": false}}"#;
    assert!(src.contains(old));
    let src = src.replace(old, r#"{"id": "b", "name": "South line", "retreat_bearing": 180, "doctrine": {"preset": "roman_manipular", "relief": false, "last_stand": true}}"#);
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.last_stand_k = last_stand;
    let k = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("South")).unwrap();
    while w.t < 900.0 && !w.els[k].melee_any {
        w.step();
    }
    assert!(w.els[k].melee_any, "the lines meet");
    let t0 = w.t;
    let mut ever_fled = false;
    while w.t < t0 + 300.0 {
        if w.els[k].active() && !w.els[k].state.fleeing() {
            w.els[k].morale = 0.0;
        }
        w.step();
        ever_fled |= w.els[k].state.fleeing() || w.els[k].state == MState::Surrendered;
    }
    (w.els[k].state, ever_fled)
}

#[test]
fn last_stand_neither_routs_nor_yields() {
    let (s0, f0) = south_body_state(0.0);
    let (s1, f1) = south_body_state(1.0);
    eprintln!("morale held at 0 for 5 min in melee: last_stand_k 0: {s0:?} (fled {f0}); 1: {s1:?} (fled {f1})");
    assert!(f0, "without the resolve, the body routs");
    assert!(!f1, "resolved to die, it stands: {s1:?}");
}
