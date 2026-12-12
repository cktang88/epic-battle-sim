//! Record discrete counts at completed ticks without changing the history
//! intervals used to score movement, contact and routs.
use battlesim::World;
use serde_json::{json, Value};

fn scene(checkpoints: Value) -> Result<World, String> {
    let spec = json!({
        "name":"Count clock","libraries":["ancient"],"start":"08:00",
        "dt":7,"duration_h":0.025,"map":{"width":2000,"height":2000},
        "sides":[{"id":"a","name":"A","retreat_bearing":180},
                 {"id":"b","name":"B","retreat_bearing":0}],
        "oob":[
            {"id":"left","name":"Left","side":"a","units":[
                {"type":"roman_legionary","men":100,"at":[500,1700],"facing":0}]},
            {"id":"right","name":"Right","side":"b","units":[
                {"type":"roman_legionary","men":100,"at":[500,300],"facing":180}]}
        ],
        "checkpoints":checkpoints
    });
    World::from_json(&spec.to_string())
}

#[test]
fn timed_counts_use_the_last_completed_tick_and_keep_the_final_totals() {
    let mut w = scene(json!([
        {"id":"minute","kind":"losses","side":"a","at":"08:01","absolute":true},
        {"id":"before","kind":"losses","side":"a","at":"08:00:13","max":0},
        {"id":"exact","kind":"losses","command":"left","at":"08:00:14","count":"killed","absolute":true},
        {"id":"between","kind":"loss_ratio","a":"a","b":"right","at":"08:00:15","count":"killed_captured"},
        {"id":"present","kind":"on_field","command":"left","at":"08:00:20","max":0.95},
        {"id":"final","kind":"losses","side":"a","absolute":true}
    ])).unwrap();
    w.step(); // 7 s
    let (left, right) = (w.cmds[w.cmd_ix["left"]].elements[0], w.cmds[w.cmd_ix["right"]].elements[0]);
    w.els[left].men -= 6.;
    w.els[left].killed += 3.;
    w.els[left].captured += 1.;
    w.els[left].wounded += 2.;
    w.els[right].men -= 2.;
    w.els[right].killed += 2.;
    w.step(); // 14 s
    assert!(!w.evaluate()[0].pass && w.evaluate()[0].closeness() == 0.);
    assert_eq!(w.evaluate()[2].value, 3.);
    w.advance(42.); // 56 s
    w.els[left].men -= 5.;
    w.els[left].killed += 5.;
    w.run_to_end();
    let r = w.evaluate();
    assert_eq!(r[0].value, 6.); // a 60 s request cannot borrow from 63 s
    assert!(r[1].pass && r[1].value == 0.);
    assert_eq!(r[2].value, 3.);
    assert_eq!(r[3].value, 2.);
    assert!(r[4].pass && (r[4].value - 0.94).abs() < 1e-6);
    assert_eq!(r[5].value, 11.);
    assert_eq!(w.hist.t, [0., 63., 91.]);
    assert_eq!(w.hist.cmd_routing[0].len(), w.hist.t.len());
    assert_eq!(w.hist.count_t, [0., 7., 14., 56., 63., 91.]);
}

#[test]
fn a_partial_history_cannot_lend_its_first_count_to_an_earlier_time() {
    let mut w = scene(json!([
        {"id":"early","kind":"losses","side":"a","at":"08:00:01","max":0.5}
    ])).unwrap();
    w.hist.t.push(7.);
    w.hist.side_losses[0].push(10.);
    let check = &w.evaluate()[0];
    assert!(!check.pass && check.value == -1. && check.closeness() == 0.);
}

#[test]
fn count_requests_outside_the_run_do_not_silently_use_an_endpoint() {
    for at in ["07:59:59", "08:01:31"] {
        let err = scene(json!([{"id":"bad","kind":"losses","side":"a","at":at,"max":0}]))
            .err().expect("out-of-run loss sample accepted");
        assert!(err.contains("outside battle"), "{err}");
    }
}
