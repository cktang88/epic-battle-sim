//! Micro test of Tuning::last_line_k: an army whose front line is beaten holds while a fresh reserve
//! stands at hand (Clausewitz IV.9), but not on a body looking on from out of reach.
//! World: scenarios/tests/last_line_reserve.json (front 150 m from the enemy, made to run; reserve
//! 2 x 240 formed 60 m behind it, or moved 4.8 km along the line).

use battlesim::world::MState;

fn world(last_line: f32, far: bool) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/last_line_reserve.json");
    let mut src = std::fs::read_to_string(path).unwrap();
    if far {
        src = src.replace("[[600, 860], [1000, 860]]", "[[5400, 860], [5800, 860]]");
    }
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.last_line_k = last_line;
    w
}

/// Seconds until the South army breaks with its front made to run (None: not within 20 min).
fn break_time(last_line: f32, far: bool) -> Option<f32> {
    let mut w = world(last_line, far);
    let front: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("Front")).collect();
    while w.t < 1200.0 {
        for &i in &front {
            if w.els[i].active() && !w.els[i].state.fleeing() {
                w.els[i].state = MState::Routing;
                w.els[i].morale = 0.1;
            }
        }
        w.step();
        if w.sides[1].broken {
            return Some(w.t);
        }
    }
    None
}

#[test]
fn reserve_at_hand_holds_onlooker_does_not() {
    let (off_near, off_far) = (break_time(0.0, false), break_time(0.0, true));
    let (on_near, on_far) = (break_time(1.0, false), break_time(1.0, true));
    eprintln!("break (s): last_line_k 0: reserve at hand {off_near:?}, afar {off_far:?}; 1: at hand {on_near:?}, afar {on_far:?}");
    assert!(off_far.is_some(), "old rule: the army breaks with its reserve afar");
    assert!(on_near.is_none(), "a fresh reserve at hand, as strong as the enemy's, holds the army");
    assert!(on_far.is_some(), "a body looking on from 4.8 km holds nothing");
    assert_eq!(on_far, off_far, "out of reach, the rule changes nothing");
}
