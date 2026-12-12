//! Contact is a stretch of the touching faces, measured before either body moves.
use battlesim::{geom::{Aspect, V2}, World};
use std::f32::consts::PI;

fn scene(offset: f32, depth: f32) -> World {
    let mut data: serde_json::Value = serde_json::from_str(include_str!("../../../scenarios/tests/push_column_line.json")).unwrap();
    data["oob"][1]["units"][0]["count"] = 2.into();
    data["oob"][1]["units"][0]["line"] = serde_json::json!([[750,1100],[1250,1100]]);
    let mut w = World::from_json(&data.to_string()).unwrap();
    w.tun.bout_end_k = 0.0;
    for (i, e) in w.els.iter_mut().enumerate() {
        e.width = 45.0;
        e.depth = if i == 0 { depth } else { 12.0 };
        e.ranks = e.depth;
        e.facing = if i == 0 { PI } else { 0.0 };
        e.pos = V2::new(1000.0, 1000.0);
    }
    w.els[1].pos += V2::new(offset, depth * 0.5 + 8.0);
    w.els[2].pos = V2::new(1300.0, 1300.0);
    w.rebuild_grid();
    w.perceive();
    w
}

fn width(w: &World, i: usize, j: usize) -> f32 {
    w.els[i].contact_w.iter().find(|&&(x, _, _)| x as usize == j).map_or(0.0, |c| c.2)
}

#[test]
fn parallel_fronts_keep_their_common_interval_regardless_of_depth() {
    for depth in [12.0, 50.0] {
        for offset in [0.0f32, 20.0, -40.0, 44.0] {
            let mut w = scene(offset, depth);
            w.melee_phase();
            let got = width(&w, 0, 1);
            assert!((got - (45.0 - offset.abs()).max(0.0)).abs() < 0.001, "offset {offset}, depth {depth}, got {got}");
            assert_eq!(got, width(&w, 1, 0));
        }
    }
}

#[test]
fn share_only_the_contested_files_independently_of_pair_order() {
    for reverse in [false, true] {
        let mut w = scene(35.0, 50.0);
        w.els[2].pos = w.els[1].pos + V2::new(5.0, 0.0);
        w.rebuild_grid();
        w.perceive();
        assert_eq!(w.els[0].contacts.len(), 2);
        assert!(w.els[0].contacts.iter().all(|&(_, a)| a == Aspect::Front as u8));
        if reverse {
            w.els[0].contacts.reverse();
        }
        w.melee_phase();
        // The outermost 5 m are contested. The next 5 m belong to the first line alone.
        assert!((width(&w, 0, 1) - 7.5).abs() < 0.001);
        assert!((width(&w, 0, 2) - 2.5).abs() < 0.001);
        assert!((w.els[0].engaged_share - 10.0 / 45.0).abs() < 0.001);
    }
}

#[test]
fn a_body_in_a_lull_does_not_take_room_from_an_active_pair() {
    let mut w = scene(35.0, 50.0);
    w.els[2].pos = w.els[1].pos;
    w.rebuild_grid();
    w.perceive();
    w.els[2].lull_left = 20.0;
    w.melee_phase();
    assert!((width(&w, 0, 1) - 10.0).abs() < 0.001);
    assert_eq!(width(&w, 0, 2), 0.0);
}
