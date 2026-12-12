//! Exercise dispatch directly. The routes under comparison are all 1 km long.
use battlesim::{scenario::OrderSpec, World};

fn field() -> World {
    let mut w = World::from_json(r#"{
        "name":"Couriers","libraries":["ancient"],"era":"ancient","seed":1,
        "start":"06:00","duration_h":1,"dt":2,"map":{"width":1600,"height":1600,"cell":20},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"hq","name":"HQ","side":"a","units":[{"type":"roman_legionary","men":100,"facing":0,"at":[200,200]}]},
            {"id":"left","name":"Left","side":"a","units":[{"type":"roman_legionary","men":100,"facing":0,"at":[1200,200]}]},
            {"id":"wing","name":"Wing","side":"a","units":[{"type":"roman_legionary","men":100,"facing":0,"at":[1200,1200]}]},
            {"id":"right","name":"Right","side":"a","units":[{"type":"roman_legionary","men":100,"facing":0,"at":[200,1200]}]},
            {"id":"foe","name":"Foe","side":"b","units":[{"type":"roman_legionary","men":100,"facing":0,"at":[700,700]}]}
        ],
        "script":[{"at":"06:40","from":"hq","to":"right","order":{"kind":"hold"}}]
    }"#).unwrap();
    w.tun.order_loss = 49.0; // 49% base + 1% for distance exercises both riders.
    w
}

fn send(w: &mut World, from: &str, to: &str) -> Vec<(bool, f32)> {
    let to = w.cmd_ix[to];
    w.send_order(Some(w.cmd_ix[from]), to, OrderSpec::default(), "hold".into());
    w.cmds[to].inbox.drain(..).map(|m| (m.lost, m.eta)).collect()
}

#[test]
fn unrelated_orders_script_entries_and_events_leave_both_riders_unchanged() {
    let (mut a, mut b) = (field(), field());
    let (mut sender_differs, mut recipient_differs) = (false, false);
    for tick in 0..16 {
        for w in [&mut a, &mut b] {
            w.tick = tick;
            w.t = tick as f32 * w.dt;
        }
        if tick == 4 {
            b.script.clear();
        }
        b.event("observation", 0, -1, -1, "unrelated event".into());
        let control = send(&mut a, "hq", "left");
        sender_differs |= send(&mut b, "wing", "left") != control;
        recipient_differs |= send(&mut b, "hq", "right") != control;
        assert_eq!(control, send(&mut b, "hq", "left"));
        send(&mut b, "hq", "left"); // this extra dispatch must expire by the next tick
    }
    assert!(sender_differs && recipient_differs);
}

#[test]
fn same_route_orders_have_distinct_draws_and_a_retry_keeps_its_delay() {
    let mut w = field();
    // With this seed the first replacement arrives, the next is lost.
    let first = send(&mut w, "hq", "left");
    let second = send(&mut w, "hq", "left");
    let third = send(&mut w, "hq", "left");
    assert_eq!(first.len(), 2);
    assert!(first[0].0 && !first[1].0);
    assert_eq!(first[1].1 - first[0].1, 1050.0); // 17.5 minutes for default skill
    assert_eq!(second, [(true, first[0].1), (true, first[1].1)]);
    assert_eq!(third, [(false, first[0].1)]);
}
