//! A charge can run across the army's line of retreat. At Hydaspes a
//! withdrawing wing turned into the same opponent that it had just refused.
use battlesim::{geom::V2, scenario::{OrderKind, OrderSpec, Target}, world::{Act, Mode}, World};
use serde_json::{json, Value};

fn approaching() -> World {
    approaching_on(json!({"width":2000,"height":2000,"cell":20}))
}

fn approaching_on(map: Value) -> World {
    let mut w = World::from_json(&json!({
        "name":"Across the front", "libraries":["ancient"], "era":"ancient",
        "start":"08:30", "duration_h":1, "dt":2, "map":map,
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","units":[
                {"type":"indian_chariot","men":270,"facing":270,"at":[1100,1000]}]},
            {"id":"centre","name":"Centre","side":"b","units":[
                {"type":"phalangite","men":1500,"ranks":12,"facing":180,"at":[1000,1000]}]}
        ]
    }).to_string()).unwrap();
    let b = w.els[1].obb();
    let a = w.els[0].obb();
    w.els[0].pos = b.c + V2::new(b.hw + a.hd + 12.0, 0.0);
    w.els[0].act = Act::Charging;
    w.els[0].charge = Some(1);
    w.els[0].mode = Mode::Attack;
    w.els[1].mode = Mode::Hold;
    w.rebuild_grid();
    w
}

#[test]
fn recoil_halts_short_of_the_edge_or_a_cliff_and_rejoins_after_reforming() {
    for map in [
        json!({"width":1200,"height":2000,"cell":20}),
        json!({"width":2000,"height":2000,"cell":20,"features":[
            {"terrain":"cliff","shape":"rect","c":[1210,1000],"size":[20,2000]}]}),
    ] {
        let mut w = approaching_on(map);
        let c = w.els[0].cmd;
        w.set_order(c, OrderSpec {
            kind: OrderKind::Attack, target: Some(Target::Pos([1000., 1000.])), ..Default::default()
        }, true);
        w.execute_orders();
        w.els[0].act = Act::Charging;
        w.els[0].charge = Some(1);
        w.els[0].walk_up = w.dt;
        w.resolve_charges();
        let goal = w.els[0].goal;
        assert!(goal.x > w.els[0].pos.x && goal.x < 1200., "{goal:?}");
        for _ in 0..150 {
            if w.els[0].recoil_t > 0.0 { break; }
            w.step();
        }
        let e = &w.els[0];
        assert_eq!(e.mode, Mode::Hold);
        assert!(e.pos.dist(goal) < 3.0 && e.recoil_t > w.t, "{:?}, {goal:?}", e.pos);
        let ready = e.recoil_t;
        for _ in 0..150 {
            w.step();
        }
        assert_eq!(w.t, ready);
        assert!(!w.els[0].recoil);
        assert_eq!(w.els[0].mode, Mode::Attack);
    }
}

#[test]
fn only_a_recoil_takes_its_blocked_halt_as_the_reforming_station() {
    for recoil in [false, true] {
        let mut w = World::from_json(include_str!("../../../scenarios/tests/cav_vs_square.json")).unwrap();
        w.lattice_step();
        // Within half a frontage of the goal, the last march made no
        // progress through the supporting line. The way is now clear.
        let horse = &mut w.els[0];
        let halt = horse.pos;
        let goal = halt + V2::new(0., 20.);
        horse.goal = goal;
        horse.recoil = recoil;
        horse.mode = Mode::Withdraw;
        horse.act = Act::Moving;
        horse.phs.last_march = true;
        horse.phs.last_net = V2::ZERO;
        w.rebuild_grid();
        w.movement_phase();
        let horse = &w.els[0];
        assert_eq!(horse.mode, Mode::Hold);
        assert_eq!(horse.recoil_t > w.t, recoil);
        assert_eq!(horse.goal, if recoil { halt } else { goal });
        w.decide();
        assert_eq!(w.els[0].act, if recoil { Act::Idle } else { Act::Moving });
    }
}

#[test]
fn expired_approach_opens_the_local_gap_before_turning() {
    let mut w = approaching();
    // This turn belongs to the attack. A recoil lasts beyond the
    // initial milling interval and must keep moving away afterwards.
    w.els[0].via.push_back(V2::new(900., 1000.));
    w.els[0].ordered_via = 1;
    w.els[0].walk_up = w.dt;
    w.resolve_charges();
    let a = &w.els[0];
    assert!(a.recoil && a.mode == Mode::Withdraw && a.charge.is_none());
    let start = a.obb().gap(&w.els[1].obb());
    assert!((start - 12.0).abs() < 0.01);
    let mut previous = start;
    for _ in 0..35 {
        w.step();
        let e = &w.els[0];
        let gap = e.obb().gap(&w.els[1].obb());
        assert!(gap >= previous - 0.01 && e.contacts.is_empty(), "gap {previous} -> {gap} after {} s", w.t);
        previous = gap;
    }
    assert!(w.els[0].obb().gap(&w.els[1].obb()) > start + 1.0);
}

#[test]
fn keep_an_oblique_retreat_only_if_the_turn_clears_the_opponent() {
    for degrees in [10.0_f32, 65.0] {
        let mut w = approaching();
        let (s, c) = degrees.to_radians().sin_cos();
        let army = V2::new(c, s);
        w.sides[0].retreat = army;
        w.els[0].walk_up = w.dt;
        w.resolve_charges();
        let e = &w.els[0];
        let expected = if degrees == 10.0 { army } else { V2::new(1., 0.) };
        assert!(e.goal.dist(e.pos + expected * 300.) < 0.01, "{degrees} degrees: {:?}", e.goal);
    }
}

#[test]
fn refusal_does_not_send_the_formation_back_through_its_opponent() {
    for retreat in [V2::new(-1.0, 0.0), V2::new(0.0, 1.0), V2::new(1.0, 0.0)] {
        let mut w = approaching();
        w.sides[0].retreat = retreat;
        // Exercise the refusal itself separately from timing out on approach.
        w.tun.refuse_k = 100.0;
        w.resolve_charges();
        let e = &w.els[0];
        assert!(e.recoil && e.act == Act::Milling);
        let delta = e.goal - e.pos;
        assert!((delta.x - 300.0).abs() < 0.01 && delta.y.abs() < 0.01, "{delta:?}");
    }
}
