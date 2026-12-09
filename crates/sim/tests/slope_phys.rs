//! Micro test of Tuning::slope_phys_k: on a grade the shove of a file of foot is its leaning push
//! (Fruin 1993: ~457 N a man) plus or minus the share of the men's weight along the ground
//! (65 kg + the type's load, m g sin(theta)); the blows are not scaled. Two lines of legionaries
//! (scenarios/tests/melee_fatigue_lulls.json) are put on a uniform 10% grade.

fn world(k: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.slope_phys_k = k;
    // ground rising 10% to the north (lower y is higher)
    let (nx, cell) = (w.terrain.w, w.terrain.cell);
    for (i, e) in w.terrain.elev.iter_mut().enumerate() {
        let y = (i / nx) as f32 * cell;
        *e = 0.1 * (1200.0 - y);
    }
    w
}

#[test]
fn slope_shove_is_weight_along_the_grade() {
    let w = world(1.0);
    let n = w.els.iter().position(|e| e.name.starts_with("North")).unwrap();
    let s = w.els.iter().position(|e| e.name.starts_with("South")).unwrap();
    let dz = w.terrain.elev_at(w.els[n].pos) - w.terrain.elev_at(w.els[s].pos);
    assert!(dz > 1.0, "north stands higher: dz {dz}");
    let run = w.els[n].pos.dist(w.els[s].pos);
    let sin_t = dz / (run * run + dz * dz).sqrt();
    let kg = 65.0 + w.reg.unit_types[w.els[n].ut].load_kg;
    let f = kg * 9.81 * sin_t / (1370.0 / 3.0);
    let (bd, pd) = w.melee_slope(n, s);
    let (bu, pu) = w.melee_slope(s, n);
    eprintln!("dz {dz:.2} sin {sin_t:.3} kg {kg}: down blows {bd} push {pd:.3}; up blows {bu} push {pu:.3}");
    assert_eq!((bd, bu), (1.0, 1.0), "blows unscaled");
    assert!((pd - (1.0 + f)).abs() < 1e-3 && (pu - (1.0 - f)).abs() < 1e-3);
    // a 10% grade moves a loaded man's push by a sixth or so
    assert!(f > 0.12 && f < 0.25, "f {f}");
    // old law: blows and shove both 1 + 2 dz/dist
    let w0 = world(0.0);
    let (b0, p0) = w0.melee_slope(s, n);
    assert_eq!(b0, p0);
    assert!((b0 - (1.0 - 2.0 * dz / run)).abs() < 1e-3, "old uphill factor {b0}");
}
