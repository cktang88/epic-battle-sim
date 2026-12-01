# Grading reference: Austerlitz (2 December 1805)

Companion to `scenarios/austerlitz.json` and `docs/research/conduct/austerlitz.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status. The conduct doc (`docs/research/conduct/austerlitz.md`) was read in full and its tags carried over. `scenarios/austerlitz.json` was read in full (OOB, script, zones, checkpoints). One web search this session (1 of 4 used) on Allied captured and total casualties. It returned popular and infobox-level figures and did not reach Duffy or Goetz.

Confidence tags: **[S]** stated in a source (named, as checked in the conduct doc or this session's search). **[D]** derived by arithmetic from a sourced figure or from the JSON. **[K]** background knowledge, not checked here. **[U]** sources disagree or the figure is not found. **[C]** this file's reconstruction.

---

## 1. Aims of each side

### France (Napoleon)

- **Aim: let the Allies take the bait, then seize the Pratzen.** The scenario description gives the lure as "Napoleon's feigned weakness on the right lures the Allied columns off the Pratzen" [S, scenario description]. The conduct doc says Napoleon "gave up the Pratzen as bait" [S, secondary, §8], and that he waited about fifteen minutes after Soult's "less than twenty minutes, sire" before ordering the attack at about 09:00 [S Wikipedia, historyofwar, §6.1].
- **Aim: hold the weakened right long enough.** Davout's III Corps covers the Goldbach line at Telnitz and Sokolnitz while the Pratzen attack goes in [S scenario description; conduct §2.2]. The sources do not describe Napoleon's intention for Davout beyond holding [U].
- **Willing to pay:** the weak right (Telnitz and Sokolnitz garrisons, Davout's exhausted corps). The sources record Davout's forced march of 110 km in 48 h [S, conduct §5], which is a cost Napoleon accepted.

### Allies (Kutuzov, with Alexander and Francis present)

- **Aim: turn the French right and cut the Allied columns' way to Vienna.** The Allied plan was to "deploy most of their troops into four columns that would attack the French right" [S Wikipedia, conduct §2.3]. The scenario's Allied aim of cutting the Vienna road is the brief's wording [K, not checked in the fetched sources]. Treat the Vienna-road part as a design statement, not a sourced aim.
- **Aim: take the Pratzen as a by-product of the flank attack.** The fourth column descended from the heights, which the sources record as Kutuzov's order being turned back north of the Pratzen [S historyofwar, conduct §2.3]. So the Pratzen was not the object of the Allied plan; the flank was.
- **Willing to pay:** the Pratzen itself, which was left thinly held once the columns moved off it. The Allies also accepted a long march for the columns that went down to the Goldbach valley [S conduct §2.3].

**Outcome, not an aim:** the Allied centre was broken after the Pratzen was lost. The Russian Guard counter-attack and the rout of the left wing are outcomes, not aims [S conduct §4.3, §9.1].

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Both sides' aims are stated (Section 1) and the outcome (French victory, Allied army broken) is attested in multiple sources [S]. The Vienna-road aim is the one unsourced element, so the weight rests on the flank plan and the Pratzen. |
| position | **2** | Geography is attested: Pratzen height 324 m [S napoleon-empire], Telnitz, Sokolnitz, Goldbach and the Satschan/Menitz ponds [S]. The sim coordinates are a design frame, not a source. Position checks below are placed from unit deployments, not from measured sources, so this is 2 rather than 3. |
| event | **2** | Sequence and several times are sourced: Telnitz contact about 08:00 [S], mist clearing about 08:45 [S], Napoleon's order about 09:00 [S], Davout's counter-attack about 10:00 [S]. The Russian Guard counter-attack start time is disputed (11:30 vs 13:00) [U], and Allied rout timing (14:00 vs 12:00) differs between the sim and the conduct doc. |
| losses | **2** | French totals are well sourced: 1,305-1,537 killed, about 6,940 wounded, 573-760 captured, about 9,000 total [S historyofwar, napoleon-empire, Wikipedia, conduct §9.2]. Allied captured figures agree at 11,000-12,000 in the sources checked [S napoleon-empire, frenchempire.net; search this session], but the brief's 20,000 upper figure was not found in any checked source [U]. The sim's denominators (72,958 French, 75,518 Allied) are design choices and differ from the sourced 66,000 and 85,000 field strengths. |
| leaders | **2** | Napoleon's order, Soult's answer, Davout's march, Kutuzov's turn-back, and Rapp's counter-charge are attested [S, conduct §8]. Leader skill, aggression and similar parameters are [K]. The leader signal depends on those parameters, so it is weighted 2 rather than 3. |

Ready-to-paste:
```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 2, "leaders": 2, "note": "Aims and outcome are attested in the sources (Napoleon's bait and Pratzen order, the Allied flank plan). The Vienna-road aim is a brief statement, not sourced. Position coordinates are a design frame. Event timings are partly disputed (Russian Guard 11:30 vs 13:00). French losses are well sourced. The Allied captured upper bound of 20,000 is unsupported by the sources checked, and the sim denominators are design choices."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

**Superseded 2026-12-01:** the map was re-made on real coordinates; see section 9 for the new frame. The coordinates in this section and in section 8 are those of the old, compressed map.

- Map 11000 x 11500 m. Pratzen zone centred (6100, 5900), r 900 (`pratzen`, key). Pratzen crest 324 m [S napoleon-empire], about 40 m above surroundings.
- French units sit in the west (x 2400-4700). Allied units sit in the east (x 5500-8400). Allied retreat bearing 90 (east), French retreat bearing 270 (west).
- Goldbach stream runs roughly from (4300,4500) south to (4800,9400) [JSON `stream` features]. Telnitz (4650,8800) and Sokolnitz (4450,7200) sit on its west bank, in the French right. The Allied columns cross the stream toward them.
- Davout's III Corps and the Telnitz/Sokolnitz garrisons are the French right. The Russian Guard's infantry starts at (7800,4500) (`rguard_inf` centroid) and moves toward the Pratzen's east side.

### Avoided: script-driven positions

These are not used as checkpoints because the script already drives them, and a checkpoint would only restate the move target:

- `st_hilaire` (6300,6200), `vandamme` (6900,5000): script targets at 08:45.
- `col1` (4650,8800), `col2` (4450,7300), `col3` (4330,6950): script attack targets.
- `kollowrath`, `miloradovich` (6400,5900): script turn-back target.
- `kister`, `lochet`, `heudelet`, `friant` (Telnitz/Sokolnitz/Goldbach moves): script targets.
- `oudinot`, `guard_foot`, `lannes`, `murat`, `rguard_inf`: script targets.

### Checkpoints

```json
{"id": "legrand_tel_hold", "grade": "B", "kind": "position", "command": "legrand_tel", "at": "08:30", "pos": [4560, 8800], "tol": 300, "desc": "The Telnitz garrison (3e Ligne, hold, immediate) is still in its position at first contact with Dokhturov and Kienmayer. Source: Telnitz contact about 08:00 (conduct CA-1); Telnitz changes hands and is retaken by Friant (conduct sec 2.2, 4). The garrison's unit centroid is (4562,8796), derived from the JSON. No script move is given for legrand_tel, so the checkpoint tests the hold, not a move. Tolerance 300 m covers the line3 frontage."}
```

```json
{"id": "legrand_sok_hold", "grade": "B", "kind": "position", "command": "legrand_sok", "at": "09:30", "pos": [4300, 7150], "tol": 400, "desc": "The Sokolnitz garrison (26e Legere, hold, immediate) still holds the village and castle at 09:30, as Langeron's and Przybyszewski's columns attack. Source: Sokolnitz 'changed hands several times' and was defended by the 26th Light and tirailleurs [S Wikipedia, conduct sec 2.2]. The garrison's unit centroid is (4179,7453), derived from the JSON; the point (4300,7150) lies between the castle (4330,6950) and the village. The castle itself is a col3 script target, so the checkpoint is placed on the garrison, not the castle. Contested: the sources do not give the exact hour the garrison was forced out [U]."}
```

```json
{"id": "liech_cover_centre", "grade": "C", "kind": "position", "command": "liech_a", "at": "09:00", "pos": [6100, 4700], "tol": 500, "desc": "Liechtenstein's first cavalry regiment screens the Allied centre north of the Pratzen at 09:00, before the 10:00 counter-charge on Murat. Source: Liechtenstein's cavalry column covered the centre [S napoleon-empire, conduct sec 2.3]. The unit centroid (6100,4700) is derived from the JSON. The liechtenstein script target (5400,4800) is a different point, 700 m west, so the checkpoint tests the subcommand's placement, not the script's move. Grade C: the sources give the role, not a position."}
```

```json
{"id": "davout_goldbach_hold", "grade": "C", "kind": "position", "command": "davout", "at": "09:30", "pos": [4350, 8600], "tol": 800, "desc": "III Corps holds the Goldbach line at Telnitz and Sokolnitz at 09:30, before Friant's counter-attack at 10:15. Source: Davout's corps arrived tired after a 110 km march in 48 h and held the French right [S Wikipedia, napoleon-empire, conduct sec 5]. The corps centroid is not a single script target, but the sub-units are, so the tolerance is wide. Grade C: the corps is still arriving at this hour (gudin enters at 10:35 and 11:15), so the centroid is pulled toward the arrival route and the check is weak."}
```

What is not checkpointed, and why:

- The Russian Guard counter-attack on Vandamme (`rguard_inf`): a script target (`vandamme`). The outcome is already covered by the existing `guard_counter` contact check.
- The Allied 4th column's descent and turn-back: script targets (`col4`, `kollowrath`, `miloradovich`). `col4_counter` already grades the outcome.
- Napoleon's position: `napoleon` has no units; his HQ position is not sourced in the fetched material [U].

---

## 4. Killed and captured checks

### Starting strength (sum of count x men from `austerlitz.json`)

French (`fr`): 72,958 (napoleon subtree). Sourced field army about 66,000 (conduct sec 9.2) or 65,000-75,000 (infobox) [S/U].

Allied (`al`): 75,518 (kutuzov subtree). Sourced about 85,000-85,700 (napoleon-empire; infobox 73,000-89,000) [S/U].

Command totals used below (from the JSON subtrees):
- `rguard_cav` 2,700 (Russian Guard cavalry)
- `rguard_inf` 6,500 (Russian Guard infantry)
- `legrand_sok` 3,240 (Sokolnitz garrison)
- `legrand_tel` 2,060 (Telnitz garrison)

Assumption: `count` is the number of elements and `men` is men per element, as in the pydna file.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| French killed | historyofwar; napoleon-empire; Roberts/Sokolov per conduct | 1,305; 1,500; 1,288-1,537 | 1,288/72,958 = **0.0177** to 1,537/72,958 = **0.0211** |
| French captured | conduct sec 9.2 [S] | 573-760 | 573/72,958 = **0.0079** to 760/72,958 = **0.0104** |
| French total (wounded + killed + captured) | Wikipedia; search this session | about 9,000 (1,305 + 6,940 + 573 = 8,818) | 8,818/72,958 = **0.121**, about **0.123** at 9,000 |
| Allied captured | napoleon-empire; frenchempire.net; search this session | 11,000; 12,000 | 11,000/75,518 = **0.146** to 12,000/75,518 = **0.159** |
| Allied captured (brief upper) | brief only, not found in checked sources | 20,000 | 20,000/75,518 = **0.265** [U] |
| Allied killed + wounded | napoleon-empire; conduct sec 9.2 | 16,000 | 0.212 (not a count check; no killed-only figure found) [U] |
| Russian Guard cavalry killed | frenchempire ("500 dead ... 200 taken prisoner", the charge as a whole) | 500 | 500/2,700 = **0.185** |
| Russian Guard cavalry captured | same | 200 | 200/2,700 = **0.074** |

Caveats:
- The Allied killed-only figure is not in the sources checked, so no Allied killed check is written. A check on killed + wounded would be a different count type, which the grading schema does not provide.
- The 500 dead and 200 prisoners in the Guard charge are for the charge as a whole, not confirmed as all of `rguard_cav`. That is why the cavalry checks are grade C.
- The sources give the French total as about 9,000 (killed + wounded + captured). The French "killed" check below is the sourced piece; the total is handled by the existing `loss_french` absolute check.

### Checks

```json
{"id": "austerlitz_fr_killed", "grade": "B", "kind": "losses", "side": "fr", "count": "killed", "min": 0.015, "max": 0.025, "desc": "French dead 1,094-1,824 of 72,958, or 0.015-0.025. Sourced 1,288-1,537 (Roberts/Sokolov per conduct sec 9.2; historyofwar 1,305; napoleon-empire 1,500) = 0.0177-0.0211. The band covers all three with headroom. The denominator is the sim's 72,958, not the sourced 66,000 field army; against 66,000 the sourced dead would be 0.0195-0.0233."}
```

```json
{"id": "austerlitz_fr_captured", "grade": "B", "kind": "losses", "side": "fr", "count": "captured", "min": 0.006, "max": 0.012, "desc": "French captured 438-875 of 72,958, or 0.006-0.012. Sourced 573-760 (conduct sec 9.2 [S]) = 0.0079-0.0104. Band covers the sourced range."}
```

```json
{"id": "austerlitz_al_captured", "grade": "B", "kind": "losses", "side": "al", "count": "captured", "min": 0.13, "max": 0.27, "desc": "Allied captured 9,818-20,390 of 75,518, or 0.13-0.27. Sourced 11,000-12,000 (napoleon-empire; frenchempire.net; search this session) = 0.146-0.159. The upper bound 0.27 (20,000) is from the brief and was not found in any source checked [U]. Grade B on the sourced part; the upper end is a design allowance for the brief's range. Allied killed is not checked: no killed-only figure was found."}
```

```json
{"id": "austerlitz_rguard_cav_killed", "grade": "C", "kind": "losses", "command": "rguard_cav", "count": "killed", "min": 0.12, "max": 0.30, "desc": "Russian Guard cavalry dead 324-810 of 2,700, or 0.12-0.30. frenchempire: the Russians 'broke with 500 dead' in under ten minutes (0.185). The figure is for the charge as a whole, so the command bound is an estimate. Grade C."}
```

```json
{"id": "austerlitz_rguard_cav_captured", "grade": "C", "kind": "losses", "command": "rguard_cav", "count": "captured", "min": 0.04, "max": 0.12, "desc": "Russian Guard cavalry captured 108-324 of 2,700, or 0.04-0.12. frenchempire: '200 taken prisoner' (0.074). Same caveat as the killed check: the figure is for the charge as a whole. Grade C."}
```

### Note on the existing scenario checkpoints

- `loss_french` (absolute 6,500-11,000) is consistent with the sourced 8,818-9,000 total and the killed band above. The desc says "killed 1,300-1,550" and "13% of ~66,000", which matches the conduct doc, but the check uses absolute counts while the sim denominator is 72,958.
- `loss_allies` (absolute 24,000-40,000) is consistent with the sourced 27,000-36,000 total (16,000 killed/wounded + 11,000-12,000 captured) and with the conduct doc's 36,000 upper figure. Not changed here.
- `loss_ratio` (Allied:French >= 2.5) is consistent with 27,000 / 9,000 = 3.0 and 36,000 / 9,000 = 4.0. Left unchanged.
- `allies_break` is graded from 12:00 to 16:30. The conduct doc (CA-10) gives 14:00-16:30 for the left and centre rout, with the centre at about 11:00-13:00 per the scenario desc. The scenario's own desc and window are not contradictory, but the 12:00 start is earlier than the conduct doc's 14:00 for the left wing. Flagged, not changed.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 2, "leaders": 2, "note": "Aims and outcome are attested in the sources (Napoleon's bait and Pratzen order, the Allied flank plan). The Vienna-road aim is a brief statement, not sourced. Position coordinates are a design frame. Event timings are partly disputed (Russian Guard 11:30 vs 13:00). French losses are well sourced. The Allied captured upper bound of 20,000 is unsupported by the sources checked, and the sim denominators are design choices."}}
```

---

## 6. Corrections and discrepancies found

1. **Sim strengths vs sourced strengths.** The sim has 72,958 French and 75,518 Allied. Sources give about 66,000 French (conduct sec 9.2) and 85,000-85,700 Allied (napoleon-empire). The sim's French strength is about 10% above the sourced figure; the Allied figure is about 12% below. Loss fractions above use the sim denominators, so they shift against the sourced figures as noted in Section 4.
2. **Allied captured upper bound.** The brief's 11,000-20,000 range has its lower end (11,000-12,000) in the sources checked. The 20,000 upper figure was not found in any source checked, including the search this session. The `austerlitz_al_captured` check uses 0.27 as a design allowance.
3. **Allied killed.** No killed-only figure is sourced; only killed + wounded (16,000) is. The grading schema has no killed + wounded count type, so no Allied killed check is written.
4. **Russian Guard counter-attack timing.** The scenario's `guard_counter` (10:15-13:30) and the script's start (11:20) differ from the conduct doc's 11:30 (historyofwar) and 13:00 second statement. The 10:15 window start is earlier than any sourced start [U]. Flagged for the author.
5. **Allied rout window.** `allies_break` runs 12:00-16:30. The conduct doc gives 14:00-16:30 for the left and centre rout (CA-10). Flagged, not changed.
6. **Telnitz/Sokolnitz garrison strengths.** The JSON garrisons (Telnitz 2,060; Sokolnitz 3,240) are design choices. The sources give no garrison counts [U].
7. **Davout's corps strength.** The sim has 10,750 (with Gudin's later arrivals and the artillery). Sources give about 6,300 arriving by morning (historyofwar) or about 7,000 (Wikipedia) [S]. The sim's count includes Gudin and Bourcier, which arrive after 10:00. A morning-only check on `davout` would be inflated by about 3,000-4,000.
8. **Vienna-road aim.** The scenario description cites "cut the Vienna road" as an Allied aim. No fetched source states it. Treated as [K] in Section 1.

---

## 7. Source list

- Conduct doc, `docs/research/conduct/austerlitz.md` (sections 0-13; Wikipedia, napoleon-empire.org, historyofwar.org, frenchempire.net, search snippets).
- Scenario, `scenarios/austerlitz.json` (OOB, script, zones, existing checkpoints).
- Web search this session (1 of 4 used): Battle of Austerlitz casualty figures. Results included [frenchempire.net](https://www.frenchempire.net/battles/austerlitz/), [napoleon-empire.net](https://napoleon-empire.net/en/battles/austerlitz.php), [Wikipedia (Pratzen plateau / Battle of Austerlitz)](https://www.wikipedia.org/wiki/Pratzen_plateau), [historycrunch.com](https://historycrunch.com/battle-of-austerlitz/). Duffy and Goetz were not reached.
- Not accessed: Duffy (1977), Goetz (2005), Roberts (2014), Sokolov (2019), Mikhailovsky-Danilevsky, Novitsky. These remain the source needed to settle the Allied column strengths, the Allied killed figure, and the Russian Guard timing.

---

## 8. Disposition keyframes (realism review, 2026-12-01; positions superseded by section 9)

The four position checkpoints of section 3 (`legrand_tel_hold`, `legrand_sok_hold`, `liech_cover_centre`, `davout_goldbach_hold`) are replaced by 17 disposition keyframes (`dp_*`). Tags: [V] read in the source this session; [S] secondary source read this session or in the conduct doc; [U] unverified.

### Map frame and its limits
Goldbach x ~4300-4800 (stream polyline); Telnitz (4650,8800); Sokolnitz (4450,7200) and castle (4330,6950); Kobelnitz (4350,5500); Pratzen plateau hill centre (6500,5700), zone (6100,5900); Stare Vinohrady zone (6900,4900); Santon hill (3900,2500); Olmutz road y ~3400-3500. The French are west and face east (90); the Allies east and face west (270).
Against the ground (village coordinates, [U] from memory, not checked this session) the map is compressed about 0.6x north of Sokolnitz: Sokolnitz to the Pratzeberg is ~2.9 km east on the ground and 2.05 km on the map; the Santon lies ~2.6 km east of Sokolnitz on the ground but 0.55 km *west* of it on the map. The keyframes therefore use the map's own features, with position sds of 200-600 m. A re-map is an open item, not done here. **Done 2026-12-01: section 9** (the ground figures above were close; on the real coordinates Sokolnitz to the Pratzeberg is 3.5 km and the Santon lies 3.1 km east of Sokolnitz).

### Sourced facts used
- Battle opened ~08:00 at Telnitz, "which the 3rd Line Regiment defended"; Sokolnitz held by the 26e Legere and tirailleurs (Wikipedia [S]).
- Mist clearing ~08:45; Napoleon ordered the attack ~15 min later (~09:00); "16,000 troops of Soult's IV Corps"; Vandamme toward the Stare Vinohrady (Wikipedia [S]); St-Hilaire on the Pratzeberg, attacked "on three sides" (frenchempire [S]); the divisions climbed from the Kobelnitz and Puntowitz ravines (napoleon-empire [S]).
- St-Hilaire's order: the first regiment in line, the second in closed battalion column behind it (Sigler, *Napoleonic Scholarship* 4, 2011 [S]). Battalion interval 8 toises = 15.6 m (1791 Reglement [V], drill_manuals_1791_1792.md), so battalion columns at deploying interval stand ~120 m apart.
- 4th Column held back on the plateau, then turned back to retake it (historyofwar [S]).
- Russian Guard moving ~11:30, full assault on the Stare Vinohrady ~13:00 (historyofwar [S]); Rapp's charge ordered by Napoleon "who had now arrived on Stare Vinohrady" (warhistory.org 2019 [S]); hour not sourced [U].
- Friant's counter-attacks from ~10:00 (historyofwar [S]); the Allied left "dangerously separated" by 14:00 (Wikipedia [S]).

### Keyframes
| id | at | command | pos (sd) | facing (sd) | spread sd |
|---|---|---|---|---|---|
| dp_sth_massed | 08:30 | st_hilaire | 3900,6300 (300) | 90 (20) | 15 |
| dp_vandamme_massed | 08:30 | vandamme | 3900,5300 (300) | 90 (20) | 15 |
| dp_telnitz_held | 08:30 | legrand_tel | 4600,8800 (200) | 90 (25) | |
| dp_sokolnitz_held | 08:30 | legrand_sok | 4380,7250 (250) | 90 (25) | |
| dp_col1_telnitz | 08:30 | col1 | 5100,8850 (400) | 270 (25) | |
| dp_col2_descending (C) | 08:30 | col2 | 5100,7600 (500) | 270 (25) | |
| dp_col4_plateau | 08:30 | col4 | 6700,6000 (350) | 270 (20) | |
| dp_sth_pratzeberg | 09:45 | st_hilaire | 6000,6100 (350) | 90 (30) | 35 |
| dp_vandamme_climbing | 10:00 | vandamme | 6300,5000 (400) | 90 (30) | 35 |
| dp_col4_counter | 09:45 | col4 | 6400,5900 (400) | 270 (35) | |
| dp_bagration_line (C) | 10:00 | bagration | 6200,3400 (400) | 270 (25) | |
| dp_lannes_advance (C) | 10:00 | lannes | 4800,3650 (500) | 90 (20) | |
| dp_rguard_counter | 12:45 | rguard_inf | 7100,4850 (400) | 270 (30) | |
| dp_vandamme_vinohrady | 12:45 | vandamme | 6800,4950 (400) | 90 (35) | |
| dp_guard_cav_rapp (C) | 13:15 | guard_cav | 6800,4900 (500) | | |
| dp_sth_wheel_south (C) | 14:30 | st_hilaire | 5300,7000 (600) | 200 (40) | |
| dp_friant_goldbach (C) | 14:30 | friant | 4500,8100 (600) | 90 (30) | |

No frontage or depth is tested: no source read gives one for a division or column at Austerlitz.

---

## 9. Re-map on the real ground (2026-12-01)

Report: `docs/research/review/austerlitz_remap.md`. Tags: [V] read in the source this session; [S] secondary source or dataset read this session; [U] unverified or a placement choice.

### Frame
Local metric grid, north up: origin 49.202 N, 16.680 E (the north-west corner); x = (lon - 16.680) x 72,967 m, y = (49.202 - lat) x 111,212 m (WGS84 metres per degree at 49.14 N). Map 13,200 x 13,800 m, cell 10 m. It runs from Podoli and the Santon in the north to the Menitz pond in the south, and from Menitz to east of Krzenowitz. Austerlitz (Slavkov) lies 1.1 km beyond the east edge, at (14331,5383); the Allied retreat bearing stays 90.

### Places (Nominatim / OpenStreetMap, 2026-12-01 [S]; village point = OSM admin-centre node)
| Place | lat, lon | new x,y | old x,y | Source |
|---|---|---|---|---|
| Telnitz (Telnice) | 49.1019, 16.7178 | 2758,11132 | 4650,8800 | Nominatim [S] |
| Sokolnitz (Sokolnice) | 49.1137, 16.7211 | 2999,9820 | 4450,7200 | Nominatim [S] |
| Sokolnitz castle | 49.1192, 16.7266 | 3400,9208 | 4330,6950 | OSM 'zamek Sokolnice' [S] |
| Pheasantry | ~49.123-49.128, 16.729-16.734 | 3560-3930, 8330-8960 | (light woods 4650-5250, 7500-8050) | OSM 'Bazantnice' road north of the castle park [S]; extent [U] |
| Kobelnitz (Kobylnice) | 49.1380, 16.7318 | 3780,7118 | 4350,5500 | Nominatim [S] |
| Puntowitz (Ponetovice) | 49.1522, 16.7423 | 4546,5538 | (unlabelled town 3300,5300?) | Nominatim [S] |
| Girzikowitz (Jirikovice) | 49.1671, 16.7585 | 5728,3881 | none | Nominatim [S] |
| Pratzeberg (Pracky kopec) 324 m | 49.1279, 16.7635 | 6093,8241 | hill 6500,5700 | OSM peak, ele 324 [S]; austerlitz.org PS20 324 m [S] |
| Pratze (Prace) | 49.1413, 16.7652 | 6217,6751 | zone 6100,5900 | Nominatim [S] |
| Stare Vinohrady 290-296 m | 49.1482, 16.7859 | 7727,5983 | zone 6900,4900 | komoot highlight 7937758 [S]; austerlitz.org PS7 296 m [S] |
| Blasowitz (Blazovice) | 49.1657, 16.7858 | 7720,4037 | (town 5500,3700?) | Nominatim [S] |
| Krug (Kruh, inn on the road) | 49.1846, 16.7995 | 8719,1935 | none | OSM bus stop 'Holubice, kruh' on road 430 [S] |
| Holubice | 49.1775, 16.8121 | 9639,2725 | none | OSM village node [S] |
| Santon 284-296 m | 49.1885, 16.7639 | 6122,1501 | hill 3900,2500 | OSM peak, ele 296 [S]; SRTM 284 [S] |
| Bosenitz (Tvarozna) | 49.1918, 16.7715 | 6676,1134 | none | Nominatim [S]; German name: Wikipedia via search [S] |
| Zuran 286 m | 49.1798, 16.7384 | 4261,2469 | none | OSM viewpoint [S] |
| Augezd (Ujezd u Brna) | 49.1043, 16.7574 | 5648,10865 | town 5600,9400 | Nominatim [S] |
| Satschan (Zatcany) | 49.0879, 16.7337 | 3918,12689 | none | Nominatim [S] |
| Krzenowitz (Krenovice) | 49.1422, 16.8293 | 10894,6651 | none | Nominatim [S] |
| Posoritz post-house | 49.1852, 16.8262 | 10668,1868 | none | OSM 'Stara Posta' [S] |
| Austerlitz (Slavkov) | 49.1536, 16.8764 | 14331,5383 (off map) | none | Nominatim [S] |

Lines: the Goldbach is the Ricka (OSM relation 7052180, `alt_name` Zlaty potok) [S], simplified to 40 m. The Bosenitz brook is the Tvarozensky potok and the Roketnice (OSM) [S], joining the Goldbach at Puntowitz. The Pratzen brook is the Pracky potok (OSM) [S]: the "Kobelnitz and Puntowitz ravines" run up it to Pratze. The Littawa is OSM relation 7033415 [S]. The Brno-Olomouc road is OSM route II/430, the old imperial road past Bellowitz, the Santon, Krug and the Posoritz post-house [S]. Village roads along the Goldbach and over the Pratzen are drawn village to village [U, modern line].

Ponds: the Satschan and Menitz ponds (drained 1819-36) and the Kobelnitz and Puntowitz ponds are traced from the USMA Department of History maps "Situation, 1800 Hours, 1 December" and "Situation, 0900 Hours, 2 December" (Wikimedia Commons) [S]. The maps are drawn loosely: an affine fit on 11 villages leaves ~200 m rms, so the traces are rubber-sheeted (affine plus inverse-distance residuals on the villages). Their outlines are [U] to about 200 m.

### Relief
SRTM 30 m heights (OpenTopoData `srtm30m`) were sampled on a 200 m grid over the map (4,690 points) [S]. They were fitted with the map format's own primitives: a level `set`, a `tilt`, 70 gaussian `hill`s (radii 450-4,000 m, chosen greedily, weighted to the battle area) and four summit corrections (the Santon, the Pratzeberg, the Stare Vinohrady and the Zuran). The fit's rms error is 5.9 m in the battle area. Check of "about 100 m": Pratzeberg 321 m on the map (323 SRTM, 324 survey) against the Goldbach at Kobelnitz 211, Sokolnitz 207 and Telnitz 196 m. So the summit stands **110-125 m** above the valley below it [S], and the northern plateau (Stare Vinohrady 291 m) about 75 m above the brook at Puntowitz (218 m). The old map had a 122 m gaussian on a 200 m base.

### Positions (06:30, 2 December), and how they were placed
The 1 December 18:00 positions come from USMA map 22 (read through the affine fit, ~200 m) [S]: Lannes from the Santon to (6060,3420); Bessieres's Guard by the Zuran (3160,2490); Bernadotte on the road at Bellowitz (2160,2140); Murat north of Schlapanitz (2710,3450); Vandamme (4450,4520) and St-Hilaire (3830,5350) west of the Goldbach; Legrand behind the Goldbach, with outposts from Kobelnitz to Telnitz. On the Allied side: Dokhturov from (4950,10690) to (6980,8760); Langeron from (6220,8080) to (7370,6070); Przybyszewski about (7400-8080, 5130-6100); Kollowrath and Miloradovich about (9270,6230); Liechtenstein about (7800,6880); the Russian Guard by Krzenowitz (11380,6860); Bagration off the map north-east, by Raussnitz. The 09:00 positions come from USMA map 23 [S]: Lannes (7000,2000-2400); Murat (5900,3130), heading for (7180,3400); Bernadotte (6850-6900, 3870-4240); Vandamme (6440,5440); St-Hilaire (6150,6710); Bagration's head at Krug (8870-9080, 1960-2190); Liechtenstein (7710-8530, 3430-3640); the Russian Guard (7330-8480, 3920-4120); Kollowrath (8160,6540).

| Command | 06:30 centre | facing | Basis |
|---|---|---|---|
| St-Hilaire | 4610,6370 | 108 | East of the Goldbach below Puntowitz-Kobelnitz (Sigler 2011 [S]). Vare on the left, Morand beside him, Thiebault 300 paces behind |
| Vandamme | 5630,4710 | 112 | "Massed in front of" Girzikowitz (Sigler [S]) |
| Legrand | Telnitz 2670,11130; Sokolnitz and castle 2860,9770; reserve 3250,8525 | 90 | Lower Goldbach from Kobelnitz to Telnitz (Sigler [S]); 3e Ligne in Telnitz, 26e Legere in Sokolnitz (Wikipedia [S]); reserve spot [U] |
| Lannes | Suchet 6130,1610; Caffarelli 6040,2680 | 100 | Santon to Girzikowitz (USMA 22 [S]); Santon held by an infantry regiment with 18 guns (Wikipedia [S]); division order [U] |
| Murat | 5285,3065, four lines | 80 | Between Lannes and Bernadotte (USMA 23 [S]), facing the Allied right; order of lines [U] |
| Bernadotte | 5035,4170 | 90 | Behind Girzikowitz (USMA 23 [S]; dawn spot [U]) |
| Guard | foot 4480,2880; horse 4300,3615 | 90 | Between the Zuran and Girzikowitz (austerlitz.org PS2, PS23 [S]) |
| Oudinot | 3520,5420 | 90 | By the Puntowitz pond (austerlitz.org PS22 [S]; spot [U]) |
| Davout (arrivals) | west edge, y 11560-11880 | 90 | From Raigern by the south-west (USMA 23 [S]) |
| Kienmayer | 4710,10960 (cavalry 5150,11310) | 265/270 | Below Augezd on the road to Telnitz [U] |
| 1st Column | 5810,9910 | 248 | Above Augezd (USMA 22 [S]) |
| 2nd Column | 7000,7400 | 243 | On the Pratzeberg (USMA 22 [S]) |
| 3rd Column | 7650,5580 | 230 | North of Pratze (USMA 22 [S]) |
| 4th Column | 9160,6210 | 262 | East of Pratze (USMA 22 [S]) |
| Liechtenstein | 7820,7000 | 270 | Bivouac behind Langeron (USMA 22 [S]) |
| Bagration | 9360,1880 | 270 | Posoritz post-house to Krug and Holubice (austerlitz.org PS25-26; USMA 23 [S]) |
| Russian Guard | 11450,6110 | 270 | By Krzenowitz (USMA 22 [S]) |

Intervals: battalion columns at the 1791 deploying interval, line3 front + 8 toises (15.6 m) [V] (`docs/research/params/drill_manuals_1791_1792.md`). French battalions stand at 112-126 m centres; the 650-man Russian battalions at 146 m [U: Russian regulations not read]. Lines are 300 paces (228.6 m) apart (Dundas 1788 [V], same note). Cavalry regiments are 30 m apart in line [U: no cavalry interval sourced]. No two bodies overlap at 06:30.

Script changes forced by the ground (all [S] unless marked):
- 3rd Column ordered at 07:00, was 08:05: the columns marched from about 07:00 (conduct doc), Przybyszewski's men "engaged in battle from 7 a.m." (Wikipedia), and "by 0800 the last of the first three columns had cleared the Pratzeberg" (Sigler). On the real ground its march to the castle is ~5.5 km, against 2.7 km on the old map.
- Liechtenstein's 07:15 move goes to (7550,3250), west of Blasowitz (USMA 23), by the gap between the 3rd and 4th Columns [U route].
- The Russian Guard moves up behind Blasowitz at 07:00 (USMA 23 position [S], hour [U]).
- Lannes advances to (7400,2050), east of the Santon on the road (USMA 23 [S]).
- The 1st-3rd Column batteries and Miloradovich's start limbered: they march with their columns. Left unlimbered, they crawl at ~3.5 m/min under a move order (review engine item 2), and on the real ground the 4th Column's guns stood as a gun line 500 m from the Stare Vinohrady and broke Vandamme by roundshot (seed 3: 170 of 245 casualties in one battalion came from one light battery). Kollowrath's two batteries stay in battery at the rear of the bivouac [U]; limbered, they converge on one point and stand on each other (review engine item 1).
- Every other script target is moved to the same feature on the real ground, for example Telnitz, Sokolnitz, the castle, the Stare Vinohrady and the Pratzeberg.

Zones: `pratzen` is a circle through the Pratzeberg summit and Pratze village, (6150,7500) r 1000. `telnitz` and `sokolnitz` sit on the villages. `staro_vinohrady` is at (7727,5983) r 500. `ponds` covers the Satschan pond, (4170,12280) 3000 x 1340.

### Keyframes (real ground)
| id | at | command | pos (sd) | facing (sd) | basis |
|---|---|---|---|---|---|
| dp_sth_massed | 08:30 | st_hilaire | 4620,6330 (300) | 108 (20) | Sigler [S] |
| dp_vandamme_massed | 08:30 | vandamme | 5630,4710 (300) | 112 (20) | Sigler [S] |
| dp_telnitz_held | 08:30 | legrand_tel | 2700,11130 (200) | 90 (25) | Wikipedia, Sigler [S] |
| dp_sokolnitz_held | 08:30 | legrand_sok | 2900,9700 (250) | 90 (25) | Wikipedia [S] |
| dp_col1_telnitz | 08:30 | col1 | 3300,11050 (400) | 260 (25) | Wikipedia; USMA 23 [S] |
| dp_col2_descending (C) | 08:30 | col2 | 4500,9200 (500) | 243 (25) | conduct doc; USMA 23 [S] |
| dp_col4_plateau | 08:30 | col4 | 8700,6400 (500) | 262 (20) | historyofwar [S]; midway between USMA 22 and 23 [S, interpolated] |
| dp_sth_pratzeberg | 09:45 | st_hilaire | 6200,7500 (350) | 90 (30) | Sigler's 'hook', frenchempire [S] |
| dp_vandamme_climbing | 10:00 | vandamme | 7550,5900 (400) | 112 (30) | "less than twenty minutes" (Wikipedia [S]); was 600 m short of the hill |
| dp_col4_counter | 09:45 | col4 | 7000,7000 (400) | 265 (35) | historyofwar, Sigler [S] |
| dp_bagration_line (C) | 10:00 | bagration | 9200,1950 (450) | 270 (25) | Wikipedia, austerlitz.org, USMA 23 [S] |
| dp_lannes_advance (C) | 10:00 | lannes | 7200,2200 (500) | 90 (20) | USMA 23 [S] |
| dp_rguard_counter | 12:45 | rguard_inf | 8000,5500 (450) | 245 (30) | historyofwar; USMA 23 [S] |
| dp_vandamme_vinohrady | 12:45 | vandamme | 7550,5900 (400) | 90 (35) | historyofwar [S] |
| dp_guard_cav_rapp (C) | 13:15 | guard_cav | 7600,5600 (500) | | frenchempire [S]; hour [U] |
| dp_sth_wheel_south (C) | 14:30 | st_hilaire | 4300,9000 (600) | 230 (40) | Sigler, Wikipedia [S] |
| dp_friant_goldbach (C) | 14:30 | friant | 2750,10450 (600) | 90 (30) | historyofwar [S] |

Sources added this section: Nominatim and the OpenStreetMap API (ODbL); OpenTopoData SRTM 30 m; USMA Department of History, "Austerlitz and Vicinity, 1805", maps 22 and 23 (Wikimedia Commons); J. Sigler, "The Battle of Austerlitz and the Principles of War", napoleon.org (Napoleonic Scholarship 4, 2011); austerlitz.org history trail (PS1-PS29); komoot highlight 7937758 (Stare Vinohrady).

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from the timeline in docs/research/review/austerlitz_review.md (Wikipedia, warhistory.org, historyofwar, frenchempire, napoleon-empire, Sigler 2011 [S]): first contact at Telnitz ~08:00, then Sokolnitz; the 4th Column held on the Pratzen until surprised ~09:00 by St-Hilaire on the Pratzeberg and Vandamme toward the Stare Vinohrady; Friant's counter-attacks from ~10:00; the Russian Guard's assault ~13:00 and Rapp's charge; from ~14:00 the French centre turned south onto the Allied left. The north flank (Lannes, Murat against Bagration and Liechtenstein) has no sourced hour in the docs and is not graded. Sds 20-40 min.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_telnitz` | kien_inf, col1 | legrand_tel | first_contact | first contact 08:00 (20) | melee | A |
| `k_sokolnitz` | col2, col3 | legrand_sok | first_contact | first contact 08:30 (30) | melee | B |
| `k_col4_surprised` | col4 | napoleon | not_engaged | 06:30-08:45 (15) | melee | B |
| `k_pratzeberg` | st_hilaire | col4 | first_contact | first contact 09:15 (20) | melee | A |
| `k_vandamme` | vandamme | col4 | first_contact | first contact 09:30 (25) | melee | B |
| `k_friant` | friant | kienmayer, col1, col2, col3 | first_contact | first contact 10:00 (30) | melee | B |
| `k_rguard` | rguard_inf | vandamme | first_contact | first contact 13:00 (30) | melee | A |
| `k_rapp` | guard_cav | rguard_cav | first_contact | first contact 13:15 (30) | melee | B |
| `k_turn_south` | st_hilaire, vandamme | col1, col2, col3 | first_contact | first contact 14:15 (after 13:30) (40) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_telnitz`: First contact at Telnitz ~08:00, which the 3e Ligne defended (Wikipedia [S]; warhistory.org 2019 [S]).
- `k_sokolnitz`: Langeron's 2nd and Przybyszewski's 3rd Columns come down on Sokolnitz, held by the 26e Legere (Wikipedia [S]). Time: after Telnitz, design (07:00-09:00 descent).
- `k_col4_surprised`: The 4th Column is held back on the plateau and is surprised by Soult's attack out of the mist (historyofwar [S]; Wikipedia [S]).
- `k_pratzeberg`: St-Hilaire climbs to the Pratzeberg and meets the 4th Column as it turns back to retake the plateau (Wikipedia [S]; historyofwar [S]). Mist clears ~08:45, attack ordered ~09:00.
- `k_vandamme`: Vandamme's division climbs toward the Stare Vinohrady against Kollowrath's and Miloradovich's troops (Wikipedia [S]).
- `k_friant`: Friant counter-attacks at Telnitz and Sokolnitz from ~10:00 (historyofwar [S]).
- `k_rguard`: The Russian Guard moves ~11:30 and assaults the Stare Vinohrady ~13:00, breaking Vandamme's first line (historyofwar [S]; frenchempire [S]).
- `k_rapp`: Napoleon sends Rapp with the Guard Chasseurs and Mamelukes, then the Grenadiers a Cheval; the Russian Guard cavalry breaks (warhistory.org 2019 [S]; frenchempire [S]). The hour is not sourced [U]; disposition dp_guard_cav_rapp (13:15).
- `k_turn_south`: With the centre won, St-Hilaire and Vandamme turn south onto the rear of the Allied left (Wikipedia [S]; conduct doc CA-10 [S]). First contact after 13:30.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `dp_sth_massed`: deployment (on its starting ground (41 m), before contact, max z 0.08)
- `dp_vandamme_massed`: deployment (on its starting ground (3 m), before contact, max z 0.01)
