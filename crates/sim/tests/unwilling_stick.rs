//! Micro test of Tuning::unwilling_stick_k: a body without the will to close (unwilling_k:
//! motivation < 0, will_to_close < 1 against a steady enemy) under an attack order on a named enemy
//! goes where it is sent and takes up no other enemy on its way unless that enemy is upon it
//! (Hdt. 9.67; Xen. Hell. 6.4.15; Paus. 9.13.9). Allied hoplites without heart for the fight are sent
//! against a far line; a steady enemy line stands off their flank, nearer, not coming on.

const SCN: &str = r#"{
  "name": "Micro: unwilling allies sent at a far enemy, a nearer steady enemy beside their path",
  "libraries": ["ancient"], "era": "ancient", "start": "10:00", "duration_h": 0.5, "dt": 2,
  "map": {"width": 1200, "height": 1200, "cell": 20},
  "sides": [
    {"id": "a", "name": "Allies", "retreat_bearing": 180},
    {"id": "b", "name": "Enemy", "retreat_bearing": 0}
  ],
  "oob": [
    {"id": "allies", "name": "Allies", "side": "a", "leader": {"name": "Strategos", "skill": 0.5},
     "experience": 0.5, "motivation": -0.6, "rest": 0.8,
     "units": [{"type": "greek_hoplite", "count": 1, "men": 400, "name": "Allied hoplites", "line": [[400, 700], [450, 700]], "facing": 0, "formation": "hoplite_phalanx", "ranks": 8}],
     "initial": {"kind": "attack", "target": "far", "immediate": true}},
    {"id": "far", "name": "Far line", "side": "b", "leader": {"name": "Far", "skill": 0.5},
     "units": [{"type": "greek_hoplite", "count": 1, "men": 400, "name": "Far hoplites", "line": [[400, 300], [450, 300]], "facing": 180, "formation": "hoplite_phalanx", "ranks": 8}],
     "initial": {"kind": "hold", "immediate": true}},
    {"id": "near", "name": "Near line", "side": "b", "leader": {"name": "Near", "skill": 0.5},
     "units": [{"type": "greek_hoplite", "count": 1, "men": 400, "name": "Near hoplites", "line": [[520, 620], [570, 620]], "facing": 270, "formation": "hoplite_phalanx", "ranks": 8}],
     "initial": {"kind": "hold", "immediate": true}}
  ]
}"#;

/// Which enemy the allies came to blows with first in ten minutes ("Near", "Far" or "-"), and their
/// closest gap to the near line.
fn taken_up(k: f32) -> (String, f32) {
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.unwilling_stick_k = k;
    let a = w.els.iter().position(|e| e.name.starts_with("Allied")).unwrap();
    let near = w.els.iter().position(|e| e.name.starts_with("Near")).unwrap();
    let mut gmin = f32::MAX;
    while w.t < 900.0 {
        w.step();
        gmin = gmin.min(w.els[a].obb().gap(&w.els[near].obb()));
        if let Some(c) = w.els[a].contacts.first() {
            let n = w.els[c.0 as usize].name.clone();
            eprintln!("unwilling_stick_k {k}: first contact {n} at t {:.0}, closest gap to the near line {gmin:.1}", w.t);
            return (n.split(' ').next().unwrap().to_string(), gmin);
        }
    }
    eprintln!("unwilling_stick_k {k}: no contact, closest gap to the near line {gmin:.1}");
    ("-".into(), gmin)
}

#[test]
fn unwilling_men_go_where_they_are_sent() {
    let (old, g_old) = taken_up(0.0);
    let (new, g_new) = taken_up(1.0);
    // old: the nearer enemy within reach is taken up instead (they turn onto it and stand off it,
    // without the heart to close: unwilling_k's falter), and the ordered enemy is never reached
    assert!(old != "Far" && g_old < 40.0, "old: {old}, gap to the near line {g_old}");
    // unwilling_stick_k: they go where they are sent
    assert_eq!(new, "Far");
    assert!(g_new > 60.0, "kept off the near line: {g_new}");
}
