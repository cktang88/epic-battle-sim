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

- Map 7400 x 5600 m. Macedonian (`mac`) at low y: phalanx at y 850 (deployed), Companions at y 1450, horse archers at y 1720 ([Arrian 5.13 and the corrected map](../audit/gaugamela_hydaspes_sources.md)). Indian line at high y: elephants at y 2650, Indian infantry at y 2690, Indian cavalry at y 2520-2760. Indian `facing` 0 points to -y, toward the Macedonians.
- Macedonian `retreat_bearing` 0 (toward -y). Indian `retreat_bearing` 180 (toward +y).
- River features at x 380-640, along the low-x edge in map coordinates. Map north is true bearing 59.4°. The Macedonian landing is on that side.
- Elephant line: 5 elements at x 2050 to 4600, y 2650, spacing about 30.8 m per beast (Arrian V.15 [D]).
- Indian left cavalry (`ind_cavl`) at x 900-1550, y 2760 (chariots at y 2520). Indian right cavalry (`ind_cavr`) at x 5050-5700, y 2760.

### Checkpoints

The [scenario](../../../scenarios/hydaspes.json) retains two position checks. At 08:15 `hyd_horsearch_range` compares the Dahae with the Indian left within an estimated 300 m. At 09:30 `hyd_cavl_at_elephants` uses the former western end of the elephant line. The left wing includes horse and chariots, so its centre cannot isolate fugitives (Arrian 5.17.2).

The earliest issue times for Coenus' orders precede the estimated time of his intervention. Arrian 5.16.3 and 5.17.1 place him behind the cavalry gathered against Alexander. The [route review](../audit/circ_hydaspes_report.md) discusses the disputed approach. All times below are estimates.

| Time | What the scenario specifies |
|---|---|
| From 07:40 | The attack of the horse archers on the Indian left requires the earlier defeat of Porus' son's force. The order can still be pending at 08:15. |
| From 07:50 | Coenus can receive the order to go round the Indian right via (6500, 1900) and (6300, 3000). Both this and the preceding order use the same defeat condition, 50% under `sourced_when` and 60% under `when`. |
| 08:15–11:30 | `coenus_lands` tests the first contact of `mac_coenus` with any opponent. This broad window begins before the second conditional order. |
| From 08:20 | Coenus can act locally on instructions to follow `ind_cavr` when he sees its horse ride out toward Alexander. The model uses half their original strength beyond the deployment, still approaching Alexander and visible from behind. This fraction, the approach and the earliest time are estimates. |
| 09:15 | `hyd_d0915_mac_coenus` tests an estimated position, grade C. The independent `k_coenus_rear` tests the first flank or rear contact with either cavalry wing, grade A, with a 25-minute uncertainty. |

The earlier proposals `hyd_coenus_rear` (09:00 behind the deployed Indian right) and `hyd_phalanx_holds_short` (08:20) have been retired. The latter supplied an estimated 400–700 m interval for the current 08:00 halt check.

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
5. **Elephant crews.** Five bodies of 68 represent 340 crew, four per animal, for 85 elephants. The [source audit](../audit/circ_hydaspes_report.md) records a competing reading of Curtius. The deployment table below gives the range used for grading.
6. **Coenus' approach.** Arrian describes a position relative to the assembled cavalry. The route around the Indian right and the later attack on `ind_cavr` are reconstruction choices. See §3.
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

Sources read: Arrian *Anabasis* 5.14-5.17 in Chinnock's translation (Wikisource) **[V]**. Chapter 5.16 was cut off after its first sentences by rate limiting, so its content (Coenus' orders, the phalanx's orders, the horse-archer attack) is from the conduct doc **[D]**. The initial review took the elephant counts of 85 and 130 from secondary references. The later readings of Curtius 8.13.6 and Diodorus 17.87.2 are distinguished below. No source gives a clock time: every `at` is the scenario's reconstruction, folded into the position sd.

Map anchors. The river runs along x ~400 on the west, on the Macedonian right and the Indian left. Alexander advances south on the map with horse archers at y 1720 ahead of the other cavalry at y 1450 and the foot at y 700–850. Porus' line faces north on the firm sandy plain (Arrian 5.15.4), which the map marks as `firm_sand` (y 2150-2850; it was `plough`, the muddiest ground in the library, until circ_hydaspes_report.md). Elephant line at y 2650, x 2050-4600: 85 beasts a plethron (30.8 m) apart.

Timeline used:
1. **07:00 deployment.** Elephants a plethron apart in front of the whole infantry. The infantry stands in a second line "only so far distant that the companies of foot might be pushed forward a short distance into the spaces between them". More infantry beyond the elephants on the wings, cavalry outside it, chariots in front of the cavalry (Arrian 5.15.5-7 [V]). Alexander's horse is ahead of his slow-following foot (5.14.1 [V]).
2. **08:00:** Alexander halts and rests his infantry out of reach (5.16.1 [D/V]).
3. **08:45:** the horse archers, then Alexander with the Companions and the Bactrian horse, attack the Indian left (5.16.3-4 [D]).
4. **09:15:** Coenus appears behind the Indian cavalry, which has been collected from everywhere against Alexander (5.17.1 [V]).
5. **09:00-10:00, the crowding.** The Indian horse is driven back onto the elephants. The elephants are "cooped up into a narrow space" and trample their own side. Alexander surrounds the whole line with his horse, and the phalanx, shields locked, presses from the front (5.17.2-7 [V]).

The [elephant count review](../audit/circ_hydaspes_report.md) and the scenario's `ind_eleph` note distinguish Curtius 8.13.6 in the vulgate (85) from the Vogel text printed by Thayer (185). Diodorus 17.87.2 gives 130 and Arrian 5.15.4 about 200. The order of battle retains 85. The broader frontage estimate covers the disagreement at the assumed spacing.

The infantry interval was fixed in the scenario. The infantry stood 160 m behind the elephants (y 2810 against 2650); it now stands 40 m behind (y 2690). The conduct doc's own estimate was 20-50 m (`conduct/hydaspes.md` 3.2).

The [relative checks](../audit/relative_macedonian.md#hydaspes) use simultaneous centres. The earlier plotted points remain available in the scenario. The disputed placement of Coenus retains a fixed point because neither cavalry wing by itself represents the gathered horse.

| id | at | command | components | derivation and sources |
|---|---|---|---|---|
| `hyd_d0700_ind_eleph` | 07:00 | `ind_eleph` | 0–70 m ahead of `ind_inf` on y, sd 300. Facing 0 ± 10°. Front 4350 ± 1750 m | Arrian 5.15.5–6 gives a short interval ahead of the infantry and at least one plethron between animals. At 30.8 m each the proposed fronts span 2.6–6.1 km. The current midpoint and half-range replace the original 2600 ± 1000 m estimate. |
| `hyd_d0700_ind_centre` | 07:00 | `ind_centre` | pos (3320, 2690) sd 300; facing 0 sd 10; depth 70 sd 35 | Elephants and infantry as one array: the infantry 'in a second line behind them, only so far distant that the companies of foot might be pushed forward a short distance into the spaces between them' (Arrian 5.15.6 [V]). Depth from the elephants' front to the infantry's rear: a few tens of metres of interval plus the infantry files (depth not given; 10-20 ranks), so 70 +-35 m; the scenario had the infantry 160 m back (depth ~190). |
| `hyd_d0700_mac_alex` | 07:00 | `mac_alex` | ahead of `mac_phalanx` on y, sd 400 | Alexander's command of 2,800 Companion and Bactrian horse represents part of the reported 5,000 cavalry and leads the advance downstream from the crossing toward Porus, the foot following slowly (Arrian 5.14.1 [V]); the Indian army is to the south. Reconstruction of the frame: the river (x ~400) on the Macedonian right; sd 400. No facing: the cavalry wheels toward Porus' son at once (immediate order). |
| `hyd_d0800_mac_phalanx` | 08:00 | `mac_phalanx` | 400–700 m short of `ind_eleph`, within 350 m laterally, sd 350; facing 180 sd 15 | Alexander halts his cavalry, takes up the infantry as it arrives and rests it, out of reach of the elephants, while he studies Porus' array (Arrian 5.16.1-2 [V]); the phalanx is told not to engage until the Indian horse is disordered (5.16.3 [V]). Opposite the elephant centre, several hundred metres short of it (distance [C], hydaspes.md 3.2: 400-600 m). |
| `hyd_d0845_mac_alex` | 08:45 | `mac_alex` | within 400 m of `ind_cavl`, sd 400 | Alexander, superior in cavalry, leads the Companions and the Bactrian horse against the Indian left, after the horse archers have thrown it into disorder (Arrian 5.16.2-4 [V]). In front of the Indian left-wing cavalry and chariots (deployed x 900-1550, y 2520-2760); time [C]. |
| `hyd_d0915_mac_coenus` | 09:15 | `mac_coenus` | grade C, (2300, 3100), sd 700 m | Arrian 5.16.3 and 5.17.1 describe the rear of the collected Indian cavalry. This estimate assumes it gathered against Alexander on the Indian left. The route, location and time are uncertain. |
| `hyd_d0900_ind_inf` | 09:00 | `ind_inf` | within 400 m of `ind_eleph`, sd 400 | Arrian 5.17.2–7 describes the horse driven back on the elephants and the crowding of the Indian army. The separation of the centres can establish proximity only. This time and the Coenus observation are independent estimates within overlapping phases. |
| `hyd_d1000_mac_phalanx` | 10:00 | `mac_phalanx` | within 350 m of `ind_eleph`, sd 350; facing 180 sd 25 | The phalanx has gone forward against the elephants and stands locked shield to shield pressing the Indian line (Arrian 5.17.3, 5.17.7 [V]): just in front of the elephant line (y 2650), facing south; time [C]. |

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
