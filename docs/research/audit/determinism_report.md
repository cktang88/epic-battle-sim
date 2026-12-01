# CLI / WASM determinism

The native CLI and the WASM build (the web viewer) ran different battles from the same scenario and seed.
At Pydna, seed 1, the viewer and the CLI agreed on the opening but not on the outcome: on the code this
change started from, the CLI had the Macedonians break at 8040 s with 19.8k lost, and the viewer 9390 s
with 16.7k (5351 events against 4716). They now run the same battle bit for bit.

## Cause

Transcendental functions round differently in the last bit on the two targets. Native `f32::sin`,
`exp`, `powf` and the rest call glibc's libm, while `wasm32-unknown-unknown` std uses a pure-Rust port
of musl's libm. A probe of 200k random arguments per function, run natively and in node, gave different
results for `sin, cos, tan, asin, atan, atan2, exp, ln, log2, powf, tanh` (f32) and for f64
`sin_cos/exp/ln`. `sqrt` and `powi` (constant and variable exponents) matched.

The battle is chaotic, so one ulp is enough. A full-state hash (the `Debug` text of every element and
command) taken after every tick at Pydna, seed 1, matched through tick 899. At tick 900 one element
(el 286) had `vel` and `mv_speed` one ulp apart, while its position was still identical. Those values
come from the movement step. That step is computed from `physio::effort_speed` (`exp`/`powf`) and from
heading vectors built with `V2::from_bearing`/`bearing` (`sin`, `cos`, `atan2`). From there the
difference grows until a rout comes at a different time.

Other sources were checked and ruled out:
- **Rayon.** The parallel fire phase is an order-preserving `map().collect()`. The parallel dots
  update only writes render state.
- **`seen_cache`.** It is a mutex-guarded cache, but each key `(i, j)` is written only by the task for
  observer `i`.
- **HashMaps.** They are used for lookups only (`*_ix`, `bonus_vs`, the LOS caches) and are never
  iterated in a way that changes state.
- **FMA.** rustc never contracts `a*b+c`, and the sim has no `mul_add`.
- **Float-to-int casts.** They saturate the same way on both targets.
- **`to_degrees`/`to_radians`.** These are a multiplication by a constant.

## Fix

`crates/sim/src/fmath.rs` adds a `DetMath` trait for f32 and f64 whose methods (`dsin`, `dcos`,
`dtan`, `dasin`, `dacos`, `datan`, `datan2`, `dsin_cos`, `dexp`, `dexp2`, `dln`, `dlog2`, `dlog10`,
`dpowf`, `dtanh`, `dhypot`) call the `libm` crate (0.2, pure Rust). That crate gives the same results
on every target. Its only arch-specific paths are `sqrt` and `fma`, and both are correctly rounded.

All 65 call sites in 13 files of `crates/sim/src` were renamed mechanically (`.exp(` becomes `.dexp(`
and so on), and each of those files gained one `use crate::fmath::DetMath;` line. By function:

| `exp` | `powf` | `cos` | `sin` | `sin_cos` | `atan` | `log2` | `ln` | `atan2` | `tan` | `asin` |
|---|---|---|---|---|---|---|---|---|---|---|
| 25 | 12 | 8 | 6 | 3 | 3 | 2 | 2 | 2 | 1 | 1 |

No logic changed.

`crates/sim/tests/fmath_guard.rs` fails if a std transcendental call (`.sin(`, `f32::exp(`,
`.mul_add(`, ...) appears in `crates/sim/src` outside `fmath.rs`. The WASM build already used the same
musl-derived algorithms, so its per-tick state hashes are unchanged by this patch. The native build moved
onto the WASM results.

## Identity checks

For each case the checks were:
- **Viewer against CLI.** The real `battlesim_wasm.wasm` was driven in node the way `web/app.js`
  drives it: `sim_load` with the 80000-dot budget, `sim_advance` in irregular chunks (0.1, 7.3, 120,
  33, 60 s), `events_json` after every chunk, `render_*` calls, then `summary_json`. The output was
  compared with `battlesim run --events --snap`. The comparison covers every event (`t` to the bit,
  kind, side, cmd, el, text), the end time, the winner, each side's men0/lost/killed/broken_t, and
  every checkpoint's pass and value.
- **CLI thread count.** `RAYON_NUM_THREADS=1` against `8`: the `--events` text output and the `--snap`
  JSONL with the 60 s element snapshots must match byte for byte.
- **Full-state hash.** The native harness (with the `parallel` feature) at 1 and 8 threads, against
  the same harness compiled to WASM.

All 15 battles, seeds 1 and 2, all identical (30 out of 30 on every check):

```
marathon seed 1 | viewer-vs-cli: IDENTICAL 242 events, 28 checkpoints; greek lost 16, persian lost 5538 broke 5910s | cli threads 1 vs 8: same | hash-
marathon seed 2 | viewer-vs-cli: IDENTICAL 146 events, 28 checkpoints; greek lost 17, persian lost 7995 broke 4440s | cli threads 1 vs 8: same | hash-
leuctra seed 1 | viewer-vs-cli: IDENTICAL 246 events, 35 checkpoints; boeotian lost 1337, spartan lost 1047 | cli threads 1 vs 8: same | hash-same 819
leuctra seed 2 | viewer-vs-cli: IDENTICAL 87 events, 35 checkpoints; boeotian lost 3942 broke 4020s, spartan lost 362 | cli threads 1 vs 8: same | has
cannae seed 1 | viewer-vs-cli: IDENTICAL 1870 events, 47 checkpoints; rom lost 32606, car lost 13664 | cli threads 1 vs 8: same | hash-same fb068a01a7
cannae seed 2 | viewer-vs-cli: IDENTICAL 1578 events, 47 checkpoints; rom lost 29674, car lost 7005 | cli threads 1 vs 8: same | hash-same e3bc7639850
pydna seed 1 | viewer-vs-cli: IDENTICAL 4716 events, 32 checkpoints; mac lost 16690 broke 9390s, rom lost 1696 | cli threads 1 vs 8: same | hash-same 
pydna seed 2 | viewer-vs-cli: IDENTICAL 5304 events, 32 checkpoints; mac lost 22446 broke 7500s, rom lost 1016 | cli threads 1 vs 8: same | hash-same 
hastings seed 1 | viewer-vs-cli: IDENTICAL 184 events, 45 checkpoints; en lost 816, nm lost 237 | cli threads 1 vs 8: same | hash-same bc2287afb9f5df1
hastings seed 2 | viewer-vs-cli: IDENTICAL 369 events, 45 checkpoints; en lost 2951, nm lost 788 | cli threads 1 vs 8: same | hash-same c610a5b08daa57
agincourt seed 1 | viewer-vs-cli: IDENTICAL 717 events, 31 checkpoints; en lost 99, fr lost 9714 broke 6570s | cli threads 1 vs 8: same | hash-same 0a
agincourt seed 2 | viewer-vs-cli: IDENTICAL 627 events, 31 checkpoints; en lost 141, fr lost 9801 broke 4560s | cli threads 1 vs 8: same | hash-same e
waterloo seed 1 | viewer-vs-cli: IDENTICAL 2030 events, 49 checkpoints; fr lost 26537 broke 35370s, al lost 23647 | cli threads 1 vs 8: same | hash-sa
waterloo seed 2 | viewer-vs-cli: IDENTICAL 1901 events, 49 checkpoints; fr lost 27807, al lost 21739 | cli threads 1 vs 8: same | hash-same f764322fa0
zama seed 1 | viewer-vs-cli: IDENTICAL 449 events, 42 checkpoints; rom lost 119, car lost 7460 broke 6330s | cli threads 1 vs 8: same | hash-same 1d3f
zama seed 2 | viewer-vs-cli: IDENTICAL 613 events, 42 checkpoints; rom lost 502, car lost 4395 broke 6090s | cli threads 1 vs 8: same | hash-same 9e34
thermopylae seed 1 | viewer-vs-cli: IDENTICAL 179 events, 28 checkpoints; greek lost 697, persian lost 5207 broke 18300s | cli threads 1 vs 8: same | 
thermopylae seed 2 | viewer-vs-cli: IDENTICAL 239 events, 28 checkpoints; greek lost 1255, persian lost 6162 broke 17310s | cli threads 1 vs 8: same |
cynoscephalae seed 1 | viewer-vs-cli: IDENTICAL 3930 events, 32 checkpoints; mac lost 8975, rom lost 5781 | cli threads 1 vs 8: same | hash-same 4bba7
cynoscephalae seed 2 | viewer-vs-cli: IDENTICAL 2628 events, 32 checkpoints; mac lost 6369, rom lost 10341 | cli threads 1 vs 8: same | hash-same 2a09
gaugamela seed 1 | viewer-vs-cli: IDENTICAL 810 events, 34 checkpoints; mac lost 4309, per lost 19225 broke 18930s | cli threads 1 vs 8: same | hash-s
gaugamela seed 2 | viewer-vs-cli: IDENTICAL 637 events, 34 checkpoints; mac lost 4829, per lost 22180 broke 10830s | cli threads 1 vs 8: same | hash-s
hydaspes seed 1 | viewer-vs-cli: IDENTICAL 386 events, 26 checkpoints; mac lost 295, ind lost 21273 broke 9330s | cli threads 1 vs 8: same | hash-same
hydaspes seed 2 | viewer-vs-cli: IDENTICAL 860 events, 26 checkpoints; mac lost 1138, ind lost 22545 broke 9510s | cli threads 1 vs 8: same | hash-sam
pharsalus seed 1 | viewer-vs-cli: IDENTICAL 818 events, 42 checkpoints; cae lost 3090, pom lost 12140 broke 4200s | cli threads 1 vs 8: same | hash-sa
pharsalus seed 2 | viewer-vs-cli: IDENTICAL 837 events, 42 checkpoints; cae lost 5328, pom lost 14909 broke 6420s | cli threads 1 vs 8: same | hash-sa
cowpens seed 1 | viewer-vs-cli: IDENTICAL 238 events, 24 checkpoints; us lost 387, br lost 471 broke 4320s | cli threads 1 vs 8: same | hash-same e3fe
cowpens seed 2 | viewer-vs-cli: IDENTICAL 196 events, 24 checkpoints; us lost 257, br lost 820 broke 3720s | cli threads 1 vs 8: same | hash-same e961
austerlitz seed 1 | viewer-vs-cli: IDENTICAL 1584 events, 39 checkpoints; fr lost 11181, al lost 20548 broke 27330s | cli threads 1 vs 8: same | hash-
austerlitz seed 2 | viewer-vs-cli: IDENTICAL 1817 events, 39 checkpoints; fr lost 12757, al lost 22765 broke 26400s | cli threads 1 vs 8: same | hash-
```

After rebasing onto the latest main, the checks were run again on 6 battles (marathon, leuctra, hastings,
agincourt, zama, cowpens), seeds 1 and 2. All 12 were identical.

At Pydna, seed 1, the full-state hash also matches after every one of the 6299 ticks, native against WASM.

## Suite shift (native, `eval --runs 8`, seeds 1-8)

The libm change shifts every native trajectory, so per-battle numbers move by seed noise. For scale, the
last table compares the same old binary on seeds 9-16 against seeds 1-8.

Old binary against new binary:

| battle | fidelity before | after | delta | closeness before | after | pass before | after |
|---|---|---|---|---|---|---|---|
| agincourt | 87.7 | 87.5 | -0.2 | 90.0 | 89.8 | 82.4 | 81.2 |
| austerlitz | 83.3 | 82.3 | -1.0 | 83.2 | 82.2 | 65.8 | 61.7 |
| cannae | 80.8 | 78.8 | -2.0 | 78.3 | 77.4 | 63.3 | 61.4 |
| cowpens | 77.5 | 78.9 | +1.4 | 69.5 | 70.9 | 51.9 | 52.8 |
| cynoscephalae | 65.4 | 69.4 | +4.0 | 64.4 | 66.8 | 48.7 | 51.6 |
| gaugamela | 91.3 | 90.0 | -1.3 | 87.4 | 87.1 | 76.4 | 77.0 |
| hastings | 63.8 | 64.7 | +0.9 | 67.4 | 68.0 | 50.1 | 52.0 |
| hydaspes | 77.8 | 77.0 | -0.8 | 78.2 | 78.4 | 64.5 | 66.7 |
| leuctra | 65.9 | 63.7 | -2.2 | 66.3 | 63.9 | 54.1 | 50.2 |
| marathon | 77.2 | 76.8 | -0.4 | 84.5 | 84.2 | 76.3 | 74.6 |
| pharsalus | 94.0 | 94.2 | +0.2 | 91.7 | 92.1 | 88.1 | 88.4 |
| pydna | 88.9 | 86.8 | -2.1 | 84.4 | 81.5 | 69.6 | 63.7 |
| thermopylae | 78.4 | 80.5 | +2.1 | 76.4 | 76.3 | 62.5 | 62.7 |
| waterloo | 74.0 | 73.2 | -0.8 | 79.3 | 77.5 | 68.4 | 65.5 |
| zama | 80.0 | 80.7 | +0.7 | 68.4 | 69.7 | 56.7 | 59.4 |
| **mean** | 79.07 | 78.97 | -0.10 | 77.96 | 77.72 | 65.25 | 64.59 |

Noise reference (old binary, seeds 9-16 against 1-8):

| battle | fidelity before | after | delta | closeness before | after | pass before | after |
|---|---|---|---|---|---|---|---|
| agincourt | 87.7 | 88.1 | +0.4 | 90.0 | 90.5 | 82.4 | 82.4 |
| austerlitz | 83.3 | 80.7 | -2.6 | 83.2 | 80.6 | 65.8 | 62.5 |
| cannae | 80.8 | 79.3 | -1.5 | 78.3 | 78.7 | 63.3 | 63.0 |
| cowpens | 77.5 | 79.0 | +1.5 | 69.5 | 70.0 | 51.9 | 53.9 |
| cynoscephalae | 65.4 | 74.4 | +9.0 | 64.4 | 73.3 | 48.7 | 61.2 |
| gaugamela | 91.3 | 87.6 | -3.7 | 87.4 | 86.0 | 76.4 | 74.7 |
| hastings | 63.8 | 63.7 | -0.1 | 67.4 | 67.0 | 50.1 | 51.2 |
| hydaspes | 77.8 | 80.8 | +3.0 | 78.2 | 81.7 | 64.5 | 68.7 |
| leuctra | 65.9 | 73.3 | +7.4 | 66.3 | 73.1 | 54.1 | 61.3 |
| marathon | 77.2 | 76.3 | -0.9 | 84.5 | 83.3 | 76.3 | 77.5 |
| pharsalus | 94.0 | 94.9 | +0.9 | 91.7 | 92.8 | 88.1 | 89.7 |
| pydna | 88.9 | 89.1 | +0.2 | 84.4 | 83.0 | 69.6 | 67.9 |
| thermopylae | 78.4 | 76.4 | -2.0 | 76.4 | 73.2 | 62.5 | 60.5 |
| waterloo | 74.0 | 73.1 | -0.9 | 79.3 | 77.2 | 68.4 | 62.0 |
| zama | 80.0 | 80.9 | +0.9 | 68.4 | 71.1 | 56.7 | 61.4 |
| **mean** | 79.07 | 79.84 | +0.77 | 77.96 | 78.77 | 65.25 | 66.53 |

The mean battle fidelity moved by -0.10 points (closeness -0.24, pass rate -0.7). The largest
per-battle moves were Cynoscephalae +4.0, Leuctra -2.2 and Pydna -2.1. Re-seeding alone moves the
mean by +0.77, with per-battle swings up to +9.0. The shift is noise-level.

## Performance

Zama, seed 1, `RAYON_NUM_THREADS=1`, user CPU time, 6 interleaved runs of each binary on a loaded
machine:

| binary | runs (s) | median |
|---|---|---|
| old | 4.906 4.649 4.659 4.986 4.948 4.915 | 4.91 s |
| new | 4.739 4.894 4.677 4.727 4.830 5.025 | 4.78 s |

There is no measurable slowdown (the new binary was about 2% faster, within noise). Wall-clock runs
with the default thread count gave medians of 5.60 s and 5.69 s, also within noise.

## Web bundle

`scripts/build_web.sh` builds cleanly. The node drive above uses the same exports the viewer calls
(`input_alloc`, `sim_load`, `meta_json`, `sim_advance`, `events_json`, `render_elements`,
`render_dots`, `render_fallen`, `summary_json`), and it ran every battle to its end without error.
`web/battlesim.wasm` is gitignored, so run `scripts/build_web.sh` after pulling.

## Rules for new code

- Write `x.dsin()`, `y.datan2(x)`, `b.dpowf(e)`, `v.dexp()` and so on, never the std methods.
  `cargo test -p battlesim --test fmath_guard` enforces this.
- `sqrt`, `abs`, `floor`, `round`, `min`/`max`, `powi`, `to_degrees` and `rem_euclid` are exact or
  identical on every target, and can stay as they are.
- Do not use `mul_add`.
- Keep parallel reductions order-preserving: `map().collect()`, then fold sequentially.
- Do not iterate a `HashMap` where the order affects state.
