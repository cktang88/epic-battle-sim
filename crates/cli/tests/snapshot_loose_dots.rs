use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

#[test]
fn loose_dots_follow_the_viewer_without_changing_the_replay() {
    // Move the screen out of contact so its dots move but its strength stays fixed.
    let mut scene: Value = serde_json::from_str(include_str!("../../../scenarios/tests/rifles_vs_muskets.json")).unwrap();
    scene["oob"][0]["initial"] = json!({"kind":"move","immediate":true,"target":[1000,950]});
    scene["oob"][1]["units"][0]["at"] = json!([1000,100]);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("snap-dots-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scene.json"), scene.to_string()).unwrap();
    let record = |every: &str, flags: &[&str]| -> Vec<Value> {
        let run = Command::new(env!("CARGO_BIN_EXE_battlesim"))
            .current_dir(&dir)
            .args(["run", "scene.json", "--seed", "2", "--until", "10:00:24", "--snap", "run.jsonl", "--snap-every", every])
            .args(flags)
            .env_remove("BSIM_TUNE")
            .output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        fs::read_to_string(dir.join("run.jsonl")).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    };
    let plain = record("6", &[]);
    let mut sparse = record("6", &["--snap-loose-dots"]);
    let dense = record("2", &["--snap-loose-dots"]);
    assert_eq!(dense.iter().filter(|row| row["type"] == "snap").count(), 13);
    let mut positions = Vec::new();
    for snap in sparse.iter_mut().filter(|row| row["type"] == "snap") {
        let same_tick = dense.iter().find(|row| row["type"] == "snap" && row["t"] == snap["t"]).unwrap();
        assert_eq!(&*snap, same_tick);
        for e in snap["els"].as_array_mut().unwrap() {
            let dots = e.as_object_mut().unwrap().remove("dots");
            if e["c"] == "r" {
                let xy: Vec<[f64; 2]> = serde_json::from_value(dots.unwrap()).unwrap();
                assert_eq!(xy.len(), 150);
                assert!(xy.iter().flatten().all(|v| (v * 10.0 - (v * 10.0).round()).abs() < 1e-8));
                positions.push(xy);
            } else {
                assert!(dots.is_none());
            }
        }
    }
    assert_eq!(positions.len(), 5);
    assert_ne!(positions.first(), positions.last());
    assert_eq!(sparse, plain);
    fs::remove_file(dir.join("run.jsonl")).unwrap();
    fs::remove_file(dir.join("scene.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}
