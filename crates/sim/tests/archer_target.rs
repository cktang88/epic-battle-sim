//! An archer can see a preferred target without being able to shoot at it.
use battlesim::{geom::V2, World};
use serde_json::json;

fn archers(unit: &str, preset: &str, first: V2, next: V2, hill: bool) -> World {
    let mut spec = json!({
        "name":"Two targets", "libraries":["medieval"], "era":"medieval",
        "start":"10:00", "duration_h":0.1, "dt":2,
        "map":{"width":500,"height":500,"cell":5},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},
                 {"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"archers","name":"Archers","side":"a","leader":{"name":"A","skill":0.6},
             "doctrine":{"preset":preset},
             "units":[{"type":unit,"name":"Archers","men":100,"count":1,
                       "line":[[240,350],[260,350]],"facing":0,"formation":"archer_block","ranks":5}]},
            {"id":"line","name":"Line","side":"b","leader":{"name":"B","skill":0.6},
             "units":[{"type":"english_man_at_arms","name":"Line","men":200,"count":2,
                       "line":[[200,200],[300,200]],"facing":180,"formation":"shield_wall","ranks":5}]}
        ]
    });
    if hill {
        spec["map"]["heights"] = json!([{"type":"hill","c":[250,295],"r":[18,10],"h":20}]);
    }
    let mut w = World::from_json(&spec.to_string()).unwrap();
    for (e, p) in w.els.iter_mut().zip([V2::new(250.0, 350.0), first, next]) {
        e.pos = p;
        e.width = 20.0;
        e.depth = 5.0;
    }
    w.rebuild_grid();
    w
}

fn expect_second(mut w: World) {
    // The first choice by distance and frontal corridor has no shot.
    w.tun.los_pick_k = 0.0;
    w.perceive();
    assert_eq!(w.els[0].target, Some(1));
    assert!(!w.compute_fire(0).fired);
    w.tun.los_pick_k = 1.0;
    w.perceive();
    assert_eq!(w.els[0].target, Some(2));
    let out = w.compute_fire(0);
    assert!(out.fired && out.hits[0].target == 2);
}

#[test]
fn mixed_archers_observe_ordered_range_when_choosing_a_target() {
    // The crossbows extend nominal range past 190 m, but the order is 165 m.
    expect_second(archers("norman_archer", "shortbow_archers", V2::new(250.0, 155.0), V2::new(310.0, 202.0), false));
}

#[test]
fn a_visible_enemy_outside_the_firing_cone_does_not_mask_a_clear_target() {
    // The first target is within the 60-degree search arc, beyond every file's cone.
    expect_second(archers("english_longbowman", "longbow_archers", V2::new(290.0, 325.0), V2::new(250.0, 240.0), false));
}

#[test]
fn a_hidden_alternative_does_not_replace_the_visible_target() {
    let mut w = archers("english_longbowman", "longbow_archers", V2::new(290.0, 325.0), V2::new(250.0, 240.0), true);
    w.perceive();
    assert_eq!(w.els[0].target, Some(1));
    assert!(!w.compute_fire(0).fired);
    w.els[1].pos = V2::new(250.0, 400.0);
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].target, None);
}

#[test]
fn a_close_threat_still_requires_a_hand_to_hand_response() {
    // The near enemy's front is only 13 m away. Searching for a better shot
    // must not bypass the decision to put the bows away.
    let mut w = archers("english_longbowman", "longbow_archers", V2::new(279.0, 332.0), V2::new(250.0, 240.0), false);
    w.perceive();
    assert_eq!(w.els[0].target, Some(1));
    assert_eq!(w.bows_barred(0), Some(1));
    assert!(!w.compute_fire(0).fired);
}

#[test]
fn two_clear_targets_retain_the_original_priority() {
    let mut w = archers("norman_archer", "shortbow_archers", V2::new(250.0, 190.0), V2::new(310.0, 202.0), false);
    w.perceive();
    assert_eq!(w.els[0].target, Some(1));
    assert!(w.compute_fire(0).fired);
    w.els[0].target = Some(2);
    assert!(w.compute_fire(0).fired);
}
