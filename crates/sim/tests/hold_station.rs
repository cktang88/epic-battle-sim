//! Micro test of Tuning::hold_station_k: throw_close_k's closing (line foot with thrown weapons only
//! closes with the sword once within close_fire_m of a formed enemy facing it) is the attacker's. A
//! wall on a hold order does not leave its station for an enemy who is itself attacking: it throws
//! from where it stands and receives him there (William of Poitiers, Gesta Guillelmi II: the English
//! held the hill 'sine procursu' and answered with javelins, axes and stones). A body of fyrd (thrown
//! axes) holds; Norman foot come up the last metres to attack it.

use battlesim::{world::Mode, World};
use serde_json::json;

const SCN: &str = r#"{
  "name": "Micro: a shield wall on a hold order and foot attacking it",
  "libraries": ["medieval"], "era": "medieval", "start": "10:00", "duration_h": 0.5, "dt": 2,
  "map": {"width": 600, "height": 600, "cell": 20},
  "sides": [
    {"id": "en", "name": "English", "retreat_bearing": 0},
    {"id": "nm", "name": "Normans", "retreat_bearing": 180}
  ],
  "oob": [
    {"id": "wall", "name": "Wall", "side": "en", "leader": {"name": "Thegn", "skill": 0.5},
     "units": [{"type": "fyrd", "count": 1, "men": 400, "name": "Fyrd", "line": [[250, 300], [350, 300]], "facing": 180, "formation": "shield_wall", "ranks": 8}],
     "initial": {"kind": "hold", "immediate": true}},
    {"id": "foot", "name": "Normans", "side": "nm", "leader": {"name": "Count", "skill": 0.6},
     "units": [{"type": "norman_infantry", "count": 1, "men": 300, "name": "Norman foot", "line": [[250, 330], [350, 330]], "facing": 0, "formation": "deep_mass", "ranks": 4}],
     "initial": {"kind": "attack", "target": "wall", "immediate": true}}
  ]
}"#;

/// Step until the attackers are within close_fire_m of the wall (not yet in hand contact) and ask
/// whether the wall would leave its station to close with them.
fn wall_closes(k: f32) -> bool {
    let mut w = World::from_json(SCN).unwrap();
    w.tun.hold_station_k = k;
    let wall = w.els.iter().position(|e| e.name.starts_with("Fyrd")).unwrap();
    let foot = w.els.iter().position(|e| e.name.starts_with("Norman")).unwrap();
    while w.t < 600.0 {
        w.step();
        let g = w.els[wall].obb().gap(&w.els[foot].obb());
        if g < w.tun.close_fire_m && !w.els[wall].melee_any {
            assert_eq!(w.els[foot].mode, Mode::Attack);
            return w.bows_barred(wall).is_some();
        }
    }
    panic!("the attackers never came within close_fire_m");
}

#[test]
fn a_holding_wall_receives_the_attack() {
    let old = wall_closes(0.0);
    let new = wall_closes(1.0);
    eprintln!("wall leaves its station to close: hold_station_k 0 {old}, 1 {new}");
    assert!(old, "old: the holding wall closes with the attacker");
    assert!(!new, "hold_station_k: the holding wall stays and throws");
}

fn adjacent_fyrd(k: f32, order: Mode) -> World {
    let mut scenario: serde_json::Value = serde_json::from_str(SCN).unwrap();
    let wall = &mut scenario["oob"][0];
    // Two adjacent bodies of 400 men in eight ranks at 0.75 m per file.
    // The attacker's centre faces their junction at x = 300.
    wall["units"][0]["count"] = json!(2);
    wall["units"][0]["line"] = json!([[262.5, 300], [337.5, 300]]);
    if order == Mode::Attack {
        wall["initial"] = json!({"kind":"attack", "target":"foot", "immediate":true});
    }
    let mut w = World::from_json(&scenario.to_string()).unwrap();
    w.tun.hold_station_k = k;
    w
}

#[test]
fn adjacent_defenders_throw_from_their_stations_until_first_contact() {
    let mut w = adjacent_fyrd(1.0, Mode::Hold);
    let wall = w.cmd_ix["wall"];
    let front = w.cmd_disposition(wall).unwrap().front;
    let stations = [0, 1].map(|i| w.els[i].pos);
    let axes = [0, 1].map(|i| w.els[i].ammo[0]);
    while !w.ended && w.t < 600.0 {
        w.step();
        assert_eq!(w.els[2].mode, Mode::Attack);
        for (i, station) in stations.iter().enumerate() {
            let e = &w.els[i];
            assert_eq!(e.mode, Mode::Hold);
            assert_eq!(e.pos, *station, "{} left its station at {} s", e.name, w.t);
        }
        assert_eq!(w.cmd_disposition(wall).unwrap().front, front);
        if w.els[2].melee_any {
            for (i, initial) in axes.iter().enumerate() {
                let e = &w.els[i];
                assert!(e.ammo[0] < *initial, "{} never threw an axe", e.name);
            }
            return;
        }
    }
    panic!("the attackers never reached the wall");
}

fn advance_before_contact(k: f32, order: Mode) -> [f32; 2] {
    let mut w = adjacent_fyrd(k, order);
    let start = [0, 1].map(|i| w.els[i].pos);
    let mut advance = [0.0_f32; 2];
    while !w.ended && w.t < 600.0 {
        w.step();
        // Count forward movement before contact, never a melee push.
        if w.els[2].melee_any {
            return advance;
        }
        for i in 0..2 {
            assert_eq!(w.els[i].mode, order);
            advance[i] = advance[i].max(w.els[i].pos.y - start[i].y);
        }
    }
    panic!("no contact for {order:?} at k={k}");
}

#[test]
fn closing_still_occurs_with_the_switch_off_or_an_attack_order() {
    let old_hold = advance_before_contact(0.0, Mode::Hold);
    let attack = advance_before_contact(0.0, Mode::Attack);
    assert!(old_hold.iter().all(|&m| m > 0.0), "old Hold advance: {old_hold:?}");
    assert!(attack.iter().all(|&m| m > 0.0), "Attack advance: {attack:?}");
    assert_eq!(advance_before_contact(1.0, Mode::Attack), attack);
}
