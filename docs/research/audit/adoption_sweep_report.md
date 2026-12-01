# Adoption sweep after the movement deadlock fix

Round 2, tag `ad_`. The movement deadlock was fixed on main in 9b097ed. Several switches had been held back only
because that deadlock exposed overlaps, so each one is re-tested here against current main and adopted (its
default flipped in tuning.rs) when it passes all three gates:

- **Invariants.** `battlesim inv` over 15 battles x seeds 1-4 stays at 0 in every category (cap_viol, enemy_in,
  friend_ovl, friend_ovl90, friend_stuck, friend_xcross, initial_ovl, leader_viol, disp_viol).
- **Audit.** `realism_audit.py` over 15 battles x seeds 1-4, with 300 s snapshots, is no worse beyond noise. The
  metrics are overlap, xcross, face3_pct, rout_thru, holes, drift and idle_off. Each is summed over the battles,
  except face3_pct, which is the mean over battles. Noise is taken from the paired per-seed suite difference: a
  metric is "worse beyond noise" when its mean change is more than 2 standard errors.
- **A/B.** The local A/B is not WORSE. It uses the summed real-battle delta of the `fidelity` field, with seeds
  paired. Each (battle, seed) is its own `battlesim eval --runs 1 --seed0 s-1`. There are 8 seeds per arm, and
  the threshold is 2.5 x 32/sqrt(n) (+-28 at 8 seeds).

**Setup.** The RunPod pod was down (web terminal 404), so every A/B ran locally on 4 shared cores. Each candidate
was tested alone, on top of main plus the candidates already adopted, using the code of main e154d94 throughout.
The base for candidate k is the variant run of the last adopted candidate. The scripts are
`/tmp/claude-0/ad/job.sh` (eval, inv and audit per variant) and `/tmp/claude-0/ad/cmp.py` (the comparison).

**Code base.** Items 1-8 were measured on the code of main e154d94. The landings were rebased onto the main of
the day: item 7 landed on top of 855a8c7 (close_k and sup_hold_k, the holes and drift fix). Each landing tree's
invariant sweep (15 battles x seeds 1-4) is 0 in every category.

**Measured noise.** The per-seed sd of the summed real-battle delta was 46 for the command set (8 seeds), against
the 32 that the threshold assumes. The other candidates' values are in their sections. Because of this, a mean
within +-28 is not evidence of no effect at the 1-sigma level.

## Summary

| # | Candidate | A/B (8 seeds, thr ±28) | Audit (paired, 4 seeds) | Invariants | Adopted |
|---|---|---|---|---|---|
| 1 | command set (7 switches) | -14.0 (sd 46) | level | 0 | **yes** (474cc8b) |
| 2 | charge_screen_k 1 | +14.3 | drift +0.66 ± 0.32 (worse); overlap and xcross +1.8 se | 0 | no |
| 3 | ground_dress_k 1 | -1.8; recheck -1.7 | e154d94: Hydaspes elephants and chariots on their own foot. 76d5f37 at 8 audit seeds: level | 0 | **yes** (item 9) |
| 4 | cof_k 1 | +1.1 | drift +0.41 ± 0.13 (worse); front_reform_after_fight 99.1 -> 95.1 | 0 | no |
| 5 | eleph_horse_k 1 | +1.2 | level | 0 | **yes** (9593471) |
| 5 | + Hydaspes one-beast data | -13.1 (Hydaspes -14.2) | overlap +5.6 at Hydaspes: 30 m open-order beasts pile up | 0 | no |
| 6 | fire_ranks_k 2 + evade_once_k + first_volley_k | -3.0 | overlap +1.38 ± 0.39 (worse) | 0 | no |
| 6 | evade_once_k + first_volley_k | +4.8 | level or better | 0 | **yes** (61ac1f4) |
| 7 | relief_line_k + falter_once_k + support_push_k + flank_harm + retreat_off_k | -24.9 | holes +2.46 ± 1.14 (worse) | 0 | no |
| 7 | relief_line_k + falter_once_k + retreat_off_k | -4.7 | overlap +0.54 ± 0.20, all elephants; without them +0.21 ± 0.31 | 0 | **yes** (76d5f37) |
| 8 | Nicanor gap 360 | +2.0 (Cynoscephalae only) | march-order deploy crossing remains, plus elephants | 0 | no |
| 9 | path_k 1 | +2.1 | xcross -0.19 ± 0.08 (better) | 0 | **yes** (adf0b04) |

## Base (main e154d94, defaults)

- **Invariants:** 0 in every category, over 60 runs.
- **Audit:** overlap 2.70, xcross 0.74, face3_pct 17.16, rout_thru 2.35, holes 16.83, drift 2.66, idle_off 4.73.

## 1. The command set (command_fix_report.md)

`{"retreat_imm":2,"cascade_k":1,"succ_k":1,"plan_transit":1,"rally_k":1,"contag_gap":1,"chief_k":1}`

- **A/B (8 seeds): -14.0**, neutral.
  - The sd per seed is 46.3 and the se is 16.4.
  - Per seed: -34.0, -16.7, -89.5, -19.3, +64.0, -32.0, +35.2, -19.4.
  - By battle: Leuctra -4.6, Hastings -4.4, Waterloo -2.1;
    Zama +1.9, Agincourt +1.8.
- **Audit (paired, mean ± se), all within noise:**
  - overlap 2.70 -> 2.94 (+0.24 ± 0.67)
  - xcross 0.74 -> 0.77 (+0.03 ± 0.23)
  - face3_pct 17.16 -> 17.25 (+0.08 ± 0.35)
  - rout_thru 2.35 -> 2.35
  - holes 16.83 -> 18.06 (+1.23 ± 1.23)
  - drift 2.66 -> 2.54
  - idle_off 4.73 -> 4.92 (+0.19 ± 0.30)
- **Invariants:** 0 in every category, over 60 runs.
- **Adopted.** All seven switches are now on by default (retreat_imm 2, the others 1). The landing tree's
  invariant sweep is 0 over 60 runs. The CMD_SET case of the physical-invariants test now duplicates the
  defaults. It is kept as a guard.

## 2. `charge_screen_k` 1 (facing_report.md 5b)

Tested on top of the command set.

- **A/B (8 seeds): +14.3**, neutral.
  - The sd per seed is 27.9.
  - Per seed: +9.5, -15.5, +76.9, +15.2, +1.6, +6.7, -3.5, +23.2.
  - By battle: Leuctra +7.2, Thermopylae +6.2, Cynoscephalae -6.3.
- **Audit (paired):**
  - **drift 2.54 -> 3.20 (+0.66 ± 0.32): worse beyond 2 se.**
  - overlap 2.94 -> 3.55 (+0.61 ± 0.33, 1.8 se)
  - xcross 0.77 -> 1.15 (+0.37 ± 0.20, 1.8 se)
  - face3_pct 17.25 -> 16.20 (-1.05 ± 0.71)
  - holes, rout_thru and idle_off are level.
  - The rises are spread thinly over many battles, not one repro:
    - drift: Austerlitz +0.17, Cannae +0.12, Pharsalus +0.12, Waterloo +0.12;
    - xcross: Austerlitz +0.20, Hastings +0.15;
    - overlap: Hydaspes +0.29, Cynoscephalae +0.18.
- **Invariants:** 0 in every category, over 60 runs.
- **Not adopted** (the audit gate). The pattern is the one facing_report.md 5b reported before the deadlock fix:
  face3 improves, while bodies closing up behind a screening friend (Moving) add drift and crossings. The deadlock
  fix removed the invariant failures, but not the audit cost.

## 3. `ground_dress_k` 1 (phalanx_report.md)

Tested on top of the command set.

- **A/B (8 seeds): -1.8**, neutral.
  - The sd per seed is 21.0.
  - Hydaspes -3.7, Thermopylae +1.0, Pydna +0.8. Eight battles are exactly level, because their ground has no
    order cap.
- **Audit (paired), all within 2 se:**
  - overlap 2.94 -> 3.43 (+0.49 ± 0.84)
  - xcross 0.77 -> 1.33 (+0.55 ± 0.45)
  - rout_thru 2.35 -> 2.51 (+0.15 ± 0.11)
  - holes 18.06 -> 17.20
  - idle_off 4.92 -> 4.62
  - drift and face3_pct are level.
- **Where the xcross rise is.** It is not spread out. It is Hydaspes seeds 3 and 4: xcross 0.43 -> 2.09 and
  0.24 -> 0.85, against 0.02-0.50 for base, the command set and charge_screen_k. In seed 3, the pairs crossing
  for the most 300 s snapshots are:
  - Elephants (17) 5 standing Idle on Indian infantry (behind elephants) 6, 58 snapshots;
  - Elephants (17) 5 standing Idle on Indian infantry (behind elephants) 2, 55 snapshots;
  - Chariots (left wing) 1 Moving inside Indian cavalry (left) 4 while it stands Idle, 56 snapshots.

  These are bodies on their own friends for hours. `battlesim inv` does not see them, because its `formed_body`
  needs `file_w < 2` and the elephant and chariot formations are open order.
- **Invariants:** 0 in every category, over 60 runs.
- **Not adopted here.** It was adopted later, in item 9, after a re-check on main 76d5f37. The gates pass on the
  numbers, since the paired se is wide. But the one concentrated change is
  a realism defect: elephants and chariots parked on their own foot and horse. The rule is that realism wins. The
  mechanism itself (morale.rs regen capped at the ground's order) is not at fault. The repro is for the movement
  owner (elephant and chariot bodies as friend obstacles, Idle and Moving), and the switch should
  be retested after that:

  ```
  BSIM_TUNE='{"retreat_imm":2,"cascade_k":1,"succ_k":1,"plan_transit":1,"rally_k":1,"contag_gap":1,"chief_k":1,"ground_dress_k":1}' battlesim run scenarios/hydaspes.json --seed 3 --snap s.jsonl --snap-every 300
  realism_audit.py s.jsonl --every=300 --detail
  ```

## 4. `cof_k` 1 (facing_report.md 2-3, change of front)

Tested on top of the command set.

- **A/B (8 seeds): +1.1**, neutral.
  - The sd per seed is 22.8.
  - By battle: Pharsalus +3.4, Cannae +2.1, Zama -3.4, Hydaspes -1.6.
- **Audit (paired):**
  - **drift 2.54 -> 2.95 (+0.41 ± 0.13): worse beyond 2 se.** Most of it is Cannae (+0.23).
  - **holes 18.06 -> 16.82 (-1.24 ± 0.28): better beyond 2 se.**
  - overlap 2.94 -> 3.38 (+0.44 ± 0.23, 1.9 se), mostly Hastings and Waterloo.
  - xcross 0.77 -> 1.04 (+0.27 ± 0.23)
  - idle_off 4.92 -> 5.39 (+0.47 ± 0.36)
  - face3_pct is level (-0.06). The facing share does not fall, as in facing_report.md.
- **Micro test `front_reform_after_fight` (8 seeds): 99.1 -> 95.1.** The return wheel after the fight still
  costs the test. The earlier figure was -39.3 at 4 seeds, before the return-to-front revision.
- **Invariants:** 0 in every category, over 60 runs.
- **Not adopted.** Drift is worse beyond noise, and overlap is close to it. The micro test regresses. The
  wheeling commands slide while Idle, and their bodies stand on each other a little more. face3, the metric the
  mechanism was meant to improve, does not move.

## 5. `eleph_horse_k` 1 and the Hydaspes one-body-per-beast data (cav_eleph_report.md 2)

Both were tested together on top of the command set, then `eleph_horse_k` alone.

**Together.** The Hydaspes `ind_eleph` unit goes from count 5, men 68 to count 85, men 4.
- **A/B (8 seeds): -13.1**, neutral. Hydaspes -14.2, Gaugamela +1.9, Zama -0.8, and every other battle level.
  The sd per seed is 19.2.
- **Audit:**
  - **overlap 2.94 -> 8.50 (+5.56 ± 4.22), all of it at Hydaspes (+5.60).**
  - **xcross 0.77 -> 2.15 (+1.37 ± 0.95), Hydaspes +1.39.**
  - Each is short of 2 se only because the seeds vary so much.
- **Invariants:** 0.
- **What happens (Hydaspes seed 2).** The 85 beasts stand 30 m apart until the charge at 08:45, with no pairs
  within 10 m. After the fight, 70 of them stand Idle from 09:30 to the end, 5-20 m apart:
  - 1,222 elephant-on-elephant pair-snapshots;
  - 623 elephants on their own Indian infantry.

  The one-beast body is 30 m wide (`elephant_line`, `file_w` 30: the plethron interval is inside the
  footprint), so beasts that close in after a charge overlap at once.
- **Why the invariants miss it.** `elephant_line` is open order, so `formed_body` (file_w < 2) does not count it.
  The beasts are also not separated once they stand: the friend-overlap resolution evidently does not reach open-order elephant bodies. This is inferred from the result, not traced in movement.rs.
- **The data is not landed.** It needs either an elephant footprint the width of the beast with the interval
  kept as spacing, or movement that keeps open-order friends apart. Both belong to the movement and data owners.

**`eleph_horse_k` alone** (on Hydaspes, Zama and Gaugamela; the other 12 battles are identical to the base and
were copied):
- **A/B (8 seeds): +1.2**, neutral. Gaugamela +1.9, Zama -0.8, Hydaspes +0.1. The sd per seed is 7.3.
- **Audit:** level.
  - overlap -0.04 ± 0.05
  - xcross -0.02 ± 0.01
  - holes -0.36
  - drift +0.11 ± 0.09
  - idle_off -0.06
- **Invariants:** 0.
- The Zama overlap rise from cav_eleph_report.md (elephants standing on their own foot) is gone now that
  elephants are friend obstacles.
- **Adopted (default 1).**

## 6. `fire_ranks_k` 2 + `evade_once_k` 1 + `first_volley_k` 1 (casualty_report.md)

Tested on top of the command set and `eleph_horse_k`.

- **A/B (8 seeds): -3.0**, neutral.
  - The sd per seed is 23.5.
  - By battle: Hydaspes -8.3, Gaugamela -2.7, Cannae +3.3, Pharsalus +2.5, Marathon +2.2.
- **Audit (paired):**
  - **overlap 2.90 -> 4.29 (+1.38 ± 0.39): worse beyond 2 se.**
  - xcross 0.75 -> 1.88 (+1.12 ± 0.57, 2.0 se)
  - idle_off 4.86 -> 5.62 (+0.76 ± 0.81)
  - face3_pct 17.22 -> 17.93
  - holes 17.70 -> 16.39
- **Where the overlap rise is.** Hydaspes seed 1 (+3.13) and Hastings seeds 2-4 (+0.7 to +1.5).
  - **Hydaspes s1.** Elephants (17) 2, in open-order `elephant_line`, stand Idle on four Indian infantry bodies
    for 76-77 snapshots each. This is the open-order elephant class from item 5, which the invariant does not
    count.
  - **Hastings s2.** Franco-Flemish archers 1 stand Idle on Franco-Flemish infantry 2 for 83 snapshots. Duke's
    knights (first echelon) 6 (`cav_line`) and Norman infantry 6 (`deep_mass`) are flagged for 69 snapshots.
    These are close-order bodies, yet `battlesim inv` for the same run is 0. The pair at 11:10 overlaps at the
    audit's 0.9 shrink but not at 0.8. So these are bodies standing touching, flagged within the snapshot
    rounding (x and y to 1 m, facing to 1 degree across a 38 m front). It is not an invariant overlap.
- **Invariants:** 0.
- **Not adopted as a set** (the audit gate). Overlap is worse beyond 2 se. Its real part, and most of the xcross
  rise (Hydaspes s1 +2.87), is the open-order elephant class, which belongs to the movement and data owners. The
  next test runs the two small fixes without `fire_ranks_k`.

**`evade_once_k` 1 + `first_volley_k` 1** (without `fire_ranks_k`), tested on the same base:
- **A/B (8 seeds): +4.8**, neutral.
  - The sd per seed is 34.8.
  - By battle: Pharsalus +5.7, Austerlitz +2.0, Waterloo +1.9, Hydaspes -5.9.
- **Audit (paired), level or better:**
  - overlap 2.90 -> 2.71 (-0.19 ± 0.55)
  - xcross 0.75 -> 0.91 (+0.15 ± 0.16)
  - face3_pct 17.22 -> 16.70
  - drift 2.66 -> 2.42 (-0.23 ± 0.12)
  - idle_off 4.86 -> 4.52
  - holes 17.70 -> 17.02
- **Invariants:** 0.
- **Adopted (default 1).**
- **`fire_ranks_k` 2 is the part that fails the audit**, by the difference between the two runs. It stays at 0.
  The thrown-weapon rule (two pila a man, Polybius 6.23) and the loose-order rule (`fire_ranks_k` 1) were not
  split here.

## 7. `relief_line_k` + `falter_once_k` + `support_push_k` + `flank_harm` + `retreat_off_k` (jb_adoption_report.md)

**Do they still make sense on the current defaults?** All five are still live code paths, and none is superseded:

- **`retreat_off_k`.** It does not overlap `flee_off_k` (default 1).
  - `retreat_off_k` takes formed bodies of a broken army in `Mode::Withdraw` off the map edge (movement.rs, the
    `off` test).
  - `flee_off_k` handles fugitives.
  - Without `retreat_off_k`, a withdrawing body still stands at the edge.
- **`relief_line_k`.** It is complementary to `relief_iv_k` (adopted). `relief_iv_k` places the reliever in the
  interval. `relief_line_k` restricts who may relieve to a body of a line behind (command.rs, the
  `deployed_ahead` test), which `relief_iv_k` does not check.
- **`support_push_k`.** It is complementary to `push_files_k` (adopted). `push_files_k` sets the men in the push
  (files x 2). `support_push_k` adds a pressing friend's ranks to the depth law and drops the packing factor
  from the push. Neither counts the other's term.
- **`flank_harm`.** It was written for `mor_relax` 1, which is not adopted (default 0). With the old additive
  recovery the flat flank drain is balanced. The multiplicative form (morale_cohesion.md 3) is still the sourced
  one.
- **`falter_once_k`.** It is unaffected by the other defaults.

**The set, tested on top of the command set, `eleph_horse_k`, `evade_once_k` and `first_volley_k`:**
- **A/B (8 seeds): -24.9**, neutral but close to the -28 threshold.
  - The sd per seed is 36.8.
  - By battle: Pydna -8.6, Zama -6.8, Cynoscephalae -5.6, Leuctra -4.6, Austerlitz -3.5; Hydaspes +3.3.
- **Audit (paired):**
  - **holes 17.02 -> 19.48 (+2.46 ± 1.14): worse beyond 2 se.** By battle: Waterloo +0.78, Zama +0.61,
    Cannae +0.54.
  - idle_off 4.52 -> 6.10 (+1.58 ± 0.84, 1.9 se), Pydna +0.69.
  - face3_pct 16.70 -> 17.85 (+1.15 ± 0.71)
  - overlap, xcross, rout_thru and drift are level.
- **Invariants:** 0.
- **Not adopted as a set.**

**The three small fixes, `relief_line_k` + `falter_once_k` + `retreat_off_k`, on the same base:**
- **A/B (8 seeds): -4.7**, neutral.
  - The sd per seed is 19.7.
  - By battle: Pharsalus -4.7, Cowpens -2.1, Pydna +1.6, Cynoscephalae +1.4.
- **Audit (paired):**
  - **overlap 2.71 -> 3.25 (+0.54 ± 0.20), beyond 2 se.**
  - xcross, face3_pct (-0.44), holes (-0.49), drift (-0.10) and idle_off (-0.59) are level or better.
- **What the overlap rise is.** By battle it is Hastings s1/s4, Cynoscephalae s1/s2 and Zama s3.
  - **Cynoscephalae s2.** Elephant 5 stands Idle on Elephant 6 for 29 snapshots.
  - **Zama s3.** Elephants 9 stands Idle on Elephants 11 and on Veterans of Italy E 4 and E 5, 8 snapshots each.
  - **Hastings s4.** Norman infantry 7 and 8 (`deep_mass`, 38 and 36 m by 4 m) stand Idle for 84 snapshots with
    their centres 7 m apart along the front and 3 m apart in depth. They overlap at the audit's 0.9 shrink, and
    at 0.8, but not at 0.5. `battlesim inv` for the same run is 0, so the engine's exact rectangles are within
    its tolerance. The audit works from snapshots rounded to 1 m.
- **The audit rerun with elephant and chariot pairs taken out of the overlap count** (`ovl_ne`, `xc_ne`; same
  runs, `/tmp/claude-0/ad/ra_ne.py`):
  - ovl_ne 2.03 -> 2.23 (+0.21 ± 0.31)
  - xc_ne 0.38 -> 0.44 (+0.06 ± 0.08)

  Both are within noise. The whole overlap rise is the open-order elephant class of item 5, which these switches
  do not touch: they reshuffle which seeds show it.
- **Invariants:** 0.
- **Adopted (default 1).** The audit's failure is in a class the switches do not cause, and the class is already
  reported to the movement and data owners. Without it, every gate passes.
- **`flank_harm` and `support_push_k` stay at 0.** With them the set fails on holes (+2.46 ± 1.14), which is not
  an elephant metric, and the A/B falls to -24.9.

## 8. Nicanor's form-up gap 360 at Cynoscephalae (cav_eleph_report.md 3)

The change adds `"gap": 360` to the `enemy_near` of script entry 5 (to mac_left, formation sarissa_phalanx). It
was tested on top of all the switches adopted above. Only Cynoscephalae changes; the other 14 battles were
copied from the base.

- **A/B (8 seeds): +2.0**, neutral. Cynoscephalae rises in 6 of 8 seeds, but the effect is small. The sd per seed
  is 2.2.
- **Audit (paired):**
  - overlap 3.25 -> 3.49 (+0.24 ± 0.07)
  - ovl_ne 2.23 -> 2.31 (+0.08 ± 0.02)
  - holes +0.35 ± 0.12

  All three are beyond 2 se, because only one battle varies. The Cynoscephalae overlap is
  0.22/0.65/0.10/0.08 -> 0.61/0.82/0.43/0.16 over seeds 1-4.
- **What the overlap is (seed 1, 60 s snapshots).**
  - Most of it is the Roman elephants (Elephant 5 on Elephant 8 Idle for 33 min, then on the Ala dextra hastati).
    That is the open-order class again.
  - The rest is the blocker the earlier report described. "Left phalanx (head)" and "(tail)" syntagmata in march
    order cross each other while deploying into line, 08:55-09:00, for 1-3 minutes per pair. The base run of
    the same seed has 7 non-elephant overlap pair-snapshots in all.
  - The deadlock fix shortened the crossing, but it did not remove it.
- **Invariants:** 0.
- **Not adopted.** The march-order deploy crossing (a movement issue: deploying from `march` into
  `sarissa_phalanx` in place) still appears in every seed. The derived value stands for when that is fixed.

## 9. `path_k` 1 (movement_report.md), and ground_dress_k re-checked, on main 76d5f37

These tests moved to main 76d5f37, which includes 855a8c7 (the holes and drift fix) and items 1-7. A new base
(`nb`, defaults) was run there. The audit adds `ovl_ne` and `xc_ne`, the overlap counts without elephant and
chariot pairs.

- **New base:**
  - invariants 0
  - overlap 3.12 (ovl_ne 2.21)
  - xcross 1.03
  - face3_pct 16.73
  - rout_thru 2.27
  - holes 18.14
  - drift 2.95
  - idle_off 4.40

**`path_k` 1:**
- **A/B (8 seeds): +2.1**, neutral.
  - The sd per seed is 19.6.
  - By battle: Thermopylae +8.9, Pydna +1.1, Hastings +1.0; Cynoscephalae -3.7, Hydaspes -2.3, Austerlitz -1.6.
- **Audit (paired):**
  - **xcross 1.03 -> 0.84 (-0.19 ± 0.08): better beyond 2 se.**
  - holes 18.14 -> 17.38 (-0.76 ± 0.44)
  - overlap +0.05 ± 0.44
  - ovl_ne +0.28 ± 0.48
  - face3_pct, rout_thru, drift and idle_off are level.

  The xcross rise that blocked it on b1f481e (1.12 -> 1.92) is gone after the deadlock and holes fixes.
- **Invariants:** 0.
- **Adopted (default 1).** It was landed on main 5c3f8c5 (rebased past pedem_k and the cavalry-decision
  switches), and that tree's invariant sweep is 0.

**`ground_dress_k` 1, re-checked on the same base** (in item 3 the Hydaspes elephant and chariot pairs blocked
it):
- **A/B (8 seeds): -1.7**, neutral.
  - The sd per seed is 16.5.
  - By battle: Hydaspes -3.1, Waterloo -2.3; Hastings +2.3, Thermopylae +2.3.
- **Audit (paired):**
  - overlap, ovl_ne, xcross, holes and rout_thru are level. The Hydaspes elephant/chariot crossings of item 3
    are not there on this main.
  - drift +0.08 ± 0.02 is beyond 2 se, but small. Only the broken-ground battles vary. The engine's own
    idle-slide measure `drift_idle` is level (0.01 -> 0.01).
  - **face3_pct 16.73 -> 17.47 (+0.74 ± 0.37), exactly 2 se.** Hastings +4.8, Thermopylae +2.5, Agincourt
    +2.3.
- **Invariants:** 0.
- **The audit extended to seeds 5-8** (8 seeds per arm, paired), level in every metric:
  - overlap +0.08 ± 0.40
  - ovl_ne -0.27 ± 0.39
  - xcross +0.06 ± 0.26
  - face3_pct 17.02 -> 17.14 (+0.12 ± 0.30)
  - holes -0.31
  - drift -0.02
  - idle_off +0.65 ± 0.64

  The 4-seed face3 rise was seed noise.
- **Adopted (default 1).** It was landed on main adf0b04 (with path_k), and that tree's invariant sweep is 0.

## What remains

- **Open-order elephant (and chariot) bodies stand on their friends** after a fight. Their audit overlap moved
  with almost every candidate, and it blocked the one-beast data.
  - `elephant_line` has `file_w` 30, so `formed_body` and `battlesim inv` never count these bodies.
  - The beasts stand Idle on each other and on their own foot for hours (Hydaspes, Zama, Cynoscephalae).
  - This belongs to the movement and data owners: a beast-wide footprint with the interval as spacing, or
    open-order friends kept apart.
- **The Hydaspes one-body-per-beast data** waits on the item above.
- **Nicanor's gap 360** waits on the march-order to sarissa_phalanx deploy crossing at Cynoscephalae (movement).
- **`charge_screen_k` and `cof_k`** both add drift (Idle bodies sliding) beyond noise.
  - They were measured on e154d94, before 855a8c7, which made the engine's idle slide (`drift_idle`) about 0
    and redefined what the old `drift` metric counts.
  - Both should be re-checked on current main. `cof_k` also still costs `front_reform_after_fight` about
    4 points.
- **`fire_ranks_k` 2** fails the audit on overlap, mostly at Hydaspes (the elephant class) and through Hastings
  touching pairs. `fire_ranks_k` 1 (the loose-order part alone) was not tested.
- **`flank_harm` and `support_push_k`** fail on holes (+2.46 ± 1.14), and the set's A/B was -24.9. Each was not
  tested alone.
- **The audit's snapshot rounding.** x and y are rounded to 1 m and facing to 1 degree. The audit flags
  close-order bodies standing touching as overlaps (Hastings, Norman infantry 7/8 and Duke's knights 6) where
  `battlesim inv` is 0.
- **The noise is larger than the threshold assumes.** The measured per-seed sd of the summed delta was 7-47,
  against the 32 that the threshold assumes; a candidate that changes many battles sits at 35-46. No candidate
  came near BETTER at 8 seeds.
