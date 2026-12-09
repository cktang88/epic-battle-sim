# Combined switches: turning the off switches on together (2026-12-09)

**Question (from the owner):** the off switches were each switched on, measured alone and left off when they
did not pass alone. Would they, switched on together, make the battles better or at least no worse?
Groups as in the README's "Switches that are off, and why": 1 (passed the gate, held by the audit rule),
2 (tested and worse), 4 (sourced fire physics), 5 (footing). Group 3 (superseded or dead) was left out.

**Answer: no for everything at once; yes for group 1 with footing, now the defaults (70fa4d7).** Together they are worse than the default engine, and worse than group 1 alone. The
losses of the group 2 switches add up rather than cancel. Footing is the one addition that does not hurt.

## Setup

- Engine: main at 25a3d54 (footing_k landed at 0 for this test; eval 15 x 4 --json at defaults byte-identical
  to main before it). Binary built from a frozen worktree.
- Unit tests: `cargo test --release -p battlesim` on that tree. One pre-existing failure on main,
  `fmath_guard`: six lines added on 2026-12-06/07 (obj_done_k 3-6, sup_mutual_k 2, sup_cycle_k 2) call the
  platform `hypot`, which is not deterministic across native and WASM builds; the fix (`.dhypot`) is
  `/tmp/claude-0/dpm/dhypot_fix.patch`, held by the landing script's 3-day guard (it edits lines under 3 days old).
  Results here are native only, so the fix does not change them.
- Screen: 15 battles x seeds 1-4 (`eval --runs 4 --seed0 0`), each variant paired with the default engine on the
  same seeds. Variants set by `BSIM_TUNE`. The all-on set was also run for invariants (`battlesim inv`,
  15 battles x seeds 1-4).
- Noise: at 4 seeds a single battle moves by 3-9 points between equivalent runs (Agincourt and Leuctra are
  bimodal: who wins flips by seed). Example: group 1 alone shows Agincourt -8.8, group 1 + footing shows -0.3,
  and footing does not touch Agincourt's ground. Read the sums, not single battles. A 4-seed sum below about -15
  is a real loss; between -15 and +15 it needs 24 seeds.

## Variants

All levels as listed; every other switch at its default.

- **allon** (47 switches):
  - Group 1: `post_stay_k` 1, `retire_round_k` 1, `recharge_k` 1, `impact_rel_k` 1, `obj_done_k` 6,
    `sup_mutual_k` 2, `sup_cycle_k` 2, `line_change_k` 1.
  - Group 2: `strike_room_k` 2, `near_level_k`, `klisis_k`, `cav_overlap_k`, `sq_rect_k`, `lat_push_k`,
    `lat_lean_k`, `router_geo_k`, `lead_size_k`, `reserve_foe_k`, `hold_station_k`, `helpless_geo_k`,
    `respite_k`, `lull_hold_k`, `safety_k`, `graze_k`, `break_news_k`, `frame_k`, `charge_screen_k`,
    `wing_pursuit_k`, `recall_rear_k`, `axis_keep_k`, `pin_behind_k`, `chief_rally_k`, `face_k`,
    `second_front_k`, `cleft_k`, `rush_k`, `last_stand_k`, `keep_dress_k`, `keep_arr_k`, `refuge_safe_k`,
    `unwilling_stick_k`, `eleph_crew_k` (all 1).
  - Group 4: `depth_phys_k`, `rev_slope_k`, `prone_k`, `eff_range_k` (all 1).
  - Group 5: `footing_k` 1.
- **g1:** group 1 only.
- **g1a:** `post_stay_k` + `retire_round_k` + `recharge_k` + `impact_rel_k` (the Hastings and Cowpens fixes).
- **g1b:** the post-break set (`obj_done_k` 6, `sup_mutual_k` 2, `sup_cycle_k` 2, `line_change_k` 1).
- **g1bad:** group 1 + the ten group 2 switches with the clearest past losses: `face_k`, `chief_rally_k`,
  `break_news_k`, `second_front_k`, `wing_pursuit_k`, `recall_rear_k`, `lat_push_k`, `cleft_k`, `frame_k`,
  `charge_screen_k`.
- **g1rest:** group 1 + the other 23 group 2 switches.
- **g1g4:** group 1 + group 4 and `graze_k`.
- **g1ft:** group 1 + `footing_k`.

## Results: battle fidelity, seeds 1-4, change against the default engine
| Battle | Default | allon | g1 | g1a | g1b | g1rest | g1bad | g1g4 | g1ft |
|---|---|---|---|---|---|---|---|---|---|
| Agincourt | 86.5 | -10.6 | -8.8 | -8.8 | +0.1 | -1.1 | -7.8 | -7.7 | -0.3 |
| Austerlitz | 77.4 | -2.6 | -1.6 | -0.3 | -3.7 | -1.7 | -2.6 | -1.6 | -3.0 |
| Cannae | 76.6 | +2.1 | -1.6 | -1.4 | -0.8 | -4.3 | -3.0 | -1.3 | -1.6 |
| Cowpens | 72.4 | +3.2 | -4.7 | -0.3 | +0.7 | +3.4 | +1.8 | +2.7 | -0.8 |
| Cynoscephalae | 81.5 | -4.2 | -2.8 | -5.4 | -2.4 | -1.1 | -3.2 | -2.5 | -2.3 |
| Gaugamela | 82.0 | +0.8 | -0.4 | -0.8 | +0.9 | +0.6 | -0.4 | +1.3 | -0.4 |
| Hastings | 73.1 | -5.5 | -6.3 | -6.5 | -10.6 | -11.0 | -4.0 | -4.7 | -4.6 |
| Hydaspes | 74.7 | +3.1 | +3.5 | +2.4 | +0.8 | +2.6 | -1.1 | +2.1 | +2.2 |
| Leuctra | 79.5 | -13.6 | +4.9 | -2.6 | +6.0 | -14.5 | -15.3 | -0.2 | +4.9 |
| Marathon | 84.8 | -4.7 | +1.6 | +1.3 | -0.3 | -3.4 | +0.9 | +2.3 | +1.8 |
| Pharsalus | 85.5 | -1.4 | +1.3 | +1.4 | +0.0 | -0.3 | -4.4 | -0.4 | +1.3 |
| Pydna | 82.6 | +0.2 | +0.2 | +0.2 | -0.5 | +1.1 | -0.6 | +1.2 | -0.9 |
| Thermopylae | 88.0 | -1.1 | +4.0 | -0.6 | -0.1 | +2.6 | -1.9 | +2.0 | +4.0 |
| Waterloo | 79.9 | -1.9 | +0.9 | +2.4 | +3.3 | +0.8 | +0.3 | +0.2 | +1.7 |
| Zama | 79.4 | -5.0 | -1.0 | -1.2 | -0.4 | -6.7 | -3.9 | +1.4 | +2.6 |
| **Sum** | | **-41.2** | **-10.8** | **-20.2** | **-7.0** | **-33.0** | **-45.2** | **-5.2** | **+4.6** |
| Mean | 80.3 | 77.5 | 79.5 | 78.9 | 79.8 | 78.1 | 77.2 | 79.9 | 80.6 |

Base = default engine on the same four seeds (mean 80.3; the 24-seed mean is 78.6, seeds 1-4 run high).

**What it shows.**
- Noise first: group 1 with and without footing differ by 15 points in the sum, and footing does not act
  at Agincourt, Leuctra or Cowpens, where most of that difference sits. So a 4-seed sum inside about ±20 is
  undecided, and only the three variants below -30 are clear losses.
- **Everything on (allon) is a clear loss: -41.2.** Leuctra -13.6, Agincourt -10.6, Hastings -5.5 and Zama
  -5.0. Cowpens, Hydaspes and Cannae gain about +2 to +3 each.
- **The losses are the group 2 switches, adding up.** The ten switches with the clearest past losses on top
  of group 1 give -45.2 (Leuctra -15.3). The other 23 give -33.0 (Leuctra -14.5, Hastings -11.0, Zama -6.7).
  Both are worse than group 1 alone (-10.8). Combining did not let one switch's fault cancel another's.
- **Group 1, group 4 and footing are undecided at 4 seeds:** g1 -10.8, g1a -20.2, g1b -7.0, g1g4 -5.2,
  g1ft +4.6. Each set in group 1 had passed alone at 24 seeds (post_stay_k +2.9, the Cowpens trio +2.7,
  the post-break set +0.4). Footing had passed alone at +6.2.
- **Invariants, all on (15 x seeds 1-4):** 3 violations in 60 runs against 0 at defaults.
  - Waterloo s3: two friendly overlaps at t=17774 (2/3rd Foot Guards with 3rd Line Bn KGL). The cause is
    `give_way`, i.e. `lat_push_k` moving a friend's cells.
  - Cynoscephalae s4: one fugitive body inside a formed one.
  - So `lat_push_k` is also a correctness problem, not only a score one.

## Group 1 + footing at 24 seeds

Six paired chunks of four seeds (seeds 1-24), each chunk run on the variant and on the default engine.

```
g1ft: 6 paired chunks (24 seeds)
  austerlitz      77.1 ->  74.6   -2.5
  cannae          76.2 ->  75.5   -0.7
  pydna           83.3 ->  82.8   -0.5
  pharsalus       81.2 ->  81.1   -0.1
  waterloo        81.1 ->  81.5   +0.4
  zama            80.4 ->  80.9   +0.5
  hydaspes        74.8 ->  75.5   +0.7
  marathon        85.2 ->  86.0   +0.8
  thermopylae     88.2 ->  89.1   +0.9
  cynoscephalae   78.4 ->  79.5   +1.1
  gaugamela       82.3 ->  83.5   +1.2
  hastings        66.8 ->  68.6   +1.8
  cowpens         67.2 ->  69.9   +2.7
  leuctra         76.2 ->  79.1   +2.9
  agincourt       81.1 ->  84.4   +3.3
  SUM +12.5   mean 78.6 -> 79.5
```

Sum +12.5 (the gate's threshold is ±16): 12 battles up, 3 down, and only Austerlitz down by more than a point
(-2.5). The battles that group 1's sets targeted all gain: Hastings +1.8, Cowpens +2.7, Leuctra +2.9. Agincourt
gains +3.3. Its invariants and realism and formation audits are running next.

## Next

- g1ft passed the whole gate: invariants 0 of 60 runs; formation FAR .052 -> .034, CLUTTERED .051 -> .043,
  MISFACED .025 -> .023; realism --cells (outlines), sum over battles with 2 se: holes -3.0 (2.1, better),
  spread +18.1 (19.2), face +2.9 (8.5), face3 +4.1 (6.0), idle_off +0.35 (0.97), xcell_f +0.025 (0.048): none
  worse beyond its noise. **Switched on as the defaults in 70fa4d7.**
- Not worth more runs: the full set and the group 2 switches. To use any of them, fix the fault each one's
  entry in the README names, then gate it alone.

Raw outputs (not in the repo): /tmp/claude-0/allon/<variant>/c0.txt, base/c0.txt, allon/inv.txt;
variant settings in /tmp/claude-0/allon/tune_<variant>.json.
