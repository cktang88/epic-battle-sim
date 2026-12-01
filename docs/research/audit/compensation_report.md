# Compensations replaced: army break, Cannae centre, script triggers

Base: main 212a429, rebased onto 292a7a2. Inventory: docs/research/audit/compensation_inventory.md. Every change is behind a Tuning
switch that defaults to 0, and default runs are bit-identical to main (Cannae, Pharsalus, Waterloo, Hastings and
Cowpens, seed 2 outputs compared with the wall-time line excluded).

All A/B tests ran on the pod with `podab.sh` over the 15 real battles, starting at 4 seeds and extending
while unclear. Verdicts use the corrected noise thresholds of main 6ae1d17, `thr = 2.5 x 32 / sqrt(n)`
(40, 28, 20 and 16 at 4, 8, 16 and 24 seeds). Runs started before that fix stopped on the old, tighter
thresholds and are re-judged here. Per-battle tables are cumulative over all seeds run.

Part 3 of the brief (a `physical` fidelity aspect) was dropped on the coordinator's instruction before any
code was written. A separate scoring agent owns it.

## New switches

| switch | file | what |
|---|---|---|
| `army_commit_k` | morale.rs `army_phase` | (army_rule) every body of a command already in the fight counts in the committed line C, with its own losses. The supports and second lines of an engaged command are "troops already used" (Clausewitz, On War IV.4). Before this, they were neither committed nor, under reserve_cmd_k, reserve. |
| `army_break_k` | world.rs | Diagnostic: every side uses the schema default 0.45 instead of its scenario `army_break`. Measures what the per-battle fractions are worth. |
| `sourced_k` | world.rs `spawn_group`, command.rs `run_script` | Reads the scenario's `sourced` blocks (unit-group values from the research notes) and `sourced_when` conditions (script triggers re-derived from the sources). |
| `routed_k` | command.rs `eval_cond`, world.rs `cmd_fled_frac` | The `routed` condition counts the men in flight, not casualties (bug hunt morale.md 3; code from morale_2.patch). |
| `army_count_k` | morale.rs `army_phase` | The army-break count keeps horse pursuing off the map, and counts embarked fugitives and gone bodies as lost (bug hunt morale.md 9). |
| `noret_all` | morale.rs `army_phase` | A sourced `no_retreat` also holds under the old army rule (bug hunt morale.md 5). |

Debug: `BSIM_DEBUG_ARMY=cmd` prints, every 10 minutes under army_rule, each command's committed strength and
its lost-or-fleeing share (value-weighted).

Scenario data:
- 36 `sourced` blocks on the Cannae Gallic companies.
- 48 `sourced_when` conditions in 13 scenarios, each with a `sourced_note`.

## A/B results on main 212a429 (the scoring before the physical aspect and contact keyframes)

Deltas of battle fidelity, variant minus the current defaults, cumulative over the seeds in brackets. The last
four columns stopped at 4 seeds when main's scoring changed; they were re-run on the new main (next section).


| battle | `army_break_k` (24) | `army_rule`+`reserve_cmd_k` (16) | + `army_commit_k` (24) | + `victor_holds` (16) | `routed_k` (4) | triggers vs `routed_k` (4) | `army_count_k`+`noret_all` (4) | all (4) |
|---|---|---|---|---|---|---|---|---|
| agincourt | -1.5 | -4.2 | -2.9 | -3.2 | +2.1 | +1.5 | +0.0 | +0.0 |
| austerlitz | +0.5 | +0.2 | +0.3 | +0.5 | -0.5 | +0.0 | +0.0 | -0.5 |
| cannae | -4.6 | -10.8 | -6.3 | -7.7 | -2.4 | +4.1 | +0.0 | -7.9 |
| cowpens | +0.0 | +0.7 | +1.5 | +1.0 | -3.4 | +0.2 | +0.1 | -2.1 |
| cynoscephalae | -0.7 | -3.6 | -4.5 | -3.7 | +0.1 | -0.3 | +0.0 | -0.8 |
| gaugamela | +2.0 | +4.8 | +3.0 | +3.9 | -1.8 | +0.0 | -0.1 | +6.8 |
| hastings | -0.3 | +0.1 | +0.5 | +0.6 | +0.9 | -2.0 | -0.6 | -1.8 |
| hydaspes | +2.9 | +2.2 | +3.1 | +2.9 | -6.3 | +4.2 | +0.0 | -3.6 |
| leuctra | +0.0 | +3.1 | -0.2 | +0.3 | -1.6 | +0.0 | +0.0 | -0.7 |
| marathon | -0.6 | -2.0 | -1.8 | -2.0 | -1.1 | -0.2 | -0.7 | -2.2 |
| pharsalus | -0.6 | -3.6 | -3.6 | -3.4 | +1.1 | -0.7 | +0.0 | -4.8 |
| pydna | -0.7 | -1.7 | -1.0 | -1.1 | -0.2 | -0.1 | +0.0 | +0.3 |
| thermopylae | +2.4 | +2.1 | +1.5 | +2.1 | +0.0 | +0.0 | +0.0 | +3.9 |
| waterloo | +0.5 | +0.5 | +0.2 | +0.2 | +0.0 | -1.1 | +0.8 | -1.0 |
| zama | -0.3 | -0.8 | -0.2 | +0.4 | -1.7 | +1.8 | +0.0 | +0.1 |
| **sum** | -0.9 (thr ±16) | -12.9 (thr ±20) | -10.5 (thr ±16) | -9.1 (thr ±20) | -14.8 (thr ±40) | +7.4 (thr ±40) | -0.5 (thr ±40) | -14.3 (thr ±40) |

Micro tests: `army_rule` alone breaks two tests. `tests/close_interval` falls from 100 to 6: one levy that
breaks before any contact is the whole "committed line", so its share is 1.0 and the army breaks at once.
`tests/triplex_vs_deep_line` falls from 100 to 75. `army_commit_k` restores both to 100. No other test moves.

**Verdicts** (thresholds ±40/28/20/16):
- **`army_break_k`: neutral (-0.9 at 24 seeds).** Replacing the 30 hand-set fractions with one unsourced
  constant costs nothing measurable overall. Only Cannae (-4.6) used its value (0.97 / 0.90).
- **`army_rule` + `reserve_cmd_k`: neutral (-12.9 at 16).** The old verdict, WORSE at ±12, does not stand
  at ±20. Cannae carries -10.8 of the loss.
- **`army_rule` + `reserve_cmd_k` + `army_commit_k`: neutral (-10.5 at 24).** Cannae -6.3, Cynoscephalae -4.5,
  Pharsalus -3.6, Agincourt -2.9; Gaugamela +3.0 and Hydaspes +3.1. This is the replacement for `army_break`.
- **+ `victor_holds`: neutral (-9.1 at 16).** No gain over `army_commit_k`.
- **`sourced_k` on Cannae alone (Gallic values from the research note): neutral** (+0.7 at 24 seeds, Cannae only).
  The stiffened Gauls were not what held the crescent.

## A/B results on main 292a7a2 (physical aspect, contact keyframes, score fixes)

The same switches on the rescored main, 4 seeds (the bundle podab was extending when this was written; labels
`cmp2_all`, `cmp2_arc`, `cmp2_rks`). The second column is the base of the second A/B, `{"routed_k":1}`: it
isolates the 48 re-derived triggers and the Cannae Gallic values from the change of definition.

| battle | default | `army_rule`+`reserve_cmd_k`+`army_commit_k` vs defaults | `sourced_k` vs `routed_k` (triggers, Cannae Gauls) | all six switches vs defaults |
|---|---|---|---|---|
| agincourt | 81.3 | -2.9 | +1.0 | -0.6 |
| austerlitz | 73.1 | -0.5 | +0.0 | +0.0 |
| cannae | 67.2 | -5.9 | +3.7 | -6.5 |
| cowpens | 73.7 | +0.8 | +0.3 | -1.7 |
| cynoscephalae | 65.1 | -0.5 | -0.4 | -1.0 |
| gaugamela | 70.6 | +3.9 | +0.0 | +3.9 |
| hastings | 57.0 | -0.3 | -1.0 | -1.1 |
| hydaspes | 62.0 | +8.2 | +3.4 | -8.2 |
| leuctra | 65.0 | +0.2 | +0.0 | +1.2 |
| marathon | 79.3 | -1.3 | +0.3 | -1.9 |
| pharsalus | 72.8 | -2.4 | -1.6 | -3.8 |
| pydna | 81.9 | +0.7 | +0.0 | +0.6 |
| tests/cav_vs_square | 96.0 | -0.4 | +0.0 | -0.4 |
| tests/interp_cannae_crush | 89.0 | +3.0 | +0.0 | +3.0 |
| thermopylae | 71.1 | +3.1 | +0.0 | +3.1 |
| waterloo | 67.1 | +0.6 | -2.1 | -1.4 |
| zama | 60.2 | +0.9 | +2.4 | +1.2 |
| **sum** | | +4.6 (thr ±40) 4 seeds | +6.0 (thr ±40) 4 seeds | -16.2 (thr ±40) 4 seeds |

All three are neutral at 4 seeds (threshold ±40).
- The army-rule replacement is +4.6. Cannae -5.9 and Agincourt -2.9 are offset by Hydaspes +8.2, Gaugamela +3.9
  and Thermopylae +3.1.
- The re-derived triggers gain +6.0 over `routed_k` alone. Cannae +3.7: the Libyans are ordered in, and
  Hasdrubal's rear attack moves from 07:40-07:58 to 08:13-08:28. Hydaspes +3.4, Zama +2.4.
- On the old main, `routed_k` alone was -14.8 at 4 seeds; its rewrite gave back +7.4.
- The full bundle is -16.2: Cannae -6.5, Hydaspes -8.2 (bimodal, +8.2 in the other arm on the same seeds) and
  Pharsalus -3.8.

**Recommendation.** Adopt `army_rule 1`, `reserve_cmd_k 1` and `army_commit_k 1` together, and then delete
`army_break` from the scenarios and from SideSpec. Over 24 seeds on the old scoring and 4 on the new, the
derived rule does as well as 30 hand-set fractions. What it costs (Cannae) is traced to a melee fault, not to
the rule. Adopt `routed_k` only together with `sourced_k` and its rewritten triggers. `army_count_k` and
`noret_all` are bookkeeping corrections and neutral (-0.5 at 4 seeds); adopt them with the rule. No default
was flipped here.

## Why the replacement still costs Cannae (traced)

Under the committed-line rule the Roman army breaks at about 08:15 (seed 1; 07:48 without `army_commit_k`).
The sources put the break during the destruction, after 08:30, and the old 0.97 kept it from ever happening.
`BSIM_DEBUG_ARMY=cmd`, seed 1, `army_commit_k`, at 07:30 (t = 3600) shows the lost-or-fleeing share by command:

| command | lost or fleeing / committed (value-weighted) |
|---|---|
| velites | 438 / 1,811 |
| Roman horse, right | 517 / 849 |
| legions, right | 754 / 7,541 |
| legions, centre | 1,529 / 8,641 |
| legions, left | 1,010 / 7,541 |
| allied horse | 268 / 1,195 |

Most of the share is legionary maniples in flight in the first 40 minutes of contact: 39 maniple routs before
07:45 in seed 1, while the sources have the legions driving the crescent back. `BSIM_DEBUG_MOR` on one of them
(Hastati C 8) shows the cause. Cohesion falls from 1.0 to 0 in ten minutes of contact through the push term
(push drain 0.08/min at push 0.81). Then the morale goes, with 3% losses. That is the push collapse the JB report
named (`support_push_k` halves the early routs, 39 to 25, but the break only moves to 08:16). Even the old rule
sees 97% of the Roman army lost or fleeing by 09:19. The 0.97 only kept the bodies from a general retreat so
they could be killed in place. So the Cannae loss is a combat fault (push and cohesion in a frontal melee) that
the hand-set fraction hid, not a fault of the army rule. It belongs to the melee owner. A second missing
mechanism is an enclosed army's retreat. A mass whose way out is closed (the `blocked` test of
`surrender_phase`) should not be handed a withdraw it cannot make. This was not built, because the Roman break
comes before the encirclement closes.

Pharsalus under the army rule on today's melee: Caesar's killed stay within the sources (seed 1: 736 against
200-1,200). The 2,800-4,300 of the JB report came from JB's lethal melee. The Pompeian army breaks at 07:52 at
29% lost or fleeing: with Pompey gone, the old 0.50 was in effect 0.30. Under the rule Caesar's army also
breaks in some seeds (`cae_wins` 3/4 to 1/4 at 4 seeds), which is the frontal exchange the casualty-asymmetry
work addresses.

## The contact keyframes the coordinator flagged (main 292a7a2, local, 2-4 seeds)

| battle | miss | cause | trigger or compensation? |
|---|---|---|---|
| Cannae | the Libyans never strike the flanks | dead trigger (centre fatigue > 0.5, pocket zone owned by the Romans) | **yes, fixed** under `sourced_k`: Roman bodies within 250 m of the Libyan block (Polybius 3.115.8-9). Both wings now strike in every run, at 07:03-07:05 instead of 08:15, because first infantry contact is itself 36 min early (06:54 against 07:30), and the Roman wing maniples are deployed straight in front of the Libyan blocks. A 150 m trigger leaves the west wing out in some seeds; the 250 m reading is kept. |
| Cannae | Hasdrubal reaches the legions' rear at 07:40-07:58, not about 08:30 | `routed rom_cav_l 0.5` fired on casualties | **yes**: with `routed_k` and `sourced_k`, 08:13-08:28 (k_hasdrubal_rear closeness 0.18 to 0.42-0.53) |
| Hastings | the English break at 10:51-11:28, not at dusk | not the 0.85. Under the default `x_chief 0`, `chief_of` takes the first leader listed, Earl Gyrth. His death at 10:27 drops the "chief's" resolve to 0.6 and the effective break from 0.95 to 0.51, and the army breaks at 49% (seed 1). With `x_chief 2` (Harold) the fyrd still collapses: 80% lost or fleeing by 10:39 in seed 2 | a known chief-identification fault (morale audit) plus the early fyrd collapse under archery and assault (combat_realism_report.md 1); the hand-set 0.85 was holding back a collapse that is genuinely early |
| Zama | the veterans engage at 07:43, the Roman horse never reaches their rear | the veterans' fight follows `routed car_second 0.5` with no pause; the returning horse is a missing command mechanism (morale_mechanisms_report.md) | partly: with `routed_k` and `sourced_k` the veterans engage at 08:03 (expected 08:45). Polybius 15.14.1-5 puts the carrying off of the wounded and the re-forming of the lines in between, and the engine has no condition for "after it has re-formed". The cavalry return is out of scope. |
| Leuctra | the column meets the Spartiates at 13:52 or never | the column's attack is ordered at 13:00 with no condition | **no**: movement or contact (2 seeds: no contact at all in 13:00-16:00) |

## Handed on (outside this work's areas)

- **command.rs: `enemy_near` measures from the command centroid** to an enemy body's centre. Cowpens [7]
  (Howard's line, 70 m) and Austerlitz [36] (d'Hautpoul, 600 m) never fire. It should be the nearest
  distance between the command's bodies and the enemy's, the way perception measures it.
- **Fire: the Agincourt wedges never run out of arrows** (40-50% left at the end), so the sourced
  "when their arrows were spent" trigger is dead.
- **Melee: the frontal push and cohesion collapse** of Roman maniples at Cannae (above). It is the largest
  single cost of retiring `army_break`.
- **Morale/command: `chief_of` under `x_chief 0`** names the first listed subordinate as commander-in-chief
  (Hastings: Gyrth). `x_chief 2` already fixes it.
- **Not built: a "withdrawing" condition** for Cowpens [3]. The militia retired by plan, so under `routed_k`
  the dragoons' trigger may never fire.
