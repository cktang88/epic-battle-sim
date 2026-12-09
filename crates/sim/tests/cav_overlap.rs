//! Micro test of Tuning::cav_overlap_k: in the horse fight (cav_decide) the wider line's files
//! beyond the other's front wheel onto its flank and add their weight (Warnery, Remarks on Cavalry,
//! 1798 [V]: 'a wing out flanked' overthrows the best horse). Two bodies of the same light dragoons
//! charge each other head on: 80 men in two ranks (~40 m) against 40 men in two ranks (~20 m).
//! Without the overlap the fight is decided on the 20 m in contact, where both sides weigh the same
//! per metre; with it the wider line wins. Counted over 12 seeds: which side gives way first.

fn scenario() -> String {
    let cmd = |id: &str, side: &str, men: u32, y: f32, facing: f32| {
        format!(
            r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.5,"rest":0.9,
            "units":[{{"type":"light_dragoon_awi","count":1,"men":{men},"name":"{id}","at":[1000,{y}],"facing":{facing},"formation":"cav_line","ranks":2}}],
            "initial":{{"kind":"attack","target":"{t}","immediate":true}}}}"#,
            t = if id == "wide" { "narrow" } else { "wide" }
        )
    };
    format!(
        r#"{{"name":"cav_overlap micro","libraries":["napoleonic"],"era":"napoleonic","start":"07:00","duration_h":0.25,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{}],"checkpoints":[]}}"#,
        cmd("wide", "a", 80, 1150.0, 0.0),
        cmd("narrow", "b", 40, 850.0, 180.0)
    )
}

/// (wide body gave way first, narrow body gave way first) over 12 seeds.
fn first_to_give(overlap: f32) -> (u32, u32) {
    let sc: battlesim::scenario::Scenario = serde_json::from_str(&scenario()).unwrap();
    let (mut wide, mut narrow) = (0, 0);
    for seed in 1..=12 {
        let mut w = battlesim::World::new(sc.clone(), Some(seed)).unwrap();
        w.tun.cav_overlap_k = overlap;
        let mut seen = 0;
        while !w.ended && w.t < 900.0 {
            w.step();
            if let Some(ev) = w.events[seen..].iter().find(|e| e.kind == "cav_gives_way") {
                if ev.text.starts_with("wide") {
                    wide += 1;
                } else {
                    narrow += 1;
                }
                break;
            }
            seen = w.events.len();
        }
    }
    (wide, narrow)
}

#[test]
fn wider_horse_line_outflanks() {
    let on = first_to_give(1.0);
    let off = first_to_give(0.0);
    eprintln!("gave way first (wide, narrow) over 12 seeds: cav_overlap_k 1 {on:?}, 0 {off:?}");
    // on: the outflanked narrow line gives way every time
    assert!(on.1 >= 11 && on.0 == 0, "on: {on:?}");
    // off (old): decided on the contact width alone, the wide line loses some
    assert!(off.0 >= 2, "off: {off:?}");
}
