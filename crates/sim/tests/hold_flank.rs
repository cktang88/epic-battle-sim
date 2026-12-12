//! A column cannot turn through the seam between two units holding a line.
use battlesim::{geom::V2, world::Act, World};

fn approach(width: f32, target_x: f32) -> World {
    let mut sc = battlesim::scenario::Scenario::parse(r#"{
        "name":"Passing a stationary line","libraries":["napoleonic"],"era":"napoleonic",
        "start":"11:00","duration_h":1,"dt":2,"map":{"width":400,"height":2000,"cell":10},
        "sides":[{"id":"fr","name":"French","retreat_bearing":180},
                 {"id":"br","name":"British","retreat_bearing":0}],
        "oob":[
            {"id":"column","name":"Column","side":"fr",
             "units":[{"type":"fr_line","men":690,"at":[158,1050],"facing":0,"formation":"column"}],
             "initial":{"kind":"attack","target":[158,750],"facing":0,"immediate":true}},
            {"id":"line","name":"Line","side":"fr","units":[
                {"type":"lancer","men":120,"at":[38,1000],"facing":0,"formation":"cav_line"},
                {"type":"lancer","men":120,"at":[100,1000],"facing":0,"formation":"cav_line"},
                {"type":"lancer","men":120,"at":[162,1000],"facing":0,"formation":"cav_line"}],
             "initial":{"kind":"hold","immediate":true}},
            {"id":"enemy","name":"Distant enemy","side":"br",
             "units":[{"type":"br_line","men":300,"at":[100,100],"facing":180}],
             "initial":{"kind":"hold","immediate":true}}
        ]
    }"#).unwrap();
    sc.map.width = width;
    sc.oob[0].initial.as_mut().unwrap().target = Some(battlesim::scenario::Target::Pos([target_x, 750.]));
    let mut w = World::new(sc, Some(1)).unwrap();
    w.inv = Some(Default::default());
    assert!((w.els[2].obb().gap(&w.els[3].obb()) - 2.0).abs() < 0.01);
    assert!(w.els[0].width > 49.0);
    w
}

fn advance(w: &mut World, until: f32) {
    while w.t < until && !w.ended {
        w.step();
        for j in 1..=3 {
            if w.els[j].present {
                let gap = w.lattice_gap(0, j, V2::ZERO);
                assert!(gap >= -0.02, "overlap {} m with #{j} at {} s", -gap, w.t);
            }
        }
    }
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
}

#[test]
fn the_column_uses_the_open_flank_instead_of_the_nearer_closed_seam() {
    let mut w = approach(400., 133.);
    advance(&mut w, 100.);
    let p = w.els[0].via.front().expect("a detour around the line");
    assert!(p.x > 192., "detour ends inside the line at {p:?}");
    assert!((p.y - w.els[0].pos.y).abs() < 0.1, "sidestep cuts into the line");
    advance(&mut w, 1800.);
    assert!(w.els[0].pos.dist(V2::new(133., 750.)) < 3., "{:?}", w.els[0].pos);
}

#[test]
fn a_closed_line_holds_the_column_only_until_a_file_opens() {
    let mut w = approach(200., 158.);
    advance(&mut w, 180.);
    let e = &w.els[0];
    assert!(e.sup_hold && e.act == Act::Idle && e.via.is_empty());
    assert!(e.pos.y > 1000.);
    w.els[3].present = false;
    advance(&mut w, 300.);
    let e = &w.els[0];
    assert!(!e.sup_hold && e.act == Act::Moving);
    assert!(e.pos.y < 950. && (e.pos.x - 158.).abs() < 1., "{:?}", e.pos);
}
