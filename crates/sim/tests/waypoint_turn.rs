//! Cannae seed 2 at 07:10, after the bend at (1900, 980). Squadrons
//! #129 and #133 stayed facing 11 and 4.5 degrees, edging east together
//! at about 0.24 m/s. Each step by the trailer took up the room the
//! leader had just made for the two deep formations to wheel.
use battlesim::{geom::V2, world::Act, World};

#[test]
fn squadrons_clear_the_turn_and_march_on_toward_the_shared_waypoint() {
    let mut w = World::from_json(r#"{
        "name":"Heavy horse after the bend", "libraries":["ancient"], "era":"ancient",
        "start":"07:10", "duration_h":0.5, "dt":2, "seed":2,
        "map":{"width":5200,"height":2400,"cell":20},
        "sides":[{"id":"car","name":"Carthage","retreat_bearing":180},
                 {"id":"rom","name":"Rome","retreat_bearing":0}],
        "oob":[
            {"id":"wing","name":"Heavy horse","side":"car","experience":0.8,"rest":0.8,
             "units":[
                {"type":"carthaginian_heavy_cav","name":"Trailer","men":499,"formation":"cav_line",
                 "ranks":18,"at":[1946,989.8],"facing":11},
                {"type":"carthaginian_heavy_cav","name":"Leader","men":491,"formation":"cav_line",
                 "ranks":18,"at":[1977.2,988.5],"facing":4.5}],
             "initial":{"kind":"attack","target":[3100,1300],"facing":124,"pace":"quick",
                        "via":[[3450,980]],"pursue":false,"immediate":true}},
            {"id":"distant","name":"Distant enemy","side":"rom","units":[
                {"type":"roman_cav","men":500,"formation":"cav_line","ranks":18,"at":[4700,1900],"facing":180}]}
        ]
    }"#).unwrap();
    w.execute_orders();
    let waypoint = V2::new(3450., 980.);
    let starts = [w.els[0].pos, w.els[1].pos];
    // Average velocities between 07:09:30 and 07:10. Both are already moving.
    for (e, previous) in w.els[..2].iter_mut().zip([V2::new(1939.1, 990.1), V2::new(1970.2, 988.5)]) {
        e.act = Act::Moving;
        e.vel = (e.pos - previous) * (1. / 30.);
        assert_eq!(e.via.front(), Some(&waypoint));
        assert_eq!(e.depth, 54.);
    }
    let gap = w.lattice_gap(0, 1, V2::ZERO);
    assert!(gap > 0. && gap < 1., "expected a narrow clear interval, got {gap} m");

    w.inv = Some(Default::default());
    for _ in 0..90 {
        w.step();
        let gap = w.lattice_gap(0, 1, V2::ZERO);
        assert!(gap >= -0.02, "occupied ground overlapped by {} m at {} s", -gap, w.t);
        assert!(w.els[1].pos.x > w.els[0].pos.x, "squadrons exchanged places at {} s", w.t);
    }
    assert_eq!(w.inv.as_ref().unwrap().violations(), 0);
    for (e, start) in w.els[..2].iter().zip(starts) {
        assert_eq!(e.via.front(), Some(&waypoint), "{} abandoned the route", e.name);
        let alignment = V2::from_bearing(e.facing).dot((waypoint - e.pos).norm());
        assert!(alignment > 0.98, "{} still facing {} degrees", e.name, e.facing.to_degrees());
        // Allow the turn and a wait for clearance even at half the type's walk.
        let advance = start.dist(waypoint) - e.pos.dist(waypoint);
        let walk = w.reg.unit_types[e.ut].walk;
        assert!(advance > 0.5 * walk * w.t, "{} gained only {advance} m in {} s", e.name, w.t);
    }
}
