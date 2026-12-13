# Five combat and command investigations

The shared engine now checks whether troops can reach each other, remembers which opponents are already fighting and keeps complete ranks as a line narrows. It also preserves the assigned positions of late companies during a counterattack. **Leuctra still lacks the historical collapse.** Every tested column made contact, yet none of the 80 runs reached the minimum deaths expected for the Lacedaemonian wing.

## Matched scores

Engine revision `4a63a73` used the existing scenarios and historical-v3.7 judge. No battle ID exceptions, order edits, new loss rates or grading changes were used. The reference is the [previous matched comparison](engine_scenario_effects.md) with its existing orders. Seeds 1–40 and 41–80 are repeated development samples. We inspected both groups during this work.

| Battle | Seeds | Score before | Score after | Uncapped before | Uncapped after |
|---|---|---:|---:|---:|---:|
| Leuctra | 1–40 | 9.10 | 7.98 | 68.16 | 64.93 |
| Leuctra | 41–80 | 7.67 | 6.77 | 65.71 | 66.65 |
| Leuctra | 1–80 | 8.38 | 7.38 | 66.94 | 65.79 |
| Cowpens | 1–40 | 15.77 | 16.54 | 66.86 | 66.53 |
| Cowpens | 41–80 | 14.08 | 17.81 | 67.13 | 68.33 |
| Cowpens | 1–80 | 14.93 | 17.17 | 66.99 | 67.43 |

The 95% paired bootstrap interval for the score change spans −4.01 to +1.94 points at Leuctra and −1.68 to +6.30 at Cowpens. Both include zero. They reflect variation across simulation seeds only. For each battle we resampled 80 same-seed differences with replacement 5,000 times using Python's `random.Random(1498)`, taking the 125th and 4,875th ordered means. Differences use the unrounded scores.

At Leuctra the column made contact in its window in 79 of 80 runs, previously 78. The army broke in 16 runs, down from 23. In-window breaks fell from 14 to 6. King casualty events fell from 13 to 7. The median share killed in the wing was **1.59% and 1.22%** in the two groups, against a 36–50% band. That observation limited the score in every run.

At Cowpens, Washington made hand contact with the 17th in 54 runs, up from 39. Contact between the 71st and Howard dropped from 74 to 71, with 44 timely contacts versus 43 previously. The 07:55 position passed six times in both sets. British captures limited the score in all 80 runs. The 71st's separate surrender check passed 27 times, up from 25.

## Evidence for each change

1. **Occupied ranks.** The [cell audit](occupied_contact.md) measures the closest occupied files before combat. The reference credited 17,099 of 24,184 selected frontal exchanges across gaps above 2.75 m. The final build credited zero of 22,610. Checking actual reach alone could pin a line against empty ground. Free files now return at walking pace. A blocked wing cannot recreate a curl, and a reopening wing advances by at most one walking step per application. The original [flank regression](../../../crates/sim/tests/second_front.rs) passes. The legion holds for an hour with its second front and breaks at 2,714 s without it. The phalanx behaves identically under both settings.
2. **Renewed charges.** A positive-width exchange marks a bout for the pair. Switching attention, a pause or a brief loss of contact cannot alone create a fresh infantry charge. The current footprints must separate by more than 5 m or a participant must stop fighting. The [small controls](../../../crates/sim/tests/recharge.rs) include a fresh opponent and a real separation.
3. **Orders under pressure.** The [guard audit](guard_retreat.md) distinguishes a momentary reversal, an obstructed approach, an actual rout and orderly withdrawal through camp. An infantry charge with a clear path can continue when a nearer opponent is screened by friends. In seed 4 the guard still spent 99 minutes behind a friendly line that blocked both paths before a charge began. The engine also shares the fear caused by a flank threat across depth bands while keeping direct blows on the fighting ranks.
4. **Rout claims.** The [review of 50 claims](rout_claims.md) includes an observer that reads the same moments as the judge. A repulse, surrender or departure can remove fighting strength with no uncontrolled flight. Of 42 selected reference observations, eight change verdict under a strict active-flight reading. We retained the current judge for comparisons. Only 19 descriptions explicitly call for flight. Seven of those still need direct replay coverage.
5. **Counterattack posts.** The [Howard audit](howard.md) follows order distribution separately from the 07:55 position. Reusing a partly assembled withdrawal line prevents a company hundreds of metres away from setting the new interval. In 12 final traces, Howard counterattacked ten times. The one 07:55 pass came without a counterattack.

The charge comparison used Leuctra 1 and 4, Hastings 2, Cowpens 2 and Agincourt 2. Infantry checks fell from 132 to 98. Checks within eight seconds of an exchange fell from 58 to 14 and associated breaks from ten to three. The earlier two-second snapshots indicated 57 repeat checks with no observed gap over 5 m. The final engine logged zero such checks across 570 bouts. Its 14 quick returns followed separations of 5.10–9.66 m. The remaining three breaks deserve review. Current 5 m release measures formation boxes. A narrow opening need not provide a whole line with room to advance.

### Why single-row cavalry also need stable ranks

At `67c9e1c` the complete-rank rule applied only to formations already several rows deep. The column missed contact in seeds 26, 36, 37, 43, 53, 57, 60 and 63. In every case Boeotian horse 1 stood between the infantry lines in nominal melee with the inner mora. At 1,200 s their box gaps were 0–2.08 m and their occupied gaps were 2.68–8.08 m, with no lull or exchange. The horse had 13 cells. Losing even one of 400 riders rounded the frontage down to 12 cells, leaving one in a new row and most of the rear empty.

Preserving the complete row fixed the eight misses. The broader change exposed a different error when riders stopped short of a blocked recoil goal. The march switched to Hold but kept the distant goal, repeatedly sending the riders back toward it. They now re-form at the halt. An ordinary withdrawal keeps its destination. Across eight cavalry versus square runs, reversals fell from 17.39 to 14.85 per body-hour relative to the complete-row trial before that order fix.

## Movement controls

The 61 one-seed small scenarios recorded zero hard invariant violations before and after. The fraction of eligible formation ticks with internal cell overlap fell from 2.20% to 1.30%. Unjustified idle time fell from 460.3 to 379.9 body-minutes. Rotation fell from 6.98° to 6.29° per body-minute, but reversals rose from 2.16 to 2.47 per body-hour. Mean score fell from 94.42 to 94.22. Internal overlap and repeated turns remain open problems.

## Five declining historical controls

These are **single-seed diagnoses**. Each arrow compares `aba6061` with `4a63a73` on seed 1. Scores cover the whole battle. Losses are for the indicated side. Off-field deaths are already in deaths and surrenders are included in captures. Values are rounded separately.

| Battle and side | Score | Field deaths | Off-field deaths | Total deaths | Captures | Surrenders |
|---|---:|---:|---:|---:|---:|---:|
| Hastings, English | 12.39 → 37.73 | 304 → 622 | 59 → 482 | 362 → 1,104 | 809 → 1,077 | 750 → 758 |
| Cynoscephalae, Macedonian | 27.71 → 28.45 | 1,524 → 1,493 | 268 → 347 | 1,792 → 1,840 | 7,179 → 6,469 | 6,981 → 6,241 |
| Pharsalus, Pompeian | 12.90 → 38.13 | 743 → 1,753 | 31 → 535 | 774 → 2,288 | 2,911 → 3,028 | 2,870 → 2,789 |
| Cannae, Roman | 19.10 → 22.49 | 7,115 → 8,641 | 233 → 11 | 7,347 → 8,651 | 12,906 → 8,620 | 12,170 → 7,818 |
| Agincourt, French | 18.44 → 23.24 | 730 → 920 | 0 → 0 | 730 → 920 | 3 → 25 | 0 → 0 |

The previous decline from `5da6d43` to `aba6061` had several causes. At Cynoscephalae, estimated deaths after leaving the field fell from 2,247 to 268 while field deaths rose from 1,324 to 1,524. At Pharsalus both components fell, by about 1,164 and 807. At Hastings the English army broke 160 minutes earlier. At Cannae Roman field deaths fell by about 1,957 and surrenders rose by 5,961. At Agincourt neither build credited off-field French deaths, and the French break disappeared. This accounting separates changes to the loss totals. It cannot identify which rule changed a particular run's course.

Across the new builds, Hastings recovered more deaths in off-field pursuit than on the field. The army broke only three minutes later than in `aba6061`. Cannae recovered some field deaths, yet total deaths remain far short of the historical range. Even the direction of a score change depends on seed. The Agincourt seed 2 score fell from 21.32 to 18.24, with France winning the simulation.

### How to check

Build the relevant native CLI with `cargo build --profile fastrel -p battlesim-cli`. Use the same scenario files for each version. Repeat each group with its matching seed offset. The CLI starts at offset plus one.

```sh
sim=target/fastrel/battlesim
export RAYON_NUM_THREADS=1 BSIM_EVAL_INV=1
"$sim" eval scenarios/leuctra.json scenarios/cowpens.json --runs 40 --seed0 0 --json > first.json
"$sim" eval scenarios/leuctra.json scenarios/cowpens.json --runs 40 --seed0 40 --json > second.json
"$sim" eval scenarios/tests/*.json --runs 1 --seed0 0 --json > small.json
BSIM_DEBUG_CAS=1 "$sim" run scenarios/cannae.json --seed 1 --snap cannae.snap --snap-every 300 --eval-json cannae.json --inv > cannae.log 2> cannae.cas
```

The new CLI records exact off-field deaths, wounds and captures in `run_scores[].sides[].offmap_losses` and the last snapshot. For the earlier binaries, subtract the sum of on-field pursuit hits in the casualty trace from total pursuit losses. Estimate the off-field death fraction as 0.45 times the uncaptured share of pursuit losses, with surrender excluded from pursuit captures. This uses the shared pursuit split for these runs. The reconstruction agreed within one person with the new ledger in the five controls. Use the explicit ledger for new recordings. See [the replay procedures](occupied_contact.md#reproduction) for two-second cell measurements and [the rout observer](rout_claims.md) for independent event checks.
