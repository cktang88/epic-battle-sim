//! A controlled recoil at Cowpens cleared its first fight, then walked
//! into another holding line and stayed in hand contact for 20 minutes.
use battlesim::{geom::V2, world::Mode, World};

fn observe(w: &mut World) {
    w.t += w.dt;
    w.tick += 1;
    w.rebuild_grid();
    w.perceive();
    w.morale_phase();
}

fn recoil() -> World {
    let mut w = World::from_json(r#"{
        "name":"Retreat through a second line","libraries":["ancient"],"era":"ancient",
        "start":"09:00","duration_h":1,"dt":2,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"a1","name":"Assault","side":"a","units":[
                {"type":"greek_hoplite","men":200,"ranks":8,"facing":0,"at":[1000,1000]}]},
            {"id":"b1","name":"Defenders","side":"b","units":[
                {"type":"greek_hoplite","men":400,"ranks":8,"facing":180,"at":[1000,900]},
                {"type":"greek_hoplite","men":400,"ranks":8,"facing":0,"at":[1700,1800]}]}
        ]}"#).unwrap();
    w.tun.repulse_k = 1.0;
    w.tun.perceive_every = 1;
    w.els[0].mode = Mode::Attack;
    w.els[0].morale = 0.05;
    w.els[0].cohesion = 0.9;
    w.els[1].mode = Mode::Hold;
    w.els[2].mode = Mode::Hold;
    let depth = w.els[0].obb().hd + w.els[1].obb().hd;
    w.els[1].pos.y = 1000.0 - depth - 0.5;
    observe(&mut w);
    assert!(w.els[0].repulsed && w.els[0].feigning);
    assert!(w.els[0].goal.y > 1100.0);
    w
}

fn meet_hold(direction: f32, gap: f32) -> World {
    let mut w = recoil();
    // Separate the encounters by a turn with no contact, still within
    // rally distance. The new defender can stand ahead or behind.
    w.els[0].pos.y += 50.0;
    w.els[0].facing = std::f32::consts::PI;
    observe(&mut w);
    assert!(w.els[0].contacts.is_empty() && w.els[0].repulsed);
    let depth = w.els[0].obb().hd + w.els[2].obb().hd;
    w.els[2].pos = w.els[0].pos + V2::new(0.0, direction * (depth + gap));
    observe(&mut w);
    assert!(w.els[0].contacts.iter().any(|&(j, _)| j == 2));
    w
}

#[test]
fn a_new_holding_line_blocking_the_recoil_causes_one_rout() {
    let mut w = meet_hold(1.0, 0.5);
    assert!(w.els[0].routed_once && !w.els[0].feigning && !w.els[0].repulsed);
    observe(&mut w);
    assert_eq!(w.events.iter().filter(|e| e.el == 0 && e.kind == "rout").count(), 1);
}

#[test]
fn opening_contact_or_room_to_continue_preserves_the_recoil() {
    for w in [meet_hold(-1.0, 0.5), meet_hold(1.0, 1.5)] {
        assert!(w.els[0].repulsed && w.els[0].feigning && !w.els[0].routed_once);
    }
}

#[test]
fn the_original_defenders_can_still_catch_the_recoil_by_advancing() {
    let mut w = recoil();
    observe(&mut w);
    assert!(w.els[0].repulsed && w.els[0].melee_any);
    w.els[1].mode = Mode::Attack;
    observe(&mut w);
    assert!(w.els[0].routed_once && !w.els[0].repulsed);
}
