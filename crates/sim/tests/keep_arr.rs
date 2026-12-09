//! Micro test of Tuning::keep_arr_k: a command's attack with deploy 'keep' on a named enemy keeps the
//! arrangement its bodies stood in when the order was given, carried to the new aim point at each
//! 90 s retarget. At 0 the arrangement was re-read from where the bodies stood at each retarget, so
//! while one body was held short of the target the free body's station moved on by the whole lag,
//! again at each retarget, without bound (Leuctra s1: allied hoplites 1 sent 450 m beyond the wing
//! they were sent against; circ_leuctra_report.md 13). Two hoplite blocks abreast attack a foe 600 m
//! north; the west block is held on its start line every tick; the east block's station is followed.

fn scenario() -> String {
    format!(
        r#"{{"name":"keep_arr micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.5,"dt":2,
        "map":{{"width":2000,"height":2400,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[
         {{"id":"att","name":"att","side":"a","leader":{{"name":"att leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{u1},{u2}],"initial":{{"kind":"attack","target":"foe","deploy":"keep","immediate":true}}}},
         {{"id":"foe","name":"foe","side":"b","leader":{{"name":"foe leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{f}],"initial":{{"kind":"hold","immediate":true}}}}
        ],"checkpoints":[]}}"#,
        u1 = r#"{"type":"greek_hoplite","count":1,"men":400,"name":"west","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[940,1800]}"#,
        u2 = r#"{"type":"greek_hoplite","count":1,"men":400,"name":"east","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1060,1800]}"#,
        f = r#"{"type":"greek_hoplite","count":1,"men":1600,"name":"foe","facing":180,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1200]}"#,
    )
}

/// Northmost station (slot y; smaller is further north) the east body is given over 8 minutes while
/// the west body is held at its start.
fn east_slot_north(keep_arr: f32) -> f32 {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.keep_arr_k = keep_arr;
    let a = w.els.iter().position(|e| e.name == "west").unwrap();
    let b = w.els.iter().position(|e| e.name == "east").unwrap();
    let start = w.els[a].pos;
    let mut north = f32::INFINITY;
    while w.t < 480.0 {
        w.els[a].pos = start;
        w.step();
        north = north.min(w.els[b].slot.y);
    }
    north
}

#[test]
fn keep_order_keeps_its_arrangement() {
    let on = east_slot_north(1.0);
    let off = east_slot_north(0.0);
    eprintln!("east body's northmost station (foe front at y ~1196): keep_arr_k 1 y {on:.0}, 0 y {off:.0}");
    // on: the east body's station stays at the foe's front (its place in the arrangement)
    assert!(on > 1150.0, "on: {on}");
    // off (old): carried on past the foe by the held body's lag
    assert!(off < on - 100.0, "off: {off} on: {on}");
}
