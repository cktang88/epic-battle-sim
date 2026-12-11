//! Micro test of Tuning::obj_next_k: a command whose objective is taken, with every enemy within its
//! commander's look already engaged with friends, goes to the nearest fight ("march to the guns": Soult
//! off the Pratzen onto the Allied left, Duffy, Austerlitz 1805, pp. 130-140) instead of standing on the
//! ground it took; a command with no commander of its own (a corps' guns) is sent on by the one above it.
//! A division stands on the empty point it was sent to; 500 m off a friend is at blows with the only enemy.

const SCN: &str = r#"{
  "name": "Micro: objective taken, the only enemy engaged with a friend",
  "libraries": ["medieval"], "era": "medieval", "start": "10:00", "duration_h": 0.75, "dt": 2,
  "map": {"width": 1200, "height": 1200, "cell": 20},
  "sides": [
    {"id": "a", "name": "A", "retreat_bearing": 180},
    {"id": "b", "name": "B", "retreat_bearing": 0}
  ],
  "oob": [
    {"id": "gen", "name": "General", "side": "a", "leader": {"name": "General", "skill": 0.6}, "children": [
      {"id": "div", "name": "Division", "leader": {"name": "Count", "skill": 0.6},
       "units": [{"type": "norman_infantry", "count": 1, "men": 400, "name": "Division foot", "line": [[260, 560], [340, 560]], "facing": 90, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": [300, 560], "immediate": true}},
      {"id": "guns", "name": "Leaderless",
       "units": [{"type": "norman_infantry", "count": 1, "men": 300, "name": "Leaderless foot", "line": [[260, 760], [340, 760]], "facing": 90, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": [300, 760], "immediate": true}},
      {"id": "fight", "name": "Fight", "leader": {"name": "Thegn", "skill": 0.5},
       "units": [{"type": "norman_infantry", "count": 1, "men": 600, "name": "Fight foot", "line": [[740, 560], [860, 560]], "facing": 180, "formation": "deep_mass", "ranks": 4}],
       "initial": {"kind": "attack", "target": "foe", "immediate": true}}
    ]},
    {"id": "foe", "name": "Foe", "side": "b", "leader": {"name": "Foe", "skill": 0.5},
     "units": [{"type": "fyrd", "count": 1, "men": 900, "name": "Foe fyrd", "line": [[720, 620], [880, 620]], "facing": 0, "formation": "shield_wall", "ranks": 4}],
     "initial": {"kind": "hold", "immediate": true}}
  ]
}"#;

/// Closest approach of the division and of the leaderless command to the foe, and whether the foe was
/// engaged with the friend when the division first went on.
fn run(k: f32) -> (f32, f32) {
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.obj_next_k = k;
    let div = w.els.iter().position(|e| e.name.starts_with("Division")).unwrap();
    let gun = w.els.iter().position(|e| e.name.starts_with("Leaderless")).unwrap();
    let foe = w.els.iter().position(|e| e.name.starts_with("Foe")).unwrap();
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    while w.t < 2400.0 {
        w.step();
        d1 = d1.min(w.els[div].pos.dist(w.els[foe].pos));
        d2 = d2.min(w.els[gun].pos.dist(w.els[foe].pos));
    }
    (d1, d2)
}

#[test]
fn a_command_on_a_taken_objective_marches_to_the_guns() {
    let (a0, b0) = run(0.0);
    let (a1, b1) = run(1.0);
    eprintln!("obj_next_k 0: division {a0:.0} m, leaderless {b0:.0} m; 1: division {a1:.0} m, leaderless {b1:.0} m");
    assert!(a0 > 400.0 && b0 > 400.0, "old: both stand on the ground they took");
    assert!(a1 < 150.0, "obj_next_k: the division goes to the fight");
    assert!(b1 < 150.0, "obj_next_k: the leaderless command is sent on by the general");
}
