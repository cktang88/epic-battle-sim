//! Micro test of Tuning::sup_pass_k: a body on the attack march, halted behind a formed friend of
//! another command standing across its way (sup_hold_k), does not stand there for as long as that
//! friend holds its post: a line that will not go forward is passed, as the second line passes the
//! first (Règlement of 1 Aug 1791, titre V, 'passage des lignes'; Livy 8.8.9-12). A body of foot on
//! a hold order stands 120 m before a column of another command sent at a point 300 m beyond it.

const SCN: &str = r#"{
  "name": "Micro: an attack march blocked by another command's body on hold",
  "libraries": ["medieval"], "era": "medieval", "start": "10:00", "duration_h": 0.5, "dt": 2,
  "map": {"width": 800, "height": 800, "cell": 20},
  "sides": [
    {"id": "a", "name": "A", "retreat_bearing": 180},
    {"id": "b", "name": "B", "retreat_bearing": 0}
  ],
  "oob": [
    {"id": "post", "name": "Post", "side": "a", "leader": {"name": "Thegn", "skill": 0.5},
     "units": [{"type": "norman_infantry", "count": 1, "men": 400, "name": "Post foot", "line": [[330, 400], [470, 400]], "facing": 0, "formation": "deep_mass", "ranks": 4}],
     "initial": {"kind": "hold", "immediate": true}},
    {"id": "col", "name": "Column", "side": "a", "leader": {"name": "Count", "skill": 0.6},
     "units": [{"type": "norman_infantry", "count": 1, "men": 300, "name": "Column foot", "line": [[370, 520], [430, 520]], "facing": 0, "formation": "deep_mass", "ranks": 6}],
     "initial": {"kind": "attack", "target": [400, 200], "immediate": true}},
    {"id": "far", "name": "Far", "side": "b", "leader": {"name": "Far", "skill": 0.5},
     "units": [{"type": "fyrd", "count": 1, "men": 200, "name": "Far fyrd", "line": [[700, 60], [760, 60]], "facing": 180, "formation": "shield_wall", "ranks": 4}],
     "initial": {"kind": "hold", "immediate": true}}
  ]
}"#;

/// Seconds the column stood halted behind the post, and its final distance short of its point.
fn run(k: f32) -> (f32, f32) {
    let mut w = battlesim::World::from_json(SCN).unwrap();
    w.tun.sup_pass_k = k;
    let col = w.els.iter().position(|e| e.name.starts_with("Column")).unwrap();
    let mut held = 0.0;
    while w.t < 1200.0 {
        w.step();
        if w.els[col].sup_hold {
            held += w.dt;
        }
    }
    let p = w.els[col].pos;
    (held, p.dist(battlesim::geom::V2::new(400.0, 200.0)))
}

#[test]
fn an_attack_passes_a_line_that_holds() {
    let (h0, d0) = run(0.0);
    let (h1, d1) = run(1.0);
    eprintln!("sup_pass_k 0: held {h0:.0} s, {d0:.0} m short; 1: held {h1:.0} s, {d1:.0} m short");
    assert!(h0 > 600.0 && d0 > 150.0, "old: the column stands behind the holding friend");
    assert!(h1 < 120.0 && d1 < 50.0, "sup_pass_k: the column passes it and reaches its point");
}
