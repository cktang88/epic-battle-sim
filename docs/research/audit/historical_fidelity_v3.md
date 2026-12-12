# What a higher historical score establishes

In the first seed the recorded winner won **14 of 15** training battles. Yet
at Hastings the English army broke at 11:32:30, hours before the documented
late collapse. At Zama the returning cavalry reached a flank or rear **12 min
36 s before** the veterans' infantry clash. Polybius 15.14.5–8 and Livy
30.34.11–35.1 place it afterwards. Agincourt gave the victory to the French.

The most useful work is on **movement, contact and sequence**. Disposition
cost 8.2 points per battle on average, contact 6.6 and objectives 2.5.
Reproducing the winner alone leaves most of the discrepancy unexplained.
Treat these as leads for investigation. A large point loss may also reveal a
poor measurement.

## Which claims the judge can test

- The [spatial rules](../../../README.md#fidelity) replace 110 map targets with
  90 relationships between contemporaneous positions and 20 sectors. Of
  these, 19 are unscored setup. The 91 scored checks comprise 52 signed
  offsets, 17 distances, four between-wing tests and 18 sector checks.
  Each replaces a single location term. Its old point has no extra vote.
  See the source notes for [Cannae, Pharsalus, Marathon and Zama](relative_ancient.md),
  [Macedonian battles](relative_macedonian.md), [Agincourt, Hastings and Cowpens](relative_medieval.md)
  and [Leuctra, Thermopylae, Austerlitz and Waterloo](relative_landmarks.md).
- Keep [76 fixed points](remaining_map_points.md) under review. A position
  can describe where fugitives went. A disposition needs a surviving fighting
  formation. At Thermopylae fleeing Thespians passed close to the hillock,
  which no longer earns credit for a last stand. The
  [Pydna fixture](../../../crates/sim/tests/relative_positions.rs) separates
  a retreat from a rout at exactly the same spot.
- The [coverage inventory](../../../scripts/analysis/historical_coverage.py)
  counts 340 commands with units. Of these, 77 have a direct post-deployment
  scored position as subject, 24 at multiple times. Another 142 are covered
  through a parent alone and 121 lack either constraint. A command can still
  be a reference or have contact evidence. Neither a parent's centre nor a
  line connecting two estimates establishes each company's route.
- Sample deployment before movement. Interpolate simulated positions only
  between neighbouring observations with the same fighting or fugitive basis.
  Interpolate bearing by the shortest turn. Keep missing observations missing.
  Even a fighting centre can move when its membership changes. The
  [paired video](cowpens_video.md) shows a 71 m jump with six stationary
  companies. Inspect the contributing bodies before interpreting a speed.
- When sources disagree, keep each account coherent across the replay.
  [Hastings](competing_accounts.md) grades the centre between the wings
  and accepts contact against either opposing wing. The seed 1 recording
  supports the William of Poitiers reading at 10:15. The later samples are
  after the army broke. The deployment and a western loss proxy still reflect
  one interpretation. The alternative orders carry no additional points.

## Training replay, historical-v3.1

The **74.225 / 100** mean is a one-seed baseline. Every-tick invariant checks
reported zero violations in these 15 runs. The CLI and WebAssembly viewer use
the same judge. Of 655 authored checks 93 are setup. Seven physical checks per
battle bring the total to 760. The 167 scored map markers had 158 observed
locations. Of 91 relationships or sectors, 79 were measurable. Ten were
unavailable at Hastings and two at Hydaspes. The table's fraction measures
availability, independent of whether the observation passed.

The two clocks below are the actual times in seed 1 for the events expected
first and second. See [the cited pairs and their limits](phase_order.md).
These are model clocks. One pair per battle is an independent *calculation*
on existing observations with no new score weight. Some pairs follow from
orders and cannot independently validate the mechanism. At Marathon, 08:12
is the first sampled threshold crossing. A dash indicates an absent event.

| Battle | Fidelity | Relations seen | Expected first | Expected second | Order | Largest loss in points |
|---|---:|---:|---:|---:|---|---|
| [Agincourt](../grading/agincourt.md) | 60.05 | 5/5 | 10:42:26 | 10:56:12 | ordered | `en_win` (9.47) |
| [Austerlitz](../grading/austerlitz.md) | 69.19 | 3/3 | 07:38:10 | 09:28:28 | ordered | `k_rguard` (2.86) |
| [Cannae](../grading/cannae.md) | 81.29 | 11/11 | 06:31:48 | 06:53 | ordered | `rear_taken` (2.68) |
| [Cowpens](../grading/cowpens.md) | 72.21 | 6/6 | — | — | missing | `k_washington_dragoons` (2.86) |
| [Cynoscephalae](../grading/cynoscephalae.md) | 72.25 | 7/7 | 08:40:32 | 09:22:56 | ordered | `mac_breaks` (5.09) |
| [Gaugamela](../grading/gaugamela.md) | 84.25 | 4/4 | 06:58:42 | 07:23:24 | ordered | `gau_d0830_mac_phalanx` (2.19) |
| [Hastings](../grading/hastings.md) | 52.17 | 5/15 | 09:05:54 | 09:51:24 | ordered | `en_breaks` (7.17) |
| [Hydaspes](../grading/hydaspes.md) | 66.10 | 2/4 | 07:52:18 | 09:36:26 | ordered | `hyd_d0900_ind_inf` (5.94) |
| [Leuctra](../grading/leuctra.md) | 77.55 | 6/6 | 13:01:26 | 13:09:50 | ordered | `cleombrotus_falls` (6.38) |
| [Marathon](../grading/marathon.md) | 83.04 | 5/5 | 07:17:40 | 08:12 | ordered | `mar_pers_killed` (2.50) |
| [Pharsalus](../grading/pharsalus.md) | 80.45 | 6/6 | 07:15:42 | 07:38:34 | ordered | `k_fourth_horse` (2.16) |
| [Pydna](../grading/pydna.md) | 84.38 | 2/2 | 15:06:48 | 15:41:26 | ordered | `pd1600_rom_pael` (2.44) |
| [Thermopylae](../grading/thermopylae.md) | 77.89 | 5/5 | 06:00:06 | 09:53:42 | ordered | `leonidas_killed` (9.09) |
| [Waterloo](../grading/waterloo.md) | 78.73 | 3/3 | 14:19:38 | 15:14:06 | ordered | `k_cav_squares` (2.30) |
| [Zama](../grading/zama.md) | 73.82 | 9/9 | 07:58:04 | 07:45:28 | reversed | `k_cav_rear` (2.45) |

Of the 15 pairs, 13 occur in the cited order. Cowpens lacks both cavalry
encounters in this seed. A pursuit could also be intercepted before reaching
the militia. The [Hastings break](hastings_source_check.md), [Agincourt
survival of the van](agincourt_position_sources.md) and
[Hydaspes rear contact](gaugamela_hydaspes_sources.md) need closer inspection.
At Hydaspes, Coenus first met *someone* at 09:33:44 but the specific attack
on a flank or rear of the opposing horse never registered.

For a separate validation check, `sh heldout/eval.sh 1` returned five
results averaging **62.36** from the printed one-decimal figures. Four of
these battles were previously used for engine decisions, as documented in
the [repository history](../../../README.md#archived-scores-before-historical-v2).
They do not constitute a clean independent estimate. We left this set outside
the annotation, ranking and tuning loop.

## Choosing changes under uncertainty

1. Describe the action and its evidence first. Specify what the mechanism
   should do in a small counterexample, including a case where it should stay
   inactive. A failure to mention an action cannot prove it never happened.
2. Freeze checks, weights, comparison battles and seed ranges. Use the
   [paired report](../../../scripts/analysis/fidelity_report.py). Examine
   every-tick failures, loss of observation coverage and reversed or missing
   sequences before considering a gain. Inspect the largest changes in the
   affected units. Check whether the same flaw appears on the opposing side.
3. Test the ranking under alternative weights and
   [shared evidence](shared_evidence.md). The same seed 1 observations yield
   71.83 with engine defaults, 73.08 with full aspect weights irrespective of
   evidence, and 71.74 when omitting physics. The legacy grade-weighted pass
   rate including setup is 68.04%. These gaps are modelling choices.
   Grades express judgement about evidence and importance.
   No probabilities have been calibrated. Only six scored relationships or sectors carry
   grade A. The A-only comparison has very limited spatial coverage.
4. Treat a reversal as a prompt to check the evidence. The 12 groups tested
   for shared references cover 29 distinct dispositions. Agreement across
   weight choices still cannot rule out copied accounts, common assumptions
   or timing bias. Check additional paired seeds before generalising. Keep
   validation battles out of the search.

The weighting audit reconstructs aspect allocations and checkpoint credit
from the emitted grades, weights and observations. It verifies the arithmetic.
It cannot decide whether an author merits grade A. This pass retains the
scenario priorities. The score changes from earlier versions cannot be read
as improved behaviour. Against the preceding historical-v2 seed 1 recording,
winners, side loss summaries, physical counts and per-seed invariant counts
matched in every battle. Observed map distances matched within 1 cm.

## Matched changes to movement and orders

All controls ran on the same engine with the final scenario's checkpoints
and grading. These are small mechanism checks. All 15 control runs had zero
every-tick violations.

| Test | Original scenario | Intermediate | Revised | Observation |
|---|---:|---:|---:|---|
| [Cowpens](cowpens_source_check.md), seeds 1–4 | 70.72 | 71.42 | 73.48 | The new line and proximity rule prevent a company far from its slot from releasing the entire line. |
| [Pharsalus](pharsalus_source_check.md), seed 2 | 86.37 | 80.88 | 88.53 | The reserve signal now waits for evidence of the fourth line's progress. |

A separate [Cowpens pursuit trial](cowpens_video.md#the-return-from-pursuit)
eliminated a 483 m backtrack. Contact in the expected window passed in
three of four runs, up from two. In the additional pass just one pair
made contact, including one tick against a fleeing opponent. US losses
in seed 2 rose from 10.5% to 21.4% and the four-run mean fell from
73.48 to 73.08. The experiment remains optional. Treat a contact score
as evidence about contact alone.

At [Cynoscephalae](pursuit_reentry.md) a screen and a formed line returned
during one tick, after the spatial index was built. Staging their entry
removed the sole overlap in a 7,200-tick replay. The physical check matters
even if the score barely changes.

## Reproduction

From the repository root after building the release CLI, run the following.
The invariant log may be redirected separately from the JSON.

```sh
RAYON_NUM_THREADS=1 BSIM_EVAL_INV=1 ./target/release/battlesim eval scenarios/*.json --runs 1 --json > baseline.json
python3 scripts/analysis/weight_audit.py baseline.json
python3 scripts/analysis/historical_coverage.py
python3 scripts/analysis/fidelity_report.py baseline.json --real-only > baseline.md
python3 scripts/analysis/fidelity_report.py variant.json --vs baseline.json --real-only
```

For the two controlled comparisons, use the scenarios from `a989ba2` as
the original and `b78eec3` for the Cowpens line. For the Pharsalus
signals alone start with the current file and omit the final `fought_with`
group in both `when.all` and `sourced_when.all` of the three reserve attack
orders (`cae_l3`, `cae_c3`, `cae_r3`). Replace the checkpoint list in each
copy with the current one. Preserve each scenario's filename and neighbouring
terrain directory. Use `--runs 4` for Cowpens and `--runs 1 --seed0 1` for
Pharsalus. Keep variants in separate files. The longer
[24-seed gate](../../../scripts/gate/gate.sh) now verifies the inputs and
each cached chunk against a manifest. It requires a fresh directory for
older unmarked results. The long gate was tested with synthetic fixtures.
See the [investigation queue](../WORKSTREAMS.md#historical-fidelity-queue).
