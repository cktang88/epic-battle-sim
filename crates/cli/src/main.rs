//! battlesim CLI
//!   battlesim run <scenario.json> [--seed N] [--events] [--until HH:MM]
//!   battlesim eval <scenario.json> [--runs N]      Monte Carlo vs historical checkpoints
//!   battlesim timeline <scenario.json> [--seed N]  key events only
//!   battlesim bench [--elements N] [--minutes M]

use battlesim::World;
use rayon::prelude::*;
use std::time::Instant;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}
fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn load(path: &str, seed: Option<u64>) -> World {
    let src = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let sc: battlesim::scenario::Scenario = serde_json::from_str(&src).unwrap_or_else(|e| panic!("parse {path}: {e}"));
    World::new(sc, seed).unwrap_or_else(|e| panic!("build {path}: {e}"))
}

const KEY_EVENTS: &[&str] = &[
    "order", "order_lost", "order_declined", "initiative", "halt", "arrive", "rout", "rally", "army_broken", "leader_killed", "leader_wounded", "leader_fled", "charge_refused",
    "broke_before_contact", "impact", "breach", "formed_square", "zone", "surrender", "rampage", "feint_turn", "pursuit", "stall", "relief", "end", "destroyed", "retire",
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
        "run" | "timeline" => {
            let path = args.get(2).expect("scenario path");
            let seed = arg(&args, "--seed").map(|s| s.parse().unwrap());
            let mut w = load(path, seed);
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
            let mut snap = arg(&args, "--snap").map(|f| std::io::BufWriter::new(std::fs::File::create(f).expect("snap file")));
            let snap_every: f32 = arg(&args, "--snap-every").map(|s| s.parse().unwrap()).unwrap_or(60.0);
            let mut snapped = 0usize;
            let mut next_snap = 0.0f32;
            while !w.ended {
                w.step();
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
                    write_snap(f, &w, &mut snapped, &mut next_snap, snap_every);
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
                next_snap = 0.0;
                write_snap(&mut f, &w, &mut snapped, &mut next_snap, snap_every);
                let res = w.evaluate();
                let s = w.summary();
                let sides: Vec<_> = s.sides.iter().map(|x| serde_json::json!({"id": x.id, "men0": x.men0, "lost": x.losses, "killed": x.killed, "broke": x.broken_t})).collect();
                let cps: Vec<_> = res.iter().map(|r| serde_json::json!({"id": r.id, "grade": r.grade, "pass": r.pass, "value": r.value, "desc": r.desc})).collect();
                use std::io::Write;
                writeln!(f, "{}", serde_json::json!({"type": "end", "t": w.t, "winner": s.winner, "sides": sides, "checkpoints": cps, "cas_cause": w.cas_cause})).unwrap();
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
                let m = w.melee_stat[si.min(3)];
                println!("    melee lethality: {:.0} engaged man-min, {:.0} melee cas -> {:.5}/engaged man/min (formed: {:.0} man-min, {:.5}/min)",
                    m[0], m[1], m[1] / m[0].max(1.0), m[2], m[3] / m[2].max(1.0));
            }
            for si in 0..w.sides.len() {
                let d = w.rout_drain[si.min(3)];
                let tot: f64 = d[..8].iter().sum();
                if tot > 0.0 {
                    let n = ["loss", "supp", "flank", "unans", "contag", "army", "fatigue", "push+shock"];
                    let parts: Vec<String> = (0..8).map(|k| format!("{} {:.0}%", n[k], 100.0 * d[k] / tot)).collect();
                    println!("  {} morale drained before routs, by cause: {} (recovered {:.0}% of drain)", w.sides[si].id, parts.join(" "), 100.0 * d[8] / tot);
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
            }
            println!("  infantry bouts ended by a step back: {}", w.bouts);
            println!("  winner: {}", s.winner.unwrap_or("-".into()));
            let res = w.evaluate();
            if !res.is_empty() {
                println!("\n  checkpoints:");
                for r in &res {
                    println!("   [{}] {} {:<28} value={:<10.3} {}", r.grade, if r.pass { "PASS" } else { "FAIL" }, r.id, r.value, r.desc);
                }
            }
        }
        "eval" => {
            let path = args.get(2).expect("scenario path");
            let runs: u64 = arg(&args, "--runs").map(|s| s.parse().unwrap()).unwrap_or(16);
            // --seed0 N: first seed is N+1 (extend an earlier N-run eval with new seeds)
            let seed0: u64 = arg(&args, "--seed0").map(|s| s.parse().unwrap()).unwrap_or(0);
            let t0 = Instant::now();
            let results: Vec<(Vec<battlesim::CheckResult>, battlesim::RunSummary)> = (0..runs)
                .into_par_iter()
                .map(|seed| {
                    let mut w = load(path, Some(seed0 + seed + 1));
                    w.run_to_end();
                    (w.evaluate(), w.summary())
                })
                .collect();
            println!("=== eval {} runs in {:.1}s", runs, t0.elapsed().as_secs_f32());
            if results.is_empty() {
                return;
            }
            let n = results.len() as f32;
            let nsides = results[0].1.sides.len();
            for s in 0..nsides {
                let mut v: Vec<f32> = results.iter().map(|r| r.1.sides[s].losses / r.1.sides[s].men0.max(1.0)).collect();
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let name = &results[0].1.sides[s].name;
                println!("  {:<28} loss% p10 {:>5.1}  p50 {:>5.1}  p90 {:>5.1}", name, v[(v.len() as f32 * 0.1) as usize] * 100.0, v[v.len() / 2] * 100.0, v[((v.len() as f32 * 0.9) as usize).min(v.len() - 1)] * 100.0);
            }
            let mut wins = std::collections::HashMap::new();
            for r in &results {
                *wins.entry(r.1.winner.clone().unwrap_or("-".into())).or_insert(0) += 1;
            }
            println!("  winners: {:?}", wins);
            let ncp = results[0].0.len();
            let mut score = 0.0;
            let mut close = 0.0;
            let mut asp: std::collections::BTreeMap<String, (f32, f32)> = Default::default();
            let grading = load(path, Some(1)).grading.clone();
            let mut wsum = 0.0;
            for c in 0..ncp {
                let passes = results.iter().filter(|r| r.0[c].pass).count() as f32;
                let mut vals: Vec<f32> = results.iter().map(|r| r.0[c].value).collect();
                vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let cp = &results[0].0[c];
                let wt = match cp.grade.as_str() {
                    "A" => 3.0,
                    "B" => 2.0,
                    _ => 1.0,
                };
                // closeness: mean over runs of 2^-err (1 = within the historical band every run)
                let cl = results.iter().map(|r| 2f32.powf(-r.0[c].err)).sum::<f32>() / n;
                let a = asp.entry(cp.aspect.clone()).or_insert((0.0f32, 0.0f32));
                a.0 += wt * cl;
                a.1 += wt;
                score += wt * passes / n;
                close += wt * cl;
                wsum += wt;
                println!("   [{}] {:>5.1}%  close {:>4.2}  {:<30} median={:<9.3} {}", cp.grade, 100.0 * passes / n, cl, cp.id, vals[vals.len() / 2], cp.desc);
            }
            if wsum > 0.0 {
                println!("  HISTORICAL CLOSENESS: {:.1}%  (mean 2^-error over checkpoints and runs)", 100.0 * close / wsum);
                // per aspect, then weighted by what this battle was fought over (scenario grading)
                let (mut num, mut den) = (0.0, 0.0);
                for (k, (sv, sw)) in &asp {
                    let g = grading.weight(k);
                    println!("    {:<10} closeness {:>5.1}%  (battle weight {:.1})", k, 100.0 * sv / sw.max(1e-6), g);
                    num += g * sv / sw.max(1e-6);
                    den += g;
                }
                if !grading.note.is_empty() {
                    println!("    weights: {}", grading.note);
                }
                println!("  BATTLE FIDELITY (aspect-weighted closeness): {:.1}%", 100.0 * num / den.max(1e-6));
                println!("  HISTORICAL FIDELITY SCORE: {:.1}%", 100.0 * score / wsum);
            }
        }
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
/// fe front enemy idx@gap, ch charge target idx, ld leader alive).
fn write_snap(f: &mut impl std::io::Write, w: &battlesim::World, snapped: &mut usize, next: &mut f32, every: f32) {
    for ev in &w.events[*snapped..] {
        writeln!(f, "{}", serde_json::json!({"type": "event", "t": ev.t, "clock": w.clock_str(ev.t), "kind": ev.kind, "side": ev.side, "cmd": ev.cmd, "el": ev.el, "text": ev.text})).unwrap();
    }
    *snapped = w.events.len();
    if w.t + 1e-3 < *next {
        return;
    }
    *next = w.t + every;
    let els: Vec<_> = w
        .els
        .iter()
        .enumerate()
        .filter(|(_, e)| e.present)
        .map(|(i, e)| {
            serde_json::json!({
                "i": i, "n": e.name, "s": w.sides[e.side as usize].id, "c": w.cmds[e.cmd].id,
                "x": e.pos.x.round(), "y": e.pos.y.round(), "f": e.facing.to_degrees().round(),
                "w": e.width.round(), "d": e.depth.round(), "m": e.men.round(),
                "M": (e.morale * 100.0).round() / 100.0, "C": (e.cohesion * 100.0).round() / 100.0, "F": (e.fatigue * 100.0).round() / 100.0,
                "st": format!("{:?}", e.state), "a": format!("{:?}", e.act), "fm": w.reg.formations[e.form].id,
                "k": e.contacts.iter().map(|&(j, a)| [j as u32, a as u32]).collect::<Vec<_>>(),
                "fe": e.front_enemy.map(|(j, d)| format!("{}@{:.0}", j, d)),
                "ch": e.charge,
                "tg": e.target,
                "kw": e.contact_w.iter().map(|&(j, a, w)| serde_json::json!([j, a, (w * 10.0).round() / 10.0])).collect::<Vec<_>>(),
                "am": (e.ammo.iter().sum::<f32>() * 10.0).round() / 10.0,
            })
        })
        .collect();
    writeln!(f, "{}", serde_json::json!({"type": "snap", "t": w.t, "clock": w.clock_str(w.t), "els": els})).unwrap();
}
