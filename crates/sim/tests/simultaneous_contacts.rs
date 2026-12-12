//! Separate attacks can each reach the legions without ever closing the ring.
use battlesim::{fidelity::EngMin, World};
use serde_json::{json, Value};

fn scenario(contacts: Value, before_break: &str) -> Result<World, String> {
    let spec = json!({
        "name":"Two flanks and the rear", "libraries":["ancient"],
        "start":"08:00", "duration_h":0.1, "dt":2,
        "map":{"width":1000,"height":1000},
        "sides":[{"id":"car","name":"Carthage","retreat_bearing":180},
                 {"id":"rom","name":"Rome","retreat_bearing":0}],
        "oob":[
            {"id":"west","name":"West","side":"car"},
            {"id":"legions","name":"Legions","side":"rom","children":[
                {"id":"line","name":"Line","units":[
                    {"type":"roman_legionary","men":100,"at":[500,500],"facing":0}
                ]}
            ]},
            {"id":"east","name":"East","side":"car"},
            {"id":"horse","name":"Horse","side":"car"}
        ],
        "checkpoints":[
            {"id":"west_hit","kind":"engagement","a":"west","b":"line",
             "state":"first_contact","at":"08:00:02","mode":"non_fleeing_melee","on":"flank"},
            {"id":"east_hit","kind":"engagement","a":"east","b":"line",
             "state":"first_contact","at":"08:00:08","mode":"non_fleeing_melee","on":"flank"},
            {"id":"rear_hit","kind":"engagement","a":"horse","b":["legions"],
             "state":"first_contact","at":"08:00:12","mode":"non_fleeing_melee","on":"rear"},
            {"id":"victory","kind":"winner","side":"car"},
            {"id":"ring","kind":"simultaneous_contacts","contacts":contacts,"before_break":before_break}
        ]
    });
    World::from_json(&spec.to_string())
}

// The Roman command has the higher index in the western pair and the
// lower index in the eastern and cavalry pairs. Repeat the standing hits
// in the high byte, just as the contact recorder does.
const WEST: u16 = 1 | 32;
const EAST: u16 = 1 | 8;
const REAR: u16 = 1 | 16;

fn hit(face: u16, t0: f32, t1: f32) -> EngMin {
    EngMin { m: 1, mask: face | (face << 8), t0, t1, w: 0. }
}

fn fixture(west: Vec<EngMin>, east: Vec<EngMin>, rear: Vec<EngMin>) -> World {
    let mut w = scenario(json!(["west_hit","east_hit","rear_hit"]), "rom").unwrap();
    w.hist.t = vec![0., 60.];
    w.t = 60.;
    let line = w.cmd_ix["line"] as u16;
    for (command, runs) in [("west", west), ("east", east), ("horse", rear)] {
        let other = w.cmd_ix[command] as u16;
        if !runs.is_empty() {
            w.fid.pairs.insert((line.min(other), line.max(other)), runs);
        }
    }
    w
}

fn check(w: &World, expected: Option<f32>) {
    let r = w.evaluate().into_iter().find(|r| r.id == "ring").unwrap();
    assert_eq!(r.aspect, "objective");
    assert_eq!(r.pass, expected.is_some(), "{r:?}");
    assert_eq!(r.event_s, expected, "{r:?}");
    assert_eq!(r.closeness(), if r.pass { 1. } else { 0. }, "{r:?}");
}

#[test]
fn first_shared_tick_can_be_the_last_tick_of_a_later_run() {
    let mut w = fixture(
        vec![hit(WEST, 2., 8.), hit(WEST, 20., 24.), hit(WEST, 30., 36.)],
        vec![hit(EAST, 8., 22.), hit(EAST, 30., 36.)],
        vec![hit(REAR, 12., 16.), hit(REAR, 22., 24.), hit(REAR, 30., 36.)],
    );
    check(&w, Some(22.));
    // Only the named side's break matters, and the boundary is strict.
    w.sides[0].broken = true;
    w.sides[0].broken_t = Some(2.);
    w.sides[1].broken = true;
    for (brk, expected) in [(24., Some(22.)), (22., None), (20., None)] {
        w.sides[1].broken_t = Some(brk);
        check(&w, expected);
    }
}

#[test]
fn pairwise_overlaps_in_one_minute_do_not_make_a_shared_tick() {
    // West and east meet at 8, east and rear at 10–14, west and rear at 18–20.
    let w = fixture(
        vec![hit(WEST, 2., 8.), hit(WEST, 18., 22.)],
        vec![hit(EAST, 8., 14.)],
        vec![hit(REAR, 10., 20.)],
    );
    assert!(w.evaluate()[..3].iter().all(|r| r.pass));
    check(&w, None);
}

#[test]
fn the_rear_hit_must_be_on_the_right_face_of_a_standing_opponent() {
    // A rear hit against fugitives and a separate standing frontal clash
    // in the same tick share one low byte but cannot supply a standing rear hit.
    let mixed = EngMin { mask: REAR | (1 << 8), ..hit(REAR, 12., 12.) };
    for rear in [vec![], vec![mixed], vec![hit(EAST, 12., 12.)], vec![hit(1 | 64, 12., 12.)]] {
        check(&fixture(vec![hit(WEST, 12., 12.)], vec![hit(EAST, 12., 12.)], rear), None);
    }
}

#[test]
fn invalid_references_are_rejected_when_loading_the_checkpoint() {
    for (ids, side, reason) in [
        (json!([]), "rom", "at least two"),
        (json!(["west_hit"]), "rom", "at least two"),
        (json!(["west_hit","east_hit","missing"]), "rom", "missing"),
        (json!(["west_hit","east_hit","victory"]), "rom", "victory"),
        (json!(["west_hit","east_hit","west_hit"]), "rom", "duplicate"),
        (json!(["west_hit","east_hit","rear_hit"]), "missing", "unknown side"),
    ] {
        let error = scenario(ids, side).err().expect("invalid checkpoint accepted");
        assert!(error.contains("checkpoint ring") && error.contains(reason), "{error}");
    }
}
