//! A routed screen runs into a formed line (Xen. Hell. 6.4.13). Measure the
//! files newly crossed from both bodies' steps on the same tick.
use battlesim::{geom::V2, world::MState, World};

fn crossing(router_first: bool, advance: f32) -> (f32, f32) {
    let screen = r#"{"type":"balearic_slinger","count":1,"men":400,"name":"screen","facing":180,"formation":"skirmish","ranks":10,"at":[1000,960]}"#;
    let line = r#"{"type":"greek_hoplite","count":1,"men":400,"name":"line","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1000]}"#;
    let (a, b) = if router_first { (screen, line) } else { (line, screen) };
    let sc = format!(r#"{{"name":"Passage","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":1,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{{"id":"a1","name":"A1","side":"a","leader":{{"name":"leader","skill":0.6}},
        "units":[{a},{b}],"initial":{{"kind":"hold","immediate":true}}}}],"checkpoints":[]}}"#);
    let mut w = World::from_json(&sc).unwrap();
    w.tun.router_geo_k = 2.0;
    w.tun.fug_interval_k = 0.0;
    w.tun.flee_clear_k = 0.0;
    let i = w.els.iter().position(|e| e.name == "screen").unwrap();
    let j = 1 - i;
    // Start one metre into the line. The screen covers its full width and
    // both have equal numbers, so the crowd factor is one.
    let y = w.els[j].pos.y;
    let start = y - 0.5 * (w.els[i].depth + w.els[j].depth) + 1.0;
    w.els[i].pos.y = start;
    w.els[i].state = MState::Routing;
    w.els[i].morale = 0.05;
    // The line moved south last tick. Now it stands or steps north.
    w.els[j].vel = V2::new(0.0, 1.0);
    w.els[j].phs.pending = V2::new(0.0, -advance);
    w.els[j].cohesion = 0.7;
    w.step();
    let line = &w.els[j];
    assert!((y - line.pos.y - advance).abs() < 1e-4);
    let fraction = (w.els[i].pos.y - start + advance) / line.depth;
    assert!(fraction > 0.0 && fraction < 0.7);
    (line.cohesion, 0.7 - fraction)
}

#[test]
fn sweep_uses_both_current_steps_in_either_body_order() {
    for advance in [0.0, 1.0] {
        for first in [true, false] {
            let (actual, expected) = crossing(first, advance);
            assert!((actual - expected).abs() < 1e-4, "router first {first}, line moved {advance} m, cohesion {actual}, expected {expected}");
        }
    }
}
