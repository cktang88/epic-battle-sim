//! A command can meet both standing and fleeing opponents in the same tick.
//! The struck face and both bodies' initial states must belong to one contact.
use battlesim::{
    geom::Aspect,
    scenario::{Cmds, EngState},
    world::MState,
    World,
};
use serde_json::json;

fn touch(w: &mut World, i: usize, face_i: Aspect, j: usize, face_j: Aspect) {
    w.els[i].contacts.push((j as u32, face_i as u8));
    w.els[j].contacts.push((i as u32, face_j as u8));
}

#[test]
fn standing_contact_keeps_its_own_face_and_pre_combat_state() {
    let scene = json!({
        "name": "Mixed contacts", "libraries": ["ancient"], "start": "08:00",
        "duration_h": 0.1, "dt": 2, "map": {"width": 1000, "height": 1000},
        "sides": [{"id": "a", "name": "A", "retreat_bearing": 180},
                  {"id": "b", "name": "B", "retreat_bearing": 0}],
        "oob": [
            {"id": "left", "name": "Left", "side": "a",
             "units": [{"type": "roman_legionary", "men": 100, "count": 2,
                        "line": [[400, 700], [600, 700]], "facing": 0}]},
            {"id": "right", "name": "Right", "side": "b",
             "units": [{"type": "roman_legionary", "men": 100, "count": 2,
                        "line": [[400, 300], [600, 300]], "facing": 180}]}
        ],
        "checkpoints": [
            {"id": "standing_flank", "kind": "engagement", "a": "left", "b": "right",
             "state": "first_contact", "mode": "non_fleeing_melee", "on": "flank",
             "at": "08:00:04", "sd": 1}
        ]
    });
    let mut w = World::from_json(&scene.to_string()).unwrap();
    let (a, b) = (Cmds::One("left".into()), Cmds::One("right".into()));
    let [a0, a1] = w.cmds[w.cmd_ix["left"]].elements[..] else { panic!("expected two left bodies") };
    let [b0, b1] = w.cmds[w.cmd_ix["right"]].elements[..] else { panic!("expected two right bodies") };
    w.hist.t.push(0.);

    // Only the fleeing body is struck on its flank. A simultaneous frontal
    // clash gives the very same two commands a standing melee as well.
    w.t = 2.;
    w.els[b1].ph.fleeing0 = true;
    w.els[b1].state = MState::Routing;
    touch(&mut w, a0, Aspect::Front, b0, Aspect::Front);
    touch(&mut w, a1, Aspect::Front, b1, Aspect::Flank);
    w.fid_tick();

    // The flank contact now breaks a previously standing body. Its own
    // front reaches an opponent's rear in the same tick.
    w.t = 4.;
    for e in &mut w.els {
        e.contacts.clear();
    }
    touch(&mut w, a0, Aspect::Front, b0, Aspect::Flank);
    touch(&mut w, a1, Aspect::Rear, b0, Aspect::Front);
    w.els[b0].ph.fleeing0 = false;
    w.els[b0].state = MState::Routing;
    w.fid_tick();

    // On the next tick the same contacts involve a body already in flight.
    w.t = 6.;
    w.els[b0].ph.fleeing0 = true;
    w.fid_tick();
    w.hist.t.push(60.);

    let hit = |from: &Cmds, to: &Cmds, sec: u8, mode: &str, face: Option<&str>| {
        let t = Some(format!("08:00:{sec:02}"));
        w.engagement_check(from, to, EngState::ContactInWindow, &t, &t, &None, 1.,
            &Some(mode.into()), &face.map(str::to_owned)).0
    };
    let standing = "non_fleeing_melee";
    assert!(hit(&a, &b, 2, "melee", Some("flank")));
    assert!(hit(&a, &b, 2, standing, None));
    assert!(!hit(&a, &b, 2, standing, Some("flank")));
    assert!(hit(&a, &b, 4, standing, Some("flank")));
    assert!(!hit(&a, &b, 4, standing, Some("rear")));
    assert!(hit(&b, &a, 4, standing, Some("rear")));
    assert!(!hit(&b, &a, 4, standing, Some("flank")));
    assert!(hit(&b, &a, 6, "melee", Some("rear")));
    assert!(!hit(&b, &a, 6, standing, None));
    assert!(!hit(&a, &b, 6, standing, None));
    assert_eq!(w.evaluate()[0].event_s, Some(4.));
}
