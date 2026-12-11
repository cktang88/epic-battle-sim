//! Flight on open ground. The rider starts with the rest and unit type of
//! Zama's Numidian allies (Polybius 15.6.2). Gaits follow horses.md §§1, 7.
use battlesim::{geom::V2, world::{Act, MState}, World};

fn field(unit: &str, enemy_y: f32, k: f32) -> World {
    let src = format!(r#"{{
      "name":"Wind","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
      "map":{{"width":2000,"height":3000,"cell":20,"base":"grass"}},
      "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
      "oob":[{{"id":"body","name":"Body","side":"a","leader":{{"name":"A","skill":0.6}},"rest":0.3,
               "units":[{{"type":"{unit}","count":1,"men":330,"facing":180,"at":[1000,1500]}}],
               "initial":{{"kind":"hold","immediate":true}}}},
             {{"id":"foe","name":"Foe","side":"b","leader":{{"name":"B","skill":0.6}},
               "units":[{{"type":"greek_hoplite","count":1,"men":400,"facing":180,"at":[1000,{enemy_y}]}}],
               "initial":{{"kind":"hold","immediate":true}}}}],
      "checkpoints":[]}}"#);
    let mut w = World::from_json(&src).unwrap();
    w.tun.flight_wind_k = k;
    w
}

fn rout(w: &mut World, age: f32) {
    let e = &mut w.els[0];
    e.state = MState::Routing;
    e.morale = 0.05;
    e.rout_t = w.t - age;
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-5, "{actual} vs {expected}");
}

#[test]
fn mounted_fugitives_walk_once_clear() {
    for k in [0.0, 1.0] {
        let mut w = field("numidian_cav", 1000.0, k);
        rout(&mut w, 130.0);
        let e = &w.els[0];
        let walk = w.reg.unit_types[e.ut].walk * w.reg.formations[e.form].speed * (1.0 - 0.5 * e.fatigue);
        w.step();
        let e = &w.els[0];
        assert!(e.state.fleeing());
        close(e.vel.y, walk);
        close(e.blown, 0.0);
    }
}

#[test]
fn mounted_flight_at_a_canter_uses_canter_wind() {
    for (k, rate) in [(0.0, 1.0), (1.0, 0.25)] {
        let mut w = field("numidian_cav", 1400.0, k);
        rout(&mut w, 0.0);
        w.step();
        let e = &w.els[0];
        assert!((4.4..6.0).contains(&e.vel.y));
        close(e.blown, rate * w.dt / w.tun.gallop_blow_s);
    }
}

#[test]
fn a_blown_mount_recovers_while_fleeing_at_a_trot() {
    let mut w = field("numidian_cav", 1400.0, 1.0);
    rout(&mut w, 0.0);
    w.els[0].blown = 0.85;
    // A fast preceding step allows no recovery yet. This step is capped.
    w.els[0].vel = V2::new(0.0, 5.0);
    w.step();
    close(w.els[0].vel.y, 1.9 * 1.6);
    close(w.els[0].blown, 0.85);
    w.step();
    close(w.els[0].vel.y, 1.9 * 1.6);
    close(w.els[0].blown, 0.85 - w.dt / w.tun.blown_recover_s);
}

#[test]
fn charges_evasion_and_foot_flight_keep_their_rates() {
    let mut foot = None;
    for k in [0.0, 1.0] {
        for (unit, act, enemy_y, rate) in [("numidian_cav", Act::Charging, 1600.0, 1.0), ("horse_archer", Act::Evading, 1400.0, 0.25)] {
            let mut w = field(unit, enemy_y, k);
            w.step(); // initialize physical limits while holding
            w.rebuild_grid();
            let e = &mut w.els[0];
            e.act = act;
            e.charge = (act == Act::Charging).then_some(1);
            e.goal = V2::new(1000.0, 2000.0);
            w.movement_phase();
            let e = &w.els[0];
            if act == Act::Charging {
                assert!(e.vel.y > 7.5);
            } else {
                close(e.vel.y, 6.0);
            }
            close(e.blown, rate * w.dt / w.tun.gallop_blow_s);
        }
        let mut w = field("greek_hoplite", 1400.0, k);
        rout(&mut w, 0.0);
        w.step();
        let e = &w.els[0];
        assert!(e.vel.y > 0.0);
        close(e.blown, 0.0);
        close(e.vel.y, *foot.get_or_insert(e.vel.y));
    }
}
