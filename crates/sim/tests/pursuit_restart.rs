//! Cannae, 10:09. Cavalry approaching a waypoint to the south
//! see a fugitive to the north beside a still-formed enemy.
use battlesim::{
    geom::V2,
    scenario::{OrderKind, OrderSpec, Target},
    world::{Act, MState},
    World,
};

fn pursuit() -> World {
    let mut w = World::from_json(r#"{
        "name":"Recall", "libraries":["ancient"], "era":"ancient", "dt":2,
        "start":"10:09", "duration_h":0.25, "map":{"width":3000,"height":1600,"cell":10},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
          {"id":"horse","name":"Horse","side":"a",
           "units":[{"type":"carthaginian_heavy_cav","men":500,"formation":"cav_line",
                     "at":[2494,236],"facing":182.5,"ranks":18}]},
          {"id":"routed","name":"Fugitive","side":"b",
           "units":[{"type":"roman_legionary","men":308,"formation":"manipular",
                     "at":[2501.2,118.1],"facing":337.5,"ranks":32}]},
          {"id":"rom_inf_c","name":"Fresh line","side":"b",
           "units":[{"type":"roman_legionary","men":517,"formation":"manipular",
                     "at":[2530.8,120.1],"facing":359.8,"ranks":32}]}
        ]
    }"#).unwrap();
    let c = w.els[0].cmd;
    w.set_order(c, OrderSpec {
        kind: OrderKind::Attack,
        target: Some(Target::Named("rom_inf_c".into())),
        via: vec![[2486., 703.]],
        ..Default::default()
    }, true);
    w.execute_orders();
    w.cmds[c].rear_route = true;
    w.sides[0].pursuing = true;
    w.sides[1].broken = true;
    w.els[0].cohesion = 0.36;
    w.els[0].fatigue = 0.05;
    w.els[1].state = MState::Routing;
    w.els[1].morale = 0.;
    w.els[1].act = Act::Fleeing;
    w.els[2].cohesion = 0.94;
    w.els[2].morale = 0.71;
    w
}

fn decide(w: &mut World) {
    // These isolated phases need the same displacement budget as the
    // start of a tick, including when we have shifted the standing line.
    for e in &mut w.els {
        e.ph.p0 = e.pos;
        e.ph.cap = -1.;
    }
    w.rebuild_grid();
    w.perceive();
    w.decide();
}

fn gap(w: &World) -> f32 {
    w.els[0].obb().gap(&w.els[2].obb())
}

#[test]
fn an_opening_stride_into_the_check_zone_is_refused() {
    let mut w = pursuit();
    assert!((60.0..64.0).contains(&gap(&w)), "gap {}", gap(&w));
    decide(&mut w);
    assert_ne!(w.els[0].act, Act::Pursuing);
    assert!(!w.els[0].army_pursuit);
    assert_ne!(w.els[0].charge, Some(1));
    // An idle rider is free to resume as soon as the line gives ground.
    // Clear any charge under the standing Attack order, which would
    // otherwise rightly take priority. Keep the quarry, time and bearing.
    w.els[0].charge = None;
    w.els[0].act = Act::Idle;
    w.els[2].pos.y -= 6.;
    decide(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);
    assert_eq!(w.els[0].charge, Some(1));
    assert!(w.els[0].army_pursuit);
    let before = gap(&w);
    w.movement_phase();
    assert!((60.0..before).contains(&gap(&w)));
}

#[test]
fn without_the_gate_the_first_stride_forces_an_immediate_recall() {
    let mut w = pursuit();
    w.tun.pursuit_gate_k = 0.;
    decide(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);
    w.movement_phase();
    assert!(gap(&w) < 60., "gap {}", gap(&w));
    decide(&mut w);
    assert_ne!(w.els[0].act, Act::Pursuing);
    assert!(!w.els[0].army_pursuit);
}

#[test]
fn an_opening_stride_away_from_the_line_can_start_at_the_same_distance() {
    let mut w = pursuit();
    w.els[1].pos = V2::new(2490., 355.);
    decide(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);
    assert_eq!(w.els[0].charge, Some(1));
}

#[test]
fn voluntary_pursuit_cannot_bypass_the_same_check() {
    for army in [false, true] {
        let mut w = pursuit();
        w.sides[0].pursuing = army;
        // This seed accepts the voluntary pursuit. Bring the fugitive close
        // enough for perception to offer it as the nearest enemy.
        w.seed = 16;
        w.els[1].pos = V2::new(2492., 150.);
        w.els[0].pursue_ok = true;
        decide(&mut w);
        assert_eq!(w.els[0].nearest_enemy.map(|x| x.0), Some(1));
        assert_ne!(w.els[0].act, Act::Pursuing);

        // Same decision and roll, but the standing line has lost cohesion.
        w.els[0].charge = None;
        w.els[0].act = Act::Idle;
        w.els[2].cohesion = 0.5;
        decide(&mut w);
        assert_eq!(w.els[0].act, Act::Pursuing);
        assert_eq!(w.els[0].charge, Some(1));
        assert_eq!(w.els[0].army_pursuit, army);
    }
}

#[test]
fn allowance_depends_on_the_stride_and_only_applies_to_a_new_chase() {
    let mut w = pursuit();
    // The about-face above fits. A straight gallop from the same
    // footprint crosses the limit. The standing line is also across
    // a spatial grid boundary (y=120), so its centre alone is too far
    // away for a search that forgets the cavalry's own footprint.
    w.els[2].pos.y -= 6.;
    w.els[0].facing = 2.5f32.to_radians();
    decide(&mut w);
    assert_ne!(w.els[0].act, Act::Pursuing);

    // A pursuit already under way still checks at the usual distance.
    w.els[0].act = Act::Pursuing;
    w.els[0].charge = Some(1);
    w.els[0].army_pursuit = true;
    w.els[0].pursue_origin = w.els[0].pos;
    decide(&mut w);
    assert_eq!(w.els[0].act, Act::Pursuing);
    w.movement_phase();
    assert!(gap(&w) < 60., "gap {}", gap(&w));
    decide(&mut w);
    assert_ne!(w.els[0].act, Act::Pursuing);
}

fn bolting_elephant(army: bool) -> World {
    let mut w = World::from_json(r#"{
        "name":"Bolting elephant","libraries":["ancient"],"era":"ancient","dt":2,
        "start":"07:00","duration_h":0.1,"map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"horse","name":"Horse","side":"a","initial":{"kind":"hold","immediate":true},
             "units":[{"type":"roman_cav","men":300,"formation":"cav_line","ranks":6,"at":[900,900],"facing":180}]},
            {"id":"beasts","name":"Beasts","side":"b",
             "units":[{"type":"african_elephant","men":12,"formation":"elephant_line","at":[900,950],"facing":180}]},
            {"id":"foot","name":"Foot","side":"b",
             "units":[{"type":"greek_hoplite","men":300,"ranks":8,"at":[1000,1050],"facing":180}]}
        ]
    }"#).unwrap();
    w.execute_orders();
    // Same pursuit roll as voluntary_pursuit_cannot_bypass_the_same_check.
    w.seed = 16;
    w.sides[0].pursuing = army;
    w.sides[1].broken = army;
    w.els[0].pursue_ok = true;
    // A rampage uses Routing for morale but can still trample pursuers.
    w.els[1].state = MState::Routing;
    w.els[1].act = Act::Rampage;
    w
}

#[test]
fn a_bolting_elephant_does_not_draw_horse_out_of_line() {
    for army in [false, true] {
        for shun in [0., 100.] {
            let mut w = bolting_elephant(army);
            w.tun.cav_shun_eleph = shun;
            decide(&mut w);
            assert_eq!(w.els[0].nearest_enemy.unwrap().0, 1);
            assert_eq!(w.els[0].act == Act::Pursuing, shun == 0., "army={army}, shun={shun}");
            assert_eq!(w.els[0].charge == Some(1), shun == 0.);
            assert_eq!(w.els[0].army_pursuit, army && shun == 0.);
        }
    }
}

#[test]
fn pursuing_horse_do_not_switch_to_a_nearer_bolting_elephant() {
    for shun in [0., 100.] {
        let mut w = bolting_elephant(true);
        w.tun.cav_shun_eleph = 100.;
        w.els[2].state = MState::Routing;
        w.els[2].act = Act::Fleeing;
        // The army pursuit can choose the more distant foot.
        decide(&mut w);
        assert!(w.els[0].army_pursuit);
        assert_eq!(w.els[0].charge, Some(2));

        // Once under way, the chase has its own nearest-fugitive check.
        w.tun.cav_shun_eleph = shun;
        decide(&mut w);
        assert_eq!(w.els[0].nearest_enemy.unwrap().0, 1);
        assert_eq!(w.els[0].act, Act::Pursuing);
        assert_eq!(w.els[0].charge, Some(if shun == 0. { 1 } else { 2 }));

        // Losing the original quarry must not restart pursuit of the beast.
        w.els[2].state = MState::Gone;
        decide(&mut w);
        assert_eq!(w.els[0].act == Act::Pursuing, shun == 0.);
        assert_eq!(w.els[0].army_pursuit, shun == 0.);
        assert_eq!(w.els[0].charge, if shun == 0. { Some(1) } else { None });
    }
}
