# Grading reference: Zama (October 202 BC)

Companion to `scenarios/zama.json` and `docs/research/conduct/zama.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim. Checkpoint ids are prefixed `zm_` to avoid clashing with existing `checkpoints` ids in the JSON.

Source status for this file.
- Polybius 15 via Thayer (`penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html`), one WebFetch this session. The tool returns a model summary, not verbatim text, and several section numbers (e.g. 15.9.5-6) are missing from the page. Cited this session: 15.9.2, 15.9.7, 15.9.9-10 (as summarised), 15.10.2, 15.11.5, 15.11.12, 15.16.2-4 (as summarised).
- Livy 30 via Wikisource (`From_the_Founding_of_the_City/Book_30`), two WebFetch passes (offset 0 and offset 100000). Also summaries. Cited this session: 30.32 (summary), 30.33 (verbatim quotes, as reported by the tool), 30.34 (summary), 30.35 (summary, including the casualty figures).
- Not re-verified this session: Polybius 15.14.5-9 casualty figures (carried from the conduct doc, which read them in an earlier session). No web searches were used.

---

## 1. Aims of each side

### Carthage (Hannibal)

- **Aim, battle:** break the Roman line by disorder, then fix the Romans and enclose them. Polybius 15.16.2: the arrangement is "in order to throw the enemy into confusion and break his ranks" [H, WebFetch summary of 15.16.2]. Polybius 15.16.3 adds that the Romans should be "fatigued by their exertions" before the final engagement, and that the Carthaginians, "hemmed in on both sides", should be compelled "to stand fast and fight" [H, summary of 15.16.3].
- **Aim, reserve:** keep the veterans fresh for the decisive moment. Polybius 15.16.4: the troops should "with undiminished strength and spirit make use of their qualities at the proper time" [H, summary]. This is the source for holding the third line (see conduct doc 7.1 on whether they were committed).
- **Aim, morale and framing:** Polybius 15.11.12: Hannibal's speech aims "to confirm their reputation for invincibility" [H, summary of 15.11.12]. Livy 30.32: the order of the day is that "the whole world will be the prize of victory" [M, indirect speech, summary].
- **Elephants:** Livy 30.33 (verbatim, as reported): "To make his line look more menacing Hannibal posted his elephants in front" [H]. The elephants are a shock and display weapon, not a planned envelopment tool.
- **Willing to pay:** the front (elephants, mercenaries) and most of the second line. Polybius 15.14.9 and Livy 30.35 give about 20,000 Carthaginian dead, and Livy says the prisoners were "almost as many" [H, as read in conduct doc; Livy 30.35 summary this session].

### Rome (Scipio)

- **Aim, war:** end the war by winning the battle. Polybius 15.10.2, in Scipio's speech: the victory will give "the undisputed command and sovereignty of the rest of the world" [H, summary of 15.10.2]. Livy 30.32: Scipio "assured them" that "the end of the war and of their labours had come" [M, summary].
- **Aim, tactical:** get through the elephant charge without losing the line. Livy 30.33 (verbatim): Scipio "placed a considerable interval between the maniples" so that "there might be space for the enemy elephants to be driven through" [H]. Polybius 15.9.7: the principes were placed behind the hastati because of "the large number of the enemy's elephants" [H, summary of 15.9.7]. Polybius 15.9.9-10: the velites are told to open the action and fall back if forced by the elephant charge [H, summary].
- **Aim, cavalry:** defeat the Carthaginian horse first, then bring the cavalry back on the Carthaginian rear. Livy 30.34-35 (summary): Laelius and Masinissa "returned from the pursuit at the right moment and attacked the enemy in the rear", which "at last decided the action" [H, summary]. Polybius 15.14.7-8 gives the same sequence [H, as read in conduct doc].
- **Willing to pay:** the velites in the lanes (Polybius 15.12.3; Livy 30.33) and a long infantry contest (Polybius 15.14.5-6 "for long doubtful") [H, as read in conduct doc].

### Disputed or unsourced

- The "offset lanes" reading (principes behind the gaps rather than behind the hastati). The conduct doc says the Polybius 15.9.7 text "says the principes stood behind the hastati, not aligned with the gaps". The fetch this session gives "directly behind the hastati's intervals", which if anything points to alignment with the gaps. The two readings are not reconciled. Do not grade lane offset.
- Scipio's re-formed line extending to the wings (JSON script at 07:30). No source read this session states it. The conduct doc gives it as [M]. Not used for position grading.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Both sides' aims are stated in the sources, and the outcome is agreed by Polybius and Livy: a Roman victory with the Carthaginian army destroyed and Hannibal's army enclosed from the rear (Polybius 15.14.7-9; Livy 30.35). This is the most reliable thing to grade. |
| position | **2** | The rear envelopment is attested by both sources (Polybius 15.14.7-8; Livy 30.35), so the rear positions of the two cavalry commands are worth checking. The lanes, the elephant line and the second line are described only in relative terms (Livy 30.33 verbatim; Polybius 15.9.7). Coordinates below are derived from the JSON frame, not from the sources. Weight held at 2 rather than 3 for that reason. |
| event | **1** | No ancient source gives a clock time. All times in the JSON and in this file are design windows. The only sequence that is attested is order, not time: cavalry rout, then infantry contest, then cavalry return (Polybius 15.12.5-6, 15.14.5-8; Livy 30.34-35). |
| losses | **2** | Both sources give 20,000 Carthaginian dead, Livy "almost as many" captured, and 1,500 Roman dead (Livy 30.35; Polybius 15.14.9). The bands are reliable. Point values are not used. Weight held at 2 because the Carthaginian total in the sim (40,500) is close to the dead-plus-captured figure in the sources, which leaves almost no survivors (see section 4). |
| leaders | **2** | Hannibal's escape is implied by Polybius and Livy not recording his death; no source states the escape outright [M]. Scipio's survival is not contradicted. Laelius and Masinissa's roles are attested (Polybius 15.12.5-6; 15.14.7-8). Weight 2 because the leader outcomes are inferred from silence rather than stated. |

**Ready-to-paste:**

```json
{"grading": {"objective": 3, "position": 2, "event": 1, "losses": 2, "leaders": 2, "note": "Both sources agree on the Roman victory, the Carthaginian destruction and the rear attack by the cavalry; the sources give no clock times, so event weight is lowest. Position rests on the attested rear envelopment and on coordinates derived from the scenario frame, not on source coordinates. Losses use bands; the sim's Carthaginian strength (40,500) is close to the dead-plus-captured sum in the sources, which is flagged as a conflict. Hannibal's escape is inferred from silence."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map is 5600 x 3600 m (`map.width`, `map.height`).
- Roman line sits at y 1310-1470 (triarii 1310, principes 1355, hastati 1400, velites 1470). Romans face +y (`facing` 180), with their rear at small y.
- Carthaginian line sits at y 1720-2200: elephants 1750, slingers 1720, mercenaries 1810, second line 1960, veterans 2200. Carthaginians face -y (`facing` 0), with their rear at large y, beyond y 2200.
- Carthaginian left (west) is the Numidian allies, `car_cav_l`, x 1480-1840. Carthaginian right (east) is the Carthaginian horse, `car_cav_r`, x 3760-3940.
- Roman left (east) is Laelius, `rom_cav_l`, x 3830-3980. Roman right (west) is Masinissa, `rom_cav_r`, x 1290-1770.
- The veterans span x 2000-3600 (W from 2000 to 2800, E from 2800 to 3600). The second line spans x 1900-3700.

The two checkpoints on the cavalry return use points inside the rear space behind the veterans. They do not use the script's via or target points.

### Checkpoints

```json
{"id": "zm_cav_l_rear_east", "grade": "B", "kind": "position", "command": "rom_cav_l", "at": "08:25", "pos": [3700, 2350], "tol": 250, "desc": "Laelius's Italian horse back on the Carthaginian rear on the east flank, after the pursuit. Polybius 15.14.7-8 (cavalry return and rear attack, as read in conduct doc) [H]; Livy 30.35 'returned from the pursuit at the right moment and attacked the enemy in the rear' [H, summary]. Derivation: the east end of the veterans' line is x 3600 at y 2200 (scenario JSON, car_vets E); the point is 100 m beyond that end and 150 m behind the veterans' line, in the free ground at the Carthaginian rear. Time 08:25 is a design window: 15 min after the 08:10 return order, to allow the ride back. Not the script's target point."}
```

```json
{"id": "zm_cav_r_rear_west", "grade": "B", "kind": "position", "command": "rom_cav_r", "at": "08:25", "pos": [1700, 2350], "tol": 300, "desc": "Masinissa's Numidians back on the Carthaginian rear on the west flank, after routing the Numidian allies. Polybius 15.14.7-8 [H, as read in conduct doc]; Livy 30.35 [H, summary]. Derivation: the west end of the veterans' line is x 2000 at y 2200 and the west end of the second line is x 1900 at y 1960; the point is 300 m west of the veterans' start and 150 m behind their line. Tolerance 300 covers the uncertainty in the west edge of the rear. Time 08:25 is a design window (see zm_cav_l_rear_east)."}
```

```json
{"id": "zm_vets_deploy_rear", "grade": "C", "kind": "position", "command": "car_vets", "at": "07:00", "pos": [2800, 2150], "tol": 120, "desc": "Hannibal's veterans from Italy placed behind the second line by about a stade. Polybius 15.11.2 'more than a stade' behind the second line [H, as read in conduct doc]. Attic stade about 185 m (conduct doc), so the line is about 1960 + 185 = 2145 m. Tolerance 120 m covers the spread in the stade's length and the sim's centroid. Grade C: a deployment check, not an outcome, and the stade's length is an approximation."}
```

```json
{"id": "zm_second_holds", "grade": "C", "kind": "position", "command": "car_second", "at": "07:40", "pos": [2800, 1960], "tol": 150, "desc": "The Libyan and Carthaginian second line keeps its position while the principes engage it, and does not give way until the cavalry return. Polybius 15.14.5-6 'for long doubtful' [H, as read in conduct doc]; Livy 30.34: the second line 'did not support' the auxiliaries [H, summary]. Position is the second line's deployment line (JSON car_second, y 1960). Grade C: the source says the contest was doubtful, not that the line held an exact position; this tests the design choice that the second line is held rather than advanced."}
```

What is not checkpointed, and why:
- The elephant line turning onto the Carthaginian left (Polybius 15.12.1-2; Livy 30.33). The sources give a direction, not a distance, so no coordinate or tolerance can be defended. It belongs in the event and loss checks.
- The Roman lanes and the velites' retirement through them (Livy 30.33 verbatim; Polybius 15.9.9-10). The lane width is not given in any source read, so no position is defensible.
- The mercenary survivors forced toward the wings. The conduct doc cites this to Polybius "13.3-4 and 13.9-10". Zama is in Book 15, so that citation looks wrong. The statement could not be verified this session, and no position check is given.

---

## 4. Prisoner and killed checks

### Starting strength (sum of count x men from `scenarios/zama.json`)

Roman and allied (`rom`):
- rom_vel 30 x 200 = 6,000
- rom_hast (W 15 + E 15) x 320 = 9,600
- rom_prin_w 15 x 320 = 4,800 and rom_prin_e 15 x 320 = 4,800 (total 9,600)
- rom_tri_w 15 x 160 = 2,400 and rom_tri_e 15 x 160 = 2,400 (total 4,800)
- rom_cav_l 5 x 300 = 1,500
- rom_cav_r 12 x 330 = 3,960
- **Total 35,460** (foot 29,400; horse 5,460)

Carthaginian (`car`):
- car_eleph 20 x 12 = 240 (see the scale flag below)
- car_sling 6 x 500 = 3,000
- car_mercs (12 + 12) x 360 = 8,640
- car_second (15 + 15) x 400 = 12,000
- car_vets (15 + 15) x 400 = 12,000
- car_cav_l 8 x 330 = 2,640
- car_cav_r 6 x 330 = 1,980
- **Total 40,500** (of which elephants 240, foot 35,880, horse 4,620)

Assumption: `count` is the number of elements and `men` is men per element, so the total is count x men. This matches the conduct doc's Carthaginian mercenary figure (about 12,000 with the slingers: 8,640 + 3,000 = 11,640).

**Scale flag, elephants:** the JSON gives `car_eleph` as 20 elements x 12 men, i.e. 20 elephants, not 80. The sources give 80 elephants (Polybius 15.11.1, "over eighty"; Livy 30.33, "eighty altogether"). The count of elephants in the JSON does not match the sources. Elephants are excluded from the loss checks below, so this does not affect the fractions. The loss checks use the men-based total.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Carthaginian dead | Polybius 15.14.9 (as read in conduct doc); Livy 30.35 "above 20,000" | 20,000 | 20,000 / 40,500 = **0.494** |
| Carthaginian dead, modern | conduct doc (Carey/Goldsworthy as cited) | 15,000-20,000 | 0.370-0.494 |
| Carthaginian captured | Livy 30.35 "almost as many"; Polybius 15.14.9 "nearly the same number" | about 15,000-20,000 | 0.370-0.494 |
| Roman dead | Polybius 15.14.9 "more than fifteen hundred"; Livy 30.35 "1500" | 1,500 | 1,500 / 35,460 = **0.042** |
| Carthaginian dead + captured | sum of the two rows above | about 30,000-40,000 | 0.74-0.99 |

Conflict: 20,000 dead plus about 20,000 captured is 40,000, which is the whole sim Carthaginian army (40,500). This leaves almost none of the army alive, which conflicts with the veterans' survival in the Polybius narrative and with Livy's description of the second line not being destroyed. The conduct doc flags this as [L]. The checks below use the dead and captured figures separately, with bands wide enough for both readings. The combined figure is not graded.

Roman captured: no source figure is read this session. No check is given.

Elephants captured: Livy 30.35 gives 11 of 80 (0.14). Polybius gives no count. Not graded here: the sim has 20 elephant elements, so the fraction does not carry over until the scale flag is resolved.

### Checks

```json
{"id": "zm_car_killed", "grade": "B", "kind": "losses", "side": "car", "count": "killed", "min": 0.37, "max": 0.60, "desc": "Carthaginian killed about 15,000 to 20,000+ of 40,500 (sim start). Low end 15,000 / 40,500 = 0.370 (modern estimate, conduct doc). High end 20,000 / 40,500 = 0.494 (Polybius 15.14.9 and Livy 30.35 'above 20,000'); the 0.60 upper bound covers 'above' in Livy (24,300). Source: Polybius 15.14.9 as read in conduct doc; Livy 30.35 [H, summary]."}
```

```json
{"id": "zm_car_captured", "grade": "B", "kind": "losses", "side": "car", "count": "captured", "min": 0.30, "max": 0.50, "desc": "Carthaginian captured 'almost as many' as the dead (Livy 30.35) or 'nearly the same number' (Polybius 15.14.9). Band 0.30-0.50 of 40,500 is 12,150 to 20,250, which covers the modern 15,000-20,000 band and the 'nearly as many' reading. The combined dead-plus-captured total would exceed the sim's army at the high end; see the conflict note in section 4."}
```

```json
{"id": "zm_rom_killed", "grade": "B", "kind": "losses", "side": "rom", "count": "killed", "min": 0.02, "max": 0.08, "desc": "Roman dead about 1,500 (Polybius 15.14.9 'more than fifteen hundred'; Livy 30.35 '1500'). 1,500 / 35,460 = 0.042. Band 0.02-0.08 is 709 to 2,837 men, which matches the scenario's absolute band 500-3,000 at the sim's strength."}
```

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 1, "losses": 2, "leaders": 2, "note": "Both sources agree on the Roman victory, the Carthaginian destruction and the rear attack by the cavalry; the sources give no clock times, so event weight is lowest. Position rests on the attested rear envelopment and on coordinates derived from the scenario frame, not on source coordinates. Losses use bands; the sim's Carthaginian strength (40,500) is close to the dead-plus-captured sum in the sources, which is flagged as a conflict. Hannibal's escape is inferred from silence."}}
```

---

## Open items

- Elephant scale: `car_eleph` is 20 elements x 12 men in the JSON, against 80 elephants in the sources. Decide whether the element count or the men value should change. Elephant checks are not graded until this is resolved.
- Polybius 15.9.7 lane offset: the conduct doc and this fetch disagree on whether the principes sat behind the gaps or behind the hastati. Re-check the Greek.
- Polybius 15.9.5-6 are missing from the fetched page. Re-check against a full text before grading the lane arrangement.
- Conduct doc citation "Polybius 13.3-4 and 13.9-10" for the second line refusing mercenary survivors looks wrong for a Zama passage (Book 15). Re-check.
- Carthaginian dead-plus-captured (about 40,000) against a 40,500 army: decide whether the sim's Carthaginian strength or the source figures should move. The checks above are set so either reading passes.
- Existing scenario checkpoint `car_losses` (0.45-1.0, dead plus captured) is consistent with these bands. Existing `ratio` (8-40) is consistent with 20,000 / 1,500 = 13.3. No change needed to those.

---

## Disposition keyframes (realism review, 2026-11, group rvR)

Source status: Polybius 15.9-16 (Shuckburgh, Perseus TEI text, read in full) and Livy 30.33-35 (Spillan, Perseus TEI text, read in full) are **[V]**. Clock times are design.

Corrections to the notes above from the full texts:
- Polybius 15.9.7 [V]: the principes stood "not ... to cover the intervals between those of the hastati as the Roman custom is, but immediately behind them at some distance" — behind the hastati, so the lanes ran straight through. The scenario has this right; the open item on the "offset lanes" is settled.
- Polybius 15.12.7 [V]: "except Hannibal's army of Italy, which remained in its original position". The scenario ordered the veterans to advance on the hastati when the second line engaged; no source says so. Fixed (see the review).
- The fugitives refused by the rear line: Polybius **15.13.9-10** [V] (not "13.3-4"), and Livy 30.34.9 [V].
- Polybius 15.14.3-4 [V]: Scipio drew up the hastati opposite the enemy centre and brought the principes and triarii in close order "into line with the hastati on either flank". Livy 30.34.11 [V]: "brought the principes and triarii to the wings".
- Livy's version differs: the final fight is against the second line (Carthaginians and Africans), the Italians standing behind "a moderate interval" (30.33.6, 30.34.12-13, 30.35.9). Polybius is followed.

### Frame
Armies face north-south on open level ground (Polybius 15.14.8 [V] "the ground was quite level"); Roman centre x 2800; hastati y 1400, principes 1355, triarii 1310; mercenaries y 1810, second line 1960, veterans 2200 ("somewhat more than a stade" behind, Polybius 15.11.2 [V]). No source gives frontages, so `front` is not graded.

### Keyframes

| id | command | at | components (sd) | basis |
|---|---|---|---|---|
| zd0630_* (12) | every main command | 06:30 | pos (150; veterans 100), facing (10) | order of battle, Polybius 15.9.6-9, 15.11.1-3; Livy 30.33 [V] |
| zd0730_rom_hast | hastati | 07:30 | pos [2800,1640] (150), facing (20) | the lines close, Polybius 15.12.7-9 [V] |
| zd0730_car_vets | veterans | 07:30 | pos [2800,2200] (100), facing (15) | "remained in its original position", Polybius 15.12.7 [V] |
| zd0730_car_second | second line | 07:30 | pos [2800,1980] (120), facing (20) | did not support the mercenaries, Polybius 15.13.3; even retired, Livy 30.34.5 [V] |
| zd0830_rom_hast | hastati | 08:30 | pos [2800,2050] (150), facing (20) | re-formed "opposite the enemy's centre", Polybius 15.14.2-3 [V] |
| zd0830_rom_prin_w/e, rom_tri_w/e | principes, triarii | 08:30 | pos on the wings of the hastati at y 2050 (250-300), facing (25) | Polybius 15.14.3-4, Livy 30.34.11 [V] |
| zd0830_car_vets, zd0900_car_vets | veterans | 08:30, 09:00 | pos [2800,2200] (100-120), facing (15-20), spread (20-25) | "falling dead without giving way a step", Polybius 15.14.6 [V] |
| zd0900_rom_hast | hastati | 09:00 | pos [2800,2110] (150), facing (20) | in contact with the veterans, Polybius 15.14.5-6 [V] |
| zd0930_rom_cav_l/r | Laelius, Masinissa | 09:30 | pos behind the veterans (350), facing 0 (45) | return and charge the rear, Polybius 15.14.7, Livy 30.35.1 [V]; which flank each came round is not given |

Timing: elephants about 07:00 (scenario); mercenaries and second line beaten 07:15-08:00; the clearing of the wounded, the recall and the re-forming (Polybius 15.14.1-4) put the second clash at 08:30-09:00 and the cavalry's return after "a long time" at 09:30. Design times.

Replaced: `zm_cav_l_rear_east`, `zm_cav_r_rear_west`, `zm_vets_deploy_rear`, `zm_second_holds` (their content is in the keyframes above).

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Polybius 15.9-16 and Livy 30.33-35 [V]: the elephants went down the lanes and onto the velites; Laelius routed the Carthaginian horse and Masinissa the Numidian allies, and both pursued off the field; the hastati beat the mercenaries, then fought the second line; Hannibal's veterans stood 'in their original position' until Scipio re-formed and closed with them; the horse returned 'after a long time' and fell on their rear. Clock times are those of the disposition section (elephants about 07:00, the second clash 08:30-09:00, the cavalry return 09:30).

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_elephants` | car_eleph | rom_vel, rom_hast | first_contact | first contact 06:55 (15) | melee | B |
| `k_laelius` | rom_cav_l | car_cav_r | first_contact | first contact 07:00 (15) | melee | B |
| `k_masinissa` | rom_cav_r | car_cav_l | first_contact | first contact 07:00 (15) | melee | B |
| `k_hast_mercs` | rom_hast | car_mercs | engaged | 07:20-07:45 (15) | melee | A |
| `k_second_line` | car_second | rom_hast | engaged | 07:45-08:05 (20) | melee | B |
| `k_vets_waited` | car_vets | rom_army | not_engaged | 06:30-08:15 (15) | melee | A |
| `k_cav_away` | rom_cav_l, rom_cav_r | car_mercs, car_second, car_vets | not_engaged | 07:30-09:10 (15) | melee | B |
| `k_vets_clash` | rom_hast, rom_prin_w, rom_prin_e, rom_tri_w, rom_tri_e | car_vets | first_contact | first contact 08:45 (20) | melee | A |
| `k_vets_fight` | rom_hast, rom_prin_w, rom_prin_e, rom_tri_w, rom_tri_e | car_vets | engaged | 09:00-09:30 (20) | melee | B |
| `k_cav_rear` | rom_cav_l, rom_cav_r | car_vets | first_contact | first contact 09:30 (20) | flank_or_rear | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_elephants`: The elephants charge; some run down the lanes, others fall on the velites (Polybius 15.12.1-4 [V]; Livy 30.33.13-15 [V]).
- `k_laelius`: Laelius charges the Carthaginian horse on the Roman left, thrown into confusion by the elephants (Polybius 15.12.5 [V]; Livy 30.33.16 [V]).
- `k_masinissa`: Masinissa strips the Carthaginian left of its Numidian horse (Polybius 15.12.2-3, 15.12.6 [V]; Livy 30.33.14 [V]).
- `k_hast_mercs`: The lines close; the hastati fight the mercenaries and drive them back (Polybius 15.12.7-15.13.4 [V]; Livy 30.34.1-4 [V]). Window: design (disposition zd0730_rom_hast).
- `k_second_line`: The second line fights both its own fleeing mercenaries and the hastati until the principes come up (Polybius 15.13.5-8 [V]; Livy 30.34.5-8 [V]). Window: design.
- `k_vets_waited`: Hannibal's army of Italy 'remained in its original position' and turned the fugitives away with levelled spears (Polybius 15.12.7, 15.13.9-10 [V]; Livy 30.34.9 [V]).
- `k_cav_away`: Laelius and Masinissa pursue the beaten horse off the field and return only after 'a long time' (Polybius 15.14.7 [V]; Livy 30.35.1 [V]): no contact with the Carthaginian infantry meanwhile.
- `k_vets_clash`: Scipio clears the field, re-forms with the principes and triarii on the wings of the hastati, and closes with the veterans (Polybius 15.14.1-6 [V]; Livy 30.34.11-13 [V]). Time: disposition zd0830/zd0900.
- `k_vets_fight`: The veterans fight 'falling dead without giving way a step' (Polybius 15.14.6 [V]). Window: design, from the clash to the cavalry's return.
- `k_cav_rear`: Laelius and Masinissa return and fall on the rear of Hannibal's line, which decides the battle (Polybius 15.14.7-8 [V]; Livy 30.35.1 [V]). First contact on a flank or rear face. Time: disposition zd0930_rom_cav_*.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `zd0630_rom_hast`: deployment (at the start)
- `zd0630_rom_prin_w`: deployment (at the start)
- `zd0630_rom_prin_e`: deployment (at the start)
- `zd0630_rom_tri_w`: deployment (at the start)
- `zd0630_rom_tri_e`: deployment (at the start)
- `zd0630_rom_cav_l`: deployment (at the start)
- `zd0630_rom_cav_r`: deployment (at the start)
- `zd0630_car_mercs`: deployment (at the start)
- `zd0630_car_second`: deployment (at the start)
- `zd0630_car_vets`: deployment (at the start)
- `zd0630_car_cav_l`: deployment (at the start)
- `zd0630_car_cav_r`: deployment (at the start)
- `zd0730_car_second`: deployment (on its starting ground (20 m), before contact, max z 0.14)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `car_dead`, `rom_losses`, `ratio`.
