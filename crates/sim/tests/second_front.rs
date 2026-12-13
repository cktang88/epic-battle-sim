//! Micro test of Tuning::second_front_k (formations' `second_front`: end cells re-face to meet a
//! flank threat). scenarios/tests/second_front_legion.json: a legion pinned in front and taken in
//! flank faces about in two divisions and fights on (Caesar BG 1.25-26); second_front_phalanx.json:
//! a phalanx cannot turn (Polybius 18.26.4), so the switch changes nothing for it.

/// Seconds from the start until the first formed body of side 0 routs (None: never), and the world's
/// state digest at the end (positions of every body) for an identity check.
fn run(name: &str, k: f32) -> (Option<f32>, Vec<(f32, f32)>) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.second_front_k = k;
    let mut rout = None;
    while !w.ended && w.t < 3600.0 {
        w.step();
        if rout.is_none() && w.els.iter().any(|e| e.present && e.side == 0 && e.state.fleeing()) {
            rout = Some(w.t);
        }
    }
    (rout, w.els.iter().map(|e| (e.pos.x, e.pos.y)).collect())
}

#[test]
fn legion_faces_about_phalanx_cannot() {
    let (on, _) = run("second_front_legion.json", 1.0);
    let (off, _) = run("second_front_legion.json", 0.0);
    eprintln!("legion rout: second_front_k 1 {on:?}, 0 {off:?}");
    let off = off.expect("without second_front_k the flanked legion should break");
    // with it the legion fights on in two divisions far longer (BG 1.26: 'long and vigorously')
    assert!(on.map(|t| t > off + 600.0).unwrap_or(true), "legion rout {on:?} vs {off}");
    let (pon, pos_on) = run("second_front_phalanx.json", 1.0);
    let (poff, pos_off) = run("second_front_phalanx.json", 0.0);
    eprintln!("phalanx rout: 1 {pon:?}, 0 {poff:?}");
    assert_eq!(pon, poff, "the phalanx cannot face about: the switch must change nothing");
    assert_eq!(pos_on, pos_off);
}

#[test]
fn modest_frontage_loss_does_not_hollow_out_a_complete_rear_rank() {
    let mut w = battlesim::World::from_json(include_str!("../../../scenarios/tests/second_front_legion.json")).unwrap();
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (20, 2));
    let front = w.lat.cw0[0];
    let depth = w.els[0].depth;
    w.els[0].width = 19.49 * front;
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (20, 2));
    assert!((w.lat.cw[0] * 20.0 - w.els[0].width).abs() < 0.001);
    assert_eq!(w.lat.cd[0] * 2.0, depth);
    // A deliberate change in depth can still create a short rear row.
    w.els[0].depth = depth * 1.5;
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (19, 3));
}

#[test]
fn flankers_reach_occupied_ranks_while_the_opposite_wing_is_still_lapping() {
    let mut w = battlesim::World::from_json(include_str!("../../../scenarios/tests/second_front_legion.json")).unwrap();
    w.tun.second_front_k = 0.0;
    let mut waiting = 0.0;
    let mut simultaneous = 0.0;
    while !w.ended && w.t < 1800.0 {
        w.step();
        let legion = &w.els[0];
        let engaged = |j| legion.contact_w.iter().any(|&(foe, _, width)| foe == j && width > 0.0);
        if engaged(2) {
            if engaged(1) && w.els[1].wrap_by.iter().any(|&(foe, men)| foe == 0 && men > 0.0) {
                simultaneous += w.dt;
            }
        } else if simultaneous == 0.0 && legion.contacts.iter().any(|&(j, _)| j == 2) {
            waiting += w.dt;
        }
    }
    assert!(waiting < 60.0, "initially waited {waiting} s on the empty wing");
    assert!(simultaneous > 180.0, "only {simultaneous} s fighting on both fronts");
}

#[test]
fn one_rider_lost_does_not_leave_a_single_cell_in_a_new_rear_rank() {
    let mut w = battlesim::World::from_json(r#"{
        "name":"Mounted ranks","libraries":["ancient"],"era":"ancient",
        "start":"10:00","duration_h":0.1,"dt":2,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
          {"id":"horse","name":"Horse","side":"a","units":[{"type":"greek_cav","men":400,
             "formation":"cav_line","ranks":4,"facing":0,"at":[1000,1000]}]},
          {"id":"line","name":"Line","side":"b","units":[{"type":"greek_hoplite","men":800,
             "formation":"hoplite_phalanx","ranks":12,"facing":0,"at":[1000,1100]}]}
        ]
    }"#).unwrap();
    w.rebuild_grid();
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (13, 1));
    w.els[0].men -= 1.0;
    w.els[0].width *= 399.0 / 400.0;
    w.lattice_step();
    assert_eq!((w.lat.nu[0], w.lat.nv[0]), (13, 1));
    assert_eq!(w.lat.cd[0], w.els[0].depth);
}
