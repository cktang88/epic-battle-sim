//! A flank column behind an engaged friend must get around the occupied
//! corner before it can close on the exposed side of the enemy.

use battlesim::geom::{Aspect, V2};
use battlesim::{world::Act, World};
use serde_json::json;

fn corner(seek: bool, side: f32) -> World {
    let body = |id: &str, team: &str, x: f32, y: f32, facing: f32| json!({
        "id": id, "name": id, "side": team, "leader": {"name": id, "skill": 0.8},
        "experience": 0.8, "motivation": 0.3, "rest": 0.9,
        "units": [{"name": id, "type": "libyan_heavy", "formation": "sword_order",
                   "count": 1, "men": 400, "ranks": 20, "at": [x, y], "facing": facing}],
        "initial": {"kind": "hold", "immediate": true}
    });
    let mut wing = body("wing", "a", 1000. + side * 20., 1065., 0.);
    wing["initial"] = json!({"kind":"attack", "target":"foe", "immediate":true, "seek_flanks":seek});
    let scenario = json!({
        "name": "Screened flank", "libraries": ["ancient"], "era": "ancient",
        "start": "08:00", "duration_h": 0.2, "dt": 2,
        "map": {"width":2000, "height":2000, "cell":20},
        "sides": [{"id":"a","name":"A","retreat_bearing":180},
                  {"id":"b","name":"B","retreat_bearing":0}],
        "oob": [wing, body("screen","a",1000.,1025.,0.), body("foe","b",1000.,1000.,180.)],
        "checkpoints": []
    });
    World::from_json(&scenario.to_string()).unwrap()
}

#[test]
fn flankers_round_either_corner_but_supports_keep_station() {
    for side in [-1., 1.] {
        for seek in [false, true] {
            let mut w = corner(seek, side);
            let mut engaged = false;
            while !w.ended && w.t < 120. {
                let start = w.els[0].pos;
                w.step();
                let (wing, screen, foe) = (&w.els[0], &w.els[1], &w.els[2]);
                assert!(wing.pos.dist(start) <= w.dt * w.reg.unit_types[wing.ut].run);
                assert!(w.lattice_gap(0, 1, V2::ZERO) >= -0.02);
                if w.t <= w.dt {
                    assert!(foe.contacts.iter().any(|c| c.0 == 1));
                    assert!(screen.obb().seg_span(wing.pos, foe.pos).is_some());
                }
                if wing.contacts.iter().any(|c| c.0 == 2) {
                    assert!((wing.pos.x - foe.pos.x) * side > foe.width * 0.5);
                    assert!(foe.contacts.contains(&(0, Aspect::Flank as u8)),
                        "wing {:?}, foe {:?}, contacts {:?}", wing.pos, foe.pos, foe.contacts);
                    engaged = true;
                    break;
                }
                if !seek {
                    assert_ne!(wing.act, Act::Charging);
                }
            }
            assert_eq!(engaged, seek, "side {side}, ended at {:?}", w.els[0].pos);
        }
    }
}

#[test]
fn the_sidestep_keeps_the_facing_used_to_check_clearance() {
    for side in [-1., 1.] {
        let mut w = corner(true, side);
        w.tun.perceive_every = 1;
        let (start, facing) = (w.els[0].pos, w.els[0].facing);
        w.step();
        let wing = &w.els[0];
        assert!(wing.flank_step && wing.act == Act::Moving);
        assert!((wing.pos.x - start.x) * side > 0.);
        assert!((wing.facing - facing).abs() < 1e-5, "turned to {} rad", wing.facing);
    }
}

#[test]
fn a_closed_outside_lane_does_not_send_the_wing_across_the_enemy_front() {
    // Start at x=990, just clear of the cliff west of x=980. The east
    // exit stays open throughout. Only the outside lane changes.
    let mut w = corner(true, -0.5);
    w.execute_orders();
    let cell = w.terrain.idx(V2::new(970., 1070.));
    let plain = w.terrain.kind[cell];
    let cliff = w.reg.terrain_id("cliff").unwrap() as u8;
    for ground in [plain, cliff, plain] {
        w.terrain.kind[cell] = ground;
        w.rebuild_grid();
        w.perceive();
        w.decide();
        let wing = &w.els[0];
        assert_eq!(wing.charge, None);
        if ground == cliff {
            assert!(!wing.flank_step);
            // Closing up on the support axis remains legal.
            let lateral = (wing.goal - wing.pos).dot(V2::from_bearing(wing.axis).perp());
            assert!(lateral.abs() < 0.01, "took the opposite exit to {:?}", wing.goal);
        } else {
            assert!(wing.flank_step && wing.goal.x < wing.pos.x);
        }
    }
}

#[test]
fn the_detour_requires_a_held_enemy_and_room_to_move() {
    for case in ["free", "ordered turn", "blocked", "open"] {
        let mut w = corner(true, -1.);
        w.execute_orders();
        match case {
            "free" => w.els[2].pos.y -= 6.,
            "ordered turn" => {
                w.els[0].via.push_front(V2::new(1080., 1065.));
                w.els[0].ordered_via = 1;
            }
            "blocked" => {
                let cliff = w.reg.terrain_id("cliff").unwrap() as u8;
                for x in [970., 1010.] {
                    for y in [1050., 1070., 1090.] {
                        let cell = w.terrain.idx(V2::new(x, y));
                        w.terrain.kind[cell] = cliff;
                    }
                }
            }
            _ => {}
        }
        w.rebuild_grid();
        w.perceive();
        w.decide();
        let wing = &w.els[0];
        assert_eq!(wing.charge, None);
        if case == "open" {
            assert!(wing.goal.x < wing.pos.x);
        } else {
            // The usual support halt may close up on its axis.
            let lateral = (wing.goal - wing.pos).dot(V2::from_bearing(wing.axis).perp());
            assert!(lateral.abs() < 0.01, "{case} moved {lateral} m off axis");
        }
    }
}
