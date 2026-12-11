//! A volley-and-retire order moves a line to another station. At Cowpens the rifle
//! companies fell back on Pickens' line (NPS, Unit 6, conduct/cowpens.md §§3.2, 4.2).
//! An order for the line used to stack the companies on one point.

use battlesim::geom::V2;
use battlesim::scenario::{OrderKind, OrderSpec};
use battlesim::world::Mode;
use battlesim::World;

fn screen() -> World {
    World::from_json(r#"{
        "name":"Retirement slots", "libraries":["napoleonic"], "era":"napoleonic",
        "start":"10:00", "duration_h":0.25, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"screen","name":"Screen","side":"a","children":[
                {"id":"pair","name":"Pair","units":[
                    {"type":"rifleman","name":"Company","count":2,"men":20,"formation":"skirmish","facing":0,"line":[[650,800],[850,800]]}
                ]},
                {"id":"single","name":"Single","units":[
                    {"type":"rifleman","name":"Third","count":1,"men":20,"formation":"skirmish","facing":0,"at":[900,800]}
                ]}
            ]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"rifleman","name":"Foe","count":1,"men":20,"formation":"skirmish","facing":180,"at":[800,100]}
            ]}
        ]}"#).unwrap()
}

fn issue(w: &mut World, cmd: &str) {
    let order = OrderSpec {
        kind: OrderKind::Hold, volleys_then_retire: Some(1), retire_to: Some([750.0, 950.0]),
        ..Default::default()
    };
    w.set_order(w.cmd_ix[cmd], order, true);
    w.execute_orders();
}

#[test]
fn volley_order_preserves_the_screen_at_its_new_station() {
    let mut w = screen();
    issue(&mut w, "pair");
    let ix = w.cmds[w.cmd_ix["pair"]].elements.clone();
    assert_eq!(ix.len(), 2);
    let goals = [V2::new(700.0, 950.0), V2::new(800.0, 950.0)];
    for &i in &ix {
        w.els[i].volleys = 1;
    }
    w.step();
    for (&i, goal) in ix.iter().zip(goals) {
        assert_eq!(w.els[i].mode, Mode::Withdraw);
        assert_eq!(w.els[i].goal, goal);
    }
    for _ in 0..120 {
        w.step();
    }
    for (&i, goal) in ix.iter().zip(goals) {
        assert!(w.els[i].pos.dist(goal) < 3.0, "arrival at {:?}", w.els[i].pos);
    }
    assert!(w.els[ix[0]].obb().gap(&w.els[ix[1]].obb()) > 0.0);
}

#[test]
fn a_single_company_keeps_the_named_point() {
    let mut w = screen();
    issue(&mut w, "single");
    let i = w.cmds[w.cmd_ix["single"]].elements[0];
    assert_eq!(w.els[i].retire_to, Some(V2::new(750.0, 950.0)));
}

#[test]
fn the_parent_and_each_subcommand_translate_their_own_slots_once() {
    let mut w = screen();
    issue(&mut w, "screen");
    for child in ["pair", "single"] {
        let c = w.cmd_ix[child];
        w.t = w.t.max(w.cmds[c].order.as_ref().unwrap().ready_t);
    }
    w.execute_orders();
    // Centre shifts from (800,800) to (750,950). The two companies have
    // offsets within the pair as well as the pair's offset within the screen.
    for i in w.cmds[w.cmd_ix["screen"]].all_elements.clone() {
        let dest = w.els[i].pos + V2::new(-50.0, 150.0);
        let assigned = w.els[i].retire_to.unwrap();
        assert!(assigned.dist(dest) < 1e-3, "{assigned:?} instead of {dest:?}");
        w.els[i].pos.x += 20.0;
        w.rejoin_order(i);
        assert_eq!(w.els[i].retire_to, Some(assigned));
    }
}
