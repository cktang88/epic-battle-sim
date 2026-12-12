//! A third line advancing north, with a fight obliquely to its right.
//! The two forward lines have 29 m fronts at 30 m or 60 m spacing.
use battlesim::{geom::V2, world::Act, World};
use serde_json::json;

const HORSE: usize = 5;
const OBJECTIVE: usize = 6;
const OTHER: usize = 7;

fn lines(spacing: f32, assignment: &str) -> World {
    let foot = |x: f32, y: f32| json!({
        "type":"roman_legionary","men":520,"formation":"manipular","ranks":32,"facing":0,"at":[x,y]
    });
    let spec = json!({
        "name":"supporting line","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.1,"dt":2,
        "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"attack","name":"Attack","side":"a","doctrine":{"relief":true},
             "initial":{"kind":"attack","target":assignment,"style":"shock","facing":0,"deploy":"keep","immediate":true},
             "units":[{"type":"roman_triarius","men":520,"formation":"manipular","ranks":32,"facing":0,"at":[1000,1400]},
                      foot(1110., 1338.), foot(1110. - spacing, 1338.), foot(1192., 1276.), foot(1192. - spacing, 1276.)]},
            {"id":"horse","name":"Horse","side":"b","initial":{"kind":"hold","immediate":true},
             "units":[{"type":"carthaginian_heavy_cav","men":500,"formation":"cav_line","ranks":18,"facing":270,"at":[1235,1276]}]},
            {"id":"objective","name":"Objective","side":"b","initial":{"kind":"hold","immediate":true},
             "units":[foot(1000.,970.)]},
            {"id":"other","name":"Other","side":"b","initial":{"kind":"hold","immediate":true},
             "units":[foot(730.,1400.)]}
        ]
    });
    let mut w = World::from_json(&spec.to_string()).unwrap();
    w.execute_orders();
    w.els[OTHER].present = false;
    w
}

fn survey(w: &mut World) {
    w.rebuild_grid();
    w.perceive();
    w.decide();
}

#[test]
fn a_closed_line_leaves_the_reserve_on_its_order() {
    let mut w = lines(30., "objective");
    survey(&mut w);
    let (rear, horse) = (&w.els[0], &w.els[HORSE]);
    assert!((180.0..210.0).contains(&rear.obb().gap(&horse.obb())));
    assert!(horse.contacts.iter().any(|c| c.0 == 3));
    assert!(w.els[1].obb().seg_span(rear.pos, horse.pos).is_some());
    assert_eq!(rear.nearest_enemy.unwrap().0, OBJECTIVE as u32);
    assert_eq!(rear.front_enemy.unwrap().0, OBJECTIVE as u32);
    assert_eq!(rear.eng_tgt, None);
    assert_eq!((rear.act, rear.goal), (Act::Moving, rear.slot));
}

#[test]
fn a_second_threat_can_take_either_slot() {
    let mut w = lines(30., "objective");
    w.els[OTHER].present = true;
    // The reserve has already started wheeling east, bringing the horse
    // closer to its current front while the delivered axis remains north.
    w.els[0].goal_facing = std::f32::consts::FRAC_PI_2;
    w.els[0].facing = w.els[0].goal_facing;
    survey(&mut w);
    let rear = &w.els[0];
    assert_eq!(rear.nearest_enemy.unwrap().0, OTHER as u32);
    assert_ne!(rear.front_enemy.unwrap().0, HORSE as u32);
    assert_eq!(rear.eng_tgt, Some(OTHER as u32));
}

#[test]
fn an_open_interval_still_sets_a_relief_station() {
    let mut w = lines(60., "objective");
    survey(&mut w);
    let rear = &w.els[0];
    assert_eq!(rear.eng_tgt, Some(HORSE as u32));
    assert!(rear.sup_gap > 0.);
    assert_eq!(rear.charge, None);
}

#[test]
fn the_assignment_a_charge_an_open_flank_and_contact_still_count() {
    for case in ["assigned", "charging", "unengaged", "far side", "close", "contact"] {
        let mut w = lines(30., if case == "assigned" { "horse" } else { "objective" });
        match case {
            "charging" => w.els[HORSE].charge = Some(0),
            "unengaged" => w.els[HORSE].pos.x += 10.,
            // Still in contact, but the friend fighting the horse is beyond it.
            "far side" => w.els[3].pos.x += 86.,
            "close" => {
                w.els[HORSE].pos.x -= 60.;
                w.els[3].pos.x -= 60.;
                w.els[4].pos.x -= 60.;
            }
            "contact" => w.els[HORSE].pos = V2::new(1043., 1400.),
            _ => {}
        }
        survey(&mut w);
        if case == "far side" {
            assert!(w.els[HORSE].contacts.iter().any(|c| c.0 == 3));
        }
        assert_eq!(w.els[0].nearest_enemy.unwrap().0, HORSE as u32, "{case}");
        if case == "contact" {
            assert!(w.els[0].contacts.iter().any(|c| c.0 == HORSE as u32));
        } else {
            assert_eq!(w.els[0].eng_tgt, Some(HORSE as u32), "{case}");
        }
    }
}
