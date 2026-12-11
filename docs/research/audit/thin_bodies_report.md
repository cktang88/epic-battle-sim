# Thin bodies (visual_defects.md #5): report

**Question.** Why do close-order bodies stand in fewer than half their ranks? For example, Waterloo columns
at 130 x 3.5 m, Hastings knights at 159 x 1.9 m, and a Thermopylae deep mass at 120 x 6 m.

**Setup.** Base: main at 083d0b7, rebased onto faa16f3 for the final runs. Counter: `thin` in
`scripts/analysis/realism_audit.py`, run on 15 battles x seeds 1-2, 60 s snapshots, `--cells`. Score and
invariants: `BSIM_EVAL_INV=1 battlesim eval scenarios/*.json --runs 2 --seed0 0` (seeds 1-2).

## Root causes (traced; `BSIM_DEBUG_DIMS=<body name>` prints every footprint change)

1. **The wedged pair thinned without limit** (`phys.rs` `resolve_friend_overlaps`, "both wedged").
   - The rule: a body overlapped through its depth by a friend, with both bodies blocked, becomes shallower
     by `step` while its files spread to the flanks.
   - The only limit was 1 m, whatever the formation.
   - The 15-tick re-dress back to the ordered footprint (`reshape_to`) needs the deeper ground. That ground
     is held, so the re-dress was refused and the ribbon stayed.
   - Hastings s2: Breton knights 5 (100 horse, `cav_line` in 3 ranks, 33 x 9 m) went 59 x 5.1 to
     159 x 1.9 m in one tick at 10:00. That is under one rank of 3 m horses. It then stayed so until 10:20.
   - Fix: **`wedge_depth_k` 1**. The step stops at half the body's own ranks and never goes under one rank.
     Spreading the rear files to the flanks is the doubling of the front, which halves the depth once
     (Asclepiodotus, *Tactics* 10.17-18). No drill thins a body further. With the switch the same knights
     stop at 66.7 x 4.5 m (1.5 ranks).
2. **A defile's doubled ranks outlived the formation they were doubled in** (a bug, fixed directly in
   `movement.rs`).
   - `defile_deepen` counts the ranks it adds in `phs.defile`.
   - A change of formation resets `ranks` to the new formation's ranks but did not clear the count.
   - `defile_restore` then "gave back" ranks the new formation never had.
   - Waterloo s1: 1er Ligne 2/2 deepened at a defile in column, then deployed into `line3`. It was then thinned
     3 -> 2 -> 1 ranks, to 271 x 1.0 m at 13:47.
   - Fix: the count is cleared where the change of formation (and the klisis) sets the ranks.
3. **The counter flagged bodies changing formation** (`realism_audit.py`).
   - Most of the Waterloo and Austerlitz `column` hits were battalions deploying into line. Waterloo s1: 3e
     Ligne 1/2 went 50 x 9 -> 131 x 3.5 -> 138 x 3 over 11:00-11:05.
   - The snapshot names the old formation until the change ends. A column deploying is wider and shallower
     for the minutes the deployment takes (Règlement 1791, École de bataillon). That is not a defect.
   - Snapshots now carry `fx` (the target formation while a change is under way) and `r0` (the ranks the
     body's order gives: the scenario's, else the formation's).
   - `thin` now skips bodies with `fx` set, and compares a body against its own `r0`. Marathon's centre is
     ordered 4 deep (Herodotus 6.111); against the formation's 8 it was a false hit.

The other suspect, losses taken off the depth, is not the cause.
- Losses come off the files: `recompute_dims` keeps `ranks`.
- The rear-band flight (`morale.rs` 830, du Picq) does take ranks, but only down to `melee_ranks`, and the
  width stays the same, so the body never reaches 100 m wide.

## Numbers

`thin` per snapshot (and `thin_pct`), seeds 1-2. "Before" is main with the old counter; "after" is both fixes
with the new counter. Battles not listed are 0 both ways.

| Battle (seed) | before | after |
|---|---|---|
| Austerlitz 1 / 2 | 0.02 / 0.03 | 0 / 0 |
| Hastings 1 / 2 | 0.18 (0.36%) / 0.09 (0.21%) | 0 / 0 |
| Marathon 2 | 0.03 | 0 |
| Thermopylae 2 | 0.02 | 0 |
| Waterloo 1 / 2 | 0.33 (0.15%) / 0.31 (0.14%) | 0 / 0 |
| Cannae 2 | 0 | 0.03 (0.02%) |

With `wedge_depth_k` alone, before the defile fix, Waterloo s1 still had 0.61: the 1-rank lines of cause 2.

Residual: Cannae s2, Principes R 7 (`manipular`, ordered 32 ranks).
- It widens from 92 x 18 to 117 x 14 m while charging and in melee, 10:06-10:15.
- It is already under its wedge floor, so this is another width path, probably contact or lapping (W12).
- Handed off below.

**Micro test.** `crates/sim/tests/thin_column.rs` on `scenarios/tests/thin_column.json`.
- Four 690-man columns (9 ranks, 50 x 9 m) stand stacked 4 m into one another.
- A fifth column marches 333 m and loses 30% of its men.
- Off: the wedged columns go down to 4.24 m. On: none goes under 4.50 m (half of 9), and none goes past
  twice its frontage.
- The marching column ends 9.0 m deep: its losses came off its files.

**Gates.**
- Invariants: 0 violations in 30 runs (15 x seeds 1-2), with the switch off, on, and on with the defile fix.
- `cargo test --release -p battlesim`: all pass except `horse_return::recall_comes_on_the_rear`. That test
  fails identically on main without these changes ("the horse is led back": recall None), so it predates
  this work.

**Score** (information only, 2 seeds, so noise is large). Battle fidelity, old main vs. both fixes:

| Battle | before | after | Δ |
|---|---|---|---|
| Agincourt | 76.0 | 76.0 | +0.0 |
| Austerlitz | 75.0 | 75.5 | +0.5 |
| Cannae | 68.7 | 68.4 | -0.3 |
| Cowpens | 80.1 | 80.1 | +0.0 |
| Cynoscephalae | 71.6 | 72.5 | +0.9 |
| Gaugamela | 82.4 | 82.4 | +0.0 |
| Hastings | 61.8 | 60.9 | -0.9 |
| Hydaspes | 76.0 | 74.2 | -1.8 |
| Leuctra | 65.7 | 75.4 | +9.7 |
| Marathon | 83.8 | 83.3 | -0.5 |
| Pharsalus | 84.8 | 84.8 | +0.0 |
| Pydna | 81.6 | 81.2 | -0.4 |
| Thermopylae | 86.6 | 86.7 | +0.1 |
| Waterloo | 76.4 | 82.5 | +6.1 |
| Zama | 76.8 | 76.8 | +0.0 |
| mean | 76.49 | 77.38 | +0.9 |

The two battles that moved, traced:
- **Leuctra** (+9.7, from `wedge_depth_k` alone). Seed 1 first diverges at 13:12, at the Lacedaemonian horse
  1, wedged against its own foot. Without the switch it spreads to 285 x 5.2 m; with it, it stops at its
  floor, 247 x 6.0 m. The fight then cascades: the Theban column's contact moves from 4216 to 1170 s
  (median), and Spartan losses move toward the attested ones. No Leuctra body falls below half its ranks
  in either run at seed 1, so this is a changed sequence of events, not a systematic gain. It needs 8+
  seeds before it is read as one.
- **Waterloo** (+1.8 from the wedge, +6.1 with the defile fix). French battalions that had been one-rank
  lines stand in three ranks. The late timings move: the French break 30660 -> 33060 s and the Guard is
  repulsed 33360 -> 33840 s, both now inside their attested windows.

## Next

- Cannae Principes R 7 widening in contact was absent on replay. See below.
- `horse_return::recall_comes_on_the_rear` already fails on main (W14 or whoever owns horse return).
- Record the score at 8+ seeds.

## Cannae seed 2 replay on `492e49d`

```sh
BSIM_DEBUG_DIMS='Principes R 7' battlesim run scenarios/cannae.json --seed 2 \
  --trace 'Principes R 7' --every 2 --snap cannae-2.jsonl --snap-every 60 --inv --until 10:16
```

Principes R 7 routed at 09:07 and broke at 09:22. It measured 24.9 × 57.6 m throughout
10:06–10:15. While standing, its minute snapshots reached a maximum width of 29.5 m
and a minimum depth of 57.0 m. All 25 footprint diagnostics gave 32 ranks. Through
10:16 the audit's `thin` predicate found zero hits among 36,939 eligible body samples
across 227 snapshots. The invariant checker found zero violations in 6,780 ticks.

The earlier 117 × 14 m observation alone cannot identify the cause. A turn by files
(`klisis`, Asclepiodotus 10.2) could change a 520-man, 32-rank body to 16 ranks.
One doubling of that front gives 8 ranks at 1.8 m, or 117 × 14.4 m. The snapshot's
`r0` would still be 32. This turn did not occur in the replay.

## Snapshot precision

At 117 m wide with `r0=16`, the old audit accepted 14.4 m but flagged the same depth
written as a CLI float (`14.399999618530273`). The audit now compares the observed
depth and half the ordered depth in integer decimetres. It follows the simulator's
single-precision multiplication and the rounding in `write_snap`, including values
close to a half-decimetre boundary. A depth of 14.3 m still counts as thin.

The reference remains the ordered rank count `r0`, or the formation default in older
snapshots. At 32 ordered ranks the same 14.4 m still counts as thin. An active formation
change (`fx`) remains excluded. The snapshot contains no separate record of a completed
turn by files. Distinguishing that case needs an explicit record of the revised order.
Inferring it from the measured depth would hide genuine thinning.

The old and new predicates both found zero hits in the 36,939 eligible observations
from the saved seed 2 replay above. Four synthetic JSONL tests cover rounding, ordered
ranks, the width threshold and eligibility. Run them from the repository root with
`python3 -m unittest scripts.analysis.test_thin_bodies`. This change affects the audit
only. The simulation and scoring rules are unchanged.
