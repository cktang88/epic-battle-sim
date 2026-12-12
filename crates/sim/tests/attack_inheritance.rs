//! Austerlitz, Bagration's wing. Its general advance used the infantry's
//! attack style for every subordinate. The batteries kept marching toward
//! an occupied centre even after the formation could advance no farther.
use battlesim::{
    scenario::{AttackStyle, OrderKind, OrderSpec, Target},
    world::{Act, Mode},
    World,
};

fn wing() -> World {
    let mut w = World::from_json(r#"{
        "name":"Mixed wing", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"06:30", "duration_h":1, "dt":2, "map":{"width":1500,"height":1500,"cell":10},
        "sides":[
            {"id":"al","name":"Allies","retreat_bearing":180,"doctrine":{"preset":"russian_1805"}},
            {"id":"fr","name":"French","retreat_bearing":0}
        ],
        "oob":[
            {"id":"wing","name":"Wing","side":"al","children":[
                {"id":"battery","name":"Battery","units":[
                    {"type":"foot_art_12","men":104,"at":[700,800],"facing":0,"formation":"battery"}]},
                {"id":"line","name":"Infantry","units":[
                    {"type":"russian_line","men":650,"at":[850,800],"facing":0,"formation":"column"}]}
            ],"initial":{"kind":"attack","target":[700,650],"immediate":true}},
            {"id":"opposite","name":"Opposite","side":"fr","units":[
                {"type":"fr_line","men":650,"at":[700,650],"facing":180,"formation":"column"}]}
        ]
    }"#).unwrap();
    // Deliver the wing order to both children in the same call.
    w.tun.retreat_imm = 1.0;
    w.execute_orders();
    w
}

#[test]
fn a_wing_advance_keeps_the_battery_out_of_the_infantry_assault() {
    let mut w = wing();
    let b = w.cmd_ix["battery"];
    assert!(w.cmds[b].order.as_ref().unwrap().spec.from_parent);
    assert_eq!(w.cmds[b].doctrine.attack_style, Some(AttackStyle::Shock));
    assert_eq!(w.els[0].mode, Mode::Attack);
    assert_eq!(w.els[0].style, AttackStyle::Fire);
    assert_eq!(w.els[1].style, AttackStyle::Shock);
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let e = &w.els[0];
    assert!(matches!(e.act, Act::Firing | Act::Idle));
    assert_eq!(e.goal, e.pos);
}

#[test]
fn an_explicit_style_applies_only_to_its_order() {
    let mut w = wing();
    let b = w.cmd_ix["battery"];
    for style in [Some(AttackStyle::Shock), Some(AttackStyle::Skirmish), None] {
        let spec = OrderSpec {
            kind: OrderKind::Attack,
            style,
            target: Some(Target::Pos([700.0, 650.0])),
            ..Default::default()
        };
        w.set_order(b, spec, true);
        w.execute_orders();
        assert_eq!(w.els[0].style, style.unwrap_or(AttackStyle::Fire));
    }
}

#[test]
fn explicit_parent_style_and_non_attack_orders_keep_their_meaning() {
    let mut w = wing();
    let c = w.cmd_ix["wing"];
    for (kind, mode, style) in [
        (OrderKind::Attack, Mode::Attack, Some(AttackStyle::FireThenCharge)),
        (OrderKind::Hold, Mode::Hold, None),
        (OrderKind::Move, Mode::Move, None),
        (OrderKind::Bombard, Mode::Bombard, None),
    ] {
        let spec = OrderSpec {
            kind,
            style,
            immediate: true,
            target: Some(Target::Pos([700.0, 650.0])),
            ..Default::default()
        };
        w.set_order(c, spec, true);
        w.execute_orders();
        assert_eq!(w.els[0].mode, mode);
        assert_eq!(w.els[0].style, style.unwrap_or(AttackStyle::Fire));
        assert_eq!(w.els[1].style, style.unwrap_or(AttackStyle::Shock));
    }
}
