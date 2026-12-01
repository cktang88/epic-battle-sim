//! Micro test of the fighting men's physiology (Tuning::melee_burst_k, physio.rs), on
//! scenarios/tests/melee_fatigue_lulls.json: two equal lines of legionaries meet head on and fight for
//! half an hour with no relief. With the fighters' own W' and burst work (2:1 work:pause, exchanges
//! above critical power) the front ranks are spent within minutes (Poole et al. 2016: exhaustion
//! above CP in 2-15 min) and the lines draw apart to catch their breath (Sabin, JRS 2000,
//! pp. 12-15); with the old mean effort averaged over all ranks they never tire.

struct Out {
    /// minutes from first contact until a fighting body's front band first passes 0.7 fatigue
    t_spent: Option<f32>,
    max_front: f32,
    max_mean: f32,
    lull_ticks: u32,
    routed: bool,
}

fn run(burst: f32) -> Out {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.melee_burst_k = burst;
    let mut first: Option<f32> = None;
    let mut out = Out { t_spent: None, max_front: 0.0, max_mean: 0.0, lull_ticks: 0, routed: false };
    while w.t < 30.0 * 60.0 + 60.0 {
        w.step();
        for e in w.els.iter().filter(|e| e.present) {
            if e.state.fleeing() {
                out.routed = true;
            }
            if e.melee_any && first.is_none() {
                first = Some(w.t);
            }
            out.max_front = out.max_front.max(e.fatigue_front());
            out.max_mean = out.max_mean.max(e.fatigue);
            if out.t_spent.is_none() && e.fatigue_front() > 0.7 {
                out.t_spent = first.map(|t0| (w.t - t0) / 60.0);
            }
            // an exhaustion lull (bout lulls of a lost flurry also set lull_left, at any fatigue)
            if e.lull_left > 0.0 && e.contacts.is_empty() && e.fatigue_front() > 0.65 {
                out.lull_ticks += 1;
            }
        }
    }
    out
}

#[test]
fn front_ranks_tire_and_lines_draw_apart() {
    let new = run(1.0);
    let old = run(0.0);
    eprintln!(
        "burst: spent after {:?} min, max front {:.2}, max mean {:.2}, lull body-ticks {}, routed {}",
        new.t_spent, new.max_front, new.max_mean, new.lull_ticks, new.routed
    );
    eprintln!(
        "old:   spent after {:?} min, max front {:.2}, max mean {:.2}, lull body-ticks {}, routed {}",
        old.t_spent, old.max_front, old.max_mean, old.lull_ticks, old.routed
    );
    // old: melee never tires anyone
    assert!(old.max_front < 0.3, "old front fatigue {}", old.max_front);
    // new: the front is spent within minutes of contact, not hours
    let t = new.t_spent.expect("front never spent");
    assert!((2.0..15.0).contains(&t), "front spent after {t} min");
    // the lull threshold (both fronts above lull_fatigue) is reached from physiology alone
    assert!(new.max_front > battlesim::tuning::Tuning::default().lull_fatigue, "max front {}", new.max_front);
    assert!(new.lull_ticks > 0, "no lulls");
    // the rear ranks stand and recover: the body's mean stays well below its front
    assert!(new.max_mean < new.max_front - 0.2, "mean {} front {}", new.max_mean, new.max_front);
    // an even fight between equals does not break a line in half an hour
    assert!(!new.routed, "a line routed");
}
