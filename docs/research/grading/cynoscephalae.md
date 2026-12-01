# Grading reference: Cynoscephalae (June 197 BC)

Companion to `scenarios/cynoscephalae.json` and `docs/research/conduct/cynoscephalae.md` (with `cynoscephalae_geometry.md`). Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status. Polybius 18.20-27 was checked directly in the conduct doc (its section 0 and section 4 cite Paton numbering, [A]); the geometry doc retrieved only Polybius 18.24-26 and 25.3-4 through a summarizing fetch and could not retrieve Livy 33.8-9. Livy 33.10 section 8 was fetched this session through a Perseus summary (quotes are as the summary gives them): "8000 of the enemy perished that day; 5000 were made prisoners" and "Of the victors about 700 fell" [F]. Livy 33.9 section 5 (summary): the soldiers attacked "ignorant of their general's intention" [F]. Web searches used: 2 of 4 (secondary pages only; no verbatim Polybius 18.20 text was returned).

Confidence tags: **[F]** fetched this session (summary quotes); **[A]** checked directly in the conduct doc; **[B]** attested in one secondary summary or a primary text not checked directly; **[C]** this file's reconstruction.

---

## 1. Aims of each side

### Macedonia (Philip V)

- **Aim: take and hold the hills and the ridge as an advance, not to fight a general action.** The advance was made in mist from the clouds (Polybius 20.7, 22.2 [A]). Philip's stated plan is not recorded as a plan to engage that day; the conduct doc records him as committing the right wing "after" the advance guards met on the ridge (Polybius 24.1 [A]). Secondary summaries say the ground was judged poor for a major engagement [B].
- **Aim, once engaged: strike the Roman left while it is alone on the lower slope.** Polybius 24.1 and 25.2: Philip "advanced with the peltasts and the right wing of phalanx" and charged downhill, "superior in the weight of their formation" [A].
- **Willing to pay:** a left wing still in marching order, crossing the ridge in column (Polybius 25.3, 25.6 [A]). Philip committed the right before the left was formed. Livy 33.8 has Nicanor's half-force arriving late [B].

### Rome (T. Quinctius Flamininus)

- **Aim: not to force a general action that day.** Livy 33.9 section 4 (summary) says Flamininus had decided to spare the Macedonians, and section 5 says the attack came from soldiers "ignorant of their general's intention" [F]. This is the strongest source for the claim that neither side intended battle.
- **Aim, once engaged: take the initiative on the right.** Polybius 25.4: Flamininus, seeing the left forced back, "hastened to place himself in command" of the right [A].
- **Aim: hit the Macedonian left while it is in column with elephants.** Polybius 25.5: "placed his elephants in front and led on his legions to the attack" [A]. Livy 33.8 has the same placement [B].
- **Willing to pay:** the Roman left pushed back down the slope (Polybius 25.4 [A]). The tribune's detachment is taken from the victorious right (Polybius 26.1-3 [A] per conduct doc; geometry doc reads 26.1 and 26.3 as "not more than twenty maniples" and "quitted those on the right").

**Neither side intended a general engagement on the day.** The engagement grew out of meeting advance guards in the mist (Polybius 20.7 and 22.2 [A]; secondary summaries [B]). Livy 33.9 section 5 [F] gives the same account from the Roman side. The sim's start at 08:30 and the first script events at 08:30 describe a meeting engagement that neither commander planned.

**Philip committed piecemeal.** The right went in first (Polybius 24-25 [A]); the left was still in column (Polybius 25.3, 25.6 [A]); Nicanor's force arrived late (Livy 33.8 [B]). The sim's script sequence (right at 08:30, left moved at 08:30 and engaged at 09:10 by the rear attack) reproduces this order.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Neither side's intent for the day is stated in the same words in Polybius and Livy, but Livy 33.9 section 5 [F] and Polybius 20.7 and 22.2 [A] agree that the engagement arose by chance in mist. The Roman aim (break the left, then the rear attack) and Philip's downhill charge are sourced [A]. |
| position | **1** | No source gives coordinates or distances. Polybius 22.9 gives "very rough and broken" ground and a "considerable height" [A]; no figure. The sim's frame is derived from the JSON (Section 3). Only the ridge and the rough ground are grounded. |
| event | **2** | The sequence (right charge, left broken by elephants, rear attack, surrender, rout) is attested in Polybius 25-27 [A] and Livy 33.8-10 [B/F]. Phase durations are not sourced (conduct doc Section 4 is [C]). |
| losses | **2** | Polybius 27.6 gives about 8,000 Macedonian dead and not fewer than 5,000 captured, and about 700 Roman dead [A]. Livy 33.10 section 8 [F] gives the same 8,000, 5,000 and about 700. The numbers are strongly attested. Weight is 2 because the sim denominators are design choices (Section 4), and the Aetolian irregulars are included in the Roman total. |
| leaders | **2** | Philip leads from the front on the right (Polybius 24.1 [A]). Flamininus takes command of the right (Polybius 25.4 [A]). Nicanor's late arrival and his wrong conclusion about the hill are in Livy 33.8 [B]. The tribune is unnamed in the texts checked [A, 26.3]. Leader traits are [C]. |

Ready-to-paste:
```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 2, "leaders": 2, "note": "Both sides' aims and the chance meeting in mist are attested in Polybius and Livy 33.9; casualty figures agree in Polybius 27.6 and Livy 33.10 but the sim denominators are design choices, and no source gives coordinates or phase durations."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map 7600 x 4600 m. The ridge runs along y 2050 from x 300 to x 7300 (width 420, height 110). Rocky polygon x 2600-6900, y 1930-2160. Two hills: (2300, 2020) and (4300, 2000).
- Macedonian right (`mac_right`) on the ridge at y 2050, x 1678-2190. Macedonian left column (`mac_left_a`, `mac_left_b`) at y 2085, x 3100-6160. Mercenary hoplites (`mac_merc`) at y 2170, x 2722-2878. Thessalian horse (`mac_cav_r`) at y 2200, x 1300-1600.
- Roman left (`leg2`, `alaS`, `aetol`) at y 2770-3035, x 200-2310. Roman right (`leg1`, `alaD`, `rom_eleph`, `rom_cav`) at y 2650-3035, x 2850-4750. The tribune's detachment (`tribune`) at y 2890, x 2879-3709. Facing 0 points to -y (toward the Macedonians); facing 180 points to +y.
- Macedonian `retreat_bearing` 0 (toward -y), Roman `retreat_bearing` 180 (toward +y).

### Checkpoints

Only the three checkpoints below are source-grounded. The user-listed restatements (Philip's right driving the Roman left, the Macedonian left still on the ridge in column, the tribune's maniples behind the Macedonian right) are not checkpointed. The Roman elephant approach and the Aetolian hill contest have no sourced coordinates and are not checkpointed.

```json
{"id": "cyn_tribune_holds_line", "grade": "B", "kind": "position", "command": "tribune", "at": "09:10", "pos": [3069, 2890], "tol": 200, "desc": "Tribune's detachment still stands in its deployed line on the Roman right at 09:10, before its rear attack can trigger (the script's earliest trigger is 09:20, and both the Macedonian right and the Roman left must have engaged first). Polybius 26.1-3 [A]: the tribune takes not more than twenty maniples and quits 'those on the right, who were now clearly victorious' to wheel against the Macedonian right. Position is the centre of the first deployed line (x 2879-3259, y 2890); the tribune only moves once the right is winning, so an early move would contradict the source."}
```

```json
{"id": "cyn_philip_on_right_crest", "grade": "B", "kind": "position", "command": "macedon", "at": "08:45", "pos": [1940, 2050], "tol": 150, "desc": "Philip leads in person from the front of the right wing, on the ridge crest above the phalanx at 08:45, before the right charges. Polybius 24.1 [A]: Philip 'advanced with the peltasts and the right wing of phalanx'; Livy 33.8 [B]: he came down 'almost at a run'. The point is the centre of the right's deployed line (x 1678-2190, y 2050). The army command 'macedon' carries the leader, so its position is taken as the leader's position. Tests that the leader is with the right, not with the left column."}
```

```json
{"id": "cyn_flamininus_on_right", "grade": "C", "kind": "position", "command": "rom_right", "at": "09:20", "pos": [3300, 2900], "tol": 300, "desc": "Flamininus is with the Roman right by 09:20, when he has hastened to command it. Polybius 25.4 [A]: seeing his left forced back, he 'went to command his right'. The point is the centre of the right's deployed line (x 2850-3700, y 2820-3035). Grade C: the source gives the purpose, not a coordinate or a time; the 09:20 window is a design choice."}
```

---

## 4. Killed and captured checks

### Starting strength (sum of count x men from `cynoscephalae.json`)

Macedonian (`macedon` tree):
- mac_right: hypaspist 8 x 250 = 2,000; phalangite 12 x 512 = 6,144; total 8,144
- mac_right_light 12 x 250 = 3,000
- mac_cav_r 6 x 100 = 600
- mac_left_a 16 x 256 = 4,096
- mac_left_b 22 x 256 = 5,632
- mac_merc 6 x 250 = 1,500
- mac_left_light 10 x 250 = 2,500
- mac_cav_l 4 x 100 = 400
- **Total 25,872.** Excluding cavalry (mac_cav_r, mac_cav_l, 1,000): 24,872.

Roman and allied (`roman` tree):
- leg2: 4,200 (velites 1,200; hastati 1,200; principes 1,200; triarii 600)
- alaS: 4,200
- aetol: 8,600 (Aetolian foot 7,000; Athamanians 1,200; horse 400)
- leg1: 3,000 (velites 1,200; hastati 1,200; triarii 600)
- alaD: 3,000
- rom_eleph: 24 (count 1 x 24 men as given)
- rom_cav: 1,600
- tribune: 2,400 (principes of leg1 and alaD)
- **Total 27,024.** Excluding the Aetolian irregulars: 18,424.

Assumption: `count` is the number of elements and `men` is men per element, as in the pydna file.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Macedonian killed | Polybius 27.6 [A]; Livy 33.10 s.8 [F] | about 8,000 | 8,000 / 25,872 = **0.309** |
| Macedonian captured | Polybius 27.6 [A]; Livy 33.10 s.8 [F] | 5,000 (Polybius: "not fewer than") | 5,000 / 25,872 = **0.193** |
| Macedonian dead + captured | sum of the two | 13,000 | 13,000 / 25,872 = **0.502** |
| Roman killed | Polybius 27.6 [A]; Livy 33.10 s.8 [F] | about 700 | 700 / 27,024 = **0.026** |

Caveats. Plutarch Flam. 8 gives the same 8,000 and 5,000 [B]. Livy 33.10 section 9 notes Claudius's 32,000 and Antias's 40,000 dead, which Livy rejects [F]; these are not used. "About" in the Roman and Macedonian figures justifies the bands below (plus or minus 15% for the dead, Roman plus or minus 25%, matching CN-9 and CN-10 in the conduct doc [C]).

### Checks

```json
{"id": "cyn_mac_killed", "grade": "A", "kind": "losses", "side": "mac", "count": "killed", "min": 0.25, "max": 0.36, "desc": "Macedonian dead about 8,000 = 0.309 of the sim's 25,872. Band 0.25-0.36 is 6,500-9,300 men (about plus or minus 15% of 8,000), covering Polybius 27.6 and Plutarch Flam. 8 [B]. Denominator includes the 1,000 cavalry, which the sim has fighting on the flanks."}
```

```json
{"id": "cyn_mac_captured", "grade": "A", "kind": "losses", "side": "mac", "count": "captured", "min": 0.19, "max": 0.30, "desc": "Macedonian prisoners at least 5,000 = 0.193 of 25,872. Polybius 27.6 says 'not fewer than' 5,000, so the minimum is the attested figure and the maximum (0.30, about 7,800) is a design ceiling, not a source figure."}
```

```json
{"id": "cyn_rom_killed", "grade": "A", "kind": "losses", "side": "rom", "count": "killed", "min": 0.019, "max": 0.032, "desc": "Roman dead about 700 = 0.026 of the sim's 27,024. Band 0.019-0.032 is 525-875 men (plus or minus 25% of 700). Polybius 27.6 and Livy 33.10 section 8 [F] both give about 700; the conduct doc's CN-10 band is 500-900 [C]. Denominator includes the Aetolian irregulars, which lower the fraction; without them the band would need to move up."}
```

### Note on the existing scenario checkpoints

- `mac_losses` (min 0.4, max 0.9): the attested Macedonian total of dead plus captured is 13,000 / 25,872 = 0.502, which sits inside the band. The band is wide and could be tightened to 0.40-0.60 if the sources are taken as the target. Left unchanged here.
- `rom_losses` (max 0.08): 700 / 27,024 = 0.026, consistent.
- `ratio` (`mac:rom` min 6.0): 8,000 / 700 = 11.4, so the minimum holds. A maximum of about 16 would be more informative (conduct doc CN-11 gives 7-16 [C]).

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 2, "leaders": 2, "note": "Both sides' aims and the chance meeting in mist are attested in Polybius and Livy 33.9; casualty figures agree in Polybius 27.6 and Livy 33.10 but the sim denominators are design choices, and no source gives coordinates or phase durations."}}
```

---

## 6. Corrections and discrepancies found

1. **Roman strength.** The JSON totals 27,024 Roman (including 8,600 Aetolians and 24 elephants). The conduct doc's figure of about 26,000 is a secondary total [B]. The sim is about 4% above it; the Roman loss band is set against the sim total.
2. **Aetolian strength.** The JSON gives Aetolian foot 7,000 (14 x 500), Athamanians 1,200, horse 400. The conduct doc gives 6,000 Aetolian infantry, 400 horse, Athamanians about 1,200 [B]. The 1,000-man difference is in the Aetolian foot.
3. **Which wing doubled.** Polybius 24.8 has Philip's right doubled; Livy 33.8 has Nicanor's left doubled by halving its front [B]. The JSON doubles the right only (`mac_right` peltasts 8 x 250 and phalanx 12 x 512 at 32 ranks). Not changed here; the conflict is recorded in conduct doc section 10.
4. **Tribune's maniples.** The JSON gives the tribune 20 maniples (10 principes from leg1 and 10 from alaD). This matches the conduct doc's secondary figure [B]; Polybius 26.1 says "not more than twenty maniples" [A].
5. **Casualty sources.** The JSON `mac_losses` description cites "~8,000 dead + 5,000+ captured of ~25,000", which agrees with Polybius 27.6 and Livy 33.10 [F]. The conduct doc's section 4 cites Polybius 27.6, which is correct; no conflict.
6. **Surrender signal.** Polybius 26.10 has the raised spears [A]. Livy 33.8 has an order to lay down spears for swords earlier, on the hill [B]. The JSON has no surrender event, so the discrepancy does not affect the grading checks above.

---

## 7. Source list

- Polybius, *Histories* 18.20-27 (Paton; Thayer): https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/18*.html (checked in the conduct doc, [A]).
- Polybius 27.6 casualty figures: as cited in the conduct doc [A]; not separately re-fetched this session.
- Livy 33.8-10 (Perseus, Roberts): https://www.perseus.tufts.edu/hopper/text?doc=Liv.+33.10 (33.10 section 8 fetched this session [F]); https://www.perseus.tufts.edu/hopper/text?doc=Liv.+33.8 (checked in the conduct doc [A/B]).
- Livy 33.9 section 5 (intention of the commanders): fetched this session through the same Perseus page [F].
- Plutarch, *Flamininus* 7-8: https://lexundria.com/plut_flam/8/prr (not read in full; carried as [B]).
- Secondary searches (not used as evidence for any figure above): livius.org, Cynoscephalae: https://www.livius.org/articles/battle/cynoscephalae-197-bce/ ; historyofwar.org: https://www.historyofwar.org/articles/battles_cynoscephalae_197.html


---

## Disposition keyframes (realism review rvH, 2026-11-30)

Sources read: Polybius 18.19-27 (Shuckburgh) and Livy 33.7-10 (Spillan), both **[V]**; see `conduct/cynoscephalae_geometry.md`, third pass. Neither gives a clock time. The scenario starts at 08:30 with Philip's right formed on the crest. Later `at` values follow the conduct doc's phases P2-P4 **[C]**, and the timing uncertainty is folded into the position sd.

Map anchors:
- Ridge crest at y 2050 (`map.heights`). Philip's camp lies beyond it to the north (Livy 33.7.3).
- The Romans are drawn up "close to the hills" and "in the bottom of the valley" (Polybius 18.22.4; Livy 33.8.6), at y 2800-3000 facing north.
- Philip's right on the crest at x 1680-2190. The left forms east of it.

Timeline used:
1. **08:30:** Philip's right formed on the crest, depth doubled and closed to the right. Nicanor's left is still coming up the north slope in column. Both Roman wings are at the foot of the slope; the right is ordered to stand, with the elephants in front.
2. **09:00:** the phalanx has charged downhill and is driving the Roman left back. The Roman right has not moved.
3. **09:30:** Flamininus leads the right, elephants first, up the slope at the Macedonian left, which is on the crest in column.
4. **10:15:** the tribune's twenty maniples come behind Philip's phalanx, which is far down the slope. The Roman right pursues onto the ridge tops.

Frontage of Philip's right: about 8,000 men (Hammond's lower count is about 5,000) at 32 deep, peltasts 16, and 3 ft a file, giving 220-350 m. The keyframe uses 330 m ± 110 m.

| id | at | command | components | derivation and sources |
|---|---|---|---|---|
| `cyn_d0830_mac_right` | 08:30 | `mac_right` | pos (1840, 2050) sd 150; facing 180 sd 15; front 330 sd 110; depth 30 sd 12; spread sd 10 | Philip's peltasts and right half of the phalanx drawn up on the crest (map ridge y 2050), facing the Romans to the south, depth doubled and closed up to the right: Polybius 18.24.4 'occupied the range of high ground', 18.24.9 'double their depth and close up to the right' [V]; Livy 33.8.13-14 'lessened the extent of the front one half, and doubled the files ... man might join with man' [V]. Front: ~8,000 men (5,000 by Hammond's lower count) at 32 deep (peltasts 16) and 3 ft a file (Polybius 18.29.2 [S]) = 220-350 m, so 330 +-110. Depth 32 ranks at ~0.9 m = ~30 m. x of the wing is the scenario's reconstruction (sd 150). |
| `cyn_d0830_mac_left` | 08:30 | `mac_left` | pos (3300, 1600) sd 400; facing 180 sd 40 | Nicanor's half of the phalanx is still coming up from the camp on the north side of the hills, in column, heading south toward the crest: Philip went up first, leaving Nicanor to bring the rest 'at once' (Polybius 18.24.2 [V], Livy 33.8.9 'with all speed' [V]); the camp lay beyond the hills (Livy 33.7.3 'when they had passed over the hills called Cynoscephalae ... pitched their camp' [V]); later the left 'had but just made the ascent' (Polybius 18.25.3 [V]). Position: north slope behind the crest where the left must form (east of the right); wide sd for the unknown camp distance. Facing: the line of march up the hill (south), sd 40 for a winding path. |
| `cyn_d0830_rom_left` | 08:30 | `rom_left` | pos (1500, 2850) sd 250; facing 0 sd 15 | Flamininus has drawn up his whole army 'close to the hills' (Polybius 18.22.4 [V]), 'in the bottom of the valley' (Livy 33.8.6 [V]), facing north up the slope at the Macedonians; the left is about to advance. Position from the map: foot of the south slope, opposite Philip's right; the Aetolians on the far left pull the centre west. |
| `cyn_d0830_rom_right` | 08:30 | `rom_right` | pos (3500, 2880) sd 250; facing 0 sd 15 | Roman right with the elephants in front, ordered to stay where it was (Polybius 18.23.8 'ordered his right wing to remain where they were, and the elephants in front of them' [V]; Livy 33.8.6 'leaving the right wing as a reserve, having the elephants posted in front' [V]), at the foot of the slope east of the left, facing north. |
| `cyn_d0900_mac_right` | 09:00 | `mac_right` | pos (1850, 2450) sd 250; facing 180 sd 25 | Philip's right has charged downhill and is driving the Roman left back: 'Philip's right wing came off brilliantly ... charging down hill and superior in weight' (Polybius 18.25.2 [V]); 'the king, fighting from the higher ground, had the better on the right wing' (Livy 33.9.1 [V]). Half-way down the south slope, still facing south; time [C] (half an hour after the charge, the conduct doc's P2). |
| `cyn_d0900_rom_left` | 09:00 | `rom_left` | pos (1750, 2750) sd 300; facing 0 sd 25 | Roman left giving ground before the phalanx but still facing it: 'his left wing was losing ground, some having already fallen and the rest slowly retiring' (Polybius 18.25.3 [V]). Near its start line at the foot of the slope; sd 300 for the unknown extent of the push. |
| `cyn_d0900_rom_right` | 09:00 | `rom_right` | pos (3500, 2880) sd 150; facing 0 sd 15 | Roman right still standing where ordered (Polybius 18.23.8 [V]) until Flamininus, seeing his left give way, rides over to it (18.25.3-4 [V]); it has not yet moved. |
| `cyn_d0930_rom_right` | 09:30 | `rom_right` | pos (3400, 2300) sd 250; facing 0 sd 20 | Flamininus leads the right, elephants in front, up the slope against the Macedonian left as it tops the ridge (Polybius 18.25.4-6 [V]; Livy 33.9.3-4 [V]). Up the south slope toward the crest (y 2050) opposite the left; time [C] (the conduct doc's P3, 15-30 min after P2). |
| `cyn_d0930_mac_left` | 09:30 | `mac_left` | pos (3300, 2000) sd 300; facing 180 sd 45; depth 400 sd 200 | The left is on the crest in column, not in line, when the Roman right strikes: 'part just in the act of mounting the ridge, and part halting on it and not yet beginning to descend' (Polybius 18.25.6 [V]); 'still in column of march' (18.25.7 [V]); 'a column rather than a line of battle ... had scarcely mounted the top of the hill' (Livy 33.9.3 [V]). Crest of the map ridge (y 2050) east of the right; facing south, the way it came over the hill; depth 400 +-200 because a column strung from the crest down the north slope is hundreds of metres deep, a formed phalanx ~30 m. |
| `cyn_d1015_mac_right` | 10:15 | `mac_right` | pos (1850, 2650) sd 300; facing 180 sd 30 | Philip's division, 'much farther forward than the rest of the enemy', still pressing the Roman left down the slope when the tribune falls on its rear (Polybius 18.26.2-3 [V]; Livy 33.9.8 [V]). Lower south slope, facing south; time [C] (the conduct doc's P4). |
| `cyn_d1015_tribune` | 10:15 | `tribune` | pos (1950, 2400) sd 300; facing 180 sd 45 | The tribune with about twenty maniples has left the victorious right and, by a small circuit, got behind Philip's phalanx and charges its rear (Polybius 18.26.1-4 [V]; Livy 33.9.8 'parvo circuitu ... fell on the rear of the enemy's right wing' [V]). Upslope (north) of the phalanx, facing south into its back. |
| `cyn_d1015_rom_right` | 10:15 | `rom_right` | pos (3400, 2050) sd 300 | The rest of the Roman right pursues the broken left onto the ridge: 'the Romans in their pursuit of his left wing were already approaching the tops of the hills' (Polybius 18.26.6 [V]). On the crest (y 2050) where the left had stood. |

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Polybius 18.21-27 and Livy 33.7-10 [V]: Philip's right charged downhill into the Roman left and drove it back; the Roman right stood as ordered until Flamininus led it, elephants first, at the Macedonian left still in column on the crest, and broke it; a tribune with twenty maniples came round behind Philip's victorious right. Clock times are the conduct doc's phases P2-P4 [C] as used in the disposition section.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_right_charge` | mac_right | rom_left | first_contact | first contact 08:50 (15) | melee | A |
| `k_right_push` | mac_right | rom_left | engaged | 09:00-10:10 (20) | melee | A |
| `k_rright_waits` | rom_right | macedon | not_engaged | 08:30-09:10 (10) | melee | B |
| `k_rright_left` | rom_right | mac_left | first_contact | first contact 09:30 (15) | melee | A |
| `k_rright_pursuit` | rom_right | mac_left | engaged | 09:40-10:10 (20) | melee | B |
| `k_tribune_rear` | tribune | mac_right | first_contact | first contact 10:15 (20) | flank_or_rear | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_right_charge`: Philip's right, 'charging down hill and superior in weight', meets the Roman left (Polybius 18.24.8-18.25.2 [V]; Livy 33.9.1 [V]). Time: existing window 08:30-09:20, design.
- `k_right_push`: The phalanx drives the Roman left down the slope; 'some having already fallen and the rest slowly retiring' (Polybius 18.25.2-3 [V]); still pressing when the tribune strikes (18.26.2-3 [V]). Window: disposition cyn_d0900 to cyn_d1015.
- `k_rright_waits`: Flamininus orders his right 'to remain where they were, and the elephants in front of them' (Polybius 18.23.8 [V]; Livy 33.8.6 [V]) until he sees his left give way (18.25.3-4).
- `k_rright_left`: The Roman right, elephants first, strikes the Macedonian left as it tops the ridge in column (Polybius 18.25.5-7 [V]; Livy 33.9.3-4 [V]). Time: disposition cyn_d0930.
- `k_rright_pursuit`: The broken left is pursued up onto the ridge tops (Polybius 18.26.6 [V]). Contact with fugitives counts.
- `k_tribune_rear`: A tribune with about twenty maniples leaves the victorious right and charges the rear of Philip's phalanx (Polybius 18.26.1-4 [V]; Livy 33.9.8 'parvo circuitu' [V]). First contact on a flank or rear face. Time: disposition cyn_d1015.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `cyn_d0830_mac_right`: deployment (at the start)
- `cyn_d0830_mac_left`: deployment (at the start)
- `cyn_d0830_rom_left`: deployment (at the start)
- `cyn_d0830_rom_right`: deployment (at the start)
- `cyn_d0900_rom_right`: deployment (on its starting ground (17 m), before contact, max z 0.08)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `rom_losses`, `ratio`.
