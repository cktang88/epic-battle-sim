//! Micro test of Tuning::keep_dress_k: a command's order with deploy 'keep' does not keep a pile:
//! bodies standing in one another's ranks are dressed out side by side into line at the 3 m
//! dressing tolerance before the arrangement is carried to the aim point (Hdt 6.113, the wings drawn
//! together; Xen. Anab. 1.10.10, the line re-formed before the second advance). Two hoplite blocks
//! of one command (20 m fronts) stand 10 m apart across the front, half in each other's ranks (a pile), and are ordered to attack a foe
//! 600 m north, deploy keep. Checked with keep_arr_k at 0 and 1: under keep_arr_k the dressing must
//! act where the arrangement is fixed (it did not before 2026-12-09).

fn scenario() -> String {
    format!(
        r#"{{"name":"keep_dress micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":2400,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[
         {{"id":"att","name":"att","side":"a","leader":{{"name":"att leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{u1},{u2}],"initial":{{"kind":"attack","target":"foe","deploy":"keep","immediate":true}}}},
         {{"id":"foe","name":"foe","side":"b","leader":{{"name":"foe leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{f}],"initial":{{"kind":"hold","immediate":true}}}}
        ],"checkpoints":[]}}"#,
        u1 = r#"{"type":"greek_hoplite","count":1,"men":400,"name":"west","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[990,1800]}"#,
        u2 = r#"{"type":"greek_hoplite","count":1,"men":400,"name":"east","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1010,1800]}"#,
        f = r#"{"type":"greek_hoplite","count":1,"men":1600,"name":"foe","facing":180,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1200]}"#,
    )
}

/// (gap between the two bodies' stations across the front less their half widths, m) after the
/// order is distributed.
fn station_gap(dress: f32, arr: f32) -> f32 {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.keep_dress_k = dress;
    w.tun.keep_arr_k = arr;
    let a = w.els.iter().position(|e| e.name == "west").unwrap();
    let b = w.els.iter().position(|e| e.name == "east").unwrap();
    // the pile: the deployment separates bodies placed on each other, so it is made after it
    w.els[a].pos.x = 995.0;
    w.els[b].pos.x = 1005.0;
    while w.t < 10.0 {
        w.step();
    }
    let (ea, eb) = (&w.els[a], &w.els[b]);
    (eb.slot.x - ea.slot.x).abs() - 0.5 * (ea.width + eb.width)
}

#[test]
fn keep_order_dresses_a_pile() {
    let (on0, on1) = (station_gap(1.0, 0.0), station_gap(1.0, 1.0));
    let (off0, off1) = (station_gap(0.0, 0.0), station_gap(0.0, 1.0));
    eprintln!("gap between stations (m): keep_dress_k 1: {on0:.1} (keep_arr 0), {on1:.1} (keep_arr 1); keep_dress_k 0: {off0:.1}, {off1:.1}");
    // off: the pile is kept, the stations overlap
    assert!(off0 < -5.0 && off1 < -5.0, "off: {off0} {off1}");
    // on: dressed side by side at the 3 m tolerance, with keep_arr_k on or off
    assert!((on0 - 3.0).abs() < 0.5, "on, keep_arr 0: {on0}");
    assert!((on1 - 3.0).abs() < 0.5, "on, keep_arr 1: {on1}");
}
