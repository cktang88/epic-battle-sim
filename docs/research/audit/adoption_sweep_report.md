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
