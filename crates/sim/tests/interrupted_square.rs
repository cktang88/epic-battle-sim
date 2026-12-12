//! In cav_vs_square (seed 1, lattice 4, march spacing 2) a charge broke the
//! battalion at 16:26:56, precisely when movement would have closed its square.
use battlesim::{
    geom::V2,
    world::{Act, MState},
    World,
};

const SCENE: &str = include_str!("../../../scenarios/tests/cav_vs_square.json");

fn last_step() -> World {
    let mut w = World::from_json(SCENE).unwrap();
    w.seed = 1;
    // Let movement set up the ordinary drill and its target footprint.
    w.els[4].men = 541.;
    w.els[4].form_target = w.reg.formation("square").unwrap();
    w.els[4].form_left = -1.;
    w.rebuild_grid();
    w.movement_phase();
    assert!(w.els[4].form_left > w.dt);

    // Restore the last two seconds of the change and the incoming charge.
    w.t = 1616.;
    w.tick = 808;
    let foot = &mut w.els[4];
    foot.form_left = w.dt;
    foot.pos = V2::new(973.8, 901.6);
    foot.width = 27.3;
    foot.depth = 23.8;
    foot.morale = 0.84;
    foot.fatigue = 0.04;
    let horse = &mut w.els[0];
    horse.pos = V2::new(980.7, 934.1);
    horse.facing = (-12.1_f32).to_radians();
    horse.width = 66.;
    horse.cohesion = 0.93;
    horse.charge = Some(4);
    horse.act = Act::Charging;
    for e in &mut w.els {
        e.ph.p0 = e.pos;
        e.ph.cap = -1.;
    }
    w.rebuild_grid();
    w
}

#[test]
fn breaking_before_contact_interrupts_the_last_step_into_square() {
    let mut w = last_step();
    let line = w.els[4].form;
    w.resolve_charges();
    assert_eq!(w.els[4].state, MState::Routing);
    assert_eq!(w.els[4].broken_by_cav_in, Some(line));
    w.movement_phase();
    let foot = &w.els[4];
    assert_eq!((foot.form, foot.form_target, foot.form_left), (line, line, 0.));
    assert!(!w.events.iter().any(|ev| ev.kind == "formed_square"));
}

#[test]
fn a_battalion_that_still_stands_closes_its_square() {
    let mut w = last_step();
    w.els[0].pos.y += 40.;
    w.els[0].ph.p0 = w.els[0].pos;
    w.rebuild_grid();
    w.resolve_charges();
    w.movement_phase();
    assert_eq!(w.els[4].state, MState::Steady);
    assert_eq!(w.els[4].form, w.reg.formation("square").unwrap());
    assert_eq!(w.events.iter().filter(|ev| ev.kind == "formed_square").count(), 1);
}

#[test]
fn broken_troops_abandon_the_drill_without_instantly_redressing_the_line() {
    for left in [-1., 12.] {
        let mut w = last_step();
        w.tick = 814; // #4's periodic footprint update also falls on this tick.
        let foot = &mut w.els[4];
        foot.state = MState::Broken;
        foot.form_left = left;
        let dims = (foot.width, foot.depth);
        w.movement_phase();
        let foot = &w.els[4];
        assert_eq!((foot.form_target, foot.form_left), (foot.form, 0.));
        assert_eq!((foot.width, foot.depth), dims);
    }
}
