# Engine and scenario effects on the lowest-scoring battles

Leuctra's improvement came from orders. The engine fixed specific movement failures and
removed credit for casualties on unrelated escape routes. It has yet to produce reliable
historical collapses. Keep the overall score separate from tests of those behaviors.

## Matched results

All scores use historical-v3.7. The baseline is `5da6d43`. The comparison build is
`23fc62f` with Zama's original scenario retained after testing both versions. The subsequent
near-camp guard and opt-in flank wheel do not apply to these three scenarios. No checkpoint,
weight, mortality coefficient, surrender rate or outcome limit changed. Seeds 1–40 were
used during development. Seeds 41–80 were evaluated after choosing the changes.
The public four are a subset of the first 40.

| Battle and seeds | Baseline | Engine only | Orders only | Both | Baseline → adopted, uncapped |
|---|---:|---:|---:|---:|---:|
| Leuctra 1–4 | 4.62 | 4.14 | 7.41 | 3.65 | 62.57 → 68.54 |
| Leuctra 1–40 | 6.64 | 6.09 | 15.61 | 9.10 | 64.06 → 68.16 |
| Leuctra 41–80 | 6.90 | 5.64 | 14.28 | 7.67 | 64.63 → 65.71 |
| Leuctra 1–80 | 6.77 | 5.87 | 14.94 | 8.38 | 64.34 → 66.94 |
| Cowpens 1–4 | 7.47 | 27.83 | — | — | 62.39 → 69.61 |
| Cowpens 1–40 | 17.78 | 15.77 | — | — | 68.20 → 66.86 |
| Cowpens 41–80 | 13.12 | 14.08 | — | — | 66.19 → 67.13 |
| Cowpens 1–80 | 15.45 | 14.93 | — | — | 67.20 → 66.99 |
| Zama 1–4 | 18.05 | 19.11 | — | — | 68.99 → 73.31 |

In Leuctra the engine effect was −0.90 with the original orders and −6.56 with the
revised orders. Orders added 8.17 on the earlier engine and 2.52 on the revised one.
This interaction prevents a unique percentage split. The combined mean rose by 1.61,
but only 35 of 80 paired runs improved and the median change was −0.74. Cowpens split
40 better and 40 worse. Neither result supports a broad gain in outcome fidelity.

## What actually happened

- **Leuctra.** The Theban column follows the king's troops as they advance. The horse clears
  after both opposing squadrons break. The precise trigger is a reconstruction of the
  sequence in Xenophon, *Hellenica* 6.4.10–13 and Plutarch, *Pelopidas* 23.1.
  Timely column contact rose from 60 to 73 of 80, with 58 on the new engine alone.
  Timely Spartiate collapse stayed at 4 of 80. The wing death band passed once before
  and never after. Do not count this targeting gain as emergent behavior.
- **Cowpens.** Orders are unchanged. The 71st met Howard in 74 of 80, up from 54.
  The timing check improved from 25 to 43 and the right-flank disposition from 11 to 38.
  Howard's countercharge disposition fell from 18 to 6. British prisoners averaged
  82.2 → 79.4, including 56.3 → 66.1 collective surrenders. US prisoners rose from
  40.4 to 58.6. No run met the British prisoner band of 45–60%. The trial changing
  the British route and target was dropped. A separate wing-only trial made contact
  consistently but too early.
- **Zama.** The four-seed improvement is provisional. Explicit personal command of the
  veterans, motivated by Polybius 15.11 and 15.13, raised final fidelity to 20.42 but
  dropped uncapped fidelity to 64.37. It missed the Carthaginian collapse window in
  all four, versus three hits on the new engine with original inputs. The optional
  `chief_division` relationship remains available for study. No battle uses it by default.

## Mechanism checks

- On the original Leuctra deployment through 13:45, zero-length guard pushes on seeds
  1 and 4 fell from 256/777 and 394/821 to 0/918 and 0/818 in the separating-step trial.
  At seed 1, two formations reversing 33 times while responding to an already engaged
  column reached their destination without reversing in the pinned-threat trial.
- A two-second gap in an existing exchange formerly permitted a new charge roll.
  The two traced Leuctra runs went from six immediate infantry breaks to zero. Two
  four-second repeats remain. Track each pair until actual separation, including
  simultaneous opponents. Verify that a fresh approach remains possible.
- Leuctra seed 4 in the intermediate orders trial had 3,185 off-map pursuit losses.
  The horse followed a body of 487. Another 2,698 from other exits shared the losses.
  The local stream now checks edge, distance, head start, relative speed and the
  remaining numbers at each intercept. This can lower scores where remote casualties
  previously filled a historical deficit. It does not resolve missing losses on the field.
- A nearest enemy could never obstruct the heading calculated after steering away from
  it. Test the direct route and both obliques against its footprint, including safe
  camp entry. A line made of several narrow bodies can still leave the individual
  checks open even when the bodies collectively seal the way.
- Across seeds 1–40, internal formation overlap in Leuctra was 2.08% → 2.07% and in
  Cowpens 0.08% → 0.10%. Sampled hostile overlap rose in both. At Cowpens,
  unjustified idle body-minutes fell from 118 to 53 while reversals per body-hour
  rose from 8.70 to 11.15. Every-tick hard violations were zero.

## Transfer checks and queue

One matched seed per unchanged control is a warning screen. It cannot establish a
battle mean or isolate the contribution of any one change.

| Battle | Earlier | Revised |
|---|---:|---:|
| Agincourt | 20.13 | 18.44 |
| Thermopylae | 32.37 | 36.16 |
| Hastings | 31.08 | 12.39 |
| Cynoscephalae | 55.20 | 27.71 |
| Pharsalus | 45.75 | 12.90 |
| Cannae | 29.08 | 19.10 |

The 61 small controls averaged 94.95 → 94.42. Investigate `line_vs_column` and
`rear_dissolves` first. Both missed rout checks. Trace where the collapse ought to
begin before changing any damage or surrender rates. Then separate on-field and
off-field casualty changes in the five declining controls. At Cowpens, trace
Howard's response to the earlier flank threat through the counterattack.

## Reproduction

Build the CLI with `cargo build --offline --profile fastrel -p battlesim-cli`.
For each engine and scenario pair, retain the terrain directory beside the scenario.
Run with `--seed0 0` and again with `--seed0 40` to obtain disjoint blocks.

```sh
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=1 target/fastrel/battlesim eval scenarios/leuctra.json --runs 40 --seed0 0 --json > both.json
python3 -B scripts/analysis/battle_attribution.py baseline.json engine.json orders.json both.json
python3 -B scripts/analysis/battle_changes.py baseline.json both.json
```

Pass the same battle set to every argument. Build and input identities are supplied
by the caller. The reports verify matching score versions, checkpoints, weights,
sides and seeds.
