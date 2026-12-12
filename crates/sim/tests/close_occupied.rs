//! A neighbour can turn out of alignment while still holding the line.
use battlesim::{world::MState, World};

fn line() -> World {
    let mut w = World::from_json(include_str!("../../../scenarios/tests/close_interval.json")).unwrap();
    w.execute_orders();
    w
}

fn sidestep(mut w: World) -> f32 {
    w.rebuild_grid();
    w.perceive();
    w.decide();
    let end = &w.els[0];
    end.goal.x - end.pos.x
}

#[test]
fn the_end_closes_a_vacated_station_but_not_through_a_wheeled_neighbour() {
    let mut departed = line();
    departed.els[1].state = MState::Gone;
    assert!((sidestep(departed) - 55.).abs() < 0.01);

    // Both positions are outside the 3 m dressing tolerance. Only the
    // nearer block still spans the path of the proposed 55 m sidestep.
    for (behind, expected) in [(4., 0.), (40., 55.)] {
        let mut w = line();
        let levy = &mut w.els[1];
        levy.state = MState::Steady;
        levy.morale = 0.8;
        levy.facing = 90_f32.to_radians();
        levy.pos.y -= behind;
        levy.goal = levy.pos;
        assert!((sidestep(w) - expected).abs() < 0.01, "neighbour {behind} m behind the line");
    }
}
