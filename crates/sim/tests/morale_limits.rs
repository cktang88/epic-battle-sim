//! The recovery cap and the source of fire during a mounted charge.
use battlesim::{combat::Cause, world::Act, World};

fn horse_lines() -> World {
    let mut w = World::from_json(r#"{
        "name":"Opposing horsemen", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"a1","name":"A horse","side":"a","units":[
                {"type":"greek_cav","men":100,"ranks":4,"at":[800,800],"facing":0}]},
            {"id":"b1","name":"B horse","side":"b","units":[
                {"type":"greek_cav","men":100,"ranks":4,"at":[800,776],"facing":180}]}
        ]}"#).unwrap();
    w.rebuild_grid();
    w
}

#[test]
fn losing_the_leaders_bonus_allows_small_losses_above_the_new_cap() {
    let mut w = horse_lines();
    // A leader has moved away. The old confidence exceeds today's 0.75 cap.
    let e = &mut w.els[0];
    e.morale0 = 0.70;
    e.morale = 0.80;
    e.motivation = 1.0;
    w.tun.m_fatigue = 0.0;
    w.morale_phase();
    assert!((w.els[0].morale - 0.80).abs() < 1e-6, "recovery must neither raise nor clip it");

    w.casualties(0, 1.0, Cause::Fire, 1.0);
    w.morale_phase();
    let after = w.els[0].morale;
    assert!(after > 0.75 && after < 0.80, "one casualty should cost a little morale, got {after}");
}

fn refused(mut w: World) -> bool {
    // Horse against horse has zero formation resistance. The first draw
    // is 0.039, inside the five percentage points for incoming fire.
    w.seed = 9;
    w.els[0].act = Act::Charging;
    w.els[0].charge = Some(1);
    w.resolve_charges();
    assert!(w.els[0].charge_decided);
    w.events.iter().any(|ev| ev.el == 0 && ev.kind == "charge_refused")
}

#[test]
fn only_fire_received_by_the_charging_horses_can_stagger_them() {
    assert!(!refused(horse_lines()));
    for shooter in [0, 1] {
        let mut w = horse_lines();
        // Both parties can shoot. Use sustained fire to isolate the recipient.
        w.els[shooter].idle_fire_s = 10.0;
        w.els[shooter].target = Some((1 - shooter) as u32);
        w.fire_phase();
        assert_eq!(w.els[shooter].first_left, 0.0);
        assert!(w.els[1 - shooter].incoming_tick > 0.0);
        assert_eq!(refused(w), shooter == 1);
    }
}

#[test]
fn a_defenders_unspent_first_volley_bonus_does_not_stagger_a_later_charge() {
    let mut w = horse_lines();
    w.els[1].target = Some(0);
    w.fire_phase();
    assert!(w.els[0].incoming_tick > 0.0);
    // The timer counts firing time, so it survives a pause.
    w.els[1].target = None;
    w.els[0].incoming_tick = 0.0;
    w.fire_phase();
    assert!(w.els[1].first_left > 0.0 && !w.els[1].fired_this_tick());
    assert!(!refused(w));
}
