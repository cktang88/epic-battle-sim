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

## Deep phase-by-phase match and the commanded pursuit re-gate (dh_, 2026-12-02)

Base: origin/main (2026-12-02, after 89a6284). 8 seeds: fidelity 81.9, Rome 8 of 8. The sources are those
already read for this report (Polybius 15.9-15.14 and Livy 30.33-35 [V], earlier session). The sim column is
from the eval checkpoints and a seed 1 run.

| P | time | history | sim | match |
|---|---|---|---|---|
| P1 | 07:00-07:15 | The elephants charge. The trumpets panic some of them, they pass down the lanes, and others turn onto their own horse (Pol. 15.12.1-4) | eleph_spent 1.00, k_elephants 0.76 | yes |
| P2 | 07:08-07:12 | Laelius and Masinissa charge the horse on both wings and rout it (Pol. 15.12.5) | k_laelius 0.78, k_masinissa 0.76; allies routed 07:12, Carthaginian horse by 07:30 (car_cav_r_routed 0.83) | yes |
| P3 | 07:15-09:30 | They pursue the beaten horse off the field and are away "a long time" (Pol. 15.12.6, 15.14.7) | **Masinissa is recalled at 07:12, as soon as no body of his is in the Pursuing act**, and led to the nearest fight: the Carthaginian horse, then the mercenaries. k_cav_away 0.06 (in contact with Carthaginian foot for 57 min from 07:29) | **first divergence** |
| P4 | 07:15-07:50 | The hastati break the mercenaries; the second line takes them in | k_hast_mercs 1.00, mercs_break 1.00 | yes |
| P5 | 07:50-08:30 | The hastati against the second line, which is beaten (Pol. 15.13) | k_second_line 0.98 | yes |
| P6 | ~08:30 | Scipio recalls the hastati and brings up the principes and triarii on their flanks (Pol. 15.14.1-4) | the re-form order fires at 09:38; zd0830 principes and triarii z 1.9 (still at y 1388) | late |
| P7 | 08:30-09:30 | The lines meet the veterans; the fight is long and equal (15.14.5-6) | vets_contact 1.00, k_vets_clash 0.74, k_vets_fight 0.69 | yes |
| P8 | ~09:30 | Masinissa and Laelius come back "at the proper moment" and fall on the rear; Hannibal's army is cut down (15.14.7-9) | k_cav_rear 0.49 (first rear contact 09:10); zd0930_rom_cav_l z 5.2, rom_cav_r z 3.3; army break 10:06 median | early and from the wrong place |

### The commanded pursuit patch (/tmp/claude-0/cp_s), re-gated on current main

The patch's switches are `order_pursuit_k` (horse under an attack-and-pursue order rides down fugitives of the
beaten command within sight) and `chased_flee_k` (pursued fugitives neither halt nor rally). It was rebased onto
main, with one conflict in tuning.rs (alongside eleph_amok_k), and run with the existing `wing_pursuit_k` and
`recall_rear_k`.

The seed 1 trace showed a defect. With `order_pursuit_k` on, the recall's wait (wing_pursuit_k: "while any of
the quarry is on the field") is switched off, and nothing replaces it. Masinissa's bodies are in hand contact
with the last of the allies, so none is in the Pursuing act, and the recall fires at 07:12:40 (BSIM_DEBUG_RECALL:
quarry beaten 0.625). The improvement is a replacement wait in command.rs `recall_pursuit`: under
`order_pursuit_k` the recall waits while a fugitive of the quarry is within sight of one of the command's horse
bodies and in reach of a pursuit (`pursuit_lane_clear`). With it Masinissa stays on his quarry to 07:43, but is
then recalled to the nearest fight, the mercenaries' front.

Zama at 8 seeds, local (fastrel), same main:

| switches | original patch | with the recall fix | k_cav_away | k_cav_rear | zd0930_rom_cav_r |
|---|---|---|---|---|---|
| none (base) | 81.9 | 81.9 | 0.06 | 0.49 | 0.08 |
| order_pursuit | 78.7 | 80.6 | 0.08 | 0.26 | 0.08 |
| + chased_flee | 79.1 | 77.9 | 0.08 | 0.06 | 0.10 |
| + wing_pursuit | 76.6 | 78.8 | 0.12 | 0.14 | 0.14 |
| + recall_rear | 78.3 | 76.3 | 0.21 | 0.15 | 0.28 |
| wing_pursuit + recall_rear only | | 76.0 | 0.06 | 0.19 | 0.18 |

Every arm is worse on Zama, the battle the patch was built for. A 15-battle pod A/B was therefore not run, and
the patch was not landed. The improved version, with its switches at 0, is kept at
/tmp/claude-0/cp_s/cp_commanded_pursuit_v2.patch.

What the arms show:

- **Keeping the horse on its quarry works.** k_cav_away rises from 0.06 to 0.21 at most.
- **The return does not work.** Once the quarry is gone, the horse is sent either to the nearest fight, or
  (recall_rear_k) round to the rear of whichever line is locked, at whatever time that happens. Neither
  reproduces "at the proper moment" at about 09:30. The rear contact moves later or vanishes (k_cav_rear
  0.49 -> 0.06-0.26), and the Carthaginian break moves earlier (10:06 -> 09:27-09:45).
- **Laelius never returns in any arm** (zd0930_rom_cav_l z 3.6-5.3).
- **chased_flee_k carries the fugitives off the map**, and the pursuers follow them.

**Open:** a sourced rule for when a pursuit ends and the horse comes back. For example, the pursuers' horses
spent over the distance actually ridden (Xenophon, Hipparchicus 5), with the ride back counted. This belongs
with the pursuit owner (zp_) and the recall-target question in pursuit_return_report.md section 2 (the facing
owner's veterans).
