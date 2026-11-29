# Grading reference: Hydaspes (326 BC)

Companion to `scenarios/hydaspes.json` and `docs/research/conduct/hydaspes.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status. The conduct doc read Arrian Book V chapters XIII-XVIII directly (Chinnock, Wikisource). This session additionally fetched Book V chapter XII through WebFetch; the tool returns a model summary, so wording is as the summary gives it.

Confidence tags: **[F]** fetched this session (summary); **[D]** carried from the conduct doc (checked there); **[A-sec]** secondary or reported figure; **[C]** this file's reconstruction. Web searches used: 0. Gaps still open: Arrian V.9-11 and V.15 Porus's stated intention (not read in full), Curtius 8.13-14, Diodorus 17.87-88 (only footnote and secondary figures).

---

## 1. Aims of each side

### Macedonia (Alexander)

- **Aim: cross the Hydaspes by surprise and fight on the east bank.** Arrian V.12 [F]: the crossing was made from an island and headland while the army was kept out of sight, with Craterus's detachments to cross "breaking up the army as soon as they saw the Indians already involved in battle" [F]. Arrian V.13 [D]: Alexander crossed in a galley and found the ford in a storm.
- **Aim: defeat Porus's army before it concentrates.** Not stated in the fetched text in those words. Inferred from the diversion and from the split crossing, which makes sense only if Alexander wanted to engage the Indians piecemeal. Grade as **[C]**.
- **Aim: hold the phalanx until the Indian cavalry is disordered.** Arrian V.16 [D]: Alexander "resolved not to advance against the centre, in front of which the elephants had been posted," and held Seleucus, Antigenes and Tauron back "not to engage in the action until they observed the enemy's cavalry and phalanx of infantry thrown into disorder." This is the best-sourced Macedonian aim.
- **Willing to pay:** the crossing party's fatigue after a night in the storm, and a phalanx left idle on the field while the cavalry fights. Arrian does not describe him weighing those costs.

### Porus

- **Aim: meet the crossing on the east bank with the whole army and hold the line.** Arrian V.15 [D]: elephants "not less than a plethrum apart" in front, infantry behind, cavalry and chariots on the wings, with a few elephants left at camp to deter Craterus. That is a defensive array on the bank, not a plan to cut the crossing at the water.
- **"Block the crossing" is not sourced as stated.** Arrian V.12 [F] says the crossing went unnoticed by "the sentinels posted by Porus," and Livius [D] says Porus doubted the reports. The aim is therefore: stand the army against any crossing, not drive the Macedonians back into the river. Grade this **[A-sec]**.
- **Sent his son first.** Arrian V.14 [D]: the son's sortie was Porus's own choice of response, and it failed (see section 4).
- **Willing to pay:** the chariots and the son's force, committed early and piecemeal. Arrian V.14 and Livius treat this as a decision error, not a cost he accepted.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **2** | Alexander's delay of the phalanx (V.16) and the cavalry-first plan are [D]. Porus's "block" aim is not sourced as written; the array (V.15) supports "stand on the bank" only, so one aim is weaker than the other. |
| position | **1** | No source gives coordinates. Arrian's arrays (V.15, "not less than a plethrum") give the elephant spacing (30.8 m) and little else. Phalanx hold distance and the rear approach of Coenus are estimates. |
| event | **2** | The sequence is solid in Arrian: son's sortie, horse archers, cavalry battle, Coenus behind the Indian cavalry, elephants against the phalanx, rout, Porus's surrender (V.14-18 [D]). Phase durations are [E] (conduct doc section 4). Porus's wheel-back and surrender are in V.18 [D]. |
| losses | **3** | Arrian V.18 [D/F]: "little short of 20,000 infantry and 3,000 cavalry" Indian dead, and about 80 foot, about 20 Companions and about 200 other horse Macedonian dead (about 300). The Indian figure is a large count from the primary source. The Macedonian figure is a partial count ("of the 6,000 engaged in the first attack"). The Diodorus figure (12,000 Indian dead, 9,000 captured; about 980 Macedonian dead [A-sec]) is the low band. Weight 3 for the Indian side, 2 for the Macedonian. Taken together, 3. |
| leaders | **2** | Porus's wound, withdrawal and surrender by thirst through Meroes are in Arrian V.18 [D]. The sim's `porus_lives` checkpoint depends on that. Porus's son's death is only Livius [A-sec]. The Tarn reading of Coenus is disputed (conduct doc section 1.2), so the Coenus signal is weaker. Weight 2. |

Ready-to-paste:
```json
{"grading": {"objective": 2, "position": 1, "event": 2, "losses": 3, "leaders": 2, "note": "Arrian V.16 holds the phalanx back and V.18 gives the Indian dead (20,000 infantry plus 3,000 cavalry) and Porus's surrender, but Porus's 'block' aim is not stated in the fetched text, there are no coordinates, and the Macedonian dead are a partial count (about 300)."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map 7400 x 5600 m. Macedonian (`mac`) at low y: phalanx at y 850 (deployed), Companions at y 1450, horse archers at y 1180. Indian line at high y: elephants at y 2650, Indian infantry at y 2770-2810, Indian cavalry at y 2520-2760. Indian `facing` 0 points to -y, toward the Macedonians.
- Macedonian `retreat_bearing` 0 (toward -y). Indian `retreat_bearing` 180 (toward +y).
- River features at x 380-640, running north-south along the west edge. The Macedonian landing is on that side.
- Elephant line: 5 elements at x 2050 to 4600, y 2650, spacing about 30.8 m per beast (Arrian V.15 [D]).
- Indian left cavalry (`ind_cavl`) at x 900-1550, y 2760 (chariots at y 2520). Indian right cavalry (`ind_cavr`) at x 5050-5700, y 2760.

### Checkpoints

Positions are not script move targets. The script's own move and attack points (Companions to (2100,1620) and (1400,2500); phalanx to (3300,1950) and (3300,2650); Coenus to (5400,3400) via (6500,1900),(6300,3000); Craterus to (3000,3000); horse archers to (1800,1560)) are not restated here.

```json
{"id": "hyd_coenus_rear", "grade": "B", "kind": "position", "command": "mac_coenus", "at": "09:00", "pos": [5375, 3050], "tol": 300, "desc": "Coenus' hipparchies arrive in the rear of the Indian right-wing cavalry (ind_cavr, x 5050-5700, y 2760). Arrian V.17 [D]: 'Coenus also appeared with his men in their rear, according to his instructions.' The point sits 290 m behind that line, inside the flank, not at the script's route end (5400,3400). Note: the JSON and Arrian put Coenus on the Indian right, not the left as the grading brief suggested; this checkpoint follows the JSON and Arrian. Timing 09:00 is a design window after the 08:10 trigger."}
```

```json
{"id": "hyd_cavl_at_elephants", "grade": "B", "kind": "position", "command": "ind_cavl", "at": "09:30", "pos": [1900, 2700], "tol": 350, "desc": "Remnants of the Indian left cavalry are driven east against the western end of the elephant line (x 2050, y 2650). Arrian V.17 [D]: 'The Indians were scattered and driven to the elephants, as to a friendly wall, for refuge.' Position is derived from the elephant line's end and the rout direction. The tolerance is wide because Arrian gives direction only."}
```

```json
{"id": "hyd_phalanx_holds_short", "grade": "B", "kind": "position", "command": "mac_phalanx", "at": "08:20", "pos": [3300, 2050], "tol": 200, "desc": "The phalanx has not closed on the elephant line before the Indian cavalry is disordered. Arrian V.16 [D]: the phalanx is held back 'not to engage in the action until they observed the enemy's cavalry and phalanx of infantry thrown into disorder.' At 08:20 the script's disorder triggers (08:30 onward, or cavalry routed at 40 per cent) have not fired, so the phalanx should still be 400-700 m north of the elephant line (y 2650). The hold distance is an estimate (conduct doc section 3.3). Tests the hold, not a movement."}
```

```json
{"id": "hyd_horsearch_range", "grade": "C", "kind": "position", "command": "mac_horsearch", "at": "08:15", "pos": [1500, 2250], "tol": 300, "desc": "Dahae horse archers skirmish at range in front of the Indian left cavalry rather than charging into it. Arrian V.16 [D]: 'the horse archers, 1000 in number, were launched ... to disorder them by the incessant storm of arrows and by the charge of the horses.' Position is an estimate of arrow range (about 250-300 m) from the Indian left line at y 2520-2760. The script's launch is conditional (ind_son routed 0.6 or 08:05), so 08:15 is after it. Grade C: the range is not sourced."}
```

What is not checkpointed, and why: Porus's position after the wound (Arrian V.18 [D]: he "turned his elephant round and began to retire," then stopped to drink). No direction or distance is given, and the river's side relative to the Indian retreat bearing is unresolved, so no defensible coordinate exists. The existing `porus_lives` checkpoint covers survival.

---

## 4. Killed and captured checks

### Starting strength (sum of count x men from `hydaspes.json`)

Macedonian (`mac`):
- mac_alex: companion_cav 8 x 225 = 1,800; persian_heavy_cav 4 x 250 = 1,000. Subtotal 2,800.
- mac_horsearch: horse_archer 5 x 200 = 1,000.
- mac_coenus: companion_cav 2 x 500 = 1,000.
- mac_phalanx: hypaspist 1 x 1,500 + phalangite 2 x 1,500 = 4,500.
- mac_light: agrianian 2 x 350 + cretan_archer 2 x 400 = 1,500.
- mac_craterus: phalangite 2 x 1,500 = 3,000; greek_cav 2 x 500 = 1,000. Subtotal 4,000.
- **Total 14,800.** Cavalry 5,800 (Arrian's crossing party is 5,000 horse, 6,000 foot, so the JSON cavalry total is about 800 above that, and Craterus's force is included).

Indian (`ind`):
- ind_son: indian_cav 4 x 500 = 2,000; indian_chariot 2 x 240 = 480. Subtotal 2,480.
- ind_cavl: indian_chariot 2 x 270 = 540; indian_cav 4 x 450 = 1,800. Subtotal 2,340.
- ind_cavr: same as ind_cavl. Subtotal 2,340.
- ind_eleph: indian_elephant 5 x 68 = 340. (See note: `men` is 68 per element; the elephant count is 85 by the conduct doc, so 340 is a nominal count, not a headcount.)
- ind_inf: indian_infantry 10 x 2,000 + 2 x 2,000 + 2 x 2,000 = 28,000.
- **Total 35,500.** Cavalry in the JSON 5,600 (2,000 son + 1,800 + 1,800); Arrian V.15 gives Porus 4,000 cavalry, and Ptolemy's 2,000 for the son would make that 6,000 if added on top. The JSON exceeds Arrian's total by about 1,600. Flagged; the denominators below use 35,500.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Indian killed | Arrian V.18 [D] | "little short of 20,000 infantry and 3,000 cavalry" = 23,000 | 23,000 / 35,500 = **0.648** |
| Indian killed | Diodorus 17.87-88 [A-sec] | more than 12,000 | 12,000 / 35,500 = **0.338** |
| Indian captured | Diodorus [A-sec] | about 9,000 | 9,000 / 35,500 = **0.254** |
| Indian dead + captured | Diodorus [A-sec] | 21,000 | 21,000 / 35,500 = **0.592** |
| Macedonian killed | Arrian V.18 [D] | about 80 foot + about 20 Companions + about 200 other horse = about 300 (partial: "of the 6,000 foot engaged in the first attack") | 300 / 14,800 = **0.020** |
| Macedonian killed | Diodorus [A-sec] | 280 cavalry + over 700 infantry = about 980 | 980 / 14,800 = **0.066** |
| Loss ratio | Arrian | 23,000 / 300 | about **77:1** |
| Loss ratio | Diodorus | 12,000 / 980 | about **12:1** |

Caveat: Arrian's Macedonian figure is partial (the infantry count covers only the first attack). A full-battle figure would be higher, so 0.020 is a floor, not a count.

### Checks

```json
{"id": "hyd_ind_killed", "grade": "A", "kind": "losses", "side": "ind", "count": "killed", "min": 0.32, "max": 0.68, "desc": "Indian dead 0.338 (Diodorus, more than 12,000) to 0.648 (Arrian, 23,000) of the sim's 35,500. Band 0.32-0.68 is 11,360-24,140 men and covers both sources. Arrian's 'little short of' figure is the primary text, so the upper half of the band is the better fit."}
```

```json
{"id": "hyd_ind_captured", "grade": "B", "kind": "losses", "side": "ind", "count": "captured", "min": 0.20, "max": 0.30, "desc": "Indian prisoners about 9,000 = 0.254 of 35,500 (Diodorus, secondary; Arrian does not give a captured figure in the fetched text). Band 0.20-0.30 is 7,100-10,650 men. Grade B: the figure is secondary."}
```

```json
{"id": "hyd_mac_killed", "grade": "B", "kind": "losses", "side": "mac", "count": "killed", "min": 0.01, "max": 0.07, "desc": "Macedonian dead 0.020 (Arrian, about 300) to 0.066 (Diodorus, about 980) of the sim's 14,800. Band 0.01-0.07 is 148-1,036 men. Arrian's figure is partial, so the lower edge is a floor. Existing mac_losses max 0.09 is consistent with the band."}
```

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 2, "position": 1, "event": 2, "losses": 3, "leaders": 2, "note": "Arrian V.16 holds the phalanx back and V.18 gives the Indian dead (20,000 infantry plus 3,000 cavalry) and Porus's surrender, but Porus's 'block' aim is not stated in the fetched text, there are no coordinates, and the Macedonian dead are a partial count (about 300)."}}
```

---

## 6. Corrections and discrepancies found

1. **Existing `ind_losses` (min 0.5).** Diodorus's 12,000 dead is 0.338 of 35,500, below the existing min. Arrian's 23,000 (0.648) fits. Recommend min 0.32, or keep 0.5 if only Arrian is the target.
2. **Existing `mac_losses` (max 0.09).** Consistent with Arrian (0.020) and Diodorus (0.066). No change.
3. **Existing `ratio` (min 12, max 300).** Arrian gives about 77:1, Diodorus about 12:1. The band holds. No change.
4. **Indian cavalry total.** JSON 5,600 against Arrian's 4,000 cavalry for Porus (plus Ptolemy's 2,000 for the son, if read as additional). Recommend reconciling the son's cavalry before the denominator is used for a cavalry check.
5. **Elephant `men`.** `men` 68 per element with count 5 is 340 nominal, not 85 headcount. The conduct doc gives 85 elephants (Curtius, unverified). Flagged; the elephant count does not enter the losses checks above.
6. **Coenus side.** The grading brief's example "Coenus behind the Indian left horse" does not match the JSON or Arrian V.17, which put him on the Indian right (`ind_cavr`). This file follows the JSON.
7. **Porus's aim.** "Block the crossing" is not sourced as written. The `desc` in the scenario ("Porus' army facing the new threat") is consistent with stand-on-the-bank, which is what this file grades.
8. **Unverified mechanics.** Phalanx lanes for elephants, light troops targeting mahouts, and chariot mud (conduct doc sections 1.3 and 4) remain unverified. No checkpoint here depends on them.

---

## 7. Source list

- Arrian, *Anabasis* V.12-18 (Chinnock, Wikisource): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XII ; ...Chapter_XIII through Chapter_XVIII (chapters XIII-XVIII read in the conduct doc; XII read this session, summary only).
- Diodorus 17.87-88: not retrieved; figures as cited in the conduct doc and secondary summary [A-sec].
- Livius.org, Hydaspes (326 BCE): https://www.livius.org/articles/battle/hydaspes/ (secondary; crossing and chronology only).
- Conduct doc: `docs/research/conduct/hydaspes.md` (sections 1-7 and 10).
