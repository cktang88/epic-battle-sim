//! Cowpens. The 17th Light Dragoons inherited the British infantry's
//! requirement to fire a volley before charging a retiring militia line.
use battlesim::{
    scenario::{AttackStyle, OrderKind, OrderSpec, Target},
    world::Act,
    World,
};
use serde_json::json;

fn attack(unit: &str, enabled: bool) -> World {
    let spec = json!({
        "name":"Mixed command","libraries":["napoleonic","ancient"],"era":"napoleonic",
        "start":"06:45","duration_h":1,"dt":2,"map":{"width":1200,"height":1200,"cell":10},
        "sides":[
            {"id":"a","name":"A","retreat_bearing":180,"doctrine":{"preset":"british_awi_rush"}},
            {"id":"b","name":"B","retreat_bearing":0}
        ],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","children":[
                {"id":"body","name":"Body","units":[{"type":unit,"men":50,"at":[600,700],"facing":0}]}
            ],"initial":{"kind":"attack","target":"foe","immediate":true}},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"militia","men":100,"at":[600,535],"facing":180}]}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.tun.retreat_imm = 1.0;
    if !enabled {
        w.tun.horse_doctrine_k = 0.0;
    }
    w.execute_orders();
    let c = w.cmd_ix["body"];
    assert!(w.cmds[c].order.as_ref().unwrap().spec.from_parent);
    assert_eq!(w.cmds[c].doctrine.attack_style, Some(AttackStyle::FireThenCharge));
    w
}

#[test]
fn formed_horse_can_charge_without_the_infantry_volley() {
    for enabled in [false, true] {
        let mut w = attack("light_dragoon_awi", enabled);
        w.rebuild_grid();
        w.perceive();
        w.decide();
        let e = &w.els[0];
        assert_eq!(e.volleys, 0);
        if enabled {
            assert_eq!(e.style, AttackStyle::Shock);
            assert_eq!(e.act, Act::Charging);
            assert_eq!(e.charge, Some(1));
        } else {
            assert_eq!(e.style, AttackStyle::FireThenCharge);
            assert_eq!(e.act, Act::Moving);
            assert_eq!(e.charge, None);
        }
    }
}

#[test]
fn explicit_mounted_styles_apply_only_to_their_order() {
    let mut w = attack("light_dragoon_awi", true);
    for c in [w.cmd_ix["wing"], w.cmd_ix["body"]] {
        for style in [Some(AttackStyle::Fire), Some(AttackStyle::FireThenCharge), Some(AttackStyle::Skirmish), None] {
            let spec = OrderSpec {
                kind: OrderKind::Attack,
                target: Some(Target::Named("foe".into())),
                style,
                immediate: true,
                ..Default::default()
            };
            w.set_order(c, spec, true);
            w.execute_orders();
            assert_eq!(w.els[0].style, style.unwrap_or(AttackStyle::Shock));
        }
    }
}

#[test]
fn infantry_and_skirmishing_horse_keep_their_styles() {
    assert_eq!(attack("awi_redcoat", true).els[0].style, AttackStyle::FireThenCharge);
    assert_eq!(attack("numidian_cav", true).els[0].style, AttackStyle::Skirmish);
}
