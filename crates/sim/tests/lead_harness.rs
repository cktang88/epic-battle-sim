//! Micro test of Tuning::lead_harness_k: the leader-risk rule's armour factor (his armour against the
//! blow that wounds a man of his body, defeat_prob(pen, his) / defeat_prob(pen, theirs)) must reach
//! the hand-to-hand losses. Before, only apply_hit (missiles) set the blow's penetration, so a leader
//! in melee died at his men's rate whatever his harness. An earl commands one body of unmailed fyrd;
//! the king's housecarls (mail) stand in another command of the same army; Norman foot attack the fyrd.

const SCN: &str = r#"{
  "name": "Micro: an earl with his fyrd in melee, the housecarls elsewhere in his army",
  "libraries": ["medieval"], "era": "medieval", "start": "10:00", "duration_h": 0.5, "dt": 2,
  "map": {"width": 600, "height": 600, "cell": 20},
  "sides": [
    {"id": "en", "name": "English", "retreat_bearing": 0},
    {"id": "nm", "name": "Normans", "retreat_bearing": 180}
  ],
  "oob": [
    {"id": "english", "name": "English", "side": "en", "echelon": "army", "children": [
      {"id": "earl", "name": "Earl's wing", "side": "en", "leader": {"name": "Earl", "skill": 0.5, "leads_from_front": true},
       "units": [{"type": "fyrd", "count": 1, "men": 400, "name": "Fyrd", "line": [[250, 300], [350, 300]], "facing": 180, "formation": "shield_wall", "ranks": 8}],
       "initial": {"kind": "hold", "immediate": true}},
      {"id": "king", "name": "King's household", "side": "en", "leader": {"name": "King", "skill": 0.6},
       "units": [{"type": "huscarl", "count": 1, "men": 200, "name": "Housecarls", "line": [[450, 150], [520, 150]], "facing": 180, "formation": "shield_wall", "ranks": 8}],
       "initial": {"kind": "hold", "immediate": true}}
    ]},
    {"id": "norman", "name": "Normans", "side": "nm", "leader": {"name": "Count", "skill": 0.6},
     "units": [{"type": "norman_infantry", "count": 1, "men": 300, "name": "Norman foot", "line": [[250, 318], [350, 318]], "facing": 0, "formation": "deep_mass", "ranks": 4}],
     "initial": {"kind": "attack", "target": "earl", "immediate": true}}
  ]
}"#;

/// The armour factor for the earl with his fyrd on a melee loss once the Norman foot are in contact.
fn factor(k: f32) -> (f32, f32) {
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.lead_harness_k = k;
    let fyrd = w.els.iter().position(|e| e.name.starts_with("Fyrd")).unwrap();
    while w.els[fyrd].contacts.is_empty() && w.t < 900.0 {
        w.step();
    }
    assert!(!w.els[fyrd].contacts.is_empty(), "no contact");
    let ci = w.els[fyrd].cmd;
    assert_eq!(w.cmds[ci].leader.as_ref().unwrap().spec.name, "Earl");
    let melee = w.leader_armour(ci, fyrd, battlesim::combat::Cause::Melee);
    let pr = |u: &str| {
        let t = w.reg.unit_types.iter().find(|t| t.id == u).unwrap();
        ((t.protection.melee + 0.5 * t.protection.shield).min(0.97), t.melee_pen)
    };
    let (fyrd_p, _) = pr("fyrd");
    let (hus_p, _) = pr("huscarl");
    let (_, pen) = pr("norman_infantry");
    let want = battlesim::combat::defeat_prob(pen, hus_p) / battlesim::combat::defeat_prob(pen, fyrd_p);
    (melee, want)
}

#[test]
fn leader_armour_reaches_melee_losses() {
    let (f0, want) = factor(0.0);
    let (f1, _) = factor(1.0);
    let (f2, _) = factor(2.0);
    eprintln!("armour factor on a melee loss: k0 {f0:.3} k1 {f1:.3} k2 {f2:.3} (housecarl mail vs fyrd under the Norman blow: {want:.3})");
    // old: a melee loss carries no penetration, so his armour never counts
    assert_eq!(f0, 1.0);
    // 1: the blow's penetration is known, but his own command's best harness is the fyrd's
    assert_eq!(f1, 1.0);
    // 2: he wears the best harness of his army, the housecarls' mail
    assert!(want < 0.9, "the mail should matter: {want}");
    assert!((f2 - want).abs() < 1e-5, "k2 {f2} vs {want}");
}
