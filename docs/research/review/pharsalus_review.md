# Pharsalus (48 BC): realism review

Reviewer group rvR, 2026-11-30. Scenario `scenarios/pharsalus.json`. The scenario had no position checks; the new grading file is `docs/research/grading/pharsalus.md`.

Sources: **[V]** Caesar *Bellum Civile* 3.84-99, read in full. Frontinus 2.3.22 and Plutarch *Pompey* 69 via the conduct doc **[S]**.

## 1. Documented timeline

| # | Moment | What the sources say |
|---|---|---|
| 1 | Deployment | Pompey: I and III on the left with Pompey, Scipio's Syrian legions in the centre, the Cilician legion and Spanish cohorts on the right by the river; all horse, archers and slingers on the left; 110 cohorts (BC 3.88 [V]). Caesar: X right, IX and VIII left; 80 cohorts; a fourth line of six cohorts against the horse; the third line held (BC 3.89 [V]). |
| 2 | The charge | Pompey's line stands; Caesar's men run, halt midway, run in; Pompey's men keep their ranks (BC 3.92-93.2 [V]). |
| 3 | The horse | Pompey's horse charges, Caesar's gives ground, the squadrons file round Caesar's right (BC 3.93.3 [V]). |
| 4 | The fourth line | The six cohorts rout the horse; the archers and slingers are cut down; the cohorts wheel onto the rear of Pompey's left (BC 3.93.4-6 [V]). |
| 5 | The third line | Caesar sends in the third line; Pompey's left flees first, then all (BC 3.94 [V]). |
| 6 | The camp | The battle had lasted "till mid-day"; Caesar storms the camp (BC 3.95 [V]). |

## 2. Discrepancies (seeds 1-3, f71344b)

The deployment matches Caesar (order of battle, flanks, river, cohort counts, Pompey's ten ranks). No scenario data was changed, so the screenshots are of the current scenario.

| 07:00 | 07:30 | 08:00 | 08:30 |
|---|---|---|---|
| ![](../../img/review/pharsalus_0700_after.png) | ![](../../img/review/pharsalus_0730_after.png) | ![](../../img/review/pharsalus_0800_after.png) | ![](../../img/review/pharsalus_0830_after.png) |

| Moment | Sources | Sim | Cause | Fix |
|---|---|---|---|---|
| 2 | Both lines keep their ranks after the first shock (BC 3.93.2) | Caesar's first line loses 30-60% of its men to rout within 30 minutes of contact (seed 1, 07:30-07:45: IX/VIII 1,379 of 2,200 routing; centre 2,061 of 4,400) | (b) front bodies of a line break within minutes of contact at small loss (the same brittleness as at Cannae before its fix, where Roman maniples routed at a median 1.3% loss) | Not fixed (engine) |
| 4 | The fourth line attacks the rear of Pompey's left | It strikes the end of the line from the east, facing north-west (ph0800 fails, z 1.9) | (c) a flank attack instead of a rear attack | Recorded |
| 5-6 | The battle lasted till about noon (BC 3.95.1) | All Pompeian commands are broken by 08:30 | (b) as above | Recorded by ph0930_pom_c2 (fails) |
| 2-6 | Lines meet square | Pompey's first line and Caesar's first-line cohorts break into bodies at different angles after contact (08:00 shot) | (b) front fragmentation (engine-realism agent) | Reported |

## 3. Fixes made
- 20 disposition keyframes (07:00, 07:20, 07:30, 08:00, 08:05, 09:30), all from BC 3.88-95.
- `docs/research/grading/pharsalus.md` created.

## 4. Numbers

Fidelity, 8 local seeds: 95.1 with the old checkpoints; 93.9 with the 20 keyframes (disposition closeness 90.4). The keyframes that fail are ph0800_cae_fourth (flank, not rear) and ph0930_pom_c2 (the battle is over by 08:30, not near noon).

Realism audit: no data change, so before = after.
