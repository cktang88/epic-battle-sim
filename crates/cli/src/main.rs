//! battlesim CLI
//!   battlesim run <scenario.json> [--seed N] [--events] [--until HH:MM] [--inv] [--eval-json FILE] [--snap FILE [--snap-every S] [--snap-loose-dots]]
//!   battlesim eval <scenario.json> [--runs N]      Monte Carlo vs historical checkpoints
//!   battlesim timeline <scenario.json> [--seed N]  key events only
//!   battlesim bench [--elements N] [--minutes M]

use battlesim::{data::Kind, dots::Dots, scenario::Scenario, World};
use std::time::Instant;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}
fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Resolve aliases before opening either recording. New files have only a
/// canonical parent. A dangling symlink is an existing entry, so fail closed.
fn recording_path(file: &str) -> std::path::PathBuf {
    let path = std::path::Path::new(".").join(file);
    match path.symlink_metadata() {
        Ok(_) => path.canonicalize(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let name = path.file_name().expect("recording needs a file name");
            path.parent().unwrap().canonicalize().map(|dir| dir.join(name))
        }
        Err(e) => Err(e),
    }.unwrap_or_else(|e| panic!("resolve {file}: {e}"))
}

struct ScenarioInput {
    path: String,
    bytes: usize,
    scenario: Scenario,
}

fn read_input(path: &str) -> ScenarioInput {
    let src = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let mut sc = Scenario::parse(&src).unwrap_or_else(|e| panic!("parse {path}: {e}"));
    // the map's elevation file (map.dem) lies relative to the scenario
    sc.map.load_dem(std::path::Path::new(path).parent().unwrap_or(std::path::Path::new("."))).unwrap_or_else(|e| panic!("load {path}: {e}"));
    ScenarioInput { path: path.into(), bytes: src.len(), scenario: sc }
}

fn load(path: &str, seed: Option<u64>) -> World {
    World::new(read_input(path).scenario, seed).unwrap_or_else(|e| panic!("build {path}: {e}"))
}

impl ScenarioInput {
    fn world(&self, seed: u64) -> World {
        World::new(self.scenario.clone(), Some(seed)).unwrap_or_else(|e| panic!("build {}: {e}", self.path))
    }
}

const KEY_EVENTS: &[&str] = &[
    "order", "order_lost", "order_declined", "initiative", "halt", "arrive", "rout", "rally", "army_broken", "leader_killed", "leader_wounded", "leader_fled", "leader_succeeds", "charge_refused",
    "broke_before_contact", "impact", "breach", "formed_square", "zone", "surrender", "rampage", "feint_turn", "pursuit", "stall", "relief", "end", "destroyed", "retire", "recall", "repulsed",
];

fn main() {
    // sampling profile of the whole run (function level): build with `--features prof`, then
    // BSIM_PPROF=flame.svg battlesim run ...  (no kernel perf access needed)
    #[cfg(feature = "prof")]
    let guard = std::env::var("BSIM_PPROF").ok().map(|p| (p, pprof::ProfilerGuardBuilder::default().frequency(999).blocklist(&["libc", "libgcc", "pthread", "vdso"]).build().unwrap()));
    real_main();
    battlesim::prof::report();
    #[cfg(feature = "prof")]
    if let Some((path, g)) = guard {
        if let Ok(rep) = g.report().build() {
            let f = std::fs::File::create(&path).unwrap();
            rep.flamegraph(f).unwrap();
            // top frames by self-sample count, for terminals
            let mut leaf: std::collections::HashMap<String, usize> = Default::default();
            for (frames, n) in rep.data.iter() {
                if let Some(fr) = frames.frames.first().and_then(|v| v.first()) {
                    *leaf.entry(fr.name()).or_default() += *n as usize;
                }
            }
            let tot: usize = leaf.values().sum();
            let mut v: Vec<_> = leaf.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1));
            eprintln!("pprof self time (top 25 of {tot} samples) -> {path}");
            for (n, c) in v.iter().take(25) {
                eprintln!("  {:5.1}%  {}", 100.0 * *c as f64 / tot.max(1) as f64, n);
            }
            // who calls the top leaves (first non-inlined caller frame)
            for (leafname, _) in v.iter().take(4) {
                let mut callers: std::collections::HashMap<String, usize> = Default::default();
                for (frames, n) in rep.data.iter() {
                    let fl: Vec<String> = frames.frames.iter().flat_map(|v| v.iter().map(|s| s.name())).collect();
                    if fl.first() == Some(leafname) {
                        let caller = fl.iter().skip(1).find(|f| f != &leafname).cloned().unwrap_or_default();
                        *callers.entry(caller).or_default() += *n as usize;
                    }
                }
                let mut cv: Vec<_> = callers.into_iter().collect();
                cv.sort_by(|a, b| b.1.cmp(&a.1));
                eprintln!("  callers of {}:", leafname);
                for (c, k) in cv.into_iter().take(4) {
                    eprintln!("      {:5.1}%  {}", 100.0 * k as f64 / tot.max(1) as f64, c);
                }
            }
        }
    }
}

fn real_main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "inv" => {
            // physical-invariant check of one run (phys.rs): displacements within the speed cap,
            // no formed bodies overlapping, no fugitives inside a formed enemy body (fug_in)
            let path = args.get(2).expect("scenario path");
            let seed = arg(&args, "--seed").map(|s| s.parse().unwrap());
            let mut w = load(path, seed);
            w.inv = Some(Default::default());
            w.run_to_end();
            let log = w.inv.as_ref().unwrap();
            println!("{} {}", path, log.summary());
            if flag(&args, "--examples") {
                for x in &log.examples {
                    println!("  {x}");
                }
                let mut v: Vec<_> = log.pair_ticks.values().collect();
                v.sort_by(|a, b| b.0.cmp(&a.0));
                for (n, s) in v.iter().take(12) {
                    println!("  long {n} {s}");
                }
            }
        }
        "run" | "timeline" => {
            let path = args.get(2).expect("scenario path");
            let seed = arg(&args, "--seed").map(|s| s.parse().unwrap());
            let report = arg(&args, "--eval-json");
            let snapshot = arg(&args, "--snap");
            let input = report.as_ref().map(|_| read_input(path));
            let mut w = match &input {
                Some(input) => input.world(seed.unwrap_or(input.scenario.seed)),
                None => load(path, seed),
            };
            if let Some(file) = &report {
                assert!(w.seed > 0 && !flag(&args, "--until"), "--eval-json needs a complete run and positive seed");
                let scenario = recording_path(path);
                let evaluation = recording_path(file);
                assert_ne!(scenario, evaluation, "use different scenario and evaluation paths");
                if let Some(snap) = &snapshot {
                    let snap = recording_path(snap);
                    assert_ne!(scenario, snap, "use different scenario and snapshot paths");
                    assert_ne!(snap, evaluation, "use different snapshot and evaluation paths");
                }
            }
            // --inv: also log the physical invariants of this run (as `battlesim inv`) and print them at the end
            if flag(&args, "--inv") || (report.is_some() && std::env::var("BSIM_EVAL_INV").is_ok()) {
                w.inv = Some(Default::default());
            }
            let t0 = Instant::now();
            let all = flag(&args, "--events") || cmd == "run" && flag(&args, "--all");
            let filter: Vec<&str> = match arg(&args, "--only") {
                Some(s) => s.split(',').map(|x| Box::leak(x.to_string().into_boxed_str()) as &str).collect(),
                None => KEY_EVENTS.to_vec(),
            };
            let until = arg(&args, "--until").map(|u| w.parse_t(&u));
            let mut printed = 0;
            let mut last_report = 0.0;
            // --snap FILE: machine-readable JSONL battle record for later analysis (one line per
            // snapshot every --snap-every s (default 60), events as they happen, then the summary)
            let mut snap = snapshot.map(|f| std::io::BufWriter::new(std::fs::File::create(f).expect("snap file")));
            let snap_every: f32 = arg(&args, "--snap-every").map(|s| s.parse().unwrap()).unwrap_or(60.0);
            // Run the viewer's particle layer with a 100,000-dot budget only on request.
            // At Cowpens this gives one dot per man, with coarser sampling for large armies.
            let mut dots = (snap.is_some() && flag(&args, "--snap-loose-dots")).then(|| Dots::new(&w, 100_000));
            let mut snapped = 0usize;
            let mut next_snap = 0.0f32;
            if let Some(f) = snap.as_mut() {
                assert!(snap_every.is_finite() && snap_every > 0.0, "--snap-every must be positive");
                write_snap(f, &w, &mut snapped, &mut next_snap, snap_every, dots.as_ref());
            }
            while !w.ended {
                w.step();
                if let Some(d) = &mut dots {
                    // Match the viewer's sim_ticks integration even between sparse snapshots.
                    let n = (w.dt / 2.0).ceil().clamp(1.0, 8.0) as usize;
                    for _ in 0..n {
                        d.update(&w, w.dt / n as f32);
                    }
                }
                for ev in &w.events[printed..] {
                    if all || filter.contains(&ev.kind.as_str()) {
                        if ev.kind == "impact" && !flag(&args, "--impacts") && !all {
                            continue;
                        }
                        if ev.kind == "pursuit" && !all && !flag(&args, "--pursuits") {
                            continue;
                        }
                        println!("{} [{}] {}", w.clock_str(ev.t), ev.kind, ev.text);
                    }
                }
                printed = w.events.len();
                if let Some(f) = snap.as_mut() {
                    if w.ended || until.is_some_and(|u| w.t >= u) {
                        next_snap = w.t;
                    }
                    write_snap(f, &w, &mut snapped, &mut next_snap, snap_every, dots.as_ref());
                }
                if let Some(tr) = arg(&args, "--trace") {
                    let every: f32 = arg(&args, "--every").map(|s| s.parse().unwrap()).unwrap_or(60.0);
                    if (w.t / w.dt) as u64 % ((every / w.dt) as u64).max(1) == 0 {
                        for e in w.els.iter().filter(|e| e.present && (tr == "*" || e.name.contains(tr.as_str()) || w.cmds[e.cmd].id == tr)) {
                            let ne = e.nearest_enemy.map(|x| format!("{:.0}m", x.1)).unwrap_or("-".into());
                            println!(
                                "  {} {:<34} men {:>5.0} (f{:.0}/r{:.0} away{:.0}) M {:.2} f{:.2}/r{:.2} C {:.2} F {:.2} f{:.2}/r{:.2} S {:.2} {:?}/{:?}/{:?} form {} ne {} pos ({:.0},{:.0}) face {:.0} w {:.0} d {:.0} ammo {:.2} | drain/min L{:.2} S{:.2} F{:.2} U{:.2} C{:.2} A{:.2} T{:.2} X{:.2} +{:.2} lr{:.3} | phys fast {:.2} slow {:.2} core +{:.1}C water -{:.1}% v {:.2} eta {:.1} sink {:.2}",
                                w.clock_str(w.t), e.name, e.men, e.front_men, e.rear_men, e.rear_fled, e.morale, e.morale_front(), e.morale_rear(), e.cohesion, e.fatigue, e.fatigue_front(), e.fatigue_rear(), e.suppression, e.state, e.mode, e.act,
                                w.reg.formations[e.form].id, ne, e.pos.x, e.pos.y, e.facing.to_degrees(), e.width, e.depth, e.ammo.first().copied().unwrap_or(0.0),
                                e.mdbg[0], e.mdbg[1], e.mdbg[2], e.mdbg[3], e.mdbg[4], e.mdbg[5], e.mdbg[6], e.mdbg[7], e.mdbg[8], e.loss_rate, e.fat_fast, e.fat_slow, e.core, e.dehyd * 100.0, e.mv_speed, e.mv_eta, e.mv_sink
                            );
                        }
                    }
                }
                if flag(&args, "--status") && w.t - last_report >= 1800.0 {
                    last_report = w.t;
                    let s = w.summary();
                    let parts: Vec<String> = s.sides.iter().map(|x| format!("{} lost {:.0}/{:.0}", x.id, x.losses, x.men0)).collect();
                    println!("{} == {}", w.clock_str(w.t), parts.join(" | "));
                }
                if let Some(u) = until {
                    if w.t >= u {
                        break;
                    }
                }
            }
            if let Some(mut f) = snap.take() {
                let res = w.evaluate();
                let s = w.summary();
                let sides: Vec<_> = s.sides.iter().zip(&w.sides).map(|(x, sd)| serde_json::json!({
                    "id": x.id, "men0": x.men0, "lost": x.losses, "killed": x.killed, "broke": x.broken_t,
                    "wounded": x.wounded, "captured": x.captured, "surrendered": x.surrendered, "dispersed": x.dispersed,
                    "offmap_losses": x.offmap_losses,
                    "surrender_killed": sd.surrender_killed, "surrender_captured": sd.surrender_captured,
                })).collect();
                // The last sampled frame can precede a withdrawal, and
                // pursuit losses may still accrue after a fleeing body exits.
                // Record the final ledgers directly, including descendants.
                let commands: Vec<_> = w.cmds.iter().map(|c| {
                    let bodies = c.all_elements.iter().map(|&i| &w.els[i]);
                    let sum = |field: fn(&battlesim::world::Element) -> f32| bodies.clone().map(field).sum::<f32>();
                    serde_json::json!({
                        "id": c.id, "men0": c.men0,
                        "killed": sum(|e| e.killed), "wounded": sum(|e| e.wounded),
                        "captured": sum(|e| e.captured), "surrendered": sum(|e| e.surrendered),
                        "dispersed": sum(|e| e.dispersed), "absent": sum(|e| e.absent),
                        "left": sum(|e| if e.left { e.men } else { 0.0 }),
                        "present": sum(|e| if e.active() { e.men } else { 0.0 }),
                        "off_field": sum(|e| if !e.active() && !e.left { e.men } else { 0.0 }),
                    })
                }).collect();
                let cps: Vec<_> = res.iter().map(|r| serde_json::json!({
                    "id": r.id, "grade": r.grade, "pass": r.pass, "value": r.value, "desc": r.desc,
                    "aspect": r.aspect, "measured": r.measured,
                })).collect();
                use std::io::Write;
                writeln!(f, "{}", serde_json::json!({"type": "end", "t": w.t, "ended": w.ended, "winner": s.winner, "sides": sides, "commands": commands, "checkpoints": cps, "cas_cause": w.cas_cause})).unwrap();
            }
            let s = w.summary();
            println!("\n=== {} — simulated {:.1} h in {:.2} s ({} elements)", s.name, s.t / 3600.0, t0.elapsed().as_secs_f32(), w.els.len());
            for sd in &s.sides {
                println!(
                    "  {:<28} {:>7.0} men: lost {:>6.0} ({:>4.1}%)  killed {:>6.0} wounded {:>6.0} captured {:>6.0} dispersed {:>6.0}{}",
                    sd.name,
                    sd.men0,
                    sd.losses,
                    100.0 * sd.losses / sd.men0.max(1.0),
                    sd.killed,
                    sd.wounded,
                    sd.captured,
                    sd.dispersed,
                    sd.broken_t.map(|t| format!("  BROKE at {}", w.clock_str(t))).unwrap_or_default()
                );
            }
            for (si, c) in w.cas_cause.iter().enumerate() {
                println!("  {} casualties by cause: fire {:.0} artillery {:.0} melee {:.0} impact {:.0} pursuit {:.0} trample {:.0} crush {:.0}", w.sides[si].id, c[0], c[1], c[2], c[3], c[4], c[5], c[6]);
                let side = &w.sides[si];
                if side.surrender_captured > 0.0 {
                    println!("    of those captured, {:.0} surrendered", side.surrender_captured);
                }
                let m = w.melee_stat[si.min(3)];
                println!("    melee lethality: {:.0} engaged man-min, {:.0} melee cas -> {:.5}/engaged man/min (formed: {:.0} man-min, {:.5}/min)",
                    m[0], m[1], m[1] / m[0].max(1.0), m[2], m[3] / m[2].max(1.0));
            }
            for si in 0..w.sides.len() {
                for (d, what) in [(w.rout_drain[si.min(3)], "routs"), (w.rout_drain_pre[si.min(3)], "routs before the army break")] {
                    let tot: f64 = d[..8].iter().sum();
                    if tot > 0.0 {
                        let n = ["loss", "supp", "flank", "unans", "contag", "army", "fatigue", "push+shock+breach"];
                        let parts: Vec<String> = (0..8).map(|k| format!("{} {:.0}%", n[k], 100.0 * d[k] / tot)).collect();
                        println!("  {} morale drained while engaged before {what}, by cause: {} (recovered {:.0}% of drain)", w.sides[si].id, parts.join(" "), 100.0 * d[8] / tot);
                    }
                }
            }
            for si in 0..w.sides.len() {
                let d = w.rout_coh_pre[si.min(3)];
                let tot: f64 = d[..10].iter().sum();
                if tot > 0.0 {
                    let n = ["cas", "push", "ground", "breach", "2nd-front", "news", "charge", "trample", "move", "other"];
                    let parts: Vec<String> = (0..10).map(|k| format!("{} {:.0}%", n[k], 100.0 * d[k] / tot)).collect();
                    println!("  {} cohesion lost before routs before the army break, by cause: {} (regained {:.0}%)", w.sides[si].id, parts.join(" "), 100.0 * d[10] / tot);
                }
            }
            for si in 0..w.sides.len() {
                let mut v: Vec<(f32, f32)> = w.rout_melee.iter().filter(|r| r.0 as usize == si).map(|r| (r.1, r.2)).collect();
                if v.is_empty() {
                    continue;
                }
                v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize];
                let mut lf: Vec<f32> = v.iter().map(|x| x.1).collect();
                lf.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!("  {} melee before rout ({} bodies): minutes p10 {:.1} p50 {:.1} p90 {:.1}; losses at rout p50 {:.1}%",
                    w.sides[si].id, v.len(), q(0.1).0, q(0.5).0, q(0.9).0, lf[lf.len() / 2] * 100.0);
                let mut pre: Vec<f32> = w.rout_melee.iter().filter(|r| r.0 as usize == si && r.3).map(|r| r.2).collect();
                if !pre.is_empty() {
                    pre.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    println!("  {} losses at rout before the army break ({} bodies): p50 {:.1}%", w.sides[si].id, pre.len(), pre[pre.len() / 2] * 100.0);
                }
            }
            println!("  infantry bouts ended by a step back: {}", w.bouts);
            if w.tun.engage_k > 0.0 {
                let [c, o, sg, tr] = w.eng_stats;
                println!("  engagements: foot pair-min in clash {:.0}, pair-min at standoff {:.0} (clash share {:.0}%), clash->standoff {:.0}, surges {:.0}", c / 60.0, o / 60.0, 100.0 * c / (c + o).max(1.0), tr, sg);
                let g = w.eng_gate;
                let tot: f64 = g[..6].iter().sum::<f64>().max(1.0);
                println!("  clash pair-min by bout-end gate: not foot-on-foot {:.0}%, loser not on its front {:.0}%, flanked/breached {:.0}%, no room behind {:.0}%, barrier {:.0}%, free to step back {:.0}% (mean push mag there {:.2})",
                    100.0 * g[0] / tot, 100.0 * g[1] / tot, 100.0 * g[2] / tot, 100.0 * g[3] / tot, 100.0 * g[4] / tot, 100.0 * g[5] / tot, g[6] / g[5].max(1.0));
            }
            println!("  winner: {}", s.winner.unwrap_or("-".into()));
            if let Some(log) = w.inv.as_ref() {
                println!("  inv: {}", log.summary());
            }
            if let (Some(file), Some(input)) = (report, input) {
                // Record and score one trajectory without a second simulation.
                let seed0 = w.seed - 1;
                let run = completed_run(&input, &w);
                let battle = eval_one(&input, vec![run], seed0, 0, false, w.inv.is_some());
                let doc = serde_json::json!({"scoring_version": battlesim::fidelity::SCORING_VERSION,
                    "runs": 1, "seed0": seed0, "battles": [battle]});
                std::fs::write(file, doc.to_string()).expect("write evaluation");
            }
            let res = w.evaluate();
            if !res.is_empty() {
                println!("\n  {}", if w.ended { "checkpoints:" } else { "provisional checkpoints (battle in progress):" });
                for r in &res {
                    println!("   [{}] {} {:<28} value={:<10.3} {}", r.grade, if r.pass { "PASS" } else { "FAIL" }, r.id, r.value, r.desc);
                }
            }
        }
        "eval" => eval_cmd(&args),
        "bench" => {
            let n: usize = arg(&args, "--elements").map(|s| s.parse().unwrap()).unwrap_or(5000);
            let minutes: f32 = arg(&args, "--minutes").map(|s| s.parse().unwrap()).unwrap_or(10.0);
            let src = bench_scenario(n);
            let mut w = World::from_json(&src).unwrap();
            let men: f32 = w.els.iter().map(|e| e.men0).sum();
            let t0 = Instant::now();
            w.advance(minutes * 60.0);
            let el = t0.elapsed().as_secs_f32();
            println!("bench: {} elements ({:.0} men), {} ticks in {:.2}s = {:.2} ms/tick, {:.0}x realtime", w.els.len(), men, w.tick, el, el * 1000.0 / w.tick as f32, minutes * 60.0 / el);
        }
        _ => {
            eprintln!("usage: battlesim run|timeline|eval|bench <scenario.json> [--seed N] [--runs N] [--events] [--status]");
        }
    }
}

/// Synthetic two-army scenario with n elements for performance testing.
fn bench_scenario(n: usize) -> String {
    let per_side = n / 2;
    let cols = (per_side as f32).sqrt().ceil() as usize;
    let spacing = 60.0;
    let width = (cols as f32 * spacing + 2000.0).max(4000.0);
    let mut units_a = vec![];
    let mut units_b = vec![];
    let rows = per_side.div_ceil(cols);
    for r in 0..rows {
        let y0 = 1000.0 + r as f32 * 40.0;
        let ya = width * 0.5 - 300.0 - r as f32 * 40.0;
        let c = cols.min(per_side - r * cols);
        units_a.push(format!(r#"{{"type":"fr_line","count":{c},"men":200,"line":[[1000,{ya}],[{},{ya}]],"facing":180,"formation":"column"}}"#, 1000.0 + c as f32 * spacing));
        units_b.push(format!(r#"{{"type":"br_line","count":{c},"men":200,"line":[[1000,{}],[{},{}]],"facing":0}}"#, width * 0.5 + 300.0 + r as f32 * 40.0, 1000.0 + c as f32 * spacing, width * 0.5 + 300.0 + r as f32 * 40.0));
        let _ = y0;
    }
    format!(
        r#"{{"name":"bench","libraries":["napoleonic"],"duration_h":2,"dt":2,"map":{{"width":{width},"height":{width},"cell":20}},
        "sides":[{{"id":"a","name":"A","retreat_bearing":0}},{{"id":"b","name":"B","retreat_bearing":180}}],
        "oob":[{{"id":"A","name":"A","side":"a","units":[{}],"initial":{{"kind":"attack","target":[{},{}]}}}},
               {{"id":"B","name":"B","side":"b","units":[{}],"initial":{{"kind":"hold"}}}}]}}"#,
        units_a.join(","),
        width * 0.5,
        width * 0.5 + 400.0,
        units_b.join(",")
    )
}

/// One JSONL record: new events since the last call, and every `every` s a snapshot of all present
/// elements (compact keys: n name, s side, c command id, x/y, f facing deg, w width, d depth, m men,
/// M morale, C cohesion, F fatigue, st state, a act, fm formation, k contacts [enemy idx, aspect],
/// fe front enemy idx@gap, ch charge target idx, ld leader alive, im metres moved while Idle so far).
fn write_snap(f: &mut impl std::io::Write, w: &battlesim::World, snapped: &mut usize, next: &mut f32, every: f32, dots: Option<&Dots>) {
    for ev in &w.events[*snapped..] {
        writeln!(f, "{}", serde_json::json!({"type": "event", "t": ev.t, "clock": w.clock_str(ev.t), "kind": ev.kind, "side": ev.side, "cmd": ev.cmd, "el": ev.el, "text": ev.text})).unwrap();
    }
    *snapped = w.events.len();
    if w.t + 1e-3 < *next {
        return;
    }
    // Keep the cadence anchored to deployment even when dt does not divide the interval.
    *next = ((w.t + 1e-3) / every).floor().mul_add(every, every);
    let outline = std::env::var("BSIM_SNAP_OUTLINE").map(|v| v == "1").unwrap_or(false);
    let els: Vec<_> = w
        .els
        .iter()
        .enumerate()
        .filter(|(_, e)| e.present)
        .map(|(i, e)| {
            let mut o = serde_json::json!({
                "i": i, "n": e.name, "s": w.sides[e.side as usize].id, "c": w.cmds[e.cmd].id,
                "x": (e.pos.x * 10.0).round() / 10.0, "y": (e.pos.y * 10.0).round() / 10.0, "f": (e.facing.to_degrees() * 10.0).round() / 10.0,
                // the front of its command's order (degrees): the facing measure's reference for a
                // body screened from the enemy by friends (realism_audit.py face3)
                "cf": w.cmds[e.cmd].order.as_ref().map(|o| o.facing.to_degrees().round()),
                "w": (e.width * 10.0).round() / 10.0, "d": (e.depth * 10.0).round() / 10.0, "m": e.men.round(),
                // moved, turned or reshaped this tick, or marched the last (the invariants' passage of
                // a loose body through a friend's line, phys.rs `transit`; realism_audit.py)
                "mv": e.pos.dist(e.ph.p0) > 1e-3 || e.facing != e.ph.f0 || e.width > e.ph.w0 + 1e-3 || e.depth > e.ph.d0 + 1e-3 || e.phs.marched,
                // passing a friend's line in a relief (phys.rs `relief_passing`): an overlap with a
                // friend is the passage, not a violation (`inv`, the eval's physical aspect)
                "pl": w.relief_passing(i),
                "M": (e.morale * 100.0).round() / 100.0, "C": (e.cohesion * 100.0).round() / 100.0, "F": (e.fatigue * 100.0).round() / 100.0,
                "st": format!("{:?}", e.state), "a": format!("{:?}", e.act), "fm": w.reg.formations[e.form].id,
                // a change of formation under way (its target), and the ranks the body's order gives
                // in its formation (the scenario's, else the formation's): realism_audit.py `thin`
                "fx": if e.form_left > 0.0 { Some(w.reg.formations[e.form_target].id.clone()) } else { None },
                "r0": match e.spawn_ranks { Some((f, r)) if f == e.form => r, _ => w.reg.formations[e.form].ranks },
                "k": e.contacts.iter().map(|&(j, a)| [j as u32, a as u32]).collect::<Vec<_>>(),
                "fe": e.front_enemy.map(|(j, d)| format!("{}@{:.0}", j, d)),
                "ch": e.charge,
                "tg": e.target,
                // The last simulated tick only, even when snapshots are farther apart.
                "fired": e.fired_this_tick(),
                "kw": e.contact_w.iter().map(|&(j, a, w)| serde_json::json!([j, a, (w * 10.0).round() / 10.0])).collect::<Vec<_>>(),
                "am": (e.ammo.iter().sum::<f32>() * 10.0).round() / 10.0,
                "im": (e.idle_m * 10.0).round() / 10.0,
                // the body's own order state (formation_audit.py: why a body stands where it does):
                // mode, goal, sup_hold (halted behind a friend across its way), relief/screen
                // passage, order time, and where it was drawn up
                "md": format!("{:?}", e.mode),
                "gx": e.goal.x.round(), "gy": e.goal.y.round(),
                "sh": e.sup_hold,
                "rp": if e.relief_back.is_some() { "back" } else if e.relief_for.is_some() { "for" } else if e.screen_back.is_some() { "screen" } else { "" },
                "ot": e.order_t.round(),
                "dx": e.dpos.x.round(), "dy": e.dpos.y.round(),
            });
            // Loose files leave gaps that a solid rectangle would cover. Use the same
            // surviving dots and order as Dots::render_with_indices, in metres.
            if let Some(d) = dots.filter(|_| e.active() && e.kind == Kind::Infantry && w.reg.formations[e.form].id == "skirmish") {
                let (start, n) = d.range[i];
                let dm = |x: f32| (x * 10.0).round() as f64 / 10.0;
                let points: Vec<_> = (start as usize..(start + n) as usize)
                    .filter(|&j| d.alive[j])
                    .map(|j| [dm(d.pos[j].x), dm(d.pos[j].y)])
                    .collect();
                o["dots"] = serde_json::json!(points);
            }
            // BSIM_SNAP_OUTLINE=1: the body's box outline as drawn before the lattice, inset 0.3 m, and the
            // pieces it stands on (cells or box) (lattice.rs `outline`, `pieces`; realism_audit.py xself, xcell)
            if outline {
                let ol: Vec<f32> = w.outline(i, 0.3).iter().flat_map(|p| [(p.x * 10.0).round() / 10.0, (p.y * 10.0).round() / 10.0]).collect();
                o["ol"] = serde_json::json!(ol);
                let r1 = |v: f32| (v * 10.0).round() / 10.0;
                let cl: Vec<[f32; 5]> = w.pieces(i).iter().map(|p| [r1(p[0]), r1(p[1]), r1(p[2].to_degrees()), r1(p[3]), r1(p[4])]).collect();
                o["cl"] = serde_json::json!(cl);
            }
            o
        })
        .collect();
    // each command's standing order (formation_audit.py): kind, target, ready time, arrived
    let cmds: serde_json::Map<String, serde_json::Value> = w
        .cmds
        .iter()
        .enumerate()
        .map(|(ci, c)| {
            let o = c.order.as_ref();
            (c.id.clone(), serde_json::json!({
                "k": o.map(|o| format!("{:?}", o.spec.kind)),
                "tg": o.and_then(|o| o.spec.target.as_ref()).map(|t| match t { battlesim::scenario::Target::Pos(p) => format!("{:.0},{:.0}", p[0], p[1]), battlesim::scenario::Target::Named(n) => n.clone() }),
                "rd": o.map(|o| o.ready_t.round()),
                "p": c.parent.map(|p| w.cmds[p].id.clone()),
                "ar": c.arrived,
                "cmd_pos": w.recorded_position(ci).map(|p| [p.x, p.y]),
                "cmd_formed": c.all_elements.iter().any(|&i| {
                    let e = &w.els[i];
                    e.fighting() && !e.state.fleeing() && e.men > 0.0
                }),
                "leader_pos": w.recorded_leader_position(ci).map(|p| [p.x, p.y]),
                // scripted orders still to come to it or a command above it (a sourced reserve waiting)
                "pe": w.script.iter().filter(|sc| !sc.fired && {
                    let mut k = Some(ci);
                    let mut hit = false;
                    while let Some(x) = k { if w.cmds[x].id == sc.entry.to { hit = true; break; } k = w.cmds[x].parent; }
                    hit
                }).count(),
            }))
        })
        .collect();
    writeln!(f, "{}", serde_json::json!({"type": "snap", "t": w.t, "clock": w.clock_str(w.t), "els": els, "cmds": cmds})).unwrap();
}

/// Runs `f` on every unit in the rayon pool, the longest first (by scenario file size, a fair proxy for
/// a battle's cost: waterloo's 100 s runs no longer start last and set the suite's tail), and returns
/// the results in the units' order. Each worker takes the next unit from a shared queue.
fn run_longest_first<R: Send>(units: &[(usize, u64)], inputs: &[ScenarioInput], f: impl Fn(&(usize, u64)) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|&k| (std::cmp::Reverse(inputs[units[k].0].bytes), k));
    let next = AtomicUsize::new(0);
    let out: Vec<Mutex<Option<R>>> = units.iter().map(|_| Mutex::new(None)).collect();
    rayon::scope(|s| {
        for _ in 0..rayon::current_num_threads().min(units.len()) {
            s.spawn(|_| loop {
                let q = next.fetch_add(1, Ordering::Relaxed);
                let Some(&k) = order.get(q) else { break };
                let r = f(&units[k]);
                *out[k].lock().unwrap() = Some(r);
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

/// One observation per seed. Compression within a formation is diagnostic
/// and never increments the hard violation count.
struct RunAudit {
    violations: u64,
    self_overlap_ticks: u64,
    self_overlap_eligible_ticks: u64,
}

/// One run's results for the breakdown.
struct EvalRun {
    seed: u64,
    /// None means unchecked. A checked, clean run must retain its zero.
    audit: Option<RunAudit>,
    res: Vec<battlesim::CheckResult>,
    sum: battlesim::RunSummary,
    /// Counts and eligible body-minutes per command (subordinates included).
    phys: Vec<(String, ([u32; battlesim::fidelity::NPHYS], [u32; 2]))>,
    /// facing jitter (not scored)
    jit: battlesim::fidelity::Jitter,
    /// idle and targeting counters (not scored)
    it: battlesim::fidelity::IdleTgt,
    /// lap/overlap diagnostics (FidLog::lap)
    lap: [f64; 3],
    /// (audit) skirmisher body-minutes in hand contact with formed close-order foot, not routed
    skirm: f64,
    skirm_ex: Vec<String>,
    /// (audit) skirmisher body-minutes on a formed friend's ground
    skirm_own: f64,
}

/// `battlesim eval A.json [B.json ...] [--runs N] [--seed0 N] [--json] [--top K]`
/// Text report per battle (checkpoints, aspects, worst checkpoints by points lost, per-command
/// table, physical-invariant warnings), then a suite summary when more than one battle is given.
/// `--json`: the same as one JSON document on stdout. BSIM_EVAL_JSON=1: the text report followed
/// by one line `EVAL_JSON {...}` per battle (for the pod, whose jobs keep the text output).
fn eval_cmd(args: &[String]) {
    let runs: u64 = arg(args, "--runs").map(|s| s.parse().unwrap()).unwrap_or(16);
    // --seed0 N: first seed is N+1 (extend an earlier N-run eval with new seeds)
    let seed0: u64 = arg(args, "--seed0").map(|s| s.parse().unwrap()).unwrap_or(0);
    if runs == 0 || seed0.checked_add(runs).is_none() {
        eprintln!("eval needs at least one run and a non-overflowing seed range");
        std::process::exit(2);
    }
    let top: usize = arg(args, "--top").map(|s| s.parse().unwrap()).unwrap_or(10);
    let json_only = flag(args, "--json");
    let json_line = std::env::var("BSIM_EVAL_JSON").is_ok();
    let inv = std::env::var("BSIM_EVAL_INV").is_ok();
    // Freeze the references and terrain before scheduling. A file edited during a
    // long suite must not change later seeds or the tests printed in the report.
    let inputs: Vec<_> = args.iter().skip(2).filter(|a| a.ends_with(".json")).map(|path| read_input(path)).collect();
    assert!(!inputs.is_empty(), "scenario path");
    // every (scenario, seed) run goes into one rayon pool, so the cores stay busy until the last run of the
    // whole suite instead of idling while the longest battle finishes its seeds; then report per scenario
    let units: Vec<(usize, u64)> = (0..inputs.len()).flat_map(|i| (0..runs).map(move |s| (i, s))).collect();
    let mut all: Vec<(usize, EvalRun)> = run_longest_first(&units, &inputs, |&(i, seed)| (i, eval_run(&inputs[i], seed0 + seed + 1, inv)));
    let mut battles: Vec<serde_json::Value> = vec![];
    for (i, input) in inputs.iter().enumerate() {
        let out: Vec<EvalRun> = all.extract_if(.., |x| x.0 == i).map(|x| x.1).collect();
        let v = eval_one(input, out, seed0, top, !json_only, inv);
        if json_line && !json_only {
            println!("EVAL_JSON {}", v);
        }
        battles.push(v);
    }
    if json_only {
        println!("{}", serde_json::json!({"scoring_version": battlesim::fidelity::SCORING_VERSION, "runs": runs, "seed0": seed0, "battles": battles}));
        return;
    }
    if battles.len() > 1 {
        print_suite(&battles, top);
    }
}

fn mean(v: &[f32]) -> f32 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f32>() / v.len() as f32
    }
}

/// A run with no violations still contributes to the denominator of each rate.
fn command_physics(w: &World) -> Vec<(String, ([u32; battlesim::fidelity::NPHYS], [u32; 2]))> {
    w.cmds.iter().enumerate().filter_map(|(i, cmd)| {
        let (counts, eligible) = w.phys_for_cmd(i);
        counts.iter().chain(&eligible).any(|&n| n > 0).then(|| (cmd.id.clone(), (counts, eligible)))
    }).collect()
}

fn eval_run(input: &ScenarioInput, seed: u64, inv: bool) -> EvalRun {
    let mut w = input.world(seed);
    // BSIM_EVAL_INV=1: also check the physical invariants of every run (as `battlesim inv`, which
    // only observes) and print one line per run to stderr: "INV s<seed> <path> <summary>"
    if inv {
        w.inv = Some(Default::default());
    }
    w.run_to_end();
    completed_run(input, &w)
}

fn completed_run(input: &ScenarioInput, w: &World) -> EvalRun {
    let path = &input.path;
    let seed = w.seed;
    let audit = w.inv.as_ref().map(|log| {
        eprintln!("INV s{} {} {}", seed, path, log.summary());
        RunAudit {
            violations: log.violations(),
            self_overlap_ticks: log.self_overlap_ticks,
            self_overlap_eligible_ticks: log.self_overlap_eligible_ticks,
        }
    });
    let phys = command_physics(w);
    let sum = w.summary();
    if std::env::var("BSIM_EVAL_RUNS").is_ok() {
        let b: Vec<_> = sum.sides.iter().map(|x| format!("{}:{}", x.id, x.broken_t.map(|t| format!("{:.0}", t)).unwrap_or("-".into()))).collect();
        eprintln!("RUN {} seed {} winner {} broke {}", path, seed, sum.winner.clone().unwrap_or("-".into()), b.join(" "));
    }
    let lap = w.fid.lap;
    let skirm = w.fid.skirm_melee;
    let skirm_ex = w.fid.skirm_melee_ex.iter().map(|&(t, i, j)| format!("{} {} / {}", w.clock_str(t), w.els[i as usize].name, w.els[j as usize].name)).collect();
    let skirm_own = w.fid.skirm_own;
    EvalRun { seed, audit, res: w.evaluate(), sum, phys, jit: w.jitter(), it: w.idle_tgt(), lap, skirm, skirm_ex, skirm_own }
}

#[derive(Default)]
struct Observations {
    z: std::collections::BTreeMap<String, f32>,
    z_n: std::collections::BTreeMap<String, usize>,
    position_error_m: Option<serde_json::Value>,
    event_times_s: Option<Vec<Option<f32>>>,
}

/// The median run may lack an entire command, or only its shape. Average each
/// component over its own observations and report coverage, including zeroes.
fn observations<'a>(test: Option<&battlesim::scenario::CheckTest>, results: impl Iterator<Item = &'a battlesim::CheckResult>, seed0: u64) -> Observations {
    use battlesim::scenario::CheckTest;
    let mut obs = Observations::default();
    // Preserve seed order and missing events. Comparing the median runs for two
    // different checkpoints can invent a sequence that occurred in neither.
    if matches!(test, Some(CheckTest::Contact { .. } | CheckTest::ArmyBreaks { .. }
        | CheckTest::Routs { .. } | CheckTest::LeaderKilled { .. }
        | CheckTest::Engagement { state: battlesim::scenario::EngState::FirstContact, .. })) {
        obs.event_times_s = Some(vec![]);
    }
    let mut distances = vec![];
    let mut runs = 0;
    let mut worst: Option<(u64, f32)> = None;
    if matches!(test, Some(CheckTest::Disposition { relation: Some(_), .. } | CheckTest::Position { relation: Some(_), .. })) {
        obs.z_n.insert("relation".into(), 0);
    }
    if let Some(CheckTest::Disposition { pos, facing, front, depth, spread_sd, relation, .. }) = test {
        let location = if relation.is_some() { "map" } else { "pos" };
        for (key, specified) in [(location, pos.is_some()), ("facing", facing.is_some()), ("front", front.is_some()), ("depth", depth.is_some()), ("spread", spread_sd.is_some())] {
            if specified {
                obs.z_n.insert(key.into(), 0);
            }
        }
    }
    for (index, result) in results.enumerate() {
        runs += 1;
        if let Some(times) = &mut obs.event_times_s { times.push(result.event_s); }
        for (key, z) in &result.z {
            *obs.z.entry(key.clone()).or_default() += z;
            *obs.z_n.entry(key.clone()).or_default() += 1;
        }
        let distance = match test {
            Some(CheckTest::Position { tol, relation: Some(_), .. }) => {
                result.z.iter().find(|(k, _)| k == "map").map(|(_, z)| z * tol)
            }
            Some(CheckTest::Position { .. }) if result.value >= 0.0 => Some(result.value),
            Some(CheckTest::Disposition { pos: Some(_), pos_sd, .. }) => {
                result.z.iter().find(|(k, _)| k == "pos" || k == "map").map(|(_, z)| z * pos_sd)
            }
            _ => None,
        };
        if let Some(d) = distance {
            distances.push(d);
            if worst.is_none_or(|(_, max)| d > max) {
                worst = Some((seed0 + index as u64 + 1, d));
            }
        }
    }
    for (key, z) in &mut obs.z {
        *z /= obs.z_n[key] as f32;
    }
    if matches!(test, Some(CheckTest::Position { .. } | CheckTest::Disposition { pos: Some(_), .. })) {
        obs.position_error_m = Some(serde_json::json!({
            "observed": distances.len(), "missing": runs - distances.len(),
            "mean": worst.map(|_| mean(&distances)), "max": worst.map(|(_, d)| d), "worst_seed": worst.map(|(seed, _)| seed)
        }));
    }
    obs
}

fn eval_one(input: &ScenarioInput, out: Vec<EvalRun>, seed0: u64, top: usize, text: bool, inv: bool) -> serde_json::Value {
    use battlesim::fidelity::{checkpoint_weight_points, weighted_fidelity, NPHYS, PHYS_HARD, PHYS_NAMES, SCORING_VERSION};
    let t0 = Instant::now();
    let runs = out.len();
    let path = &input.path;
    let w0 = input.world(1);
    let grading = w0.grading.clone();
    let name = w0.name.clone();
    let scen = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    if text {
        println!("=== eval {} runs in {:.1}s  [{}]", runs, t0.elapsed().as_secs_f32(), scen);
        println!("  scoring version: {SCORING_VERSION}");
    }
    let invariant_violations = inv.then(|| out.iter().map(|r| {
        let audit = r.audit.as_ref().expect("checked run");
        serde_json::json!({
            "seed": r.seed, "violations": audit.violations,
            "self_overlap_ticks": audit.self_overlap_ticks,
            "self_overlap_eligible_ticks": audit.self_overlap_eligible_ticks,
        })
    }).collect::<Vec<_>>());
    if out.is_empty() {
        return serde_json::json!({"scenario": scen, "name": name, "scoring_version": SCORING_VERSION, "runs": 0, "invariant_violations": invariant_violations});
    }
    let n = out.len() as f32;
    let nsides = out[0].sum.sides.len();
    let mut sides_j = vec![];
    for s in 0..nsides {
        let mut v: Vec<f32> = out.iter().map(|r| r.sum.sides[s].losses / r.sum.sides[s].men0.max(1.0)).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sname = &out[0].sum.sides[s].name;
        let (p10, p50, p90) = (v[(v.len() as f32 * 0.1) as usize], v[v.len() / 2], v[((v.len() as f32 * 0.9) as usize).min(v.len() - 1)]);
        if text {
            println!("  {:<28} loss% p10 {:>5.1}  p50 {:>5.1}  p90 {:>5.1}", sname, p10 * 100.0, p50 * 100.0, p90 * 100.0);
        }
        // Counts per run. A surrender contributes to both the prisoner
        // total and its subset, never twice to loss_p50.
        let sides = out.iter().map(|r| &r.sum.sides[s]);
        let killed = sides.clone().map(|sd| sd.killed).sum::<f32>() / n;
        let captured = sides.clone().map(|sd| sd.captured).sum::<f32>() / n;
        let surrendered = sides.map(|sd| sd.surrendered).sum::<f32>() / n;
        if text {
            println!("    mean killed {killed:.1}, captured {captured:.1} (including {surrendered:.1} surrendered)");
        }
        sides_j.push(serde_json::json!({"id": out[0].sum.sides[s].id, "name": sname, "loss_p50": p50,
            "killed_mean": killed, "captured_mean": captured, "surrendered_mean": surrendered}));
    }
    let mut wins: std::collections::BTreeMap<String, u32> = Default::default();
    for r in &out {
        *wins.entry(r.sum.winner.clone().unwrap_or("-".into())).or_insert(0) += 1;
    }
    if text {
        println!("  winners: {:?} (unscored)", wins);
    }
    // per checkpoint, over runs
    struct Cp {
        index: usize,
        id: String,
        desc: String,
        grade: String,
        aspect: String,
        wt: f32,
        weight_points: f32,
        cl: f32,
        /// sd of the closeness over the runs (0: the check never varies with the seed)
        cl_sd: f32,
        pass: f32,
        median: f32,
        measured: String,
        obs: Observations,
        cmds: Vec<String>,
        lost: f32,
    }
    let points = checkpoint_weight_points(&grading, &out[0].res);
    let mut cps: Vec<Cp> = vec![];
    let mut score = 0.0;
    let mut wsum = 0.0;
    for (c, &weight_points) in points.iter().enumerate() {
        let cp = &out[0].res[c];
        let wt = battlesim::scenario::grade_weight(&cp.grade);
        let passes = out.iter().filter(|r| r.res[c].pass).count() as f32;
        let mut vals: Vec<f32> = out.iter().map(|r| r.res[c].value).collect();
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // Average the credit for each run, preserving continuous scores even for passes.
        let cls: Vec<f32> = out.iter().map(|r| r.res[c].closeness()).collect();
        let cl = mean(&cls);
        let cl_sd = (cls.iter().map(|x| (x - cl) * (x - cl)).sum::<f32>() / cls.len() as f32).sqrt();
        // the run whose closeness is the median one stands for "what the sim does"
        let mut order: Vec<usize> = (0..out.len()).collect();
        order.sort_by(|&a, &b| cls[a].partial_cmp(&cls[b]).unwrap());
        let rep = &out[order[order.len() / 2]].res[c];
        let obs = observations(w0.checkpoints.get(c).map(|cp| &cp.test), out.iter().map(|r| &r.res[c]), seed0);
        score += wt * passes / n;
        wsum += wt;
        cps.push(Cp { index: c, id: cp.id.clone(), desc: cp.desc.clone(), grade: cp.grade.clone(), aspect: cp.aspect.clone(), wt, weight_points, cl, cl_sd, pass: passes / n, median: vals[vals.len() / 2], measured: rep.measured.clone(), obs, cmds: cp.cmds.clone(), lost: weight_points * (1.0 - cl) });
    }
    // aspects: grade-weighted mean closeness; the battle's fidelity weights the aspects by `grading`
    let mut asp: std::collections::BTreeMap<String, (f32, f32, u32)> = Default::default();
    for c in &cps {
        let a = asp.entry(c.aspect.clone()).or_insert((0.0, 0.0, 0));
        a.0 += c.wt * c.cl;
        a.1 += c.wt;
        a.2 += 1;
    }
    // an aspect's weight scales with its evidence (grading.effective_weight): a lone check does
    // not carry the whole aspect weight
    let gw = |k: &str| grading.effective_weight(k, asp.get(k).map(|a| a.1).unwrap_or(0.0));
    // Apply the ceiling before averaging. A different defining outcome
    // may be missed on each seed, even when the mean looks plausible.
    let mut raw_total = 0.0f64;
    let mut total = 0.0f64;
    let mut limited = 0;
    let run_scores: Vec<_> = out.iter().map(|r| {
        let raw = weighted_fidelity(&points, r.res.iter().map(battlesim::CheckResult::closeness));
        let ceiling = battlesim::fidelity::outcome_ceiling(&grading, &r.res);
        let score = raw.min(ceiling);
        raw_total += f64::from(raw);
        total += f64::from(score);
        if ceiling < raw { limited += 1; }
        let outcomes: std::collections::BTreeMap<_, _> = r.res.iter()
            .filter(|c| grading.outcome_checks.contains(&c.id))
            .map(|c| (&c.id, c.closeness())).collect();
        serde_json::json!({
            "seed": r.seed, "weighted_fidelity": raw, "outcome_ceiling": ceiling,
            "fidelity": score, "outcome_closeness": outcomes,
            "sides": r.sum.sides,
        })
    }).collect();
    let raw = raw_total / runs as f64;
    let fidelity = total / runs as f64;
    // the points of fidelity carried by checks whose closeness is the same in every run
    let constant_share: f32 = cps.iter().filter(|c| c.cl_sd < 1e-6).map(|c| c.weight_points).sum();
    if text {
        for c in &cps {
            println!("   [{}] {:>5.1}%  close {:>4.2}  {:<30} median={:<9.3} {}", c.grade, 100.0 * c.pass, c.cl, c.id, c.median, c.desc);
        }
        println!("  HISTORICAL CLOSENESS: {:.1}%  (mean 2^-error over checkpoints and runs)", 100.0 * cps.iter().map(|c| c.wt * c.cl).sum::<f32>() / wsum.max(1e-6));
        for (k, (sv, sw, nk)) in &asp {
            let g = gw(k);
            let lost: f32 = cps.iter().filter(|c| &c.aspect == k).map(|c| c.lost).sum();
            println!("    {:<11} closeness {:>5.1}%  (battle weight {:.1} of {:.1} set, {:>2} checks, costs {:>4.1} pts)", k, 100.0 * sv / sw.max(1e-6), g, grading.weight(k), nk, lost);
        }
        if !grading.note.is_empty() {
            println!("    weights: {}", grading.note);
        }
        if !grading.outcome_checks.is_empty() {
            println!("  Weighted components {:.1}%. Defining outcomes limited {limited}/{runs} runs.", raw);
            for cp in cps.iter().filter(|c| grading.outcome_checks.contains(&c.id)) {
                println!("    {} mean match {:.1}% ({})", cp.id, 100.0 * cp.cl, cp.measured);
            }
        }
        println!("  BATTLE FIDELITY (outcome-limited closeness): {:.1}%", fidelity);
        if runs > 1 {
            println!("  checks with constant closeness across these seeds carry {:.0}% of the weighted components", constant_share);
        }
        println!("  The following legacy pass rate weights grades only and includes setup.");
        println!("  HISTORICAL FIDELITY SCORE: {:.1}%", 100.0 * score / wsum.max(1e-6));
    }
    // physical: hard invariants and per-command attribution
    let phys_mean: Vec<f32> = (0..NPHYS).map(|k| mean(&out.iter().map(|r| r.res.iter().find(|x| x.id == format!("phys_{}", PHYS_NAMES[k])).map(|x| x.value).unwrap_or(0.0)).collect::<Vec<_>>())).collect();
    let hard: Vec<(String, f32)> = (0..PHYS_HARD).filter(|&k| phys_mean[k] > 0.0).map(|k| (PHYS_NAMES[k].to_string(), phys_mean[k])).collect();
    let jit: [f32; 5] = [
        mean(&out.iter().map(|r| r.jit.rev_per_hr).collect::<Vec<_>>()),
        mean(&out.iter().map(|r| r.jit.rot_per_min).collect::<Vec<_>>()),
        mean(&out.iter().map(|r| r.jit.line_disc).collect::<Vec<_>>()),
        mean(&out.iter().map(|r| r.jit.line_bad).collect::<Vec<_>>()),
        mean(&out.iter().map(|r| r.jit.body_min).collect::<Vec<_>>()),
    ];
    use battlesim::fidelity::{IDLE_CATS, NIDLE, NTGT, TGT_CATS};
    let idle: Vec<f32> = (0..NIDLE).map(|k| mean(&out.iter().map(|r| r.it.idle[k] / 60.0).collect::<Vec<_>>())).collect();
    let tgt: Vec<f32> = (0..NTGT).map(|k| mean(&out.iter().map(|r| r.it.tgt[k] / 60.0).collect::<Vec<_>>())).collect();
    let idle_bad: f32 = idle[4..].iter().sum();
    let tgt_all: f32 = tgt.iter().sum();
    let skirm_mean = mean(&out.iter().map(|r| r.skirm as f32).collect::<Vec<_>>());
    let skirm_own = mean(&out.iter().map(|r| r.skirm_own as f32).collect::<Vec<_>>());
    let mut ranked: Vec<&Cp> = cps.iter().collect();
    ranked.sort_by(|a, b| b.lost.partial_cmp(&a.lost).unwrap());
    if text {
        let ip: Vec<String> = (0..NIDLE).map(|k| format!("{} {:.0}", IDLE_CATS[k], idle[k])).collect();
        let tp: Vec<String> = (0..NTGT).map(|k| format!("{} {:.0}", TGT_CATS[k], tgt[k])).collect();
        println!("  IDLE body-min (not scored; illegit {:.0}): {}", idle_bad, ip.join(", "));
        println!("  TARGETING body-min (not scored; {:.0}): {}", tgt_all, tp.join(", "));
        if let Some(r) = out.first() {
            let wp: Vec<String> = r.it.worst.iter().take(8).map(|(n, k, v)| format!("{n} {k} {:.0}m", v / 60.0)).collect();
            println!("    worst (first run): {}", wp.join("; "));
        }
        let ex = out.first().map(|r| r.skirm_ex.iter().take(3).cloned().collect::<Vec<_>>().join("; ")).unwrap_or_default();
        println!("  physical (audit, not scored): skirm_melee {:.1} body-min/run (loose or skirmish bodies hand to hand with formed close-order foot, not routed){}", skirm_mean, if ex.is_empty() { String::new() } else { format!("; e.g. {ex}") });
        println!("  physical (audit, not scored): skirm_own {:.1} body-min/run (loose or skirmish foot standing on a formed friend's ground)", skirm_own);
        if !hard.is_empty() {
            let parts: Vec<String> = hard.iter().map(|(k, v)| format!("{k} {v:.1}")).collect();
            println!("  !!! PHYSICAL INVARIANTS VIOLATED in {}: {} (mean per run; see phys_* below)", scen, parts.join(", "));
        }
        println!(
            "  FACING JITTER (not scored): reversals {:.1}/body-hr, idle rotation {:.2} deg/body-min, line discordance {:.1} deg ({:.0}% of pairs > 10 deg), {:.0} body-min",
            jit[0], jit[1], jit[2], 100.0 * jit[3], jit[4]
        );
        println!("  WORST CHECKPOINTS (weighted points lost before outcome limits, measured = the median run):");
        for c in ranked.iter().take(top) {
            let z: Vec<String> = c.obs.z_n.iter().map(|(k, count)| {
                let value = c.obs.z.get(k).map(|v| format!("{v:.2}")).unwrap_or_else(|| "-".into());
                if *count == out.len() { format!("{k} {value}") } else { format!("{k} {value} ({count}/{runs})") }
            }).collect();
            println!("   -{:>4.1}  {:<11} {:<30} close {:.2}  z [{}]", c.lost, c.aspect, c.id, c.cl, z.join(", "));
            println!("          measured: {}", c.measured);
            println!("          expected: {}", c.desc.chars().take(200).collect::<String>());
        }
    }
    // per command: disposition z per component, contact z, physical violations
    #[derive(Default)]
    struct CommandRow {
        disposition: std::collections::BTreeMap<String, Vec<f32>>,
        observed: usize,
        contact: Vec<f32>,
        lost: f32,
    }
    let mut cmd_rows: std::collections::BTreeMap<String, CommandRow> = Default::default();
    for (c, cp) in cps.iter().enumerate() {
        for id in &cp.cmds {
            let row = cmd_rows.entry(id.clone()).or_default();
            row.lost += cp.lost;
            if cp.aspect == "disposition" {
                for k in cp.obs.z_n.keys() {
                    row.disposition.entry(k.clone()).or_default();
                }
            }
            if cp.aspect == "disposition" || cp.aspect == "contact" {
                for r in &out {
                    if cp.aspect == "disposition" && !r.res[c].z.is_empty() {
                        row.observed += 1;
                    }
                    for (k, v) in &r.res[c].z {
                        if cp.aspect == "contact" {
                            row.contact.push(*v);
                        } else {
                            row.disposition.entry(k.clone()).or_default().push(*v);
                        }
                    }
                }
            }
        }
    }
    // per command: hard violations per run; facing and melee gap as shares of its body-minutes
    let mut phys_cmd: std::collections::BTreeMap<String, [f32; NPHYS]> = Default::default();
    let mut phys_den: std::collections::BTreeMap<String, [f32; 2]> = Default::default();
    for r in &out {
        for (id, (v, d)) in &r.phys {
            let e = phys_cmd.entry(id.clone()).or_insert([0.0; NPHYS]);
            for k in 0..NPHYS {
                e[k] += v[k] as f32 / n;
            }
            let dd = phys_den.entry(id.clone()).or_insert([0.0; 2]);
            dd[0] += d[0] as f32 / n;
            dd[1] += d[1] as f32 / n;
        }
    }
    for (id, p) in phys_cmd.iter_mut() {
        let d = phys_den.get(id).copied().unwrap_or([0.0; 2]);
        p[5] = if d[0] > 0.0 { p[5] / d[0] } else { 0.0 };
        p[6] = if d[1] > 0.0 { p[6] / d[1] } else { 0.0 };
    }
    // Include clean exposed leaves in JSON so rates can be pooled across seed ranges.
    for id in phys_cmd.keys() {
        let leaf = w0.cmd_ix.get(id).map(|&c| w0.cmds[c].children.is_empty()).unwrap_or(false);
        if leaf && !cmd_rows.contains_key(id) {
            cmd_rows.insert(id.clone(), Default::default());
        }
    }
    let mut rows: Vec<(String, serde_json::Value, f32)> = vec![];
    for (id, CommandRow { disposition: dz, observed, contact: cz, lost }) in &cmd_rows {
        let p = phys_cmd.get(id).copied().unwrap_or([0.0; NPHYS]);
        let comp = |k: &str| dz.get(k).filter(|v| !v.is_empty()).map(|v| mean(v));
        let eligible = phys_den.get(id).copied().unwrap_or_default();
        let j = serde_json::json!({
            "command": id, "points_lost": lost,
            "disp_z": {"pos": comp("pos"), "relation": comp("relation"), "map": comp("map"), "facing": comp("facing"), "front": comp("front"), "depth": comp("depth"), "spread": comp("spread"), "n": *observed as f32 / n},
            "disp_z_n": dz.iter().map(|(k, v)| (k, v.len())).collect::<std::collections::BTreeMap<_, _>>(),
            "contact_z": if cz.is_empty() { None } else { Some(mean(cz)) }, "contact_n": cz.len() as f32 / n,
            "phys": (0..NPHYS).map(|k| (PHYS_NAMES[k].to_string(), p[k])).collect::<std::collections::BTreeMap<_, _>>(),
            "phys_body_minutes_per_run": {"facing": eligible[0], "melee_gap": eligible[1]},
            "phys_hard": p[..PHYS_HARD].iter().sum::<f32>(),
        });
        rows.push((id.clone(), j, *lost));
    }
    rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
    if text {
        println!("  PER COMMAND (mean z over keyframes and runs; physical = violations per run attributed to its bodies):");
        println!("   {:<18} {:>5}  {:>5} {:>6} {:>6} {:>5} {:>5}  {:>7}  {:>6} {:>7} {:>6}", "command", "pts", "pos", "rel", "facing", "front", "depth", "contact", "hard", "away%", "mgap%");
        let f = |v: &serde_json::Value| v.as_f64().map(|x| format!("{:.2}", x.abs())).unwrap_or("-".into());
        let named: std::collections::BTreeSet<_> = cps.iter().flat_map(|c| &c.cmds).collect();
        for (id, j, lost) in &rows {
            if !named.contains(id) && !phys_cmd[id].iter().any(|&v| v > 0.0) {
                continue;
            }
            let d = &j["disp_z"];
            let ph = &j["phys"];
            println!(
                "   {:<18} {:>5.1}  {:>5} {:>6} {:>6} {:>5} {:>5}  {:>7}  {:>6.1} {:>7.1} {:>6.1}",
                id.chars().take(18).collect::<String>(), lost, f(&d["pos"]), f(&d["relation"]), f(&d["facing"]), f(&d["front"]), f(&d["depth"]), f(&j["contact_z"]),
                j["phys_hard"].as_f64().unwrap_or(0.0), 100.0 * ph["facing"].as_f64().unwrap_or(0.0), 100.0 * ph["melee_gap"].as_f64().unwrap_or(0.0)
            );
        }
    }
    // lap/overlap diagnostics, mean over runs (not scored; lap_overlap_report.md)
    let lap_ovl = out.iter().map(|r| r.lap[0]).sum::<f64>() / n as f64;
    let (lap_e, lap_d) = (out.iter().map(|r| r.lap[1]).sum::<f64>(), out.iter().map(|r| r.lap[2]).sum::<f64>());
    let lap_frac = if lap_d > 0.0 { lap_e / lap_d } else { f64::NAN };
    if text {
        println!("  lap/overlap: enemy_ovl {:.0} m2s  flank_lap {:.2} ({:.0}/{:.0} side-minutes)", lap_ovl, lap_frac, lap_e, lap_d);
    }
    serde_json::json!({
        "scenario": scen, "name": name, "scoring_version": SCORING_VERSION, "runs": runs, "seed0": seed0, "fidelity": fidelity, "constant_share": constant_share,
        "weighted_fidelity": raw, "outcome_checks": grading.outcome_checks, "run_scores": run_scores,
        "enemy_ovl_m2s": lap_ovl, "flank_lap": if lap_d > 0.0 { serde_json::json!(lap_frac) } else { serde_json::Value::Null }, "flank_lap_n": lap_d,
        "fidelity_score": 100.0 * score / wsum.max(1e-6),
        "sides": sides_j, "winners": wins,
        "aspects": asp.iter().map(|(k, (sv, sw, nk))| serde_json::json!({"aspect": k, "closeness": 100.0 * sv / sw.max(1e-6), "weight": gw(k), "weight_set": grading.weight(k), "evidence": sw, "n": nk,
            "points_lost": cps.iter().filter(|c| &c.aspect == k).map(|c| c.lost).sum::<f32>()})).collect::<Vec<_>>(),
        "checkpoints": ranked.iter().map(|c| serde_json::json!({"id": c.id, "test": w0.checkpoints.get(c.index).map(|cp| &cp.test), "desc": c.desc, "grade": c.grade, "aspect": c.aspect, "closeness": c.cl, "closeness_sd": c.cl_sd, "weight": c.wt, "weight_points": c.weight_points, "pass": c.pass,
            "median": c.median, "measured": c.measured, "z": c.obs.z, "z_n": c.obs.z_n, "position_error_m": c.obs.position_error_m, "event_times_s": c.obs.event_times_s,
            "commands": c.cmds, "points_lost": c.lost})).collect::<Vec<_>>(),
        "commands": rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>(),
        "physical": (0..NPHYS).map(|k| (PHYS_NAMES[k].to_string(), phys_mean[k])).collect::<std::collections::BTreeMap<_, _>>(),
        "idle_min": (0..NIDLE).map(|k| (IDLE_CATS[k].to_string(), idle[k])).collect::<std::collections::BTreeMap<_, _>>(),
        "idle_bad_min": idle_bad,
        "target_min": (0..NTGT).map(|k| (TGT_CATS[k].to_string(), tgt[k])).collect::<std::collections::BTreeMap<_, _>>(),
        "target_bad_min": tgt_all,
        "jitter": {"reversals_per_body_hr": jit[0], "rotation_deg_per_body_min": jit[1], "line_discordance_deg": jit[2], "line_pairs_over_10deg": jit[3], "body_min": jit[4]},
        "skirm_melee": skirm_mean,
        "skirm_own": skirm_own,
        "invariant_violations": invariant_violations,
        "hard_violations": hard.iter().map(|(k, v)| (k.clone(), *v)).collect::<std::collections::BTreeMap<_, _>>(),
    })
}

#[cfg(test)]
mod eval_tests {
    use super::*;
    use battlesim::{geom::V2, world::Disposition};

    #[test]
    fn cap_each_seed_before_combining_opposite_misses() {
        let scenario = Scenario::parse(r#"{
            "name":"Separate outcomes", "duration_h":0.002, "start":"08:00",
            "map":{"width":1000,"height":1000,"cell":20},
            "sides":[{"id":"a","name":"A","retreat_bearing":0},
                     {"id":"b","name":"B","retreat_bearing":180}],
            "oob":[{"id":"left","name":"Left","side":"a"},
                   {"id":"right","name":"Right","side":"b"}],
            "grading":{"outcome_checks":["dead","taken"],"physical":0},
            "checkpoints":[
                {"id":"dead","kind":"losses","side":"a","count":"killed","min":0.5},
                {"id":"taken","kind":"losses","side":"a","count":"captured","min":0.1}
            ]
        }"#).unwrap();
        let input = ScenarioInput { path: "outcomes.json".into(), bytes: 0, scenario };
        let mut runs = vec![eval_run(&input, 8, false), eval_run(&input, 9, false)];
        for (i, run) in runs.iter_mut().enumerate() {
            for (j, result) in run.res.iter_mut().take(2).enumerate() {
                result.err = if i == j { 2.0 } else { 0.0 };
                result.pass = i != j;
            }
        }
        let report = eval_one(&input, runs, 7, 0, false, false);
        assert_eq!(report["run_scores"][0]["seed"], 8);
        assert_eq!(report["run_scores"][1]["outcome_closeness"]["taken"], 0.25);
        assert_eq!(report["weighted_fidelity"], 62.5);
        assert_eq!(report["fidelity"], 25.0);
    }

    #[test]
    fn evaluation_reuses_the_loaded_scenario_and_elevation_file() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("battlesim-eval-input-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut scene: serde_json::Value = serde_json::from_str(include_str!("../../../scenarios/tests/cav_vs_square.json")).unwrap();
        scene["duration_h"] = serde_json::json!(0.001);
        scene["map"]["dem"] = serde_json::json!({"file":"elev.u16","nx":2,"ny":2,"cell":2000,"offset":0,"scale":1});
        let path = dir.join("scene.json");
        fs::write(&path, scene.to_string()).unwrap();
        fs::write(dir.join("elev.u16"), [42, 0, 42, 0, 42, 0, 42, 0]).unwrap();
        let input = read_input(path.to_str().unwrap());
        fs::remove_file(&path).unwrap();
        fs::remove_file(dir.join("elev.u16")).unwrap();
        fs::remove_dir(&dir).unwrap();

        let height = input.world(1).terrain.elev_at(V2::new(1000.0, 1000.0));
        assert!((height - 42.0).abs() < 1e-4);
        let runs = vec![eval_run(&input, 2, false), eval_run(&input, 3, false)];
        let report = eval_one(&input, runs, 1, 0, false, false);
        assert_eq!(report["name"], scene["name"]);
        assert_eq!(report["runs"], 2);
    }

    #[test]
    fn position_report_keeps_partial_and_missing_observations_distinct() {
        let mut w = World::from_json(r#"{
            "name":"observations", "duration_h":1, "start":"08:00",
            "map":{"width":1000,"height":1000,"cell":20},
            "sides":[{"id":"s","name":"Side","retreat_bearing":0}],
            "oob":[{"id":"c","name":"Command","side":"s"}],
            "checkpoints":[{"id":"d","kind":"disposition","command":"c","at":"08:00",
                "pos":[100,200],"pos_sd":0.5,"facing":0,"facing_sd":10}]
        }"#).unwrap();
        w.hist.t.push(0.0);
        w.hist.cmd_pos[0].push(None);
        w.hist.cmd_disp[0].push(None);
        let missing = w.evaluate();
        w.hist.cmd_pos[0][0] = Some(V2::new(250.0, 200.0));
        let partial = w.evaluate();
        w.hist.cmd_pos[0][0] = Some(V2::new(150.0, 200.0));
        w.hist.cmd_disp[0][0] = Some(Disposition::default());
        let full = w.evaluate();

        let test = Some(&w.checkpoints[0].test);
        let obs = observations(test, [&missing[0], &partial[0], &full[0]].into_iter(), 20);
        assert_eq!(obs.z["pos"], 200.0);
        assert_eq!(obs.z_n["pos"], 2);
        assert_eq!(obs.z_n["facing"], 1);
        assert_eq!(obs.position_error_m.unwrap(), serde_json::json!({
            "observed":2, "missing":1, "mean":100.0, "max":150.0, "worst_seed":22
        }));
        let none = observations(test, [&missing[0]].into_iter(), 0);
        assert_eq!(none.z_n["pos"], 0);
        assert!(none.z.is_empty());
        assert!(none.position_error_m.unwrap()["mean"].is_null());
    }

    #[test]
    fn clean_runs_retain_physical_exposure() {
        let mut w = load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/cav_vs_square.json"), Some(1));
        let command = w.cmd_ix["bn"];
        let body = w.cmds[command].all_elements[0];
        w.fid.phys_el_den = vec![[0; 2]; w.els.len()];
        w.fid.phys_el_den[body] = [37, 5];
        let rows = command_physics(&w);
        let (_, (violations, exposure)) = rows.iter().find(|(id, _)| id == "bn").unwrap();
        assert!(violations.iter().all(|&n| n == 0));
        assert_eq!(*exposure, [37, 5]);
    }
}

/// Suite summary: mean closeness per aspect over the battles, and the worst checkpoints overall.
fn print_suite(battles: &[serde_json::Value], top: usize) {
    println!("\n=== SUITE ({} battles)", battles.len());
    let fid: Vec<f32> = battles.iter().map(|b| b["fidelity"].as_f64().unwrap_or(0.0) as f32).collect();
    println!("  mean battle fidelity {:.1}%", mean(&fid));
    println!("  FACING JITTER per battle (not scored): rev/body-hr  rot deg/body-min  line disc deg  pairs>10deg");
    let mut jt = [0.0f32; 4];
    for b in battles {
        let j = &b["jitter"];
        let v = ["reversals_per_body_hr", "rotation_deg_per_body_min", "line_discordance_deg", "line_pairs_over_10deg"].map(|k| j[k].as_f64().unwrap_or(0.0) as f32);
        println!("    {:<22} {:>7.1} {:>10.2} {:>13.1} {:>11.0}%", b["scenario"].as_str().unwrap_or(""), v[0], v[1], v[2], 100.0 * v[3]);
        for k in 0..4 {
            jt[k] += v[k] / battles.len() as f32;
        }
    }
    println!("    {:<22} {:>7.1} {:>10.2} {:>13.1} {:>11.0}%", "MEAN", jt[0], jt[1], jt[2], 100.0 * jt[3]);
    {
        use battlesim::fidelity::{IDLE_CATS, TGT_CATS};
        let ih: Vec<&str> = IDLE_CATS.iter().map(|s| &s[..s.len().min(7)]).collect();
        let th: Vec<&str> = TGT_CATS.iter().map(|s| &s[..s.len().min(7)]).collect();
        println!("  IDLE / TARGETING body-min per battle (not scored): idle {} | target {}", ih.join(" "), th.join(" "));
        let mut tot = [0.0f32; 2];
        for b in battles {
            let iv: Vec<String> = IDLE_CATS.iter().map(|k| format!("{:>7.0}", b["idle_min"][k].as_f64().unwrap_or(0.0))).collect();
            let tv: Vec<String> = TGT_CATS.iter().map(|k| format!("{:>7.0}", b["target_min"][k].as_f64().unwrap_or(0.0))).collect();
            let (ib, tb) = (b["idle_bad_min"].as_f64().unwrap_or(0.0) as f32, b["target_bad_min"].as_f64().unwrap_or(0.0) as f32);
            tot[0] += ib;
            tot[1] += tb;
            println!("    {:<14} bad {:>5.0} |{} | bad {:>5.0} |{}", b["scenario"].as_str().unwrap_or(""), ib, iv.join(""), tb, tv.join(""));
        }
        println!("    {:<14} bad {:>5.0} idle, {:.0} targeting body-min", "TOTAL", tot[0], tot[1]);
    }
    let mut asp: std::collections::BTreeMap<String, Vec<f32>> = Default::default();
    for b in battles {
        for a in b["aspects"].as_array().into_iter().flatten() {
            asp.entry(a["aspect"].as_str().unwrap_or("").to_string()).or_default().push(a["closeness"].as_f64().unwrap_or(0.0) as f32);
        }
    }
    for (k, v) in &asp {
        println!("    {:<11} mean closeness {:>5.1}%  over {} battles", k, mean(v), v.len());
    }
    let mut all: Vec<(f32, String, String, String, String)> = vec![];
    for b in battles {
        for c in b["checkpoints"].as_array().into_iter().flatten() {
            all.push((c["points_lost"].as_f64().unwrap_or(0.0) as f32, b["scenario"].as_str().unwrap_or("").into(), c["aspect"].as_str().unwrap_or("").into(), c["id"].as_str().unwrap_or("").into(), c["measured"].as_str().unwrap_or("").into()));
        }
    }
    all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!("  WORST CHECKPOINTS OVERALL (weighted points lost before outcome limits):");
    for x in all.iter().take(top) {
        println!("   -{:>4.1}  {:<14} {:<11} {:<30} {}", x.0, x.1, x.2, x.3, x.4.chars().take(110).collect::<String>());
    }
    let sk: Vec<String> = battles.iter().map(|b| format!("{} {:.1}", b["scenario"].as_str().unwrap_or(""), b["skirm_melee"].as_f64().unwrap_or(0.0))).collect();
    println!("  skirm_melee body-min/run (audit): total {:.1}; {}", battles.iter().map(|b| b["skirm_melee"].as_f64().unwrap_or(0.0)).sum::<f64>(), sk.join(", "));
    let so: Vec<String> = battles.iter().map(|b| format!("{} {:.1}", b["scenario"].as_str().unwrap_or(""), b["skirm_own"].as_f64().unwrap_or(0.0))).collect();
    println!("  skirm_own body-min/run (audit): total {:.1}; {}", battles.iter().map(|b| b["skirm_own"].as_f64().unwrap_or(0.0)).sum::<f64>(), so.join(", "));
    let hard: Vec<String> = battles.iter().filter(|b| b["hard_violations"].as_object().map(|o| !o.is_empty()).unwrap_or(false)).map(|b| b["scenario"].as_str().unwrap_or("").to_string()).collect();
    if !hard.is_empty() {
        println!("  !!! PHYSICAL INVARIANTS VIOLATED in {} of {} battles: {}", hard.len(), battles.len(), hard.join(", "));
    }
}
