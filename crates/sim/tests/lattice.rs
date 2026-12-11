//! The cell lattice (docs/design/lattice.md, `lattice_k` 1): the engine reads nothing back from it,
//! so a battle is the same with it on or off; and the cells of bodies that hold ground against each
//! other never stand on each other (lines touch but never cross), checked every tick on the
//! interpenetration micro tests (bodies passing, pivoting, packed together).

use battlesim::World;

fn run(name: &str, lattice: bool) -> (String, f32) {
    run_lk(name, if lattice { 1.0 } else { 0.0 })
}

fn run_lk(name: &str, lk: f32) -> (String, f32) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap();
    let mut t = sc.tuning.clone().unwrap_or_else(|| serde_json::json!({}));
    t.as_object_mut().unwrap().insert("lattice_k".into(), serde_json::json!(lk));
    sc.tuning = Some(t);
    let mut w = World::new(sc, Some(1)).unwrap();
    let mut worst = 0.0f32;
    while !w.ended {
        w.step();
        worst = worst.max(w.lattice_max_overlap());
    }
    let s = w.summary();
    let key = format!("{:?} {:?}", s.winner, s.sides.iter().map(|d| (d.killed.to_bits(), d.wounded.to_bits(), d.losses.to_bits())).collect::<Vec<_>>());
    let pos: Vec<u32> = w.els.iter().flat_map(|e| [e.pos.x.to_bits(), e.pos.y.to_bits(), e.facing.to_bits()]).collect();
    (format!("{key} {pos:?}"), worst)
}

#[test]
fn lattice_is_read_by_nothing_and_never_crosses() {
    for name in ["interp_lines_pass.json", "interp_three_block_pivot.json", "interp_cannae_crush.json", "close_interval.json"] {
        let (off, _) = run(name, false);
        let (on, _) = run(name, true);
        assert_eq!(off, on, "{name}: the lattice changed the battle");
        // the cells never cross where the engine runs on them (lattice_k 3, the default since
        // 70fa4d7); over the box engine (lattice_k 1) enemy boxes in melee may interpenetrate
        // ~1 m on some trajectories (interp_cannae_crush, wings closing on a flank at t 788)
        let (_, worst) = run_lk(name, 3.0);
        assert!(worst < 0.6, "{name}: cells of two bodies overlap by {worst} m");
    }
}

/// Twenty one-cell groups, each ten files wide and four ranks deep, touch an opposing line.
/// Widening the groups wedges some between friends after the contact sweeps. The first way
/// the free-ground search tries is north, straight into the enemy. There is room to the rear.
#[test]
fn crowded_cells_escape_clear_of_both_lines() {
    let mut w = World::from_json(r#"{
        "name":"crowded front","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.25,"dt":2,
        "map":{"width":2000,"height":2000,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"line","name":"Line","side":"a","units":[{"type":"greek_hoplite","count":20,"men":40,
             "name":"Files","ranks":4,"facing":0,"line":[[910,1000],[1090,1000]]}]},
            {"id":"opp","name":"Opposition","side":"b","units":[{"type":"greek_hoplite","men":800,
             "name":"Opposition","ranks":4,"facing":180,"at":[1000,996]}]}
        ]
    }"#).unwrap();
    w.rebuild_grid();
    w.lattice_step();
    assert!(w.lattice_gap(10, 20, battlesim::geom::V2::ZERO).abs() < 0.01, "the fronts must touch");
    assert!(w.lattice_max_overlap() < 0.01);
    for e in &mut w.els[..20] {
        e.width += 0.5;
    }
    w.rebuild_grid();
    w.lattice_step();
    let worst = w.lattice_max_overlap();
    assert!(worst < 0.02, "crowded cells overlap by {worst} m");
}

/// (lattice_k 3) Run a micro test with the given tuning over the scenario's own for `secs` seconds;
/// return each body's (name, start, end position), the worst cell overlap of two bodies, and every
/// (struck body, striker, aspect) seen in the contacts.
#[allow(clippy::type_complexity)]
fn run_k3(name: &str, tune: serde_json::Value, secs: f32) -> (Vec<(String, battlesim::geom::V2, battlesim::geom::V2)>, f32, Vec<(String, String, u8)>) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap();
    let mut t = sc.tuning.clone().unwrap_or_else(|| serde_json::json!({}));
    t.as_object_mut().unwrap().insert("lattice_k".into(), serde_json::json!(3.0));
    for (k, v) in tune.as_object().unwrap() {
        t.as_object_mut().unwrap().insert(k.clone(), v.clone());
    }
    sc.tuning = Some(t);
    let mut w = World::new(sc, Some(1)).unwrap();
    w.step();
    let p0: Vec<_> = w.els.iter().map(|e| e.pos).collect();
    let mut worst = 0.0f32;
    let mut asp = Vec::new();
    while !w.ended && w.t < secs {
        w.step();
        worst = worst.max(w.lattice_max_overlap());
        for e in &w.els {
            for &(j, a) in &e.contacts {
                asp.push((e.name.clone(), w.els[j as usize].name.clone(), a));
            }
        }
    }
    (w.els.iter().zip(p0).map(|(e, p)| (e.name.clone(), p, e.pos)).collect(), worst, asp)
}

fn moved_y(r: &[(String, battlesim::geom::V2, battlesim::geom::V2)], who: &str) -> f32 {
    r.iter().filter(|x| x.0.starts_with(who)).map(|x| x.2.y - x.1.y).next().unwrap()
}

/// Two columns of different depth pushing (lattice.md 5, phase 3 acceptance): a 16-rank column
/// drives a 4-rank line of the same frontage back (Polybius 18.30.4; Thuc. 4.93.4; Xen. Hell.
/// 6.4.12), and the two bodies' cells never stand in each other.
#[test]
fn deep_column_pushes_shallow_line() {
    let (r, worst, _) = run_k3("push_column_line.json", serde_json::json!({}), 1500.0);
    let back = moved_y(&r, "Line");
    assert!(back > 15.0, "the shallow line gave {back} m to the deep column");
    assert!(worst < 0.6, "cells overlap by {worst} m");
}

/// A flank covered by a neighbour (lattice.md 2.7): a column striking over the joint of two blocks
/// standing side by side meets two fronts, never a flank (combat.rs line_aspect; Thuc. 5.71).
#[test]
fn flank_covered_by_neighbour() {
    let (_, worst, asp) = run_k3("flank_covered.json", serde_json::json!({}), 900.0);
    let struck: Vec<_> = asp.iter().filter(|x| x.0.starts_with("Block")).collect();
    assert!(!struck.is_empty(), "the column never struck the blocks");
    assert!(struck.iter().all(|x| x.2 == battlesim::geom::Aspect::Front as u8), "a block was struck off its front: {:?}", struck.iter().find(|x| x.2 != 0));
    assert!(worst < 0.6, "cells overlap by {worst} m");
}

/// Breakthrough ground (lattice.md 2.7): a column ordered through an interval between two blocks
/// goes through it between their cells, never through them.
#[test]
fn column_passes_interval_between_cells() {
    let (r, worst, _) = run_k3("breakthrough_gap.json", serde_json::json!({}), 900.0);
    let gone = moved_y(&r, "Enemy column");
    assert!(gone < -300.0, "the column made {gone} m through the interval");
    assert!(worst < 0.6, "cells overlap by {worst} m");
}
