//! A stationary flank threat outside charge distance should draw the line around
//! only if the defenders can reply at that distance.
use battlesim::{world::Mode, World};
use serde_json::json;

fn held_line(defender: &str, offset: f32) -> World {
    let scn = json!({
        "name":"Standing line", "libraries":["medieval"], "era":"medieval",
        "start":"09:00", "duration_h":0.5, "dt":2, "map":{"width":600,"height":600,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"line","name":"Line","side":"a","units":[
                {"type":defender,"men":160,"ranks":4,"at":[300,300],"facing":0}],
             "initial":{"kind":"hold","immediate":true}},
            {"id":"enemy","name":"Enemy","side":"b","units":[
                {"type":"norman_archer","men":160,"ranks":4,"at":[300.0+offset,300.0-offset],"facing":225}],
             "initial":{"kind":"hold","immediate":true}}
        ]
    });
    let mut w = World::from_json(&scn.to_string()).unwrap();
    w.execute_orders();
    w.rebuild_grid();
    w.perceive();
    let gap = w.els[0].obb().gap(&w.els[1].obb());
    assert!(gap < w.effective_range(1));
    assert_eq!(gap > w.tun.inf_charge_dist, offset == 75.);
    assert_eq!(w.els[0].mode, Mode::Hold);
    w.decide();
    w
}

#[test]
fn a_short_range_reply_cannot_reach_distant_archers() {
    let w = held_line("fyrd", 75.);
    assert!(!w.els[0].can_reply);
    assert_eq!(w.els[0].goal_facing, w.els[0].axis);
}

#[test]
fn an_answerable_volley_or_a_close_threat_still_draws_a_turn() {
    let w = held_line("english_longbowman", 75.);
    assert!(w.els[0].can_reply);
    assert!((w.els[0].goal_facing.to_degrees() - 45.).abs() < 0.01);
    let w = held_line("fyrd", 50.);
    assert!((w.els[0].goal_facing.to_degrees() - 45.).abs() < 0.01);
}
