//! Exercise the JSONL that historical position comparisons actually consume.
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

const SCENE: &str = r#"{
    "name":"Snapshot history", "libraries":["ancient"], "era":"ancient",
    "start":"08:00", "duration_h":0.005, "dt":2,
    "map":{"width":800,"height":800,"cell":20},
    "sides":[{"id":"a","name":"A","retreat_bearing":180},{"id":"b","name":"B","retreat_bearing":0}],
    "oob":[
        {"id":"wing","name":"Wing","side":"a",
         "leader":{"name":"Leader","leads_from_front":true,"with":"left"},
         "children":[
             {"id":"left","name":"Left","units":[{"type":"greek_hoplite","men":100,"at":[300.125,600.25],"facing":0}]},
             {"id":"right","name":"Right","units":[{"type":"greek_hoplite","men":300,"at":[420.125,600.25],"facing":0}]}
         ]},
        {"id":"foe","name":"Foe","side":"b","units":[{"type":"greek_hoplite","men":400,"at":[400,150],"facing":180}]}
    ]
}"#;

fn check_run(dir: &Path, extra: &[&str], expected: &[f64]) {
    let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(dir)
        .args(["run", "scene.json", "--snap", "run.jsonl", "--snap-every", "3"])
        .args(extra)
        .env_remove("BSIM_TUNE")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));

    let data = fs::read_to_string(dir.join("run.jsonl")).unwrap();
    let records: Vec<Value> = data.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let snaps: Vec<_> = records.iter().filter(|r| r["type"] == "snap").collect();
    let times: Vec<_> = snaps.iter().map(|r| r["t"].as_f64().unwrap()).collect();
    assert_eq!(times, expected);
    assert_eq!(records.iter().filter(|r| r["type"] == "end").count(), 1);
    let end = records.last().unwrap();
    assert_eq!(end["type"], "end");
    assert_eq!(end["t"], snaps.last().unwrap()["t"]);

    // The wing's weighted centre includes both children. Its leader is posted
    // to the left. Neither position should inherit the element display rounding.
    let wing = &snaps[0]["cmds"]["wing"];
    assert_eq!(wing["cmd_pos"], json!([390.125, 600.25]));
    assert_eq!(wing["leader_pos"], json!([300.125, 600.25]));
    assert_eq!(snaps[0]["cmds"]["foe"].get("leader_pos"), Some(&Value::Null));
}

#[test]
fn snapshots_start_at_deployment_and_include_the_final_tick_once() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("snapshot-history-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scene.json"), SCENE).unwrap();
    // On 2 s ticks, the 3 s cadence first lands at 4 s, then catches up at 6 s.
    check_run(&dir, &[], &[0., 4., 6., 10., 12., 16., 18.]);
    // A requested stop can also fall between scheduled snapshots.
    check_run(&dir, &["--until", "08:00:14"], &[0., 4., 6., 10., 12., 14.]);
    fs::remove_file(dir.join("run.jsonl")).unwrap();
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}
