//! At Zama, a Numidian squadron turned for unengaged veterans 533 m away
//! as soon as the last horse of the enemy wing began to rout.
use battlesim::{
    scenario::{OrderKind, OrderSpec, Target},
    world::MState,
    World,
};
use serde_json::json;

const RIDER: usize = 0;
const QUARRY: usize = 1;
const FOOT: usize = 2;

fn wing(unit: &str, pursue: Option<bool>, state: MState, gap: f32) -> World {
    let spec = json!({
        "name":"Mounted pursuit","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.25,"dt":2,
        "map":{"width":2400,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":90}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","leader":{"name":"Prefect","skill":0.8},
             "units":[{"type":unit,"men":240,"at":[900,1300],"facing":0}],
             "initial":{"kind":"attack","target":"horse","pursue":pursue,"immediate":true}},
            {"id":"horse","name":"Horse","side":"b",
             "units":[{"type":"roman_cav","men":240,"at":[1800,1300],"facing":270}]},
            {"id":"foot","name":"Foot","side":"b",
             "units":[{"type":"roman_legionary","men":480,"at":[900,760],"facing":180}]}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.execute_orders();
    let c = w.els[RIDER].cmd;
    assert_eq!(w.cmds[c].distributed_foe, Some((w.els[QUARRY].cmd, OrderKind::Attack)));
    assert_eq!(w.cmds[c].distributed_pursue, pursue);
    w.els[QUARRY].state = state;
    w.els[QUARRY].routed_once = state != MState::Steady;
    w.els[FOOT].pos.y = w.els[RIDER].pos.y - gap - 0.5 * (w.els[RIDER].depth + w.els[FOOT].depth);
    w
}

fn select(w: &mut World) -> Option<u32> {
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[RIDER].nearest_enemy.unwrap().0, FOOT as u32);
    w.decide();
    w.els[RIDER].eng_tgt
}

#[test]
fn driving_off_the_horse_does_not_authorize_a_distant_attack_on_foot() {
    for unit in ["numidian_cav", "carthaginian_heavy_cav", "indian_chariot"] {
        for state in [MState::Routing, MState::Gone] {
            let mut w = wing(unit, Some(true), state, 520.);
            let gap = w.els[RIDER].obb().gap(&w.els[FOOT].obb());
            assert!(gap > w.els[RIDER].engage_r && gap < 600.);
            assert_eq!(select(&mut w), None, "{unit} vs {state:?}");
        }
    }
}

#[test]
fn immediate_threats_the_named_enemy_and_ordinary_attacks_remain_eligible() {
    let mut near = wing("carthaginian_heavy_cav", Some(true), MState::Routing, 45.);
    assert_eq!(select(&mut near), Some(FOOT as u32));
    let mut standing = wing("numidian_cav", Some(true), MState::Steady, 520.);
    assert_eq!(select(&mut standing), Some(QUARRY as u32));
    let mut ordinary = wing("numidian_cav", None, MState::Routing, 520.);
    assert_eq!(select(&mut ordinary), Some(FOOT as u32));
}

#[test]
fn a_replacement_order_only_releases_the_wing_when_distributed() {
    let mut w = wing("numidian_cav", Some(true), MState::Gone, 520.);
    let c = w.els[RIDER].cmd;
    let attack = OrderSpec { kind: OrderKind::Attack, target: Some(Target::Named("foot".into())), ..Default::default() };
    w.set_order(c, attack, false);
    assert_eq!(select(&mut w), None);
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    assert_eq!(select(&mut w), Some(FOOT as u32));
}
