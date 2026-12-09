//! Micro test of Tuning::helpless_geo_k: helpless_k's unanswered-harm drain falls on the packed men
//! within reach of the enemy's blows (du Picq: 'exposed to injury without being able to return blow
//! for blow'), the files the enemy frontage covers to the depth the body fights (melee_ranks), not on
//! every packed man. Two equal lines of legionaries meet head on (scenarios/tests/melee_fatigue_lulls.json):
//! a body held on its front only has its fighting ranks exposed, melee_ranks / ranks of its men.

#[test]
fn only_the_fighting_ranks_are_exposed() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.helpless_geo_k = 1.0;
    let mut k = None;
    while k.is_none() && w.t < 1800.0 {
        w.step();
        // a body in hand contact on its front face only (aspect 0), with an enemy as wide as itself
        k = w.els.iter().position(|e| e.present && !e.contacts.is_empty() && e.contacts.iter().all(|c| c.1 == 0)
            && e.contacts.iter().map(|c| w.els[c.0 as usize].width).sum::<f32>() >= e.width);
    }
    let k = k.expect("no frontal contact");
    let e = &w.els[k];
    let f = &w.reg.formations[e.form];
    let mr = f.melee_ranks.max(1.0).min(e.ranks);
    let want = mr / e.ranks.max(1.0);
    let got = w.helpless_exposed(k);
    eprintln!("{}: ranks {:.1} melee_ranks {mr} exposed {got:.3} (want {want:.3})", e.name, e.ranks);
    assert!((got - want).abs() < 0.02, "exposed {got} vs {want}");
    assert!(got < 0.75, "the rear ranks are neither striking nor struck");
}
