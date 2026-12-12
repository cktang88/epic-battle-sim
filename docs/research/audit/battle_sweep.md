# Why fidelity moved across the 15 historical battles

**The first decline came largely from changed battle outcomes.** Restricting
how closely ranks could march changed early encounters and the orders
those encounters released. Subsequent fixes recovered some outcomes and
prevented distant pursuers from leaving with their quarry. The final
simulations still lost 0.997 points against the original. Twelve battles
scored lower. Austerlitz and Hydaspes together cost 1.30 points of the
overall mean. Pydna gained 0.95. Cannae gained 0.34.

| Measurement | Original | First movement revision | Final |
|---|---:|---:|---:|
| Historical score out of 100 | 73.992 | 73.581 | 72.995 |
| Historical winner matches | 56/60 | 52/60 | 51/60 |
| Engagement checks passed | 295/492 | 300/492 | 299/492 |
| One cited pair of events in order | 50/60 | 49/60 | 51/60 |
| Pair reversed / missing evidence | 3 / 7 | 3 / 8 | 2 / 7 |
| Internal overlap across all eligible ticks | 11.460% | 1.548% | 1.462% |
| Internal overlap averaged across runs | 13.540% | 2.512% | 2.458% |
| Hard physical violations | 0 | 0 | 0 |

On the original eight battles at seeds 1–3, the same three scores were
72.194, 70.935 and 70.625. The final build matched 20 of 24 winners and
121 of 189 engagement checks on that subset. The full comparison below
uses all 15 battles, including Pydna and Austerlitz.

The table compares the original and revised results from left to right.
The test used seeds 1–4 on each of the same 15 battles. Each battle
contributes one fifteenth of the mean. These are paired observations on
a small sample. A difference of one win can matter a great deal. The
percentages are simulation measurements, not confidence levels about
what happened on the historical battlefield. Engagement checks include
claims that two parties avoided contact.

| Battle | Fidelity | Change | Winner matches / 4 | Engagement passes | Internal overlap |
|---|---:|---:|---:|---:|---:|
| Austerlitz | 69.81 → 59.84 | -9.97 | 4 → 1 | 17 → 15 / 36 | 9.92% → 1.13% |
| Hydaspes | 71.44 → 61.97 | -9.47 | 4 → 4 | 4 → 4 / 28 | 14.14% → 6.46% |
| Agincourt | 70.87 → 66.76 | -4.10 | 2 → 1 | 30 → 30 / 36 | 8.54% → 1.03% |
| Leuctra | 67.35 → 63.77 | -3.58 | 3 → 2 | 20 → 19 / 28 | 10.40% → 3.84% |
| Cowpens | 73.81 → 70.33 | -3.48 | 4 → 4 | 19 → 18 / 36 | 1.87% → 0.18% |
| Zama | 76.62 → 74.40 | -2.22 | 4 → 4 | 28 → 27 / 40 | 12.99% → 1.35% |
| Cynoscephalae | 79.00 → 77.35 | -1.65 | 4 → 4 | 22 → 21 / 24 | 12.01% → 0.31% |
| Thermopylae | 80.68 → 79.31 | -1.37 | 4 → 4 | 27 → 27 / 32 | 27.08% → 1.80% |
| Waterloo | 76.24 → 75.38 | -0.86 | 4 → 4 | 20 → 23 / 40 | 9.99% → 1.50% |
| Marathon | 83.25 → 82.53 | -0.72 | 4 → 4 | 24 → 21 / 28 | 36.83% → 11.50% |
| Pharsalus | 84.54 → 84.01 | -0.53 | 4 → 4 | 17 → 18 / 32 | 7.88% → 1.38% |
| Gaugamela | 82.70 → 82.25 | -0.45 | 4 → 4 | 20 → 17 / 40 | 13.68% → 4.30% |
| Hastings | 58.60 → 62.65 | +4.05 | 3 → 3 | 18 → 17 / 24 | 12.18% → 0.49% |
| Cannae | 74.98 → 80.09 | +5.10 | 4 → 4 | 25 → 25 / 40 | 19.50% → 1.38% |
| Pydna | 59.99 → 74.29 | +14.31 | 4 → 4 | 4 → 17 / 28 | 6.57% → 0.20% |

**Internal overlap** counts a formed unit once in a tick if two of its
live cells overlap by more than 0.25 m. The denominator counts all
eligible formation-ticks, excluding squares, loose formations and units
with fewer than two live cells. A long battle contributes more ticks.
Hard physical checks also cover interactions between units, movement
limits and penetration. None measures how well an army followed history.
Low overlap frequency can coexist with severe peaks. In the final seed 1
recordings at Marathon, two cells still completely cover one another.

## Why the score fell

1. **Marching space changed who reached contact first.** On the original
   eight-battle sample at seeds 1–3, mean fidelity dropped from 72.194
   to 70.935. The historical winner matched 20 then 19 of 24 runs.
   On the intermediate engine, disabling only the new spacing constraint
   with `BSIM_TUNE='{"march_spacing_k":0}'` raised fidelity to 72.488
   and the winner count to 21. It also increased the overlap rate from
   2.151% to 15.282%. The higher score came with much more overlap.
   The control isolates the effect of the constraint in this sample.
   It cannot explain each downstream decision on its own.
2. **An early break can change several later observations.** At Cannae
   in seeds 2 and 3, Hasdrubal’s #133 fought #11 in the original river
   engagement. In the intermediate run #12 broke before contact instead.
   Changing opponents changes the random stream for that encounter.
   The right wing fell below half strength earlier and released the
   Roman advance six to eight minutes sooner. Rome won both times.
   From the original to the first revision, Cannae lost 7.47 points
   across four seeds. The winner cost 4.02,
   Rome’s break and its timing 2.61, and rear control 1.34. The other
   checks together gained 0.50. The recordings sample every 30 seconds
   and cannot pinpoint the tick at which the opponent changed.
3. **The aggregate hid diverging battles.** On all 60 runs the first
   decline cost 1.035 points in objectives and 0.312 in losses. Contact
   gained 0.424 and leader outcomes gained 0.228. Engagement passes rose
   from 295 to 300. Pydna alone gained 13. Across the other battles they
   fell from 291 to 283. Cannae alone contributed −0.498 to the suite
   mean, more than the net fall after gains elsewhere.
4. **Some old credit came from impossible pursuit.** When a quarry left
   the field, distant pursuers also left even if they were kilometres
   away. That produced casualties for the right side for the wrong
   reason. Only pursuers within the existing 120 m pursuit radius of
   the exit now follow off map. The others stay in the simulation. In
   the isolated boundary and re-entry comparison for Cowpens seed 1,
   British pursuit casualties fell from 176 to 24 and the score fell
   from 71.50 to 70.17. At Hydaspes the Indian pursuit casualty count
   fell from 8,942 to 735, including pursuit both on and off the field.
   This accounts for about 84% of the decline in simulated casualties.
   It does not identify how many men any particular chase cost.

## What changed in the movements

- **Cannae.** A distant idle opponent could distract a mounted formation
  on an ordered approach. Following bodies could also take the space
  needed by the front to wheel. The march now checks room for that turn
  and postpones final dressing. At the turn revision in seeds 2 and 3, 11 and 10 of the 12
  squadrons passed within 50 m of the second bend before 07:40, up from
  zero and two. This radius is a diagnostic choice. In the follow-up
  engine `b6356b2` one of the two victories returned. The other run
  counted a rear contact while the rider was withdrawing. The final
  retreat corrections restored the fourth Carthaginian win. The mean
  score rose from 67.51 at the first revision to 80.09. One fewer run
  passed the western Libyans’ flank check than at the Kolonos revision.
  In seed 1 the two recordings first diverge after #52 was repulsed at
  08:06:38. Its previous goal was almost sideways. With the correction
  the unit eventually backed away and rallied 381 m from its original
  line. It still made little progress for over half an hour.
- **Hydaspes.** Orders to reassemble the wing had been encoded as
  attacks. Two Move orders now assemble the riders in line at the
  existing anchors before the subsequent attacks. In seed 1 the
  cavalry’s spread in the direction of travel at 07:39:30 was 405 m
  originally, 984 m after the first revision and 2.6 m after regrouping.
  The first revision reversed the original opening sequence. Regrouping
  restored it. A missile hit involving the horse archers at
  07:48:44 preceded melee at 08:11:02, consistent with the sequence in
  Arrian 5.15–16. The exact times, anchors and facing are reconstructions.
- **Marathon.** The Plataeans could be credited with taking the beach
  while stationary behind friendly troops 781 m short. Completion now
  needs an actual arrival at an issued station. In seed 1 they were
  within 2.3 m before reassignment. Other units may still be supporting.
- **Cowpens.** A replacement order could overwrite a recoil destination
  and a previous contact could interrupt the same withdrawal repeatedly.
  The recoil now keeps its destination and checks for a fresh obstruction.
  In seed 1 company #17 cleared Howard’s line after routing. That restored
  separation but shortens the sustained encounter the judge expects.
- **Gaugamela.** With all recipients routing, the origin of the map had
  become the center of the layout. A valid Hold order gave #10 a station
  740 m beyond the edge. The command hierarchy now derives the layout
  and withdrawal positions from surviving recipients.
- **Cynoscephalae.** Pursuers returning together were absent from the
  spatial index for one another’s first turn. Returns with intersecting
  turning envelopes now wait for the grid update. The close and distant
  controls exercise this rule directly. The full seed 1 replay diverged
  before the previous violation, so its clean log alone cannot prove it.
- **Thermopylae.** A named target had no position after its entire
  command broke. By the time Hydarnes received the order at 09:34:50
  in seed 1 the Spartiates had broken. The order resolved to his own
  position. All ten units stood idle from 09:44:30 to noon despite the
  Thespians still holding out. The revised order names the hill at
  Kolonos and discourages pursuit. This is a reconstruction of the
  [approach from the east](../grading/thermopylae.md), not a surviving
  text of the order. The half-column trigger and coast road remain.

The Thermopylae test compared the existing target with four combinations
of location and pursuit using identical seed 1 starting conditions.
The named zone and a literal point share a center. The engine refreshes
named attacks every 90 seconds and handles completion differently.
“Arrived” counts distinct unit centers sampled at least once in the
50 m circle. “Contact” counts the column’s units sampled in melee with
a still-fighting Spartiate, Thespian or helot.

| Objective | Pursuit | Arrived / 10 | Contact / 10 | Score / 100 |
|---|---|---:|---:|---:|
| Spartiates | Default | 0 | 0 | 67.35 |
| Hill coordinates | Default | 0 | 0 | 69.23 |
| Hill coordinates | Discouraged | 1 | 1 | 81.06 |
| Named hill | Default | 1 | 1 | 84.21 |
| Named hill | Discouraged | 10 | 2 | 70.45 |

The last order brought the column to the defenders. At 09:50 #35
engaged the rear of a steady Thespian unit. By 10:18 all ten had
entered the circle at least once, at most five together. The run still
takes the hill early, the northern Thespians surrender and Leonidas
survives. In the highest-scoring trial the first melee included a
fleeing Spartiate and six units were pursuing him at 10:30. We chose
the coordinated arrival. Across four seeds this change restored one
Persian win and raised Thermopylae from 77.59 to 79.31. It leaves the
failure to activate the third wave unresolved.

## What remains visible

The final seed 1 review uses new recordings for Cannae, Cynoscephalae,
Pharsalus and Pydna. It reuses the prior recordings for the other battles
whose physical logs matched. The additional Hydaspes recording matched
byte for byte. Matching logs alone cannot establish identical movement
at every tick. All the recordings together provided 44,922 four-minute windows in which
the same unit reported Moving throughout both runs. Windows with at
most 4 m of sampled progress fell from 2,314 to 1,407. The windows
overlap. They are neither independent failures nor proof of continuous
immobility. Near-stationary heading reversals barely changed, from 869
to 843 of 785,688 matched intervals with at most 1 m displacement.
At Cynoscephalae #138 still alternates Moving and Charging over 25
consecutive half-minute intervals, turning almost 180° between samples
and ending 0.5 m from its starting point.

All 60 paired runs showed lower rates and fewer ticks of internal overlap.
Peak penetration increased in ten. The pooled rate would be 1.452% if the
original number of eligible ticks in each run set the final weights.
A slow movement diagnostic misses Idle supports. At Waterloo #0 waited
behind lancers in all 1,031 samples from 11:40 through 20:15, about
365 m short of its goal.

At Austerlitz, the first French claim to Staré Vinohrady in seed 1
moved from 09:31:30 to 10:48. In the earlier run one battalion had
500 of the 628 men on the spot. A majority of Vandamme’s 15 battalions
first occupied it at 10:26 in that run and at 10:48 in the revision.
That is a 22-minute delay. The zone statistic by itself suggests
76½ minutes. The revised French army broke at 12:38 and the Allies at
12:39. The timing establishes the reversal, but does not establish that
any one earlier delay caused it. Across four seeds France broke in
every revised run. Two losses came with just one or two minutes between
the armies breaking. France accounted for three of five lost winner
matches. Agincourt and Leuctra each accounted for one.

At Hydaspes the winner stayed the same in all four runs. The 09:00
infantry position relative to the elephants alone lost 4.10 points,
with the reference unavailable in seed 1. A better reconstruction
needs evidence about which elements were still present when the
observation was made. A missing reference is different from a measured
position error.

## How the smaller controls work

- **Compression.** Individual cells could keep moving after the front
  stopped. A rear rank could also drift sideways and satisfy a distance
  constraint while almost on top of the next rank. The shared march step
  now limits the advance at first contact, permits a slide along the
  obstacle and preserves signed depth and frontage when dressing.
  [The older approach](movement_review.md) remains available for controls
  with `march_spacing_k=0`. The default is 2 with `lattice_k=3`.
  This still allows bends and local contact. It does not guarantee that
  every rank has room to recover in a crowd.
- **Stalled stations.** The previous tick's lack of progress could keep
  a unit at rest after the blocker left. A unit returning to its assigned
  station now tests its whole front again. The Hold order and its slot
  survive waiting. The [two-unit control](../../../crates/sim/tests/march_spacing.rs)
  verifies actual cell displacement after the standing friend moves.
- **Withdrawal.** Measuring an edge gap but retreating along the line
  between centers sent a repulsed body almost sideways. For a frontal
  repulse the line now uses the same separating axis for direction and
  distance and backs away before turning. The
  [contact control](../../../crates/sim/tests/repulse_direction.rs)
  also covers two end files meeting at a corner. If the lateral gap
  wins the separation test but the opposing front still lies ahead,
  measure the front gap and open it by backing up. Otherwise a line
  can recoil 399 m sideways.
- **Returning pursuers.** A wing temporarily away when its army broke
  could miss the retreat entirely. A general retreat now carries the
  direction and distance needed by returning pursuers. A refuge remains
  an absolute destination. These [controls](../../../crates/sim/tests/retreat_origin.rs)
  distinguish delayed delivery, immediate withdrawal, a replacement order
  and a command with no surviving recipient. Pursuers outside the field
  occupy no slot in the present line. A routine refresh of an enemy
  position leaves their return stations intact.
- **Orders.** A newly accepted target and pursuit permission could take
  effect before distribution. A chase also survived in command memory
  after the order changed. The [replacement and recall tests](../../../crates/sim/tests/horse_return.rs)
  cover delay, unrelated quarry, off-map returns and an intervening order.
  [Automatic pursuit](../../../crates/sim/tests/charge_follow_up.rs) and
  immediate reacquisition now check the existing restrictions. The
  simulation can still model a unit disobeying.
- **Delivery.** The random draw for a courier formerly used the number
  of logged events and scenario script entries. A single unrelated event
  could change whether a message arrived. Each sender and recipient now
  have a separate sequence within the tick, and a repeat rider uses the
  next draw. The [test](../../../crates/sim/tests/courier_rng.rs) checks
  that unrelated routes, script entries and events have no effect.
  The delivery probabilities are unchanged. The actual draws on an old
  seed can change.
- **Role and action.** A battery under a mixed command could inherit an
  infantry attack style and march into an occupied center. A battery that
  started in travel formation could also lack a deployed formation to
  return to. Explicit orders still take precedence. A unit that breaks
  while forming square abandons that drill. A ranged unit choosing among
  visible targets now considers its actual front and ordered range in
  the supported foot-archer case. The last-tick firing flag is separate
  from the current action. A sparse recording cannot supply a shot total.

## What the judge can establish

The comparisons above use historical-v3.3 and matching checkpoint definitions
and weights. With the original trajectories held fixed, the
[absence correction](silence_audit.md#absence-and-participation)
changes three pass flags and preserves timing credit. Requiring the
[correct encounter at Gaugamela](../grading/gaugamela.md#baggage-raid)
changes the original seed 1 mean from 72.483 to 72.378. The original
07:23:24 melee did not involve the baggage guard. The observation concerns
the participants. It cannot establish the exact position of a moving guard.

A single remaining company can supply a whole command's position. A
single contact can satisfy an encounter between two groups. A zone can
retain an owner after the occupants leave. Keep the number and identity
of witnesses alongside position error and event order. Do not adjust
weights to reward a known winner. Use source uncertainty, relative
positions and independent accounts. Check who fought before inferring
which action caused a rout.

**Winner and army break checks have a combined budget of 14.97
points on average.** Their contribution fell from 12.955 to 12.162.
A common cause can affect both. At Pharsalus one army break supplies
two tests worth 10.71 points combined. The updated comparison reports
the following contributions and the effect of omitting both checks.
It preserves partial credit and matches checkpoints by ID.

| Contribution to the change in mean score | Points |
|---|---:|
| Winner | −0.435 |
| Army break and survival | −0.358 |
| Loss checks | −0.652 |
| Engagement tests | +0.265 |
| Other checks together | +0.184 |
| Total before rounding | −0.997 |

Omitting winner and army break checks and rescaling the remaining points
within each battle reverses the initial decline to a gain of 0.694.
The final comparison still loses 0.142 on that basis. With the engine’s
default aspect weights it loses 0.131. Removing any single battle also
leaves the final mean lower. We kept the weights fixed. Further work
should test observable actions and their order before fine-tuning clock
or location assumptions. Removing the loss checks as well produces
a gain of 0.689. It depends on Pydna. Across the remaining 14 battles,
that same comparison loses 0.751 points.

The soft facing cutoff failed in 49 of 60 runs, costing 1.017 points
on average. Its command-level attribution can also count the other
party to an observation. Nineteen command rows exceed 100% as a
result. The battle score counts each observation once. Treat those
command rows as unreliable until the attribution is corrected.

At Zama the intermediate run in seed 1 places the cavalry encounter
before the infantry engagement and earns 2.221 of 4.891 timing points.
The final run restores the order in Polybius 15.14–15 and Livy 30.34–35
and earns only 0.394. Each event is closer to or farther from a
reconstructed clock independently. The [event order report](phase_order.md)
uses one pair per battle and adds no points. At Cowpens the recorded
refusal at 07:38:52 and the melee at 07:47:02 can both be true. Testing
absence of melee alone cannot verify the decision.

## Controls and reproduction

Across 61 small scenarios at four seeds, 316 of 400 scenario checks
passed originally and 318 passed finally. The overlap rate fell from
7.084% to 1.819%. All 244 final runs recorded zero hard failures.
The line exchange achieved separation on all four seeds, up from none,
but both lines still failed to dress. A square held on three seeds,
down from four. In the second-front phalanx test two earlier contacts
came after the rout threshold, so a contact pass is weak evidence for
a flank attack against a standing formation.

The original simulation uses the dynamics of `cdbff0c`, the absence
check from `15ae359`, reporting from `6dcb11b` and the Gaugamela raid
definition from `9f4061b`. The seed 1 rerun matched all 15 original
winner and physical summaries. The first movement revision is `f2d0ae4`.
The turn and assembly review used `b6356b2`. The two boundary fixes in
`d28faa3` include the correction for a one-tick overlap in the previous
Cynoscephalae build. Only Thermopylae changed between that revision and
`5cba94b`. Hydaspes and Thermopylae thus include scenario order changes
as well as engine changes. The two final retreat fixes are `29f39fc`
and `1b5cb62`. The full comparison uses a fresh four-seed run at
`1b5cb62`. All 244 small control reports and their invariant logs
matched the results from `d28faa3` byte for byte.

From each version’s repository root, set `OUT` to a separate output
directory. Four seeds suffice to reproduce the tables.
A larger independent seed set is needed to establish persistence.

```bash
cargo build --offline --profile fastrel -p battlesim-cli
export BSIM_EVAL_INV=1 RAYON_NUM_THREADS=2
mkdir -p "$OUT"
target/fastrel/battlesim eval scenarios/*.json --runs 4 --json > "$OUT/all.json" 2> "$OUT/all.inv"
target/fastrel/battlesim eval scenarios/tests/*.json --runs 4 --json > "$OUT/small.json" 2> "$OUT/small.inv"
```

Compare the outputs from the latest checkout. In this example the
directories are `original` and `revised`.

```bash
python3 -B scripts/analysis/fidelity_report.py revised/all.json --vs original/all.json --real-only
```

For sampled motion, use the [recording commands](../../../README.md#tracing-a-position)
with 30-second snapshots, followed by
`node scripts/analysis/field_jitter.cjs original revised jitter.csv 1`.
The [work queue](../WORKSTREAMS.md#cross-battle-movement-and-history)
lists reproducible remaining issues.
