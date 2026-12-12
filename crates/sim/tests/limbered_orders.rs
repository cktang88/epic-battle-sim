//! Austerlitz's marching columns start with mobile batteries. At Waterloo
//! the Grand Battery also starts mobile, but waits for a later order.
use battlesim::{
    scenario::{OrderKind, OrderSpec, Target},
    world::Act,
    World,
};

fn column() -> World {
    let mut w = World::from_json(r#"{
        "name":"Mobile column", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"06:30", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":10},
        "sides":[
            {"id":"al","name":"Allies","retreat_bearing":180,"doctrine":{"preset":"russian_1805"}},
            {"id":"fr","name":"French","retreat_bearing":0}
        ],
        "oob":[
            {"id":"column","name":"Column","side":"al","units":[
                {"type":"foot_art_6","men":64,"at":[700,900],"facing":0,"formation":"limbered"}]},
            {"id":"opposite","name":"Opposite","side":"fr","units":[
                {"type":"fr_line","men":500,"at":[700,700],"facing":180,"formation":"column"}]}
        ]
    }"#).unwrap();
    w.tun.limber_k = 1.0;
    w.tun.perceive_every = 1;
    w
}

fn deliver(w: &mut World, kind: OrderKind, formation: Option<&str>) {
    let spec = OrderSpec {
        kind,
        formation: formation.map(str::to_owned),
        target: Some(Target::Pos([700.0, 700.0])),
        ..Default::default()
    };
    w.set_order(w.cmd_ix["column"], spec, true);
    w.execute_orders();
}

#[test]
fn inherited_advance_can_deploy_a_unit_that_started_mobile() {
    let mut w = column();
    let mobile = w.els[0].form;
    let deployed = w.reg.formation("battery").unwrap();
    // Even with a visible target, the initial hold does not deploy the unit.
    w.step();
    assert!(w.els[0].target.is_some());
    assert_eq!(w.els[0].form_target, mobile);
    deliver(&mut w, OrderKind::Attack, None);
    let e = &w.els[0];
    assert_eq!(e.base_form, deployed);
    assert_eq!((e.form, e.form_target, e.form_left), (mobile, mobile, 0.0));
    w.step();
    let e = &w.els[0];
    assert_eq!(e.act, Act::Firing);
    assert_eq!(e.form, mobile);
    assert_eq!(e.form_target, deployed);
    assert!(e.form_left > 0.0);
    for _ in 0..100 {
        if w.els[0].form == deployed {
            break;
        }
        w.step();
    }
    assert_eq!(w.els[0].form, deployed);
}

#[test]
fn travel_and_explicit_formations_keep_precedence() {
    let mut w = column();
    let mobile = w.els[0].form;
    for (kind, formation) in [
        (OrderKind::Move, None),
        (OrderKind::Hold, None),
        (OrderKind::Attack, Some("limbered")),
    ] {
        deliver(&mut w, kind, formation);
        w.step();
        let e = &w.els[0];
        assert_eq!((e.base_form, e.form, e.form_target), (mobile, mobile, mobile));
    }
    deliver(&mut w, OrderKind::Bombard, Some("battery"));
    assert_eq!(w.els[0].form_target, w.reg.formation("battery").unwrap());
}

#[test]
fn bombard_without_a_formation_uses_the_registered_default() {
    let mut w = column();
    deliver(&mut w, OrderKind::Bombard, None);
    let e = &w.els[0];
    assert_eq!(w.reg.formations[e.base_form].id, w.reg.unit_types[e.ut].default_formation);
    assert_eq!(e.form, e.form_target);
    assert!(w.reg.formations[e.form].limbered);
}
