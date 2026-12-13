//! A screen retires again after the advancing company has passed its station.
use battlesim::{geom::V2, world::Act, World};
use serde_json::json;

fn advance(direction: f32, named: bool, beyond: f32, gap: f32) -> World {
    let facing = if direction < 0. { 0 } else { 180 };
    let target = if named { json!("screen") } else { json!([1000, 1000]) };
    let scenario = json!({
        "name":"Advance on a rise","era":"napoleonic","libraries":["napoleonic"],
        "start":"07:00","duration_h":0.25,"dt":2,"map":{"width":2000,"height":2000,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":180-facing},{"id":"b","name":"B","retreat_bearing":facing}],
        "oob":[
            {"id":"line","name":"Line","side":"a",
             "initial":{"kind":"attack","target":target,"style":"shock","immediate":true},
             "units":[{"type":"awi_redcoat","formation":"awi_line","men":110,
                       "at":[1000,1000. - direction * 500.],"facing":facing}]},
            {"id":"screen","name":"Screen","side":"b",
             "initial":{"kind":"hold","immediate":true},
             "units":[{"type":"rifleman","formation":"skirmish","men":50,
                       "at":[1000,1000],"facing":180-facing}]}
        ]
    });
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    w.execute_orders();
    let slot = w.els[0].slot;
    w.els[0].pos = slot + V2::new(0., beyond * direction);
    w.els[1].pos = slot + V2::new(0., (beyond + gap) * direction);
    w.els[0].goal = w.els[1].pos;
    w.rebuild_grid();
    w.perceive();
    assert_eq!(w.els[0].nearest_enemy.unwrap().0, 1);
    w.els[1].target = None;
    w
}

#[test]
fn a_screen_beyond_the_rise_cannot_draw_the_line_away_again() {
    for dir in [-1., 1.] {
        for seizing in [false, true] {
            let mut w = advance(dir, false, 180., 220.);
            let slot = w.els[0].slot;
            if seizing {
                // Even the search for unseen defenders must respect the station.
                w.els[0].front_enemy = None;
                w.els[0].nearest_enemy = None;
                w.els[0].seize_slot = Some(slot);
                w.tun.seize_k = 1.;
                w.tun.unjam_k = 1.;
            }
            w.decide();
            assert_eq!(w.els[0].eng_tgt, None);
            assert_eq!((w.els[0].act, w.els[0].goal), (Act::Moving, slot));
            assert_eq!(w.els[0].seize_slot, None);
        }
    }
}

#[test]
fn named_attacks_direct_threats_and_the_approach_still_engage() {
    for dir in [-1., 1.] {
        for case in ["named", "charging", "targeting", "close", "within reach", "on the way"] {
            let (beyond, gap) = match case {
                "close" => (300., 60.),
                "within reach" => (50., 220.),
                "on the way" => (-600., 220.),
                _ => (180., 220.),
            };
            let mut w = advance(dir, case == "named", beyond, gap);
            match case {
                "charging" => w.els[1].charge = Some(0),
                "targeting" => w.els[1].target = Some(0),
                _ => {}
            }
            w.decide();
            assert_eq!(w.els[0].eng_tgt, Some(1), "{case} direction {dir}");
        }
    }
}
