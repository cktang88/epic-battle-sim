# Hydaspes: battle circumstances as sourced inputs (cz_, 2026-12-02)

Base: origin/main 91f0c90 (ground_rest_k and first_break_k already adopted). Before: battle fidelity 71.9 at 16
seeds, Macedonian wins 13 of 16. The Indian wins (seeds 2, 4, 15) were all the same story: the elephants and the
Indian foot came into the Macedonian phalanx at about 08:50, the taxeis lost their order (a rampaging elephant
body drains 0.06 cohesion per tick from whatever it touches) and were then entered through their gaps (pike_gap)
by Indian foot, broke at 09:00-09:05 with almost no dead, and the army break followed.

## Circumstances found

[V] = read in this session; [S] = secondary or not re-read.

| # | Circumstance | Source | Was it encoded? | Now |
|---|---|---|---|---|
| 1 | Porus drew up on ground with "no clay, but on account of the sand the ground was all level and hard, and thus fit for the advance and retreat of horses" | Arrian 5.15.4 [V] (Chinnock, Wikisource) | **No, the opposite.** The Indian position (rect y 2150-2850) was `plough`, mud_sens 1.0, the softest ground in the library: horse cost 1.35 x (1 + 0.75 x 1.0 x 0.9) = 2.26 under ground_wet 0.75, foot 1.25, elephants 2.06. The grading doc already said "the firm sandy plain, which the map marks as plough" | New terrain `firm_sand` (common.json, appended last so no other battle's terrain indices move): foot/horse/wheeled 1.0 ("level and hard"), eta 1.1 (Pandolf dirt, as TerrainDef.eta), sink 0 (hard, not loose), mud_sens 0.1 (beach sand's: sand does not turn to clay mud), disorder 0 |
| 2 | Chariots useless in the clay / stuck almost immobile in mire and pools; on slippery ground they threw their drivers, horses dragged them into pools and the river | Arrian 5.15.2 [V] (Ptolemy: "heavy and slow in the retreat, and useless in the action itself on account of the clayey ground"); Curtius 8.14.4, 8.14.7-8 [V, Latin, LacusCurtius]: "gravesque et propemodum inmobiles currus inluvie ac voraginibus haerebant" | Partly. `move_cost` gave chariots the horse's mud factor (0.9): a chariot was as fast as a horseman in mud | **Engine switch `chariot_wheel_k`** (terrain.rs move_cost): a chariot's weight rides on its wheels, so it takes the wheeled carriage's existing mud factor (1.4, the Artillery/Engine value already in move_cost; its own source is not given in the code) instead of the horse's 0.9. Reuses the env wetness and terrain mud_sens. On grass under ground_wet 0.75: chariot cost 1.34 -> 1.53. The thrown drivers (8.14.7) are not modelled |
| 3 | The Indian bow could not be drawn on the slippery ground | Curtius 8.14.19 [V] | Yes: `ground_rest_k` (adopted) | unchanged. Note the source conflict with #1: Arrian calls Porus' ground hard sand; Curtius calls it slippery. ground_rest_k reads the env wetness, not the ground under the archer |
| 4 | Night of storm and crossing; the cavalry fought on landing | Arrian 5.12.3-5.13 [V] | Yes: crossing-party rest 0.45 | unchanged |
| 5 | The phalanx rested before it was led in: Alexander would not "hand over his men exhausted with fatigue and out of breath, to the barbarians who were fresh and untired" | Arrian 5.16.1 [V] | Yes: phalanx rest 0.8 and the hold order | unchanged |
| 6 | Indians "fresh and untired" (5.16.1) but had marched up and down the bank on many nights after Alexander's feints | Arrian 5.16.1 [V], 5.10 [S] | Indian rest 0.6-0.7 | unchanged (consistent) |
| 7 | Elephants slow ("tardum et paene inmobile animal", could not match the horses); their trumpeting disordered horse and foot and the Macedonians looked for a place to flee; Agrianians and Thracians showered beasts and drivers; axes and copides on feet and trunks; beasts spent by wounds trampled their own | Curtius 8.14.18, 23-30 [V, Latin]; Arrian 5.17 [V] | Elephant speed, terror, rampage and missile targeting exist in the engine; axes on the feet are not modelled | not changed |
| 8 | Curtius 8.13.6 elephant count | Thayer (Vogel) prints "CLXXX et V" (185) | the scenario carries 85 as Curtius' figure [S] | not changed; recorded in conduct/hydaspes.md |

## Results (Hydaspes, `battlesim eval`, 16 seeds)

| | battle fidelity | winners | Mac loss p50 | Ind loss p50 | phalanx_holds | losses aspect | contact aspect |
|---|---|---|---|---|---|---|---|
| before (plough) | 71.9 | mac 13, ind 3 | 7.3% | 77.4% | 0.75 | 71.8 | 53.1 |
| firm_sand only | 72.0 | mac 15, ind 1 | 3.6% | 81.6% | 0.88 | 86.1 | 35.6 |
| firm_sand + chariot_wheel_k | **73.8** | **mac 16** | 6.7% | 86.2% | | 90.0 | 38.1 |

8 seeds: 70.4 (mac 6, ind 2) -> 74.4 (firm_sand alone, mac 8).

Key checkpoints, before -> after (16 seeds): mac_win 0.91 -> 1.00; phalanx_holds 0.75 -> 0.88 (firm_sand); losses
86% of the aspect now passes. Costs: k_phalanx_waits 0.83 -> 0.34 and k_coenus_rear 0.72 -> 0.27. On firm ground
the Indian right-wing chariots and horse that Porus sends across to his left (scripted at 08:10, "leaving his right
open") ride across fast in front of the resting phalanx and run onto its pikes (seed 1: 08:27, 08:29 charge_refused
on Phalanx taxis 2), so the phalanx is in contact before the Indian horse is disordered, and the right-wing horse
is no longer where Coenus is told to follow it. That is the scripted cross-field march meeting an obstacle the
plough used to keep it from reaching in time; it is not a circumstance and is left for the scenario owner.

## Gate

- `chariot_wheel_k` touches only chariots on wet ground. Only Gaugamela (scythed chariots, ground_wet 0, no rain)
  and Hydaspes field chariots; Gaugamela seeds 1-4 are byte-identical with the switch on and off, and the other 13
  battles have no chariot units, so the summed A/B delta is Hydaspes' alone (+1.8 at 16 seeds; threshold 40/20).
- `firm_sand` is appended at the end of the terrain list: Gaugamela, Agincourt and Waterloo seed 1 runs are
  byte-identical to origin/main.
- `battlesim inv` Hydaspes seeds 1-4: 0 on every count (friend_ovl, enemy_in, fug_in, cap_viol, leader_viol,
  friend_xcross, friend_stuck, initial_ovl).
- Realism audit, Hydaspes seeds 1-4 (snap every 60 s), before -> after: overlap 0 -> 0, drift_idle 0 -> 0,
  rout_thru 0.01 -> 0, face3 0.86 -> 0.86, holes 0.35 -> 0.41, idle_off 0.11 -> 0.45, spread 18.8 -> 26.1
  (informational: more Indian bodies stand idle on the field after their wing is beaten).
- `cargo test --release`: passes.

## Still missing

- Chariots throwing their drivers on slippery ground at speed (Curtius 8.14.7) and horses bolting into the pools.
- Axes and copides at the elephants' feet (Curtius 8.14.28-29): elephants are worn down only by missiles and melee.
- The rampage cohesion drain (combat.rs rampage_phase: 0.03 per second off any body a rampaging elephant body
  touches, a bare constant) is what takes the phalanx's order in the remaining bad runs; it is not sourced.
- The source conflict between Arrian 5.15.4 (hard sand) and Curtius 8.14.4/19 (slippery plains) is unresolved;
  the map follows Arrian for the ground, ground_rest_k follows Curtius for the bow.
