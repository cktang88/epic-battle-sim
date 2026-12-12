//! Micro tests of Tuning::wing_pursuit_k and recall_rear_k: horse ordered to pursue rides the beaten
//! horse down as far as its horses last, not 500 m; led back, it comes on against the rear of the
//! main fight. World: scenarios/tests/horse_return_rear.json (West horse 4 x 300 beats East horse
//! 2 x 120, which flees east; the foot lines locked 1 km to the west, East foot facing south).

use battlesim::world::Act;

fn world(wing: f32, rear: f32) -> battlesim::World {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/horse_return_rear.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.wing_pursuit_k = wing;
    w.tun.recall_rear_k = rear;
    w.tun.last_stand_k = 1.0;
    w
}

struct Out {
    /// furthest a West horse body got from where its pursuit set out, while pursuing (m)
    ran: f32,
    /// a West horse body followed the fugitives off the map
    off_map: bool,
    /// when the West horse was led back from the pursuit, and the y of the last point on its way
    recall: Option<(f32, Option<f32>)>,
    /// the aspect (0 front, 1 flank, 2 rear) on which the West horse first struck the East foot
    struck: Option<u8>,
}

fn run(wing: f32, rear: f32) -> Out {
    let mut w = world(wing, rear);
    let horse: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("West horse")).collect();
    let c = w.els[horse[0]].cmd;
    let efoot: Vec<usize> = (0..w.els.len()).filter(|&i| w.els[i].name.starts_with("East foot")).collect();
    let mut out = Out { ran: 0.0, off_map: false, recall: None, struck: None };
    let mut seen = 0;
    while w.t < 7200.0 {
        w.step();
        for &i in &horse {
            let e = &w.els[i];
            if e.act == Act::Pursuing {
                out.ran = out.ran.max(e.pos.dist(e.pursue_origin));
            }
            if !e.present && e.off_until > 0.0 {
                out.off_map = true;
            }
        }
        if out.recall.is_some() && out.struck.is_none() {
            for &k in &efoot {
                if let Some(c) = w.els[k].contacts.iter().find(|c| horse.contains(&(c.0 as usize))) {
                    out.struck = Some(c.1);
                }
            }
        }
        for ev in &w.events[seen..] {
            if ev.kind == "recall" && ev.cmd == c as i32 && out.recall.is_none() {
                let o = w.cmds[c].order.as_ref().unwrap();
                out.recall = Some((w.t, o.spec.via.last().map(|p| p[1])));
            }
        }
        seen = w.events.len();
    }
    out
}

#[test]
fn wing_pursuit_rides_on() {
    let off = run(0.0, 0.0);
    let on = run(1.0, 0.0);
    eprintln!("wing_pursuit_k 0: ran {:.0} m off_map {} recall {:?}; 1: ran {:.0} m off_map {} recall {:?}", off.ran, off.off_map, off.recall, on.ran, on.off_map, on.recall);
    assert!(off.ran <= 560.0, "ordered pursuit stops at 500 m: {}", off.ran);
    assert!(on.ran > 600.0 || on.off_map, "wing pursuit rides on: {} m, off map {}", on.ran, on.off_map);
}

#[test]
fn only_rallied_horse_wait_for_a_fresh_attack_order() {
    use battlesim::world::Mode;

    let mut w = world(1.0, 1.0);
    w.tun.rally_recharge = 1.0;
    w.step();
    let c = w.cmd_ix["whorse"];
    let i = w.cmds[c].elements[0];
    let order = w.cmds[c].order.as_ref().unwrap();
    assert_eq!(order.ready_t, 0.0);
    let attack = order.spec.clone();

    // A returning pursuer that never broke takes up the initial attack again.
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Attack);
    assert_eq!(w.els[i].goal, w.els[i].slot);

    // After a real rout the same order is spent, until the commander renews it.
    w.els[i].routs = 1;
    w.els[i].rout_t = w.t;
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Hold);
    assert_eq!(w.els[i].goal, w.els[i].pos);
    w.step();
    w.set_order(c, attack, true);
    w.execute_orders();
    w.rejoin_order(i);
    assert_eq!(w.els[i].mode, Mode::Attack);
}

#[test]
fn a_named_attack_changes_quarry_only_when_distributed() {
    use battlesim::scenario::{OrderKind, OrderSpec, Target};

    let mut w = world(1.0, 1.0);
    let c = w.cmd_ix["whorse"];
    let old = w.cmd_ix["ehorse"];
    let new = w.cmd_ix["efoot"];
    let i = w.cmds[c].elements[0];
    // Both enemies are beyond ordinary engagement range but close enough
    // to ride for by name. Neither is a local threat forcing the choice.
    for &j in &w.cmds[old].elements {
        w.els[j].pos.x += 700.;
    }
    w.step();
    let selected = |w: &battlesim::World| w.els[i].eng_tgt.map(|j| w.els[j as usize].cmd);
    assert_eq!(selected(&w), Some(old));

    // Replacements can themselves be superseded before distribution.
    for kind in [OrderKind::Attack, OrderKind::Hold, OrderKind::Attack] {
        let target = (kind == OrderKind::Attack).then(|| Target::Named("efoot".into()));
        w.set_order(c, OrderSpec { kind, target, pursue: Some(false), ..Default::default() }, false);
        w.step();
        assert!(!w.cmds[c].order.as_ref().unwrap().distributed);
        assert!(!w.told_not_to_pursue(i));
        assert_eq!(selected(&w), Some(old));
    }
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.step();
    assert!(w.cmds[c].order.as_ref().unwrap().distributed);
    assert!(w.told_not_to_pursue(i));
    assert_eq!(selected(&w), Some(new));

    // A fresh order to pursue cannot lift a prohibition early either.
    w.set_order(c, OrderSpec { kind: OrderKind::Hold, ..Default::default() }, false);
    assert!(w.told_not_to_pursue(i));
    w.t = w.cmds[c].order.as_ref().unwrap().ready_t;
    w.execute_orders();
    assert!(!w.told_not_to_pursue(i));
}

#[test]
fn recalling_a_wing_does_not_send_it_straight_at_the_foot_before_the_route_arrives() {
    use battlesim::world::MState;

    let mut w = world(1.0, 1.0);
    let c = w.cmd_ix["whorse"];
    let i = w.cmds[c].elements[0];
    let foot = w.cmd_ix["efoot"];
    let quarry = w.cmd_ix["ehorse"];
    w.step();
    for &j in &w.cmds[quarry].elements {
        w.els[j].state = MState::Gone;
        w.els[j].routed_once = true;
    }
    for &j in &w.cmds[foot].elements {
        w.els[j].melee_any = true;
    }
    w.cmds[c].pursued = true;
    w.tick = 5;
    w.t = 10.;
    w.recall_pursuit();
    let o = w.cmds[c].order.as_ref().unwrap();
    let ready = o.ready_t;
    assert!(ready > w.t && !o.distributed && !o.spec.via.is_empty());
    w.step();
    assert!(w.els[i].via.is_empty());
    assert_eq!(w.els[i].eng_tgt, None, "the riders cannot know the new target yet");
    w.t = ready;
    w.step();
    assert!(w.cmds[c].order.as_ref().unwrap().distributed);
    assert!(!w.els[i].via.is_empty());
    assert_eq!(w.els[i].eng_tgt, None, "follow the rear approach first");
}

#[test]
fn recall_comes_on_the_rear() {
    let off = run(1.0, 0.0);
    let on = run(1.0, 1.0);
    eprintln!("recall_rear_k 0: recall {:?} struck {:?}; 1: recall {:?} struck {:?}", off.recall, off.struck, on.recall, on.struck);
    let (_, via) = on.recall.expect("the horse is led back");
    // East foot stands at y 2000 facing south (180): its rear is north, at smaller y
    let y = via.expect("a way round onto the rear");
    assert!(y < 1990.0, "the last waypoint is behind the East line: y {y}");
    assert_eq!(on.struck, Some(2), "it falls on the rear of the locked line");
}
