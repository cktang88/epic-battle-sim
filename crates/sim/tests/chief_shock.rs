//! A chief commanding one wing and a subordinate commanding the root.
use battlesim::{combat::Cause, World};
use serde_json::{json, Value};

fn strike(command: &str, lethal: bool) -> (f32, f32) {
    let mut sc: Value = serde_json::from_str(include_str!("../../../scenarios/tests/break_news_far_wing.json")).unwrap();
    sc["sides"][1]["chief"] = json!("sfar");
    sc["oob"][1]["children"][0]["leader"] = Value::Null;
    let mut w = World::from_json(&sc.to_string()).unwrap();
    w.rebuild_grid();
    w.tun.chief_k = 1.0;
    w.tun.chief_rumour_k = 1.0;
    w.tun.chief_shield_k = 0.0;
    w.tun.leader_risk_k = 1.0;
    w.tun.leader_kill_k = 1.0;
    // Isolate the size of the shock before distance and delivery delays.
    w.tun.army_news = 0.0;
    w.tun.leader_news_k = 0.0;
    w.kill_over = if lethal { 1.0 } else { 0.0 };

    let c = w.cmd_ix[command];
    let body = w.cmds[c].all_elements[0];
    w.lead_mut(c).unwrap().pos = w.els[body].pos;
    w.seed = (0..100)
        .find(|&seed| {
            w.seed = seed;
            w.rng(0x1EAD0 ^ c as u64, body as u64).f32() < 0.5
        })
        .unwrap();
    let before = w.els[body].morale;
    w.casualties(body, w.els[body].men * 0.5, Cause::Fire, 0.0);
    let leader = w.lead(c).unwrap();
    if lethal {
        assert!(!leader.alive);
    } else {
        assert!(leader.alive && leader.wounded && w.sides[1].chief_rumour);
    }
    let e = &w.els[body];
    ((before - e.morale) / (1.3 - 0.6 * e.quality), w.sides[1].demoralization)
}

#[test]
fn loss_of_a_chief_on_a_wing_matches_the_rumour_of_his_death() {
    let (heard, heard_army) = strike("sfar", false);
    let (seen, seen_army) = strike("sfar", true);
    assert!((heard - 0.30).abs() < 1e-6 && (heard_army - 0.45).abs() < 1e-6);
    assert!((seen - heard).abs() < 1e-6 && (seen_army - heard_army).abs() < 1e-6);
}

#[test]
fn loss_of_a_root_commander_who_is_not_chief_has_subordinate_shock() {
    let (local, army) = strike("sarmy", true);
    assert!((local - 0.15).abs() < 1e-6);
    assert_eq!(army, 0.0);
}
