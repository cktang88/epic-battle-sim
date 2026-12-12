//! A quarter turn by files exchanges front and depth on the same ground.
use super::*;

fn blocks(level: f32) -> World {
    let mut w = World::from_json(include_str!("../../../../scenarios/tests/klisis_block.json")).unwrap();
    w.tun.klisis_k = level;
    w.tun.lattice_k = 3.0;
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!((w.lat.nu[1], w.lat.nv[1]), (1, 4));
    w
}

fn same_ground(old: [f32; 5], new: [f32; 5], sign: f32) {
    let quarter = sign * std::f32::consts::FRAC_PI_2;
    assert!((new[0] - old[0]).hypot(new[1] - old[1]) < 0.001, "{old:?} moved to {new:?}");
    assert!(wrap_angle(new[2] - old[2] - quarter).abs() < 1e-5);
    assert!((new[3] - old[4]).abs() < 0.001 && (new[4] - old[3]).abs() < 0.001);
}

#[test]
fn ordered_turn_between_neighbours_keeps_the_four_original_footprints() {
    for level in [1.0, 2.0] {
        let mut w = blocks(level);
        let before = [0, 1, 2].map(|i| w.pieces(i));
        for _ in 0..3 {
            w.step();
            if w.els[1].facing != 0.0 {
                break;
            }
        }
        assert!((w.els[1].facing.to_degrees() - 90.0).abs() < 0.001);
        if level == 1.0 {
            assert_eq!((w.lat.nu[1], w.lat.nv[1]), (2, 2));
            continue;
        }
        for _ in 0..3 {
            assert_eq!((w.lat.nu[1], w.lat.nv[1]), (4, 1));
            for (old, new) in before[1].iter().zip(w.pieces(1)) {
                same_ground(*old, new, 1.0);
            }
            for i in [0, 2] {
                assert_eq!(w.pieces(i), before[i]);
                assert!(w.lattice_gap(1, i, V2::ZERO) > 0.99);
            }
            w.lattice_step();
        }
    }
}

#[test]
fn rectangular_grid_transposes_both_ways_and_returns_without_drift() {
    let mut w = blocks(2.0);
    w.els[0].pos.x -= 200.0;
    w.els[2].pos.x += 200.0;
    w.els[1].width = 28.8;
    w.els[1].depth = 42.0;
    w.els[1].facing = 159.8f32.to_radians();
    w.rebuild_grid();
    w.lattice_init();
    w.lattice_step();
    assert_eq!((w.lat.nu[1], w.lat.nv[1]), (2, 4));
    let original = w.pieces(1);
    let front = w.lat.cw0[1];
    for sign in [1.0, -1.0] {
        // The reverse permutation also exercises a return to the old grid.
        w.klisis(1, sign);
        w.lattice_step();
        assert_eq!((w.lat.nu[1], w.lat.nv[1]), (4, 2));
        let order = if sign > 0.0 { [1, 3, 5, 7, 0, 2, 4, 6] } else { [6, 4, 2, 0, 7, 5, 3, 1] };
        for (new, old) in w.pieces(1).into_iter().zip(order) {
            same_ground(original[old], new, sign);
        }
        w.klisis(1, -sign);
        w.lattice_step();
        assert_eq!((w.lat.nu[1], w.lat.nv[1], w.lat.cw0[1]), (2, 4, front));
        for (old, new) in original.iter().zip(w.pieces(1)) {
            assert!((old[0] - new[0]).hypot(old[1] - new[1]) < 0.001);
        }
    }
}

#[test]
fn cancelled_quarter_turn_preserves_the_entire_formation() {
    let mut w = blocks(2.0);
    w.tun.turn_commit_k = 1.0;
    let e = &mut w.els[1];
    e.act = Act::Idle;
    e.turn_sign = -1;
    e.turn_lock_t = w.t + 2.0;
    e.seg[0] = 0.3;
    let geometry = |e: &Element| (e.facing, e.width, e.depth, e.ranks, e.seg, e.cohesion);
    let before = geometry(e);
    w.klisis(1, 1.0);
    assert_eq!(geometry(&w.els[1]), before);
}

#[test]
fn ragged_or_overdeep_transposes_retain_the_existing_layout_rule() {
    for (initial, width, nu, nv) in [(27.0, 40.5, 3, 3), (67.5, 67.5, 5, 4)] {
        let turn = |level| {
            let mut w = blocks(level);
            w.els[0].pos.x -= 200.0;
            w.els[2].pos.x += 200.0;
            w.els[1].width = initial;
            w.els[1].depth = 110.0;
            w.rebuild_grid();
            w.lattice_init();
            w.lattice_step();
            w.els[1].width = width;
            w.lattice_step();
            assert_eq!((w.lat.nu[1], w.lat.nv[1]), (nu, nv));
            let count = w.lat.cells();
            w.klisis(1, 1.0);
            w.lattice_step();
            assert_eq!(w.lat.cells(), count);
            w.pieces(1)
        };
        assert_eq!(turn(2.0), turn(1.0));
    }
}
