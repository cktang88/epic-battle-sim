//! A commander's fighting post can be outside the wing he commands.
use battlesim::{combat::Cause, World};
use serde_json::{json, Value};

fn posted(post: &str) -> Result<World, String> {
    let mut sc: Value = serde_json::from_str(include_str!("../../../scenarios/tests/break_news_far_wing.json")).unwrap();
    let leader = &mut sc["oob"][1]["children"][1]["leader"];
    leader["with"] = json!(post);
    leader["leads_from_front"] = json!(true);
    let mut w = World::from_json(&sc.to_string())?;
    w.step(); // populate the spatial index
    Ok(w)
}

// Give a leader in this body a certain first wound on the selected roll.
// Another check of the same hit uses the same roll and would kill him.
fn wound_if_present(w: &mut World, c: usize, body: usize) {
    w.kill_over = 0.0;
    w.tun.leader_kill_k = 1.0;
    w.tun.leader_risk_k = 1.0;
    w.tun.chief_shield_k = 0.0;
    w.seed = (0..100).find(|&seed| {
        w.seed = seed;
        w.rng(0x1EAD0 ^ c as u64, body as u64).f32() < 0.5
    }).unwrap();
    w.casualties(body, w.els[body].men * 0.5, Cause::Fire, 0.0);
}

#[test]
fn visiting_leader_shares_the_danger_of_his_actual_post() {
    let mut w = posted("snear").unwrap();
    let (far, near) = (w.cmd_ix["sfar"], w.cmd_ix["snear"]);
    let guard = w.leader_with(w.lead(far).unwrap().pos, w.cmds[far].side).unwrap();
    assert_eq!(w.els[guard].cmd, near);
    let own = w.cmds[far].elements[0];
    wound_if_present(&mut w, far, own);
    assert!(!w.lead(far).unwrap().wounded);
    wound_if_present(&mut w, far, guard);
    assert!(w.lead(far).unwrap().wounded && w.lead(far).unwrap().alive);
    assert!(w.events.iter().any(|e| e.kind == "leader_wounded" && e.cmd == far as i32 && e.el == guard as i32));
}

#[test]
fn posting_to_parent_does_not_double_count_a_hit_on_own_body() {
    let mut w = posted("sarmy").unwrap();
    let c = w.cmd_ix["sfar"];
    let own = w.cmds[c].elements[0];
    w.lead_mut(c).unwrap().pos = w.els[own].pos;
    wound_if_present(&mut w, c, own);
    assert!(w.lead(c).unwrap().wounded && w.lead(c).unwrap().alive);
}

#[test]
fn post_must_name_an_existing_friendly_command() {
    for id in ["missing", "na"] {
        let err = posted(id).err().expect("invalid post accepted");
        assert!(err.contains("sfar") && err.contains(id), "{err}");
    }
}
