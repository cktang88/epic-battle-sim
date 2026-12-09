//! Micro test of Tuning::sq_rect_k (lattice_k 3): the cells of a body in square stand round the box
//! it occupies (w x d), not round a square of side w. A battalion changing into square keeps a long
//! box for minutes (Waterloo s2, 73rd Foot 'square' 87 x 10 m); with the cells laid on a square of
//! side 87 they stood tens of metres outside it. One British battalion in square is given an 87 x
//! 10 m box and stepped for 20 s; the worst distance of a cell centre outside its box is measured.

use battlesim::geom::V2;

fn scenario() -> String {
    r#"{"name":"sq_rect micro","libraries":["napoleonic"],"era":"napoleonic","start":"16:00","duration_h":0.2,"dt":2,
    "map":{"width":2000,"height":2000,"cell":20},
    "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
    "oob":[
     {"id":"bn","name":"bn","side":"a","leader":{"name":"bn leader","skill":0.6},"experience":0.6,"motivation":0.5,"rest":0.9,
      "units":[{"type":"br_line","count":1,"men":550,"at":[1000,1000],"facing":0,"formation":"square"}],"initial":{"kind":"hold","immediate":true}},
     {"id":"far","name":"far","side":"b","leader":{"name":"far leader","skill":0.6},"experience":0.6,"motivation":0.5,"rest":0.9,
      "units":[{"type":"br_line","count":1,"men":550,"at":[1000,200],"facing":180}],"initial":{"kind":"hold","immediate":true}}
    ],"checkpoints":[]}"#
        .to_string()
}

/// Worst distance (m) of a cell centre of the square outside its 87 x 10 m box over 20 s.
fn worst_outside(sq_rect: f32) -> f32 {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.sq_rect_k = sq_rect;
    let i = w.els.iter().position(|e| e.cmd == 0).unwrap();
    let mut worst = 0.0f32;
    while w.t < 20.0 {
        // the box of a battalion still changing into square: long and shallow
        w.els[i].width = 87.0;
        w.els[i].depth = 10.0;
        w.step();
        let e = &w.els[i];
        let (fwd, right) = (V2::from_bearing(e.facing), V2::from_bearing(e.facing).perp());
        let (s, n) = (w.lat.start[i] as usize, w.lat.n[i] as usize);
        assert!(n > 0, "no cells");
        for c in s..s + n {
            let r = V2::new(w.lat.px[c], w.lat.py[c]) - e.pos;
            let out = (r.dot(right).abs() - 0.5 * e.width).max(r.dot(fwd).abs() - 0.5 * e.depth);
            worst = worst.max(out);
        }
    }
    worst
}

#[test]
fn square_cells_stand_on_their_box() {
    let on = worst_outside(1.0);
    let off = worst_outside(0.0);
    eprintln!("cell centre outside the 87 x 10 m box: sq_rect_k 1 {on:.1} m, 0 {off:.1} m");
    // off (old): the cells round a square of side 87 m stand ~40 m off the box
    assert!(off > 20.0, "off: {off}");
    // on: every cell centre inside the box
    assert!(on < 0.5, "on: {on}");
}
