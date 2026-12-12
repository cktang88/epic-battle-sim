//! Gaugamela seed 1. A Hold reached a one-body command during its rout.
//! The rider's absolute position became a 4 km offset from the ordered point.
use battlesim::{
    geom::V2,
    scenario::{DeployKind, OrderKind, OrderSpec, Target},
    world::{MState, Mode},
    World,
};

fn routed(keep: f32) -> World {
    let mut w = World::from_json(r#"{
        "name":"Keep during flight","libraries":["ancient"],"era":"ancient",
        "start":"06:30","duration_h":1,"dt":2,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"single","name":"Guard","side":"a","units":[
                {"type":"greek_cav","men":400,"facing":0,"at":[700,1200]}]},
            {"id":"pair","name":"Wing","side":"a","units":[
                {"type":"greek_cav","men":300,"facing":0,"at":[300,400]},
                {"type":"greek_cav","men":300,"facing":0,"at":[700,400]}]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"greek_cav","men":300,"facing":180,"at":[1600,100]}]}
        ]}"#).unwrap();
    w.tun.keep_arr_k = keep;
    w.t = 60.0;
    for id in ["single", "pair"] {
        let c = w.cmd_ix[id];
        for &i in &w.cmds[c].elements {
            let e = &mut w.els[i];
            e.state = MState::Routing;
            e.rout_t = 30.0;
            e.routs = 1;
        }
        assert!(w.cmds[c].entry.is_none() && w.cmd_centroid(c).is_none());
    }
    w
}

fn issue(w: &mut World, id: &str, kind: OrderKind, target: Option<[f32; 2]>, facing: f32) {
    w.set_order(w.cmd_ix[id], OrderSpec {
        kind, target: target.map(Target::Pos), facing: Some(facing),
        deploy: Some(DeployKind::Keep), ..Default::default()
    }, true);
    w.execute_orders();
}

fn check_rejoin(w: &mut World, i: usize, station: V2) {
    let e = &mut w.els[i];
    assert_eq!(e.state, MState::Routing);
    assert!(e.slot.dist(station) < 0.1, "expected {station:?}, got {:?}", e.slot);
    // Rallying resets the live goal. On recovery the standing order uses the saved slot.
    e.mode = Mode::Rally;
    e.goal = e.pos;
    e.state = MState::Shaken;
    w.t += 180.0;
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Hold);
    assert!(w.els[i].goal.dist(station) < 0.1);
}

#[test]
fn lone_riders_rejoin_the_ordered_point_after_rally() {
    for keep in [0.0, 1.0] {
        let mut w = routed(keep);
        let i = w.cmds[w.cmd_ix["single"]].elements[0];
        issue(&mut w, "single", OrderKind::Hold, Some([800.0, 1000.0]), 0.0);
        assert!(w.cmd_centroid(w.cmd_ix["single"]).is_none());
        check_rejoin(&mut w, i, V2::new(800.0, 1000.0));
    }
}

#[test]
fn a_routed_pair_turns_about_its_strength_weighted_centre() {
    for keep in [0.0, 1.0] {
        let mut w = routed(keep);
        let pair = w.cmds[w.cmd_ix["pair"]].elements.clone();
        w.els[pair[0]].men = 100.0;
        // 100 at x=300 and 300 at x=700 give x=600. A quarter-turn
        // carries the -300 m and +100 m offsets onto the y axis.
        issue(&mut w, "pair", OrderKind::Hold, Some([1000.0, 1000.0]), 90.0);
        check_rejoin(&mut w, pair[0], V2::new(1000.0, 700.0));
        check_rejoin(&mut w, pair[1], V2::new(1000.0, 1100.0));
    }
}

#[test]
fn default_keep_excludes_an_absent_group_from_the_layout() {
    let mut w = routed(0.0);
    let c = w.cmd_ix["pair"];
    let (here, away) = (w.cmds[c].elements[0], w.cmds[c].elements[1]);
    w.els[away].present = false;
    let old_slot = w.els[away].slot;
    w.set_order(c, OrderSpec {
        kind: OrderKind::Hold, target: Some(Target::Pos([1000.0, 1000.0])),
        facing: Some(90.0), ..Default::default()
    }, true);
    w.execute_orders();
    assert_eq!(w.els[away].slot, old_slot);
    check_rejoin(&mut w, here, V2::new(1000.0, 1000.0));
}

#[test]
fn a_turn_in_place_keeps_the_station_when_hold_has_no_target() {
    let mut w = routed(0.0);
    let i = w.cmds[w.cmd_ix["single"]].elements[0];
    let pos = w.els[i].pos;
    issue(&mut w, "single", OrderKind::Hold, None, 90.0);
    assert!(w.els[i].slot.dist(pos) < 0.1);
}

#[test]
fn a_formed_remnant_still_defines_the_origin() {
    let mut w = routed(1.0);
    let i = w.cmds[w.cmd_ix["pair"]].elements[0];
    w.els[i].state = MState::Steady;
    issue(&mut w, "pair", OrderKind::Hold, Some([1000.0, 1000.0]), 90.0);
    assert!(w.els[i].slot.dist(V2::new(1000.0, 1000.0)) < 0.1);
}

#[test]
fn an_ordered_retreat_beyond_the_map_keeps_its_destination() {
    let mut w = routed(0.0);
    let i = w.cmds[w.cmd_ix["single"]].elements[0];
    w.sides[w.els[i].side as usize].broken = true;
    issue(&mut w, "single", OrderKind::Withdraw, Some([700.0, 3000.0]), 0.0);
    assert_eq!(w.els[i].mode, Mode::Withdraw);
    assert!(w.els[i].goal.dist(V2::new(700.0, 3000.0)) < 0.1);
}

#[test]
fn a_routed_wing_holds_each_subordinate_at_its_own_station() {
    // Waterloo, Byng. The order was issued one level above the routed
    // recipients. A missing parent position sent all three to (0, 0).
    let mut w = World::from_json(r#"{
        "name":"Routed wing","libraries":["ancient"],"era":"ancient",
        "start":"06:30","duration_h":1,"dt":2,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"wing","name":"Wing","side":"a","children":[
                {"id":"left","name":"Left","units":[
                    {"type":"greek_cav","men":400,"facing":0,"at":[700,1200]}]},
                {"id":"right","name":"Right","units":[
                    {"type":"greek_cav","men":300,"facing":0,"at":[1100,1200]}]}]},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"greek_cav","men":300,"facing":180,"at":[1600,100]}]}
        ]}"#).unwrap();
    let wing = w.cmd_ix["wing"];
    let kids = w.cmds[wing].all_elements.clone();
    assert_eq!(kids.len(), 2);
    for &i in &kids {
        w.els[i].state = MState::Routing;
        w.els[i].rout_t = 30.0;
        w.els[i].routs = 1;
    }
    assert!(w.cmd_centroid(wing).is_none());
    w.t = 60.0;
    issue(&mut w, "wing", OrderKind::Hold, None, 0.0);
    w.t += 300.0;
    w.execute_orders();
    for i in kids {
        let station = w.els[i].pos;
        assert!(w.cmds[w.els[i].cmd].order.as_ref().unwrap().distributed);
        check_rejoin(&mut w, i, station);
    }
}
