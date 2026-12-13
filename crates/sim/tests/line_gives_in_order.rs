//! A formed line driven back gives ground in order (cannae_yield_report.md 6).
//!
//! abreast_room_k: a company of a line, pushed back at a slant, grazes its neighbour's shoulder. That
//! neighbour is not the ranks behind it (Polybius 18.30.4; Hdt. 7.223), so the company is not packed by
//! the press and does not take the helpless drain (helpless_k) it would under a crush from behind; nor is
//! it held in place by the enemy it is drawing back from.
//!
//! exchange_give_k: the morale cost of ground given (push_ground_k) is paid in the measure the body is
//! losing the killing exchange; a body that gives ground while killing as many as it loses steps back in
//! order (Polybius 2.68-9 via Sabin JRS 2000 p. 7; Caesar BG 1.25; Polybius 3.115.6-9 at Cannae).

struct Run {
    morale: f32,
    ground_hit: f32,
    given: f32,
    fled: bool,
}

fn run(scen: &str, exch: f32, push_ground: Option<f32>) -> Run {
    let path = format!("{}/../../scenarios/tests/{scen}.json", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.exchange_give_k = exch;
    if let Some(k) = push_ground {
        w.tun.push_ground_k = k;
    }
    let h = (0..w.els.len()).find(|&i| w.els[i].name.starts_with("Hastati")).unwrap();
    let g = (0..w.els.len()).find(|&i| w.els[i].name == "Gauls").unwrap();
    while w.t < 1200.0 && !w.els[h].melee_any {
        w.step();
    }
    assert!(w.els[h].melee_any, "the lines meet");
    let (y0, t0) = (w.els[g].pos.y, w.t);
    let mut r = Run { morale: 0.0, ground_hit: 0.0, given: 0.0, fled: false };
    while w.t < t0 + 600.0 {
        w.step();
        r.fled |= w.els[g].state.fleeing();
    }
    r.morale = w.els[g].morale;
    r.ground_hit = w.els[g].mdrain_acc[7];
    r.given = y0 - w.els[g].pos.y;
    r
}

#[test]
fn company_pushed_at_a_slant_is_not_held_by_its_neighbour() {
    // the Cannae geometry of the trace (cannae_yield_report.md 6): the free step back of the middle
    // company, the rest of the shove being what packs it (press_k)
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/line_gives_in_order.json");
    let src = std::fs::read_to_string(path).unwrap();
    let free = |abreast: f32, separate: f32| -> (f32, f32) {
        let mut w = battlesim::World::from_json(&src).unwrap();
        w.tun.abreast_room_k = abreast;
        w.tun.sep_out_k = separate;
        let id = |w: &battlesim::World, n: &str| (0..w.els.len()).find(|&i| w.els[i].name == n).unwrap();
        let (g1, g2, g3, h, p) = (id(&w, "Gauls 1"), id(&w, "Gauls 2"), id(&w, "Gauls 3"), id(&w, "Hastati"), id(&w, "Principes"));
        let fg = w.els[g2].facing;
        let fwd = battlesim::geom::V2::new(fg.sin(), -fg.cos());
        let fwd = if fwd.dot(w.els[h].pos - w.els[g2].pos) > 0.0 { fwd } else { -fwd };
        let lat = battlesim::geom::V2::new(-fwd.y, fwd.x);
        let (wd, dp) = (w.els[g2].width, w.els[g2].depth);
        let c = w.els[g2].pos;
        w.els[g1].pos = c - lat * (wd - 0.1);
        w.els[g3].pos = c + lat * (wd + 0.5) - fwd * (0.5 * dp);
        // the hastati a few hand-breadths off its front (the bout's distance, under the 0.5 m a step keeps)
        w.els[h].pos = c + fwd * (0.5 * dp + 0.5 * w.els[h].depth + 0.2) + lat * 12.0;
        w.els[h].facing = fg + std::f32::consts::PI;
        w.els[p].pos = w.els[h].pos + fwd * (w.els[h].depth + 4.0);
        w.rebuild_grid();
        let back = (c - w.els[h].pos).norm();
        (w.give_free(g2, back, 0.13), 0.13)
    };
    // The old control was blocked by the enemy's 0.5 m approach clearance.
    // Isolate that from the shoulder-to-shoulder rule for neighbours.
    let (f0, want) = free(0.0, 0.0);
    let (opening, _) = free(0.0, 1.0);
    let (f1, _) = free(1.0, 1.0);
    assert!(f0 < 0.5 * want, "old clearance prevented retreat: {f0:.3}");
    assert!(opening > 0.95 * want, "opening the enemy gap frees the step: {opening:.3}");
    assert!(f1 > 0.95 * want, "a neighbour abreast and the enemy it draws back from do not hold it: {f1:.3}");
}

#[test]
fn ground_given_costs_heart_only_when_losing_the_exchange() {
    // the one-company crescent_yield line: the deep column out-pushes it, the exchange is near even
    let push = Some(0.005);
    let e0 = run("crescent_yield", 0.0, push);
    let e1 = run("crescent_yield", 1.0, push);
    eprintln!(
        "exchange_give_k 0: ground hit {:.3}, morale {:.2}, given {:.1} m; 1: ground hit {:.3}, morale {:.2}, given {:.1} m",
        e0.ground_hit, e0.morale, e0.given, e1.ground_hit, e1.morale, e1.given
    );
    assert!(e0.given > 5.0 && e1.given > 5.0, "the line gives ground in both");
    assert!(e1.ground_hit < 0.8 * e0.ground_hit, "only the share of the exchange lost costs heart: {:.3} -> {:.3}", e0.ground_hit, e1.ground_hit);
}
