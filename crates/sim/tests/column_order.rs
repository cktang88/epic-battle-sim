//! Thermopylae seed 1, spacing trial. The block assigned the last slot
//! halted across the route before several others could reach theirs.
use battlesim::{geom::V2, world::Mode, World};

fn dogleg(lattice: f32, spacing: f32) -> World {
    let mut w = World::from_json(r#"{
        "name":"Column round a bend", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":0.5, "dt":2, "map":{"width":2000,"height":2000,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":270},{"id":"b","name":"B","retreat_bearing":90}],
        "oob":[
            {"id":"column","name":"Column","side":"a","units":[
                {"name":"Tail","type":"greek_hoplite","men":160,"ranks":8,"facing":90,"at":[340,600]},
                {"name":"Head","type":"greek_hoplite","men":160,"ranks":8,"facing":90,"at":[615,600]},
                {"name":"Middle","type":"greek_hoplite","men":160,"ranks":8,"facing":90,"at":[440,600]}],
             "initial":{"kind":"move","target":[300,400],"deploy":"column","gap":10,"pace":"quick",
                        "via":[[500,600],[700,600],[700,400]],"immediate":true}},
            {"id":"foe","name":"Foe","side":"b","units":[
                {"type":"greek_hoplite","men":160,"facing":270,"at":[1700,1700]}]}
        ]
    }"#).unwrap();
    w.tun.route_march_k = 1.0;
    w.tun.lattice_k = lattice;
    w.tun.march_spacing_k = spacing;
    w.inv = Some(Default::default());
    w.step();
    w
}

#[test]
fn remaining_route_orders_the_column_even_when_the_road_doubles_back() {
    let w = dogleg(3.0, 0.0);
    let (tail, head, middle) = (&w.els[0], &w.els[1], &w.els[2]);
    let destination = V2::new(300.0, 400.0);
    // The tail is closest to the destination in a straight line. Both it
    // and the middle must still go east through the first waypoint.
    let entry = V2::new(500.0, 600.0);
    assert!(tail.pos.dist(destination) < middle.pos.dist(destination));
    assert!(tail.pos.dist(entry) > middle.pos.dist(entry));
    assert_eq!(tail.via.front(), Some(&entry));
    assert_eq!(middle.via.front(), Some(&entry));
    // The head already stands on the first leg and joins at the next turn.
    assert_eq!(head.via.front(), Some(&V2::new(700.0, 600.0)));
    assert_eq!(head.slot, destination);
    assert_eq!(middle.slot, destination + V2::new(head.depth + 10.0, 0.0));
    assert_eq!(tail.slot, middle.slot + V2::new(middle.depth + 10.0, 0.0));
}

fn check_arrivals(mut w: World) {
    let c = w.cmd_ix["column"];
    let mut arrivals = Vec::new();
    while !w.ended {
        for i in 0..3 {
            for j in 0..i {
                assert!(w.lattice_gap(i, j, V2::ZERO) >= -0.02, "overlap at {} s", w.t);
            }
            if w.els[i].mode == Mode::Hold && !arrivals.contains(&i) {
                arrivals.push(i);
            }
        }
        if arrivals.len() == 3 {
            break;
        }
        w.step();
    }
    assert_eq!(arrivals, [1, 2, 0]);
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
    assert_eq!(w.cmd_reached_frac(c), 1.0);
    for e in &w.els[..3] {
        assert!(e.via.is_empty() && e.pos.dist(e.slot) < 3.0, "{} stopped at {:?}", e.name, e.pos);
    }
}

#[test]
fn all_three_blocks_reach_their_slots_without_passing_through_each_other() {
    check_arrivals(dogleg(3.0, 0.0));
    check_arrivals(dogleg(4.0, 2.0));
}

#[test]
fn tracking_a_moving_target_does_not_rank_by_a_consumed_waypoint() {
    use battlesim::scenario::{DeployKind, OrderKind, OrderSpec, Target};
    let mut w = dogleg(3.0, 0.0);
    let c = w.cmd_ix["column"];
    w.els[3].pos = V2::new(800.0, 600.0);
    let order = OrderSpec {
        kind: OrderKind::Shadow,
        deploy: Some(DeployKind::Column),
        target: Some(Target::Named("foe".into())),
        distance: Some(40.0),
        via: vec![[500., 600.]],
        ..Default::default()
    };
    w.set_order(c, order, true);
    w.execute_orders();
    // All three bodies have now passed x=500. The leading body is
    // farthest from the old waypoint and nearest the new destination.
    for (e, x) in w.els[..3].iter_mut().zip([620., 760., 680.]) {
        e.pos = V2::new(x, 600.);
        e.via.clear();
        e.ordered_via = 0;
    }
    w.els[3].pos.x = 900.;
    w.t += 100.;
    w.execute_orders();
    assert_eq!(w.els[1].slot, V2::new(860., 600.));
    assert!(w.els[1].slot.x > w.els[2].slot.x && w.els[2].slot.x > w.els[0].slot.x);
    assert!(w.els[..3].iter().all(|e| e.via.is_empty()));
}
