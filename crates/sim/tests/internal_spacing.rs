//! Cowpens, seed 2. At 07:55:10 the two ranks in Howard's right company
//! were offset sideways by 0.75 m but separated by only 0.30 m in depth.
use battlesim::{
    geom::{Obb, V2},
    world::{Act, MState},
    World,
};

fn company(level: f32, two_rows: bool, blocked: bool) -> World {
    let mut w = World::from_json(r#"{
        "name":"Internal spacing", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"07:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"line","name":"Line","side":"a","units":[
                {"type":"continental","men":100,"formation":"awi_line","facing":0,"at":[800,800]},
                {"type":"continental","men":60,"formation":"awi_line","facing":0,"at":[800,900]}]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"continental","men":60,"formation":"awi_line","facing":180,"at":[800,300]}]}
        ]
    }"#).unwrap();
    w.tun.lattice_k = level;
    // Keep the original two cells. As the frontage shrinks they change
    // from two blocks abreast to two ranks, as in the recording.
    if two_rows {
        w.els[0].men = 81.0;
        w.els[0].width = 36.4;
    }
    if blocked {
        w.els[1].pos.y = 802.0;
    }
    w.els[0].cohesion = 0.76;
    w.els[0].drill = 0.4;
    w.els[0].act = Act::Moving;
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!(w.lat.n[0], 2);
    assert_eq!(w.lat.n[1], 1);
    assert_eq!(w.lat.nu[0], if two_rows { 1 } else { 2 });
    w
}

fn compress_ranks(w: &mut World, blocked: bool) {
    let s = w.lat.start[0] as usize;
    assert_eq!(w.lat.cd[0], 1.0);
    // Facing north. With the supporting company present the rear rank
    // already touches it, so only the front has room to relieve the squeeze.
    let rear_y = if blocked { 800.5 } else { 800.15 };
    w.lat.py[s] = rear_y - 0.30;
    w.lat.py[s + 1] = rear_y;
    w.lat.px[s] -= 0.375;
    w.lat.px[s + 1] += 0.375;
}

fn check_spacing(w: &mut World) {
    let rect = |p: [f32; 5]| Obb::new(V2::new(p[0], p[1]), p[2], p[3], p[4]);
    let pieces = w.pieces(0);
    let depth = (-rect(pieces[0]).gap(&rect(pieces[1]))).max(0.0);
    w.inv = Some(Default::default());
    w.check_invariants();
    let inv = w.inv.as_ref().unwrap();
    assert_eq!(inv.self_overlap_eligible_ticks, 1);
    assert!((inv.self_overlap_max_m - depth).abs() < 0.001);
    assert_eq!(inv.friend_ovl, 0);
    if w.tun.lattice_k == 3.0 && w.tun.march_spacing_k == 0.0 {
        assert!(depth > 0.25, "the baseline must reproduce the squeeze, got {depth} m");
        assert_eq!(inv.self_overlap_ticks, 1);
    } else {
        assert!(depth < 0.25, "cells still overlap by {depth} m");
        assert_eq!(inv.self_overlap_ticks, 0);
        if w.lat.nv[0] == 2 {
            assert!(pieces[1][1] - pieces[0][1] > w.lat.cd[0] - 0.25, "the ranks lost depth");
        }
    }
}

#[test]
fn internal_overlap_counts_clear_and_compressed_body_ticks_until_routing() {
    let mut w = company(3.0, true, false);
    w.inv = Some(Default::default());
    // Only the first company has multiple cells. Its first tick is clear.
    w.check_invariants();
    compress_ranks(&mut w, false);
    w.check_invariants();
    w.els[0].state = MState::Routing;
    w.check_invariants();
    let log: serde_json::Value = serde_json::from_str(&w.inv.as_ref().unwrap().summary()).unwrap();
    assert_eq!(log["ticks"], 3);
    assert_eq!(log["self_overlap_eligible_ticks"], 2);
    assert_eq!(log["self_overlap_ticks"], 1);
}

#[test]
fn sideways_drift_does_not_count_as_rank_spacing() {
    for (level, spacing) in [(3.0, 0.0), (4.0, 0.0), (3.0, 2.0), (4.0, 2.0)] {
        let mut w = company(level, true, false);
        w.tun.march_spacing_k = spacing;
        compress_ranks(&mut w, false);
        w.lattice_step();
        check_spacing(&mut w);
        let s = w.lat.start[0] as usize;
        assert!(w.lat.py[s] < w.lat.py[s + 1], "the ranks traded places");
    }
}

#[test]
fn adjacent_files_recover_their_frontage() {
    for (level, spacing) in [(3.0, 0.0), (4.0, 0.0), (3.0, 2.0), (4.0, 2.0)] {
        let mut w = company(level, false, false);
        w.tun.march_spacing_k = spacing;
        let s = w.lat.start[0] as usize;
        // The short route out of a 4 m lateral squeeze would stack the
        // blocks front to back. They must recover their places abreast.
        w.lat.px[s] += 2.0;
        w.lat.px[s + 1] -= 2.0;
        w.lattice_step();
        check_spacing(&mut w);
        let width = w.lat.px[s + 1] - w.lat.px[s];
        assert!(width > 0.0, "the files traded places");
        if level == 4.0 || spacing == 2.0 {
            assert!((w.lat.py[s + 1] - w.lat.py[s]).abs() < 0.01);
            assert!(width > w.lat.cw[0] - 0.25, "the line lost frontage");
        }
    }
}

#[test]
fn opening_ranks_does_not_push_through_a_stationary_support() {
    let mut w = company(4.0, true, true);
    compress_ranks(&mut w, true);
    let rear = w.lat.start[0] as usize + 1;
    let support = w.lat.start[1] as usize;
    let before = w.lat.pos(support);
    assert!(w.lattice_gap(0, 1, V2::ZERO).abs() < 0.001);
    w.lattice_step();
    check_spacing(&mut w);
    assert!(w.lat.pos(support).dist(before) < 0.001);
    assert!(w.els[1].pos.dist(before) < 0.001);
    assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
    assert!(w.lat.py[rear - 1] < w.lat.py[rear] && w.lat.py[rear] < before.y);
}
