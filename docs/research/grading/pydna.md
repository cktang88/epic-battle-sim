# Grading reference: Pydna (22 June 168 BC)

Companion to `scenarios/pydna.json` and `docs/research/conduct/pydna.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status. Read this session through WebFetch on the Perseus pages. The tool returns a model summary with quotations, not verbatim text, so quoted wording is as the summary gives it:
- Livy 44.40 (intentions, mule, hour, stream, guard), 44.41 (phalanx, gaps, elephants), 44.42 (losses, Perseus's departure, flight).
- Plutarch *Aemilius Paullus* 16 (intentions before the action) and 21 (losses, the 3,000 picked men).

Carried from the conduct doc, which checked Plutarch 18-20 directly: the Paelignian charge (20.1-3), the phalanx "uneven ground" passage (20.4), and the Romans falling back (20.3). Not re-verified here: Plutarch 19 (Perseus's conduct, via Polybius) and 22.

Confidence tags: **[F]** fetched this session (summary quotes); **[D]** carried from the conduct doc (checked there); **[C]** this file's reconstruction. Web searches used: 0.

---

## 1. Aims of each side

### Macedonia (Perseus)

- **Aim: fight on the plain near Pydna, but only on his own terms.** Plutarch 16: Perseus was "under the necessity of standing his ground there in front of Pydna and risking a battle", rejecting the option of "scattering his army about among the cities" [F]. The ground "afforded a plain for his phalanx, which required firm standing and smooth ground" [F]. He pitched camp and arranged his forces "purposing to confront the Romans as soon as they came up" [F].
- **Aim: strike while the Romans are tired.** Livy 44.40: Perseus reasoned that "the king would not be able to attack them as they were yesterday, wearied with their march" [F]. So his aim was to attack on the 22nd, not to wait.
- **Willing to pay:** a phalanx committed to open, level ground, with its flanks exposed to the Roman foot and horse. Plutarch 16 and Livy 44.40 do not describe him weighing the flank risk.

### Rome (L. Aemilius Paullus)

- **Aim: not to force the battle that day.** Livy 44.40: Paullus "held back because neither wood nor fodder had been brought into the newly-formed camp" [F]. Plutarch 16 says he remained "quietly in his position", which Perseus did not understand [F]. Plutarch 18 has him delaying the start [D].
- **Aim, once engaged: break the phalanx through its gaps.** Plutarch 20.4: Paullus sees "clefts and intervals" on uneven ground and sends cohorts in [D]. Livy 44.41: "wherever there were gaps the Romans worked their way amongst their ranks" [F].
- **Willing to pay:** the Paelignian contingent in the first clash, which Plutarch 20.1-3 has driven back with heavy losses [D].

**Neither side intended a general engagement on the 22nd.** Livy 44.40: "Against the intention of both commanders Fortune ... brought about a conflict" [F]. The sim script's `at` times for the river start (15:00) and the phalanx advance (15:20) therefore describe a meeting engagement that neither commander planned.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Both sides' aims are stated in Livy 44.40 and Plutarch 16 [F]. The outcome (Macedonian phalanx broken, Roman victory) is attested in Livy 44.41-42 and Plutarch 20-21 [F/D]. |
| position | **1** | No source gives coordinates or distances. The sim frame is derived from the deployment lines (Section 3). Only the rough-ground band and the contact line are grounded in source text. |
| event | **2** | Livy gives a start hour (mule "about three o'clock", 44.40 [F]) and the sequence (river, phalanx front, Paelignian charge, gaps, flight; 44.41-42 and Plutarch 20-21 [F/D]). The durations between phases are not sourced. Plutarch 16 says the rivers were shallow "in the latter end of summer" [F], which does not fit a 22 June date (see Section 6). |
| losses | **2** | Numbers are explicit: Livy 44.42 "as many as 20,000" dead, 6,000 taken at Pydna, 5,000 in flight; Plutarch 21 "over twenty-five thousand" dead; Romans "not more than 100" dead, "the majority were Paelignians" [F]. The bands are reliable, but the sim's denominators are design choices (Section 4), so weight 2. |
| leaders | **2** | Perseus leaving with the sacred cavalry for Pella is attested (Livy 44.42 [F]). His cowardice and the reasons for it come second-hand (Plutarch 19 via Polybius; Poseidonius [D]). The sim's `leave_field` is conditional on the leader being lost, which is a design choice, so the leader signal is weaker. |

Ready-to-paste:
```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 2, "leaders": 2, "note": "Both sides' aims and the phalanx's defeat are attested in Livy and Plutarch, but no source gives coordinates or phase durations, and the casualty denominators are design choices."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map 6400 x 4400 m. Macedonian phalanx on the plain at y 1850 (`mac_pl`, `mac_pc`, `mac_pr`, `mac_agema`), facing 180 (toward +y). Roman line at y 2720-2965, facing 0 (toward -y).
- `facing` 0 points to -y, 180 to +y. Macedonian `retreat_bearing` 0 (toward -y, away from the Romans). Roman `retreat_bearing` 180 (toward +y).
- Macedonian phalanx spans x 1570-3222. Roman legions span x 1560-3130. Nasica's column starts at x 400-1000, y 3150.
- **Rough ground (map.features).** One rocky rectangle covers x 1500-3300, y 2860-3200, just behind the Roman front. The circles of rocky terrain scattered across x 1450-3160 sit in the band y 2280-2600. The phalanx's advance crosses that band before it meets the Roman line. That is the uneven ground of Plutarch 20.4 [D] and the gap-forming ground the sim needs.

### Checkpoints

```json
{"id": "pyd_pc_contact", "grade": "B", "kind": "position", "command": "mac_pc", "at": "15:50", "pos": [2326, 2600], "tol": 200, "desc": "Phalanx centre has advanced into contact with the Roman front. Derivation: the Paelignian contingent stands at y 2720 (rom_pael deployment) and is driven back by the phalanx (Plutarch 20.1-3 [D]; Livy 44.41, a compact phalanx 'its strength was irresistible' [F]). For the Paelignians to be pushed back, the phalanx centre must be close to their line, 120 m short of it here. The point lies in the rocky band (y 2280-2600) that the phalanx crosses, so it tests the rough-ground step. Time: about 30 min after the script's phalanx advance at 15:20; the timing is a design window. Position is C-level; the direction (advance to contact) is B."}
```

```json
{"id": "pyd_agema_hold", "grade": "B", "kind": "position", "command": "mac_agema", "at": "16:50", "pos": [3126, 1850], "tol": 150, "desc": "The royal guard stays in its deployed position and fights where it stands. Plutarch 21 [F]: the three thousand picked men 'remained in order and kept on fighting, were all cut to pieces'. No script move is given for mac_agema, so the checkpoint tests that the sim does not retreat it. Derivation: centre of the deployment line x 3030-3222 at y 1850. It is a hold test, not a movement test."}
```

```json
{"id": "pyd_pc_flight", "grade": "C", "kind": "position", "command": "mac_pc", "at": "17:00", "pos": [2326, 1000], "tol": 500, "desc": "Phalanx centre remnant has fallen back well south of its line in the rout. Livy 44.42 [F]: the infantry 'threw away their arms and fled to the shore', some into the water, and sought the fleet. The sources give no distance or sea bearing. The point uses Macedonian retreat_bearing 0 (scenario frame), so the direction is circular and only the existence of a rout is sourced. Grade C. Tolerance is wide for that reason."}
```

What is not checkpointed, and why: the Roman first line falling back to the rough ground (Plutarch 20.3 [D], "the rest begin to fall back"). The source gives no distance, and Livy 44.41 describes the Romans advancing, not retreating. No defensible coordinate exists for it. The Nasica column's route is a script waypoint, so checking its position would restate the script.

---

## 4. Prisoner and killed checks

### Starting strength (sum of count x men from `pydna.json`)

Macedonian (`mac`):
- mac_pl 28 x 256 = 7,168
- mac_pc 28 x 256 = 7,168
- mac_pr 24 x 256 = 6,144
- mac_agema 12 x 250 = 3,000
- mac_light_w 8 x 250 = 2,000
- mac_light_e 6 x 250 = 1,500
- mac_cav 16 x 250 = 4,000 (never engages; Livy 44.42 and PY-3)
- mac_thracians 4 x 200 = 800
- **Total 31,780.** Excluding cavalry: 27,780.

Roman and allied (`rom`):
- alaS, leg2, leg1, alaD: each 10x150 + 10x150 + 10x75 + 5x300 = 5,250; total 21,000
- rom_pael 5 x 200 = 1,000
- rom_cav 6 x 200 = 1,200
- rom_cav_r 8 x 200 = 1,600
- rom_guard 2 x 300 + 2 x 60 = 720
- rom_nasica 20 x 200 + 1 x 120 = 4,120
- **Total 29,640**

Assumption: `count` is the number of elements and `men` is men per element, as in the cannae file.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Macedonian killed | Livy 44.42 [F] | "as many as 20,000" | 20,000 / 31,780 = **0.629** (0.720 of 27,780 without cavalry) |
| Macedonian killed | Plutarch 21 [F] | "over twenty-five thousand" | 25,000 / 31,780 = **0.787** |
| Macedonian captured | Livy 44.42 [F] | 6,000 at Pydna + 5,000 in flight = 11,000 | 11,000 / 31,780 = **0.346** |
| Macedonian dead + captured | Livy 44.42 [F] | 31,000 | 31,000 / 31,780 = **0.975** (existing `mac_losses` max 0.97 is just below this) |
| Roman killed | Livy 44.42 [F] | "not more than 100" | 100 / 29,640 = **0.0034** |
| Roman killed | Plutarch 21 [F] | 100 (Poseidonius) or 80 (Nasica) | 80 / 29,640 = 0.0027 to 0.0034 |
| Paelignian killed | Livy 44.42 [F] | "the majority were Paelignians" of up to 100 | at least 41 / 1,000 (0.041) to 100 / 1,000 (0.10), for rom_pael |

Caveat: Livy's Roman dead are only "most" Paelignian. Some of them may come from the river guard (rom_guard), not rom_pael, so the Paelignian command bound is an estimate, not a count.

### Checks

```json
{"id": "pyd_mac_killed", "grade": "B", "kind": "losses", "side": "mac", "count": "killed", "min": 0.55, "max": 0.85, "desc": "Macedonian dead about 63-79% of the sim's 31,780. Livy 44.42 'as many as 20,000' = 0.629; Plutarch 21 'over twenty-five thousand' = 0.787. Band 0.55-0.85 covers both with headroom. Denominator includes the 4,000 cavalry that never fights (per Livy 44.42); without them 20,000-25,000 is 0.72-0.90 of 27,780, so the band would need to move up if cavalry is excluded."}
```

```json
{"id": "pyd_mac_captured", "grade": "B", "kind": "losses", "side": "mac", "count": "captured", "min": 0.28, "max": 0.40, "desc": "Macedonian prisoners 11,000 = 0.346 of 31,780. Livy 44.42 [F]: 6,000 who fled to Pydna fell into enemy hands, plus 5,000 captured in flight. Band 0.28-0.40 is about 8,900-12,700 men."}
```

```json
{"id": "pyd_rom_killed", "grade": "B", "kind": "losses", "side": "rom", "count": "killed", "min": 0.002, "max": 0.005, "desc": "Roman dead 80-100 = 0.0027-0.0034 of 29,640. Livy 44.42 'not more than 100'; Plutarch 21 '100 (Poseidonius), 80 (Nasica)'. Band 0.002-0.005 is 59-148 men. Existing rom_losses max 0.05 (all losses, including wounded) is consistent."}
```

```json
{"id": "pyd_pael_killed", "grade": "C", "kind": "losses", "command": "rom_pael", "count": "killed", "min": 0.04, "max": 0.10, "desc": "Paelignian contingent (rom_pael, 5 x 200 = 1,000) loses 4-10% dead. Livy 44.42 [F]: of Roman dead (not more than 100) 'the majority were Paelignians', so at least 41 and at most 100. 41/1000 = 0.041; 100/1000 = 0.10. Grade C: 'majority' is not a count, and the river guard was also Paelignian (Livy 44.40), so some dead may be in rom_guard."}
```

```json
{"id": "pyd_agema_killed", "grade": "B", "kind": "losses", "command": "mac_agema", "count": "killed", "min": 0.8, "max": 1.0, "desc": "Royal guard (12 x 250 = 3,000) killed 80-100%. Plutarch 21 [F]: the three thousand 'remained in order and kept on fighting, were all cut to pieces'. Existing agema_dies (losses min 0.8) is the same claim without the count type."}
```

### Note on the existing scenario checkpoints

- `mac_losses` (min 0.55, max 0.97) is not wrong, but the Livy total (31,000 dead plus captured) is 0.975 of 31,780. If the sources are taken as the target, the max should be 0.98. Left unchanged here.
- `rom_losses` max 0.05 is consistent with 100/29,640.
- `ratio` (`mac:rom` min 15.0): Livy's 20,000 / 100 = 200, so the minimum holds easily. Plutarch's 25,000 / 80 = 312. The check is weak; a maximum would be more informative.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 2, "leaders": 2, "note": "Both sides' aims and the phalanx's defeat are attested in Livy and Plutarch, but no source gives coordinates or phase durations, and the casualty denominators are design choices."}}
```

---

## 6. Corrections and discrepancies found

1. **Roman elephants.** The conduct doc's section 0 says Roman elephants are unresolved. Livy 44.41 [F] says Paullus "brought up the elephants and the cohorts of allied troops", and that the Macedonian elephants "were of no use whatever". Roman elephants are attested in Livy 44.41 (not only in a secondary summary). The sim has no elephant units, so this is a gap in the model, not in the grading.
2. **Start time.** The scenario starts at 14:30 and the first script event (rom_guard attack) is at 15:00. Livy 44.40 [F] puts the mule's escape "about three o'clock". Start at 14:30 is consistent with a 15:00 river incident only if the skirmish takes time to begin. Fine as is.
3. **Season.** Plutarch 16 [F] says the rivers were shallow "in the latter end of summer", which does not fit a date of 22 June. The scenario date (-0168-06-22) follows the secondary date. Not changed here; flag for the author.
4. **Paelignians in two places.** The sim has Paelignians in `rom_guard` (river guard, Livy 44.40 has two cohorts, Marrucini and Paelignians) and in `rom_pael` (the front-line charge, Plutarch 20.1). Both are sourced, but the sources do not say whether the river guard and the charge are the same troops. The `pyd_pael_killed` check assumes they are separate.
5. **Perseus's departure source.** The conduct doc cites Plutarch 21 for the departure. Plutarch 21 [F] does not mention Perseus. The departure is in Livy 44.42 [F] ("already on his way to Pella with his 'sacred' cavalry").
6. **Roman dead.** Livy 44.42 [F] adds "the majority were Paelignians". The conduct doc's P3 estimate of 50-70 Roman dead in the charge is consistent with this, but is not sourced.

---

## 7. Source list

- Livy 44.40, 44.41, 44.42 (Perseus, Roberts): https://www.perseus.tufts.edu/hopper/text?doc=Liv.+44.40 ; ...44.41 ; ...44.42
- Plutarch, *Aemilius Paullus* 16, 21: https://www.perseus.tufts.edu/hopper/text?doc=Plut.+Aem.+16 ; ...+21
- Plutarch 18-20 and 22, and Livy's sequence: as carried in `docs/research/conduct/pydna.md`, which checked them directly.

---

## Disposition keyframes (realism review, 2026-11, group rvR)

Source status: Plutarch *Aemilius* 16-22 (Perrin, Thayer, read in full) and Livy 44.40-42 (Spillan, Perseus TEI text, read in full) are **[V]**. Clock: Livy 44.40.2 "about the ninth hour" for the loose horse; Plutarch 22.1 "began fighting at three o'clock in the afternoon, and were victorious within an hour" [V].

Corrections to the notes above and to the scenario from the full texts:
- **Phalanx order.** Livy 44.40.5 [V]: the Leukaspides were "the middle of the army"; the Chalkaspides were "placed next to the other on the right wing". The Macedonians face south, so their right is the west. The scenario had the Chalkaspides (`mac_pr`, "Phalanx right") at the east end and the Leukaspides (`mac_pl`, "left") at the west end: the labels were read as screen left and right. Fixed by swapping their frontages.
- **The legions.** Livy 44.41.1-2 [V]: Paullus led one legion against the Chalkaspides; L. Albinus led the second legion against the Leukaspides in the centre. The scenario's Legio I (Paullus) stood east of Legio II. Swapped.
- **The Roman right.** Livy 44.41.3-4 [V]: "On the right wing, where the fight began, at the river, he brought forward the elephants, with the cohorts of allied cavalry; and from this quarter the retreat of the Macedonians first began." The river (x 4950) is on the Roman right, as in the map.
- **Nasica.** Plutarch 17.1 [V]: "Aemilius, after effecting a junction with Nasica, came down in battle array"; 18.4 and Livy 44.40.4 [V]: Nasica rides out to see the skirmish. His force was with the army. The scenario's "flank column" that marches round the hills to the phalanx's rear belongs to the march over Olympus days earlier (Plutarch 15-16). Fixed: his men stand as a reserve behind the Roman left and go in with the main body.
- **Contact.** "The first to be slain fell only two furlongs from the Roman camp" (Plutarch 18.9 [V]); "at two hundred and fifty paces from the Roman camp" (Livy 44.40.6 [V]). Both give about 370 m.
- **The Paelignians** fought the targeteers opposite them (Livy 44.40.7 [V]) and fell back "towards the mountain which the inhabitants call Mount Olocrus, though not yet in open flight" (44.40.8; Plutarch 20.5 [V]).
- **The 3,000 picked men** "remained in order and kept on fighting" and were cut to pieces (Plutarch 21.6 [V]): with the phalanx at the contact line, not on the start line. `pyd_agema_hold` (start line at 16:50) is replaced.

### Frame
The phalanx on the plain at y 1850 facing south, the Roman line at y 2750-2965 facing north, the camp in the foothills band (rocky, y 2860-3200), Mount Olocrus the hill at y 4200, the river on the Roman right (east). No source gives the starting separation; deployment positions have sd 150 m.

### Keyframes

| id | command | at | components (sd) | basis |
|---|---|---|---|---|
| pd1430_mac_pr/pc/pl | phalanx | 14:30 | pos (150), facing (10) | Livy 44.40.5 [V] |
| pd1430_leg1/leg2/alaS/alaD | Roman line | 14:30 | pos (150), facing (10) | Livy 44.41.1-2 [V] |
| pd1550_mac_pr/pc/pl | phalanx | 15:50 | pos at the Roman line y 2730 (150), facing (15), spread (12) | 370 m from the camp, Plutarch 18.9, Livy 44.40.6; still closed, Plutarch 20.6 [V] |
| pd1550_mac_agema | picked men | 15:50 | pos [3126,2720] (150), facing (20) | Plutarch 18.7, Livy 44.40.5-7 [V] |
| pd1600_rom_pael | Paelignians | 16:00 | pos [3300,2950] (200) | fell back toward Olocrus, Livy 44.40.8, Plutarch 20.5 [V] |
| pd1610_leg1/leg2 | legions | 16:10 | pos in the phalanx divisions they faced, y 2650 (200), facing (30) | into the gaps, Plutarch 20.7-9, Livy 44.40.9-44.41.2 [V] |
| pd1615_mac_agema | picked men | 16:15 | pos [3126,2720] (200), facing (30) | Plutarch 21.6 [V] |

Kept: `pyd_pc_flight` (a fugitive position, which a disposition cannot test). Replaced: `pyd_pc_contact` (now pd1550_mac_pc) and `pyd_agema_hold`.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Plutarch Aem. 16-22 and Livy 44.40-42 [V] (Perrin, Spillan): the battle began at the river over a loose horse; the phalanx struck the Paelignians first, then the legions; Paullus' legion went against the Chalkaspides and Albinus' against the Leukaspides, into the gaps of the phalanx; the 3,000 picked men fought on and were cut to pieces; Perseus' cavalry never engaged. Clock: Plutarch 22.1 'began fighting at three o'clock ... victorious within an hour'; Livy 44.40.2 'about the ninth hour'.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_river` | mac_thracians | rom_guard | first_contact | first contact 14:50 (20) | any | B |
| `k_phalanx_pael` | mac_pc, mac_agema | rom_pael | first_contact | first contact 15:40 (20) | melee | B |
| `k_phalanx_legions` | mac_pl, mac_pc, mac_pr | leg1, leg2, alaS, alaD | first_contact | first contact 15:50 (20) | melee | A |
| `k_leg1_chalk` | leg1 | mac_pr | engaged | 16:10-16:35 (20) | melee | A |
| `k_leg2_leuk` | leg2 | mac_pl | engaged | 16:10-16:35 (20) | melee | B |
| `k_agema_last` | mac_agema | roman | engaged | 16:15-16:40 (20) | melee | B |
| `k_cav_never` | mac_cav | roman | not_engaged | start-end (15) | melee | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_river`: The fight begins at the river over a loose horse: Thracians against the Roman river guard (Plut. Aem. 18.1-3 [V]; Livy 44.40.4-7 [V]). Time: 'about the ninth hour' (Livy 44.40.2).
- `k_phalanx_pael`: The phalanx comes on and strikes the Paelignians first; they fall back toward Mount Olocrus (Plut. Aem. 20.1-5 [V]; Livy 44.40.7-8 [V]).
- `k_phalanx_legions`: The phalanx meets the Roman line 'two furlongs from the Roman camp' (Plut. Aem. 18.9 [V]; Livy 44.40.6 [V]). Time: disposition pd1550_*.
- `k_leg1_chalk`: Paullus leads one legion against the Chalkaspides and breaks into the gaps of the phalanx (Livy 44.41.1-2 [V]; Plut. Aem. 20.7-9 [V]). Window: disposition pd1610_leg1, design.
- `k_leg2_leuk`: L. Albinus leads the second legion against the Leukaspides, 'the middle of the army' (Livy 44.41.1-2 [V], 44.40.5 [V]). Window: disposition pd1610_leg2, design.
- `k_agema_last`: The 3,000 picked men 'remained in order and kept on fighting' and were cut to pieces (Plut. Aem. 21.6 [V]). Window: disposition pd1615_mac_agema, design.
- `k_cav_never`: Perseus' cavalry never closes: the horse fled first and unhurt (Livy 44.42.2 [V]; grading PY-3), the king having ridden off to the city (Plut. Aem. 19 [V]).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `pd1430_mac_pr`: deployment (at the start)
- `pd1430_mac_pc`: deployment (at the start)
- `pd1430_mac_pl`: deployment (at the start)
- `pd1430_leg1`: deployment (at the start)
- `pd1430_leg2`: deployment (at the start)
- `pd1430_alaS`: deployment (at the start)
- `pd1430_alaD`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `rom_losses`.
