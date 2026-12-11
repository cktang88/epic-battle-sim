//! Cowpens, seed 3 at 08:00. One of Howard's steady companies followed the
//! dragoons off the field. It was absent from the map but still with the army.

use battlesim::scenario::Condition;
use battlesim::world::MState;
use battlesim::World;

fn pair() -> (World, usize, usize, usize) {
    let mut w = World::from_json(r#"{
        "name":"Pursuit and strength","libraries":["napoleonic"],"era":"napoleonic",
        "start":"10:00","duration_h":0.25,"dt":2,"map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"pair","name":"Pair","side":"a","units":[
                {"type":"continental","name":"Company","count":2,"men":100,"formation":"awi_line","facing":0,"line":[[650,800],[850,800]]}
            ]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"continental","name":"Foe","count":1,"men":100,"formation":"awi_line","facing":180,"at":[800,100]}
            ]}
        ]}"#).unwrap();
    let c = w.cmd_ix["pair"];
    let (a, b) = (w.cmds[c].elements[0], w.cmds[c].elements[1]);
    w.els[a].quality = 1.0;
    w.els[b].quality = 1.0;
    w.els[a].state = MState::Broken;
    (w, c, a, b)
}

fn shares(w: &World, c: usize) -> [f32; 3] {
    [w.cmd_routing_frac(c), w.cmd_fled_frac(c), w.cmd_beaten_frac(c)]
}

#[test]
fn off_field_pursuit_preserves_command_strength_and_losses() {
    let (mut w, c, _, p) = pair();
    w.els[p].men = 75.0;
    w.els[p].wounded = 25.0;
    let before = shares(&w, c);
    assert_eq!(before, [0.625, 0.5, 0.5]);
    w.els[p].present = false;
    w.els[p].off_until = 60.0;
    for t in [30.0, 60.0, 90.0] {
        w.t = t;
        assert!(!w.els[p].fighting());
        assert_eq!(shares(&w, c), before, "at t={t}");
    }
    w.els[p].present = true;
    w.els[p].off_until = 0.0;
    assert_eq!(shares(&w, c), before);
}

#[test]
fn pursuit_does_not_latch_a_rout_or_inflate_on_field_strength() {
    let (mut w, c, _, p) = pair();
    w.els[p].present = false;
    w.els[p].off_until = 60.0;
    let routed = Condition::Routed { command: "pair".into(), frac: 0.75 };
    for k in [0.0, 1.0, 2.0, 3.0] {
        w.tun.routed_k = k;
        w.run_script();
        assert!(!w.eval_cond(&routed), "routed_k={k}");
    }
    assert_eq!(w.cmds[c].beaten_peak, 0.5);
    w.step(); // the first history sample precedes the first movement
    assert_eq!(w.hist.cmd_routing[c][0], 0.5);
    assert_eq!(w.hist.cmd_on_field[c][0], 0.5);
}

#[test]
fn unarrived_fled_and_ordered_off_have_distinct_counts() {
    let (mut w, c, a, b) = pair();
    w.els[b].present = false;
    assert_eq!(shares(&w, c), [1.0; 3]); // a reinforcement has yet to join
    w.els[a].present = false;
    assert_eq!(shares(&w, c), [0.0; 3]);
    w.els[a].present = true;
    w.els[a].state = MState::Steady;
    w.els[b].state = MState::Gone;
    w.els[b].left = true;
    assert_eq!(shares(&w, c), [0.5, 0.0, 0.0]); // marched off under orders
    w.els[b].left = false;
    w.els[b].routed_once = true;
    w.els[b].dispersed = 100.0;
    w.els[b].men = 0.0;
    assert_eq!(shares(&w, c), [0.5; 3]); // fled off the field
}

#[test]
fn army_still_counts_a_pursuer_waiting_to_reenter() {
    for (k, until, expected) in [(1.0, 90.0, 0.5), (1.0, 30.0, 0.5), (1.0, 0.0, 1.0), (0.0, 90.0, 1.0)] {
        let (mut w, _, _, p) = pair();
        w.tun.army_count_k = k;
        w.els[p].present = false;
        w.els[p].off_until = until;
        w.t = 60.0;
        w.tick = (w.t / w.dt) as u64;
        w.army_phase();
        assert_eq!(w.sides[0].bad_frac, expected, "army_count_k={k} off_until={until}");
    }
}

#[test]
fn a_blocked_return_keeps_the_pursuer_off_the_map_and_in_the_count() {
    let (mut w, c, a, b) = pair();
    w.els[a].state = MState::Steady;
    w.els[a].wounded = 50.0;
    w.els[a].men = 50.0;
    w.els[b].present = false;
    w.els[b].off_until = 60.0;
    w.els[b].pos = w.els[a].pos;
    w.t = 60.0;
    w.rebuild_grid();
    w.movement_phase();
    assert!(!w.els[b].present && w.els[b].off_until > 0.0);
    assert_eq!(w.cmd_routing_frac(c), 0.25);
}
