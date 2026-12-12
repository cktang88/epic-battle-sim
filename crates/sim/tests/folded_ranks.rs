//! Thermopylae seed 1, 09:14:48–09:18:48. Median hazarabam 4 (#16)
//! had cells 9 and 13 at the same rounded position despite full cohesion.
//! Isolate that fold with stationary friends touching the front and rear.
use battlesim::{
    geom::{Obb, V2},
    world::Act,
    World,
};

fn block(level: f32) -> World {
    let mut w = World::from_json(r#"{
        "name":"Folded ranks", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":2000,"height":1000,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":270},{"id":"b","name":"B","retreat_bearing":90}],
        "oob":[
            {"id":"column","name":"Column","side":"a","units":[
                {"type":"persian_sparabara","men":1000,"formation":"deep_mass","ranks":16,"facing":90,"at":[1102.2,377.8]},
                {"type":"persian_sparabara","men":1000,"formation":"deep_mass","ranks":16,"facing":90,"at":[1116.6,377.8]},
                {"type":"persian_sparabara","men":1000,"formation":"deep_mass","ranks":16,"facing":90,"at":[1087.8,377.8]}]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"athenian_hoplite","men":300,"formation":"hoplite_phalanx","facing":270,"at":[1500,378]}]}
        ]
    }"#).unwrap();
    w.tun.lattice_k = level;
    w.els[0].act = Act::Moving;
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (4, 4));
    assert!((w.lat.cw[0] - 12.5).abs() < 0.001);
    assert!((w.lat.cd[0] - 3.6).abs() < 0.001);
    for j in [1, 2] {
        assert!(w.lattice_gap(0, j, V2::ZERO).abs() < 0.001);
    }
    // The third rank's second block has been pressed onto the fourth.
    let s = w.lat.start[0] as usize;
    w.lat.px[s + 9] = w.lat.px[s + 13];
    w.lat.py[s + 9] = w.lat.py[s + 13];
    w
}

fn peak(w: &World) -> f32 {
    let cells: Vec<_> = w.pieces(0).into_iter()
        .map(|[x, y, f, width, depth]| Obb::new(V2::new(x, y), f, width, depth))
        .collect();
    let mut worst = 0.0f32;
    for (i, cell) in cells.iter().enumerate() {
        for other in &cells[i + 1..] {
            worst = worst.max(-cell.gap(other));
        }
    }
    worst
}

#[test]
fn folded_ranks_open_between_stationary_friends() {
    for (level, spacing) in [(3.0, 0.0), (4.0, 0.0), (3.0, 2.0), (4.0, 2.0)] {
        let mut w = block(level);
        w.tun.march_spacing_k = spacing;
        let friends = [1, 2].map(|i| (w.els[i].pos, w.pieces(i)));
        assert!((peak(&w) - 3.6).abs() < 0.001);
        w.lattice_step();
        let overlap = peak(&w);
        eprintln!("level {level}: worst remaining penetration {overlap:.3} m");
        for (j, (pos, cells)) in [1, 2].into_iter().zip(friends) {
            assert!(w.lattice_gap(0, j, V2::ZERO) >= -0.02);
            assert!(w.els[j].pos.dist(pos) < 0.001);
            for (old, new) in cells.iter().zip(w.pieces(j)) {
                assert!((old[0] - new[0]).hypot(old[1] - new[1]) < 0.001);
            }
        }
        if level == 3.0 && spacing == 0.0 {
            assert!(overlap > 0.25, "the original solver must reproduce the squeeze");
        } else {
            assert!(overlap < 0.25);
            // Facing east, each block must still stand ahead of its rear neighbour.
            let s = w.lat.start[0] as usize;
            for i in s..s + 12 {
                assert!(w.lat.px[i] - w.lat.px[i + 4] > w.lat.cd[0] - 0.25);
            }
        }
    }
}
