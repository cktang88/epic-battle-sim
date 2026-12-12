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

#[test]
fn a_neighbour_returning_to_its_post_does_not_extend_the_held_line() {
    let mut w = approach(400., 158.);
    advance(&mut w, 60.);
    assert!(w.els[0].sup_hold && w.els[0].sup_on == 3);
    let retry = w.els[0].hold_off_t + 30.;
    let dt = w.dt;
    advance(&mut w, retry - dt);
    // The next troop still has a Hold order, but is marching south to
    // its own post. Its velocity along the column's approach is negative.
    let neighbour = &mut w.els[2];
    neighbour.goal = V2::new(100., 1100.);
    neighbour.act = Act::Moving;
    neighbour.vel = V2::new(0., 1.);
    advance(&mut w, retry);
    let p = w.els[0].via.front().expect("a detour beside the standing troop");
    assert!(p.x < 132., "marching troop counted as part of the held line at {p:?}");
}

#[test]
fn a_cliff_between_quarter_steps_closes_the_open_flank() {
    let mut w = approach(400., 158.);
    // The eastward detour runs from x=158 to x=245. Its quarter steps
    // miss this single 10 m strip between x=210 and x=220.
    let cliff = w.reg.terrain_id("cliff").unwrap() as u8;
    let cell = w.terrain.idx(V2::new(215., 1005.));
    let ground = w.terrain.kind[cell];
    w.terrain.kind[cell] = cliff;
    advance(&mut w, 100.);
    assert!(w.els[0].sup_hold && w.els[0].via.is_empty(), "detour crosses cliff");
    w.terrain.kind[cell] = ground;
    advance(&mut w, 110.);
    assert!(w.els[0].via.front().is_some_and(|p| p.x > 220.));
}

#[test]
fn a_stationary_line_attempts_its_fresh_detour_at_an_oblique_flank() {
    // Cornwall at 18:00, translated to clear ground. The open flank is
    // within half a diagonal but well outside the infantry's thin line.
    let sc = battlesim::scenario::Scenario::parse(r#"{
        "name":"Oblique flank","libraries":["napoleonic"],"era":"napoleonic",
        "start":"11:00","duration_h":1,"dt":2,"map":{"width":1100,"height":2400,"cell":10},
        "sides":[{"id":"br","name":"British","retreat_bearing":0},
                 {"id":"fr","name":"French","retreat_bearing":180}],
        "oob":[
            {"id":"foot","name":"Foot","side":"br",
             "units":[{"type":"br_line","men":496,"at":[518.9,159.3],"facing":-173.4,"formation":"line2"}],
             "initial":{"kind":"attack","target":[358,1289],"facing":-173.4,"immediate":true}},
            {"id":"horse","name":"Horse","side":"br",
             "units":[{"type":"br_heavy_cav","men":393,"at":[355,192.8],"facing":158.6,"formation":"cav_line"}],
             "initial":{"kind":"hold","immediate":true}},
            {"id":"enemy","name":"Distant enemy","side":"fr",
             "units":[{"type":"fr_line","men":300,"at":[900,2240],"facing":0}],
             "initial":{"kind":"hold","immediate":true}}
        ]
    }"#).unwrap();
    let mut w = World::new(sc.clone(), Some(1)).unwrap();
    while w.t < 30. {
        w.step();
    }
    let e = &w.els[0];
    assert!(e.sup_hold && e.sup_on == 1 && e.vel.len() < 0.1 && e.via.is_empty());
    let start = e.pos;
    let footprint = e.obb();
    // Observe the decision and movement separately on the retry tick.
    w.t += w.dt;
    w.rebuild_grid();
    w.decide();
    let p = *w.els[0].via.front().expect("detour around the standing cavalry");
    assert!(p.x > start.x && !footprint.contains(p));
    w.movement_phase();
    assert_eq!(w.els[0].via.front(), Some(&p),
        "passed a fresh detour {} m away from {start:?} at {:?}, radius {} m",
        start.dist(p), w.els[0].pos, footprint.radius());

    // Replay with complete ticks so the lattice constrains every step.
    let mut w = World::new(sc, Some(1)).unwrap();
    w.inv = Some(Default::default());
    let horse = w.els[1].obb();
    let target = V2::new(358., 1289.);
    let south = V2::new(0., 1.);
    let mut cleared = false;
    let mut passed = false;
    while !w.ended && w.els[0].pos.dist(target) >= 3. {
        w.step();
        let gap = w.lattice_gap(0, 1, V2::ZERO);
        assert!(gap >= -0.02, "overlap {} m at {} s", -gap, w.t);
        let foot = w.els[0].obb();
        if foot.c.y < horse.c.y {
            let separation = (horse.c - foot.c).dot(horse.right) - horse.hw - foot.proj_extent(horse.right);
            cleared |= separation > 3.;
        }
        passed |= foot.c.y - foot.proj_extent(south) > horse.c.y + horse.proj_extent(south);
    }
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
    let end = w.els[0].pos;
    assert!(cleared, "failed to clear the open flank, ended at {end:?}");
    assert!(passed, "failed to pass the stationary cavalry, ended at {end:?}");
    assert!(end.dist(target) < 3., "failed to reach the target, ended at {end:?}");
}
