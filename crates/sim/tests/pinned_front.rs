//! A column stepping into another fight can briefly move towards a
//! marching line. The line should not countermarch at every surge.
use battlesim::{geom::V2, world::Act, World};
use serde_json::json;

fn march(gap: f32, engaged: bool, bows: bool) -> World {
    let (unit, form) = if bows { ("persian_sparabara", "deep_mass") } else { ("greek_hoplite", "hoplite_phalanx") };
    let body = |id: &str, side: &str, x: f32, facing: i32| json!({
        "id":id, "name":id, "side":side,
        "initial":{"kind":"hold","immediate":true},
        "units":[{"type":unit,"formation":form,"men":1000,"ranks":8,"at":[x,1000],"facing":facing}]
    });
    let mut line = body("line", "a", 1000., 0);
    line["initial"] = json!({"kind":"move","target":[1000,400],"immediate":true});
    let spec = json!({
        "name":"March past a melee","era":"ancient","libraries":["ancient"],
        "start":"08:00","duration_h":0.2,"dt":2,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[line,body("column","b",1400.,270),body("guard","a",1200.,90)]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.execute_orders();
    // East and slightly behind the line, outside its neighbour cover.
    let x = 1000. + 0.5 * (w.els[0].width + w.els[1].depth) + gap;
    w.els[1].pos = V2::new(x, 1040.);
    w.els[1].vel = V2::new(-1.1, 0.);
    let guard_x = x - 0.5 * (w.els[1].depth + w.els[2].depth) - 1.;
    w.els[2].pos = V2::new(guard_x, if engaged { 1040. } else { 1400. });
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[1].contacts.iter().any(|c| c.0 == 2), engaged);
    w.els[1].target = None;
    w
}

#[test]
fn a_distant_melee_does_not_turn_the_march_but_a_free_column_does() {
    for engaged in [false, true] {
        let mut w = march(160., engaged, false);
        w.decide();
        assert_eq!(w.els[0].front_hold, !engaged);
        if engaged {
            assert_eq!(w.els[0].act, Act::Moving);
            assert_eq!(w.els[0].facing, 0.);
        }
    }
}

#[test]
fn an_engaged_column_within_charge_or_fire_range_still_threatens_the_march() {
    for (gap, bows) in [(50., false), (85., true)] {
        let mut w = march(gap, true, bows);
        assert_eq!(gap > w.tun.inf_charge_dist, bows);
        if bows {
            assert!(w.effective_range(1) >= gap);
        }
        w.decide();
        assert!(w.els[0].front_hold, "gap {gap}, bows {bows}");
    }
}

#[test]
fn do_not_reverse_a_march_twice_under_the_same_closing_front() {
    let mut w = march(160., false, false);
    let home = w.els[0].pos;
    w.els[1].pos = home + V2::new(0., 130.);
    w.els[1].facing = 0.;
    w.els[1].vel = V2::new(0., -2.);
    w.els[0].facing = std::f32::consts::PI;
    w.rebuild_grid();
    w.perceive();
    w.decide();
    assert!(w.els[0].front_hold);
    let goal = w.els[0].goal;
    w.movement_phase();
    assert_eq!(w.els[0].facing, std::f32::consts::PI);
    assert_eq!(w.els[0].pos, home);
    assert_eq!(w.els[0].form_left, 0.);
    // Once the enemy leaves, continue to the original post.
    w.els[1].pos.y += 600.;
    w.els[1].vel = V2::new(0., 1.);
    w.rebuild_grid();
    w.perceive();
    w.decide();
    assert!(!w.els[0].front_hold);
    assert_eq!(w.els[0].act, Act::Moving);
    assert_eq!(w.els[0].goal, goal);
}
