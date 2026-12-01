# Scoring report: physical aspect (build B)

## What
`physical` aspect (default battle weight 2), computed in Rust from the run (the in-engine version of
`scripts/analysis/realism_audit.py`; sampled once a minute with the spatial grid the tick already built, the
teleport check every tick). One result per measure, attributed to the bodies (and so commands) involved.

Hard invariants: no real field allows any, so tolerance 0 and closeness 1/(1 + violations):
- `overlap`: formed friendly bodies whose boxes (shrunk to 0.9) intersect, pair-minutes;
- `xcross`: of those, pairs whose facings differ by more than 30 degrees;
- `enemy_in`: formed enemy bodies interpenetrating while neither is in melee;
- `rout_thru`: fugitives inside a formed enemy body (boxes shrunk to 0.7);
- `teleport`: a step in one tick longer than 7 m/s (foot) or 12 m/s (mounted) allows, +1 m.

Soft measures, z = share / tolerance, closeness exp(-z^2/2):
- `facing`: formed bodies facing more than 60 degrees from the nearest free enemy within 400 m; tolerance 10% of
  body-minutes (a 90-degree wheel of a 200 m line at ~75 m/min takes ~4 min, about once an hour near the enemy,
  plus bodies facing another enemy than the nearest);
- `melee_gap`: bodies in melee with no enemy within 25 m; tolerance 5% of melee body-minutes (the half minute after
  an opponent breaks or steps back for a lull, out of a ~10 min fight).

The tolerances are set from the field, not from the sim. Cross-check against realism_audit.py on Marathon seed 1:
face2 52.5% (audit) vs 52.3% (Rust); overlap and rout_thru within the difference in "formed" definitions.

## Numbers (pod, seeds 1-4, 15 real battles)
Suite mean fidelity 76.0 before (with contact), 73.3 after; physical aspect mean closeness 53.0. Hard
violations per run: Pydna 1,839 (Macedonian cavalry bodies deployed on each other), Waterloo 1,134, Hastings 590,
Austerlitz 343, Zama 192, Gaugamela 170, Cynoscephalae 135, Pharsalus 112, Cannae 108, Hydaspes 58,
Marathon 39, Thermopylae 32, Cowpens 26, Leuctra 19, Agincourt 10.

| battle | before | after |
|---|---|---|
| agincourt | 83.4 | 83.5 |
| austerlitz | 82.1 | 76.0 |
| cannae | 77.0 | 72.2 |
| cowpens | 80.6 | 79.1 |
| cynoscephalae | 72.5 | 69.8 |
| gaugamela | 81.0 | 76.3 |
| hastings | 64.3 | 62.2 |
| hydaspes | 66.6 | 65.6 |
| leuctra | 68.5 | 68.8 |
| marathon | 78.8 | 77.0 |
| pharsalus | 78.9 | 74.8 |
| pydna | 91.7 | 86.6 |
| thermopylae | 72.4 | 71.1 |
| waterloo | 70.1 | 66.4 |
| zama | 72.4 | 69.7 |

Eval CPU time: within 1% of before (Zama 4 runs 17.9 s vs 18.0 s).
