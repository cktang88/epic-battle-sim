//! A company has rallied behind a holding line and is walking back to its
//! station when the command receives a withdrawal order (Cowpens seed 3).
use battlesim::{
    scenario::{DeployKind, OrderKind, OrderSpec, Target},
    world::{Act, MState, Mode},
    World,
};

fn line(keep: f32, trial: f32) -> World {
    let mut w = World::from_json(r#"{
        "name":"Withdrawing line", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"07:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
            {"id":"line","name":"Line","side":"a","units":[
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[700,800]},
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[800,800]},
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[900,800]}],
             "initial":{"kind":"hold","immediate":true}},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"continental","men":100,"facing":0,"at":[800,1300]}]}
        ]}"#).unwrap();
    w.tun.keep_arr_k = keep;
    w.tun.withdraw_slot_k = trial;
    w.execute_orders();
    w
}

fn rejoin(w: &mut World) {
    // The command's original Hold is older than the rout. Rejoining it
    // restores the assigned station before the new order arrives.
    let e = &mut w.els[2];
    e.routs = 1;
    e.rout_t = 30.0;
    assert!(e.rout_t > e.order_t);
    e.pos.y = 200.0;
    e.goal = e.pos;
    e.mode = Mode::Rally;
    e.state = MState::Steady;
    w.t = 300.0;
    w.rejoin_order(2);
    assert_eq!(w.els[2].mode, Mode::Hold);
    assert_eq!(w.els[2].goal, w.els[2].slot);
    assert!(w.els[2].order_t > w.els[2].rout_t);
    assert!((w.els[2].goal.y - 800.0).abs() < 0.1);
    assert!((w.cmd_centroid(w.cmd_ix["line"]).unwrap().y - 600.0).abs() < 0.1);
}

fn withdraw(w: &mut World, deploy: Option<DeployKind>, expected: [f32; 3]) {
    let c = w.cmd_ix["line"];
    w.t = 364.0;
    w.set_order(c, OrderSpec {
        kind: OrderKind::Withdraw,
        target: Some(Target::Pos([800.0, 700.0])),
        facing: Some(180.0),
        deploy,
        ..Default::default()
    }, true);
    w.execute_orders();
    for (e, y) in w.els[..3].iter().zip(expected) {
        assert_eq!(e.mode, Mode::Withdraw);
        assert_eq!(e.goal, e.slot);
        assert!((e.slot.y - y).abs() < 0.1, "expected y {y}, got {}", e.slot.y);
    }
}

#[test]
fn keep_withdrawal_uses_the_return_station_and_the_other_companies_actual_positions() {
    for keep in [0.0, 1.0] {
        let mut w = line(keep, 1.0);
        rejoin(&mut w);
        // The second company advanced 30 m. Only the third is rejoining.
        // Their effective centre is (800 + 830 + 800) / 3 = 810.
        w.els[1].pos.y = 830.0;
        withdraw(&mut w, None, [690.0, 720.0, 690.0]);
    }
}

#[test]
fn default_withdrawal_keeps_the_current_positions_even_with_the_attack_rally_trial() {
    for rally in [1.0, 2.0] {
        let mut w = line(0.0, 0.0);
        w.tun.rally_k = rally;
        rejoin(&mut w);
        withdraw(&mut w, None, [900.0, 900.0, 300.0]);
    }
}

#[test]
fn a_stale_station_and_an_ordinary_displacement_do_not_reform_the_line() {
    for keep in [0.0, 1.0] {
        let mut w = line(keep, 1.0);
        rejoin(&mut w);
        w.els[2].goal = w.els[2].pos;
        withdraw(&mut w, None, [900.0, 900.0, 300.0]);

        let mut w = line(keep, 1.0);
        w.els[2].pos.y = 650.0;
        withdraw(&mut w, Some(DeployKind::Keep), [750.0, 750.0, 600.0]);
    }
}

#[test]
fn an_explicit_line_withdrawal_gives_the_returning_company_a_place_in_the_rank() {
    for keep in [0.0, 1.0] {
        let mut w = line(keep, 1.0);
        rejoin(&mut w);
        withdraw(&mut w, Some(DeployKind::Line), [700.0; 3]);
        assert!(w.els[0].slot.x < w.els[1].slot.x && w.els[1].slot.x < w.els[2].slot.x);
    }
}

#[test]
fn a_pursuit_can_retain_the_old_hold_station_without_returning_to_it() {
    let mut w = line(1.0, 1.0);
    rejoin(&mut w);
    w.els[2].act = Act::Pursuing;
    w.els[2].charge = Some(3);
    withdraw(&mut w, None, [900.0, 900.0, 300.0]);
}
