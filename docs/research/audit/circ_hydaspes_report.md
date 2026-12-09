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

## Deep phase-by-phase match (dh_, 2026-12-02)

Base: origin/main efe031d. Sources: Arrian 5.14-5.18 (Chinnock) as quoted [V] in this file, in
elephant_amok_report.md and in the scenario's keyframe descs (Wikisource rate-limited this session; a fetch
summary confirmed the 5.17 sequence); Curtius 8.14.18-30 [V, Latin, LacusCurtius, re-read this session].

### History as phases

| P | time | history | source |
|---|---|---|---|
| P1 | 07:00-07:30 | Porus' son with 2,000 horse and 120 chariots meets the landing and is routed | Arrian 5.14.3-5.15.2 |
| P2 | 07:00-08:00 | Porus draws up on the hard sand: elephants a plethron apart, foot close behind them ready to push into the intervals, horse and chariots on the wings. Alexander halts the horse and rests the arriving foot out of reach | Arrian 5.15.4-7, 5.16.1-2 |
| P3 | ~08:30-08:50 | Dahae horse archers, then Alexander, against the Indian left horse; Coenus sent round to follow the Indian horse | Arrian 5.16.2-4 |
| P4 | ~08:50 | The Indian horse, collected from all parts, faces both Alexander and Coenus behind it; charged while changing front, it is driven back onto the elephants "as to a friendly wall" | Arrian 5.17.1-2 |
| P5 | ~09:00 | The drivers lead the elephants out against the cavalry; the phalanx advances on the elephants. Curtius: the beasts' trumpeting disorders horse and foot, Agrianians and Thracians shower beasts and drivers, the phalanx presses | Arrian 5.17.3; Curtius 8.14.18, 23-25 |
| P6 | ~09:00-09:30 | The Indian horse rallies, charges again, is beaten again and cooped up among the beasts | Arrian 5.17.4-5 |
| P7 | 09:30-? | The beasts, hemmed in, trample friend and foe; Alexander rings the whole line with horse and the phalanx, shields locked, presses; the beasts back away "like ships backing water" | Arrian 5.17.6-7; Curtius 8.14.26-30 |
| P8 | afternoon | Flight through the gaps between Alexander's squadrons; Craterus crosses and takes over the pursuit; ~23,000 Indian dead (Arrian), ~300 Macedonian | Arrian 5.18.1-3 |

### Sim against history (16 seeds, eval medians; seed 1 run and timeline traces)

| P | before (efe031d) | after (infantry holds) | match? |
|---|---|---|---|
| P1 | son routed in 5 min, k_son contact 07:02 vs design 07:30 | same | timing [C] only |
| P2 | deployment keyframes 0.84-1.00; phalanx rests at y 1950, 700 m short | same | yes |
| P3 | horse archers 07:50, Alexander 08:10 (40-50 min before the [C] 08:40-08:50); the Indian left horse breaks before contact at 08:05 | same | early, but the times are [C] |
| P4 | the beaten Indian horse flees south 2.7 km to the map edge (seed 1: Indian cavalry (left) 1 at (875,5492) by 08:30), not onto the elephants (hyd_cavl_at_elephants 0.20); Coenus rides 5 km round the Indian right and arrives at 08:50 behind a wing that has already left (d0915_mac_coenus z 4.6) | same (0.21; Coenus z 3.9, k_coenus_rear 0.24 -> 0.50) | **first divergence** |
| P5 | elephants charge the halted phalanx 400 m out at 08:45 and are beaten in 15 min; **then the whole Indian foot line (20,000) leaves its ground and marches north 300-1,300 m, wrapping round the phalanx** (seed 1, 09:15: infantry 1 at (3035,1435), behind the phalanx) | the foot stands where it was drawn up (seed 3: identical except this order); the phalanx comes up on it | **fixed** |
| P6 | no second charge of the horse | none | open (P4) |
| P7 | an hour of open-field fighting; the phalanx is entered and a hypaspist block surrenders (seed 1, 10:07); Macedonian loss p50 12.7%, p90 37.7%; Indian wins 2 of 16 | the phalanx presses a standing line; phalanx_holds 0.88 -> 1.00; Macedonian loss p50 2.9%, p90 6.3% | closer; the crowding itself is not reproduced |
| P8 | Indian army break 09:50 median; Indian loss p50 85% | 09:30; 85% | yes |

### Fix: the Indian foot holds its ground (data)

The 08:40 script order "Indian infantry advance with the elephants" (attack `mac_phalanx` at a walk, fired when the
phalanx came within 330 m) had no citation. Arrian places the foot close behind the elephants, to push forward a
short distance into their intervals (5.15.6), and names no advance of the foot: the drivers lead the beasts out
(5.17.3) and it is the phalanx that comes up on the Indian line (5.17.3, 5.17.7). Curtius 8.14.22 [V] has Porus,
"cum paucis", gathering the scattered and going to meet the enemy with the elephants driven before his column;
that is Porus' own party, not the whole foot. The order is now `hold`. The elephants' order is unchanged.

| 16 seeds | fidelity | winners | Mac loss p50 / p90 | Ind loss p50 | phalanx_holds | d0900_ind_inf | d1000_mac_phalanx | k_phalanx_elephants | k_coenus_rear | hyd_mac_killed |
|---|---|---|---|---|---|---|---|---|---|---|
| before | 72.2 | mac 14, ind 2 | 12.7% / 37.7% | 85.3% | 0.88 | 0.40 | 0.64 | 0.70 | 0.24 | 0.028 (0.77) |
| after | **75.4** | **mac 16** | 2.9% / 6.3% | 85.3% | 1.00 | 0.55 | 0.67 | 0.37 | 0.50 | 0.006 (0.65) |

8 seeds: 74.8 -> 75.8. Aspects at 16 seeds: disposition 46.6 -> 52.0, losses 84.6 -> 89.9, event 93.0 -> 97.3,
contact 39.7 -> 38.5. The cost is k_phalanx_elephants (09:30-10:30 window): the standing line breaks at 09:30
(median) and the phalanx is out of contact for most of the window. Macedonian dead now 0.6% (about 90), under
Arrian's partial ~300.

Tested and not adopted: the elephants led against Alexander's horse instead of the phalanx (Arrian 5.17.3 "against
the cavalry"; Curtius 8.14.18): alone 73.1 at 8 seeds (ind 1); with the foot holding 75.3 vs 75.8. Both sources
also have the beasts fight the phalanx (5.17.3-6; Curtius 8.14.23-25), so the scripted target is kept.

Gate (data only): `battlesim inv` seeds 1-4 all 0. No other scenario reads hydaspes.json.

### Still open (the crowding, Arrian 5.17.2-7)

- **P4, the flight onto the elephants.** A broken body flees along its side's retreat vector, bent away from
  the nearest enemy within 300 m (movement.rs). The Indian horse is charged from the north and runs south to
  the map edge. In Arrian it was charged while facing both ways, with Coenus behind it and the river on its
  left, and fled to the nearest formed friends. Two things are missing. First, Coenus is not behind it. His
  scripted route goes 5 km round the Indian right and arrives after the right wing has crossed over. This is a
  scenario-routing question, and Arrian's direction is disputed (conduct doc). Second, there is no engine law
  for fugitives making for a nearby formed friend as shelter ("as to a friendly wall"). That would be a general
  rout-direction mechanism, and it would touch every battle's flight. Not attempted here: it needs the full gate.
- **P6, the second charge** of the rallied Indian horse is not scripted and does not arise.
- **P7, the penning.** With the foot standing, press_k can pack it only when it is struck on two faces.
  Alexander's ring of horse round the whole line (5.17.7) is not ordered; mac_alex attacks `ind_inf` from the
  flank. The beasts backing into their own foot is eleph_amok_k's lane disorder, as before.

### P4: the beaten horse makes for the elephants (dh_, landed)

`ind_cavl` now has a command refuge (the CommandSpec.refuge added for Pharsalus in 6a94009) at the west end of the
elephant line, (2050, 2700), radius 150 m:

- Arrian 5.17.2 [V]: "the Indians ... were driven to the elephants, as to a friendly wall, for refuge".
- The point is the end of the beasts' line (5.15.5), in the interval before the foot (5.15.6).
- The grading position `hyd_cavl_at_elephants` was derived from the same passage and the same line end, so it
  sits 50 m away. This is the source's place, not a value fitted to the score.

Under the refuge rule the fugitives make for the point and rally only there, which is what the horse needed to
charge again (5.17.4).

| main 2828fd5, 16 seeds | fidelity | winners | hyd_cavl_at_elephants | d0845_mac_alex | d0900_ind_inf | Indian loss p50 | Indian break |
|---|---|---|---|---|---|---|---|
| retreat bearing (old) | 75.2 | mac 16 | 0.23 (921 m off) | 0.62 | 0.56 | 73.2% | 09:50 |
| refuge at the elephants | **75.8** | mac 16 | 0.72 (136 m) | 0.74 | 0.45 | 80.0% | 09:36 |

Invariants: 0 on seeds 1-4. A right-wing refuge was also tested (both wings, 8 seeds 77.2 against 77.1 for the
left wing only). It was not kept, because Arrian's horse "collected from all parts" was beaten on the left, and
the right-wing horse's own place of flight is not stated.

**Why a general rule was not built.** The coordinator asked for a general shelter-seeking rout direction. The
sources do not support a single rule. At Hydaspes the horse fled to the elephants and was taken in among them.
At Zama the Carthaginian second line and the veterans refused the fleeing mercenaries and the first line, and
turned them away with levelled spears (Polybius 15.13.9-10). At Pharsalus the horse fled past its own
foot to the hills (BC 3.93). Where a source names the refuge, a command refuge encodes it. A general rule would
need its own source for when friends take fugitives in.

### P6 and P7: tried, not adopted (dh_, 2026-12-02)

Arrian 5.17.4 (Chinnock, Wikisource) [V] gives the cause of the second charge: the Indian horsemen, "seeing that
the infantry were engaged in the action, rallied again and advanced against the Macedonian cavalry". They were
"again repulsed towards the elephants and cooped up among them" (5.17.5). 5.17.7: "when the beasts were tired
out ... they began to retire, facing the foe like ships backing water", and "Alexander himself surrounded the
whole line with his cavalry".

**Why the horse never rallies (P6).** At its refuge by the elephants the beaten left horse recovers morale to
0.85 by 08:48 (seed 1), but it never rallies. The four bodies run for the same point, stand on each other's
ground, and `no_room` forbids a rally there. Clear ground needs no enemy within 900 m, and the Macedonian horse
stays 300-460 m off.

**What was tried.**
- `refuge_rally_k` (engine, switch): at a non-embarkation refuge the fugitives stop running and walk clear of
  friends' ground. They may rally with the enemy in sight, only not in hand contact.
- A script order: `ind_cavl` attacks `mac_alex` when `mac_phalanx` is engaged (5.17.4).
- With both, the horse rallies and is beaten again among the elephants, as in 5.17.4-5. But it rallies on
  arrival (08:08), not when the phalanx engages. It keeps Alexander's horse busy and delays the advance on the
  foot.
- Local, 16 seeds: main 78.0; entry only 77.3; entry + switch 75.0; switch only 75.4. Losers:
  `hyd_d0845_mac_alex` 0.70 -> 0.54 and `k_phalanx_elephants` 0.38 -> 0.22.
- The rally would need its own cause in the model ("seeing that the infantry were engaged"). A `rally` order kind
  exists, but it does not rally fugitives.

**Why the penning window is missed (P7).**
- Tried: Alexander's 08:40 order changed to the Indian horse at the elephants (5.17.2-5). A new order rings the
  line round the west end to the rear once 40% of the elephants give ground (5.17.7).
- Local, 16 seeds: 76.9 against 77.3 (same entry base).
- The ring fires at 09:00, because the elephants are beaten within about 15 minutes. The Indian army breaks at
  09:27-09:32 either way, before the penning window (`k_phalanx_elephants` 09:30-10:30).
- The divergence is how long the beasts hold out against the phalanx and light troops (5.17.3-6 describes a long
  fight). That is the elephant combat model, not the script.

The code is on branch dh_hyd_code (refuge_rally_k at 0, the P6 entry). Nothing changes on main.

### The elephant fight: why the beasts are beaten in ~15 minutes (dh_, eleph_crew_k, landed at 0)

Sources: Arrian 5.17.3 and 5.17.6 (Chinnock) [V]. The phalanx and light troops shot down the drivers and showered
the beasts. The beasts charged again and again; the Macedonians gave way where they were attacked and followed
up as the beasts turned. Curtius 8.14.25-30 [V] has the drivers shot down, axes at the feet and kopides at the
trunks, and the beasts at last "worn out by wounds". Diodorus 17.88.3 [V]: the beasts "no longer manageable".
Raphia (Polybius 5.86.6) [V] gives a measure of how few beasts die: Antiochus lost 5 of 102 elephants (3 on the
field, 2 of wounds), and Ptolemy 16 of 73.

**The trace** (Hydaspes seed 1, main 63eebac):
- An elephant body's men are its riders: `crew` 4 per beast, 68 for 17 beasts.
- Missiles: the hit chance is taken against the beast's 1.5 x 3.5 x 3 m box (firegeo::ELEPHANT). Then every
  telling hit is counted as a rider down, at the man-lethality rate.
- One unit of 400 Cretan archers took 1.8 riders per tick off body 4, about 40% of its riders a minute. The body
  went from 68 to 29 riders and from morale 0.84 to 0.01 in one minute, without being in contact.
- Melee: the hypaspists took about 25 riders a minute off body 3 in the same way.
- Two morale terms crashed: the loss-rate term and the shock term (fear per man).
- Separately, a whole body of 17 beasts went amok on a per-minute hazard,
  6 x (0.08 [morale < 0.35] + 2 x loss_rate + 0.002 x fear) (tactics.rs). None of these constants is sourced.

**The law, `eleph_crew_k`:**
- **Hits by presented area.** Missiles and hand blows that strike beast and riders put down only the share
  that falls on the riders (`combat.rs crew_share`). Each rider shows a seated man's upper body, 0.45 x 0.9 m,
  against the beast's box at the angle of the shot. That is 0.36 face on and 0.15 broadside. The rest wound
  the beast, which fights on.
- **Amok when the riders are down.** The body runs amok once most of its beasts have lost their riders
  (men < half of men0). This replaces the hazard.
- Beast deaths from wounds (Curtius' axes) are not modelled. The source gives no per-wound measure.

**Results.**
- Seed 1: the elephant fight runs 08:56-09:33 (it was 08:56-09:05). Bodies 1-2 hold until the army breaks.
- Local, 16 seeds, Hydaspes: 76.1 -> 77.5. `hyd_mac_killed` 0.57 -> 0.82 (Macedonian dead nearer Arrian's
  ~300). `hyd_d1000_mac_phalanx` 0.44 -> 0.62.
- Local, 8 seeds: Gaugamela 80.0 -> 81.2, Zama 79.8 -> 81.0, Cynoscephalae 76.4 -> 78.6.
- Pod A/B, 24 seeds: -0.1 (UNCLEAR). Hydaspes +0.8, Gaugamela +0.1, Zama -0.6, Cynoscephalae -0.4; the other
  battles 0.0.
- `battlesim inv`: 0 on Hydaspes, Gaugamela and Cynoscephalae seeds 1-4, and on Zama 1 and 3-6. Zama seed 2 has
  a 2-tick friend overlap: Masinissa's Numidians, a loose body, give way 15 m onto Hastati W 10. That is the
  known give-way family of loose bodies (BATTLE_TODO, press_wall_k), reached by a changed trajectory. It is
  not in the elephant code.

**Not adopted.** The pod is neutral and slightly negative on Zama, and an invariant is broken, so the switch
stays at 0. Even with the switch on, an elephant body in a sustained hand fight still loses its cohesion and
routs through the cohesion collapse (body 3: cohesion 0.65 -> 0.39 in a minute of melee, then 0). Cohesion
has another owner. Arrian has the Macedonians give ground before a charging beast (5.17.6), not hold it in a
standing fight.

### The loose give-way overlap (dh_, loose_gw_k, adopted)

`battlesim inv` on Zama seed 2 under eleph_crew_k showed a 2-tick friend overlap. Masinissa's Numidians, a
loose body of 1,000 horse 103 m wide, crowded among the Roman maniples, stepped 21 m in one tick onto Hastati
W 10, then Principes W 10. The trace (backtrace from `displace`) led to `phys.rs uncrowd`. Of its ways out of
a crowd, a way that only frees ground (no room found within 40 m) was walked for the body's whole budget,
walk·dt. The way search had stopped where the room began to shrink, which can be well short of that. The step
also had no check against formed friends at all, because `collide_len` lets loose bodies filter through.

**`loose_gw_k`:**
- A freeing step goes only as far as it frees the most ground.
- The step goes through the `clear_step` path (`movement.rs clear_step_giveway`). A formed friend the body
  is not already among is solid, as `press_wall_k` makes a friend in the press.
- It may still step among a fresh friend's ranks where its men find room when the step actually ends
  (`loose_room`, the same allowance as `ground_pair`).
- A first draft also forbade going deeper into friends already overlapped. It trapped a 146 m wide body of
  velites inside the Cannae hastati line (seed 3, 184 ticks), so that rule was dropped.

**Gate.**
- `battlesim inv` 0 on all 15 battles x seeds 1-4.
- Pod A/B, 24 seeds: -0.7 (UNCLEAR; Pharsalus -0.6, the rest within 0.1).
- Adopted (default 1).
- With it, eleph_crew_k is inv 0 on Zama seeds 1-8.


## eleph_crew_k re-gate (parked)

Local re-gate on 32bffa4 with loose_gw_k on (pod down), eleph_crew_k on against off:

| | Change |
|---|---|
| Real-battle sum, 15 x 24 seeds | +1.4 (threshold 16); 8 seeds -1.0 |
| Cynoscephalae / Hydaspes / Zama / Gaugamela | 77.5 -> 78.1 / 75.9 -> 76.4 / 81.1 -> 81.5 / 81.0 -> 81.1 |
| inv, 15 battles x seeds 1-4 | 0 on every count |
| Audit seeds 1-2, 15 battles summed | drift_idle 0 -> 0, overlap 0, face3 292.8 -> 284.2, holes 21.40 -> 22.21, idle_off 7.50 -> 8.93, spread 272 -> 291 |

Hydaspes seed 2 trace (idle_off 0.28 -> 1.69): with the switch on, the elephants hold and the fight runs to 16:00
instead of ending about 09:35. The Hypaspists (73 samples, facing 180 against the command's -30, 10:00-16:00) and
Companion ile 7 (67 samples, 10:30-16:00) stand idle facing away from their command for six hours after the fight. Holes
also rise at Gaugamela s2 (2.03 -> 3.29) and Zama s2 (0.54 -> 1.69). Parked: the audit is worse on holes and idle_off,
the same standard that parked gun_refuge_k.
