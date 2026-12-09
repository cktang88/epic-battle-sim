//! Micro test of Tuning::lull_hold_k: foot that has stepped back out of hand contact at the end of a
//! bout stands at that safety distance, facing the enemy, until the lull ends; it does not march or
//! charge straight back in (Sabin, JRS 90, 2000, p. 14: the loser of a flurry steps back 'to
//! re-impose the safety distance'). Two equal lines of legionaries (scenarios/tests/melee_fatigue_lulls.json)
//! are run in lockstep with and without the switch, which are identical until the first lull out of
//! contact; the body's gap to its enemy is then followed through the lull.

fn world(k: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.lull_hold_k = k;
    w
}

fn in_lull_out_of_contact(w: &battlesim::World) -> Option<usize> {
    w.els.iter().position(|e| e.present && e.lull_left > 10.0 && !e.melee_any && e.nearest_enemy.is_some())
}

#[test]
fn a_lull_keeps_the_safety_distance() {
    let (mut a, mut b) = (world(1.0), world(0.0));
    let mut k = None;
    while k.is_none() && a.t < 2700.0 {
        a.step();
        b.step();
        k = in_lull_out_of_contact(&a);
    }
    let k = k.expect("no lull out of contact");
    let d0 = a.els[k].nearest_enemy.unwrap().1;
    // the twins are still the same here
    assert!((b.els[k].nearest_enemy.unwrap().1 - d0).abs() < 1e-3);
    // follow the lull: the gap to the enemy (min over the lull after it is first reached) and whether
    // the body ever walks toward its enemy (gap shrinking while the enemy stands)
    let (mut amax, mut amin_after, mut bmax) = (d0, f32::MAX, b.els[k].nearest_enemy.unwrap().1);
    let mut bmin_after = f32::MAX;
    while a.els[k].lull_left > 0.0 && !a.els[k].melee_any {
        a.step();
        b.step();
        let da = a.els[k].nearest_enemy.map(|x| x.1).unwrap_or(amax);
        let db = b.els[k].nearest_enemy.map(|x| x.1).unwrap_or(bmax);
        if da >= amax { amax = da; amin_after = da } else { amin_after = amin_after.min(da) }
        if db >= bmax { bmax = db; bmin_after = db } else { bmin_after = bmin_after.min(db) }
    }
    let st = a.tun.bout_step_m;
    eprintln!("{}: gap at the lull {d0:.2} m, bout_step_m {st}; lull_hold_k 1 reached {amax:.2} and kept >= {amin_after:.2}; 0 reached {bmax:.2}, then {bmin_after:.2}", a.els[k].name);
    // it completes its step back to the safety distance and stands there through the lull
    assert!(amax > d0 + 0.5 * (st - d0).max(0.0) * 0.5, "lull_hold_k 1: no step back ({d0} -> {amax})");
    assert!(amin_after > amax - 0.5, "lull_hold_k 1: closed again inside its lull ({amax} -> {amin_after})");
    // old: it does not keep the distance it stepped back to
    assert!(bmax < amax, "old reached {bmax} vs {amax}");
}
