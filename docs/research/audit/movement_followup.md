# Why formations stopped, turned back and missed their orders

This follows the [previous 15-battle comparison](battle_sweep.md).
The reference is `addf79f`. The revised movement and orders are at `4d916b3`.
Both use historical-v3.3, the same checks, weights and seeds 1–4. Four runs
are good for finding an event to replay and too few to estimate win rates
precisely. Unless specified, examples here use seed 1. A sample is a
30-second observation. A run of samples with no contact can still contain
a brief encounter between observations.

## Results

**Less time stuck, with a small decline in historical fidelity.** Eight
battles scored higher and seven lower. The official mean fell 0.275 points.
Winner and army-break checks together account for −0.674 points of that
change. As a sensitivity check, dropping both and rescaling the remaining
weights within each battle gives a change of +0.428 points. The reported
scores below retain both checks. Better movement in an excerpt cannot
establish a better reconstruction of the whole battle.

| Measure | Reference | Revised |
|---|---:|---:|
| Mean historical fidelity | 72.995 | 72.720 |
| Historical winner | 51/60 | 50/60 |
| Engagement checks | 299/492 | 297/492 |
| Cited event pairs in order / reversed / missing | 51 / 2 / 7 | 51 / 4 / 5 |
| Flagged idle unit-minutes per battle run | 943.8 | 753.7 |
| Flagged target unit-minutes per battle run | 622.9 | 691.5 |
| Internal overlap across eligible ticks | 1.462% | 1.489% |
| Internal overlap averaged across runs | 2.458% | 2.197% |
| Hard physical violations | 0 | 0 |

The pooled overlap measure gives more weight to longer and larger
battles. The rate fell in 31 runs and rose in 29. At Waterloo, shorter
support waits came with more internal overlap. At Marathon the rate
remains above 11%. The hard checks do not rule out either problem.

| Battle | Fidelity | Change | Historical wins / 4 | Engagement passes | Overlap rate |
|---|---:|---:|---:|---:|---:|
| Agincourt | 66.76 → 58.74 | -8.02 | 1 → 0 | 30 → 31 / 36 | 1.03% → 0.97% |
| Cannae | 80.09 → 73.85 | -6.24 | 4 → 3 | 25 → 24 / 40 | 1.38% → 1.28% |
| Pydna | 74.29 → 71.42 | -2.88 | 4 → 4 | 17 → 15 / 28 | 0.20% → 0.16% |
| Leuctra | 63.77 → 61.44 | -2.33 | 2 → 1 | 19 → 21 / 28 | 3.84% → 1.90% |
| Cowpens | 70.33 → 68.83 | -1.50 | 4 → 3 | 18 → 21 / 36 | 0.18% → 0.05% |
| Pharsalus | 84.01 → 82.69 | -1.32 | 4 → 4 | 18 → 17 / 32 | 1.38% → 0.92% |
| Zama | 74.40 → 74.10 | -0.30 | 4 → 4 | 27 → 26 / 40 | 1.35% → 1.41% |
| Waterloo | 75.38 → 75.57 | +0.18 | 4 → 4 | 23 → 25 / 40 | 1.50% → 2.01% |
| Gaugamela | 82.25 → 82.94 | +0.69 | 4 → 4 | 17 → 15 / 40 | 4.30% → 3.58% |
| Cynoscephalae | 77.35 → 79.28 | +1.93 | 4 → 4 | 21 → 22 / 24 | 0.31% → 0.50% |
| Marathon | 82.53 → 84.68 | +2.15 | 4 → 4 | 21 → 22 / 28 | 11.50% → 11.34% |
| Austerlitz | 59.84 → 62.21 | +2.37 | 1 → 3 | 15 → 16 / 36 | 1.13% → 1.27% |
| Hastings | 62.65 → 65.65 | +3.01 | 3 → 4 | 17 → 16 / 24 | 0.49% → 0.39% |
| Thermopylae | 79.31 → 82.44 | +3.13 | 4 → 4 | 27 → 25 / 32 | 1.80% → 1.68% |
| Hydaspes | 61.97 → 66.99 | +5.02 | 4 → 4 | 4 → 1 / 28 | 6.46% → 5.42% |

The 61 small controls supplied 244 additional runs. Scenario-defined
passes went from 318/400 to 319/400, mean fidelity from 94.898 to 94.967,
and internal overlap from 1.82% to 1.77%. No hard violations occurred.
These controls check the simulation rules independently of the historical
battles.

## One error at three different distances

The old decision to stop following an enemy off the ordered axis looked
at the rate at which the gap opened. Either formation can open the gap.
In particular, a unit stepping back to get around a friend repeatedly
abandoned and restarted a charge against a stationary opponent.
We now require both outward movement by the opponent and separation
along the line between the two centres, each above the existing 0.2 m/s
threshold. A body catching a receding opponent can still close.

At Cynoscephalae, #138 was blocked by two friends while trying to reach
#18. From 09:23:30 to 09:36 the old recording showed a near half-turn on
every one of 25 intervals and just 0.5 m of net travel. The four-body
regression in `axis_keep.rs` reproduces the backward step and verifies
contact after both blockers leave. The revised recording showed zero
reversals in those 25 intervals and 26.0 m net travel. Across that battle,
36,322 intervals had the same unit remaining Steady or Shaken and moving
at most 1 m in both runs.
Within that matched sample, turns over 165° fell from 164 to 65.

We also ran a counterfactual with only the old velocity test restored.
The first differences in two seed-3 recordings explain why this matters
outside the original case. Speeds are projections along the line from the
observed unit to its opponent on the tick just before the decision.

| Battle | Decision | Unit | Opponent | Gap | Unit speed | Opponent speed |
|---|---|---|---|---:|---:|---:|
| Agincourt | 11:19:06 | Vanguard #30 | Archers #12 | 3.04 m | −0.239 m/s | 0.000 m/s |
| Cannae | 07:03:28 | Triarii #39 | Horse #139 | 189.44 m | −0.311 m/s | 0.000 m/s |

At Agincourt the first differing position in the 10-second samples was
only 0.1 m apart at 11:19:10. When #33 broke, three of twelve French
vanguard units were broken or routing. This happened at 11:42:44 instead
of 11:32:42. The west archer order depends on the centre being engaged
and either depleted ammunition or 20% of the vanguard beaten. It fired
600 seconds later. Transmission and distribution took 144 seconds in both
runs. Time from distribution to contact shortened from 158 to 76 seconds.
The order condition explains the delay. The recordings do not establish
that #30 alone determined every subsequent fight.

At Cannae, #139 was already in melee nearly perpendicular to #39's axis.
The first western Libyan contact occurred at 07:10:50 instead of 07:14:56.
The order followed at 07:11 instead of 07:15. In both runs, local contact
preceded the order.
Whether a distant, already engaged opponent should compete with #39's
assignment is a separate question about target selection. Restoring the
old velocity test would again classify a stationary formation as retreating.

| Counterfactual at fixed movement build, seeds 1–4 | Earlier velocity test | Revised test |
|---|---:|---:|
| Agincourt | 72.70 | 58.74 |
| Cannae | 76.03 | 73.85 |
| Hastings | 63.45 | 65.65 |
| Leuctra | 63.14 | 61.44 |

This comparison isolates the decision rule on four battles chosen
because their first results dropped. It cannot estimate the rule's
average effect on unseen battles. At Cannae, in seed 3 the western
flank check came earlier but the eastern one and the Roman break
disappeared. At Agincourt one lost English victory and its associated
French break account for 4.74 of the 8.02 points lost relative to the
original reference.

## Passage and interrupted routes

At Waterloo the gaps in Piré's stationary line were only 2.4–5 m wide.
Soye's 50 m column repeatedly selected gaps it could never enter. The
flank search now joins adjacent, settled parts of the same holding line
when the marcher's front cannot fit. It checks ground along the sidestep
and keeps a closed exit closed. A moving neighbour does not extend the line.

A second failure appeared at Cornwall. The movement step threw out a
fresh detour because the unit was still stationary from its wait and
the turn lay within its half-diagonal. That point was 68.75 m away,
outside the footprint of a line only 2 m deep. For a local detour this
shortcut now requires an obstruction along the new leg. The isolated
test in `hold_flank.rs` checks actual passage, arrival within 3 m and
clearance throughout the approach.

Both of Soye's battalions previously missed their assigned positions.
The revised recording shows #1 arriving at 11:56:30 and #0 at 13:22.
Counting only before 19:46 in both recordings, the two battalions'
quiet support waits fell from 1,904 samples to 12. Across all commands
the count fell from 2,782 to 716. These samples count standing bodies
under Attack marked as supporting, with no contact or selected target.
They depend on who remains on the field. Cornwall #213 had already left
by 15:51:30 in the revised battle. Its zero late waits cannot validate the
detour fix. That evidence comes from the isolated replay.

At Hydaspes a pursuit could restart an already completed approach.
An element resuming the same attack can bypass the completed approach
if the direct route to its station is passable, including after returning
from off the field. New orders reset that progress. An
evasion can finish at its own destination without consuming an unrelated
march waypoint. After a refused charge a unit first opens the local gap
if turning onto the army's retreat direction would trap it in contact.
The temporary route ends before the map edge or an impassable cell so
the unit can re-form. Broken armies can still leave the field.
The open-ground distance remains 300 m. The refusal by #43 at Hydaspes
occurred at 08:31:36 in both recordings. From 08:27 to 08:39 its contacts
with #21 fell from 15 of 25 samples to zero.

## What commanders could observe

At Austerlitz the map remembers the last owner of contested ground. In a
controlled trial on the revised engine, one of Vandamme's 15 battalions
was on Staré Vinohrady when the old hold order arrived at 10:07:22.
The Allies had more men there. The new condition requires current French
control and at least half the division's initial strength standing inside.
It uses the existing control rule of over 75% of the standing men in the
zone. In the paired trial the order reached ten battalions at 11:16:52.
The first sample with eight battalions came 15 minutes earlier. The main
body still left around 12:25. Stutterheim (1806, p. 107) describes possession
of the heights. The half-strength requirement is a modelling choice.

In the final recording the first courier was lost. The replacement
arrived at 11:16:54 with ten battalions on the hill. Every half-minute
sample from 10:55:30 through 12:21 met both conditions. At 12:45 there
were no battalions of Vandamme's there, although the flag remained French.
The Guard infantry still missed the encounter.

Two other causes of stalls showed up here. #252 kept selecting an opponent
already fighting a friend behind its advance. #220 alternated between
travel and deployment as its own footprint changed the measured range.
An infantry unit can now leave that screened fight behind, and an advancing
battery evaluates a halt using its deployed dimensions. Its 3 m tolerance
for small changes of frontage applies only to an existing halt on the same
visible target. A replacement order clears that memory. In the final
recording #252 moved 1,289 m from its starting point between 09:27 and
10:16. The 99 samples went from all idle to none idle, with 52 showing
contact. From 09:30:30 to 09:40:30, #220 switched formation six times,
down from twelve. The remaining switches deserve a separate check.

At Hydaspes the original signal could come from the wrong arm and reach
Coenus after the Indian army broke. Arrian 5.16.3 and 5.17.1 describe
following the departing cavalry. Under prior orders, Coenus can now act
on visible movement by that force toward Alexander, with his observers
behind it. The clock and half-strength threshold are reconstructions.
The [source notes](../grading/hydaspes.md) give the limits of the evidence.

At 08:45 the nearest gaps to standing Indian right-wing cavalry in the
four runs were 615, 2, 414 and 517 m. The same comparison before the
change in signal at `5aa2d87` gave 2,560, 1,025, 2,293 and 1,407 m.
These are gaps between formation edges. Changing both the trigger and
the sender at `c4b9abd` brought receipt to 08:20:36 in all four runs,
down from 09:02:40–10:08:42. The trial showed a rear approach within
16.1 m in seed 1 and nine frontal contact samples in seed 2. Subsequent
movement changes added eight frontal samples in seed 3. No sample confirms a
rear attack on standing cavalry. A grade involving a fleeing chariot
cannot supply that evidence.

## Counting the right formation

The Gaugamela reference report attributed 71 facing flags to `per_med`
in just 18 eligible one-minute observations. Only 17 were its own. Another
54 were observations of opponents facing away from it. Commit `796c780`,
after the movement comparison, fixes attribution. The command report now
counts a facing flag only for the observed formation. The diagnostic
log retains the opponent in the example. Overlap still counts for both participants.
Battle-level totals, pass criteria and weights are unchanged.
Replaying Gaugamela seed 1 on the reference with only this correction
changed the reported share from 71/18 to 17/18. All evaluation fields
outside the command breakdown matched exactly.

## Verification

The workspace suite passed 389 Rust tests. It skips one long aggregate
invariant test by default. The separate 60 historical and 244 control
runs above enabled per-tick invariants. The rebuilt WebAssembly engine
passed 74 web tests. The analysis and comparison tools passed 165 Python
and four Node tests. The five synchronized excerpts were checked against
832 samples across eight source recordings. The viewer check used a
Node canvas test double and did not assess browser rendering.

## Reproduction

Run each revision from its own checkout. Use a different output stem
for each build and compare the same seeds. The CLI emits the invariant
rows on stderr. The build and checks need no browser.

```sh
cargo build --offline --profile fastrel -p battlesim-cli
sim=target/fastrel/battlesim
export RAYON_NUM_THREADS=3 BSIM_EVAL_INV=1
"$sim" eval scenarios/*.json --runs 4 --json > candidate.json 2> candidate.inv
"$sim" eval scenarios/tests/*.json --runs 4 --json > controls.json 2> controls.inv
python3 scripts/analysis/fidelity_report.py candidate.json --vs reference.json --real-only
BSIM_DEBUG_AXISKEEP=1 BSIM_ORDLOG=1 "$sim" run scenarios/agincourt.json \
  --seed 3 --until 11:47 --snap-every 10 --snap agincourt.snap 2> agincourt.trace
cargo test --offline --profile fastrel -p battlesim --test axis_keep --test hold_flank \
  --test limbered_orders --test charge_screen --test pursuit_waypoint --test skirm_retire \
  --test mounted_recoil --test departure_order --test zone_secured
cargo test --offline --profile fastrel -p battlesim --lib diagnostic_tests
```
