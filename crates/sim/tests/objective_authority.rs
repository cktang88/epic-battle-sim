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
    w.els[1].state = MState::Gone;
    w.t = 1200.0;
    w.tick = (w.t / w.dt) as u64;
    w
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
