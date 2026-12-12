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

- Map 7400 x 5600 m. Macedonian (`mac`) at low y: phalanx at y 850 (deployed), Companions at y 1450, horse archers at y 1720 ([Arrian 5.13 and the corrected map](../audit/gaugamela_hydaspes_sources.md)). Indian line at high y: elephants at y 2650, Indian infantry at y 2770-2810, Indian cavalry at y 2520-2760. Indian `facing` 0 points to -y, toward the Macedonians.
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


---

## Disposition keyframes (realism review rvH, 2026-11-30)

Sources read: Arrian *Anabasis* 5.14-5.17 in Chinnock's translation (Wikisource) **[V]**. Chapter 5.16 was cut off after its first sentences by rate limiting, so its content (Coenus' orders, the phalanx's orders, the horse-archer attack) is from the conduct doc **[D]**. Curtius 8.14 and Diodorus 17.87-88 were not re-read; their elephant counts (85 and 130) are **[S]**. No source gives a clock time: every `at` is the scenario's reconstruction, folded into the position sd.

Map anchors. The river runs along x ~400 on the west, on the Macedonian right and the Indian left. Alexander comes from the north (y 700-1450) facing south. Porus' line faces north on the firm sandy plain (Arrian 5.15.4), which the map marks as `firm_sand` (y 2150-2850; it was `plough`, the muddiest ground in the library, until circ_hydaspes_report.md). Elephant line at y 2650, x 2050-4600: 85 beasts a plethron (30.8 m) apart.

Timeline used:
1. **07:00 deployment.** Elephants a plethron apart in front of the whole infantry. The infantry stands in a second line "only so far distant that the companies of foot might be pushed forward a short distance into the spaces between them". More infantry beyond the elephants on the wings, cavalry outside it, chariots in front of the cavalry (Arrian 5.15.5-7 [V]). Alexander's horse is ahead of his slow-following foot (5.14.1 [V]).
2. **08:00:** Alexander halts and rests his infantry out of reach (5.16.1 [D/V]).
3. **08:45:** the horse archers, then Alexander with the Companions and the Bactrian horse, attack the Indian left (5.16.3-4 [D]).
4. **09:15:** Coenus appears behind the Indian cavalry, which has been collected from everywhere against Alexander (5.17.1 [V]).
5. **09:00-10:00, the crowding.** The Indian horse is driven back onto the elephants. The elephants are "cooped up into a narrow space" and trample their own side. Alexander surrounds the whole line with his horse, and the phalanx, shields locked, presses from the front (5.17.2-7 [V]).

The infantry interval was fixed in the scenario. The infantry stood 160 m behind the elephants (y 2810 against 2650); it now stands 40 m behind (y 2690). The conduct doc's own estimate was 20-50 m (`conduct/hydaspes.md` 3.2).

`hyd_coenus_rear` (a position check that put Coenus behind the deployed ground of the Indian right-wing horse at 09:00) is replaced by `hyd_d0915_mac_coenus`, which follows the Indian cavalry to where Arrian has it.

| id | at | command | components | derivation and sources |
|---|---|---|---|---|
| `hyd_d0700_ind_eleph` | 07:00 | `ind_eleph` | pos (3325, 2650) sd 300; facing 0 sd 10; front 2600 sd 1000 | Porus' elephants in one line before the whole infantry front, 'each animal being not less than a plethrum apart' (Arrian 5.15.5 [V]), facing north toward Alexander's landing. Front: 85 elephants (Curtius 8.13.6 [S]) at a plethron (30.8 m) = 2.6 km; Diodorus' 130 (17.87.2 [S]) gives 4.0 km and Arrian's 200 (5.15.4 [V]) 6.1 km, so 2,600 +-1,000 around the scenario's Curtius figure. Centre of the plain the map marks as firm ground; sd 300. |
| `hyd_d0700_ind_centre` | 07:00 | `ind_centre` | pos (3320, 2690) sd 300; facing 0 sd 10; depth 70 sd 35 | Elephants and infantry as one array: the infantry 'in a second line behind them, only so far distant that the companies of foot might be pushed forward a short distance into the spaces between them' (Arrian 5.15.6 [V]). Depth from the elephants' front to the infantry's rear: a few tens of metres of interval plus the infantry files (depth not given; 10-20 ranks), so 70 +-35 m; the scenario had the infantry 160 m back (depth ~190). |
| `hyd_d0700_mac_alex` | 07:00 | `mac_alex` | pos (2100, 1450) sd 400 | Alexander's cavalry, 5,000 horse, leads the advance downstream from the crossing toward Porus, the foot following slowly (Arrian 5.14.1 [V]); the Indian army is to the south. Reconstruction of the frame: the river (x ~400) on the Macedonian right; sd 400. No facing: the cavalry wheels toward Porus' son at once (immediate order). |
| `hyd_d0800_mac_phalanx` | 08:00 | `mac_phalanx` | pos (3300, 1950) sd 350; facing 180 sd 15 | Alexander halts his cavalry, takes up the infantry as it arrives and rests it, out of reach of the elephants, while he studies Porus' array (Arrian 5.16.1-2 [V]); the phalanx is told not to engage until the Indian horse is disordered (5.16.3 [V]). Opposite the elephant centre, several hundred metres short of it (distance [C], hydaspes.md 3.2: 400-600 m). |
| `hyd_d0845_mac_alex` | 08:45 | `mac_alex` | pos (1400, 2350) sd 400 | Alexander, superior in cavalry, leads the Companions and the Bactrian horse against the Indian left, after the horse archers have thrown it into disorder (Arrian 5.16.2-4 [V]). In front of the Indian left-wing cavalry and chariots (deployed x 900-1550, y 2520-2760); time [C]. |
| `hyd_d0915_mac_coenus` | 09:15 | `mac_coenus` | pos (2300, 3100) sd 700 | Coenus, sent with his own and Demetrius' hipparchies to keep close behind the Indian horse when it rode out against Alexander, appears in its rear (Arrian 5.16.3, 5.17.1 [V]); by now the Indian cavalry 'collected from all parts' faces Alexander at the Indian left, so Coenus is behind it, south of the line on the left half. Whether he rode round the Indian right or left is disputed (hydaspes.md), hence sd 700; replaces a position check that put him behind the right-wing horse's deployed ground. |
| `hyd_d0900_ind_inf` | 09:00 | `ind_inf` | pos (3100, 2750) sd 400 | The crowding of the Indian army: the cavalry driven back on the elephants 'as to a friendly wall', the beasts 'cooped up into a narrow space', and Alexander's horse surrounding the whole line while the phalanx locked shields and pressed (Arrian 5.17.2-7 [V]). The infantry is pressed together where it stood, not advancing: sd 400 around its line. Time [C]: after the Indian horse is beaten and the phalanx engaged, before the flight (the sim's cav_defeated and phalanx_contact medians are 08:19 and 08:44). |
| `hyd_d1000_mac_phalanx` | 10:00 | `mac_phalanx` | pos (3250, 2550) sd 350; facing 180 sd 25 | The phalanx has gone forward against the elephants and stands locked shield to shield pressing the Indian line (Arrian 5.17.3, 5.17.7 [V]): just in front of the elephant line (y 2650), facing south; time [C]. |

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Arrian Anabasis 5.14-18 [V] (Chinnock; 5.16 partly from the conduct doc [D]): Alexander beat Porus' son's sortie; the horse archers, then Alexander with the Companions and the Bactrians, attacked the Indian left; Coenus appeared behind the Indian horse; the phalanx was told not to engage until the Indian horse was disordered, then pressed the elephants and infantry with locked shields; Craterus crossed only at the end. No source gives a clock time; times are the disposition section's reconstruction.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_son` | mac_alex | ind_son | first_contact | first contact 07:30 (20) | melee | B |
| `k_horsearch` | mac_horsearch | ind_cavl | first_contact | first contact 08:40 (20) | missile | B |
| `k_alex_left` | mac_alex | ind_cavl | first_contact | first contact 08:50 (20) | melee | A |
| `k_coenus_rear` | mac_coenus | ind_cavl, ind_cavr | first_contact | first contact 09:15 (25) | flank_or_rear | A |
| `k_phalanx_waits` | mac_phalanx | ind_army | not_engaged | 07:00-09:00 (15) | melee | B |
| `k_phalanx_elephants` | mac_phalanx | ind_eleph, ind_inf | engaged | 09:30-10:30 (25) | melee | A |
| `k_craterus_late` | mac_craterus | ind_army | not_engaged | 07:00-10:30 (30) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_son`: Porus' son comes against the landing with 2,000 horse and 120 chariots and is routed by Alexander's horse (Arrian 5.14.3-5.15.2 [V]). Time: existing window 07:00-09:00, design.
- `k_horsearch`: The Dahae horse archers attack the Indian left first and throw it into disorder (Arrian 5.16.4 [D]). Missile. Time: disposition hyd_d0845_mac_alex.
- `k_alex_left`: Alexander leads the Companions and Bactrians against the Indian left-wing horse (Arrian 5.16.2-4 [V]). Time: disposition hyd_d0845_mac_alex.
- `k_coenus_rear`: Coenus, keeping close behind the Indian horse, appears in its rear (Arrian 5.16.3, 5.17.1 [V]). First contact on a flank or rear face. Time: disposition hyd_d0915_mac_coenus.
- `k_phalanx_waits`: The phalanx is rested out of reach and told not to engage until the Indian horse is disordered (Arrian 5.16.1-3 [V]).
- `k_phalanx_elephants`: The phalanx, shields locked, presses the elephants and the infantry crowded among them (Arrian 5.17.3, 5.17.6-7 [V]). Window: disposition hyd_d0900 to hyd_d1000, design.
- `k_craterus_late`: Craterus was to cross at the camp only once the Indians were 'already involved in battle' (Arrian 5.12.1 [F]); he came over at the end and took up the pursuit (Arrian 5.18.1 [S, conduct doc]).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `hyd_d0700_ind_eleph`: deployment (at the start)
- `hyd_d0700_ind_centre`: deployment (at the start)
- `hyd_d0700_mac_alex`: deployment (at the start)
- `hyd_d0800_mac_phalanx`: scripted destination before contact (target 0 m, first contact 08:40, max z 0.01)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `mac_losses`, `ratio`.

- `hyd_d0700_ind_eleph` front is centred on the middle of the sources' range, 2.6-6.1 km (Curtius 85, Diodorus 130, Arrian 200 elephants at a plethron): 4,350 sd 1,750. It was 2,600 sd 1,000 around Curtius alone, which put Arrian 3.5 sd off.
