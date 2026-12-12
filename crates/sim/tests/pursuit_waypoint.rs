//! Cowpens seed 2, 07:25:42. The third company of the 71st checked its pursuit
//! beyond the objective. Reapplying the approach waypoint sent it back south.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::{Act, Mode},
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

// Let movement pass an actual ordered point. Merely clearing the queue
// (for example, when going back for ammunition) proves no such progress.
fn pass_next(w: &mut World) {
    let e = &mut w.els[0];
    let n = e.ordered_via;
    e.pos = *e.via.front().unwrap();
    e.act = Act::Moving;
    w.rebuild_grid();
    w.movement_phase();
    assert_eq!(w.els[0].ordered_via, n - 1);
    w.els[0].act = Act::Idle;
}

#[test]
fn a_pursuer_does_not_repeat_a_completed_approach() {
    // At Hydaspes the two squadrons completed both turns, then chased
    // fugitives and reversed course for the old second turn.
    let last = [825., 1190.];
    for fresh in [false, true] {
        let mut w = pursuit_end(1., OrderSpec { via: vec![APPROACH, last], ..attack() });
        pass_next(&mut w);
        pass_next(&mut w);
        w.els[0].pos = V2::new(983., 831.);
        for _ in 0..2 {
            w.t += w.dt;
            w.rejoin_after_pursuit(0, fresh);
            assert!(w.els[0].via.is_empty());
            assert_eq!(w.els[0].ordered_via, 0);
            assert_eq!(w.els[0].goal, w.els[0].slot);
        }
        let c = w.els[0].cmd;
        assert_eq!(w.cmds[c].order.as_ref().unwrap().spec.via, [APPROACH, last]);
    }
}

#[test]
fn returning_from_off_map_keeps_only_unfinished_approaches() {
    for completed in [false, true] {
        let mut w = pursuit_end(1., attack());
        if completed {
            pass_next(&mut w);
        }
        let e = &mut w.els[0];
        e.present = false;
        e.off_until = w.t;
        e.pos = V2::new(983., 70.);
        e.ph.p0 = e.pos;
        e.ph.cap = -1.;
        w.rebuild_grid();
        w.movement_phase();
        assert!(w.els[0].present);
        assert_eq!(w.els[0].via.is_empty(), completed);
        assert_eq!(w.els[0].goal, w.els[0].slot);
    }
}

#[test]
fn completed_approach_does_not_skip_a_crossing_or_a_replacement_route() {
    let mut w = pursuit_end(1., attack());
    pass_next(&mut w);
    w.els[0].pos = V2::new(983., 831.);
    w.els[0].slot = V2::new(1190., 860.);
    w.rejoin_after_pursuit(0, true);
    assert_eq!(waypoints(&w), [APPROACH]); // cliff across the direct path

    pass_next(&mut w);
    w.els[0].pos = V2::new(983., 831.);
    let c = w.els[0].cmd;
    w.set_order(c, attack(), true);
    w.execute_orders();
    w.t += w.dt;
    w.rejoin_after_pursuit(0, true);
    assert_eq!(waypoints(&w), [APPROACH]);
}

#[test]
fn reaching_a_local_evasion_goal_does_not_consume_an_ordered_turn() {
    let mut w = pursuit_end(1., attack());
    w.els[0].act = Act::Evading;
    w.els[0].evade_left = 60.;
    w.rebuild_grid();
    w.movement_phase();
    assert_eq!(waypoints(&w), [APPROACH]);
    assert_eq!(w.els[0].ordered_via, 1);
    assert_eq!(w.els[0].act, Act::Idle);
    assert_eq!(w.els[0].evade_left, 0.);
}

#[test]
fn checked_pursuers_resume_the_attack_without_retracing_the_approach() {
    // The snapshot doesn't record whether the approach was consumed or bypassed.
    for consumed in [false, true] {
        let mut w = pursuit_end(2.0, attack());
        assert_eq!(waypoints(&w), [APPROACH]);
        let slot = w.els[0].slot;
        if consumed {
            let pos = w.els[0].pos;
            pass_next(&mut w);
            w.els[0].pos = pos;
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
fn an_empty_queue_alone_does_not_prove_that_the_approach_was_completed() {
    for (level, fresh) in [(1.0, true), (2.0, false)] {
        let mut w = pursuit_end(level, attack());
        w.els[0].via.clear();
        w.els[0].ordered_via = 0;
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
