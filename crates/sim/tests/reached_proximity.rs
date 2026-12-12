//! At Cowpens the pursuers must come within 30 yards of Howard's re-formed line.
use battlesim::{
    geom::V2,
    scenario::{Condition, OrderKind, OrderSpec, Target},
    World,
};

fn withdrawal() -> World {
    let mut w = World::from_json(r#"{
        "name":"Howard's line", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"07:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":0},{"id":"b","name":"B","retreat_bearing":180}],
        "oob":[
            {"id":"howard","name":"Howard","side":"a","units":[
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[650,840]},
                {"type":"continental","men":100,"formation":"awi_line","facing":180,"at":[950,840]}],
             "initial":{"kind":"withdraw","target":[800,740],"facing":180,"immediate":true}},
            {"id":"foe","name":"Pursuers","side":"b","units":[
                {"type":"continental","men":100,"formation":"awi_line","facing":0,"at":[950,860]}]}
        ],
        "script":[{
            "when":{"all":[
                {"reached":{"command":"howard","frac":0.5}},
                {"enemy_near":{"command":"howard","dist":70,"gap":27,"reached_only":true}}
            ]},
            "to":"howard","order":{"kind":"attack","target":"foe","immediate":true}
        }]
    }"#).unwrap();
    w.execute_orders();
    w
}

#[test]
fn a_detached_company_cannot_trigger_the_reformed_lines_countercharge() {
    let mut w = withdrawal();
    w.els[0].pos = w.els[0].slot;
    assert_eq!(w.cmd_reached_frac(w.cmd_ix["howard"]), 0.5);
    let ordinary: Condition = serde_json::from_str(
        r#"{"enemy_near":{"command":"howard","dist":70,"gap":27}}"#,
    ).unwrap();
    assert!(w.eval_cond(&ordinary));
    w.run_script();
    assert!(!w.script[0].fired);

    // Even at the slot the company must have completed its route.
    w.els[1].pos = w.els[1].slot;
    w.els[2].pos = w.els[1].pos + V2::new(0.0, 20.0);
    w.els[1].via.push_back(V2::new(950.0, 780.0));
    assert_eq!(w.cmd_reached_frac(w.cmd_ix["howard"]), 0.5);
    w.run_script();
    assert!(!w.script[0].fired);

    w.els[1].via.clear();
    assert_eq!(w.cmd_reached_frac(w.cmd_ix["howard"]), 1.0);
    w.run_script();
    assert!(w.script[0].fired);
}

#[test]
fn disabling_reached_restores_the_withdrawing_trigger() {
    let mut w = withdrawal();
    w.tun.reached_k = 0.0;
    assert_eq!(w.cmd_reached_frac(w.cmd_ix["howard"]), 0.0);
    w.run_script();
    assert!(w.script[0].fired);
}

#[test]
fn centroid_distance_tracks_only_the_companies_that_have_reformed() {
    let mut w = withdrawal();
    w.tun.near_gap = 0.0;
    let near: Condition = serde_json::from_str(
        r#"{"enemy_near":{"command":"howard","dist":70,"gap":27,"reached_only":true}}"#,
    ).unwrap();
    w.els[0].pos = w.els[0].slot;
    let offset = V2::new(0.0, 50.0); // Within dist, beyond gap.
    w.els[2].pos = w.cmd_centroid(w.cmd_ix["howard"]).unwrap() + offset;
    assert!(!w.eval_cond(&near));
    w.tun.reached_k = 0.0;
    assert!(w.eval_cond(&near));

    w.tun.reached_k = 1.0;
    w.els[2].pos = w.els[0].pos + offset;
    assert!(w.eval_cond(&near));
    // The second company rejoins 300 m away, shifting the centre by 150 m.
    w.els[1].pos = w.els[1].slot;
    assert!(!w.eval_cond(&near));
}

#[test]
fn proximity_requires_the_current_distributed_move_or_withdraw_order() {
    let mut w = withdrawal();
    let c = w.cmd_ix["howard"];
    let near: Condition = serde_json::from_str(
        r#"{"enemy_near":{"command":"howard","dist":70,"gap":27,"reached_only":true}}"#,
    ).unwrap();
    for e in &mut w.els[..2] {
        e.pos = e.slot;
    }
    w.els[2].pos = w.els[1].pos + V2::new(0.0, 20.0);
    assert!(w.eval_cond(&near));

    // Same destination and tick. Until distribution the slots belong to the old order.
    w.set_order(c, OrderSpec {
        kind: OrderKind::Move,
        target: Some(Target::Pos([800.0, 740.0])),
        facing: Some(180.0),
        ..Default::default()
    }, true);
    assert!(!w.eval_cond(&near));
    w.execute_orders();
    assert!(w.eval_cond(&near));

    w.set_order(c, OrderSpec { kind: OrderKind::Hold, ..Default::default() }, true);
    w.execute_orders();
    assert!(!w.eval_cond(&near));
}
