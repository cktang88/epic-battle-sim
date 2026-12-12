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
    let parent = end["commands"].as_array().unwrap().iter().find(|c| c["id"] == "wing").unwrap();
    assert_eq!(parent["men0"], 400.0);
    assert_eq!(parent["present"], 400.0);
    for category in ["left", "dispersed", "off_field", "absent", "surrendered", "captured", "wounded", "killed"] {
        assert_eq!(parent[category], 0.0, "{category}");
    }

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

#[test]
fn snapshots_report_last_tick_fire_independently_of_action() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("snapshot-fire-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // Both archers see the enemy. Only the first has it within the firing cone.
    let mut scene: Value = serde_json::from_str(SCENE).unwrap();
    scene["libraries"] = json!(["medieval"]);
    scene["era"] = json!("medieval");
    scene["oob"] = json!([
        {"id":"bows","name":"Bows","side":"a","doctrine":{"preset":"longbow_archers"},
         "units":[
             {"type":"english_longbowman","men":100,"at":[200,350],"facing":0},
             {"type":"english_longbowman","men":100,"at":[320,350],"facing":0}
         ]},
        {"id":"foe","name":"Foe","side":"b",
         "units":[{"type":"english_man_at_arms","men":100,"at":[200,250],"facing":180}]}
    ]);
    fs::write(dir.join("scene.json"), scene.to_string()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(&dir)
        .args(["run", "scene.json", "--seed", "1", "--snap", "run.jsonl", "--snap-every", "2"])
        .env_remove("BSIM_TUNE")
        .output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let data = fs::read_to_string(dir.join("run.jsonl")).unwrap();
    let snaps: Vec<Value> = data.lines().map(|s| serde_json::from_str::<Value>(s).unwrap())
        .filter(|s| s["type"] == "snap").collect();
    assert!(snaps[0]["els"].as_array().unwrap().iter().all(|e| e["fired"] == false));
    assert!(snaps.iter().any(|s| {
        let e = &s["els"];
        e[0]["fired"] == true && e[1]["fired"] == false && e[1]["a"] == "Firing" && e[1]["tg"] == 2
    }));
    fs::remove_file(dir.join("run.jsonl")).unwrap();
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn evaluation_keeps_each_reference_with_its_ranked_result() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("eval-history-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut scenario: Value = serde_json::from_str(SCENE).unwrap();
    scenario["checkpoints"] = json!([
        {"id":"first","kind":"position","command":"left","at":"08:00","pos":[300,600],"tol":1},
        {"id":"second","kind":"position","command":"right","at":"08:00:06","pos":[10,10],"tol":25}
    ]);
    fs::write(dir.join("scene.json"), scenario.to_string()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(&dir)
        .args(["eval", "scene.json", "--runs", "1", "--json"])
        .env_remove("BSIM_TUNE")
        .env_remove("BSIM_EVAL_INV")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let data: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(data["battles"][0].get("invariant_violations"), Some(&Value::Null));
    let checks = data["battles"][0]["checkpoints"].as_array().unwrap();
    assert_eq!(checks[0]["id"], "second");
    assert_eq!(checks[0]["test"]["at"], "08:00:06");
    assert_eq!(checks[0]["test"]["pos"], json!([10.0, 10.0]));
    assert_eq!(checks[0]["test"]["tol"], 25.0);
    assert!(checks.iter().filter(|c| c["aspect"] == "physical").all(|c| c["test"].is_null()));
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn recording_and_scoring_the_same_trajectory_matches_eval() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("record-eval-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scene.json"), SCENE).unwrap();
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(&dir).args(args).env_remove("BSIM_TUNE").env("BSIM_EVAL_INV", "1").output().unwrap();
    // The same environment switch enables invariant recording in both modes.
    let record = run(&["run", "scene.json", "--seed", "18", "--snap", "run.jsonl", "--eval-json", "run.json"]);
    assert!(record.status.success(), "{}", String::from_utf8_lossy(&record.stderr));
    let eval = run(&["eval", "scene.json", "--runs", "1", "--seed0", "17", "--json"]);
    assert!(eval.status.success(), "{}", String::from_utf8_lossy(&eval.stderr));
    let doc: Value = serde_json::from_slice(&fs::read(dir.join("run.json")).unwrap()).unwrap();
    assert_eq!(doc["battles"][0]["invariant_violations"][0]["seed"], 18);
    assert_eq!(doc, serde_json::from_slice::<Value>(&eval.stdout).unwrap());
    let partial = run(&["run", "scene.json", "--seed", "18", "--until", "08:00", "--eval-json", "incomplete.json"]);
    assert!(!partial.status.success());
    assert!(!dir.join("incomplete.json").exists());
    for file in ["scene.json", "run.jsonl", "run.json"] {
        fs::remove_file(dir.join(file)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}

#[test]
fn recording_rejects_aliases_before_opening_either_output() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("record-paths-{}", std::process::id()));
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("scene.json"), SCENE).unwrap();
    fs::write(dir.join("saved"), "original").unwrap();
    let reject = |snap: &str, eval: &str| {
        let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
            .current_dir(&dir)
            .args(["run", "scene.json", "--seed", "1", "--snap", snap, "--eval-json", eval])
            .env_remove("BSIM_TUNE")
            .output().unwrap();
        assert!(!run.status.success(), "{snap} and {eval}");
        assert!(String::from_utf8_lossy(&run.stderr).contains("use different"));
        assert_eq!(fs::read_to_string(dir.join("scene.json")).unwrap(), SCENE);
        assert_eq!(fs::read_to_string(dir.join("saved")).unwrap(), "original");
        assert!(!dir.join("new").exists());
    };
    reject("new", "./new");
    reject("new", "sub/../scene.json");
    reject("./scene.json", "new");
    reject("saved", "./saved");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("saved", dir.join("link")).unwrap();
        reject("link", "saved");
        fs::remove_file(dir.join("link")).unwrap();
    }
    fs::remove_file(dir.join("saved")).unwrap();
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir.join("sub")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn evaluation_reports_clean_seeds_in_order_and_keeps_invariant_logs() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("eval-invariants-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scene.json"), SCENE).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(&dir)
        .args(["eval", "scene.json", "--runs", "2", "--seed0", "17", "--json"])
        .env_remove("BSIM_TUNE")
        .env("BSIM_EVAL_INV", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{stderr}");
    let data: Value = serde_json::from_slice(&run.stdout).unwrap();
    let rows = data["battles"][0]["invariant_violations"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    // Worker completion order may differ from the seed order in the report.
    for (seed, row) in [18, 19].into_iter().zip(rows) {
        let prefix = format!("INV s{seed} scene.json ");
        let logs: Vec<_> = stderr.lines().filter_map(|line| line.strip_prefix(&prefix)).collect();
        assert_eq!(logs.len(), 1, "{stderr}");
        let log: Value = serde_json::from_str(logs[0]).unwrap();
        assert!(log["ticks"].as_u64().unwrap() > 0);
        assert_eq!(row, &json!({
            "seed":seed, "violations":0,
            "self_overlap_ticks":log["self_overlap_ticks"].as_u64().unwrap(),
            "self_overlap_eligible_ticks":log["self_overlap_eligible_ticks"].as_u64().unwrap(),
        }));
    }
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn empty_or_wrapping_seed_ranges_are_rejected_before_loading() {
    for (runs, offset) in [("0", "0"), ("2", "18446744073709551614")] {
        let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
            .args(["eval", "unneeded.json", "--runs", runs, "--seed0", offset, "--json"])
            .output().unwrap();
        assert_eq!(run.status.code(), Some(2));
        assert!(run.stdout.is_empty());
        assert!(String::from_utf8_lossy(&run.stderr).contains("seed range"));
    }
}

#[test]
fn paired_clocks_keep_missing_events_in_the_seed_array() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("eval-clocks-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut scenario: Value = serde_json::from_str(SCENE).unwrap();
    scenario["checkpoints"] = json!([
        {"id":"first","kind":"engagement","state":"first_contact","a":"left","b":"foe","at":"08:00:08","sd":2},
        {"id":"contact","kind":"contact","command":"left","from":"08:00"},
        {"id":"deployment","kind":"position","command":"left","at":"08:00","pos":[300,600],"tol":1}
    ]);
    fs::write(dir.join("scene.json"), scenario.to_string()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
        .current_dir(&dir)
        .args(["eval", "scene.json", "--runs", "2", "--seed0", "14", "--json"])
        .env_remove("BSIM_TUNE")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let data: Value = serde_json::from_slice(&run.stdout).unwrap();
    let checks = data["battles"][0]["checkpoints"].as_array().unwrap();
    for id in ["first", "contact", "deployment"] {
        let cp = checks.iter().find(|c| c["id"] == id).unwrap();
        let expected = if id == "deployment" { Value::Null } else { json!([null, null]) };
        assert_eq!(cp.get("event_times_s"), Some(&expected));
    }
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}
