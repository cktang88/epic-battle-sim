//! Micro tests for the two root causes in docs/research/audit/detached_rally_report.md.
//!
//! 1. Weather tables hold their last value past their end (`data::interp_hold`). Austerlitz's fog
//!    table ends at 3.0 h with 3,000 m: the fog has cleared (scenario fog_note: Stutterheim pp. 86-87,
//!    "the fog having dispersed"). Read with `interp`, which gives 0 past a range table's end, the
//!    valley fell to the 30 m floor for the rest of the day. Fugitives then saw no enemy, and 195 of
//!    218 rallies at seed 1 passed the 400 m clear-of-the-enemy gate blind (visual_defects.md #6).
//! 2. rally_k's hold-where-you-re-formed covers only the rally's own rejoin. Once the body has been
//!    released (an order applied since its rout), a later rejoin, such as the end of a pursuit, takes
//!    the standing order up again. Before the fix it held where the pursuit ended for the rest of the
//!    day (Pharsalus s1 Centre 1st line 3, 1-3 km behind its command: visual_defects.md #1).

fn scenario(fog: bool) -> String {
    let weather = if fog { r#""weather":{"fog":[[0.0,150],[0.01,150],[0.02,3000]],"fog_below":1000},"# } else { "" };
    format!(
        r#"{{"name":"detached_rally micro","libraries":["ancient"],"era":"ancient","start":"10:00","duration_h":0.2,"dt":2,{weather}
        "map":{{"width":2000,"height":3000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[
         {{"id":"att","name":"att","side":"a","leader":{{"name":"att leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"att","facing":0,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1600]}}],"initial":{{"kind":"attack","target":"foe","immediate":true}}}},
         {{"id":"foe","name":"foe","side":"b","leader":{{"name":"foe leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
          "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"foe","facing":180,"formation":"hoplite_phalanx","ranks":8,"at":[1000,1300]}}],"initial":{{"kind":"hold","immediate":true}}}}
        ],"checkpoints":[]}}"#
    )
}

#[test]
fn weather_table_holds_its_last_value() {
    let t = [[0.0, 150.0], [2.5, 150.0], [3.0, 3000.0]];
    assert_eq!(battlesim::data::interp_hold(&t, 4.0), 3000.0);
    assert_eq!(battlesim::data::interp_hold(&t, 2.75), battlesim::data::interp(&t, 2.75));
    // (range tables keep interp's 0 past their end: nothing hits past the last range)
    assert_eq!(battlesim::data::interp(&t, 4.0), 0.0);
}

#[test]
fn fog_lifts_and_stays_lifted() {
    let mut w = battlesim::World::from_json(&scenario(true)).unwrap();
    let i = w.els.iter().position(|e| e.name == "att").unwrap();
    while w.t < 20.0 {
        w.step();
    }
    assert!(w.env.fog_vis <= 150.0, "in the fog: {}", w.env.fog_vis);
    // past the table's end (0.02 h = 72 s): clear, and a fugitive 300 m from a formed enemy sees it
    w.els[i].state = battlesim::world::MState::Routing;
    w.els[i].morale = 0.05;
    w.els[i].rout_t = w.t;
    while w.t < 150.0 {
        w.step();
    }
    assert!(w.env.fog_vis >= 3000.0, "fog lifted: {}", w.env.fog_vis);
    assert!(w.els[i].nearest_enemy.is_some(), "the fugitive sees the enemy once the fog has lifted");
}

/// Mode after a rejoin, with the body's last order applied at `order_t` and its rout at 50 s.
fn mode_after_rejoin(order_t: f32) -> battlesim::world::Mode {
    let mut w = battlesim::World::from_json(&scenario(false)).unwrap();
    w.tun.rally_k = 1.0;
    let i = w.els.iter().position(|e| e.name == "att").unwrap();
    for _ in 0..3 {
        w.step();
    }
    w.els[i].routs = 1;
    w.els[i].rout_t = 50.0;
    w.els[i].order_t = order_t;
    w.rejoin_order(i);
    w.els[i].mode
}

#[test]
fn rallied_foot_hold_only_until_released() {
    use battlesim::world::Mode;
    // the rally's own rejoin (no order since the rout): it re-forms and holds where it stands
    assert_eq!(mode_after_rejoin(0.0), Mode::Hold);
    // released since (order applied at 60 s, after the rout): a later rejoin takes the attack up again
    assert_eq!(mode_after_rejoin(60.0), Mode::Attack);
}
