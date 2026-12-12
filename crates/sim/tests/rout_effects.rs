//! A real rout shocks nearby friends once, however the flight began.
use battlesim::{
    geom::V2,
    world::{Act, MState, Mode},
    World,
};
use serde_json::json;

const FOE: usize = 0;
const FRONT: usize = 1;
const WITNESS: usize = 2;

fn encounter(mounted: bool, gap: f32) -> World {
    let (foe, front, ranks) = if mounted {
        ("carthaginian_heavy_cav", "greek_cav", 4)
    } else {
        ("greek_hoplite", "spartan_hoplite", 8)
    };
    let scene = json!({
        "name":"Rout in sight of a friend", "libraries":["ancient"], "era":"ancient",
        "start":"09:00", "duration_h":1, "dt":2, "map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"a1","name":"Opponents","side":"a","units":[
                {"type":foe,"men":300,"ranks":ranks,"at":[800,800],"facing":0}]},
            {"id":"b1","name":"Line","side":"b","units":[
                {"type":front,"men":200,"ranks":ranks,"at":[800,750],"facing":180},
                {"type":"greek_hoplite","men":600,"ranks":8,"at":[920,750],"facing":180}]}
        ]
    });
    let mut w = World::from_json(&scene.to_string()).unwrap();
    w.seed = 3;
    w.tun.perceive_every = 1;
    // Isolate the one-time shock from the continuing sight of fugitives.
    w.tun.m_contagion = 0.0;
    w.els[FRONT].pos.y = w.els[FOE].pos.y - 0.5 * (w.els[FOE].depth + w.els[FRONT].depth) - gap;
    w.els[FRONT].state = MState::Wavering;
    w.els[FRONT].morale = 0.15;
    w.els[FRONT].cohesion = 0.3;
    w.rebuild_grid();
    w.perceive();
    w
}

fn check_single_shock(w: &mut World, cause: &str) {
    let before = w.els[WITNESS].morale;
    w.morale_phase();
    let hit = w.els[WITNESS].mdrain_acc[4];
    assert!(hit > 0.0 && w.els[WITNESS].morale < before);
    assert!(w.els[FRONT].routed_once && !w.els[FRONT].feigning);
    w.t += w.dt;
    w.tick += 1;
    w.morale_phase();
    assert_eq!(w.els[WITNESS].mdrain_acc[4], hit);
    assert_eq!(w.els[FRONT].routs, 1);
    let events: Vec<_> = w
        .events
        .iter()
        .filter(|e| {
            e.el == FRONT as i32 && matches!(e.kind.as_str(), "broke_before_contact" | "cav_gives_way" | "rout")
        })
        .map(|e| e.kind.as_str())
        .collect();
    assert_eq!(events, [cause]);
}

#[test]
fn a_charge_breaks_an_elite_body_without_a_contact_blow() {
    // Outside the 2.5 m contact distance but inside collapse_files' 5 m search.
    let mut w = encounter(false, 3.0);
    assert!(w.els[FRONT].contacts.is_empty());
    w.els[FOE].act = Act::Charging;
    w.els[FOE].charge = Some(FRONT as u32);
    w.els[FOE].vel = V2::new(0.0, -3.0);
    w.tun.break_before_k = 4.0;
    w.resolve_charges();
    assert_eq!(w.els[FRONT].state, MState::Routing);
    check_single_shock(&mut w, "broke_before_contact");
    assert_eq!(w.els[FRONT].men, w.els[FRONT].men0);
    // One visible elite body contributes one distance-weighted, doubled shock.
    let (front, witness) = (&w.els[FRONT], &w.els[WITNESS]);
    let weight = front.men * (1.0 - front.obb().gap(&witness.obb()) / w.tun.m_contagion_r);
    let share = weight / (witness.men + weight);
    let expected = 2.0 * w.tun.m_contagion_shock * (4.0 * share).min(2.0) * (1.3 - 0.6 * witness.quality);
    assert!((witness.mdrain_acc[4] - expected).abs() < 1e-5);
    assert!(w.sides[1].demoralization > 0.0);
    assert!(w.els[WITNESS].heard_demor(w.t, w.tun.demor_decay_s) > 0.0);
}

#[test]
fn losing_the_horse_fight_counts_as_one_rout() {
    let mut w = encounter(true, 1.0);
    w.tun.cav_melee_s = w.dt;
    w.tun.wheel_room_k = 0.0;
    w.melee_phase();
    assert_eq!(w.els[FRONT].state, MState::Routing);
    check_single_shock(&mut w, "cav_gives_way");
    assert_eq!(w.rout_melee.len(), 1);
}

#[test]
fn a_mounted_last_stand_keeps_fighting_without_spreading_panic() {
    for (sworn, enabled) in [(FOE, 1.0), (FRONT, 0.0), (FRONT, 1.0)] {
        let mut w = encounter(true, 1.0);
        let cmd = w.els[sworn].cmd;
        w.cmds[cmd].doctrine.last_stand = Some(true);
        w.tun.last_stand_k = enabled;
        w.tun.cav_melee_s = w.dt;
        w.tun.wheel_room_k = 0.0;
        w.melee_phase();
        assert!(w.els[FRONT].contact_w.iter().any(|&(i, _, width)| i as usize == FOE && width > 0.0));
        // Only the losing riders' own active doctrine can keep them in the fight.
        if sworn == FOE || enabled == 0.0 {
            assert_eq!(w.els[FRONT].state, MState::Routing);
            continue;
        }
        w.morale_phase();
        assert!(w.els[FRONT].fighting() && w.els[FOE].fighting());
        assert_eq!(w.els[FRONT].routs, 0);
        assert!(!w.els[FRONT].routed_once);
        assert!(!w.events.iter().any(|e| e.kind == "cav_gives_way"));
        assert_eq!(w.els[WITNESS].mdrain_acc[4], 0.0);
    }
}

#[test]
fn a_controlled_recoil_only_spreads_panic_if_caught() {
    let mut w = encounter(false, 1.0);
    w.els[FOE].mode = Mode::Hold;
    w.els[FRONT].mode = Mode::Attack;
    w.morale_phase();
    assert!(w.els[FRONT].repulsed && w.els[FRONT].feigning && !w.els[FRONT].routed_once);
    assert_eq!(w.els[WITNESS].mdrain_acc[4], 0.0);
    assert_eq!(w.sides[1].demoralization, 0.0);

    w.t += w.dt;
    w.tick += 1;
    w.els[FOE].mode = Mode::Attack;
    check_single_shock(&mut w, "rout");
    assert!(w.sides[1].demoralization > 0.0);
}
