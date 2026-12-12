# How far is each battle from 85?

Across 15 historical battles, the mean rose from **72.72 to 76.55**. Ten improved, three were unchanged to three decimal places and two declined. **Pydna was the only battle above 85. None reached 90.** The lowest score moved from Agincourt at 58.74 to Hastings at 66.92. Historical winners rose from 50 to 54 of 60 runs.

This pairs seeds 1–4 at `02618ee` and `3d45cdd` on historical-v3.3. The same 655 authored checks, including 93 setup checks, carry the same grades and point allocations. Grading, unit records, battle clocks, sides, zones and victory rules are unchanged. Seven scripts changed. The Austerlitz Guard was reorganized and the arrival condition at Hydaspes changed. These results describe the combined effect of scenario and engine changes.

## Gaps and attribution

The last column estimates the smallest improvement still needed outside winner and army-break checks, even if both receive full credit. The column before it shows the change after removing those checks and rescaling the remaining evidence within each battle to 100. This sensitivity calculation gives each battle equal weight and leaves scoring unchanged.

| Battle | Before | Revised | Change | Gap to 85 | Gap to 90 | Change without winner and break | Still needed to 85 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Hastings | 65.654 | 66.916 | +1.262 | 18.08 | 23.08 | -0.037 | 12.45 |
| Cowpens | 68.828 | 67.124 | -1.704 | 17.88 | 22.88 | +0.201 | 14.13 |
| Hydaspes | 66.989 | 69.383 | +2.394 | 15.62 | 20.62 | +2.717 | 15.62 |
| Leuctra | 61.442 | 69.823 | +8.381 | 15.18 | 20.18 | +4.610 | 9.19 |
| Agincourt | 58.737 | 70.775 | +12.038 | 14.22 | 19.22 | +3.391 | 4.57 |
| Austerlitz | 62.211 | 73.776 | +11.565 | 11.22 | 16.22 | +9.567 | 11.22 |
| Zama | 74.097 | 75.444 | +1.347 | 9.56 | 14.56 | -1.366 | 9.56 |
| Cannae | 73.848 | 77.951 | +4.102 | 7.05 | 12.05 | +2.885 | 5.04 |
| Waterloo | 75.566 | 78.310 | +2.744 | 6.69 | 11.69 | +3.060 | 6.69 |
| Cynoscephalae | 79.276 | 79.276 | +0.000 | 5.72 | 10.72 | +0.000 | 0.93 |
| Gaugamela | 82.938 | 81.896 | -1.042 | 3.10 | 8.10 | -1.157 | 3.10 |
| Pharsalus | 82.692 | 82.692 | +0.000 | 2.31 | 7.31 | +0.000 | 2.31 |
| Thermopylae | 82.439 | 84.484 | +2.046 | 0.52 | 5.52 | +2.271 | 0.52 |
| Marathon | 84.675 | 84.675 | +0.000 | 0.32 | 5.32 | +0.000 | 0.32 |
| Pydna | 71.415 | 85.728 | +14.312 | 0.00 | 4.27 | +17.842 | 0.00 |

Removing winner and army-break checks leaves a **2.93 point mean gain**. The largest remaining gaps cannot be closed simply by getting the winner right. At Hastings the household defended the ridge in the morning and missed the late stand in all four runs. At Hydaspes the winner was right in every run but just three of 28 engagement checks passed.

Pydna averaged 84.63 on seeds 5–8 and **85.18 across seeds 1–8**. Rome won all eight. Only seeds 1, 7 and 8 passed both cavalry non-participation checks. With the final engine held fixed, the scenario changes in six additional seeds each gained 5.39 points at Agincourt and 3.76 at Leuctra. These are development checks rather than confidence intervals.

## Physical and sequence checks

| Measure | Reference | Candidate |
|---|---:|---:|
| Mean fidelity | 72.720 | 76.550 |
| Historical winner | 50/60 (83.33%) | 54/60 (90.00%) |
| Engagement checks | 297/492 (60.37%) | 312/492 (63.41%) |
| Internal overlap | 973,389/65,389,007 (1.489%) | 1,048,320/63,564,427 (1.649%) |
| Mean of run rates | 2.197% | 2.114% |
| Hard violations | 0 | 0 |
| Report groups with sampled failures | 0 | 0 |
| Mean flagged idle body-minutes | 753.653 | 716.859 |
| Mean flagged target body-minutes | 691.455 | 738.437 |

Of the 60 unscored chronology pairs, 52 were ordered, four reversed and four unobserved. Previously 51 were ordered, four reversed and five unobserved. Three reversals occurred at Zama and one at Hydaspes. All four missing pairs were at Cowpens. At Cannae only seed 1 met both flank timing checks before Rome broke. Seed 4 met the western timing check four seconds after the break.

Pooled internal overlap increased even though the mean of individual run rates declined. Austerlitz rose from 1.27% to 1.94% and Marathon remained at 11.34%. The average duration of flagged targeting problems increased. For the 61 small control scenarios, four seeds each, the number of scripted passes rose from 319 to 320 of 400, with zero hard violations. These controls do not rule out unrealistic movement.

Gaugamela lost credit on the 08:30 phalanx disposition and the encounter with Darius. Its casualty assumptions also deserve review. The bands for total Persian casualties and Persian deaths can both earn full credit only at 70% dead with no other casualties. This does not prove a ceiling below 85. Keep separate historical hypotheses distinct when revising the rubric.

## What changed in the simulations

### Orders and local decisions

* A named proximity cue now tests the named opponent and its descendants in both distance modes. An order condition requires a distributed order of the specified kind. At **Cowpens**, infantry had been able to trigger Washington's response while the 17th were still roughly 495 m from the militia in the seed 1 sample. The 71st were about 445 m away when unrelated infantry triggered Howard's change of front. Both responses are now tied to the attacking command and the phase of the defence. Washington acting locally and the 120 m and 90 m recognition distances are inferences. See [Cowpens §§4.5–6](../conduct/cowpens.md).
* At **Cannae**, fresh reserves could pick a distant fight through their own ranks even when assigned elsewhere. The target filter now distinguishes a closed friendly front from a real gap. An open flank, a direct threat and an enemy already within reach remain possible. Held lines also check whether they can answer fire before turning toward a distant opponent. The changes apply across scenarios.
* A specific light infantry assault can supersede automatic evasion. In an ordinary attack the new station can change while a timed escape runs to completion. Previously, delivering the order could redirect the escaping formation at full escape speed. A withdrawal can still redirect it immediately.
* Mounted units no longer volunteer to chase fleeing elephants when elephant avoidance applies. An ordered pursuit keeps a superior from routinely reassigning the command while riders are away. After the entire opposing mounted wing has ceased fighting, the pursuit order alone no longer expands the local engagement radius against unrelated units.

### Replay evidence and assumptions

The times below are simulation observations. The sources establish a sequence more reliably than they establish coordinates or minutes.

**Pydna.** Livy 44.40 and Plutarch, *Aemilius* 18 place the incident at the river. Repeated evasion in seed 1 drew the first sampled melee to the map edge, about 1.44 km from the stream. The new order closes with the guard near the stream. The phalanx was sent at 15:20 instead of 15:41:10, and first legion contact moved from 16:02:30 to 15:41:30. The 15:03 response is an inferred delay. The replay still does not show Livy’s staged crossing. Making both guards move simultaneously brought the clash closer to the stream but worsened premature Macedonian cavalry participation. See [Pydna review](../review/pydna_review.md).

**Thermopylae.** Three contingents used to withdraw to the same point, all facing west. Herodotus 7.223–225 describes encirclement on the hill. The scenario gives the two formed contingents opposite approaches with the attendants between them. The assignments, intervals and archer release are reconstructions. In the half-minute samples of seed 1, both sides fought simultaneously on both approaches in 72 samples, up from 28. Kolonos fell at 10:48 instead of 09:58:30. Leonidas still fell after the Spartan break and crowding increased. The late division’s sampled contacts were with fleeing Spartiates.

**Zama.** In seed 1, squadron 121 used to pursue a rampaging elephant before its attack order arrived. The revised squadron remained near its line. The intermediate build exposed another bug. At 07:29:40 a fresh order turned squadron 127 into a formation it was evading, creating false rear contact ten seconds later. With the escape preserved it cleared the line. The first qualifying rear contact in the revised replay was sustained melee by squadron 120 at 07:52:28. This was still too early relative to the infantry. Squadron 123 also switched to a fleeing slinger when a wide formation's rectangular bounds turned sharply. Verify occupied cells before treating that as a real opportunity. See [line relief](../line_relief_report.md) and Polybius 15.12–14.

**Agincourt and Leuctra.** The archer wings may intervene when their local mounted opponents are repelled and the adjacent line is engaged. The fallback for ammunition remains. This is an opportunity estimate. It does not establish that fleeing horses actually struck the vanguard. In an isolated test on six additional Agincourt seeds, fidelity rose from 74.68 to 80.07 and the score excluding winner and break rose from 76.55 to 79.58. English losses rose. At Leuctra a hesitant allied advance in line has a finite destination. An indefinite attack had drawn the allies into chasing the refused wing. The limit is inferred from the [Leuctra evidence](../conduct/leuctra.md).

**Austerlitz and Hydaspes.** At Austerlitz one Guard battalion can go to Blasowitz while the main body stays under Malyutin. The Allied columns consolidate after fighting and securing the crossings. The live occupancy threshold is an estimated half battalion. The French stations and halt decisions follow Stutterheim (1807), pp. 86–94, 109–111 and 117. The new hierarchy can also affect command timing and random draws. Blocked movement and internal overlap need continued review. At Hydaspes the defeat of the Indian left alone could cause Craterus to appear before the main engagement. Arrival and pursuit now use the existing centre collapse signal. Arrian 5.18.1 connects his arrival with evident victory. The numerical threshold is inferred.

## What the score cannot settle

* The old Cowpens script dispatched Washington prematurely in all eight additional seeds. In the revised runs, four repulses explicitly occurred before physical contact. The unchanged contact metric misses those episodes. On seeds 5–12 the old script scored 74.19 and the revision 72.53 on the same final engine. Both produced eight American victories.
* A Marathon trial that aligned nominal centres made the Greek centre hold in every run. A Cynoscephalae trial cut idleness while the tribune’s two qualifying rear contacts still came after the army break. A Zama trial brought the supporting line forward, but in seed 1 the opposing army broke before the later wing assault was authorized. All three trials were rejected.
* Internal overlap measures the fraction of eligible formation ticks with overlapping cells inside one formation. A displayed bounding rectangle can overlap another rectangle even when occupied cells do not. A clean hard-invariant log does not establish orderly movement. Pooled overlap gives the busiest battles more influence. The mean of individual run rates gives each run equal influence.
* One historical chronology pair per battle is reported separately. A missing observation remains missing. Keep contact with a fleeing body, arrival on a flank and sustained contact with a standing line separate when diagnosing historical timing.

The [active work queue](../WORKSTREAMS.md) gives the next discriminating tests.

## Reproduce the comparison

Build each revision in its own checkout. Run the following in each checkout and keep the results in separate directories. Use the older export as the argument to `--vs`. Use the latest reporting script for both exports.

```sh
cargo build --offline --profile fastrel -p battlesim-cli
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=4 target/fastrel/battlesim eval scenarios/*.json --runs 4 --json > battles.json 2> battles.inv
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=1 target/fastrel/battlesim eval scenarios/tests/*.json --runs 4 --json > small.json 2> small.inv
python3 -B scripts/analysis/fidelity_report.py battles.json --real-only --target 85 --vs ../reference/battles.json
```

The target is a reporting option only. A battle passes when its unrounded mean reaches the threshold. Passing on four seeds does not establish reliable performance across all seeds.
