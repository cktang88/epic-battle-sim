# Cynoscephalae circumstances as sourced inputs

Scenario: `scenarios/cynoscephalae.json`. Brief: battle circumstances (state of the troops, conditions,
formations) as sourced inputs, the outcome left to emerge. Data only; no engine change.

Sources read this session: Polybius 18.20-27 (Paton, LacusCurtius) [V]; Livy 33.3, 33.4, 33.7, 33.8, 33.9,
33.10 (Roberts, Perseus) [V]. [V] = read this session; [S] = secondary; [C] = estimate.

## Circumstances found and how each stands

| # | Circumstance | Source | In the scenario before | Action |
|---|---|---|---|---|
| 1 | Night thunderstorm and rain, then a dense morning mist | Polybius 18.20.7 [V]; Livy 33.7.1-3 [V] | `ground_wet` 0.5 [C]; fog 40 m at 08:30, 50 m at 09:30, 1,500 m at 10:30 | ground kept; **fog removed** (below) |
| 2 | The mist had cleared before the main battle | Polybius 18.22.2 'as the mist was beginning to clear' (before Philip reinforces the covering force), 18.23.2 the enemy 'now in full view' when Flamininus addresses his line [V]; Livy 33.7.9 'the fog had now cleared away' before Philip decides on battle [V]; Livy 33.10.1-2 Philip from the hilltop sees his left's flight and 'the Roman standards and arms flashing on all the hills' [V] | fog of 40-50 m through the first hour of the battle (08:30-09:30), the P0 mist of the conduct doc carried into P2-P4 | **`fog: []`** with a `circ_note` in `weather`; description updated |
| 3 | Philip's left still coming up in column, on broken ground | Polybius 18.24.7, 18.25.3, 18.25.6-7 [V]; Livy 33.9.3-5 [V] | encoded: `march` formation, rocky crest x 2600-6900, rest 0.5 | none |
| 4 | Left 'having no one to give them orders' | Polybius 18.25.6 [V]; Livy 33.8.8 has Nicanor ordered to bring them on [V] | Nicanor commands `mac_left` with [C] traits (skill 0.4, initiative 0.3) | not changed: removing the leader would break the command's script entries, and the left already breaks in every seed |
| 5 | Right doubled in depth, closed to the right; light troops on the flank | Polybius 18.24.8-9 [V]; Livy 33.8.13-14 [V] | encoded (32 deep, peltasts 16) | none |
| 6 | Livy's order to the phalangites to lay aside their spears for swords | Livy 33.8.13 [V] | not encoded (sarissas kept) | kept out: Polybius 18.24.9 [V] has the same order as 'lower their spears and charge', and 18.25.2 credits the arms with the advantage; Livy's sword order reads as a misrendering of Polybius |
| 7 | The covering forces (Macedonian light troops, mercenaries, Leon's and Heraclides' horse; the Roman velites and Aetolians) had fought since early morning and the Macedonians were giving way and being cut down when Philip received them on his right | Polybius 18.21-22, 18.24.4-8 [V]; Livy 33.7.5-13, 33.8.10-13 [V] | not encoded | not encoded: no source gives the duration or losses; a starting fatigue or morale would be a guess (the melee physiology recovers W' in minutes, so only a long-run store would carry over, and nothing sizes it) |
| 8 | Aetolian cavalry the best in Greece at that time | Polybius 18.22.4-5 [V]; Livy 33.7.13 [V] | Aetolian horse are library `greek_cav` at the brigade's experience 0.5 | not encoded: the sources give a ranking, not a quantity; there is no library value for 'better than other Greek horse' |
| 9 | Philip's levy included sixteen-year-olds and recalled time-served men, but drilled daily at Dium; the phalanx 'the flower' of the kingdom | Livy 33.3.4-5, 33.4.4 [V] | army experience 0.55, right 0.62, left 0.5 | not changed: the sources pull both ways and give no proportion |
| 10 | A part of Philip's army was out foraging | Polybius 18.22.1 'a fair number' [V]; Livy 33.7.8 [V] | strengths [B] totals | not changed: no number |
| 11 | Roman elephants in front of the right | Polybius 18.23.7, 18.25.5 [V]; Livy 33.8.3, 33.9.6 [V] | encoded (8 beasts, experience 0.4 [C]) | not changed: no source for their number or training |
| 12 | Tribune with not more than twenty maniples | Polybius 18.26.2 [V]; Livy 33.9.8 [V] | encoded (20 maniples) | none |
| 13 | Surrender by raising sarissas | Polybius 18.26.10 [V]; Livy 33.10.3-5 [V] | engine surrender of cut-off spent bodies | none (an event, not an input) |

## The change

`weather.fog` from `[[0,40],[1,50],[2,1500]]` to `[]` (no fog at 08:30 and after). The removed values were a
[C] estimate (conduct doc 3 and 9.4: 'visibility under 50 m for the early phase'). Both narratives put the
mist in the morning's outpost fight and say it had cleared before the armies were led out: Polybius 18.22.2
and 18.23.2, Livy 33.7.9. The scenario starts at 08:30 with Philip's right already on the crest and the Roman
left advancing (P1-P2), so the battle it plays was fought in clear air.

Ground wetness 0.5 is kept, still [C]: the night's 'violent thunderstorm accompanied by rain' (18.20.7) is
attested, its effect on the ground is not quantified.

## Results

`battlesim eval scenarios/cynoscephalae.json --runs 16`, same binary, rebased on d19465c (wall_walk_k):

| | 16 seeds before | 16 seeds after |
|---|---|---|
| battle fidelity | 74.0 | 74.0 |
| winners | rom 16 | rom 16 |
| Macedonian army breaks (median) | 09:57 | 09:55 (expected 10:30-12:30) |
| tribune falls on the rear (k_tribune_rear) | 31% | 12.5% |
| Macedonian killed share (band 0.25-0.36) | 0.280 | 0.454 |
| Macedonian captured share (>= 0.193) | 0.100 | 0.165 |
| Roman killed share (band 0.019-0.032) | 0.048 | 0.027 |
| Macedonian loss incl. fugitives p50 | 43.8% | 96.8% |

Before the rebase (eba7846): 16 seeds 74.6 -> 74.1, 8 seeds 74.8 -> 74.6, same pattern. `battlesim inv` seeds 1-4: all 0. Realism audit (seeds 1-2, 60 s snaps):
face3 5.88 -> 4.63, holes 1.71 -> 1.07, idle_off 1.48 -> 1.60, drift_idle 0.

With clear air the Roman pursuit sees the fugitives from further off, so more Macedonians are cut down or
taken: captures move into band, Roman dead into band, Macedonian dead further above it. The early collapse
(09:55 against 10:30-12:30) is unchanged and is not a missing circumstance. In every seed looked at
(seed 1 timeline), the east end of Philip's right (phalanx bodies 10-12, 'pike front entered through its
gaps') breaks at 09:10-09:25 under the Ala sinistra overlapping its open left flank, and the left's rout
(09:22-09:48) then takes the army past its break share before the tribune's order (09:47) can bring the
maniples round. The sources have the right winning on its whole front until the rear attack (Polybius
18.25.2, 18.26.3-4; Livy 33.9.3). The missing pieces are the Macedonian centre 'standing and looking on'
(Livy 33.9.4; Polybius 18.25.3, 'those next to the force actually engaged were still at a distance'), which
the map leaves as a 670 m gap between the right (x 2046) and the mercenaries (x 2715), and the phalanx's
gaps on ground the map does not mark as broken. Both are geometry or engine questions, not inputs.

## Still missing

- The covering forces' state after hours of outpost fighting (7 above): needs a source for duration or
  losses.
- Aetolian horse quality (8): a ranking only.
- The idle Macedonian centre and the right's open east flank (geometry, deployment).
- The Aetolian infantry strength: Livy 33.3.9 gives 600 foot and 400 horse [V], Plutarch Flam. 7 6,000 foot
  [S]; the scenario has 7,000 Aetolian foot and 1,200 Athamanians (Livy 33.3.10 [V]). Not a circumstance;
  recorded for the strength review.

## Phase-by-phase pass (dp_, 2026-12-02)

### 1. Aetolian foot 7,000 -> 6,000 (landed first, data only)

Livy 33.3.9 in the Latin text reads 'Phaenea duce sex milia peditum cum equitibus quadringentis uenerunt' (The Latin
Library [V]): 6,000 foot and 400 horse. Plutarch *Flam.* 7.2 agrees: 'six thousand infantry and four hundred
cavalry were furnished by the Aetolians' (LacusCurtius, Perrin [V]). The 'six hundred' recorded above comes from
the Roberts English translation on Perseus, which mistranslates *sex milia*. It is not the text. The scenario had
14 × 500 = 7,000 Aetolian foot, a figure no source gives. Now 12 × 500 = 6,000, in two lines of six, with the east
end kept beside the Athamanians. The 400 horse and Amynander's 1,200 Athamanians (Livy 33.3.10 'ducentis et
mille') are unchanged.

| 16 seeds (1-16) | before | after |
|---|---|---|
| historical fidelity score | 69.9 | 68.8 |
| battle fidelity | 77.9 | 76.7 |
| winners | rom 16 | rom 15, mac 1 |
| Macedonian loss p50 | 96.8% | 79.6% |

The drop is within noise for one battle at 16 seeds. `battlesim inv` seeds 1-4: 0 on every count.

### 2. Phase table and the deployment geometry (the centre, the mercenaries)

History, by phase. Times follow the scenario's 08:30 start and the conduct doc's [C] durations; the sequence is
from the sources.

| Phase | History | Sim before (base 1d3d704, 16 seeds) | Sim after (this change, 16 seeds) |
|---|---|---|---|
| P1 08:30-08:50 Philip forms the right on the crest and receives the covering force on its right wing; light troops on the flank | Polyb. 18.24.1-9 [V]: 'placed them all, both foot and horse, on his right wing' (24.8), right doubled in depth and closed to the right | Right on the crest (`cyn_d0830_mac_right` 0.98). **The mercenary hoplites stood at x 2715-2885, 700 m east of the right and in front of the left's line of march (no source)** | Mercenaries beside the peltasts at x 1500-1670 and charge with the right |
| P2 08:50-09:30 the right charges downhill; Roman left loses ground, 'some fallen, the rest slowly retiring' | Polyb. 18.25.2-4 [V]; Livy 33.9.1 [V] | Contact 08:40 (`k_right_charge` 0.81); Roman left pushed (`right_pushes` 100%). Legio II's maniples rout one by one from 08:56 to 09:48, not 'slowly retiring' | the same; Roman left breaks in the same way (`cyn_d0900_rom_left` 0.68 -> 0.54) |
| P2' the centre | Livy 33.9.4 [V, Latin]: the centre stood and looked on ('media acies ... spectatrix'); Polyb. 18.25.3 [V]: 'those next to the force actually engaged were still at a distance from the enemy' | **First divergence (geometry).** No centre: the head and tail of Nicanor's column both marched on (3300, 2100), and the right's east flank (x 2046) stood open over 670 m of crest with only the misplaced mercenaries in it. Ala sinistra lapped round it and broke phalanx bodies 10-12 from 09:10 | The head of the column (16 of 38 syntagmata, the scenario's own split) forms on the right's left at x 2052-2375 and stands. The right's east end now breaks at 09:49-10:02 (seed 1), after the left's rout |
| P3 09:10-10:00 Flamininus and the elephants break the left on the crest in column | Polyb. 18.25.5-7; Livy 33.9.3-6 [V] | `k_rright_left` 0.90; `left_routs` 100% (median 10:09) | 0.89; 100% (median 09:55); `cyn_d0930_mac_left` 0.62 -> 0.71 |
| P4 ~10:15 the tribune with twenty maniples falls on the right's rear | Polyb. 18.26.1-4; Livy 33.9.8 'breui circuitu' [V, Latin] | `tribune_rear` 12.5%, `k_tribune_rear` 0%: the army broke (median 10:16) before the tribune's condition, or he declined the order | `tribune_rear` 62.5%, `k_tribune_rear` 18.8% |
| P5 the right surrenders, the army breaks 10:30-12:30 | Polyb. 18.26.9-12, 27.6 | `mac_breaks` 6.2% in window (median 10:16) | 31.2% (median 10:25) |

Totals, 16 seeds: historical fidelity score 68.8 -> 69.9, battle fidelity 76.7 -> 78.3, winners rom 15 / mac 1 ->
rom 14 / mac 2. Macedonian loss p50 79.6% -> 88.0%. Roman loss p50 9.0% -> 13.2%. Roman dead median 0.041 -> 0.068
(sourced band 0.019-0.032): with the mercenaries in its line, the right wins its sector harder. In two seeds the
whole Roman army now breaks (Roman loss p90 87%). `battlesim inv` seeds 1-4: 0 on every count. Data only.

Encoding: `mac_centre` is a new wing command holding the head (`mac_left_a`), with a move order to its line beside
the right and no attack order; `mac_merc` is now a direct child of `macedon` with the right's attack order. The tail
(`mac_left_b`) keeps Nicanor's orders and the [D] point (3300, 2100). The grading keyframes for `mac_left` now
measure the tail alone, which is the column both sources describe.

Still open after this change:
- **P2: the Roman left routs maniple by maniple** (08:56-09:48 in seed 1). Polybius has it giving ground in order with
  some dead. This is the same low-loss collapse that drives the early routs at Cannae and Pharsalus, and it is owned
  by the cohesion agent.
- **Roman dead are too high** (0.068 against 0.019-0.032), for the same reason.
- **The tribune fires late or declines** (`k_tribune_rear` 18.8%): the discretionary-order judgement is command logic.
- **The Roman elephants rout at 09:24-09:28** (seed 1) against the left. Polybius 18.25.7 has the elephants alone
  break the left. Recorded for the elephant owner.
