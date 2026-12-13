# When a rout check passes without a rout

**The historical-v3.7 judge measures missing fighting strength.** The same number can describe a controlled repulse, a weakened line or a genuine collapse. The [independent observer](../../../crates/sim/examples/rout_audit.rs) records all three alongside the existing verdict. It changes no score, weight, order, scenario or simulation rule.

## What the claims ask

The [inventory](rout_claims.csv) assigns one primary intent and a short evidence requirement to each of the 50 authored `routs` checks in the 15 historical scenarios. These are readings of the scenario descriptions, subject to source review. Some descriptions contain several claims.

| Intent | Checks | Evidence to examine |
|---|---:|---|
| Flight | 19 | Loss of control by the named force. Check the stated opponent, direction and sequence separately. |
| Hold | 12 | An effective line present through the relevant action. A force that surrendered or went home could also show zero active flight. |
| Repulse | 7 | A real approach and reversal. Controlled recoil may qualify. Check a named counterattack or an additional rout requirement separately. |
| Defeat | 6 | Loss of a particular encounter or exhaustion of an attack. |
| Withdrawal | 3 | Actual retirement from a position or departure for a destination. |
| Destruction | 2 | Loss of fighting capacity with deaths, wounds and captures accounted for. The Union Brigade claim is disputed. |
| Panic | 1 | Elephants turning on their own troops at Hydaspes. |

The [Hastings sources](hastings_source_check.md) distinguish the first Breton flight from later feints. At Pharsalus the authored text for `cae_cav_gives_ground` explicitly uses routing as a proxy for a short retirement. At Waterloo the Middle Guard claim specifies that at least half rout. These distinctions rule out applying one replacement to every check.

## How to read the comparison

All three observations use the same denominator, the original strength of the bodies counted by the judge at that time. This includes off-field pursuers and permanent departures and excludes reinforcements yet to arrive. Each check uses its authored fraction, inclusive time bounds and first crossing. For `never`, a crossing outside the prohibited window retains the existing first-crossing treatment. This comparison does not test for a second break inside the window.

- **Judge** uses one minus the remaining fighting share, with off-field pursuers still counted as fighting. The observer verifies its reconstruction against every recorded command fraction. The reporter verifies both time and pass against `World::evaluate()`.
- **Active flight** counts surviving troops currently in `Routing` or `Broken`, excluding feints and controlled repulses. **Fleeing formations** instead counts the original strength of those same currently fleeing bodies. Both readings belong to the unscored diagnostic `active-flight-v1`.
- Group totals distinguish rallying, standing after a rout, ordered withdrawal, recoil, departure, surrender and destruction. Departed fugitives are separate from troops still fleeing. A zero denominator is unmeasured in both diagnostic series. The history records deployment, elapsed minutes and the end. A short break and rally between samples can be missed. These simultaneous shares cannot establish how many different bodies broke over a whole encounter.

## Hastings, seed 2

I reproduced the [earlier observation](combat_review.md#why-the-judge-can-be-wrong) on `1bb9125` with its own scenario and historical-v3.3. At 10:29, two repulsed bodies retained 352 men and two standing bodies retained 390. The judge read 1 − 390/800 = **51.25%** and passed. Both flight measures read **zero** throughout 10:00–11:15. First sampled uncontrolled flight was 89 men at 11:40. Neither flight measure ever reached 50%.

The same check on `aba6061`, historical-v3.7, **fails under all three readings**. At 10:29 the judge read 5.55% missing. It peaked at 7.78% in the window at 11:10, with zero active flight all window. This is a different build and recording. No grading change is inferred.

## Matched observations at aba6061

Across 42 observations of 23 distinct historical checks, active flight would change eight verdicts and four additional crossing times. The table selects cases that show why. Each row uses the same battle replay for all columns. Times are first crossings, including those outside the requested window. A dash means no crossing. A hold forbids a crossing. These are development seeds with no proposed score adjustment.

| Scenario and check | Seed | Judge | Active flight | Fleeing formations |
|---|---:|---|---|---|
| Cowpens, Howard holds | 3 | 08:14 fail | — pass | — pass |
| Leuctra, cavalry beaten | 1 | 13:02 pass | 13:04 pass | 13:02 pass |
| Leuctra, cavalry beaten | 2 | 13:02 pass | 13:03 pass | 13:02 pass |
| Leuctra, guard and right wing each | 1 | 14:59 late | 14:59 late | 14:59 late |
| Agincourt, west mounted wing repulsed | 1 | 10:47 pass | — fail | 10:47 pass |
| Agincourt, east mounted wing repulsed | 1 | 10:45 pass | 10:47 pass | 10:45 pass |
| Cynoscephalae, right wing breaks | 1 | 10:24 pass | — fail | — fail |
| Pharsalus, Pompeian horse | 1 | 07:23 pass | 07:28 pass | 07:23 pass |
| Pharsalus, Pompeian left | 1 | 08:47 pass | — fail | — fail |
| Pharsalus, Pompeian centre | 1 | 08:44 pass | — fail | — fail |
| Pharsalus, Pompeian right | 1 | 08:50 pass | — fail | — fail |
| Pharsalus, Pompey leaves | 1 | 07:40 pass | — fail | — fail |
| Cannae, Roman right horse | 1 | 06:54 early | 06:54 early | 06:54 early |
| Cannae, allied left horse | 1 | 07:30 pass | — fail | — fail |

- **Cowpens.** At 08:14 one body had fled off, two had left in order and three remained under withdrawal orders. The last three retained 264 of the command’s original 591. The judge read 55.35% missing with nobody in active flight. Peak active flight was 33.46% at 07:09. Passing the flight prohibition cannot establish that Howard still held a line.
- **Leuctra.** At 13:02 one 500-man squadron was fleeing in each of seeds 1 and 2. Respectively 499 and 496 of 1,000 were in flight. In seeds 3 and 4 both squadrons were already fleeing. The guard and right had no 50% crossing in seeds 2–4. The [guard chronology](guard_retreat.md) distinguishes a tick-level break from the next minute sample.
- **Agincourt.** Five of eight western squadrons were fleeing at 10:47. They had 174 of the initial 600 men left in their ranks. Active flight peaked at 43.17% in the window. The failed attack still needs a repulse test sensitive to the formations involved.
- **Cynoscephalae.** At 10:24 the right was 59.53% short. Only two bodies were in flight with 797 of 8,144 original troops. Three bodies had fled off, four surrendered and eleven remained standing. The active share peaked at 21.09% in the window. The army had broken at 10:21:30.
- **Pharsalus.** The army broke at 08:19. The centre crossed before the left despite the claim that the left fled first. At the left's crossing five bodies had left under orders, six were withdrawing and one had fled off. At the right's crossing the counts were four, six and two. Nobody was in active flight on either wing at its crossing. Active flight peaked at 8.19%, 14.51% and 15.68% for the left, centre and right. The 200-man escort's intact departure at 07:40 fits a different claim and would be missed by a flight-only rule.
- **Cannae.** The right crossed a minute before its window opened. At 07:30 two of seven allied squadrons were fleeing and two had already fled off. The distinction here is simultaneous versus successive flight. The active share peaked at 37.39%.
- **Small controls.** In seed 1 of `line_vs_column` and `rear_dissolves`, the attacking column and threatened block respectively peaked at 12.05% and 12.30% missing. Neither recorded active flight. Changing the reading would leave both positive checks failing.

## Recheck at 37a0ce4

On the revised engine the same three readings agreed on all 25 targeted historical verdicts across Cowpens and Leuctra seeds 1–4 and Hastings seed 2. The Leuctra cavalry timing differences remained. Both small controls retained the same results on seed 1. The other seed-1 control observations above refer to `aba6061` only.

| Peak in the authored window | Original judge | Original active | Revised judge | Revised active |
|---|---:|---:|---:|---:|
| Howard, seed 3 | 55.35% | 33.46% | 37.69% | 11.86% |
| Breton foot, seed 2 | 7.78% | 0% | 4.05% | 0% |
| Column, seed 1 | 12.05% | 0% | 6.49% | 0% |
| Block, seed 1 | 12.30% | 0% | 11.37% | 0% |

The revised guard and Spartan right recorded zero active flight in their windows in each of the four runs. The missing collapse remains visible under either measure.

## Sensitivity of the 19 flight claims

**Keep historical-v3.7 for comparisons.** All 19 claims require a positive event. Seventeen use 50% and two use 40%. None sets an outcome ceiling.

At `aba6061`, 19 observations covered **12 distinct flight claims**. Both on-field diagnostics removed five passes. The seed-1 loss of uncapped credit would be 2.50 points for the Macedonian right at Cynoscephalae, 3 + 2 + 2 = 7.00 for the three Pompeian commands at Pharsalus and 1.11 for the allied horse at Cannae. All three final scores would stay at their existing ceilings. At `37a0ce4`, nine observations covered only three flight claims, with no verdict changes.

The earlier [four-seed archive](judging_review.md#main-battles) gives an upper bound. Zeroing all 19 claims’ earned points in `historical-v3.7.zip`’s `main.json` with weights fixed removes 2.67 points from the uncapped mean. Reapplying each seed’s ceiling changes only seven of 60 final scores and lowers their overall mean by 0.20.

Cannae shows why exits matter. At 07:30, 975 of 3,710 were fleeing on the map. Reaching half requires another 880. Two squadrons had already fled off. Counting the original strength of all four fleeing or escaped squadrons gives 2,120/3,710 and restores this pass alone. The observer records original strength for departed bodies, so this calculation cannot establish the number who escaped.

For a separate scoring trial, count surviving troops in uncontrolled flight plus the men recorded **at the instant of escape**. Later pursuit casualties reduce `dispersed`, even during the final pursuit calculation. Exclude ordered departures, feints, controlled recoil, rallied troops, destruction and surrender. Retain the existing denominator across all descendants. Six named commands have no troops directly assigned. Preserve the first-crossing clock, windows, thresholds and weights, and leave the other 31 checks and all script triggers alone.

Before adopting a new version, compare all 19 on matched seeds. Seven still lack direct replay coverage across Austerlitz, Gaugamela, Marathon, Pydna and Waterloo. Test a rally followed by an ordered exit and a genuine escape followed by capture.

## Reproduction

Use the engine and scenarios of the named revision together. For an earlier checkout copy only the [observer](../../../crates/sim/examples/rout_audit.rs) into `crates/sim/examples`. Run the [reporter](../../../scripts/analysis/rout_claims.py) from this checkout. Keep different builds in separate reports, including those with the same score version. For the historical-v3.3 reference use Hastings seed 2 alone.

```sh
cargo test --profile fastrel -p battlesim --example rout_audit
cargo build --profile fastrel -p battlesim --example rout_audit
observer=target/fastrel/examples/rout_audit
out=$(mktemp -d)
"$observer" scenarios/hastings.json 2 > "$out/hastings.jsonl"
for battle in leuctra cowpens; do
    "$observer" "scenarios/$battle.json" 1 2 3 4 > "$out/$battle.jsonl"
done
for control in line_vs_column rear_dissolves; do
    "$observer" "scenarios/tests/$control.json" 1 > "$out/$control.jsonl"
done
# Additional controls recorded at aba6061
for battle in agincourt cynoscephalae hastings pharsalus cannae; do
    "$observer" "scenarios/$battle.json" 1 > "$out/$battle-1.jsonl"
done
python3 -B scripts/analysis/rout_claims.py "$out"/*.jsonl
python3 -B -m unittest scripts.analysis.test_rout_claims
```

Use `--json` for group counts and strengths at each official crossing. The reporter with no recordings checks the entire inventory.
