//! A march into a standing friend must stop the following cells too.
use battlesim::{
    geom::{Obb, V2},
    phys::Cause,
    world::Act,
    World,
};

fn blocked_march(level: f32, dir: V2) -> World {
    let mut w = World::from_json(include_str!("../../../scenarios/tests/interp_reserve_behind.json")).unwrap();
    w.tun.lattice_k = 3.0;
    w.tun.march_spacing_k = level;
    // Isolate one pair from cell_resolve_tests::crowded. Place the friend
    // before laying out the lattice so all six cells start in their slots.
    let span = dir.x * w.els[0].width + dir.y * w.els[0].depth;
    w.els[1].pos = w.els[0].pos + dir * (span + 0.05);
    w.els[0].act = Act::Moving;
    w.els[1].act = Act::Idle;
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (3, 2));
    assert!((w.lattice_gap(0, 1, V2::ZERO) - 0.05).abs() < 0.002);
    assert!(compression(&w) < 0.002);
    w
}

fn compression(w: &World) -> f32 {
    let cells = w.pieces(0);
    let rect = |p: [f32; 5]| Obb::new(V2::new(p[0], p[1]), p[2], p[3], p[4]);
    let mut peak = 0.0_f32;
    for (i, &cell) in cells.iter().enumerate() {
        for &other in &cells[..i] {
            peak = peak.max(-rect(cell).gap(&rect(other)));
        }
    }
    peak
}

fn march(w: &mut World, i: usize, dir: V2) -> f32 {
    // Reset the tick's displacement budget without running command AI.
    let e = &mut w.els[i];
    e.ph.p0 = e.pos;
    e.ph.cap = -1.0;
    e.ph.causes = 0;
    e.act = Act::Moving;
    w.displace(i, dir * 2.0, Cause::March).dot(dir)
}

fn check_stop_and_restart(dir: V2) {
    for level in [0.0, 1.0, 2.0] {
        let mut w = blocked_march(level, dir);
        let holder = w.els[1].pos;
        let cells = w.pieces(1);
        let advance = march(&mut w, 0, dir);
        let depth = compression(&w);
        if level == 0.0 {
            assert!(depth > 0.25, "baseline squeeze was only {depth} m");
        } else {
            assert!(depth < 0.25, "cells compressed by {depth} m during the march");
            assert!(advance < 0.25, "blocked frame advanced {advance} m");
        }
        assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
        w.rebuild_grid();
        w.lattice_step();
        assert_eq!(w.els[1].pos, holder);
        assert_eq!(w.pieces(1), cells);
        assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
        if level == 0.0 {
            continue;
        }
        assert!(compression(&w) < 0.25);

        // The holder opens a gap by its own march. The same request that
        // stopped at contact should now carry the following body through.
        assert!(march(&mut w, 1, dir) > 1.5);
        w.rebuild_grid();
        w.lattice_step();
        let before = w.pieces(0);
        let resumed = march(&mut w, 0, dir);
        assert!(resumed > 1.5, "only advanced {resumed} m with a clear path");
        for (a, b) in before.iter().zip(w.pieces(0)) {
            let travel = V2::new(b[0] - a[0], b[1] - a[1]).dot(dir);
            assert!(travel > 1.5, "cell moved only {travel} m when the frame resumed");
        }
        assert!(compression(&w) < 0.25);
        assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
    }
}

#[test]
fn blocked_files_stop_and_resume() {
    check_stop_and_restart(V2::new(1.0, 0.0));
}

#[test]
fn blocked_ranks_stop_and_resume() {
    check_stop_and_restart(V2::new(0.0, 1.0));
}

#[test]
fn the_frame_follows_a_slide_along_the_blockers_face() {
    let mut w = blocked_march(1.0, V2::new(1.0, 0.0));
    let before = w.els[0].pos;
    let holder = w.els[1].pos;
    for _ in 0..3 {
        w.els[0].ph.p0 = w.els[0].pos;
        w.els[0].ph.cap = -1.0;
        let got = w.displace(0, V2::new(1.0, 1.0), Cause::March);
        assert!(got.x.abs() < 0.06 && (got.y - 1.0).abs() < 0.02, "the actual step was {got:?}");
        let cells = w.pieces(0);
        let centre = cells.iter().fold(V2::ZERO, |v, p| v + V2::new(p[0], p[1])) * (1.0 / cells.len() as f32);
        assert!(w.els[0].pos.dist(centre) < 0.002);
        w.rebuild_grid();
        w.lattice_step();
        assert!(compression(&w) < 0.02);
        assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
    }
    assert!(w.els[0].pos.x - before.x < 0.06);
    assert!(w.els[0].pos.y - before.y > 2.95);
    assert_eq!(w.els[1].pos, holder);
}

#[test]
fn probing_a_diagonal_march_preserves_the_free_component() {
    let step = |blocked: bool| {
        let mut w = blocked_march(1.0, V2::new(1.0, 0.0));
        w.els[1].present = blocked;
        w.els[1].goal = w.els[1].pos;
        w.rebuild_grid();
        let e = &mut w.els[0];
        let start = e.pos;
        e.mode = battlesim::world::Mode::Move;
        // A short oblique step keeps the original front in both runs.
        e.goal = start + V2::new(5.0, 5.0);
        e.goal_facing = e.facing;
        e.ph.p0 = start;
        e.ph.cap = -1.0;
        w.movement_phase();
        let e = &w.els[0];
        let delta = e.pos - start;
        assert!((e.vel * w.dt).dist(delta) < 0.002, "velocity {:?}, step {delta:?}", e.vel);
        delta
    };

    let free = step(false);
    let slide = step(true);
    assert!(free.y > 0.5 && (free.x - free.y).abs() < 0.02, "free step {free:?}");
    assert!(slide.x.abs() < 0.06, "moved into the holder: {slide:?}");
    // Reapplying the probe's projected distance cuts this slide roughly in half.
    assert!((slide.y - free.y).abs() < 0.02, "free {free:?}, blocked {slide:?}");
}

#[test]
fn a_hold_returner_waits_for_its_station_then_resumes() {
    for level in [0.0, 1.0, 2.0] {
        check_station(level);
    }
}

fn check_station(level: f32) {
    use battlesim::{
        scenario::{OrderKind, OrderSpec},
        world::Mode,
    };

    let dir = V2::new(0.0, 1.0);
    let mut w = blocked_march(1.0, dir);
    w.execute_orders();
    let station = w.els[1].pos;
    let hold = OrderSpec { kind: OrderKind::Hold, ..Default::default() };
    for i in [0, 1] {
        w.apply_to_element(i, &hold, station, w.els[i].facing);
    }
    // Close the last five centimetres without compressing any cells.
    // Start every returner with the same fully closed gap.
    march(&mut w, 0, dir);
    w.tun.march_spacing_k = level;
    let start = w.els[0].pos;
    w.els[0].ph.p0 = start;
    assert!((3.0..w.els[0].obb().radius()).contains(&start.dist(station)));
    for _ in 0..3 {
        w.step();
        let e = &w.els[0];
        assert_eq!(e.mode, Mode::Hold);
        assert_eq!(e.act, Act::Idle);
        assert_eq!((e.goal, e.slot), (station, station));
        assert!(e.pos.dist(start) < 0.05);
        assert!(e.pos.dist(station) > 3.0);
        assert!(w.lattice_gap(0, 1, V2::ZERO).abs() < 0.05);
    }

    // The ally opens the way by its own march. Keep the original Hold
    // order and let the ordinary decision and movement phases do the rest.
    let leave = OrderSpec { kind: OrderKind::Move, ..Default::default() };
    w.apply_to_element(1, &leave, station + dir * 40.0, w.els[1].facing);
    let before = w.pieces(0);
    w.step();
    assert!((w.els[1].pos - station).dot(dir) > 0.5);
    w.step();
    assert_eq!(w.els[0].act, Act::Moving);
    let after = w.pieces(0);
    assert_eq!(after.len(), before.len());
    for (a, b) in before.iter().zip(after) {
        assert!(b[1] - a[1] > 0.5, "a returning cell failed to advance");
    }
    for _ in 0..8 {
        w.step();
        assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
    }
    let e = &w.els[0];
    assert_eq!((e.goal, e.slot), (station, station));
    assert!(e.pos.dist(station) < 3.0);
    assert_eq!(e.act, Act::Idle);
}
