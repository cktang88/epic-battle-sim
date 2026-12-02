# Zama: battle circumstances as sourced inputs (cz_, 2026-12-02)

Base: origin/main db803b3. Before: battle fidelity 79.3 at 16 seeds, Roman wins 16 of 16. The known problem is that
the returning horse never takes the Carthaginian rear: Masinissa and Laelius are recalled within minutes of beating
the enemy horse (Masinissa at 07:12 in seed 1) and are fed into the infantry fight, so k_cav_away (0.06) and
k_cav_rear (0.27) fail and the 09:30 rear positions are off by 2-4 sigma. That is the pursuit and recall mechanism
(wing_pursuit_k and recall_rear_k, both off: pursuit_return_report.md), which is another agent's area; it is not a
circumstance and was not touched.

## Circumstances found

[V] = read in this session: Polybius book 15 (Paton, LacusCurtius), Livy 30.33-35 (Roberts, Wikisource), Appian
Pun. 40 (livius.org).

| # | Circumstance | Source | Was it encoded? | Now |
|---|---|---|---|---|
| 1 | The Carthaginians came to battle short of water, food and sleep: Hannibal's camp "rather too far away from water, and indeed his men suffered considerable hardship"; Scipio's had "water within the throw of a javelin". Appian: cut off in a waterless plain, "engaged all night digging wells ... passed the night without food, without care for their bodies, and some of them without removing their arms"; attacked at daylight "exhausted with marching, with want of sleep, and want of water" | Polybius 15.5.14, 15.6.2 [V]; Appian Pun. 40 [V] | **No.** Carthaginian rest 0.7-0.8, conduct doc "design: neither army tired" | Every Carthaginian group rest 0.3. Derivation: a hungry, sleepless night is the scale's low anchor (scenario.rs `rest`: 0 = marched all night, hungry) and the value already used for the English at Agincourt and the British at Cowpens. Rest sets the starting fatigue ((1 - rest) x 0.35: 0.07-0.105 -> 0.245) and the starting morale (-0.12 x (1 - rest)). Roman rest 0.8 unchanged (water at hand) |
| 2 | The elephants were hastily collected; eighty, more than Hannibal had ever brought into action | Polybius 15.16.2 [V]; Livy 30.33.4 [V] | Experience 0.4 (design) | Experience 0 (the scale's raw-recruit end) |
| 3 | Roman trumpets and horns stampeded the elephants, mostly those before the Carthaginian left, back onto the Numidians | Polybius 15.12.2 [V]; Livy 30.33.13 [V] | Emergent: elephants rout by 07:08, `eleph_spent` 1.00, `k_masinissa` passes. eleph_open_k (off) carries the bolt direction | not changed |
| 4 | The second line (Carthaginians and Africans) "behaved like cowards", never supported the mercenaries, and fell back; then, attacked by their own fugitives, fought "with frantic and extraordinary courage" | Polybius 15.13.3-6 [V]; Livy 30.34.5-8 [V] | Motivation 0.2; their refusal to support is scripted (they hold) | not changed: the sources pull both ways (home soil and wives and children, Pol. 15.11.5 and Livy 30.33.11; cowardice; courage at bay), so no single value is derivable. A trial at 0 was within noise (8 seeds 79.1) |
| 5 | Mercenaries "at first prevailed by their courage and skill" | Polybius 15.13.1 [V]; Livy 30.34.3 [V] reads it as "agility and nimbleness of foot" rather than strength | Experience 0.3, motivation -0.2 | not changed: Livy's reading is agility, not experience; their pay and booty and the Gauls' hatred of Rome (Livy 30.33.8-10) argue against a negative motivation but give no value |
| 6 | Veterans of Italy held back "in their original position" | Polybius 15.12.7 [V] | Scripted hold order | unchanged |
| 7 | Veterans' spirit: "nearly equal in numbers as well as in spirit and bravery" to the Romans (Pol.); the Italians had "the most to apprehend from defeat" (App.); but "mainly Bruttians who had followed him ... more from the compulsion of necessity than of their own free will" (Livy) | Polybius 15.14.6 [V]; Appian Pun. 40 [V]; Livy 30.33.6 [V] | Motivation 0.4 | unchanged (sources conflict) |
| 8 | The ground between the lines heaped with bodies and arms and slippery with blood: the hastati lost their order crossing it and Scipio had to recall and re-form | Polybius 15.14.1-4 [V]; Livy 30.34.9-11 [V] | **No mechanism**: the engine keeps no field of the fallen (only the viewer's dots) | not encoded; see "Still missing" |

## Results (Zama, `battlesim eval`, 16 seeds)

| | battle fidelity | winners | Rom loss p50 | Car loss p10 / p50 | car_breaks | k_vets_clash | k_cav_rear |
|---|---|---|---|---|---|---|---|
| before | 79.3 | rom 16 | 5.3% | 18.3% / 92.2% | 0.91 (09:47) | 0.60 (08:25) | 0.27 |
| rest 0.3 only | 76.8 | rom 16 | 3.3% | 76.2% / 92.4% | | | |
| elephants exp 0 only | 77.1 | rom 16 | 4.6% | 20.3% / 91.9% | | | |
| **both (landed)** | **78.7** | rom 16 | 4.9% | 57.4% / 90.4% | 1.00 | 0.42 (09:15) | 0.29 |

All four rows lie within the seed noise of one another (a single change moving 79.3 to 76.8 while both together give
78.7 shows the spread). Neither change is WORSE (16-seed threshold 20 on the summed delta). Gains: the objective
aspect 95.3 -> 100 and car_losses 0.92 -> 1.00. Before, one seed in eight ended with the Carthaginians losing only
13-18% (p10 18.3%): the army held its ground to 11:30. After, the p10 is 57%. Losses: k_vets_fight 0.58 -> 0.35
and k_vets_clash 0.60 -> 0.42. The clash now comes at 09:15 instead of 08:25 (expected 08:45), and the
returning-horse checks are unchanged.

## Gate (data only)

- `battlesim inv` Zama seeds 1-4: 0 on every count.
- Realism audit, Zama seeds 1-4, before -> after: overlap 0 -> 0, drift_idle 0 -> 0, face3 3.37 -> 3.03, holes
  1.27 -> 1.39, idle_off 0.65 -> 0.41.
- No other battle reads zama.json.

## Still missing

- The returning horse. The recall gives Masinissa and Laelius back to the infantry fight within minutes, where
  Polybius 15.12.6 and 15.14.7 and Livy 30.35.1 have them ride the beaten horse off the field and come back on the
  rear "at the proper moment". The fix is wing_pursuit_k and recall_rear_k (pursuit_return_report.md), held back
  by the face3 audit. It is not an input.
- Ground strewn with the dead (Polybius 15.14.1-4, Livy 30.34.9-11). A general mechanism would need a coarse field
  of the fallen, filled from Cause::Melee and pursuit kills at the victims' positions. That field would add terrain
  disorder and cost for formed bodies crossing it, in proportion to the dead per square metre. No such field
  exists, the movement code belongs to another agent, and the anchor (how many dead per m2 break a maniple's order)
  is not sourced. Not attempted.
- Dehydration as a starting state. physio.rs tracks `dehyd` but starts every body at 0. A per-group starting deficit
  would carry Polybius 15.6.2 directly, instead of folding it into `rest`. It is not attempted because no source
  gives the deficit's size.
