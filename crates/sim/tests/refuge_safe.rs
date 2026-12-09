//! Micro test of Tuning::refuge_safe_k: a side's refuge that is a camp to hold (not ships to board)
//! protects those who reach it: fugitives inside it stop there instead of running on from an enemy
//! near the camp (at 0 they kept running inside it) (Xen. Hell. 6.4.14 [V]: the Lacedaemonians crossed the trench before their camp and
//! grounded arms where they had set out). A routed hoplite block stands in its side's camp (radius
//! 250 m); a formed enemy block holds 300 m off. Where is the fugitive after three minutes?

fn scenario(embark: bool) -> String {
    format!(
        r#"{{"name":"refuge_safe micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":3000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180,"refuge":{{"at":[1000,1600],"radius":250,"embark":{embark}}}}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[
         {{"id":"fug","name":"fug","side":"a","leader":{{"name":"fug leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"fug","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1600]}}],"initial":{{"kind":"hold","immediate":true}}}},
         {{"id":"foe","name":"foe","side":"b","leader":{{"name":"foe leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"foe","facing":180,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1300]}}],"initial":{{"kind":"hold","immediate":true}}}}
        ],"checkpoints":[]}}"#
    )
}

/// Distance (m) of the fugitive from its camp after 180 s.
fn dist_from_camp(refuge_safe: f32, embark: bool) -> f32 {
    let mut w = battlesim::World::from_json(&scenario(embark)).unwrap();
    w.tun.refuge_safe_k = refuge_safe;
    let i = w.els.iter().position(|e| e.name == "fug").unwrap();
    w.step();
    w.els[i].state = battlesim::world::MState::Routing;
    w.els[i].morale = 0.05;
    w.els[i].rout_t = w.t;
    while w.t < 180.0 {
        w.step();
    }
    w.els[i].pos.dist(battlesim::geom::V2::new(1000.0, 1600.0))
}

#[test]
fn camp_shelters_its_fugitives() {
    let on = dist_from_camp(1.0, false);
    let off = dist_from_camp(0.0, false);
    let ships = dist_from_camp(1.0, true);
    eprintln!("fugitive's distance from its camp after 180 s: refuge_safe_k 1 {on:.0} m, 0 {off:.0} m; ships with 1: {ships:.0} m");
    // on: it stops among its own where it stands in the camp
    assert!(on < 20.0, "on: {on}");
    // off (old): it keeps running from the enemy near the camp
    assert!(off > 100.0, "off: {off}");
    // ships are a refuge to board, not a camp to hold: unchanged
    assert!((ships - off).abs() < 1.0, "ships: {ships}");
}
