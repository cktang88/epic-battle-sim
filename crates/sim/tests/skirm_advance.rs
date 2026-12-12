//! A screen sent out from behind a friendly line must reach its firing position.
//! Livy 30.33.3 and Polybius 15.9.9 describe the intervals used by light troops.
//! The layout and distances here isolate the path through or around a friendly line.
use battlesim::combat::Cause;
use battlesim::geom::{Obb, V2};
use battlesim::scenario::{OrderKind, OrderSpec, Scenario, Target};
use battlesim::world::Act;
use battlesim::World;
use serde_json::{json, Value};

fn fixture(line_x: f32, slingers: u32, hoplites: u32) -> Value {
    let command = |name: &str, side: &str, ty: &str, form: &str, ranks: u32, men: u32, at: [f32; 2]| {
        let initial = if name == "screen" {
            json!({"kind":"skirmish", "target":"vel", "immediate":true})
        } else {
            json!({"kind":"hold", "immediate":true})
        };
        json!({
            "id":name, "name":name, "side":side, "leader":{"name":format!("{name} leader"), "skill":0.6},
            "experience":0.6, "motivation":0.3, "rest":0.9, "initial":initial,
            "units":[{"type":ty, "count":1, "name":name, "men":men, "formation":form, "ranks":ranks,
                "at":at, "facing":if side == "a" { 0 } else { 180 }}]
        })
    };
    json!({
        "name":"Outward screen", "libraries":["ancient"], "era":"ancient", "start":"08:00", "duration_h":0.15, "dt":1,
        "map":{"width":2000, "height":2000, "cell":20},
        "sides":[{"id":"a", "name":"A", "retreat_bearing":180}, {"id":"b", "name":"B", "retreat_bearing":0}],
        "oob":[command("screen", "a", "balearic_slinger", "skirmish", 10, slingers, [1000.,1450.]),
               command("line", "a", "greek_hoplite", "hoplite_phalanx", 8, hoplites, [line_x,1325.]),
               command("vel", "b", "velites", "skirmish", 10, 400, [1000.,1000.])]
    })
}

fn world(spec: Value) -> World {
    let mut w = World::new(Scenario::parse(&spec.to_string()).unwrap(), Some(2)).unwrap();
    w.inv = Some(Default::default());
    w.tun.skirm_advance_k = 1.0;
    w
}

fn start() -> World {
    let mut w = world(fixture(1000., 120, 800));
    w.execute_orders();
    w.rebuild_grid();
    w.perceive();
    w
}

// Return the largest lateral excursion while checking progress and occupied ground.
fn check_advance(w: &mut World) -> f32 {
    let mut passed = false;
    let mut fired = false;
    let mut excursion = 0.0f32;
    let target = w.els.len() - 1;
    while !w.ended {
        w.step();
        let screen = &w.els[0];
        let cells = w.pieces(0);
        let centre = cells.iter().fold(V2::ZERO, |p, c| p + V2::new(c[0], c[1])) * (1.0 / cells.len() as f32);
        assert!(screen.obb().contains(centre), "at t={} screen separated from cells", w.t);
        let mut clear = true;
        for line in &w.els[1..target] {
            assert!(screen.obb().gap(&line.obb()) >= -0.25, "screen crossed its own line at t={}", w.t);
            clear &= cells.iter().all(|c| c[1] < line.pos.y - line.depth / 2.0);
        }
        passed |= clear;
        if screen.act == Act::Firing || w.els[target].men < w.els[target].men0 {
            assert!(passed, "fired before reaching the far side of the line");
            fired = true;
        }
        excursion = excursion.max((screen.pos.x - 1000.).abs());
    }
    assert!(passed && fired, "screen stalled behind a passable flank");
    assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
    excursion
}

#[test]
fn advance_stays_with_cells_and_gets_past_the_line() {
    for (x, n, m) in [
        (1000., 120, 800), (1200., 120, 800), (1000., 400, 400), (1000., 400, 800),
        (975., 120, 800), (1025., 120, 800), (985., 120, 1600), (1000., 120, 1600),
    ] {
        let excursion = check_advance(&mut world(fixture(x, n, m)));
        if x == 1200. {
            assert!(excursion < 1e-3, "unobstructed screen took a detour");
        }
    }
}

fn two_blocks(offset: f32) -> Value {
    let mut spec = fixture(1000. - offset, 120, 800);
    let units = spec["oob"][1]["units"].as_array_mut().unwrap();
    let mut second = units[0].clone();
    second["name"] = "second".into();
    second["at"][0] = (1000. + offset).into();
    units.push(second);
    spec
}

#[test]
fn screen_takes_a_clear_interval_or_rounds_a_closed_line() {
    // Two 90 m blocks either touching or leaving a 50 m gap for a 36 m screen.
    for offset in [45., 70.] {
        let excursion = check_advance(&mut world(two_blocks(offset)));
        if offset == 70. {
            assert!(excursion < 1e-3, "missed an open interval");
        } else {
            assert!(excursion > 90., "missed the flank");
        }
    }
}

#[test]
fn screen_passes_a_marching_friend() {
    let mut w = start();
    let order = OrderSpec { kind: OrderKind::Move, target: Some(Target::Pos([1000., 1150.])), ..Default::default() };
    w.set_order(w.els[1].cmd, order, true);
    w.execute_orders();
    check_advance(&mut w);
}

#[test]
fn screen_rounds_two_advancing_blocks_while_its_target_moves() {
    let mut spec = two_blocks(45.);
    spec["oob"][1]["initial"] = json!({"kind":"move","target":[1000,1230],"immediate":true,"facing":0});
    spec["oob"][2]["initial"] = json!({"kind":"move","target":[1070,940],"immediate":true});
    let mut w = world(spec);
    check_advance(&mut w);
    assert!(w.els[1].pos.y < 1250. && w.els[2].pos.y < 1250.);
    assert!(w.els[3].pos.x > 1050.);
}

#[test]
fn explicit_waypoints_take_precedence() {
    let mut w = start();
    let via = V2::new(1150., 1360.);
    let order = OrderSpec {
        kind: OrderKind::Skirmish, target: Some(Target::Named("vel".into())),
        via: vec![[via.x, via.y]], ..Default::default()
    };
    w.set_order(w.els[0].cmd, order, true);
    w.execute_orders();
    w.decide();
    assert_eq!(w.els[0].act, Act::Moving);
    assert_eq!(w.els[0].via.front(), Some(&via));
    for _ in 0..5 {
        w.step();
        assert!(w.els[0].route.is_empty());
    }
    assert!(w.els[0].pos.x > 1000.);
}

#[test]
fn ordered_retirement_replaces_outward_gates() {
    for kind in [OrderKind::Withdraw, OrderKind::LeaveField, OrderKind::Feint] {
        let mut w = start();
        w.decide();
        assert_eq!(w.els[0].route.len(), 2);
        let order = OrderSpec { kind, target: Some(Target::Pos([1000., 1800.])), ..Default::default() };
        w.set_order(w.els[0].cmd, order, true);
        w.execute_orders();
        let goal = w.els[0].goal;
        w.decide();
        for _ in 0..5 {
            w.step();
        }
        let e = &w.els[0];
        assert_eq!(e.goal, goal);
        assert!(e.route.is_empty() && e.via.is_empty());
        assert!(e.pos.y > 1450.);
    }
}

#[test]
fn relief_keeps_its_passage() {
    for i in [0, 1] {
        let mut w = start();
        w.els[i].phs.tail = true;
        assert!(w.relief_passing(i));
        w.decide();
        assert!(w.els[0].route.is_empty() && w.els[0].via.is_empty());
    }
}

#[test]
fn retirement_to_gate_drops_outward_route() {
    let mut w = start();
    w.decide();
    assert_eq!(w.els[0].route.len(), 2);
    let e = &mut w.els[0];
    let gate = V2::new(900., 1520.);
    e.skirm_back = Some(V2::new(900., 1600.));
    e.skirm_gate = Some(gate);
    e.act = Act::Evading;
    e.goal = gate;
    w.decide();
    for _ in 0..5 {
        w.step();
    }
    let e = &w.els[0];
    assert!(e.route.is_empty() && e.via.is_empty());
    assert_eq!(e.skirm_gate, Some(gate));
    assert_eq!(e.act, Act::Evading);
    assert!(e.pos.y > 1450.);
}

#[test]
fn moving_target_releases_an_obsolete_detour() {
    let mut w = start();
    w.decide();
    assert_eq!(w.els[0].route.len(), 2);
    // A tracking update can change the goal without issuing a new order.
    w.els[0].goal = V2::new(1400., 1450.);
    w.movement_phase();
    assert!(w.els[0].route.is_empty());
}

#[test]
fn a_blocked_waypoint_cannot_put_fire_ahead_of_the_men() {
    // An explicit waypoint through a closed line disables the detour. This
    // isolates the position used for firing when no route is available.
    for k in [0.0, 1.0] {
        let mut w = start();
        w.tun.skirm_advance_k = k;
        let via = V2::new(1000., 1150.);
        w.els[0].via.push_back(via);
        let mut fired = false;
        while w.t < 300.0 {
            w.step();
            fired |= w.els[0].act == Act::Firing;
            assert!(w.els[0].route.is_empty());
        }
        let e = &w.els[0];
        let cells = w.pieces(0);
        let line = &w.els[1];
        assert!(cells.iter().all(|p| p[1] > line.pos.y + line.depth / 2.0));
        let centre = cells.iter().fold(V2::ZERO, |p, c| p + V2::new(c[0], c[1])) * (1.0 / cells.len() as f32);
        if k > 0.0 {
            assert!(e.obb().contains(centre));
            assert_eq!(e.via.front(), Some(&via));
            assert!(!fired);
        } else {
            assert!(centre.y - e.pos.y > 200.0 && fired);
        }
    }
}

fn mounted_screen(line_x: f32) -> World {
    let mut spec = fixture(line_x, 500, 800);
    spec["oob"][0]["initial"]["kind"] = "attack".into();
    for (i, ty, form, men) in [(0usize, "numidian_cav", "cav_loose", 500), (2, "roman_cav", "cav_line", 530)] {
        let unit = &mut spec["oob"][i]["units"][0];
        unit["type"] = ty.into();
        unit["formation"] = form.into();
        unit["ranks"] = 18.into();
        unit["men"] = men.into();
    }
    let mut w = world(spec);
    w.tun.skirm_advance_k = 2.0;
    w
}

#[test]
fn a_mounted_screen_stopped_by_a_line_no_longer_looks_like_it_is_closing() {
    let mut w = mounted_screen(1000.);
    // Isolate velocity from visibility, and refresh perception on every tick.
    w.tun.screen_k = 0.;
    w.tun.perceive_every = 1;
    for _ in 0..25 {
        w.step();
    }
    assert!(w.els[2].threat_cav < 600., "the approaching riders should be noticed");
    for _ in 25..200 {
        w.step();
    }
    let e = &w.els[0];
    assert!(e.charge.is_none());
    assert!((120.0..600.0).contains(&e.obb().gap(&w.els[2].obb())));
    assert_ne!(e.ph.causes & (battlesim::phys::Cause::Lattice as u32), 0);
    let net = e.pos - e.ph.p0;
    assert!(net.len() < 0.05);
    assert!((e.vel * w.dt).dist(net) < 1e-3, "reported {:?}, moved {:?}", e.vel, net);
    w.rebuild_grid();
    w.perceive();
    assert!(w.els[2].threat_cav >= 600., "the blocked riders still appear to approach");
    // At exactly the same positions a real approach must still be visible.
    w.els[0].vel = (w.els[2].pos - w.els[0].pos).norm();
    w.perceive();
    assert!(w.els[2].threat_cav < 600.);
}

#[test]
fn mounted_screen_throws_only_from_reachable_ground() {
    let cell = |p: &[f32; 5]| Obb::new(V2::new(p[0], p[1]), p[2], p[3], p[4]);
    for (line_x, blocked) in [(1000., true), (1200., false)] {
        let mut w = mounted_screen(line_x);
        let target_side = w.els[2].side as usize;
        let range = w.max_range(0);
        let mut threw = false;
        for _ in 0..300 {
            // Fire precedes movement. Javelin horse can throw while Moving
            // or Evading without ever showing Act::Firing.
            let riders = w.pieces(0);
            let target = w.pieces(2);
            let centre = riders.iter().fold(V2::ZERO, |p, c| p + cell(c).c) * (1.0 / riders.len() as f32);
            assert!(w.els[0].obb().contains(centre), "mounted screen left its riders at t={}", w.t);
            let ammo = w.els[0].ammo[0];
            w.step();
            if w.els[0].ammo[0] < ammo {
                assert!(riders.iter().any(|a| target.iter().any(|b| cell(a).gap(&cell(b)) <= range)),
                    "threw beyond the riders' reach at t={}", w.t);
                threw = true;
            }
        }
        assert_eq!(threw, !blocked);
        assert_eq!(w.cas_cause[target_side][Cause::Fire as usize] > 0., !blocked);
        assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
    }
}

#[test]
fn retirement_clears_a_reserve_on_the_way_to_the_reforming_point() {
    for separation in [None, Some(25.), Some(32.), Some(40.), Some(60.), Some(90.)] {
        let mut spec = fixture(1000., 120, 800);
        spec["oob"][0]["units"][0]["at"][1] = 1275.into();
        spec["oob"][2]["units"][0] = json!({
            "type":"greek_hoplite", "name":"foe", "men":800, "count":1,
            "facing":180, "formation":"hoplite_phalanx", "ranks":8, "at":[1000,1215]
        });
        if let Some(offset) = separation {
            let mut reserve = spec["oob"][1]["units"][0].clone();
            reserve["name"] = "reserve".into();
            reserve["at"][1] = (1325. + offset).into();
            reserve["men"] = 2400.into();
            spec["oob"][1]["units"].as_array_mut().unwrap().push(reserve);
        }
        let mut w = world(spec);
        let mut evaded = false;
        while w.t < 150. {
            w.step();
            let e = &w.els[0];
            let cells = w.pieces(0);
            let centre = cells.iter().fold(V2::ZERO, |p, c| p + V2::new(c[0], c[1])) * (1.0 / cells.len() as f32);
            assert!(e.obb().contains(centre), "at t={} screen separated from its men", w.t);
            evaded |= e.act == Act::Evading;
            assert_ne!(e.act, Act::Melee);
            if e.act == Act::Idle {
                assert!(cells.iter().all(|p| p[1] > 1329.));
            }
        }
        let e = &w.els[0];
        assert!(evaded);
        assert_eq!(e.act, Act::Idle);
        assert!(e.skirm_gate.is_none());
        assert!(e.skirm_back.is_some());
        assert!(e.pos.dist(e.goal) < 3.);
        assert!(w.els[1..w.els.len() - 1].iter().all(|line| e.obb().gap(&line.obb()) >= -0.25));
        // A reserve well behind the re-forming ground cannot force the long detour.
        let near = separation.is_some_and(|offset| offset <= 60.);
        assert_eq!((e.pos.x - 1000.).abs() > 100., near);
        assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
    }
}

fn closing_reserve(offset: f32, n: u32) -> World {
    let mut spec = fixture(1000., n, 800);
    spec["oob"][0]["units"][0]["at"][1] = 1275.into();
    spec["oob"][2]["units"][0] = json!({
        "type":"greek_hoplite", "name":"foe", "men":800, "count":1,
        "facing":180, "formation":"hoplite_phalanx", "ranks":8, "at":[1000,1215]
    });
    let mut reserve = spec["oob"][1].clone();
    reserve["name"] = "reserve".into();
    reserve["id"] = "reserve".into();
    reserve["units"][0]["name"] = "rear".into();
    reserve["units"][0]["men"] = 2400.into();
    reserve["units"][0]["at"][1] = (1325. + offset).into();
    reserve["initial"] = json!({"kind":"move","target":[1000,1350],"immediate":true,"facing":0});
    spec["oob"].as_array_mut().unwrap().push(reserve);
    world(spec)
}

#[test]
fn a_moving_reserve_can_close_the_file_after_the_screen_picks_its_gate() {
    // The screen clears the first 90 m line. A 270 m reserve moves north
    // from beyond the re-forming point and closes that initial route.
    for (offset, men) in [(80., 120), (90., 120), (105., 120), (80., 400), (130., 120)] {
        let mut w = closing_reserve(offset, men);
        w.step();
        let first = w.els[0].skirm_back.unwrap();
        assert!(first.x < 1120.);
        let mut passed = false;
        let mut changed = false;
        while w.t < 240. && w.els[0].act != Act::Idle {
            w.step();
            let e = &w.els[0];
            if e.skirm_gate.is_none() {
                passed = true;
            }
            if e.skirm_back != Some(first) {
                assert!(passed);
                changed = true;
            }
            let cells = w.pieces(0);
            let centre = cells.iter().fold(V2::ZERO, |p, c| p + V2::new(c[0], c[1])) * (1.0 / cells.len() as f32);
            assert!(e.obb().contains(centre));
            if passed {
                assert!(e.contacts.is_empty());
            }
            assert!(w.els[1].pos.dist(V2::new(1000., 1325.)) < 0.01);
            assert!((w.els[3].pos.x - 1000.).abs() < 0.01);
        }
        // At 130 m the reserve is late. The original file stays open until the screen re-forms.
        assert_eq!(changed, offset < 130.);
        let e = &w.els[0];
        assert_eq!(e.act, Act::Idle);
        assert!(e.pos.dist(e.goal) < 3.);
        assert!(e.obb().gap(&w.els[3].obb()) >= -0.25 || !changed);
        assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
        assert_eq!(w.inv.as_ref().unwrap().friend_xcross, 0);
    }
}

#[test]
fn a_blocked_screen_cannot_replan_through_a_pin_an_enemy_or_relief() {
    for case in ["clear", "off", "pin", "flank", "screen relief", "reserve relief", "waiting", "progress", "turn", "withdraw"] {
        let mut w = closing_reserve(80., 120);
        while w.t < 56. { w.step(); }
        let e = &w.els[0];
        let first = e.skirm_back;
        assert!(first.is_some() && e.skirm_gate.is_none() && e.act == Act::Evading);
        let centre = e.pos;
        match case {
            "off" => w.tun.skirm_advance_k = 0.0,
            // The enemy closes from the left or stands across the alternative flank.
            "pin" => {
                w.els[2].facing = std::f32::consts::PI;
                w.els[2].pos = centre - V2::new(63.5, 0.);
            }
            "flank" => {
                w.els[2].facing = std::f32::consts::PI;
                w.els[2].pos = centre + V2::new(100., 0.);
            }
            "screen relief" => w.els[0].phs.tail = true,
            "reserve relief" => w.els[3].phs.tail = true,
            "withdraw" => {
                let order = OrderSpec { kind: OrderKind::Withdraw, target: Some(Target::Pos([1000., 1800.])), ..Default::default() };
                w.set_order(w.els[0].cmd, order, true);
                w.execute_orders();
            }
            _ => {}
        }
        w.rebuild_grid();
        w.perceive();
        assert_eq!(w.els[0].contacts.is_empty(), case != "pin", "{case}");
        // Compare a stationary attempted march with waiting and real progress.
        w.els[0].phs.last_march = case != "waiting";
        w.els[0].phs.last_net = match case {
            "progress" => V2::new(0., 1.),
            "turn" => V2::new(1., 0.),
            _ => V2::ZERO,
        };
        w.decide();
        let e = &w.els[0];
        if case == "clear" {
            assert!(e.skirm_gate.is_some());
            assert_ne!(e.skirm_back, first);
        } else if case == "withdraw" {
            assert!(e.skirm_gate.is_none() && e.skirm_back.is_none());
            assert_eq!(e.act, Act::Moving);
        } else {
            assert!(e.skirm_gate.is_none(), "{case}");
            assert_eq!(e.skirm_back, first, "{case}");
        }
    }
}
