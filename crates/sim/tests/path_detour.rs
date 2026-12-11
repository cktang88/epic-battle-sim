//! path_k. A 20 m strip of cliff stands between a march and its destination.
//! The shortest distance to the destination drops below 100 m before the turn.
use battlesim::{geom::V2, World};

fn march(x: u32, y: u32, goal: u32, men: u32) -> World {
    World::from_json(&format!(r#"{{
      "name":"March round a cliff","libraries":["medieval"],"era":"medieval","start":"10:00","duration_h":0.22,"dt":2,
      "map":{{"width":800,"height":700,"cell":5,"base":"grass",
        "features":[{{"terrain":"cliff","shape":"poly","pts":[[300,0],[320,0],[320,520],[300,520]]}}]}},
      "sides":[{{"id":"a","name":"A","retreat_bearing":270}},{{"id":"b","name":"B","retreat_bearing":90}}],
      "oob":[
        {{"id":"march","name":"March","side":"a","leader":{{"name":"Thegn","skill":0.6}},
          "units":[{{"type":"norman_infantry","count":1,"men":{men},"name":"Marchers","at":[{x},{y}],"formation":"deep_mass","ranks":6,"facing":90}}],
          "initial":{{"kind":"move","target":[{goal},420],"immediate":true}}}},
        {{"id":"far","name":"Far","side":"b","leader":{{"name":"Far","skill":0.5}},
          "units":[{{"type":"fyrd","count":1,"men":25,"name":"Fyrd","at":[750,40],"formation":"shield_wall","ranks":4,"facing":270}}],
          "initial":{{"kind":"hold","immediate":true}}}}
      ]}}"#)).unwrap()
}

fn reaches_goal(mut w: World, goal: f32) {
    while !w.ended {
        w.step();
        let e = &w.els[0];
        assert!(w.terrain.move_cost(e.pos, e.kind, false, false, w.env.wet) < 99.0, "entered cliff at {:?}", e.pos);
    }
    let p = w.els[0].pos;
    assert!(p.dist(V2::new(goal, 420.0)) < 3.0, "stalled at {p:?}");
}

#[test]
fn keeps_detour_inside_a_hundred_metres() {
    reaches_goal(march(250, 430, 355, 60), 355.0);
}

#[test]
fn a_short_march_blocked_by_the_cliff_finds_the_way_round() {
    reaches_goal(march(280, 430, 355, 60), 355.0);
}

#[test]
fn a_wide_front_cannot_skip_a_blind_corner() {
    // The goal stays over 100 m away while rounding the cliff. The first
    // corner comes within the footprint before the next leg is passable.
    let mut w = march(250, 430, 500, 300);
    w.step();
    let n = w.els[0].route.len();
    assert!(n >= 2);
    while !w.ended && w.els[0].route.len() == n {
        let p = w.els[0].pos;
        let q = w.els[0].route[1];
        w.step();
        if w.els[0].route.len() < n {
            // At the cliff's west edge, the line to the next point must
            // already be south of its end.
            let y = p.y + (q.y - p.y) * (300.0 - p.x) / (q.x - p.x);
            assert!(y >= 520.0, "cut the cliff from {p:?} to {q:?} at y={y}");
        }
    }
    reaches_goal(w, 500.0);
}

#[test]
fn a_turn_inside_the_arrival_tolerance_must_still_clear_the_cliff() {
    // Two metres to the corner. From here the next leg cuts the cliff,
    // but from the actual corner it clears the southern end.
    let mut w = march(297, 519, 355, 60);
    w.execute_orders();
    let turn = V2::new(297.0, 521.0);
    let e = &mut w.els[0];
    e.route_for = e.goal;
    e.route = [turn, V2::new(322.5, 521.0), e.goal].into();
    w.step();
    let e = &w.els[0];
    assert_eq!(e.route.front(), Some(&turn), "the 3 m arrival tolerance skipped a blocked turn");
    assert!(e.pos.y > 519.0, "did not advance toward the turn at {:?}", e.pos);
    reaches_goal(w, 355.0);
}

#[test]
fn a_new_mission_discards_the_old_detour_even_within_a_half_diagonal() {
    use battlesim::scenario::{OrderKind, OrderSpec, Target};

    let mut w = march(215, 430, 325, 600);
    w.step();
    let e = &w.els[0];
    assert!(e.route.len() > 1);
    // The new order stops on this side of the cliff, 35 m from the old
    // goal and inside the usual tolerance for a moving target.
    let goal = [290.0, 420.0];
    assert!(e.route_for.dist(V2::new(goal[0], goal[1])) < e.obb().radius());
    let order = OrderSpec { kind: OrderKind::Move, target: Some(Target::Pos(goal)), immediate: true, ..Default::default() };
    w.set_order(e.cmd, order, true);
    w.step();
    assert!(w.els[0].route.is_empty(), "kept a route for the superseded order");
    reaches_goal(w, goal[0]);
}
