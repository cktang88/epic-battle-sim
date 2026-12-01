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

**Measured noise.** The per-seed sd of the summed real-battle delta was 46 for the command set (8 seeds), against
the 32 that the threshold assumes. The other candidates' values are in their sections. Because of this, a mean
within +-28 is not evidence of no effect at the 1-sigma level.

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
- **Not adopted.** The gates pass on the numbers, since the paired se is wide. But the one concentrated change is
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
