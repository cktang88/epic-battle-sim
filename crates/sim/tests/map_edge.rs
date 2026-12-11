//! Micro test of Tuning::map_edge_k. (a) A body of a broken army marching off under the general
//! retreat (retreat_off_k) leaves the field at the map edge (Clausewitz, On War IV.10-11): before,
//! the off-map probe (cost 999) slid it along the edge, where it stood. (b) A formed body that is not
//! leaving is not shoved past the edge by a push: the march already stops there, and now the other
//! causes do too (Pharsalus: Pompeian cohorts held at y 0 and pushed to y -18; flee_offmap_report.md).

use battlesim::geom::V2;

fn scenario() -> String {
    r#"{"name":"map_edge micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
         {"id":"blk","name":"blk","side":"a","leader":{"name":"blk leader","skill":0.6},"experience":0.6,"motivation":0.6,"rest":0.9,
          "units":[{"type":"greek_hoplite","count":1,"men":400,"name":"blk","facing":180,"formation":"hoplite_phalanx","ranks":8,"at":[1000,60]}],"initial":{"kind":"hold","immediate":true}},
         {"id":"foe","name":"foe","side":"b","leader":{"name":"foe leader","skill":0.6},"experience":0.6,"motivation":0.6,"rest":0.9,
          "units":[{"type":"greek_hoplite","count":1,"men":400,"name":"foe","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1800]}],"initial":{"kind":"hold","immediate":true}}
        ],"checkpoints":[]}"#
        .to_string()
}

/// (a) side broken, the block on a Withdraw to 3 km beyond the north edge: has it left the field?
fn retreat_leaves(k: f32) -> (bool, f32) {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.map_edge_k = k;
    let i = w.els.iter().position(|e| e.name == "blk").unwrap();
    w.step();
    let s = w.els[i].side as usize;
    w.sides[s].broken = true;
    let spec = battlesim::scenario::OrderSpec { kind: battlesim::scenario::OrderKind::Withdraw, target: Some(battlesim::scenario::Target::Pos([1000.0, -3000.0])), immediate: true, ..Default::default() };
    let c = w.els[i].cmd as usize;
    w.set_order(c, spec, true);
    while w.t < 300.0 && w.els[i].present {
        w.step();
    }
    (w.els[i].left, w.els[i].pos.y)
}

/// (b) the block held 60 m from the edge, pushed 3 m a tick toward it for 120 s: its lowest y.
fn pushed_y(k: f32) -> f32 {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.map_edge_k = k;
    let i = w.els.iter().position(|e| e.name == "blk").unwrap();
    w.step();
    let mut lo = f32::MAX;
    while w.t < 120.0 {
        w.step();
        w.displace(i, V2::new(0.0, -3.0), battlesim::phys::Cause::Push);
        lo = lo.min(w.els[i].pos.y);
    }
    lo
}

#[test]
fn broken_army_marches_off_the_edge() {
    let (on, y_on) = retreat_leaves(1.0);
    let (off, y_off) = retreat_leaves(0.0);
    eprintln!("general retreat to the north edge: map_edge_k 1 left={on} y={y_on:.0}; 0 left={off} y={y_off:.0}");
    assert!(on, "on: still on the field at y {y_on}");
    assert!(!off && y_off >= 0.0, "off: left={off} y={y_off}");
}

#[test]
fn formed_body_is_not_pushed_off_the_map() {
    let on = pushed_y(1.0);
    let off = pushed_y(0.0);
    eprintln!("pushed toward the north edge: map_edge_k 1 lowest y {on:.1}; 0 {off:.1}");
    assert!(on >= 0.0, "on: {on}");
    assert!(off < -5.0, "off: {off}");
}
