//! Hydaspes, seed 1. Keeping the scattered riders' offsets put a returning
//! squadron at y=2405 on an order to re-form at y=1620. An Attack also let
//! the Companions get a new objective before the horse archers went in.
use battlesim::{
    geom::V2,
    scenario::{Condition, DeployKind, OrderKind, Scenario, Target},
    world::{MState, Mode},
    World,
};

#[test]
fn both_wings_form_lines_after_the_sortie_before_their_later_attacks() {
    let mut sc = Scenario::parse(include_str!("../../../scenarios/hydaspes.json")).unwrap();
    // Only distribute orders. There is no movement or terrain query in this fixture.
    sc.map.dem = None;
    let mut w = World::new(sc, Some(1)).unwrap();

    // Rounded positions from separate samples just before the two orders.
    // One Bactrian squadron has rallied by the time its child order arrives.
    let riders = w.cmds[w.cmd_ix["mac_bact"]].elements.clone();
    let archers = w.cmds[w.cmd_ix["mac_horsearch"]].elements.clone();
    for (&i, (x, y)) in riders.iter().zip([(2928., 1617.), (2584., 1252.), (2662., 1205.), (3158., 2585.)]) {
        w.els[i].pos = V2::new(x, y);
    }
    w.els[riders[1]].state = MState::Rallying;
    w.els[riders[2]].state = MState::Routing;
    for (&i, (x, y)) in archers.iter().zip([(2404., 1832.), (2402., 1833.), (2399., 1828.), (2396., 1812.), (2450., 1623.)]) {
        w.els[i].pos = V2::new(x, y);
    }

    for (name, x, y, next_attack) in [
        ("mac_alex", 2100., 1620., "07:50"),
        ("mac_horsearch", 1800., 1560., "07:40"),
    ] {
        let entry = |at: &str| &w.script.iter()
            .find(|s| s.entry.to == name && s.entry.at.as_deref() == Some(at)).unwrap().entry;
        let reform = entry("07:05");
        assert!(matches!(&reform.when, Some(Condition::Routed { command, .. }) if command == "ind_son"));
        assert_eq!(entry(next_attack).order.kind, OrderKind::Attack);
        let order = reform.order.clone();
        assert_eq!(order.kind, OrderKind::Move);
        assert_eq!(order.deploy, Some(DeployKind::Line));
        assert_eq!(order.facing, Some(180.));
        assert_eq!(order.pursue, Some(false));
        assert!(matches!(&order.target, Some(Target::Pos(p)) if *p == [x, y]));

        let c = w.cmd_ix[name];
        w.set_order(c, order, true);
        w.execute_orders();
        // Let the subcommands process the order, without advancing the battle.
        for &child in &w.cmds[c].children {
            w.t = w.t.max(w.cmds[child].order.as_ref().unwrap().ready_t);
        }
        w.els[riders[1]].state = MState::Shaken;
        w.execute_orders();
        let mut line = w.cmds[c].all_elements.clone();
        line.sort_by(|&a, &b| w.els[a].slot.x.total_cmp(&w.els[b].slot.x));
        assert!(line.len() > 1);
        for &i in &line {
            let e = &w.els[i];
            assert_eq!(e.mode, Mode::Move, "{}", e.name);
            assert_eq!(e.goal, e.slot);
            assert!((e.slot.y - y).abs() < 0.01, "{} got {:?}", e.name, e.slot);
            assert!((e.goal_facing - std::f32::consts::PI).abs() < 1e-5);
            assert!(!e.pursue_ok && e.charge.is_none());
        }
        for pair in line.windows(2) {
            let (a, b) = (&w.els[pair[0]], &w.els[pair[1]]);
            assert!(b.slot.x - a.slot.x + 0.01 >= (a.width + b.width) * 0.5,
                "{} and {} share a station", a.name, b.name);
        }
    }
}
