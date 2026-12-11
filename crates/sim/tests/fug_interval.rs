//! A routed screen passes its own line by an interval or round a wing (Polybius 15.13.9–10,
//! Livy 8.8.9–12). A clear path for its centre alone still disorders the men it runs through.
use battlesim::{world::MState, World};

/// 120 × 40 m slingers fleeing south towards a line of 45 × 8 m blocks of hoplites.
/// Return the lateral displacement after they pass the line.
fn pass(x: f32, blocks: &[f32]) -> f32 {
    let block = |x: f32| {
        format!(r#"{{"name":"line","type":"greek_hoplite","formation":"hoplite_phalanx","count":1,"men":400,"ranks":8,"at":[{x},1000],"facing":0}}"#)
    };
    let line = blocks.iter().copied().map(block).collect::<Vec<_>>().join(",");
    run(x, &line)
}

fn routed_screen(x: f32, line: &str, foes: &str) -> (World, usize) {
    let scenario = format!(r#"{{"name":"Fugitive interval","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{{"id":"a1","name":"A1","side":"a","leader":{{"name":"leader","skill":0.6}},
        "units":[{{"name":"fug","type":"balearic_slinger","formation":"skirmish","count":1,"men":400,"ranks":10,"at":[{x},880],"facing":0}},{line}],
        "initial":{{"kind":"hold","immediate":true}}}}{foes}],"checkpoints":[]}}"#);
    let mut w = World::from_json(&scenario).unwrap();
    let i = w.els.iter().position(|e| e.name == "fug").unwrap();
    w.step();
    w.els[i].state = MState::Routing;
    w.els[i].morale = 0.05;
    w.els[i].rout_t = w.t;
    (w, i)
}

fn run(x: f32, line: &str) -> f32 {
    let (mut w, i) = routed_screen(x, line, "");
    let mut gap = f32::MAX;
    while w.t < 300.0 && w.els[i].active() && w.els[i].pos.y <= 1040.0 {
        w.step();
        for (j, o) in w.els.iter().enumerate() {
            if i != j {
                gap = gap.min(w.els[i].obb().gap(&o.obb()));
            }
        }
    }
    assert!(gap >= 0.0, "slingers ran into their own line, closest gap {gap} m");
    assert!(w.els[i].pos.y > 1040.0, "slingers never got past their own line");
    w.els[i].pos.x - x
}

#[test]
fn fugitives_keep_turning_until_the_whole_front_clears() {
    pass(1000.0, &[1000.0]);
    // The centre is already east of the block, the leftmost files still have to clear it.
    assert!(pass(1040.0, &[1000.0]) > 0.0);
}

#[test]
fn fugitives_use_an_interval_only_if_their_front_fits() {
    pass(1030.0, &[1000.0, 1060.0]); // 15 m gap
    assert!(pass(1100.0, &[1000.0, 1200.0]).abs() < 0.01); // 155 m gap
}

#[test]
fn fugitives_keep_to_one_wing_when_neither_end_is_in_sight() {
    let blocks: Vec<_> = (0..8).map(|i| 790.0 + i as f32 * 60.0).collect();
    pass(1000.0, &blocks);
}

#[test]
fn an_oblique_line_can_cross_the_path_with_one_tip_already_behind() {
    let line = |x: i32, y: i32| {
        format!(r#"{{"name":"line","type":"greek_hoplite","formation":"hoplite_phalanx","count":1,"men":1600,"ranks":8,"at":[{x},{y}],"facing":315}}"#)
    };
    assert!(run(1000.0, &line(1037, 938)) < 0.0);
    // With the same line behind them, they can run straight on.
    assert!(run(1000.0, &line(963, 822)).abs() < 0.01);
}

#[test]
fn fugitives_take_the_clear_wing_when_the_nearer_one_is_guarded() {
    // The nearest enemy is due north. South is clear of enemies, but the shorter
    // detour west round the friendly hoplites runs straight into a second enemy.
    let line = r#"{"name":"line","type":"greek_hoplite","formation":"hoplite_phalanx","count":1,"men":400,"ranks":8,"at":[1000,1000],"facing":0}"#;
    let foes = r#",{"id":"b1","name":"B1","side":"b","leader":{"name":"foe","skill":0.6},
        "units":[{"name":"other","type":"greek_hoplite","formation":"hoplite_phalanx","count":1,"men":400,"ranks":8,"at":[960,820],"facing":180},
                 {"name":"guard","type":"greek_hoplite","formation":"hoplite_phalanx","count":1,"men":400,"ranks":8,"at":[860,950],"facing":180}],
        "initial":{"kind":"hold","immediate":true}}"#;
    let (mut w, i) = routed_screen(960.0, line, foes);
    w.rebuild_grid();
    let south = w.sides[0].retreat;
    let away = w.clear_flight(i, south, south);
    assert!(away.dot(south) > 0.99);
    w.tun.flee_clear_k = 0.0;
    assert!(w.interval_heading(i, away).x < 0.0);
    w.tun.flee_clear_k = 1.0;
    assert!(w.interval_heading(i, away).x > 0.0);

    let guard = w.els.iter().position(|e| e.name == "guard").unwrap();
    let friend = w.els.iter().position(|e| e.name == "line").unwrap();
    while w.t < 300.0 && w.els[i].active() && w.els[i].pos.y <= 1040.0 {
        w.step();
        let screen = w.els[i].obb();
        assert!(screen.gap(&w.els[guard].obb()) > 10.0);
        assert!(screen.gap(&w.els[friend].obb()) >= 0.0);
    }
    assert!(w.els[i].pos.y > 1040.0, "slingers stalled short of the open wing");
}
