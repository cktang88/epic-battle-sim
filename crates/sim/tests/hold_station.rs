//! Micro test of Tuning::hold_station_k: throw_close_k's closing (line foot with thrown weapons only
//! closes with the sword once within close_fire_m of a formed enemy facing it) is the attacker's. A
//! wall on a hold order does not leave its station for an enemy who is itself attacking: it throws
//! from where it stands and receives him there (William of Poitiers, Gesta Guillelmi II: the English
//! held the hill 'sine procursu' and answered with javelins, axes and stones). A body of fyrd (thrown
//! axes) holds; Norman foot come up the last metres to attack it.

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
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.hold_station_k = k;
    let wall = w.els.iter().position(|e| e.name.starts_with("Fyrd")).unwrap();
    let foot = w.els.iter().position(|e| e.name.starts_with("Norman")).unwrap();
    while w.t < 600.0 {
        w.step();
        let g = w.els[wall].obb().gap(&w.els[foot].obb());
        if g < w.tun.close_fire_m && !w.els[wall].melee_any {
            assert!(matches!(w.els[foot].mode, battlesim::world::Mode::Attack));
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
