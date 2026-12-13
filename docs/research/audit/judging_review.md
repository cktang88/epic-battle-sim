# What the historical score rewards

The declared winner contributes zero points in `historical-v3.7`. The engine already uses army breaks, current occupation of key ground and relative losses to choose the winning side. Giving that label a second vote rewarded several different paths to the same end screen. Matching, contradicting or removing the expected winner now leaves even the legacy pass rate unchanged. See the [weighting tests](../../../crates/sim/tests/judging_weights.rs).

A second error was awarding points for the last flag on a piece of empty ground. Historical checks now sample the fighting troops on the ground. The [ground review](ground_control.md) identifies four cases where current occupation is still a poor way to judge an earlier manoeuvre.

## Where a higher score can mislead

1. **A large miss can make other changes invisible.** With a 25-point death ceiling and a 75-point weighted score, all 50 points between them can disappear without changing final fidelity. Conversely, increasing casualties can raise fidelity while movement gets worse. Inspect the limiting counts, the weighted changes, the encounter sequence and the movement audit separately. Keep the strict limit for reporting. A change needs evidence for its intended mechanism to justify adoption.
2. **A count can vote more than once.** Leuctra uses 11 loss checks for five distinct death counts. Three read Boeotian deaths. The Spartan army, wing and citizen body also overlap in membership. Pharsalus allocates 13.33 weighted points to two checks of one Pompeian break timestamp. One asks whether it occurred, the other whether it happened by a conjectural deadline. Count each observation once and show competing bands as source sensitivity. The [audit script](../../../scripts/analysis/scoring_risks.py) flags shared readings even across absolute numbers and percentages.
3. **A correct total can conceal the wrong fate.** Check deaths and prisoners separately where the source and simulated period cover the same people. French casualties at Waterloo can meet the target while prisoners are far below [both estimates](../crosscheck/waterloo.md). At Austerlitz, compare French deaths against [the separate roll](../grading/austerlitz.md). A wounded soldier cannot satisfy a death count. Surrender is a subset of capture.
4. **Some targets contradict one another.** Gaugamela asks for 70–90% of Persians dead and 20–70% total casualties. Both can pass only at 70% dead with nobody else wounded or captured. The [source review](../grading/gaugamela.md) explains why literal casualty counts can exceed the whole modelled army. At [Agincourt](../grading/agincourt.md) historical deaths include later deaths in captivity that the simulation omits. Treat those discrepancies as source and scope problems before changing combat.
5. **Inactivity can earn points twice.** Pydna's `cav_never` and `k_cav_never` overlap, as do Thermopylae's `allies_dismissed` and `k_allies_gone`. A scripted withdrawal and a unit stuck at deployment can both yield no contact. Verify departure and timing separately from avoiding combat.

The [sensitivity table](scoring_risks.md) shows the cost of extra candidate limits. It cannot establish whether the sources justify them. For example, using the high Persian death estimate at [Marathon](../crosscheck/marathon.md) would discard a substantially lower published reconstruction. These candidate changes were not used to choose the published targets.

## Cannae

The old first seed earned 77.23 points with 9,333 Roman dead. Even with every other check correct that death count would permit only 24.26 points against the authored 38,466 minimum. This is a calculation on an old result. The engine and the scoring rules both changed.

On the same four development seeds, enabling both Libyan wings to seek a flank increased simultaneous flank contacts with standing Roman infantry from 0 to 15 of 124 samples. The first candidate repeatedly reversed direction, invalidating the clearance it had checked before moving. Keeping the original facing on a lateral step and waiting when the outside exit closed cut large turns from 359 of 1,460 unengaged intervals to 23 of 1,511. The control had 16 of 1,570. Unengaged observations at zero cohesion fell from 396 of 1,556 to zero of 1,622.

This improved the approach without closing the pocket. Joint pressure on the front, both flanks and rear before the Roman break lasted 66 seconds in seed 1 and zero seconds in seeds 2–4. The old four-run mean was 10,976 Roman deaths. These runs averaged 9,654 deaths and 9,403 prisoners, including 8,566 men who surrendered. The historical scale of Roman deaths is still missing.

| Seed | Roman dead | Roman prisoners | Legion formations inferred exiting north / 100 | Legionaries leaving under orders |
|---|---:|---:|---:|---:|
| 1 | 11,185 | 7,567 | 80 | 21,717 |
| 2 | 6,657 | 12,387 | 75 | 20,087 |
| 3 | 11,001 | 11,098 | 70 | 9,879 |
| 4 | 9,772 | 6,560 | 77 | 18,299 |

The first two columns cover the Roman side. The last two cover the 52,000 heavy infantry. The 120-second recordings locate exits approximately. Final command ledgers give the ordered headcounts after pursuit. Of 302 apparent formation exits, 289 followed receipt of the general retreat order and the other 13 involved fleeing troops. In seed 4, squadron 138 showed pursuit for over 20 minutes around (2622, 2037) with little displacement and friendly troops around it. Trace the occupied route to the target before changing casualty rates.

## Main battles

Each battle uses seeds 1–4. The weighted column is the same run before applying [the selected outcome limits](outcome_checks.md). Each seed takes its own minimum before averaging. The numbers measure agreement with the selected evidence. They are not historical probabilities.

Across the 15 main battles, the weighted mean was 71.42 and final fidelity was 34.41. No battle reached 85. Outcome limits bound 52 of 60 runs. In 50, even a five-point weighted decline could be hidden. In 31 of 90 same-battle seed pairs the two scores ranked the runs in opposite order. That last comparison measures sensitivity across trajectories. It does not identify which historical code changes caused regressions.

At Cowpens seed 4, the weighted score was 72.57 and the prisoner check earned only 0.53% credit. Seed 1 scored 48.49 weighted but 20.62 final. At Waterloo the four runs averaged 1,443 French prisoners. The current prisoner check as an additional limit would lower fidelity from 69.22 to at most 21.80. At Austerlitz the simulation averaged 6,501 French deaths. The existing death check as a limit would lower 48.80 to at most 28.23. The main score still uses the frozen checks in both cases.

| Battle | Weighted | Final | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Limiting check (runs) |
|---|---:|---:|---:|---:|---:|---:|---|
| Leuctra | 62.6 | **4.6** | 5.4 | 3.4 | 5.2 | 4.6 | `lacedaemonian_wing_dead` (4) |
| Cowpens | 62.4 | **7.5** | 20.6 | 2.3 | 6.4 | 0.5 | `cp_br_captured` (4) |
| Zama | 69.0 | **18.0** | 20.2 | 18.7 | 14.4 | 18.9 | `zm_rom_killed` (1), `zm_car_killed` (3) |
| Agincourt | 78.4 | **21.7** | 20.1 | 21.7 | 24.1 | 20.8 | `fr_killed_total` (4) |
| Thermopylae | 75.9 | **24.5** | 32.4 | 15.9 | 33.2 | 16.4 | `spartans_killed` (4) |
| Pharsalus | 80.9 | **24.9** | 45.8 | 12.7 | 14.2 | 27.0 | `pom_killed` (4) |
| Cannae | 65.7 | **25.1** | 29.1 | 17.3 | 28.6 | 25.4 | `rom_killed_livy` (4) |
| Pydna | 84.2 | **25.7** | 40.7 | 13.9 | 25.2 | 23.0 | `pyd_mac_killed` (4) |
| Cynoscephalae | 77.1 | **31.9** | 55.2 | 35.6 | 22.6 | 14.2 | `cyn_mac_killed` (4) |
| Hastings | 58.5 | **32.7** | 31.1 | 40.1 | 17.0 | 42.6 | `en_losses` (4) |
| Hydaspes | 64.4 | **44.6** | 14.4 | 45.5 | 49.2 | 69.4 | `hyd_ind_killed` (3) |
| Austerlitz | 64.1 | **48.8** | 55.7 | 46.0 | 45.2 | 48.3 | `loss_french` (4) |
| Gaugamela | 78.0 | **60.6** | 58.1 | 73.6 | 80.7 | 30.0 | `per_losses` (3) |
| Waterloo | 69.2 | **69.2** | 71.2 | 71.4 | 62.6 | 71.7 | None |
| Marathon | 81.0 | **76.4** | 80.6 | 63.3 | 79.8 | 81.8 | `mar_greek_killed` (2) |

## Separate validation set

The five validation battles averaged 40.49. The [validation history](../../../heldout/README.md) records prior use of four in development. Only Rocroi remains independent of tuning. The validation scores are excluded from the main average.

| Battle | Weighted | Final | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Limiting check (runs) |
|---|---:|---:|---:|---:|---:|---:|---|
| Bannockburn | 41.0 | **2.4** | 1.0 | 2.8 | 2.0 | 3.9 | `eng_cav_losses` (4) |
| Carrhae | 69.3 | **28.4** | 57.2 | 10.5 | 44.7 | 1.3 | `publius_destroyed` (4) |
| Rocroi | 59.5 | **41.3** | 48.7 | 42.5 | 42.9 | 31.1 | `sp_losses` (4) |
| Adrianople | 68.3 | **57.9** | 44.7 | 36.7 | 74.2 | 75.9 | `rom_losses` (2) |
| Leuthen | 82.4 | **72.5** | 83.0 | 81.3 | 34.5 | 91.1 | `au_losses` (3) |

## Reproduction

The engine and grading inputs are those of `b942990`. The CLI on current main also labels partial recordings explicitly. The full runs found zero hard invariant violations in 80 recordings. That does not rule out stalls or overlaps between a formation's own cells.

```sh
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=3 battlesim eval scenarios/*.json --runs 4 --json > main.json
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=1 battlesim eval heldout/scenarios/*.json --runs 4 --json > validation.json
python3 scripts/analysis/weight_audit.py main.json
python3 scripts/analysis/scoring_risks.py main.json
python3 scripts/analysis/fidelity_report.py main.json --target 85 --real-only
mkdir -p recordings
for seed in 1 2 3 4
do
  battlesim run scenarios/cannae.json --seed "$seed" --snap "recordings/$seed.snap" --snap-every 120 --inv
done
python3 scripts/analysis/cannae_exits.py recordings/*.snap
python3 scripts/analysis/cannae_flanks.py recordings --totals
```

The flanking comparison uses the former orders without either `seek_flanks` flag as control. The first candidate enabled both flags on `f760561`. The corrected movement and both orders landed in `6705a21`. The flank audit uses 31 two-minute samples per run from 07:30 through 08:30. Rapid reversals and brief contacts between samples can be missed.
