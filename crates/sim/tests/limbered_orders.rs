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

#[test]
fn an_advance_near_the_engagement_boundary_deploys_once() {
    let mut w = column();
    let mobile = w.els[0].form;
    let deployed = w.reg.formation("battery").unwrap();
    // The target is just inside the engagement radius in travel formation,
    // but outside it after the change in depth, with both centres fixed.
    let radius = w.els[0].engage_r;
    let depth = w.reg.formations[deployed].rank_d;
    w.els[0].pos.y = w.els[1].pos.y + radius + 0.5 * w.els[1].depth + 0.25 * (w.els[0].depth + depth);
    let start = w.els[0].pos;
    let front = w.els[0].obb().gap(&w.els[1].obb());
    assert!(front < radius && front + 0.5 * (w.els[0].depth - depth) > radius);
    deliver(&mut w, OrderKind::Attack, None);
    let mut changes = 0;
    let mut last = mobile;
    for tick in 0..150 {
        w.step();
        let e = &w.els[0];
        assert_eq!(e.target, Some(1));
        if tick == 0 {
            assert_eq!(e.eng_tgt, None, "a first sighting gets no retention tolerance");
            assert_eq!(e.form_target, mobile);
        }
        if e.form != last {
            changes += 1;
            last = e.form;
        }
    }
    assert_eq!(changes, 1, "a change of depth must not trigger another change");
    assert_eq!(w.els[0].form, deployed);
    assert_eq!(w.els[0].act, Act::Firing);
    assert!(w.els[0].pos.dist(start) > 0.0);

    // A small shift of the same visible body's near edge can take it just
    // outside the boundary again. Keep the halt within arrival tolerance.
    w.els[1].pos.y = w.els[0].pos.y - 0.5 * (depth + w.els[1].depth) - radius - 0.5;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    assert_eq!(w.els[0].target, Some(1));
    assert_eq!((w.els[0].act, w.els[0].form_target), (Act::Firing, deployed));

    // Crossing the arrival tolerance must restart the advance even
    // though the same target remains visible.
    w.els[1].pos.y -= 3.0;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let e = &w.els[0];
    assert_eq!(e.target, Some(1));
    assert_eq!((e.act, e.form_target), (Act::Moving, mobile));
}

#[test]
fn a_new_attack_at_the_same_station_must_reacquire_the_target() {
    let mut w = column();
    deliver(&mut w, OrderKind::Attack, None);
    w.advance(180.0);
    let at = w.els[0].pos;
    let radius = w.els[0].engage_r;
    w.els[1].pos.y = at.y - 0.5 * (w.els[0].depth + w.els[1].depth) - radius - 0.5;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    // The existing halt tolerates a small shift of the same visible front.
    assert_eq!((w.els[0].act, w.els[0].eng_tgt), (Act::Firing, Some(1)));

    // Hold keeps the battery firing. A fresh attack at the very same
    // position still has to use the original engagement radius.
    for kind in [OrderKind::Hold, OrderKind::Attack] {
        w.apply_to_element(0, &OrderSpec { kind, ..Default::default() }, at, 0.0);
        w.decide();
        assert_eq!(w.els[0].target, Some(1));
        if kind == OrderKind::Hold {
            assert_eq!(w.els[0].act, Act::Firing);
        }
    }
    assert_eq!(w.els[0].eng_tgt, None);
}

#[test]
fn a_turn_and_a_shorter_stop_distance_use_the_same_deployed_shape() {
    let mut w = column();
    w.tun.perceive_every = 3;
    let mobile = w.els[0].form;
    let deployed = w.reg.formation("battery").unwrap();
    // The engagement check already passes. The separate stop decision
    // must still allow room for the turn and the change in depth.
    let c = w.els[0].cmd;
    w.cmds[c].doctrine.fire_range = Some(200.0);
    w.els[0].pos.x += 70.0;
    w.els[0].pos.y += 19.0;
    assert!(w.els[0].obb().gap(&w.els[1].obb()) < 200.0);
    deliver(&mut w, OrderKind::Attack, None);
    for _ in 0..3 {
        w.step();
    }
    let e = &w.els[0];
    assert_eq!(e.eng_tgt, Some(1));
    assert_eq!((e.act, e.form_target), (Act::Moving, mobile));
    for _ in 0..100 {
        w.step();
        let e = &w.els[0];
        if e.form == deployed {
            assert_eq!(e.form_target, deployed);
        }
    }
    assert_eq!((w.els[0].act, w.els[0].form), (Act::Firing, deployed));
}
