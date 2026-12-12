//! Micro test of Tuning::axis_keep_k: a formed body of close-order foot attacking along its ordered
//! axis (bearing 0) does not wheel to follow a foe drawing away more than 45 deg off that axis; it
//! keeps its front on the axis (a change of front is by word of command, Asclepiodotus 10.1-4,
//! Arrian Tactica 21; Polybius 18.32.3-4). One hoplite block attacks; one enemy block stands 60 deg
//! off its axis, 70 m away, and is walked away from it at 2.5 m/s (faster than the attacker closes:
//! the switch reads the gap opening) each tick; a foe that stands is met with the switch on.

fn scenario() -> String {
    let unit = |name: &str, x: f32, y: f32, facing: f32| {
        format!(r#"{{"type":"greek_hoplite","count":1,"men":400,"name":"{name}","facing":{facing},"formation":"hoplite_phalanx","ranks":8,"at":[{x},{y}]}}"#)
    };
    let cmd = |id: &str, side: &str, u: String, init: &str| {
        format!(r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,"units":[{u}],"initial":{init}}}"#)
    };
    // the foe 60 deg right of north, 70 m out
    let (fx, fy) = (1000.0 + 70.0 * 60f32.to_radians().sin(), 1500.0 - 70.0 * 60f32.to_radians().cos());
    format!(
        r#"{{"name":"axis_keep micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{}],"checkpoints":[]}}"#,
        cmd("att", "a", unit("Attacker", 1000.0, 1500.0, 0.0), r#"{"kind":"attack","target":"foe","immediate":true}"#),
        cmd("foe", "b", unit("Foe", fx, fy, 240.0), r#"{"kind":"hold","immediate":true}"#),
    )
}

/// Largest turn of the attacker's facing off its axis over 60 s while the foe draws away at `speed`.
fn max_turn(axis_keep: f32, speed: f32) -> f32 {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.axis_keep_k = axis_keep;
    let a = w.els.iter().position(|e| e.name == "Attacker").unwrap();
    let f = w.els.iter().position(|e| e.name == "Foe").unwrap();
    let away = battlesim::geom::V2::new(60f32.to_radians().sin(), -60f32.to_radians().cos());
    let mut worst = 0.0f32;
    // the order is issued on the first tick (its axis toward the foe); then the axis is held at 0
    w.step();
    while w.t < 60.0 {
        w.els[a].axis = 0.0;
        w.step();
        // the foe gives ground straight away from the attacker
        let dt = 2.0;
        w.els[f].pos = w.els[f].pos + away * (speed * dt);
        w.els[f].vel = away * speed;
        let turn = battlesim::geom::wrap_angle(w.els[a].facing).abs().to_degrees();
        worst = worst.max(turn);
    }
    worst
}

#[test]
fn close_order_foot_keeps_its_axis() {
    let on = max_turn(1.0, 2.5);
    let off = max_turn(0.0, 2.5);
    let stand = max_turn(1.0, 0.0);
    eprintln!("foe drawing off at 2.5 m/s: axis_keep_k 1 max turn {on:.1} deg, 0 {off:.1} deg; foe standing, 1: {stand:.1} deg");
    // off (old): the body wheels to follow the foe (~60 deg)
    assert!(off > 50.0, "off: {off}");
    // on: it keeps its front on its axis (the few degrees are its first step before the foe draws off)
    assert!(on < 10.0, "on: {on}");
    // on, a foe standing is still met
    assert!(stand > 50.0, "standing: {stand}");
}

#[test]
fn a_blocked_step_does_not_turn_a_charge_back_to_the_ordered_axis() {
    use battlesim::world::Act;

    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    let a = w.els.iter().position(|e| e.name == "Attacker").unwrap();
    let f = w.els.iter().position(|e| e.name == "Foe").unwrap();
    w.advance(6.0);
    assert_eq!(w.els[a].charge, Some(f as u32));
    // The attacker has turned about to meet an enemy behind the ordered front.
    let toward = (w.els[f].pos - w.els[a].pos).norm();
    w.els[a].axis = (-toward).bearing();
    w.els[a].facing = toward.bearing();

    // A sidestep round a friend can open the gap even when the enemy stands
    // or advances. A receding enemy we are catching is also still in reach.
    for (own, foe) in [(-0.5, 0.0), (-0.5, -0.1), (0.8, 0.5)] {
        w.els[a].vel = toward * own;
        w.els[f].vel = toward * foe;
        w.step();
        let e = &w.els[a];
        assert_eq!((e.act, e.charge), (Act::Charging, Some(f as u32)), "own {own}, foe {foe}");
        assert!(battlesim::geom::V2::from_bearing(e.facing).dot(toward) > 0.0);
    }
    // A foe actually drawing away still releases the charge.
    w.els[a].vel = toward * 0.6;
    w.els[f].vel = toward * 1.2;
    w.step();
    assert_eq!((w.els[a].act, w.els[a].charge), (Act::Moving, None));
}

#[test]
fn a_charge_between_two_friends_reaches_melee_when_they_clear() {
    use battlesim::world::Act;

    // Local geometry of Cynoscephalae #138 at 09:30. The maniple faces
    // #18 behind its ordered front, with #137 and #139 blocking the way.
    let mut w = battlesim::World::from_json(r#"{
        "name":"blocked charge","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.1,"dt":2,
        "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
          {"id":"attack","name":"Attack","side":"a","doctrine":{"relief":true},
           "initial":{"kind":"attack","target":[1150,500],"style":"shock","immediate":true},
           "units":[{"type":"roman_legionary","men":119,"formation":"manipular","ranks":10,"facing":-177.4,"at":[1000,1000]}]},
          {"id":"friends","name":"Friends","side":"a","initial":{"kind":"hold","immediate":true},
           "units":[{"type":"roman_legionary","men":102,"formation":"manipular","ranks":10,"facing":-122.3,"at":[1008.8,1023]},
                    {"type":"roman_legionary","men":116,"formation":"manipular","ranks":10,"facing":152.2,"at":[985.5,1024.4]}]},
          {"id":"foe","name":"Foe","side":"b","initial":{"kind":"hold","immediate":true},
           "units":[{"type":"phalangite","men":444,"ranks":32,"facing":115.5,"at":[998.3,1048.7]}]}
        ]}"#).unwrap();
    let a = w.cmds[w.cmd_ix["attack"]].elements[0];
    let f = w.cmds[w.cmd_ix["foe"]].elements[0];
    let friends = w.cmds[w.cmd_ix["friends"]].elements.clone();
    w.rebuild_grid();
    w.perceive();
    let mut stepped_back = false;
    for _ in 0..8 {
        w.step();
        let (e, foe) = (&w.els[a], &w.els[f]);
        assert_eq!((e.act, e.charge), (Act::Charging, Some(f as u32)), "t={}", w.t);
        assert!(friends.iter().all(|&k| e.obb().gap(&w.els[k].obb()) > -0.5));
        stepped_back |= e.vel.dot((foe.pos - e.pos).norm()) < -0.2 && foe.vel.len() == 0.0;
    }
    assert!(stepped_back, "the fixture must exercise the obstructed step");
    for k in friends {
        w.els[k].present = false;
    }
    for _ in 0..15 {
        w.step();
        if w.els[a].act == Act::Melee && w.els[a].contacts.iter().any(|c| c.0 == f as u32) {
            return;
        }
    }
    panic!("the maniple never closed after the way opened");
}
