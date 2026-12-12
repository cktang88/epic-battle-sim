//! A charge can run across the army's line of retreat. At Hydaspes a
//! withdrawing wing turned into the same opponent that it had just refused.
use battlesim::{geom::V2, world::{Act, Mode}, World};

fn approaching() -> World {
    let mut w = World::from_json(r#"{
        "name":"Across the front", "libraries":["ancient"], "era":"ancient",
        "start":"08:30", "duration_h":1, "dt":2, "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","units":[
                {"type":"indian_chariot","men":270,"facing":270,"at":[1100,1000]}]},
            {"id":"centre","name":"Centre","side":"b","units":[
                {"type":"phalangite","men":1500,"ranks":12,"facing":180,"at":[1000,1000]}]}
        ]
    }"#).unwrap();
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
fn expired_approach_opens_the_local_gap_before_turning() {
    let mut w = approaching();
    w.els[0].walk_up = w.dt;
    w.resolve_charges();
    let a = &w.els[0];
    assert!(a.recoil && a.mode == Mode::Withdraw && a.charge.is_none());
    let start = a.obb().gap(&w.els[1].obb());
    assert!((start - 12.0).abs() < 0.01);
    for _ in 0..10 {
        w.step();
        let e = &w.els[0];
        let gap = e.obb().gap(&w.els[1].obb());
        assert!(gap >= start - 0.01 && e.contacts.is_empty(), "gap {gap} after {} s", w.t);
    }
    assert!(w.els[0].obb().gap(&w.els[1].obb()) > start + 1.0);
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
