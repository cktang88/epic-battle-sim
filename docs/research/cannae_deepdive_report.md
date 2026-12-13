# Cannae deep dive: root causes and fixes

> **Archived replay.** Here “escaped” describes dispersal from the simulated field. The records cannot establish eventual safety or capture. Polybius 3.117 describes a separate camp detachment. The [current grading reference](grading/cannae.md#dispersal-and-escape) supersedes the interpretation of these exits below.

Worktree base: af35356 (main, after the Hastings fix). Patch: /tmp/claude-0/cannae.diff. Engine only, no scenario changes. Two new switches, both default off: `jav_horse` and `collapse_trap_min`.
Every number is from the pod at 4 seeds (seeds 1-4) unless it says "local".

## Baseline (af35356, pod, 4 seeds): Cannae 74.1, Zama 80.7

The checkpoints that fail are almost all about outcomes, not events:
- `rom_killed_livy`: 0% pass (median 0.24 against 0.60-0.85).
- `car_losses`: 0% (median 0.29 against 0.08-0.17).
- `ratio`: 0% (median 2.7 against 5-15).
- `crescent_holds`: 0% (the Gallic centre routs at about 08:15-08:35).
- `rom_losses`: 25%. `car_killed`: 25%.
- `car_lib_w_flank` and `car_cav_r_pursuit`: 0%.

## Divergences from the sources, in time order (traces: local seed 1 plus seeds 2-4, snap_summary, BSIM_DEBUG_*)

1. **The Roman wings converge on one point (06:40-07:00).** All three legion commands get "attack car_centre, deploy keep". Each one moves its own arrangement onto the centroid of car_centre. By 07:00 the right legions have marched about 480 m east (x 2131-2446 to 2604-2861). About 100 maniples are stacked on the 36 Gallic blocks, up to 15 Roman contacts per 17 m Gallic block (seed 1, 08:05). The Libyans have nothing in front of them and make no contact until about 08:50.
   - The Carthaginian line is also offset about 430 m east of the Roman line. Hasdrubal is at x 2139, 500 m from the river. Polybius 3.114 puts the Iberian and Celtic horse "on the left by the river, facing the Roman cavalry".
   - Scenario variants measured (pod, 4 seeds): shift -320: 70.1; shift -400: 55.7; per-wing targets: 67.5; shift plus targets: 50.0 and 61.5. All are worse than 74.1, because the rest of the scenario is calibrated to this frame. **Not applied.** This is the most important open scenario issue, and the position checkpoints would need re-deriving with it.
2. **The Numidians stand and fight the allied horse (06:55-08:00).** This is the lead from other agents, and it is confirmed. The Numidians never throw: ammunition stays at 1.0 in every trace. The cause is the generic skirmisher rule, which makes them evade all horse within 200 m, against a javelin range of 35 m.
   - Galloping away costs cohesion at the close-order rate, which falls to 0.1-0.3.
   - Flank threats from the horse that chases them drain about 0.09 morale per minute (BSIM_DEBUG_MOR "Numidian horse 2").
   - They "break before the charge" and get pinned against the map edge.
   - Result: Numidian strength at 08:00 (local seeds 1-4, of 3,500) is 2,864, 1,174, 2,419 and 1,747. Polybius 3.116.5 says they "neither inflicted nor suffered much ... attacking from all sides".
3. **The crescent erodes under push and breaks (08:15-08:35).** With contact_rec_k=3, the push drain cannot be recovered. The Gauls lose morale steadily from 0.85 to about 0.22 over 90 minutes of being shoved by the stacked legions (all other drains about 0). A flank contact then routs them, and contagion takes the rest. Roman pursuit then accounts for about 6,000 of the roughly 10,000 Carthaginian pursuit casualties (BSIM_DEBUG_PURSUIT, side 0 rows, 08:30-09:00). This single failure drives `car_losses`, `ratio` and `crescent_holds`. Polybius 3.115: they "gave way and fell back, breaking up the crescent", not a rout.
4. **The killing of the encircled Romans is missing.** Seed 1, by cause: melee kills 251 Romans in about 384k engaged man-minutes. Pursuit kills 21,122. The Romans rout as an army at about 09:15 and run 1.4 km to the north edge, where 23,000 count as dispersed (escaped). The ring is not closed: the Libyans come up level with the Gauls, and Hasdrubal's 12 squadrons are scattered, 7 of them stuck in a 20-40 minute fight with one allied squadron. The broken Romans' wounded (10,700) are never counted dead. Polybius 3.117: "about seventy thousand died", 10,000 were captured in the camps, and about 3,000 escaped. Livy 22.51: the wounded were killed on the field the next day.
5. **An army-chief death causes a mass rout (local seed 3, both before and after the fix).** Varro, who is with the allied horse, is killed at 07:36. `leader_lost_shock` takes 0.3 morale from every one of the 52,000 foot in the same tick, and the army breaks at 07:41. This happened in 1 of 4 local seeds. It is not fixed here. The suggested fix is to spread the news over distance.

## Fix: `jav_horse` (new switch, default 0)
Code is in tactics.rs, combat.rs, movement.rs and tuning.rs. It applies only to loose-order mounted skirmishers whose thrown missile weapons are not horse-archer bows. Only Numidians qualify, at Cannae and Zama; every other battle is identical by construction. The behaviour:
- (a) When touched by formed foot or close-order horse, the body rides off.
- (b) It flees formed bodies only when they come on at it within twice its javelin range, so it rides in to throw.
- (c) With no javelins left, it hovers at 60-120 m.
- (d) It loses little cohesion at the gallop (loose_k).
- (e) Charged by horse it can outrun, it evades instead of breaking before the charge.
- (f) Out of contact, it is not outflanked by bodies it can outride.

Sources: Polybius 3.116.5-6, 1.34 and 3.73.

Numidian strength at 08:00 (local seeds 1-4): 3,476, 3,472, 3,010 and 3,056, against 2,864, 1,174, 2,419 and 1,747 with the switch off.

## Existing switches that address 3 and 4
- `collapse_k=0.15`: killing at the moment of collapse when a body is trapped (Polyb. 3.116.5, "killed where they stood").
- `field_wounded_k=1`: the beaten side's wounded on a field the victor holds count as dead (Livy 22.51).

## Results (pod, 4 seeds, Cannae / Zama; base 74.1 / 80.7)
| variant | Cannae | Zama |
|---|---|---|
| jav_horse | 72.5 | 82.4 |
| jav_horse + field_wounded_k | 72.5 | 83.3 |
| jav_horse + leth F (k15 cap30 free0.25) | 78.3 | 85.8 |
| jav_horse + F + field_wounded_k | 78.9 | 86.5 |
| **jav_horse + collapse_k 0.15 + field_wounded_k** | **82.5** | **85.1** |
| x_contact_cap 2 | 70.7 | 85.8 |
| field_wounded_k alone (Cannae only) | 74.5 | - |
| hold_line_k 2 (Hastings dive) | 56.6 | 82.8 |
| cav_era_k 0.35 (Hastings dive) | 72.3 | 84.7 |

Checkpoints under the recommended bundle, against base:
- `crescent_holds`: 75%, up from 0%.
- `car_losses`: 75%, up from 0%.
- `ratio`: 75%, up from 0%.
- `rom_losses`: 100%, up from 25%.
- `rom_killed_livy`: still 0%, but the median rises from 0.24 to 0.46.
- `car_killed`: median 0.046 against a band of 0.11-0.17. The Gauls now hold, so too few Carthaginians die. Polybius has 4,000 Celts dead in a crescent that did not rout, so melee against a driven front still kills too little.

Local seed 2 with the bundle: Romans lose 79.5% (37,300 killed, 13,700 captured, 3,300 escaped), and Carthaginians 13.3%. This is the historical shape.

## Whole-suite A/B (pod; base is the same seeds; real battles only)

### At 4 seeds (threshold ±24)
| variant | sum Δ | notable |
|---|---|---|
| jav_horse | **+0.1** | Cannae −1.6, Zama +1.7; every other battle 0.0 (identical by construction) |
| jav_horse + field_wounded_k | +4.2 | Marathon +2.1, Zama +2.6, Cannae −1.6 |
| jav_horse + collapse_k .15 + field_wounded_k | −5.8 | Cannae +8.4, Zama +4.4; Cynoscephalae −8.0, Thermopylae −6.1, Austerlitz −5.6, Marathon −4.6 |
| collapse_k .15 + field_wounded_k (no jav) | −18.3 | **Cannae −5.5**: collapse_k only helps Cannae together with jav_horse |
| jav + collapse .15 + trap_min 2 + fw | +0.6 | Hastings +6.8, Cynoscephalae +6.0, Thermopylae +6.2; Austerlitz −10.4, Marathon −6.8, Agincourt −5.3, Cannae −3.9 |
| jav + collapse .15 + trap_min 3 + fw | +1.7 | about the same as jav + fw |

### At 8 seeds (seeds 1-8, threshold ±17)
| variant | sum Δ | notable |
|---|---|---|
| jav + collapse .15 + fw | **−7.5** (UNCLEAR) | Cannae +2.1 (seeds 5-8 alone: −4.2), Zama +4.3, Hydaspes +3.6; Austerlitz −6.5, Thermopylae −5.6, Agincourt −2.5 |
| jav + fw | **+5.1** (UNCLEAR) | Zama +3.1, Marathon +2.4, Hydaspes +1.7, Agincourt +1.6; Cannae −3.3, Cowpens −1.9 |

### Verdict
- **The Cannae headline does not move beyond noise with any of these.** The +8.4 that the collapse bundle showed on seeds 1-4 fell to +2.1 at 8 seeds.
- `jav_horse` fixes the Numidian mechanism at its root. It confines its effect to Numidian battles and is neutral to positive there (Zama +1.7 to +3.6). On Cannae it trades the Numidian losses for a longer allied-horse fight. It also gives a Roman army that breaks later and escapes more often (`rom_army_breaks` 75% → 50%, `rom_losses` 25% → 0% at 4 seeds), so the headline is flat. Crescent and loss checkpoints improved: `crescent_holds` 0 → 75%, `car_losses` 0 → 25%, `ratio` 0 → 50%.


## hold_line_k and cav_era_k (from the Hastings dive)
- **hold_line_k=2** costs Cannae 17.5 at 4 seeds here. The crescent blocks are deployed radially, with facings from 298° to 62°. Holding their ordered facing, the outer blocks meet the Romans 40-60° off their front and are taken in flank. I tested a scenario variant with facings scaled by 0.4 (local seeds 1-2). The crescent still broke with or without hold_line_k, so the facing is not the whole story; the push erosion in item 3 is the main cause.
- **cav_era_k=0.35** costs only 1.8 here (4 seeds, inside the noise). The -10 measured in the Hastings dive was probably seed noise.

## Recommended switches
- **Turn on `jav_horse=1`.** It is the sourced fix for the Numidian lead. It is suite-neutral (+0.1 at 4 seeds) and touches only numidian_cav.
- `jav_horse` + `field_wounded_k=1` is the best bundle measured (+5.1 at 8 seeds). It is still UNCLEAR, so extend it to 16-24 seeds before adopting it.
- Do not adopt `collapse_k` from this work: −7.5 at 8 seeds.
- `collapse_trap_min` is a new switch (default 0, old behaviour). It restricts collapse killing to trapped bodies, but at Cannae about 85% of the collapse kills are trap=1 (local seed 2: 3,332 of 3,976 Roman casualties), so it removes the Cannae gain. It is kept only as a tool for the Hastings, Cynoscephalae and Thermopylae dives, where trap_min 2 was +6 to +7 each.

## Open root causes, not fixed
- (1) The convergent "attack car_centre" orders and the 430 m line offset.
- (3) Push drain that cannot be recovered and that stacks with contact count.
- (4) A ring that is not closed, and a north map edge 1.4 km behind the Roman line, so fugitives escape off the map instead of reaching the camps where Polybius has them captured.
- (5) The army-chief death shock.
