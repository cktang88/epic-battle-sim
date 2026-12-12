//! Pursuers come back during movement, after the neighbour grid has been built.
use battlesim::{geom::V2, World};
use serde_json::json;

fn returning_pair(screen_first: bool, spacing: f32) -> World {
    let mut units = [
        json!({"type":"balearic_slinger","count":1,"name":"Screen","men":120,
               "formation":"skirmish","ranks":10,"at":[600,300],"facing":90}),
        json!({"type":"greek_hoplite","count":1,"name":"Line","men":640,
               "formation":"hoplite_phalanx","ranks":8,"at":[900,300],"facing":0}),
    ];
    if !screen_first {
        units.reverse();
    }
    let spec = json!({
        "name":"Returning pursuers","libraries":["ancient"],"era":"ancient",
        "start":"08:00","duration_h":0.1,"dt":1,"map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"pair","name":"Pursuers","side":"a","units":units},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"greek_hoplite","count":1,"men":400,"formation":"hoplite_phalanx",
                 "at":[800,1400],"facing":180}
            ]}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.inv = Some(Default::default());
    for i in 0..2 {
        let e = &mut w.els[i];
        e.present = false;
        e.off_until = 2.0;
        e.pos = V2::new(800.0 + spacing * i as f32, 50.0);
        e.goal = e.pos;
        e.slot = e.pos;
    }
    w.step();
    w
}

#[test]
fn overlapping_screen_and_line_return_one_tick_apart_in_either_order() {
    for first in [true, false] {
        let mut w = returning_pair(first, 0.0);
        w.step();
        assert!(w.els[0].present && w.els[0].off_until == 0.0);
        assert!(!w.els[1].present && w.els[1].off_until == 2.0);
        w.step();
        assert!(w.els[..2].iter().all(|e| e.present && e.off_until == 0.0));
        let log = w.inv.as_ref().unwrap();
        assert_eq!(log.friend_ovl, 0, "{:?}", log.examples);
    }
}

#[test]
fn separate_pursuers_return_together() {
    let mut w = returning_pair(true, 200.0);
    w.step();
    assert!(w.els[..2].iter().all(|e| e.present && e.off_until == 0.0));
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
}

#[test]
fn screen_can_return_through_a_line_arriving_before_movement() {
    let mut w = returning_pair(false, 0.0);
    // A reinforcement enters before the grid is built, even on the same tick.
    w.els[0].off_until = 0.0;
    w.arrive_q.push(0);
    w.step();
    assert!(w.els[..2].iter().all(|e| e.present && e.off_until == 0.0));
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
}
