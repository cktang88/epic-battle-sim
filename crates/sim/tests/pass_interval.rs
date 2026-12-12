//! Two friendly lines start at y=900 and y=1300 and exchange places.
//! The scenario's overlap check alone would also pass if both lines froze.
use battlesim::World;

#[test]
fn the_grade_distinguishes_passing_from_dressing_the_line() {
    use battlesim::{geom::V2, world::Disposition};

    let mut w = World::from_json(include_str!("../../../scenarios/tests/interp_lines_pass.json")).unwrap();
    let north = w.cmd_ix["north"];
    let south = w.cmd_ix["south"];
    w.hist.t = vec![1800.0];
    for (i, x, y) in [(north, 766.0, 900.0), (south, 776.0, 1300.0)] {
        w.hist.cmd_pos[i] = vec![Some(V2::new(x, y))];
        w.hist.cmd_disp[i] = vec![Some(Disposition { depth: 11.8, ..Default::default() })];
    }
    let passes = |w: &World, id: &str| w.evaluate().iter().find(|c| c.id == id).unwrap().pass;
    // Motionless but perfectly separated ranks have not passed.
    assert!(!passes(&w, "exchanged"));
    // A second rank behind the leader can leave the mean position
    // nearly correct while failing to restore the line.
    w.hist.cmd_pos[north][0] = Some(V2::new(766.0, 1294.1));
    w.hist.cmd_pos[south][0] = Some(V2::new(776.0, 900.0));
    w.hist.cmd_disp[north][0].as_mut().unwrap().depth = 23.6;
    assert!(passes(&w, "exchanged"));
    assert!(!passes(&w, "north_dressed"));
    assert!(passes(&w, "south_dressed"));
    w.hist.cmd_disp[north][0].as_mut().unwrap().depth = 11.8;
    assert!(passes(&w, "north_dressed"));
}

#[test]
fn closed_lines_make_room_to_pass_each_other() {
    use battlesim::scenario::{Scenario, Target};
    use battlesim::world::Act;

    let scenario = Scenario::parse(include_str!("../../../scenarios/tests/interp_lines_pass.json")).unwrap();
    // Keep the original lattice 3 march as the reference even if defaults change.
    for (lattice, spacing, offset) in [
        (3.0, 0.0, 10.0),
        (3.0, 1.0, 10.0),
        (3.0, 2.0, 10.0),
        (4.0, 2.0, 10.0),
        (3.0, 2.0, -10.0),
    ] {
        let mut sc = scenario.clone();
        if offset < 0.0 {
            // Approach from the opposite side of the north line's slots.
            let south = sc.oob.iter_mut().find(|c| c.id == "south").unwrap();
            south.units[0].line = Some([[690.0, 1300.0], [822.0, 1300.0]]);
            south.initial.as_mut().unwrap().target = Some(Target::Pos([756.0, 900.0]));
        }
        let mut w = World::new(sc, Some(1)).unwrap();
        w.tun.lattice_k = lattice;
        w.tun.march_spacing_k = spacing;
        // Each 132 m deployment is divided into four 33 m slots. The
        // nominal 36 m fronts fit those slots by deepening the ranks.
        let north = &w.cmds[w.cmd_ix["north"]].all_elements;
        let south = &w.cmds[w.cmd_ix["south"]].all_elements;
        for (units, y) in [(north, 900.0), (south, 1300.0)] {
            assert_eq!(units.len(), 4);
            for &i in units {
                let e = &w.els[i];
                assert!((e.pos.y - y).abs() < 0.01, "{}: y={}", e.name, e.pos.y);
                assert!((e.width - 33.0).abs() < 0.01, "{}: width={}", e.name, e.width);
            }
            for pair in units.windows(2) {
                let gap = w.els[pair[0]].obb().gap(&w.els[pair[1]].obb());
                assert!(gap.abs() < 0.01, "expected adjacent maniples to touch, got {gap} m");
            }
        }
        for (&a, &b) in north.iter().zip(south) {
            assert!((w.els[b].pos.x - w.els[a].pos.x - offset).abs() < 0.01);
        }

        // Giving way can shift a Hold goal. Keep a separate copy of the
        // actual orders for the arrival test, including the mirrored run.
        let stations: Vec<_> = w.els.iter().map(|e| {
            battlesim::geom::V2::new(e.pos.x, 2200.0 - e.pos.y)
        }).collect();

        w.inv = Some(Default::default());
        while !w.ended {
            w.step();
        }

        let case = format!("lattice {lattice}, march spacing {spacing}, offset {offset}");
        assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0, "{case}");
        for (line, direction) in [("north", 1.0), ("south", -1.0)] {
            let units = &w.cmds[w.cmd_ix[line]].all_elements;
            assert_eq!(units.len(), 4);
            for &i in units {
                let e = &w.els[i];
                assert!(e.fighting() && e.men > 0.0, "{case}: {} missing", e.name);
                let beyond = direction * (e.pos.y - 1100.0);
                assert!(beyond >= 50.0, "{case}: {} stopped at y={}", e.name, e.pos.y);
                if spacing > 0.0 {
                    let gap = e.pos.dist(stations[i]);
                    assert!(gap <= e.obb().radius(), "{case}: {} stopped {gap} m from its goal", e.name);
                    assert_eq!(e.act, Act::Idle, "{case}: {} has not settled", e.name);
                }
            }
        }
    }
}

#[test]
fn open_intervals_allow_straight_passage() {
    use battlesim::scenario::{Scenario, Target};

    let mut sc = Scenario::parse(include_str!("../../../scenarios/tests/interp_lines_pass.json")).unwrap();
    // Keep all 120 men. Ten files at 1.8 m and a 24 m interval give
    // each maniple a 42 m pitch. Offset the returning line by half a pitch.
    for (line, x, y, end) in [("north", 766.0, 900.0, 1300.0), ("south", 787.0, 1300.0, 900.0)] {
        let cmd = sc.oob.iter_mut().find(|c| c.id == line).unwrap();
        cmd.units[0].ranks = Some(12.0);
        cmd.units[0].line = Some([[x - 84.0, y], [x + 84.0, y]]);
        cmd.initial.as_mut().unwrap().target = Some(Target::Pos([x, end]));
    }

    for spacing in [0.0, 2.0] {
        let mut w = World::new(sc.clone(), Some(1)).unwrap();
        w.tun.lattice_k = 3.0;
        w.tun.march_spacing_k = spacing;
        let mut goals = Vec::new();
        for (line, end) in [("north", 1300.0), ("south", 900.0)] {
            let units = &w.cmds[w.cmd_ix[line]].all_elements;
            assert_eq!(units.len(), 4);
            for &i in units {
                let e = &w.els[i];
                assert!((e.width - 18.0).abs() < 0.01, "{} width {}", e.name, e.width);
                goals.push((i, e.pos.x, end));
            }
            for pair in units.windows(2) {
                let (a, b) = (&w.els[pair[0]], &w.els[pair[1]]);
                let gap = b.pos.x - a.pos.x - (a.width + b.width) * 0.5;
                assert!((gap - 24.0).abs() < 0.01, "{line} gap {gap}");
            }
        }
        for (&(_, north, _), &(_, south, _)) in goals[..4].iter().zip(&goals[4..]) {
            assert!((south - north - 21.0).abs() < 0.01);
        }

        w.inv = Some(Default::default());
        while !w.ended {
            w.step();
            for &(i, x, _) in &goals {
                let e = &w.els[i];
                assert!((e.pos.x - x).abs() < 1.0, "spacing {spacing}: {} left its lane at {} s", e.name, w.t);
            }
        }
        assert_eq!(w.inv.as_ref().unwrap().friend_ovl, 0);
        for (i, _, y) in goals {
            let e = &w.els[i];
            assert!((e.pos.y - y).abs() < 5.0, "spacing {spacing}: {} ended at y={}, expected {y}", e.name, e.pos.y);
        }
    }
}
