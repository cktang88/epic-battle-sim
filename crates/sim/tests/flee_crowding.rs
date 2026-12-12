//! Routed allied horse can take the same path and stay superimposed for minutes.
//! At Cannae, 08:12, three mounted groups occupied almost the same 23 × 54 m.
//! Temporary mixing on a turn is allowed. Check that they draw apart when clear.
use battlesim::{geom::V2, world::MState, World};

fn block(id: &str, side: &str, x: f32, y: f32, riders: bool) -> String {
    let (kind, form, men, ranks) = if riders { ("roman_cav", "cav_line", 414, 18) } else { ("greek_hoplite", "hoplite_phalanx", 800, 8) };
    format!(r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id}","skill":0.5}},"rest":0.7,
        "units":[{{"type":"{kind}","formation":"{form}","count":1,"men":{men},"ranks":{ranks},"name":"{id}","facing":0,"at":[{x},{y}]}}],
        "initial":{{"kind":"hold","immediate":true}}}}"#)
}

fn field(n: usize, enemy: f32, spacing: f32, level: f32) -> World {
    let mut oob = Vec::new();
    for i in 0..n {
        let offset = spacing * (i as f32 - 0.5 * (n - 1) as f32);
        oob.push(block(&format!("cav{i}"), "a", 1000.0 + offset, 1500.0, true));
    }
    oob.push(block("reserve", "a", 300.0, 2300.0, false));
    oob.push(block("west", "b", 1000.0 - enemy, 1360.0, false));
    oob.push(block("east", "b", 1000.0 + enemy, 1360.0, false));
    let src = format!(r#"{{"name":"Fleeing horse","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":3000,"cell":20,"base":"grass"}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":0}},{{"id":"b","name":"B","retreat_bearing":180}}],
        "oob":[{}],"checkpoints":[]}}"#, oob.join(","));
    let mut w = World::from_json(&src).unwrap();
    w.inv = Some(Default::default());
    w.tun.flee_clear_k = level;
    w.step();
    for e in &mut w.els[..n] {
        e.state = MState::Broken;
        e.morale = 0.04;
        e.rout_t = w.t;
    }
    w
}

fn flight(n: usize, enemy: f32, spacing: f32, level: f32) -> (f32, usize, f32) {
    let mut w = field(n, enemy, spacing, level);
    assert!(w.els[0].obb().gap(&w.els[1].obb()) > 0.0);
    let mut closest = f32::MAX;
    let mut crowded = 0;
    let mut last = 0.0_f32;
    for _ in 0..75 {
        w.step();
        last = 0.0;
        for i in 0..n {
            let e = &w.els[i];
            assert!(e.state.fleeing());
            for other in &w.els[..i] {
                let area = e.obb().overlap_area(&other.obb());
                last = last.max(area / (e.width * e.depth).min(other.width * other.depth));
            }
            for foe in &w.els[n + 1..] {
                closest = closest.min(e.obb().gap(&foe.obb()));
            }
        }
        crowded += usize::from(last > 0.8);
    }
    let inv = w.inv.as_ref().unwrap();
    assert_eq!(inv.fug_in, 0);
    assert_eq!(inv.cap_viol, 0);
    assert!(inv.disp_viol.is_empty());
    eprintln!("{n} groups, spacing {spacing}, enemy offset {enemy}, level {level}, >80% overlap {crowded}/75 ticks, final {last:.4}, enemy gap {closest:.2}");
    (last, crowded, closest)
}

#[test]
fn pairs_and_triples_draw_apart_after_passing_the_enemy() {
    for (n, spacing) in [(2, 24.0), (2, -24.0), (3, 60.0), (3, -60.0)] {
        let (base, old_count, old_gap) = flight(n, 100.0, spacing, 1.0);
        let (last, count, gap) = flight(n, 100.0, spacing, 2.0);
        assert!(base > 0.8 && old_count > 40);
        assert!(last < 0.01 && count < old_count / 2);
        assert!(gap >= old_gap - 0.01, "enemy clearance {old_gap} -> {gap}");
    }
}

#[test]
fn separate_riders_in_open_ground_keep_their_paths() {
    for spacing in [24.0, -24.0] {
        assert_eq!(flight(2, 650.0, spacing, 1.0), flight(2, 650.0, spacing, 2.0));
    }
}

fn shared_refuge(n: usize) -> (World, V2) {
    let mut w = field(n, 650.0, 24.0, 2.0);
    let centre = V2::new(1010.0, 1510.0);
    w.sides[0].refuge = Some((centre, 150.0, false));
    for e in &mut w.els[..n] {
        e.pos = centre;
    }
    (w, centre)
}

// Inside a refuge the horses should walk clear on the available side, then stop.
fn camp(n: usize, west: bool, east: bool, enemy: bool) -> (f32, f32) {
    let (mut w, centre) = shared_refuge(n);
    let cliff = w.reg.terrain_id("cliff").unwrap() as u8;
    for (side, closed) in [(-1.0, west), (1.0, east)] {
        if closed {
            for offset in [20.0, 40.0] {
                let index = w.terrain.idx(centre + V2::new(side * offset, 0.0));
                w.terrain.kind[index] = cliff;
            }
        }
    }
    if enemy {
        w.els[n + 1].pos = centre + V2::new(-200.0, 0.0);
    }
    w.rebuild_grid();
    let mut fastest = 0.0_f32;
    for _ in 0..30 {
        w.step();
        for e in &w.els[..n] {
            assert!(e.state.fleeing() && centre.dist(e.pos) <= 150.0);
            let speed = e.pos.dist(e.ph.p0) / w.dt;
            fastest = fastest.max(speed);
            assert!(speed <= w.reg.unit_types[e.ut].walk + 0.01);
            assert_ne!(w.terrain.kind[w.terrain.idx(e.pos)], cliff);
        }
    }
    if west || enemy {
        assert!(w.els[0].pos.dist(centre) < 0.1);
    }
    if east {
        assert!(w.els[n - 1].pos.dist(centre) < 0.1);
    }
    let gap = w.els[..n].windows(2).map(|p| p[0].obb().gap(&p[1].obb())).fold(f32::MAX, f32::min);
    eprintln!("{n} groups, west/east blocked {west}/{east}, enemy {enemy}, gap {gap:.3}, max walk {fastest:.3}");
    (gap, fastest)
}

#[test]
fn separate_inside_refuge() {
    for n in [2, 3] {
        assert!(camp(n, false, false, false).0 >= -0.25);
    }
}

#[test]
fn only_use_the_open_flank() {
    for (west, east, enemy) in [(true, false, false), (false, true, false), (false, false, true)] {
        assert!(camp(2, west, east, enemy).0 >= -0.25);
    }
}

#[test]
fn blocked_on_both_sides_stay_put() {
    assert_eq!(camp(2, true, true, false).1, 0.0);
}

#[test]
fn open_order_is_excluded_even_with_narrow_files() {
    for i in 0..2 {
        let (mut w, centre) = shared_refuge(2);
        let open = w.reg.formation("open_order").unwrap();
        assert!(w.reg.formations[open].file_w < 2.0 && w.reg.formations[open].open);
        let mut e = w.els[i].clone();
        e.form = open;
        e.form_target = open;
        w.recompute_dims(&mut e);
        w.els[i] = e;
        w.rebuild_grid();
        w.step();
        assert!(w.els[..2].iter().all(|e| e.pos == centre));
    }
}

#[test]
fn both_riders_wait_for_a_full_tick_in_close_order() {
    // Complete the change before or after the other group moves. Neither
    // group should act on a footprint from the previous formation.
    for i in 0..2 {
        let (mut w, centre) = shared_refuge(2);
        w.rebuild_grid();
        for name in ["cav_loose", "cav_line"] {
            let target = w.reg.formation(name).unwrap();
            w.els[i].form_target = target;
            w.els[i].form_left = -1.0;
            w.step();
            assert!(w.els[i].form_left > 0.0);
            assert!(w.els[..2].iter().all(|e| e.pos == centre));
            w.els[i].form_left = w.dt; // advance to the final step of this change
            w.step();
            assert_eq!(w.els[i].form, target);
            assert!(w.els[..2].iter().all(|e| e.pos == centre));
        }
        w.step();
        assert!(w.els[0].pos.x < centre.x && w.els[1].pos.x > centre.x);
    }
}
