//! Micro test of Tuning::charge_screen_k: a Shock body within charge distance of its enemy, with a
//! formed friend standing across the way between them, does not charge through its own men; it
//! closes up behind the friend in order and waits (a charge is a run at an enemy in the open,
//! charge_nerve.md; Leuctra s1: the Theban column stood 'Charging' at 0 m/s behind its own horse).
//! One hoplite block attacks an enemy block; a friendly block holds between them.

fn scenario() -> String {
    let cmd = |id: &str, side: &str, y: f32, facing: f32, init: &str| {
        format!(
            r#"{{"id":"{id}","name":"{id}","side":"{side}","leader":{{"name":"{id} leader","skill":0.6}},"experience":0.6,"motivation":0.3,"rest":0.9,
            "units":[{{"type":"greek_hoplite","count":1,"men":400,"name":"{id}","facing":{facing},"formation":"hoplite_phalanx","ranks":8,"at":[1000,{y}]}}],"initial":{init}}}"#
        )
    };
    format!(
        r#"{{"name":"charge_screen micro","libraries":["ancient"],"era":"ancient","start":"08:00","duration_h":0.2,"dt":2,
        "map":{{"width":2000,"height":2000,"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":180}},{{"id":"b","name":"B","retreat_bearing":0}}],
        "oob":[{},{},{}],"checkpoints":[]}}"#,
        cmd("att", "a", 1480.0, 0.0, r#"{"kind":"attack","target":"foe","immediate":true}"#),
        cmd("screen", "a", 1440.0, 0.0, r#"{"kind":"hold","immediate":true}"#),
        cmd("foe", "b", 1390.0, 180.0, r#"{"kind":"hold","immediate":true}"#),
    )
}

/// Ticks in the first 60 s that the attacker spent Charging, and the worst overlap (m) of its box
/// with the screening friend's.
fn run(screen: f32) -> (u32, f32) {
    let mut w = battlesim::World::from_json(&scenario()).unwrap();
    w.tun.charge_screen_k = screen;
    let a = w.els.iter().position(|e| e.name == "att").unwrap();
    let s = w.els.iter().position(|e| e.name == "screen").unwrap();
    let (mut charging, mut worst) = (0, 0.0f32);
    while w.t < 60.0 {
        w.step();
        if w.els[a].act == battlesim::world::Act::Charging {
            charging += 1;
        }
        // overlap along the line between them: depth of the attacker's front past the friend's rear
        let (ea, es) = (&w.els[a], &w.els[s]);
        let ov = (ea.pos.y - 0.5 * ea.depth) - (es.pos.y + 0.5 * es.depth);
        worst = worst.max(-ov);
    }
    (charging, worst)
}

#[test]
fn no_charge_through_own_men() {
    let on = run(1.0);
    let off = run(0.0);
    eprintln!("(ticks Charging, worst overlap m) charge_screen_k 1 {on:?}, 0 {off:?}");
    // off (old): it sets Charging into its own men
    assert!(off.0 > 5, "off: {off:?}");
    // on: it never charges while the friend stands across the way, and stands off the friend
    assert_eq!(on.0, 0, "on: {on:?}");
    assert!(on.1 < 0.5, "on: {on:?}");
}

/// The same friend stands between us and an enemy behind our right flank.
/// They touch front to front and our northward route is open.
fn flank_fight(target: serde_json::Value, enemy_x: f32) -> battlesim::World {
    flank_fight_with_support(target, enemy_x, false)
}

fn flank_fight_with_support(target: serde_json::Value, enemy_x: f32, support: bool) -> battlesim::World {
    use serde_json::json;
    let mut spec: serde_json::Value = serde_json::from_str(&scenario()).unwrap();
    let cmds = spec["oob"].as_array_mut().unwrap();
    cmds[0]["initial"]["target"] = target;
    cmds[1]["units"][0]["at"] = json!([1110, 1520]);
    cmds[1]["units"][0]["facing"] = json!(90);
    cmds[2]["units"][0]["at"] = json!([enemy_x, 1520]);
    cmds[2]["units"][0]["facing"] = json!(270);
    if support {
        let mut rear = cmds[1].clone();
        rear["id"] = json!("rear");
        rear["units"][0]["name"] = json!("rear");
        rear["units"][0]["at"] = json!([1060, 1510]);
        cmds.push(rear);
    }
    let mut w = battlesim::World::from_json(&spec.to_string()).unwrap();
    for _ in 0..w.tun.perceive_every {
        w.step();
    }
    w
}

#[test]
fn a_second_screen_does_not_hide_the_friend_in_contact() {
    use battlesim::world::Act;
    use serde_json::json;
    let w = flank_fight_with_support(json!([1000, 500]), 1119., true);
    assert!(w.els[2].contacts.iter().any(|c| c.0 == 1));
    assert!(w.els[3].contacts.is_empty());
    let span = |k: usize| w.els[k].obb().seg_span(w.els[0].pos, w.els[2].pos).unwrap();
    assert!(span(3).1 < span(1).0);
    assert_eq!(w.els[0].front_enemy.unwrap().0, 2);
    assert_eq!(w.els[0].eng_tgt, None);
    assert_eq!(w.els[0].act, Act::Moving);
    assert_eq!(w.els[0].goal, w.els[0].slot);
}

#[test]
fn a_screened_fight_behind_the_advance_does_not_hold_the_column() {
    use battlesim::world::Act;
    use serde_json::json;
    let mut w = flank_fight(json!([1000, 500]), 1119.);
    assert!(w.els[2].contacts.iter().any(|c| c.0 == 1));
    let (j, gap) = w.els[0].front_enemy.unwrap();
    assert_eq!(j, 2);
    assert!((80.0..105.0).contains(&gap), "{gap}");
    assert_eq!(w.els[0].eng_tgt, None);
    assert_eq!(w.els[0].act, Act::Moving);
    assert_eq!(w.els[0].goal, w.els[0].slot);
    w.advance(60. - w.t);
    assert!(w.els[0].pos.y < 1450., "{:?}", w.els[0].pos);
}

#[test]
fn a_fight_ahead_a_named_foe_and_an_unengaged_enemy_still_matter() {
    use serde_json::json;
    // Same positions, but now our station is beyond the two locked fronts.
    let ahead = flank_fight(json!([1800, 1750]), 1119.);
    assert_eq!(ahead.els[0].eng_tgt, Some(2));
    let named = flank_fight(json!("foe"), 1119.);
    assert_eq!(named.els[0].eng_tgt, Some(2));
    let free = flank_fight(json!([1000, 500]), 1126.);
    assert!(free.els[2].contacts.is_empty());
    assert_eq!(free.els[0].eng_tgt, Some(2));
}

#[test]
fn finish_an_open_charge_when_the_nearer_enemy_is_screened() {
    use battlesim::world::{Act, MState};
    use serde_json::json;
    for case in ["clear", "blocked", "routing", "threat"] {
        let mut spec: serde_json::Value = serde_json::from_str(&scenario()).unwrap();
        let cmds = spec["oob"].as_array_mut().unwrap();
        cmds[0]["initial"]["target"] = json!([1000, 1200]);
        cmds[1]["units"][0]["at"] = json!([if case == "blocked" { 1004 } else { 1038 }, 1455]);
        cmds[2]["units"][0]["at"] = json!([1040, 1430]);
        let mut open = cmds[2].clone();
        open["id"] = json!("open");
        open["units"][0]["name"] = json!("open");
        open["units"][0]["at"] = json!([980, 1415]);
        cmds.push(open);
        let mut w = battlesim::World::from_json(&spec.to_string()).unwrap();
        w.execute_orders();
        w.els[0].act = Act::Charging;
        w.els[0].charge = Some(3);
        w.els[0].eng_tgt = Some(3);
        if case == "routing" {
            w.els[3].state = MState::Routing;
        }
        if case == "threat" {
            w.els[2].charge = Some(0);
        }
        w.rebuild_grid();
        w.perceive();
        assert_eq!(w.els[0].front_enemy.unwrap().0, 2);
        w.decide();
        assert_eq!(w.els[0].charge == Some(3), case == "clear", "{case}: {:?}", w.els[0].act);
    }
}
