//! Cowpens seed 2, 07:25:42. The third company of the 71st checked its pursuit
//! beyond the objective. Reapplying the approach waypoint sent it back south.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::Mode,
    World,
};

const APPROACH: [f32; 2] = [860.0, 1300.0];

fn attack() -> OrderSpec {
    OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Pos([880.0, 860.0])),
        via: vec![APPROACH],
        ..Default::default()
    }
}

fn pursuit_end(level: f32, order: OrderSpec) -> World {
    let mut w = World::from_json(r#"{
        "name":"Pursuit beyond a waypoint", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"06:45", "duration_h":1, "dt":2, "map":{"width":1800,"height":1800,"cell":20,
          "features":[{"terrain":"cliff","shape":"poly","pts":[[1080,750],[1120,750],[1120,1000],[1080,1000]]}]},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"71st","name":"71st","side":"a","units":[
                {"type":"highlander","men":111,"formation":"awi_line","facing":0,"at":[983,1500]}]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[880,860]}]}
        ]
    }"#).unwrap();
    w.tun.route_march_k = level;
    let c = w.cmd_ix["71st"];
    w.t = 1794.0;
    w.set_order(c, order, true);
    w.t = 1796.0;
    w.execute_orders();
    assert_eq!(w.els[0].order_t, w.t);
    // Pre-movement position at the pursuit check. The caller has already
    // cleared the pursuit action and its target before returning to orders.
    w.t = 2442.0;
    let e = &mut w.els[0];
    e.pos = V2::new(983.0, 830.9);
    e.goal = e.pos;
    w
}

fn waypoints(w: &World) -> Vec<[f32; 2]> {
    w.els[0].via.iter().map(|p| [p.x, p.y]).collect()
}

#[test]
fn checked_pursuers_resume_the_attack_without_retracing_the_approach() {
    // The snapshot doesn't record whether the approach was consumed or bypassed.
    for consumed in [false, true] {
        let mut w = pursuit_end(2.0, attack());
        assert_eq!(waypoints(&w), [APPROACH]);
        let slot = w.els[0].slot;
        if consumed {
            w.els[0].via.clear();
        }
        w.rejoin_after_pursuit(0, true);
        assert!(w.els[0].via.is_empty());
        assert_eq!(w.els[0].mode, Mode::Attack);
        assert_eq!(w.els[0].goal, slot);
        // Only this return changed. Ordinary rejoining still uses the command's route.
        w.rejoin_order(0);
        assert_eq!(waypoints(&w), [APPROACH]);
    }
}

#[test]
fn level_one_and_pursuits_ending_without_fresh_opposition_keep_the_route() {
    for (level, fresh) in [(1.0, true), (2.0, false)] {
        let mut w = pursuit_end(level, attack());
        w.els[0].via.clear();
        w.rejoin_after_pursuit(0, fresh);
        assert_eq!(waypoints(&w), [APPROACH]);
    }
}

#[test]
fn proximity_to_an_unpassed_objective_does_not_cancel_the_approach() {
    let mut w = pursuit_end(2.0, attack());
    // Slightly north of the objective, but still short along the oblique last leg.
    w.els[0].pos = V2::new(800.0, 859.0);
    w.rejoin_after_pursuit(0, true);
    assert_eq!(waypoints(&w), [APPROACH]);
}

#[test]
fn the_order_must_have_reached_the_company_before_this_tick() {
    for applied in [false, true] {
        let mut w = pursuit_end(2.0, attack());
        let c = w.els[0].cmd;
        let previous = w.els[0].order_t;
        w.set_order(c, attack(), true);
        w.execute_orders();
        if !applied {
            // The command has distributed its replacement, but this company
            // was still away when it did so.
            w.els[0].order_t = previous;
        }
        w.els[0].via.clear();
        w.rejoin_after_pursuit(0, true);
        assert_eq!(waypoints(&w), [APPROACH]);
    }
}

#[test]
fn named_targets_moves_and_longer_routes_keep_their_waypoints() {
    for order in [
        OrderSpec { target: Some(Target::Named("foe".into())), ..attack() },
        OrderSpec { kind: OrderKind::Move, ..attack() },
    ] {
        let mut w = pursuit_end(2.0, order);
        w.rejoin_after_pursuit(0, true);
        assert_eq!(waypoints(&w), [APPROACH]);
    }
    // Normal route joining trims the first leg. The one remaining point
    // still belongs to a multi-waypoint order.
    let last = [825.0, 1190.0];
    let mut w = pursuit_end(2.0, OrderSpec { via: vec![APPROACH, last], ..attack() });
    w.rejoin_after_pursuit(0, true);
    assert_eq!(waypoints(&w), [last]);
}

#[test]
fn crossing_the_target_plane_does_not_remove_a_detour_or_a_distant_approach() {
    for (pos, slot) in [
        (V2::new(983., 831.), V2::new(1190., 860.)), // cliff between company and slot
        (V2::new(880., 200.), V2::new(880., 860.)), // far past the objective
        (V2::new(1400., 859.), V2::new(1390., 860.)), // far off the approach axis
    ] {
        let mut w = pursuit_end(2., attack());
        w.els[0].pos = pos;
        w.els[0].slot = slot;
        w.rejoin_after_pursuit(0, true);
        assert_eq!(waypoints(&w), [APPROACH]);
    }
}
