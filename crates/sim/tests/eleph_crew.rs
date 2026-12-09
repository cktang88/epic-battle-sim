//! Micro test of Tuning::eleph_crew_k: javelins striking an elephant body put down only the share that
//! falls on its riders, by presented area (combat.rs crew_share); the rest wound the beasts.
//! World: scenarios/tests/eleph_crew_javelins.json (two bodies of African elephants, crew 3 a beast,
//! holding; velites shooting at them). The crew lost in the first minutes of the javelin fire falls
//! by about the riders' share of the presented area.

fn crew_lost(crew: f32) -> f32 {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/eleph_crew_javelins.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.eleph_crew_k = crew;
    let el: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("Elephants")).collect();
    let men0: f32 = el.iter().map(|&i| w.els[i].men).sum();
    while w.t < 240.0 {
        w.step();
    }
    men0 - el.iter().map(|&i| w.els[i].men).sum::<f32>()
}

#[test]
fn javelins_kill_riders_by_their_share() {
    let l0 = crew_lost(0.0);
    let l1 = crew_lost(1.0);
    eprintln!("elephant body men (riders) lost in 4 min: eleph_crew_k 0: {l0:.2}; 1: {l1:.2}");
    assert!(l0 > 0.5, "the velites hit the elephants: {l0}");
    assert!(l1 < 0.6 * l0, "only the riders' share puts men down: {l1} vs {l0}");
}
