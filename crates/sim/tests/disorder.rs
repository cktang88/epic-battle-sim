//! Micro test of Tuning::disorder_k: under nerve_state_k a steady body charged in front stands to
//! receive it (Hanson) only with the men in their ranks; the share out of order (1 - cohesion)
//! breaks with the attacker's share r (Plut. Pel. 23.2: the Spartans caught before they had closed
//! their line, 'moving confusedly among each other'; charge_nerve.md 3). A hoplite body standing
//! in its ranks is charged at the run by another; the same body held in disorder (cohesion 0.3).

const SCN: &str = r#"{
  "name": "Micro: a hoplite body charged in front, in order and in disorder",
  "libraries": ["ancient"], "era": "ancient", "start": "10:00", "duration_h": 0.2, "dt": 2,
  "map": {"width": 1000, "height": 1000, "cell": 20},
  "sides": [
    {"id": "a", "name": "Attackers", "retreat_bearing": 180},
    {"id": "b", "name": "Defenders", "retreat_bearing": 0}
  ],
  "oob": [
    {"id": "att", "name": "Attackers", "side": "a", "leader": {"name": "A", "skill": 0.5},
     "experience": 0.7, "motivation": 0.5, "rest": 1.0,
     "units": [{"type": "greek_hoplite", "count": 1, "men": 300, "name": "Charging hoplites", "line": [[470, 620], [530, 620]], "facing": 0, "formation": "hoplite_phalanx", "ranks": 8}],
     "initial": {"kind": "attack", "target": "def", "pace": "run", "immediate": true}},
    {"id": "def", "name": "Defenders", "side": "b", "leader": {"name": "D", "skill": 0.5},
     "units": [{"type": "greek_hoplite", "count": 1, "men": 400, "name": "Standing hoplites", "line": [[460, 420], [540, 420]], "facing": 180, "formation": "hoplite_phalanx", "ranks": 8}],
     "initial": {"kind": "hold", "immediate": true}}
  ]
}"#;

/// Seeds (of `n`) in which the defenders break before the charge's contact.
fn breaks(k: f32, coh: Option<f32>, n: u64) -> u32 {
    let mut count = 0;
    for seed in 1..=n {
        let sc = battlesim::scenario::Scenario::parse(SCN).unwrap();
        let mut w = battlesim::World::new(sc, Some(seed)).unwrap();
        w.tun.disorder_k = k;
        let d = w.els.iter().position(|e| e.name.starts_with("Standing")).unwrap();
        while w.t < 300.0 && w.els[d].contacts.is_empty() {
            if let Some(c) = coh {
                w.els[d].cohesion = c;
            }
            w.step();
        }
        if w.events.iter().any(|e| e.kind == "broke_before_contact") {
            count += 1;
        }
    }
    eprintln!("disorder_k {k}, cohesion {coh:?}: broke before contact in {count} of {n}");
    count
}

#[test]
fn a_disordered_front_does_not_stand_a_charge() {
    // in good order a steady front stands, with the switch or without
    assert_eq!(breaks(1.0, None, 8), 0);
    // held in disorder: old, it stands all the same; with the switch the men out of order break
    assert_eq!(breaks(0.0, Some(0.3), 8), 0);
    assert!(breaks(1.0, Some(0.3), 8) >= 1);
}
