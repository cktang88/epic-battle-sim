//! Micro test of Tuning::frame_k: in perception the frontal corridor (lat_excess of the front-enemy
//! score) is measured across the body's own front (its facing), the frame the `behind` term and the
//! fire arc already use; at 0 it is across its order's axis. A body whose order axis is north has
//! wheeled to face east (as a Hold wheel or front_threat leaves it). One enemy stands 220 m north (on
//! the axis, off the new front's corridor), one 160 m east (before the new front, off the axis).

fn scenario() -> String {
    let cmd = |id: &str, side: &str, x: f32, y: f32, facing: f32| {
        format!(
            r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
            "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"{id}","facing":{facing},"formation":"hoplite_phalanx","ranks":8,"at":[{x},{y}]}}],"initial":{{"kind":"hold","immediate":true}}}}"#
        )
    };
    format!(
        r#"{{"name":"frame micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{},{}],"checkpoints":[]}}"#,
        cmd("me", "a", 1000.0, 1000.0, 0.0),
        cmd("north", "b", 1000.0, 780.0, 180.0),
        cmd("east", "b", 1160.0, 1000.0, 270.0),
    )
}

/// The front enemy of the body after 20 s, its facing held east and its axis north.
fn front_enemy(frame: f32) -> String {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.frame_k = frame;
    let i = w.els.iter().position(|e| e.name == "me").unwrap();
    while w.t < 20.0 {
        w.els[i].axis = 0.0;
        w.els[i].facing = 90f32.to_radians();
        w.els[i].goal_facing = 90f32.to_radians();
        w.step();
    }
    w.els[i].front_enemy.map(|(j, _)| w.els[j as usize].name.clone()).unwrap_or_default()
}

#[test]
fn front_enemy_is_before_the_bodys_own_front() {
    let on = front_enemy(1.0);
    let off = front_enemy(0.0);
    eprintln!("front enemy of a body facing east, axis north: frame_k 1 {on}, 0 {off}");
    assert_eq!(on, "east");
    assert_eq!(off, "north");
}
