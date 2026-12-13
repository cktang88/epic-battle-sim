//! Observe historical rout checks without changing simulation state, orders or grading.
//! cargo run --profile fastrel -p battlesim --example rout_audit -- scenarios/hastings.json 2
//! One JSON line per seed. Use scripts/analysis/rout_claims.py to compare the observations.
use battlesim::{
    fidelity::SCORING_VERSION,
    scenario::{CheckTest, Scenario},
    world::{Element, MState, Mode},
    World,
};
use serde::Serialize;
use serde_json::json;
use std::{collections::BTreeMap, env};

// Keep the judge's population, including off-field pursuers and excluding
// unarrived reinforcements. The public command total is checked every sample.
fn category(e: &Element) -> Option<&'static str> {
    if e.state == MState::Gone {
        // combat::apply_hit leaves a destroyed body present. Movement
        // clears present and distinguishes a controlled departure via left.
        return Some(if e.present {
            "destroyed"
        } else if !e.left {
            "fled_off"
        } else if e.embark_s > 0.0 {
            "embarked"
        } else {
            "ordered_exit"
        });
    }
    if !e.present {
        return (e.off_until > 0.0 && !e.state.out() && !e.state.fleeing()).then_some("pursuit");
    }
    Some(if e.state == MState::Surrendered {
        "surrendered"
    } else if e.repulsed {
        "repulse"
    } else if e.feigning {
        "feint"
    } else if e.state.fleeing() {
        "flight"
    } else if e.state == MState::Rallying {
        "rallying"
    } else if e.recoil {
        "recoil"
    } else if matches!(e.mode, Mode::Withdraw | Mode::Leave) {
        "ordered_withdrawal"
    } else if e.routed_once {
        "standing_after_rout"
    } else {
        "standing"
    })
}

#[derive(Default, Serialize)]
struct Group {
    bodies: usize,
    original: f32,
    remaining: f32,
}

#[derive(Serialize)]
struct Observation {
    t: f32,
    clock: String,
    original: f32,
    legacy: f32,
    flight: Option<f32>,
    formations: Option<f32>,
    groups: BTreeMap<&'static str, Group>,
}

fn observe(w: &World, c: usize) -> Observation {
    let mut groups = BTreeMap::<_, Group>::new();
    let (mut original, mut fighting) = (0.0, 0.0);
    for &i in &w.cmds[c].all_elements {
        let e = &w.els[i];
        let Some(kind) = category(e) else { continue };
        original += e.men0;
        if e.fighting() || kind == "pursuit" {
            fighting += e.men;
        }
        let group = groups.entry(kind).or_default();
        group.bodies += 1;
        group.original += e.men0;
        group.remaining += e.men;
    }
    let legacy = w.cmd_routing_frac(c);
    assert_eq!(legacy, if original > 0.0 { 1.0 - fighting / original } else { 0.0 });
    let flight = groups.get("flight");
    let share = |men: f32| (original > 0.0).then(|| men / original);
    let mut clock = w.clock_str(w.t);
    let seconds = w.clock().rem_euclid(60.0);
    if seconds > 0.0 {
        clock.push_str(&format!(":{seconds:02}"));
    }
    Observation {
        t: w.t,
        clock,
        original,
        legacy,
        flight: share(flight.map_or(0.0, |g| g.remaining)),
        formations: share(flight.map_or(0.0, |g| g.original)),
        groups,
    }
}

fn audit(path: &str, scenario: &Scenario, seed: u64) -> serde_json::Value {
    let mut w = World::new(scenario.clone(), Some(seed)).expect("build world");
    let mut commands = BTreeMap::new();
    for cp in &w.checkpoints {
        if let CheckTest::Routs { command, .. } = &cp.test {
            commands.entry(w.cmd_ix[command]).or_insert_with(Vec::new);
        }
    }
    // Record deployment once, then only when World itself records. Handles
    // non-divisors of a minute and the final observation after pursuit.
    loop {
        if w.t == 0.0 || w.hist.t.last() == Some(&w.t) {
            for (&c, samples) in &mut commands {
                samples.push(observe(&w, c));
            }
        }
        if w.ended {
            break;
        }
        w.step();
    }
    let results = w.evaluate();
    let mut checks = Vec::new();
    for cp in &w.checkpoints {
        let CheckTest::Routs { command, from, to, .. } = &cp.test else { continue };
        let c = w.cmd_ix[command];
        let samples = &commands[&c];
        assert!(samples.iter().map(|s| s.t).eq(w.hist.t.iter().copied()));
        assert!(samples.iter().map(|s| s.legacy).eq(w.hist.cmd_routing[c].iter().copied()));
        let result = results.iter().find(|r| r.id == cp.id).unwrap();
        checks.push(json!({
            "id": cp.id, "test": cp.test, "desc": cp.desc, "pass": result.pass,
            "event_s": result.event_s,
            "from_s": from.as_ref().map_or(0.0, |s| w.parse_t(s)),
            "to_s": to.as_ref().map_or(w.duration, |s| w.parse_t(s)),
        }));
    }
    let histories: BTreeMap<_, _> = commands.into_iter().map(|(c, h)| (&w.cmds[c].id, h)).collect();
    json!({
        "scenario": path, "seed": seed, "scoring_version": SCORING_VERSION,
        "diagnostic": "active-flight-v1", "checks": checks, "commands": histories,
        "summary": w.summary(),
    })
}

fn main() {
    let mut args = env::args().skip(1);
    let file = args.next().expect("usage: rout_audit SCENARIO SEED [SEED ...]");
    let sc = Scenario::load(&file).expect("load scenario and terrain");
    let seeds: Vec<u64> = args.map(|s| s.parse().expect("integer seed")).collect();
    assert!(!seeds.is_empty() && seeds.iter().all(|&s| s > 0), "supply positive seeds");
    for seed in seeds {
        println!("{}", audit(&file, &sc, seed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column() -> (World, usize, usize) {
        let w = World::from_json(include_str!("../../../scenarios/tests/line_vs_column.json")).unwrap();
        let c = w.cmd_ix["col"];
        let first = w.cmds[c].all_elements[0];
        assert_eq!(w.cmds[c].all_elements.len(), 2);
        (w, c, first)
    }

    #[test]
    fn observations_follow_the_history_even_on_seven_second_ticks() {
        let mut sc = Scenario::parse(include_str!("../../../scenarios/tests/line_vs_column.json")).unwrap();
        sc.dt = 7.0;
        sc.duration_h = 0.05;
        let run = audit("scenarios/tests/line_vs_column.json", &sc, 1);
        let samples = run["commands"]["col"].as_array().unwrap();
        let times: Vec<_> = samples.iter().map(|s| s["t"].as_f64().unwrap()).collect();
        assert_eq!(times, [0.0, 63.0, 126.0, 182.0]);
        assert_eq!(samples[1]["clock"], "13:31:03");
    }

    #[test]
    fn diminished_steady_troops_are_not_fleeing() {
        let (mut w, c, _) = column();
        for &i in &w.cmds[c].all_elements {
            w.els[i].men *= 0.5;
        }
        let s = observe(&w, c);
        assert_eq!(s.legacy, 0.5);
        assert_eq!(s.flight, Some(0.0));
        assert_eq!(s.groups["standing"].bodies, 2);
    }

    #[test]
    fn controlled_retreat_real_break_and_rally_are_distinct() {
        let (mut w, c, i) = column();
        w.els[i].state = MState::Routing;
        w.els[i].feigning = true;
        for (repulsed, kind) in [(false, "feint"), (true, "repulse")] {
            w.els[i].repulsed = repulsed;
            let s = observe(&w, c);
            assert_eq!(s.legacy, 0.5);
            assert_eq!(s.flight, Some(0.0));
            assert_eq!(s.groups[kind].bodies, 1);
        }
        w.els[i].feigning = false;
        w.els[i].repulsed = false;
        w.els[i].routed_once = true;
        w.els[i].men *= 0.5;
        for state in [MState::Routing, MState::Broken] {
            w.els[i].state = state;
            let s = observe(&w, c);
            assert_eq!(s.flight, Some(0.25));
            assert_eq!(s.formations, Some(0.5));
        }
        for (state, kind) in [(MState::Rallying, "rallying"), (MState::Steady, "standing_after_rout")] {
            w.els[i].state = state;
            let s = observe(&w, c);
            assert_eq!(s.flight, Some(0.0));
            assert_eq!(s.groups[kind].bodies, 1);
        }
    }

    #[test]
    fn withdrawal_exit_destruction_and_surrender_are_not_active_flight() {
        let (mut w, c, i) = column();
        w.els[i].mode = Mode::Withdraw;
        assert_eq!(observe(&w, c).groups["ordered_withdrawal"].bodies, 1);
        assert_eq!(observe(&w, c).legacy, 0.0);
        // A genuine break while retiring overrides the standing order.
        w.els[i].state = MState::Broken;
        assert_eq!(observe(&w, c).flight, Some(0.5));
        w.els[i].state = MState::Gone;
        w.els[i].present = false;
        w.els[i].left = true;
        assert_eq!(observe(&w, c).groups["ordered_exit"].bodies, 1);
        w.els[i].left = false;
        w.els[i].men = 0.0;
        assert_eq!(observe(&w, c).groups["fled_off"].bodies, 1);
        w.els[i].present = true;
        for (state, kind) in [(MState::Gone, "destroyed"), (MState::Surrendered, "surrendered")] {
            w.els[i].state = state;
            let s = observe(&w, c);
            assert_eq!(s.groups[kind].bodies, 1);
            assert_eq!(s.legacy, 0.5);
            assert_eq!(s.flight, Some(0.0));
        }
    }

    #[test]
    fn missing_arrivals_have_no_observation_but_off_field_pursuers_still_count() {
        let (mut w, c, i) = column();
        for &j in &w.cmds[c].all_elements {
            w.els[j].present = false;
        }
        let missing = observe(&w, c);
        assert_eq!(missing.flight, None);
        w.els[i].off_until = 120.0;
        let away = observe(&w, c);
        assert_eq!(away.original, w.els[i].men0);
        assert_eq!(away.groups["pursuit"].bodies, 1);
        assert_eq!(away.legacy, 0.0);
        assert_eq!(away.flight, Some(0.0));
    }
}
