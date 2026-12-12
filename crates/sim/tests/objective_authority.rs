//! A superior who ordered an attack can send the guard on when its target breaks,
//! even while holding (obj_taken_k 2). A self-addressed attack has no such evidence
//! of authority. See docs/research/audit/objective_authority_report.md.
use battlesim::{
    scenario::{OrderKind, Target},
    world::{Act, MState},
    World,
};
use serde_json::json;

fn guard_scenario(sender: &str, immediate: bool, posture: Option<&str>) -> serde_json::Value {
    let mut s = json!({
        "name":"guard on an objective", "libraries":["ancient"], "era":"ancient",
        "start":"08:00", "duration_h":1, "dt":2, "map":{"width":4000,"height":4000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","leader":{"name":"General","skill":0.6,"initiative":0.0},
             "children":[{"id":"guard","name":"Guard","leader":{"name":"Captain","skill":0.6,"initiative":0.0},
               "units":[{"type":"roman_legionary","men":300,"name":"Guard","at":[1500,900],"facing":0,"ranks":12}],
               "initial":{"kind":"hold","immediate":true}}]},
            {"id":"outpost","name":"Outpost","side":"b","units":[
              {"type":"balearic_slinger","men":300,"name":"Outpost","at":[1500,600],"facing":180}]},
            {"id":"horse","name":"Horse","side":"b","units":[
              {"type":"greek_cav","men":300,"name":"Horse","at":[2100,600],"facing":180}]}
        ],
        "script":[{"at":"08:10","from":sender,"to":"guard",
          "order":{"kind":"attack","target":"outpost","pursue":false,"immediate":immediate}}],
        "checkpoints":[]
    });
    if let Some(kind) = posture {
        s["oob"][0]["initial"] = json!({"kind":kind,"target":"horse","immediate":true});
    }
    s
}

#[test]
fn only_an_omitted_sender_can_default_to_the_parent() {
    for immediate in [true, false] {
        let mut s = guard_scenario("missing", immediate, None);
        let err = World::from_json(&s.to_string()).err().expect("accepted an unknown sender");
        assert!(err.contains("unknown sender 'missing'") && err.contains("'guard'"), "{err}");
        s["script"][0].as_object_mut().unwrap().remove("from");
        World::from_json(&s.to_string()).expect("the sender may be omitted");
    }
}

fn on_objective(sender: &str, immediate: bool, posture: Option<&str>) -> World {
    let s = guard_scenario(sender, immediate, posture);
    completed_attack(&s, immediate)
}

fn completed_attack(s: &serde_json::Value, immediate: bool) -> World {
    let mut w = World::from_json(&s.to_string()).unwrap();
    w.tun.obj_taken_k = 2.0;
    let c = w.cmd_ix["guard"];
    w.execute_orders();
    w.t = 600.0;
    w.run_script();
    if !immediate {
        let mail = &w.cmds[c].inbox[0];
        assert!(!mail.lost && mail.objective_origin.is_none());
        w.t = mail.eta;
        w.process_inboxes();
    }
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    let attack = &w.cmds[c].order.as_ref().unwrap().spec;
    assert!(matches!(&attack.target, Some(Target::Named(n)) if n == "outpost"));

    // Set up the command decision directly, without movement or combat.
    w.els[0].pos = w.els[0].slot;
    w.els[0].act = Act::Idle;
    let outpost = w.cmds[w.cmd_ix["outpost"]].elements[0];
    w.els[outpost].state = MState::Gone;
    w.t = 1200.0;
    w.tick = (w.t / w.dt) as u64;
    w
}

#[test]
fn an_idle_remainder_cannot_finish_an_ordered_mounted_pursuit() {
    for off_field in [false, true] {
        for (ordered, matched, back, expect_follow_up) in [
            (true, true, false, false),
            (true, true, true, true),
            (true, false, false, true),
            (false, true, false, true),
        ] {
            let mut s = guard_scenario("wing", true, None);
            s["oob"][0]["children"][0]["units"][0]["type"] = json!("greek_cav");
            s["oob"][0]["children"][0]["units"][0]["count"] = json!(3);
            s["script"][0]["order"]["pursue"] = json!(ordered);
            let mut w = completed_attack(&s, true);
            let c = w.cmd_ix["guard"];
            assert_eq!(w.cmds[c].elements.len(), 3);
            w.cmds[c].pursued = matched;
            for &i in &w.cmds[c].elements[1..] {
                let b = &mut w.els[i];
                if back {
                    b.pos = b.slot;
                    b.act = Act::Idle;
                } else if off_field {
                    b.present = false;
                    b.off_until = w.t + 60.0;
                } else {
                    b.act = Act::Pursuing;
                }
            }
            w.leader_ai();
            assert_eq!(w.cmds[c].inbox.iter().any(|mail| mail.objective_origin.is_some()), expect_follow_up,
                "off_field={off_field}, ordered={ordered}, matched={matched}, back={back}");
        }
    }
}

#[test]
fn a_chase_starting_between_recall_polls_still_counts() {
    let mut s = guard_scenario("wing", true, None);
    s["oob"][0]["children"][0]["units"][0]["type"] = json!("greek_cav");
    s["oob"][0]["children"][0]["units"][0]["count"] = json!(2);
    s["script"][0]["order"]["pursue"] = json!(true);
    let mut w = completed_attack(&s, true);
    let c = w.cmd_ix["guard"];
    let j = w.cmds[w.cmd_ix["outpost"]].elements[0];
    w.els[j].state = MState::Routing;
    w.els[1].act = Act::Pursuing;
    w.els[1].charge = Some(j as u32);
    assert!(!w.cmds[c].pursued);
    w.leader_ai();
    assert!(w.cmds[c].inbox.is_empty());
}

#[test]
fn a_replaced_order_cannot_signal_an_obsolete_countermove() {
    let mut w = on_objective("wing", true, None);
    let c = w.cmd_ix["guard"];
    let cue = |kind: &str| serde_json::from_value(json!({
        "on_order":{"command":"guard","kind":kind}
    })).unwrap();
    assert!(w.eval_cond(&cue("attack")));
    w.set_order(c, battlesim::scenario::OrderSpec { kind: OrderKind::Hold, ..Default::default() }, false);
    assert!(!w.eval_cond(&cue("attack")));
    assert!(!w.eval_cond(&cue("hold")));
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    assert!(w.eval_cond(&cue("hold")));
    let mut s = guard_scenario("wing", true, None);
    s["script"][0]["when"] = json!({"all":[{"on_order":{"command":"missing","kind":"hold"}}]});
    assert!(World::from_json(&s.to_string()).err().unwrap().contains("on_order"));
}

#[test]
fn ordering_superior_can_send_the_guard_on_from_a_completed_attack() {
    for immediate in [true, false] {
        for posture in [None, Some("hold"), Some("attack")] {
            let mut w = on_objective("wing", immediate, posture);
            w.leader_ai();
            let c = w.cmd_ix["guard"];
            let mail = w.cmds[c].inbox.first().expect("missing follow-up");
            assert!(!mail.lost && mail.objective_origin.is_some());
            assert_eq!(mail.order.kind, OrderKind::Attack);
            assert!(matches!(&mail.order.target, Some(Target::Named(n)) if n == "horse"));
        }
    }
}

#[test]
fn a_live_objective_or_an_enemy_in_reach_prevents_reassignment() {
    for sender in ["guard", "wing"] {
        for immediate in [true, false] {
            for still_standing in [true, false] {
                let mut w = on_objective(sender, immediate, None);
                if still_standing {
                    w.els[1].state = MState::Steady;
                } else {
                    w.els[0].nearest_enemy = Some((2, 10.0));
                }
                let c = w.cmd_ix["guard"];
                let original = w.cmds[c].order.as_ref().unwrap().origin;
                w.leader_ai();
                assert!(w.cmds[c].inbox.is_empty());
                let order = w.cmds[c].order.as_ref().unwrap();
                assert_eq!(order.origin, original);
                assert_eq!(order.spec.kind, OrderKind::Attack);
                assert!(matches!(&order.spec.target, Some(Target::Named(n)) if n == "outpost"));
            }
        }
    }
}
