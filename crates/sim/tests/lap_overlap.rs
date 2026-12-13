//! Micro tests of lapping and hostile overlap (docs/research/audit/lap_overlap_report.md).
//! scenarios/tests/lap_open.json: a wide deep mass attacks a narrow block on open ground; its
//! overhanging files must wheel in on the block's flanks (Polybius 18.26; Arrian Tact. on the
//! overlapping files) without either body standing on the other's ground.
//! scenarios/tests/lap_narrows.json: the same between cliffs 50 m apart (Hdt. 7.176): no lap.

/// (enemy overlap m^2 s, flank-lap sides engaged, eligible, melee seconds) over the run.
fn run(name: &str, k: f32) -> (f64, f64, f64, f32) {
    let p = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests")).join(name);
    let src = std::fs::read_to_string(&p).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.lap_wheel_k = k;
    let mut melee = 0.0;
    let dbg = std::env::var("LAP_DBG").is_ok();
    while !w.ended && w.t < 2400.0 {
        w.step();
        if w.els.iter().any(|e| e.act == battlesim::world::Act::Melee) {
            melee += w.dt;
        }
        if dbg && (w.t as i32) % 60 == 0 {
            for (i, e) in w.els.iter().enumerate() {
                let pc = w.pieces(i);
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for c in &pc {
                    lo = lo.min(c[0]);
                    hi = hi.max(c[0]);
                }
                eprintln!("t {:.0} {} {:?} {:?} pos ({:.1},{:.1}) f {:.0} w {:.1} d {:.1} men {:.0} cells x {:.1}..{:.1} seg {:?} lap {:?}", w.t, e.name, e.act, e.state, e.pos.x, e.pos.y, e.facing.to_degrees(), e.width, e.depth, e.men, lo, hi, e.seg.iter().map(|s| s.round()).collect::<Vec<_>>(), w.fid.lap);
            }
        }
    }
    (w.fid.lap[0], w.fid.lap[1], w.fid.lap[2], melee)
}

#[test]
fn lap_open_and_narrows() {
    let (ovl0, eng0, el0, _) = run("lap_open.json", 0.0);
    let (ovl, eng, el, m) = run("lap_open.json", 1.0);
    eprintln!("open: lap_wheel_k 0: overlap {ovl0:.0} m2s, lap {eng0}/{el0}; 1: overlap {ovl:.0} m2s, lap {eng}/{el}, melee {m} s");
    // (a) on open ground the overhang laps both flanks for most of the fight, and neither body
    // stands on the other's ground
    assert!(el >= 20.0 && eng / el >= 0.5, "open ground: flank lap {eng}/{el}");
    assert!(ovl < 1.0, "open ground: enemy overlap {ovl} m2s");
    assert!(eng0 == 0.0, "without lap_wheel_k the files never reach the flank ({eng0}/{el0})");
    // (b) between cliffs 50 m apart the mass fits itself to the gap and the fight is frontal
    let (ovl_n, eng_n, el_n, m_n) = run("lap_narrows.json", 1.0);
    eprintln!("narrows: overlap {ovl_n:.0} m2s, lap {eng_n}/{el_n}, melee {m_n} s");
    assert!(m_n >= 600.0, "narrows: they must fight ({m_n} s)");
    assert_eq!(eng_n, 0.0, "narrows: no flank lap");
    assert!(ovl_n < 1.0, "narrows: enemy overlap {ovl_n} m2s");
}

#[test]
fn a_pause_holds_the_same_flank_without_inflicting_more_blows() {
    let mut w = battlesim::World::from_json(include_str!("../../../scenarios/tests/lap_open.json")).unwrap();
    w.tun.lap_wheel_k = 1.0;
    w.tun.engage_k = 0.0;
    while w.t < 460.0 {
        w.step();
    }
    let x = w.els.iter().position(|e| e.lap_wheel.iter().all(|wing| wing[1] > 0.0)).unwrap();
    let y = w.els[x].lap_opponent[0] as usize;
    let angles = w.els[x].lap_wheel;
    assert_eq!(w.els[x].lap_opponent, [y as u32; 2]);
    for _ in 0..5 {
        w.step();
        assert!(w.els[x].lull_left > 0.0 || w.els[y].lull_left > 0.0);
        assert_eq!(w.els[x].lap_wheel, angles);
        assert_eq!(w.els[y].wrap_men, 0.0);
        assert!(w.els[y].wrap_by.is_empty());
    }
    // A pause beside another body cannot keep this wing around a lost opponent.
    w.els[x].lap_opponent[0] = u32::MAX;
    w.step();
    w.step();
    assert!(w.els[x].lap_wheel[0][1] < angles[0][1]);
    assert_eq!(w.els[x].lap_wheel[1], angles[1]);
}
