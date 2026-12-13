//! A short step during a single infantry exchange must not start a fresh charge.
//! Level 2 also measures the full lull from the last blows (Sabin, JRS 90, 2000, pp. 14-16).
use battlesim::world::{Act, EngState, Engagement, MState};
use battlesim::World;

const SCENE: &str = r#"{
  "name":"A line following up after a charge",
  "libraries":["ancient"], "era":"ancient", "start":"10:00", "duration_h":0.2, "dt":2,
  "map":{"width":1000,"height":1000,"cell":20},
  "sides":[{"id":"a","name":"Attackers","retreat_bearing":180},{"id":"b","name":"Defenders","retreat_bearing":0}],
  "oob":[
    {"id":"att","name":"Attackers","side":"a","leader":{"name":"A"},
     "units":[{"type":"greek_hoplite","count":1,"men":300,"name":"Attackers","line":[[470,620],[530,620]],"facing":0}],
     "initial":{"kind":"attack","target":"def","pace":"run","immediate":true}},
    {"id":"def","name":"Defenders","side":"b","leader":{"name":"D"},
     "units":[{"type":"greek_hoplite","count":2,"men":400,"name":"Defenders","line":[[350,420],[750,420]],"facing":180}],
     "initial":{"kind":"hold","immediate":true}}
  ]
}"#;

fn place(w: &mut World, gap: f32) {
    w.els[0].pos.x = w.els[1].pos.x;
    w.els[0].facing = 0.0;
    w.els[1].facing = std::f32::consts::PI;
    w.els[2].facing = std::f32::consts::PI;
    w.els[0].pos.y = w.els[1].pos.y + (w.els[0].depth + w.els[1].depth) * 0.5 + gap;
    w.rebuild_grid();
    w.perceive();
}

fn impact(level: f32) -> World {
    let scenario = battlesim::scenario::Scenario::parse(SCENE).unwrap();
    let mut w = World::new(scenario, Some(1)).unwrap();
    w.tun.recharge_k = level;
    w.tun.perceive_every = 1;
    w.step();
    place(&mut w, 1.0);
    w.els[0].act = Act::Charging;
    w.els[0].charge = Some(1);
    w.els[0].charge_decided = true;
    w.resolve_charges();
    assert_eq!(w.els[0].impact_tgt, 1);
    w
}

fn sustained_fight(level: f32) -> World {
    let mut w = impact(level);
    w.tun.bout_end_k = 0.0;
    let start = w.t;
    // Keep the same two fronts at hand contact for longer than a lull.
    while w.t - start <= w.tun.bout_lull_s {
        w.t += w.dt;
        w.tick += 1;
        place(&mut w, 1.0);
        assert_eq!(w.els[0].contacts[0].0, 1);
        w.melee_phase();
    }
    assert!(w.els[0].contact_w.iter().any(|&(j, _, width)| j == 1 && width > 0.0));
    w
}

fn follow_up(mut w: World, gap: f32, switch_enemy: bool) -> (Act, Option<u32>) {
    w.t += w.dt;
    w.tick += 1;
    place(&mut w, gap);
    if switch_enemy {
        let p = w.els[1].pos;
        w.els[1].pos = w.els[2].pos;
        w.els[2].pos = p;
        w.rebuild_grid();
        w.perceive();
    }
    assert!(w.els[0].contacts.is_empty());
    w.decide();
    (w.els[0].act, w.els[0].charge)
}

#[test]
fn a_short_step_does_not_restart_the_charge_after_sustained_melee() {
    assert_eq!(follow_up(sustained_fight(0.0), 3.0, false), (Act::Charging, Some(1)));
    for gap in [2.6, 3.0, 5.0] {
        assert_eq!(follow_up(sustained_fight(1.0), gap, false), (Act::Moving, None));
    }
    assert_eq!(follow_up(sustained_fight(1.0), 5.1, false), (Act::Charging, Some(1)));
    assert_eq!(follow_up(sustained_fight(2.0), 5.1, false), (Act::Moving, None));
}

#[test]
fn a_real_pause_or_a_different_opponent_allows_a_new_charge() {
    for level in [1.0, 2.0] {
        assert_eq!(follow_up(sustained_fight(level), 3.0, true), (Act::Charging, Some(2)));
        let mut w = sustained_fight(level);
        let away = w.tun.inf_charge_dist * 2.0;
        w.t += w.tun.bout_lull_s;
        w.tick += 1;
        place(&mut w, away);
        assert!(w.els[0].contacts.is_empty());
        w.melee_phase();
        assert!(w.els[0].contact_w.is_empty());
        assert_eq!(follow_up(w, 3.0, false), (Act::Charging, Some(1)));
    }
}

#[test]
fn an_expired_impact_timer_stays_expired_during_a_deliberate_lull() {
    for paused in [0, 1] {
        let mut w = sustained_fight(1.0);
        w.els[paused].lull_left = w.tun.bout_lull_s;
        assert_eq!(follow_up(w, 3.0, false), (Act::Charging, Some(1)));
    }
}

#[test]
fn standoff_and_flight_do_not_extend_the_rush() {
    for fleeing in [false, true] {
        let mut w = impact(2.0);
        let start = w.els[0].impact_t;
        if fleeing {
            w.els[1].state = MState::Routing;
        } else {
            w.tun.engage_k = 1.0;
            w.engagements.insert((0, 1), Engagement { state: EngState::Standoff, clash_s: 0.0, standoff_s: 0.0, surges: 0 });
        }
        w.t += w.dt;
        w.tick += 1;
        place(&mut w, 1.0);
        assert!(!w.els[0].contacts.is_empty());
        w.melee_phase();
        assert_eq!(w.els[0].impact_t, start);
    }
}
