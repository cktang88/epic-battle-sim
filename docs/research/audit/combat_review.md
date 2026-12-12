# What the four-seed combat audit found

These runs used historical-v3.3. The [surrender audit](surrender.md) records the removal of the automatic mortality split in v3.4 and the paired results for Pydna and Zama.

**Leuctra has a physical problem and a measurement problem.** The deep column won every recorded direct pressure contest with the guard in the reference trace. It still failed to reproduce the loss of command, collapse of the right and withdrawal to camp. The judge sometimes credited the camp objective when only the allies had withdrawn, before the guard broke.

## Evidence and scope

The reference is `1bb9125`, with the same simulation sources as the [previous sweep](fidelity_targets.md). The review uses `ecdb191` plus the sidestep fix in `1c39825`. The intervening last-stand fix affects a mounted doctrine absent from all stock scenarios. All comparisons use seeds 1–4, historical-v3.3, and the unrounded `fidelity` field. The initial sweep kept scenario data, historical weights and intended winners fixed. A separate Cannae map correction is described below. These are development seeds and scores measure agreement with the authored checks. They are not probabilities of historical accuracy.

## What changed in the scores

Mean fidelity fell from **76.55 to 74.83** in the paired 15-battle review. The historical side won 54 of 60 runs in both builds, with 312 of 492 engagement observations passing both times. Three scores rose and twelve fell. Only Pydna reached 85. The biggest contributions to the 1.72-point decline were disposition (−0.71), objectives (−0.47) and events (−0.23). Setup was unchanged. Subtracting missing credit from a single battle describes its current gap, not the cause of the change.

The last column shows only battles rerun after subsequent work. Six were rerun after the surrender changes at `68cb1f5` with identical battle records. Cannae was rerun at the final map and movement settings (`83cc392`). Dashes indicate an earlier measurement only. The mean above belongs to the complete earlier comparison.

| Battle | Reference | Review | Change | Targeted recheck |
|---|---:|---:|---:|---:|
| Leuctra | 69.82 | 58.48 | -11.34 | 58.48 |
| Hastings | 66.92 | 62.31 | -4.60 | 62.31 |
| Cowpens | 67.12 | 65.80 | -1.32 | 65.80 |
| Hydaspes | 69.38 | 66.22 | -3.16 | — |
| Austerlitz | 73.78 | 71.35 | -2.43 | — |
| Zama | 75.44 | 72.78 | -2.66 | 72.78 |
| Cannae | 77.95 | 74.14 | -3.81 | 75.33 |
| Waterloo | 78.31 | 75.61 | -2.70 | — |
| Agincourt | 70.78 | 77.71 | +6.93 | 77.71 |
| Cynoscephalae | 79.28 | 79.16 | -0.12 | — |
| Marathon | 84.68 | 82.21 | -2.47 | — |
| Thermopylae | 84.48 | 82.54 | -1.95 | — |
| Gaugamela | 81.90 | 83.65 | +1.75 | — |
| Pharsalus | 82.69 | 84.79 | +2.10 | — |
| Pydna | 85.73 | 85.68 | -0.05 | 85.68 |

The 61 controls, each run on four seeds, went from 320/400 to 321/400 authored passes and 94.97 to 95.08 mean fidelity. All 244 revised runs had zero hard violations. Internal overlap above 25 cm **rose from 1.78% to 2.25%** of eligible formation ticks. In `interp_cannae_crush` it rose from 5,159/122,036 to 13,163/136,912, mostly in seeds 1 and 4. This is crowding inside a formation. It can worsen even if neighbouring formations stay separate. Across the historical sweep, pooled internal overlap fell from 1.649% to 1.596%, while mean flagged idle body-minutes rose from 717 to 957.

## Cannae and the riverbank

One of the 60 paired historical runs failed a hard invariant. Seed 3 recorded **1,276 stuck pair-ticks**, consistent with one 42-minute deadlock between the loose cells of Balearic slingers 6 and Spanish and Gallic horse 7. Their nominal rectangles were about 55 m apart at 10:07. A 5–9 cm overlap of occupied cells crossed the persistence threshold, below the 25 cm threshold for a deep overlap. The sampled physical score missed the deadlock.

At 09:50 Allied horse 6 was fleeing and stationary near (1540, 194). A dozen or more bodies converged on that one enemy. The [old map](../terrain_sources.md) painted a speculative stream across the river. The 10 m tile centred at (1545, 195) was traversable by cavalry inside an otherwise impassable channel. The blockage ended at the same time as the surrounded body’s destruction, 10:41:48.

| Four Cannae seeds | Mean score | Stuck pair-ticks | Other hard violations |
|---|---:|---:|---:|
| Original map and coarse placement in the review | 74.14 | 1,276 | 0 |
| Original map with local refinement | 74.14 | 1,135 | 0 |
| Corrected map with coarse placement | 75.33 | 0 | 0 |
| Corrected map with local refinement | 75.33 | 0 | 0 |

The map correction removed the observed trap. The local movement fix refines the best half-metre probe within a bounded neighbourhood. It improves clearance but leaves some old-map cases unresolved. Expanding the search radius also cleared the count on the old map, at the risk of relocating loose cells by more than 40 m. That experiment was discarded. The simulation still needs a way to recognize an inaccessible pursuit target. Hasdrubal’s rear-contact check still failed in all four runs.

## Leuctra

1. **A single formation could spend its front three times.** In seed 4 at 14:55:10 the 60.2 m column was assigned 55.4, 46.1 and 56.4 m of simultaneous frontal combat. The old projection lined up both centres by construction. A cap on the movement share did not limit effective participants. The new pass projects onto each formation’s own front, splits contested intervals and uses the narrower allocation of each pair before applying losses. Across every two-second combat step, summed frontal width exceeded 101% of a formation’s width in 4,252 of 36,136 active observations before and 0 of 52,172 after. In a ten-second replay, one apparent excess remains because the body narrowed from 48.1 to 47.5 m after the combat calculation.
2. **The deep formation is present.** The reference used 50 ranks against 12. The pressure multipliers were 2.301 and 1.693. During 7,302 direct contest ticks the column always had the greater pressure. In seed 2, 384 of 591 pushes gave no ground. Pressure, motion, active fighters and leadership risk are different quantities. The revised frontage budget still overestimates contact for angled corners. In one case a wing stayed engaged across less than 5 m for almost twenty minutes. A stricter clipping experiment froze a sliver of contact for over an hour and broke five existing tests. It was discarded.
3. **Death totals are far too low.** Xenophon, *Hellenica* [6.4.12–15](https://github.com/PerseusDL/canonical-greekLit/blob/master/data/tlg0032/tlg001/tlg0032.tlg001.perseus-eng2.xml), reports almost 1,000 Lacedaemonian dead, including about 400 of 700 Spartiates. In the review, deaths among the Spartiates were about 34, 15.5, 29 and 26, and deaths for the entire Spartan side were 46, 31, 44 and 39. The larger simulated population matters when comparing totals. Earlier combined losses are particularly misleading if most deaths come from surrendering allies.
4. **The key sequence is missing.** Xenophon describes the king carried away alive. [Diodorus 15.55–56](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Diodorus_Siculus/15C*.html#55.2) describes his death in the fighting. [Plutarch, *Pelopidas* 23–24](https://github.com/PerseusDL/canonical-greekLit/blob/master/data/tlg0007/tlg021/tlg0007.tlg021.perseus-eng2.xml) places the attack during a change of formation. The strongest common test is loss of local command before collapse, followed by retreat. A wound is weak evidence for evacuation. At first sampled Band contact with the outer right, cohesion was 1.00, 0.99 and 0.99, with one encounter absent. In seed 3 the allies were ordered to withdraw at 13:35:50 and earned the 14:30 camp check. Guard flight followed at 14:41:40, the king’s first wound at 15:48:10. The right briefly held camp at 14:57 and lost that status by 15:03:40. Sparta won all four runs.
5. **The camp test asks a different question.** `k_no_camp_fight` checks contact anywhere after 14:30. In the revised runs, every observed late contact was outside the camp. The scenario’s camp is a zone with no assigned refuge. Assigning an arbitrary radius also diverted early cavalry flight, so the scenario remains unchanged. The [independent replay audit](../../../scripts/analysis/leuctra_audit.py) uses sampled bodies, formation state, commander events and occupation after flight. It gives cavalry and allied presence separate columns. Contact can occur between samples.

## Mechanisms that affected several battles

| Defect | Correction and evidence |
|---|---|
| Combat bypassed rout consequences | 18 of 21 reference Leuctra routs and 30 of 103 at Hastings bypassed morale’s transition logic. The combat phase now queues genuine flights once. Controlled repulses remain separate. A mounted last stand also prevents a spurious rout. |
| Morale, fire and command | Recovery ceilings no longer erase small drains on high morale. Incoming fire belongs to the recipient. Chief loss uses command role. Independent commands respect an assigned safe retreat when they receive break news. |
| Holding a line | Formed neighbours can cover a diagonal threat. A turn no longer frees an occupied station. In Hastings seed 2 the isolated sidestep change cut long sideways holding orders from 472 of 32,923 samples to 37 of 32,075 through 11:00. Crest coverage improved at noon, but men still fighting fell from 3,850 to 2,083. |
| Inherited infantry orders | At Cowpens the 17th inherited an infantry volley prerequisite. Formed cavalry now retain mounted behaviour unless ordered otherwise. Contact with the militia rose from 0/4 to 3/4. Washington still made contact in only 1/4. |
| Loss accounting | Packed pursuit losses are split from the realised total. Surrender has a separate ledger for deaths and prisoners. The existing ancient rule assigns 65% dead unless terms apply. [R11](../rates_audit.md) flags that rate as unsourced. The new `--snap` end fields `surrender_killed` and `surrender_captured` are subsets of the side totals, never extra losses. |
| Surrender after an enemy breaks | Perception keeps contact with fugitives for pursuit. Surrender now checks which opponents are still fighting when assessing pressure from multiple faces, a trapped mounted unit, exhausted fugitives and terms. Three isolated tests failed before this change. |

## What happens to prisoners

An ordered surrender captures all remaining personnel. A spontaneous surrender depends on escape, nearby opponents, fatigue and resolve. A cut-off body giving up before direct contact can receive terms, in which case everyone still present is taken alive. Otherwise the current game assumes 35% are captured in ancient scenarios, 45% in medieval scenarios and 95% in later scenarios. The others are booked as dead. These are model assumptions, not measured rates. In archived seed 1, the rule accounts for roughly 52% of Macedonian deaths at Pydna and 39% of Carthaginian deaths at Zama.

Pursuit can also add prisoners without surrender by an entire body. The army panel shows the total under **Captured**. The engine removes surrendered units from action. There is no separate prisoner march, escort or release simulation. To distinguish causes, inspect `surrender_captured` alongside `captured` in the final line of a CLI snapshot. A constructed order to 2,000 men recorded 2,000 captured, no dead and zero combat hits.

## Why the judge can be wrong

The published allocations and credits reproduced the reported weighted totals within 0.000004 points. Reproduction checks the arithmetic. It says little about evidence quality.

- A command whose contact began at 2 seconds passed a prohibition at 60–120 seconds while fighting through all 31 ticks. The judge now observes the whole interval. Empty, impossible or same-side subjects are rejected.
- A count at 2 seconds read a casualty at 60 seconds. Timed strength and loss checks now use the last completed tick at the observation. These fixes do not directly explain movement in the historical scores.
- The reference Hastings seed 2 `breton_rout` credited 51.25% at 10:29. Two units were steady and two in controlled recoil, with no genuine rout. The legacy metric measures missing fighting strength. Some scenarios deliberately include repulses. Separate those intentions before changing the metric across the suite. A second check, `en_pursuit_dest`, can pass on casualties alone.
- At Hastings two of four pre-collapse infantry-induced breaks in the reviewed seed 2 occurred two seconds after fighting the same opponent. Starting the pause clock at last contact (`recharge_k=2`) raised Hastings from 62.31 to 66.96 and Cowpens from 65.80 to 76.51, lowered Agincourt from 77.71 to 67.08, and reduced small-check passes from 321 to 319 of 400. This experiment remains off.

## Reproduction

Generate recordings from each checkout’s root. Run the Python audit from the revised checkout using the corresponding snapshot paths. The CLI uses seeds 1–4 for four runs with the default seed offset. Keep the full suite and small controls separate.

```sh
cargo build --profile fastrel -p battlesim-cli
export RAYON_NUM_THREADS=3 BSIM_EVAL_INV=1
target/fastrel/battlesim eval scenarios/*.json --runs 4 --json > battles.json 2> battles.inv
target/fastrel/battlesim eval scenarios/tests/*.json --runs 4 --json > controls.json 2> controls.inv
for seed in 1 2 3 4; do
  target/fastrel/battlesim run scenarios/leuctra.json --seed "$seed" --snap "$seed.snap" --snap-every 10
done
python3 -B scripts/analysis/leuctra_audit.py 1.snap 2.snap 3.snap 4.snap
```

The new audit can read both generations of snapshots. Use [the work queue](../WORKSTREAMS.md) for follow-up tests.
