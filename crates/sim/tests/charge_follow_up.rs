//! Breaking the target before contact ends a charge. Starting a pursuit
//! is a separate action, even for the body that caused that rout.
use battlesim::{
    geom::V2,
    world::{Act, MState},
    World,
};
use serde_json::json;

fn charge(mounted: bool, pursuit: &str, pursue: Option<bool>) -> World {
    let mut order = json!({"kind":"attack", "target":[800,400], "immediate":true});
    if let Some(permission) = pursue {
        order["pursue"] = permission.into();
    }
    let attacker = if mounted { "carthaginian_heavy_cav" } else { "greek_hoplite" };
    let spec = json!({
        "name":"Break before contact", "libraries":["ancient"], "era":"ancient",
        "start":"08:00", "duration_h":0.25, "dt":2, "map":{"width":1600,"height":1600,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"att","name":"Attackers","side":"a","doctrine":{"pursuit":pursuit},
             "units":[{"type":attacker,"men":300,"ranks":8,"at":[800,800],"facing":0}],
             "initial":order},
            {"id":"def","name":"Defenders","side":"b",
             "units":[{"type":"greek_hoplite","men":300,"ranks":8,"at":[800,770],"facing":0}]},
            {"id":"line","name":"Reserve","side":"b",
             "units":[{"type":"greek_hoplite","men":300,"ranks":8,"at":[1400,1400],"facing":180}]}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.seed = 3;
    w.execute_orders();
    assert_eq!(w.els[0].mode, battlesim::world::Mode::Attack);
    assert_eq!(w.els[0].pursue_ok, pursue == Some(true));
    // A rear charge against wavering troops at a ten metre edge gap.
    w.els[1].pos.y = w.els[0].pos.y - 0.5 * (w.els[0].depth + w.els[1].depth) - 10.;
    w.els[1].state = MState::Wavering;
    w.els[1].morale = 0.15;
    w.els[1].cohesion = 0.2;
    w.els[0].act = Act::Charging;
    w.els[0].charge = Some(1);
    w.els[0].vel = V2::new(0., -w.reg.unit_types[w.els[0].ut].run);
    w.els[0].discipline = 1.;
    w.els[0].ph.p0 = w.els[0].pos;
    w.els[0].ph.cap = -1.;
    w.rebuild_grid();
    w
}

fn resolve(w: &mut World) {
    w.resolve_charges();
    assert_eq!(w.els[1].state, MState::Routing);
    assert_eq!(w.els[1].routs, 1);
    assert_eq!(w.els[1].broken_by_cav_in.is_some(), w.els[0].kind == battlesim::data::Kind::Cavalry);
}

#[test]
fn a_no_pursuit_order_still_allows_the_charge_to_break_the_enemy() {
    for mounted in [true, false] {
        let mut w = charge(mounted, "limited", Some(false));
        let slot = w.els[0].slot;
        resolve(&mut w);
        assert_ne!(w.els[0].act, Act::Pursuing);
        assert_eq!(w.els[0].charge, None);
        assert_eq!(w.els[0].slot, slot);
        w.perceive();
        w.decide();
        assert_ne!(w.els[0].charge, Some(1), "must not restart as a charge against the same fugitive");
    }
}

#[test]
fn an_omitted_instruction_allows_a_follow_up_and_an_express_order_overrides_never() {
    for mounted in [true, false] {
        for (policy, permission) in [("limited", None), ("free", None), ("never", Some(true))] {
            let mut w = charge(mounted, policy, permission);
            let start = w.els[0].pos;
            resolve(&mut w);
            assert_eq!(w.els[0].act, Act::Pursuing);
            assert_eq!(w.els[0].charge, Some(1));
            assert_eq!(w.els[0].pursue_origin, start);
            assert_eq!(w.els[0].pursue_ok, policy == "limited" || permission == Some(true));
        }
    }
    let mut w = charge(true, "limited", None);
    w.cmds[w.els[0].cmd].doctrine.pursuit = None;
    resolve(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);
}

#[test]
fn troops_may_still_break_ranks_on_the_normal_disobedience_roll() {
    let mut w = charge(true, "limited", Some(false));
    // A successful charge and a low temptation draw on the next decision.
    w.seed = 276;
    w.els[0].discipline = 0.;
    resolve(&mut w);
    assert_eq!(w.els[0].charge, None);
    w.perceive();
    w.decide();
    assert_eq!(w.els[0].act, Act::Pursuing);
    assert!(!w.els[0].pursue_ok);
    assert!(w.events.iter().any(|ev| ev.kind == "pursuit" && ev.el == 0));
}

#[test]
fn refusal_is_distinct_from_omission_and_spent_troops_cannot_reset_the_limit() {
    for (policy, permission) in [("free", Some(false)), ("never", None)] {
        let mut w = charge(true, policy, permission);
        resolve(&mut w);
        assert_eq!(w.els[0].charge, None);
    }
    let mut w = charge(true, "limited", Some(false));
    w.tun.no_pursue_k = 0.;
    resolve(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);

    let mut w = charge(true, "limited", Some(true));
    w.els[0].pursue_spent = true;
    let origin = w.els[0].pursue_origin;
    resolve(&mut w);
    assert_eq!(w.els[0].charge, None);
    assert_eq!(w.els[0].pursue_origin, origin);
    assert!(w.els[0].pursue_spent);
}

#[test]
fn a_charge_victory_does_not_authorize_a_stride_into_a_fresh_line() {
    for (gap, follows) in [(55., false), (62., false), (85., true)] {
        let mut w = charge(true, "limited", Some(true));
        w.els[2].pos = w.els[0].pos - V2::new(0., gap + 0.5 * (w.els[0].depth + w.els[2].depth));
        w.els[2].morale = 0.85;
        w.els[2].cohesion = 0.9;
        w.rebuild_grid();
        resolve(&mut w);
        assert_eq!(w.els[0].act == Act::Pursuing, follows, "gap {gap}");
        assert_eq!(w.els[0].charge == Some(1), follows, "gap {gap}");
    }
}

#[test]
fn a_rout_inside_the_defenders_camp_does_not_start_a_pursuit() {
    let mut w = charge(true, "limited", Some(true));
    w.sides[1].refuge = Some((w.els[1].pos, 50., false));
    resolve(&mut w);
    assert_eq!(w.els[0].charge, None);
    w.perceive();
    w.decide();
    assert_eq!(w.els[0].charge, None);
}

#[test]
fn a_no_pursuit_order_keeps_a_standing_foe_and_hand_contact_eligible() {
    for (state, gap) in [(MState::Steady, 10.), (MState::Routing, 1.)] {
        let mut w = charge(true, "limited", Some(false));
        w.els[0].charge = None;
        w.els[0].act = Act::Moving;
        w.els[1].state = state;
        w.els[1].pos.y += 10. - gap;
        w.rebuild_grid();
        w.perceive();
        w.decide();
        if state.fleeing() {
            assert!(w.els[0].contacts.iter().any(|c| c.0 == 1));
            assert_eq!(w.els[0].act, Act::Melee);
        } else {
            assert_eq!(w.els[0].eng_tgt, Some(1));
            assert_eq!(w.els[0].act, Act::Charging);
        }
        assert_ne!(w.els[0].act, Act::Pursuing);
    }
}
