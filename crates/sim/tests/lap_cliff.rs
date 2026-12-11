//! Mirrored controls for lap_wheel_k. The narrow block faces north and the
//! wider attacker faces south. The attacker's left wing is on the east.
use battlesim::{geom::V2, World};

fn first_wheel(side: f32) -> [bool; 2] {
    let mut sc: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/lap_open.json"))).unwrap();
    // A 10 m grid. Start the cliff 30 m from the centre, clear of the approach
    // and of the 45 m defender, but within the depth needed by a turning wing.
    sc["map"]["features"] = serde_json::json!([{
        "terrain": "cliff", "shape": "rect", "c": [1000.0 + side * 55.0, 1010.0], "size": [50, 20]
    }]);
    let mut w = World::from_json(&sc.to_string()).unwrap();
    w.tun.lap_wheel_k = 1.0;
    while !w.ended && w.t < 220.0 && w.els[1].contact_w.is_empty() {
        w.step();
    }
    let (d, a) = (&w.els[0], &w.els[1]);
    assert!(!a.contact_w.is_empty(), "the two lines must meet");
    assert!(d.obb().right.x > 0.99 && a.obb().right.x < -0.99);
    let cost = |sign: f32| {
        let p = d.pos + V2::new(sign * (0.5 * d.width + a.depth - 1.0), 2.0);
        w.terrain.move_cost(p, a.kind, false, false, w.env.wet)
    };
    assert!(cost(side) >= 99.0 && cost(-side) < 99.0, "only one flank must be blocked");
    a.lap_wheel.map(|wing| wing[1] > 0.0)
}

#[test]
fn west_cliff_leaves_the_attackers_left_wing_free() {
    assert_eq!(first_wheel(-1.0), [true, false]);
}

#[test]
fn east_cliff_leaves_the_attackers_right_wing_free() {
    assert_eq!(first_wheel(1.0), [false, true]);
}
