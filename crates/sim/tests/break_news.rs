//! Micro tests of Tuning::break_news_k and break_word_k: the army's demoralization reaches a body as
//! news, by sight or by word, and fades; the army break reaches a far wing by the chief's courier.
//! World: scenarios/tests/break_news_far_wing.json (the South army's near command 300 m from the
//! North line, its far wing 4.8 km along the line, beyond sight and out of contact; the chief with the near command).

use battlesim::world::MState;

fn world(news: f32, word: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/break_news_far_wing.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.break_news_k = news;
    w.tun.break_word_k = word;
    w.step();
    w
}

fn bodies(w: &battlesim::World, prefix: &str) -> Vec<usize> {
    (0..w.els.len()).filter(|&i| w.els[i].name.starts_with(prefix)).collect()
}

fn centre(w: &battlesim::World, v: &[usize]) -> battlesim::geom::V2 {
    let mut p = battlesim::geom::V2::ZERO;
    for &i in v {
        p = p + w.els[i].pos * (1.0 / v.len() as f32);
    }
    p
}

/// News of a rise in the army's demoralization: full at once where it is seen, weighted r/d and
/// a courier's ride later where it is not; fading with demor_decay_s.
#[test]
fn demoralization_is_news() {
    let mut w = world(1.0, 0.0);
    let (near, far) = (bodies(&w, "Near"), bodies(&w, "Far"));
    let at = centre(&w, &near);
    let d = w.els[far[0]].pos.dist(at);
    w.demor_news(1, at, 0.3);
    let (t0, tau) = (w.t, w.tun.demor_decay_s);
    let hn = w.els[near[0]].heard_demor(t0, tau);
    let hf = w.els[far[0]].heard_demor(t0, tau);
    eprintln!("at once: near {hn:.3} far {hf:.3} (d {d:.0} m)");
    assert!((hn - 0.3).abs() < 1e-4, "near body sees it: {hn}");
    assert_eq!(hf, 0.0, "far body cannot know yet");
    // the courier's ride: d / 3.5 m/s (ancient era_courier)
    while w.t < t0 + d / 3.5 + 10.0 {
        w.step();
    }
    let hf = w.els[far[0]].heard_demor(w.t, tau);
    let hn = w.els[near[0]].heard_demor(w.t, tau);
    let r = 300.0;
    let want = 0.3 * r / d;
    eprintln!("after {:.0} s: near {hn:.3} far {hf:.3} (want ~{want:.3})", w.t - t0);
    assert!(hf > 0.5 * want && hf <= want * 1.01, "far body hears it by word, weighted r/d: {hf} vs {want}");
    // fading: near level after the ride = 0.3 exp(-dt / tau)
    let fade = 0.3 * (-(w.t - t0) / tau).exp();
    assert!((hn - fade).abs() < 0.01, "heard level fades: {hn} vs {fade}");
}

/// The standing drain: with the side's level at 1.0 (old), a wing 4 km off loses morale every
/// minute; as news (break_news_k), it hears little and that fades.
#[test]
fn far_wing_not_drained() {
    let mut old = world(0.0, 0.0);
    let mut new = world(1.0, 0.0);
    let far = bodies(&old, "Far");
    let near = bodies(&old, "Near");
    let at = centre(&new, &near);
    old.sides[1].demoralization = 1.0;
    new.sides[1].demoralization = 1.0;
    new.demor_news(1, at, 1.0);
    let m0 = (old.els[far[0]].morale, new.els[far[0]].morale);
    let t0 = old.t;
    while old.t < t0 + 900.0 {
        old.step();
        new.step();
    }
    let lost_old = m0.0 - old.els[far[0]].morale;
    let lost_new = m0.1 - new.els[far[0]].morale;
    eprintln!("far wing morale lost in 15 min: old {lost_old:.3}, news {lost_new:.3}; near (news) {:.3}", new.els[near[0]].morale);
    assert!(lost_old > 0.3, "old: the standing drain reaches 4 km: {lost_old}");
    assert!(lost_new < 0.1, "news: the far wing barely hears it: {lost_new}");
}

/// The break by the chief's word: the near command runs, the army breaks; the far wing hears of it
/// only when the courier reaches its leader, then withdraws formed (no rout from the news).
#[test]
fn far_wing_hears_break_by_word() {
    let mut w = world(1.0, 1.0);
    let (near, far) = (bodies(&w, "Near"), bodies(&w, "Far"));
    let mut tb = None;
    while w.t < 1800.0 && tb.is_none() {
        for &i in &near {
            if w.els[i].active() && !w.els[i].state.fleeing() {
                w.els[i].state = MState::Routing;
                w.els[i].morale = 0.1;
            }
        }
        w.step();
        if w.sides[1].broken {
            tb = Some(w.t);
        }
    }
    let tb = tb.expect("the army breaks");
    let ht = w.els[far[0]].brk_heard_t;
    eprintln!("break {tb:.0} s; far wing hears at {ht:.0} s");
    assert!(ht > tb + 600.0, "4.8 km by courier takes > 10 min: heard {ht} vs break {tb}");
    assert_eq!(w.els[far[0]].heard_demor(w.t, w.tun.demor_decay_s), 0.0, "nothing heard before the word");
    while w.t < ht + 900.0 {
        w.step();
    }
    let e = &w.els[far[0]];
    eprintln!("15 min after the word: far wing state {:?} morale {:.2} mode {:?}", e.state, e.morale, e.mode);
    assert!(!e.state.fleeing(), "the far wing withdraws formed: {:?}", e.state);
    assert_eq!(e.mode, battlesim::world::Mode::Withdraw, "under the general retreat");
}
