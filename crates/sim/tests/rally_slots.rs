//! An automatic attack after taking an objective must not treat a rally point as
//! the cohort's station. Use actual objective mail and run only the command phase.
use battlesim::{
    geom::V2,
    scenario::{DeployKind, OrderKind, OrderSpec, Target},
    world::{MState, Mode},
    World,
};

const FIELD: &str = r#"{
  "name":"rallied foot on a fresh objective","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":1,"dt":2,
  "map":{"width":4000,"height":4000,"cell":20},
  "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
  "oob":[
    {"id":"wing","name":"Wing","side":"a","leader":{"name":"General","skill":0.6},"children":[
      {"id":"line","name":"Line","units":[
        {"type":"roman_legionary","men":275,"name":"west","facing":0,"at":[1420,800],"ranks":17},
        {"type":"roman_legionary","men":275,"name":"east","facing":0,"at":[1580,920],"ranks":17}],
       "initial":{"kind":"attack","target":"old","immediate":true}}]},
    {"id":"foe","name":"Slingers","side":"b","units":[
      {"type":"balearic_slinger","men":400,"name":"foe","facing":180,"at":[1500,400],"ranks":8}]},
    {"id":"old","name":"First objective","side":"b","units":[
      {"type":"balearic_slinger","men":400,"name":"old","facing":180,"at":[1500,860],"ranks":8}]}
  ],"checkpoints":[]
}"#;

fn line(rally: f32, keep: f32) -> World {
    let mut w = World::from_json(FIELD).unwrap();
    w.tun.rally_k = rally;
    w.tun.keep_arr_k = keep;
    w.execute_orders();
    w
}

fn send_follow_up(w: &mut World) {
    let old = w.cmds[w.cmd_ix["old"]].elements[0];
    w.els[old].state = MState::Gone;
    w.t = 660.0;
    w.tick = (w.t / w.dt) as u64;
    w.leader_ai();
    let c = w.cmd_ix["line"];
    let mail = w.cmds[c].inbox.first().expect("objective taken, no courier sent");
    assert!(mail.objective_origin.is_some() && !mail.lost);
    assert!(matches!(&mail.order.target, Some(Target::Named(n)) if n == "foe"));
    w.t = mail.eta;
    w.process_inboxes();
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
}

fn rally(w: &mut World) {
    let e = &mut w.els[1];
    e.rout_t = 30.0;
    e.routs = 1;
    e.state = MState::Rallying;
    e.mode = Mode::Rally;
    e.pos.y += 2400.0;
    e.goal = e.pos;
}

fn check_spacing(w: &World, right: f32, forward: f32) {
    let o = w.cmds[w.cmd_ix["line"]].order.as_ref().unwrap();
    let fwd = V2::from_bearing(o.facing);
    let diff = w.els[1].slot - w.els[0].slot;
    let (x, y) = (diff.dot(fwd.perp()), diff.dot(fwd));
    assert!((x - right).abs() < 0.1 && (y - forward).abs() < 0.1,
        "expected right {right} ahead {forward}, got {x} and {y}");
}

#[test]
fn follow_up_keeps_the_issued_line_through_rally_release_and_retarget() {
    for keep in [0.0, 1.0] {
        let mut w = line(2.0, keep);
        check_spacing(&w, 160.0, -120.0);
        send_follow_up(&mut w);
        // The cohort rallies during the processing delay, after the courier arrives.
        rally(&mut w);
        w.execute_orders();
        check_spacing(&w, 160.0, -120.0);
        assert!(w.els[0].slot.dist(V2::new(1420.0, 340.0)) < 0.1);
        assert!(w.els[1].slot.dist(V2::new(1580.0, 460.0)) < 0.1);

        w.els[1].state = MState::Steady;
        w.rejoin_order(1);
        assert_eq!(w.els[1].mode, Mode::Attack);
        let before = w.els[1].slot;
        w.els[2].pos.x += 600.0;
        w.t = w.cmds[w.cmd_ix["line"]].order.as_ref().unwrap().retarget_t;
        w.execute_orders();
        assert!(w.els[1].slot.dist(before) > 300.0);
        check_spacing(&w, 160.0, -120.0);
    }
}

#[test]
fn ordinary_follow_up_keeps_the_current_shape_after_a_long_march() {
    let mut w = line(2.0, 0.0);
    send_follow_up(&mut w);
    w.els[0].pos.x += 2000.0;
    w.els[1].pos.x += 2100.0;
    w.execute_orders();
    check_spacing(&w, 260.0, -120.0);
}

#[test]
fn a_target_refresh_during_flight_cannot_overwrite_the_issued_shape() {
    let mut w = line(2.0, 0.0);
    w.t = w.cmds[w.cmd_ix["line"]].order.as_ref().unwrap().retarget_t;
    rally(&mut w);
    w.els[1].state = MState::Broken;
    w.els[1].mode = Mode::Attack;
    w.execute_orders();
    assert!(w.els[1].slot.dist(w.els[0].slot) > 2000.0);

    // The standing cohort finishes the old attack while its companion is away.
    w.els[0].pos = w.els[0].slot;
    send_follow_up(&mut w);
    w.els[1].state = MState::Rallying;
    w.els[1].mode = Mode::Rally;
    w.execute_orders();
    check_spacing(&w, 160.0, -120.0);
}

#[test]
fn a_new_deployment_supersedes_the_opening_arrangement() {
    let mut w = line(2.0, 0.0);
    let c = w.cmd_ix["line"];
    let mut spec = w.cmds[c].order.as_ref().unwrap().spec.clone();
    spec.deploy = Some(DeployKind::Line);
    spec.facing = Some(90.0);
    w.set_order(c, spec, true);
    w.execute_orders();
    let spacing = w.els[1].slot.dist(w.els[0].slot);
    assert!(spacing < 100.0);
    for e in &mut w.els[..2] {
        e.pos = e.slot;
        e.facing = e.goal_facing;
    }
    send_follow_up(&mut w);
    rally(&mut w);
    w.execute_orders();
    check_spacing(&w, spacing, 0.0);
}

#[test]
fn explicit_attack_on_the_same_enemy_does_not_inherit_the_formation() {
    let mut w = line(2.0, 0.0);
    send_follow_up(&mut w);
    rally(&mut w);
    let c = w.cmd_ix["line"];
    assert_eq!(w.sent_on[&c], "foe");
    w.set_order(c, OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Named("foe".into())),
        ..Default::default()
    }, true);
    w.execute_orders();
    check_spacing(&w, 160.0, -2520.0);
}

#[test]
fn previous_rout_or_repulse_does_not_supply_a_trusted_layout() {
    for (routs, state) in [(1, MState::Steady), (0, MState::Rallying)] {
        let mut w = line(2.0, 0.0);
        w.els[1].routs = routs;
        w.els[1].state = state;
        let c = w.cmd_ix["line"];
        let spec = w.cmds[c].order.as_ref().unwrap().spec.clone();
        w.set_order(c, spec, true);
        w.execute_orders();
        send_follow_up(&mut w);
        rally(&mut w);
        w.execute_orders();
        check_spacing(&w, 160.0, -2520.0);
    }
}

#[test]
fn a_change_to_loose_order_invalidates_the_line() {
    let mut w = line(2.0, 0.0);
    send_follow_up(&mut w);
    w.els[1].base_form = w.reg.formation("skirmish").unwrap();
    rally(&mut w);
    w.execute_orders();
    check_spacing(&w, 160.0, -2520.0);
}

#[test]
fn an_absent_cohort_cannot_inherit_another_cohorts_station() {
    let field = FIELD.replace(r#""name":"west""#, r#""name":"west","count":2"#);
    let mut w = World::from_json(&field).unwrap();
    w.tun.rally_k = 2.0;
    let c = w.cmd_ix["line"];
    assert_eq!(w.cmds[c].elements.len(), 3);
    w.els[1].present = false;
    w.execute_orders();
    for i in [0, 2] {
        w.els[i].pos = w.els[i].slot;
    }
    send_follow_up(&mut w);
    w.els[1].present = true;
    rally(&mut w);
    w.execute_orders();
    assert!(w.cmds[c].order.as_ref().unwrap().keep_arr.is_none());
    assert!(w.els[1].slot.dist(w.els[0].slot) > 2000.0);
}

#[test]
fn level_one_reproduces_the_displacement() {
    let mut w = line(1.0, 0.0);
    send_follow_up(&mut w);
    rally(&mut w);
    w.execute_orders();
    check_spacing(&w, 160.0, -2520.0);
}
