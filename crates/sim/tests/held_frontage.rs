//! A diagonal approach to the far end of a continuous line should not
//! make the other end wheel out of its place (Hastings, western fyrd).
use battlesim::{geom::wrap_angle, world::MState, World};
use serde_json::json;

fn wall(enemy_x: f32) -> World {
    // Three 30 m fronts, separated by a metre. The enemy stands in
    // front of the first body, beyond the second body's frontage.
    let units: Vec<_> = [200, 231, 262].into_iter().map(|x| json!({
        "type":"fyrd","men":320,"ranks":8,"formation":"shield_wall","at":[x,300],"facing":0
    })).collect();
    let scenario = json!({
        "name":"A held line","libraries":["medieval"],"era":"medieval",
        "start":"09:00","duration_h":0.5,"dt":2,"map":{"width":600,"height":600,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"wall","name":"Wall","side":"a","units":units,"initial":{"kind":"hold","immediate":true}},
            {"id":"foot","name":"Foot","side":"b","units":[
                {"type":"norman_infantry","men":80,"ranks":4,"at":[enemy_x,240],"facing":180}],
             "initial":{"kind":"hold","immediate":true}}
        ]
    });
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    w.execute_orders();
    assert!(w.els[2].obb().gap(&w.els[3].obb()) < w.tun.inf_charge_dist);
    w
}

fn turn(mut w: World) -> f32 {
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let e = &w.els[2];
    wrap_angle(e.goal_facing - e.axis).to_degrees()
}

#[test]
fn a_connected_line_covers_the_diagonal_approach() {
    let mut unguarded = wall(200.);
    unguarded.tun.line_keep_k = 0.;
    assert!(turn(unguarded) < -40.);
    assert_eq!(turn(wall(200.)), 0.);
}

#[test]
fn an_exposed_flank_or_a_breach_still_draws_a_turn() {
    assert!(turn(wall(173.)) < -40.);
    let mut breached = wall(200.);
    breached.els[1].state = MState::Routing;
    assert!(turn(breached) < -40.);
    let mut second_line = wall(200.);
    second_line.els[1].pos.y += 10.;
    assert!(turn(second_line) < -40.);
    let mut isolated = wall(200.);
    isolated.els[0].present = false;
    isolated.els[1].present = false;
    assert!(turn(isolated) < -40.);
}
