# Interpenetration: formed friends no longer walk, pivot or fight through each other

Switch: `line_room_k = 2` (the existing geometry switch, extended; default stays 0), used with `press_k = 1` (the existing compression switch, unchanged). No new tuning switch and no new constant. Code: movement.rs (`give_way`, `holds_ground`, `passing_lines`, route-round in `movement_phase`, `clear_step_nb`), command.rs (`relieve_lines`: relief at the commander's order), combat.rs (`overhang_wrap`, cavalry recoil), geom.rs (`Obb::gap_axis`), scenario.rs/sim.rs (a `friendly_overlap` checkpoint). With `line_room_k` at 0 or 1, the output is byte-identical to main. I checked this on Zama, Cannae, Marathon, Pydna and Leuctra at seed 1 with `{}`, JB and `{line_room_k:1, press_k:1}`.

JB = `{"contact_face_k":3,"flank_once_k":1,"melee_mult":6,"melee_kill_k":1,"standoff_k":1,"steel_k":0.05,"cav_cav_k":0.4,"melee_class_k":1,"flight_physio_k":1,"pursuit_enc_k":1,"impact_once_k":1,"push_once_k":1,"mor_cap_fix":1,"mor_relax":1,"army_news":1,"x_chief":2,"reserve_shock":1,"fire_harm":1,"fat_target":1,"army_rule":1,"news_vis":1,"line_face_k":1,"line_charge_k":1}`. "r2" below = `{"line_room_k":2,"press_k":1}`.

## Recommendation
- **Do not flip `line_room_k` to 2 yet.** Keep it and `press_k` at 0. Adopt them together only once the battle-specific losses on the JB base (below) are traced.
  - The geometry is done: friendly overlap falls 627 → 22 per snapshot on the defaults and 493 → 24 on JB, and X-crossings fall 222 → 6 and 145 → 6 (table below, current main with deploy_k and arrive_inside_k on). All four micro tests pass on both bases (the crush test in 7 of 8 runs on defaults).
  - On the current defaults the switch is a wash: −6.7 at 8 seeds, UNCLEAR (threshold ±17).
  - On JB it is clearly WORSE: −62.6 at 4 seeds (threshold ±24), with Agincourt −18.4, Hydaspes −17.7, Pharsalus −13.1 and Zama −11.3.
- **The rule that keeps both "no interpenetration" and the crowding losses is a split, not one new term:**
  - geometry stops overlap (line_room_k 2);
  - every consequence of being blocked goes into press_k's existing state: packing, lost weapon use, no step back, crush;
  - the work the stacked rear bodies did is restored by the passage of lines (relief at the commander's order) and by going round through intervals.
  - It recovers most of line_room_k 1's cost on the defaults (−58.7 → −6.7) and part of it on JB (−65.4 → −62.6 at 4 seeds; r2b reached −51.1). The JB losses are cavalry and ordered-mass dynamics that stacking produced (see "missing").
- **spawn_fit_k and slot_width_k (deploy agent):**
  - The base `{spawn_fit_k:1, slot_width_k:1}` plus r2 scores −22.6 at 4 seeds against that base, UNCLEAR.
  - r2 recovers the battles spawn fit had cost: Thermopylae +7.3, Leuctra +12.9, Agincourt +8.9.
  - It loses Hydaspes −14.4, Cynoscephalae −10.6 and Hastings −7.5.
  - So compression does replace the depth that stacked deployment stood in for in the phalanx and hoplite battles. It does not yet replace it for the elephant and cavalry battles.
- **Nothing to flip now.** The switch stays off; the code is landed so that the JB-specific mechanisms below can be added on top of it.

## Root cause
Bodies were stacking because nothing stopped a formed body from standing on a formed friend's ground. line_room_k 1 had already fixed most of that: the step into a friend, the melee exemption from separation, the push and step-back into supports, and the pivot into a neighbour. It still left the cases below. It also took away the work that stacked bodies had been doing (the rear lines fighting on the same ground), and nothing replaced it. Measured with `scripts/analysis/realism_audit.py` and with a helper that splits overlap inherited from deployment from overlap created in play:

1. **Halted bodies never separated.** `separate()` ran only for bodies on the move. Two bodies that ended up overlapping while halted stayed that way for hours, e.g. the recalled hastati at Zama, who were exempt as `Withdraw` until they stopped on each other. Its push was also a fixed 0.75 m a tick, with no physical basis.
2. **Every withdrawal was a passage of lines.** Any `Withdraw` body (a recoil, a retreat in order, a feint) walked through friends, and friends walked through it.
3. **The "running into it" test used the friend's centre.** A body sliding along a turned or long friend, whose centre lies behind its heading, entered the friend's ground.
4. **A body held behind a friend only stopped.** Reserves sent in and the second line could not reach the fight. Under defaults they had stacked into the front line, adding fighting men. Under line_room_k 1 they stood idle. This is the Pharsalus −15 to −25 and the Zama −8 to −10 of the earlier reports.
5. **The overhang wrap ignored friends.** Overhanging files curled round the enemy flank into ground where a friend of their own already stood.
6. **The cavalry recoil** jumped 10 m back with `pos +=`, into its own supports.

## Mechanism (line_room_k = 2; all of level 1, plus)
- **Give way (`give_way`).** A formed foot or horse body that stands on a formed friend's ground steps out along the shortest way out (the minimum translation axis of the two boxes, `Obb::gap_axis`) to the 0.5 m contact clearance that `clear_step` keeps.
  - A body locked in hand contact does not give way to one that is free (Polybius 18.30.4, the engaged phalanx cannot move off); the free one moves. Two free or two locked bodies share the overlap.
  - It moves at no more than its own walk (`ut.walk`, a sourced speed), and only as far as nothing else is in the way (`clear_step`).
  - It applies at rest as well as on the move, and replaces `separate`'s 0.75 m/tick push for formed bodies (fugitives still barge through friends and disorder them).
  - A body at rest in Hold keeps the ground it was moved to, as a body driven back does (combat.rs push).
- **Going round (oblique step).** A body held up by a formed friend tries the oblique at ±22.5° and ±45°. The 45° is the drill limit, the "body turned 45 degrees" of line_dressing.md. It takes the one that gains most ground toward its destination, without wheeling.
  - Whether a way exists is pure footprint geometry. A body passes through an interval wide enough for its front (the quincunx, intervals about a maniple's front, Polybius 15.9.7, line_relief.md 10-20 m; battalion intervals of 8 toises = 15.6 m, Règlement 1791 Titre I, drill_manuals_1791_1792.md 2.2; 20 paces, Steuben 1779, march_and_deployment.md) or goes round the end of the friend's line.
  - Closed intervals (a phalanx; Cannae, Polybius 3.113.3) leave no way, and the body halts in support.
  - I tried gating the oblique by discipline (only the share of men who keep their order take it; r2f). It restored Agincourt on JB but cost the defaults 39 points, so it is not in the landed code (see the history).
- **Footprint blocking.** Any step that would itself carry the footprint into a formed friend's footprint is stopped at contact, even when the friend's centre is behind the mover.
  - Exception: shooters standing to fire before an advancing line, who fall back through it as the velites did through the lanes (Polybius 15.9.9). Without the exception the Norman foot could not get past its archers at Hastings (−25).
- **Passage of lines only by relief.** At level 2 only a body relieved in the passage of lines (`relief_back`), whose files pass through the open files and intervals of the line behind (Livy 8.8.9 "in intervalla ordinum"; Polybius 18.30.6-8, three feet between men), or a body leaving the field, goes through friends' ground. Every other withdrawal goes round, like any march.
- **Relief at the commander's order (`relieve_lines`).** A fresh body sent to attack the enemy that a friend of a relief doctrine is fighting takes the friend's place by the passage of lines in the next lull, when it is held up close behind the friend:
  - BC 3.94: "Caesar ordered the third line … to advance. So, as they had come up fresh and vigorous in place of the exhausted troops".
  - BC 1.45: "the unexhausted were always taking the place of the exhausted".
  - Sabin JRS 2000 p. 15-16: the second line moving "up … into the intervals … to take over the burden of the combat".
  - The order is already given, so there is no "cannot win" test and no extra latency. The gates are the same as for doctrinal relief: in a lull, through the intervals in time, and only if the fresh body would fight that enemy better.
- **Pivots and wraps limited by flank friends.**
  - `friend_turn_clear` (level 1) already refuses a turn whose footprint would cut into a friend, so a block hemmed in on both sides cannot turn.
  - New: the overhanging files of `overhang_wrap` cannot curl into a wrap zone (beside the enemy flank, to its depth) that a formed friend holds.
- **Cavalry recoil** stops at its supports (`room_step`).

**Crowding consequences are press_k's, not new terms.** When a body is blocked by friends, the pressure goes into terms that already exist; none is double counted:
- A friend pressing on a held front packs it (`packed`), at its eager share (1 − discipline). The share able to wield weapons is 1 − packed; the wounded cannot be passed back; compressive asphyxia, `Cause::Crush`.
- A push it cannot give is packing plus `cramped` disorder (push_coh_k).
- With no room behind there is no step back (`room_behind`).
- Envelopment blows pack it.

I tried one further term, `press_ranks`: the eager pressing ranks added to the held body's depth in the shove (Polybius 18.30.4). I withdrew it. It cost Agincourt on JB (−18.6 at 4 seeds), and it double-counts: depth acts "only through closed files" (`files_intact`), and the eager crowd at a body's back is not in its files.

## Audit, seed 1, `--snap-every 300`, current main fd6ae1f (per-snapshot averages)
Each cell is overlap / xcross / face_pct / rout_thru / drift. The last column is overlap created in play, i.e. excluding pairs that overlapped from deployment and never separated; deployment is the deploy agent's area.

| battle | defaults | defaults + r2 | JB | JB + r2 | in-play overlap (def → def+r2; JB → JB+r2) |
|---|---|---|---|---|---|
| agincourt | 20.0 / 4.2 / 10.2 / 0.0 / 0.2 | 0.1 / 0.0 / 17.8 / 0.0 / 0.6 | 9.7 / 3.4 / 12.3 / 0.1 / 0.1 | 0.0 / 0.0 / 26.2 / 0.1 / 0.0 | 20.0 → 0.1; 9.7 → 0.0 |
| austerlitz | 37.6 / 11.5 / 34.0 / 0.8 / 1.3 | 0.3 / 0.0 / 33.1 / 0.5 / 1.1 | 26.6 / 10.4 / 41.2 / 0.2 / 1.1 | 1.4 / 0.3 / 42.1 / 0.2 / 1.9 | 36.9 → 0.3; 25.9 → 1.4 |
| cannae | 223.0 / 61.8 / 12.2 / 0.1 / 1.0 | 5.1 / 3.8 / 12.4 / 0.2 / 1.0 | 157.2 / 32.9 / 7.8 / 0.1 / 0.1 | 0.8 / 0.1 / 18.1 / 0.0 / 0.1 | 221.4 → 4.7; 154.9 → 0.4 |
| cowpens | 1.8 / 0.6 / 10.7 / 0.2 / 0.2 | 0.1 / 0.1 / 20.2 / 0.3 / 0.3 | 0.5 / 0.2 / 26.0 / 0.2 / 0.4 | 0.0 / 0.0 / 22.4 / 0.2 / 0.5 | 1.8 → 0.1; 0.5 → 0.0 |
| cynoscephalae | 63.4 / 23.9 / 37.0 / 0.9 / 3.5 | 0.3 / 0.1 / 47.5 / 0.7 / 0.8 | 50.5 / 19.2 / 37.1 / 0.6 / 1.0 | 0.3 / 0.2 / 55.1 / 0.3 / 0.6 | 63.4 → 0.3; 50.5 → 0.3 |
| gaugamela | 13.4 / 2.1 / 21.8 / 0.4 / 0.3 | 0.2 / 0.0 / 34.8 / 0.4 / 0.4 | 19.8 / 5.2 / 40.2 / 0.8 / 0.7 | 0.5 / 0.3 / 49.2 / 0.7 / 0.8 | 12.9 → 0.2; 19.4 → 0.5 |
| hastings | 12.2 / 2.3 / 15.1 / 0.1 / 0.3 | 1.1 / 0.1 / 8.5 / 0.0 / 0.2 | 55.1 / 9.9 / 13.1 / 0.1 / 0.1 | 2.3 / 0.0 / 8.0 / 0.0 / 0.1 | 10.8 → 0.7; 53.7 → 1.9 |
| hydaspes | 4.0 / 2.3 / 25.0 / 0.1 / 0.2 | 0.4 / 0.3 / 19.6 / 0.3 / 0.4 | 3.3 / 0.6 / 36.7 / 0.3 / 0.2 | 5.3 / 4.1 / 29.3 / 0.2 / 0.1 | 3.7 → 0.4; 3.0 → 5.3 |
| leuctra | 10.4 / 5.1 / 12.9 / 0.0 / 0.1 | 0.2 / 0.0 / 20.6 / 0.0 / 0.2 | 5.4 / 1.5 / 13.6 / 0.1 / 0.1 | 0.2 / 0.0 / 35.5 / 0.1 / 0.1 | 9.8 → 0.2; 4.8 → 0.2 |
| marathon | 9.9 / 5.7 / 22.4 / 0.2 / 0.0 | 0.3 / 0.0 / 30.5 / 0.1 / 0.0 | 5.2 / 1.8 / 51.5 / 0.1 / 0.0 | 0.1 / 0.0 / 45.1 / 0.2 / 0.0 | 9.9 → 0.3; 5.2 → 0.1 |
| pharsalus | 63.8 / 41.0 / 8.1 / 0.2 / 1.0 | 2.0 / 1.3 / 9.7 / 0.1 / 1.0 | 19.7 / 6.0 / 8.3 / 0.3 / 1.4 | 0.3 / 0.2 / 11.2 / 0.1 / 0.6 | 63.8 → 2.0; 19.7 → 0.3 |
| pydna | 54.5 / 14.1 / 19.1 / 0.8 / 0.1 | 8.6 / 0.1 / 20.1 / 0.3 / 0.1 | 49.3 / 14.9 / 18.0 / 1.1 / 0.3 | 9.3 / 0.7 / 14.1 / 0.2 / 0.2 | 36.4 → 0.7; 32.7 → 2.6 |
| thermopylae | 3.3 / 1.0 / 7.4 / 0.0 / 0.1 | 0.0 / 0.0 / 26.6 / 0.0 / 0.0 | 5.9 / 1.9 / 12.2 / 0.0 / 0.1 | 0.0 / 0.0 / 10.8 / 0.0 / 0.0 | 3.2 → 0.0; 5.9 → 0.0 |
| waterloo | 24.1 / 5.6 / 19.8 / 0.2 / 1.9 | 1.7 / 0.1 / 19.9 / 0.3 / 2.2 | 22.1 / 4.2 / 16.5 / 0.1 / 1.6 | 1.6 / 0.0 / 21.9 / 0.2 / 1.4 | 19.7 → 0.5; 16.4 → 0.5 |
| zama | 85.9 / 40.4 / 11.0 / 0.4 / 0.3 | 1.7 / 0.0 / 12.1 / 0.2 / 0.4 | 62.3 / 32.7 / 19.1 / 0.7 / 1.8 | 1.4 / 0.3 / 32.8 / 0.2 / 1.1 | 84.7 → 1.5; 61.0 → 1.2 |
| **sum** | 627 / 222 / – / 4.3 / 10.6 | 22 / 6 / – / 3.5 / 8.7 | 493 / 145 / – / 4.9 / 8.9 | 24 / 6 / – / 2.7 / 7.6 | |

What the audit shows:
- **Overlap and X-crossing.**
  - Defaults: summed over the 15 battles, overlap falls from 627 to 22 and xcross from 222 to 6.
  - JB: overlap falls from 493 to 24 and xcross from 145 to 6.
  - Cannae: 223 → 5.1 (JB 157 → 0.8). Zama: 86 → 1.7. Pharsalus: 64 → 2.0. Cynoscephalae: 63 → 0.3.
- **The residuals** are mostly deployment.
  - Pydna's 8.6 is the Macedonian cavalry chain deployed on top of one another; in play it is 0.7.
  - Cannae's 5 (defaults) and Hydaspes' 5 (JB) are fugitives who rally while still mixed, and passages of lines by relief.
  - Elsewhere: cavalry regiments ordered onto one destination (Austerlitz) jam from both sides.
- **rout_thru** (fugitives inside a formed enemy) is unchanged to slightly lower: 4.3 → 3.5 on defaults, 4.9 → 2.7 on JB.
  - That is pursuers running through fleeing enemies (`clear_step`: "pursue through routers"). It is a pursuit abstraction outside this switch, so I left it.
- **drift** (Idle bodies sliding) falls: 10.6 → 8.7 on defaults, 8.9 → 7.6 on JB.
  - `give_way` slides only bodies that overlap, at a walk. Most remaining "drift" is a sampling artefact: a scripted move made between two snapshots in which the body happens to be Idle (Zama 07:15-07:17, principes close up 70 m).
- **face_pct rises in places** (Leuctra 13 → 21, Thermopylae 7 → 27, JB Agincourt 12 → 26).
  - A block hemmed in by neighbours can no longer pivot to an enemy off its front. That is the intended consequence, not a bug.
  - Idle bodies' facing toward the enemy is the deploy agent's `face_k`.

## Micro tests (scenarios/tests/interp_*.json, checkpoint `friendly_overlap`, max 0)

**Correction for the current fixture.** The table below records the original
overlap-only experiment. In the current engine the four 33 m fronts touch
after deployment. The 10 m shift is between corresponding centres. Its
per-tick check cannot establish arrival or passage through intervals. The
[passage test](../../../crates/sim/tests/pass_interval.rs) measures both
the closed deployment and one with 24 m clear intervals. The current
scenario checks the exchange and each line's final depth as well.
| test | defaults | line_room_k 1 + press | r2 | JB | JB + r2 |
|---|---|---|---|---|---|
| interp_lines_pass: two 4-maniple lines marching head on through each other, 10 m off each other's intervals | fail (4 pairs) | pass (they halt) | pass: they sidestep through the intervals and arrive 1-2 min late | fail | pass |
| interp_reserve_behind: a hoplite reserve sent in behind a fighting line | fail (7) | pass | pass | fail (6) | pass |
| interp_three_block_pivot: middle of three blocks at 1 m intervals sent at an enemy 55° off its front | fail (1) | pass | pass | fail | pass |
| interp_cannae_crush: 7 deep maniples, intervals closed, centre held, both wings wheel in | fail (3) | 75% | 75-87.5% | 50% | 100% |

Pod scores for these tests (4 seeds) are in the table below.

The residual failure in interp_cannae_crush (1-2 runs in 8) comes after the Roman army breaks. Fugitives pile up at the map edge and rally while still mixed, so two re-forming bodies overlap for a few seconds before `give_way` separates them. The encircled maniples themselves never overlap. Roman crush deaths appear (seed 1: crush 552, melee 171), and the legion breaks in every run.

## Pod A/B (scripts/runpod/podab.sh, 4 seeds, extended while unclear)
Bases are on current main (fd6ae1f: deploy_k = 1, arrive_inside_k = 1).
- defaults vs r2: real-battle sum +4.3 at 4 seeds, **−6.7 at 8 seeds (UNCLEAR, ±17)**.
- JB vs JB + r2: **−62.6 at 4 seeds (WORSE, ±24)**.
- {spawn_fit_k, slot_width_k} vs the same + r2: **−22.6 at 4 seeds (UNCLEAR)**.
- I stopped both unclear runs at those stages to finish the report.

| battle | defaults → +r2 (8 seeds) | JB → JB+r2 (4 seeds) | sf+sw → sf+sw+r2 (4 seeds) |
|---|---|---|---|
| agincourt | 80.4 → 84.4 (+4.0) | 73.0 → 54.6 (-18.4) | 75.9 → 84.8 (+8.9) |
| austerlitz | 83.2 → 86.8 (+3.6) | 84.2 → 81.4 (-2.8) | 86.1 → 88.7 (+2.6) |
| cannae | 80.0 → 78.8 (-1.1) | 77.1 → 75.5 (-1.6) | 78.6 → 72.6 (-6.0) |
| cowpens | 81.5 → 77.5 (-3.9) | 79.1 → 77.6 (-1.5) | 82.5 → 78.0 (-4.5) |
| cynoscephalae | 81.8 → 77.8 (-4.1) | 68.9 → 72.8 (+3.9) | 77.9 → 67.3 (-10.6) |
| gaugamela | 80.2 → 75.4 (-4.8) | 74.3 → 78.3 (+4.0) | 80.5 → 74.8 (-5.7) |
| hastings | 70.8 → 71.9 (+1.1) | 61.7 → 62.9 (+1.2) | 73.7 → 66.2 (-7.5) |
| hydaspes | 80.9 → 82.9 (+2.0) | 89.1 → 71.4 (-17.7) | 85.7 → 71.3 (-14.4) |
| leuctra | 56.0 → 54.2 (-1.7) | 44.7 → 47.8 (+3.1) | 48.1 → 61.0 (+12.9) |
| marathon | 72.0 → 70.9 (-1.1) | 75.1 → 74.4 (-0.7) | 70.3 → 71.7 (+1.4) |
| pharsalus | 95.2 → 95.2 (-0.1) | 78.5 → 65.4 (-13.1) | 97.6 → 95.9 (-1.7) |
| pydna | 85.0 → 88.4 (+3.4) | 80.9 → 84.3 (+3.4) | 84.5 → 89.0 (+4.5) |
| thermopylae | 77.1 → 74.2 (-2.8) | 82.1 → 75.4 (-6.7) | 69.3 → 76.6 (+7.3) |
| waterloo | 70.0 → 69.8 (-0.3) | 68.9 → 64.5 (-4.4) | 74.0 → 67.5 (-6.5) |
| zama | 84.2 → 83.3 (-0.9) | 78.7 → 67.4 (-11.3) | 85.2 → 81.9 (-3.3) |

Tests on the pod, 4 seeds, defaults → r2 / JB → JB+r2:
- interp_lines_pass: 6.2 → 100 / 6.2 → 100.
- interp_reserve_behind: 6.2 → 100 / 6.2 → 100.
- interp_three_block_pivot: 50 → 100 / 50 → 100.
- interp_cannae_crush: 49.4 → 92.5 / 81.2 → 100.
- pike_vs_horse: +11.7 / −11.7. This is the known two-break-roll bimodality from line_engagement_report.md.
- triplex_vs_deep_line: −6.2 / +6.2.
- second_front_phalanx: −7.8 / 0.


## Performance
Zama seed 1, serial, three runs each:
- main with `{}`: 4.8-5.2 s.
- r2: 4.4-4.7 s.
- JB: 5.2 s; JB + r2: 5.0 s.

There is no slowdown. The cost of `give_way` at rest is held down by checking each halted body every 4th tick (staggered), moving it its walk for the whole interval: the same rate at a quarter of the cost. Route-round reuses one neighbour query for all its directions. It searches afresh only every 4th tick, and keeps a successful oblique on the ticks between (from last tick's heading).

## History of the candidate (pod, real-battle sum, 4 seeds)
| version | vs defaults | vs JB | change |
|---|---|---|---|
| line_room_k 1 + press_k (existing) | −58.7 | −65.4 | |
| r2a: give way + route-round | – | – | cancelled (superseded) |
| r2b: + relief at the commander's order | −10.8 | −51.1 | Pharsalus vs defaults −15.2 → −2.2 |
| r2c: + wrap limit + press_ranks | – | −68.3 | press_ranks withdrawn (Agincourt −18.6) |
| r2d: − press_ranks, + footprint blocking, + passage only by relief | −43.9 | −73.0 | footprint blocking stopped the Norman foot behind its archers (Hastings −25.3) |
| r2e: + shooters let the advancing foot past | −6.3 | −59.3 | Agincourt −18.4 on JB: the French battles flowed round the van |
| r2f: oblique only for the disciplined share | −45.6 | −52.6 | reverted: Agincourt on JB back to 70.6, but Hydaspes −20.5 and Waterloo −12 on defaults |
| **final = r2e, on main fd6ae1f** | **+4.3 (4) / −6.7 (8 seeds)** | **−62.6** | rebased onto deploy_k = 1 |

## Battles still below their base, and what is missing
- **Agincourt on JB (−18.4).**
  - Under line_room_k 1 + press_k the French battles crowded on the van and press_k crushed it (72.0).
  - With route-round, the following battles slide obliquely round the van instead (local, without route-round: 66.6).
  - The drill gate (only the disciplined share takes the oblique; r2f) restored Agincourt on JB (70.6), but cost the defaults 39 points elsewhere (Hydaspes −20.5, Waterloo −12, Thermopylae −9.6), so I reverted it.
  - Missing: who goes round should depend on whether there is a flank to go round to, within the commander's frontage, not on discipline alone.
- **Hydaspes on JB (−17.7) and under spawn fit (−14.4).** The elephants and the Indian foot no longer stand in one another's ground.
  - The earlier report already named what is missing: elephants panicking into their own side (Arrian 5.17).
  - Elephants are not under line_room_k at all (Kind::Elephant). What changed is the foot around them.
- **Pharsalus on JB (−13.1).** Under JB, Pompey's fourteen squadrons stood stacked on one spot when the fourth line struck them.
  - Under r2 the squadrons are spread out pursuing, and they beat the cohorts piecemeal.
  - Missing: the consequence of crowding for horse. press_k packs foot only, so a crowded cavalry mass has no cost. Pompey's horse, massed and disordered, broke at the cohorts' charge (BC 3.93; Plut. Pomp. 71).
- **Zama on JB (−11.3).** The Carthaginian losses fall (fewer bodies fighting the same Carthaginian block).
  - Polybius 15.14: the principes and triarii "close up on both wings" to extend the front, and no relief by passage.
  - Route-round gives that extension only where the line has an open wing within reach.
- **Thermopylae (−8.7 defaults, −6.7 JB).** It was relying on several Persian bodies stacked on the Greek block's single face. That is frontage the narrows did not have.
  - Missing (as before): close-range missiles on a surrounded block that cannot reply (Hdt 7.225).
- **Residual overlap**: deployment chains (Pydna cavalry), passages of lines by relief, and fugitives who rally while still mixed. See the table notes.

## Files
- crates/sim/src/movement.rs: `give_way`, `holds_ground`, `passing_lines`, route-round, `clear_step_nb`, footprint blocking, `GW_STRIDE`.
- crates/sim/src/command.rs: relief at the commander's order in `relieve_lines`.
- crates/sim/src/combat.rs: `overhang_wrap` friend zone; cavalry recoil `room_step`.
- crates/sim/src/geom.rs: `Obb::gap_axis`.
- crates/sim/src/scenario.rs, sim.rs, world.rs: checkpoint `friendly_overlap` (`World::friendly_overlaps`, `ovl_max`).
- crates/sim/src/tuning.rs: `line_room_k` doc only (default unchanged).
- scenarios/tests/interp_lines_pass.json, interp_reserve_behind.json, interp_three_block_pivot.json, interp_cannae_crush.json.
