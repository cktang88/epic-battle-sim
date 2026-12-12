//! A short assault line can meet the end files of a much wider holding line.
//! Falling back along a line between their centres would carry it across the front.
use battlesim::{geom::Aspect, world::Mode, World};

fn assault(facing: f32, offset: f32, gap: f32) -> World {
    let mut w = World::from_json(r#"{
        "name":"Recoil at the end of a line", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"attack","name":"Assault","side":"a","units":[
                {"type":"greek_hoplite","men":200,"ranks":8,"facing":0,"at":[1000,1000]}]},
            {"id":"wall","name":"Wall","side":"b","units":[
                {"type":"greek_hoplite","men":800,"ranks":8,"facing":180,"at":[1000,900]}]}
        ]
    }"#).unwrap();
    w.tun.repulse_k = 1.0;
    w.els[0].mode = Mode::Attack;
    w.els[0].morale = 0.05;
    w.els[0].cohesion = 0.9;
    w.els[0].facing = facing;
    w.els[1].mode = Mode::Hold;
    w.els[1].facing = facing + std::f32::consts::PI;
    let a = w.els[0].obb();
    let b = w.els[1].obb();
    w.els[1].pos = a.c + a.fwd * (a.hd + b.hd + gap) + a.right * (offset * b.hw);
    w.rebuild_grid();
    w.perceive();
    w
}

#[test]
fn beaten_foot_opens_the_rally_gap_across_the_front() {
    for (facing, offset) in [(0.0, -0.9), (1.1, 0.9)] {
        let mut w = assault(facing, offset, 0.5);
        assert_eq!(w.els[0].contacts, [(1, Aspect::Front as u8)]);
        let mut a = w.els[0].obb();
        let b = w.els[1].obb();
        assert!(a.gap(&b) > 0.0);
        w.morale_phase();
        let e = &w.els[0];
        assert!(e.repulsed && e.feigning && e.mode == Mode::Withdraw);
        let step = e.goal - e.pos;
        assert!(step.dot(a.right).abs() < 0.01, "lateral drift {step:?}");
        assert!(step.dot(a.fwd) < 0.0);
        a.c = e.goal;
        assert!((a.gap(&b) - w.tun.rally_clear_m).abs() < 0.01);
    }
}

#[test]
fn a_frontal_corner_contact_does_not_send_the_recoil_sideways() {
    for (facing, side, front_gap) in [(0.0, -1.0, 0.5), (1.1, 1.0, 0.5), (1.1, -1.0, -0.01)] {
        let mut w = assault(facing, 0.0, front_gap);
        let mut a = w.els[0].obb();
        let mut b = w.els[1].obb();
        // The end files meet across a 1 m lateral gap, even just past flush.
        b.c += a.right * (side * (a.hw + b.hw + 1.0));
        w.els[1].pos = b.c;
        w.rebuild_grid();
        w.perceive();
        assert_eq!(w.els[0].contacts, [(1, Aspect::Front as u8)]);
        assert!(a.gap_axis(&b).1.dot(a.right).abs() > 0.99);
        w.morale_phase();
        let e = &w.els[0];
        assert!(e.repulsed && e.mode == Mode::Withdraw);
        let step = e.goal - e.pos;
        assert!(step.dot(a.right).abs() < 0.01, "lateral drift {step:?}");
        assert!(step.dot(a.fwd) < 0.0);
        a.c = e.goal;
        assert!((a.gap(&b) - w.tun.rally_clear_m).abs() < 0.01);
    }
}

#[test]
fn a_replacement_order_waits_for_the_recoil_to_end() {
    use battlesim::{geom::V2, scenario::{OrderKind, OrderSpec, Target}, world::MState};
    let mut w = assault(0.0, 0.9, 0.5);
    w.morale_phase();
    let goal = w.els[0].goal;
    assert!(w.els[0].repulsed);
    w.t += w.dt;
    w.set_order(w.els[0].cmd, OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Pos([1200.0, 500.0])),
        via: vec![[1150.0, 750.0]],
        ..Default::default()
    }, true);
    w.execute_orders();
    let e = &w.els[0];
    assert_eq!(e.goal, goal);
    assert_eq!(e.mode, Mode::Withdraw);
    assert!(e.via.is_empty());
    assert!(e.slot.dist(V2::new(1200.0, 500.0)) < 0.01);
    w.els[0].pos = goal;
    w.rebuild_grid();
    w.perceive();
    w.morale_phase();
    assert_eq!(w.els[0].state, MState::Rallying);
    w.els[0].state = MState::Steady;
    w.rejoin_order(0);
    assert_eq!(w.els[0].mode, Mode::Attack);
    assert_eq!(w.els[0].goal, w.els[0].slot);
    assert_eq!(w.els[0].via.front(), Some(&V2::new(1150.0, 750.0)));
}

#[test]
fn an_attacking_enemy_still_precludes_a_controlled_recoil() {
    let mut w = assault(0.0, 0.9, 0.5);
    w.els[1].mode = Mode::Attack;
    w.morale_phase();
    let e = &w.els[0];
    assert!(e.state.fleeing() && !e.repulsed && !e.feigning);
}

#[test]
fn a_formed_recoil_keeps_its_front_until_clear_of_contact() {
    for guard in [0.0, 1.0] {
        let mut w = assault(0.0, 0.9, 0.5);
        w.tun.retire_face_k = guard;
        let a = w.els[0].obb();
        w.step();
        let e = &w.els[0];
        assert!(e.repulsed && e.feigning && e.mode == Mode::Withdraw);
        assert!(!e.contacts.is_empty() && e.pedem.is_none());
        assert!((e.pos - a.c).dot(a.fwd) < -0.1);
        let facing = e.obb().fwd.dot(a.fwd);
        if guard == 0.0 {
            assert!(facing < -0.99);
            continue;
        }
        assert!(facing > 0.99, "turned its back in contact");
        for _ in 0..10 {
            w.step();
            let e = &w.els[0];
            if e.contacts.is_empty() {
                break;
            }
            assert!(e.obb().fwd.dot(a.fwd) > 0.99);
        }
        let e = &w.els[0];
        assert!(e.contacts.is_empty());
        assert!(e.obb().fwd.dot(a.fwd) < -0.99, "failed to face about once clear");
    }
}
