//! Micro test of Tuning::chief_rally_k: the commander-in-chief, who fights at the head of his men,
//! rides to his own men in flight within the reach of his presence and stops them where they run
//! (Gesta Guillelmi II.17; Plut. Sulla 21.2; Caesar BG 2.25). World:
//! scenarios/tests/last_line_reserve.json (the South front 150 m from the North line is made to run;
//! the consul rides with the reserve 60 m behind it; the fresh reserve holds the army, last_line_k).

use battlesim::world::MState;

/// (the consul's distance to the nearest front body a minute after it ran, seconds until the first
/// front body rallies)
fn run(chief_rally: f32, seed: u64) -> (f32, Option<f32>) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/last_line_reserve.json");
    let src = std::fs::read_to_string(path).unwrap();
    let sc = battlesim::scenario::Scenario::parse(&src).unwrap();
    let mut w = battlesim::World::new(sc, Some(seed)).unwrap();
    w.tun.chief_rally_k = chief_rally;
    w.tun.last_line_k = 1.0;
    for _ in 0..30 {
        w.step();
    }
    let front: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("Front")).collect();
    let root = w.sides[1].root_cmd.unwrap();
    let t0 = w.t;
    for &i in &front {
        let e = &mut w.els[i];
        e.state = MState::Routing;
        e.morale = 0.1;
        e.rout_t = t0;
    }
    let mut d60 = f32::MAX;
    while w.t < t0 + 1200.0 {
        w.step();
        if (w.t - t0 - 60.0).abs() < 1.0 {
            let lp = w.cmds[root].leader.as_ref().unwrap().pos;
            d60 = front.iter().map(|&i| w.els[i].pos.dist(lp)).fold(f32::MAX, f32::min);
        }
        if front.iter().any(|&i| matches!(w.els[i].state, MState::Rallying | MState::Shaken | MState::Wavering | MState::Steady)) {
            return (d60, Some(w.t - t0));
        }
    }
    (d60, None)
}

#[test]
fn chief_stops_his_fugitives() {
    let (mut s0, mut s1) = (0.0, 0.0);
    for seed in 1..=12 {
        let (d0, r0) = run(0.0, seed);
        let (d1, r1) = run(1.0, seed);
        eprintln!("seed {seed}: chief_rally_k 0: consul {d0:.0} m off, first rally {r0:?}; 1: {d1:.0} m, {r1:?}");
        assert!(d1 < 30.0 || r1.map_or(false, |t| t < 60.0), "the consul rides in among his fugitives: {d1} m");
        assert!(d0 > 50.0, "without the switch he stays at his post: {d0} m");
        s0 += r0.unwrap_or(1200.0);
        s1 += r1.unwrap_or(1200.0);
    }
    eprintln!("mean first rally: chief_rally_k 0: {:.0} s; 1: {:.0} s", s0 / 12.0, s1 / 12.0);
    assert!(s1 < s0, "stopped where they run, they rally sooner: {s1} vs {s0}");
}
