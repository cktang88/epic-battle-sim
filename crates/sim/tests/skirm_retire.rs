//! Micro test of Tuning::skirm_retire_k: a skirmish screen of slingers before its own line,
//! approached by formed close-order foot, shoots and then falls back behind its line before the
//! formed foot reaches it; it never comes to hand strokes (Polybius 3.113-114 at Cannae, 15.9.9
//! at Zama; skirmisher_withdraw_report.md). Side a: slingers at y 1250 skirmishing, a hoplite
//! line holding at y 1450 behind them (both face north, -y). Side b: a hoplite block at y 950
//! attacking the line, through the screen, and velites at y 1200 skirmishing with the screen (its own target): the
//! screen is held in a skirmish fight when the formed foot comes on (Cannae seed 1: the Balearic
//! slingers, locked hand to hand with the velites, never ran the evasion and were overrun).

use battlesim::scenario::{OrderKind, OrderSpec, Target};
use battlesim::world::Act;
use battlesim::World;

fn scenario(enemy_screen: &str, enemy_form: &str) -> String {
    let cmd = |id: &str, side: &str, ty: &str, form: &str, ranks: u32, y: f32, facing: f32, init: &str| {
        format!(
            r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
            "units":[{{"type":"{ty}","count":1,"men":400,"name":"{id}","facing":{facing},"formation":"{form}","ranks":{ranks},"at":[1000,{y}]}}],"initial":{init}}}"#
        )
    };
    format!(
        r#"{{"name":"skirm_retire micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.25,"dt":1,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{},{},{}],"checkpoints":[]}}"#,
        cmd("screen", "a", "balearic_slinger", "skirmish", 10, 1250.0, 0.0, r#"{"kind":"skirmish","target":"vel","immediate":true}"#),
        cmd("line", "a", "greek_hoplite", "hoplite_phalanx", 8, 1450.0, 0.0, r#"{"kind":"hold","immediate":true}"#),
        cmd("vel", "b", enemy_screen, enemy_form, 10, 1200.0, 180.0, r#"{"kind":"skirmish","target":"screen","immediate":true}"#),
        cmd("foe", "b", "greek_hoplite", "hoplite_phalanx", 8, 950.0, 180.0, r#"{"kind":"attack","target":"line","immediate":true}"#),
    )
}

#[test]
fn a_screen_finishes_its_local_withdrawal_with_a_march_turn_pending() {
    use battlesim::geom::V2;
    let mut w = World::from_json(&scenario("velites", "skirmish")).unwrap();
    w.tun.skirm_retire_k = 1.;
    w.step();
    let i = w.els.iter().position(|e| e.name == "screen").unwrap();
    let e = &mut w.els[i];
    let turn = V2::new(1100., 1100.);
    e.via.push_back(turn);
    e.ordered_via = 1;
    e.pos = V2::new(1000., 1500.);
    e.goal = e.pos;
    e.skirm_back = Some(e.pos);
    e.skirm_gate = None;
    e.act = Act::Evading;
    e.evade_left = 2. * w.dt;
    w.rebuild_grid();
    for _ in 0..2 {
        w.step();
        let e = &w.els[i];
        assert_ne!(e.act, Act::Evading);
        assert_eq!(e.evade_left, 0.);
        assert_eq!(e.via.front(), Some(&turn));
    }
}

struct Out {
    /// seconds the screen spent in hand contact with the formed foe
    melee_s: f32,
    /// seconds the screen stood on its own line's ground (boxes overlapping deeper than 0.25 m)
    own_s: f32,
    /// the foe reached the line (contact)
    foe_met_line: bool,
    /// the screen's centre lay behind (south of) the line's rear when the foe met the line
    behind_at_meet: bool,
    /// at the end: the screen's centre y minus the line's rear y (> 0: behind it)
    end_behind_m: f32,
}

fn run(k: f32) -> Out {
    let mut w = World::from_json(&scenario("velites", "skirmish")).unwrap();
    w.tun.skirm_retire_k = k;
    let s = w.els.iter().position(|e| e.name == "screen").unwrap();
    let l = w.els.iter().position(|e| e.name == "line").unwrap();
    let f = w.els.iter().position(|e| e.name == "foe").unwrap();
    let mut o = Out { melee_s: 0.0, own_s: 0.0, foe_met_line: false, behind_at_meet: false, end_behind_m: 0.0 };
    while w.t < 600.0 {
        w.step();
        let es = &w.els[s];
        if es.contacts.iter().any(|c| c.0 as usize == f) {
            o.melee_s += w.dt;
        }
        if w.els[s].obb().gap(&w.els[l].obb()) < -0.25 {
            o.own_s += w.dt;
        }
        let es = &w.els[s];
        let met = w.els[l].contacts.iter().any(|c| c.0 as usize == f);
        if met && !o.foe_met_line {
            o.foe_met_line = true;
            o.behind_at_meet = es.pos.y > w.els[l].pos.y + 0.5 * w.els[l].depth;
        }
    }
    o.end_behind_m = w.els[s].pos.y - (w.els[l].pos.y + 0.5 * w.els[l].depth);
    o
}

#[test]
fn screen_retires_behind_its_line() {
    let on = run(1.0);
    let off = run(0.0);
    eprintln!(
        "skirm_retire_k 1: melee {} s, on own line {} s, foe met line {}, behind at meet {}, end behind {:.0} m; 0: melee {} s, own {} s, met {}, behind {}, end {:.0} m",
        on.melee_s, on.own_s, on.foe_met_line, on.behind_at_meet, on.end_behind_m, off.melee_s, off.own_s, off.foe_met_line, off.behind_at_meet, off.end_behind_m
    );
    // off (old): the screen, held in its skirmish fight, is reached by the formed foe
    assert!(off.melee_s > 0.0, "off: melee {} s", off.melee_s);
    assert!(on.foe_met_line, "the foe should reach the line");
    assert_eq!(on.melee_s, 0.0, "the screen never fights the formed foe hand to hand");
    assert!(on.behind_at_meet, "the screen is behind its line when the foe meets it");
    // it goes round the line's flank (no interval in a single block), never standing on its ground
    assert_eq!(on.own_s, 0.0, "the screen never stands on its own line's ground");
    assert!(on.end_behind_m > 0.0, "the screen stays behind its line: {:.0} m", on.end_behind_m);
}

// The hoplites have come within charge distance. Keep the other screen out of the way.
fn threatened_screen(enemy_screen: &str, enemy_form: &str) -> (World, usize) {
    let mut w = World::from_json(&scenario(enemy_screen, enemy_form)).unwrap();
    w.tun.skirm_retire_k = 1.0;
    let s = w.els.iter().position(|e| e.name == "screen").unwrap();
    let f = w.els.iter().position(|e| e.name == "foe").unwrap();
    let v = w.els.iter().position(|e| e.name == "vel").unwrap();
    let l = w.els.iter().position(|e| e.name == "line").unwrap();
    w.els[f].pos.y = w.els[s].pos.y - w.tun.inf_charge_dist;
    w.els[l].pos.y = w.els[s].pos.y + 100.0; // formed foe stays nearby after the screen re-forms
    w.els[v].pos.x += 500.0;
    w.execute_orders();
    w.rebuild_grid();
    w.perceive();
    (w, s)
}

#[test]
fn spent_screen_still_retires_round_its_line() {
    let (mut w, s) = threatened_screen("velites", "skirmish");
    w.els[s].ammo.fill(0.0);
    assert_eq!(w.max_range(s), 0.0);
    assert_eq!(w.skirm_reload_s(s), 0.0);
    w.decide();
    let e = &w.els[s];
    assert!(e.skirm_gate.is_some(), "spent screen has no route round its line");
    assert_eq!(e.skirm_gate, Some(e.goal));
    assert_eq!(e.act, Act::Evading);
}

fn check_retreat_orders(reformed: bool) {
    for kind in [OrderKind::Withdraw, OrderKind::LeaveField, OrderKind::Feint] {
        let (mut w, s) = threatened_screen("velites", "skirmish");
        w.decide();
        assert!(w.els[s].skirm_gate.is_some());
        if reformed {
            // Complete both legs without simulating the rest of the fight.
            for _ in 0..2 {
                w.els[s].pos = w.els[s].goal;
                w.movement_phase();
                w.rebuild_grid();
                w.perceive();
                w.decide();
            }
            assert_eq!(w.els[s].act, Act::Idle);
            assert!(w.els[s].skirm_back.is_some() && w.els[s].skirm_gate.is_none());
        }
        let order = OrderSpec { kind, target: Some(Target::Pos([1000.0, 1800.0])), ..Default::default() };
        w.set_order(w.els[s].cmd, order, true);
        w.execute_orders();
        let goal = w.els[s].goal;
        w.decide();
        let e = &w.els[s];
        assert_eq!(e.goal, goal, "{kind:?}");
        assert_eq!(e.act, Act::Moving, "{kind:?}");
        assert!(e.skirm_back.is_none() && e.skirm_gate.is_none());
    }
}

#[test]
fn retreat_orders_replace_the_route_to_the_gate() {
    check_retreat_orders(false);
}

#[test]
fn retreat_orders_release_a_reformed_screen() {
    check_retreat_orders(true);
}

fn touch_screen(w: &mut World, s: usize, other: &str) {
    let j = w.els.iter().position(|e| e.name == other).unwrap();
    w.els[j].pos.x = w.els[s].pos.x;
    w.els[j].pos.y = w.els[s].pos.y - 0.5 * (w.els[s].depth + w.els[j].depth) - 0.5;
    w.rebuild_grid();
    w.perceive();
    assert!(w.els[s].contacts.iter().any(|c| c.0 as usize == j));
}

#[test]
fn retreat_orders_continue_a_break_from_light_foot() {
    for kind in [OrderKind::Withdraw, OrderKind::LeaveField, OrderKind::Feint] {
        let (mut w, s) = threatened_screen("velites", "skirmish");
        touch_screen(&mut w, s, "vel");
        w.decide();
        assert_eq!(w.els[s].act, Act::Evading);
        assert!(w.els[s].skirm_gate.is_some());
        let order = OrderSpec { kind, target: Some(Target::Pos([1000.0, 1800.0])), ..Default::default() };
        w.set_order(w.els[s].cmd, order, true);
        w.execute_orders();
        let goal = w.els[s].goal;
        let start = w.els[s].pos;
        // Contact can last longer than the tick on which the order arrives.
        for _ in 0..6 {
            w.step();
            assert_eq!(w.els[s].act, Act::Moving, "{kind:?}");
            assert_eq!(w.els[s].goal, goal);
            assert!(w.els[s].skirm_gate.is_none());
        }
        assert!(w.els[s].pos.dist(goal) < start.dist(goal), "{kind:?}");
        assert!(w.els[s].contacts.is_empty());
        assert!(w.els[s].skirm_back.is_none());
    }
}

#[test]
fn formed_foot_and_horse_can_pin_a_retiring_screen() {
    for (ty, form, blocker) in [("velites", "skirmish", "foe"), ("numidian_cav", "cav_loose", "vel")] {
        let (mut w, s) = threatened_screen(ty, form);
        w.decide();
        assert!(w.els[s].skirm_gate.is_some());
        touch_screen(&mut w, s, blocker);
        let order = OrderSpec { kind: OrderKind::Withdraw, target: Some(Target::Pos([1000.0, 1800.0])), ..Default::default() };
        w.set_order(w.els[s].cmd, order, true);
        w.execute_orders();
        w.decide();
        assert_eq!(w.els[s].act, Act::Melee, "{blocker}");
        assert!(w.els[s].skirm_back.is_none());
    }
}
