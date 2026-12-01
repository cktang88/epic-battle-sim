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

## 8. Disposition keyframes (realism review, 2026-12-01)

The four position checkpoints of section 3 (`legrand_tel_hold`, `legrand_sok_hold`, `liech_cover_centre`, `davout_goldbach_hold`) are replaced by 17 disposition keyframes (`dp_*`). Tags: [V] read in the source this session; [S] secondary source read this session or in the conduct doc; [U] unverified.

### Map frame and its limits
Goldbach x ~4300-4800 (stream polyline); Telnitz (4650,8800); Sokolnitz (4450,7200) and castle (4330,6950); Kobelnitz (4350,5500); Pratzen plateau hill centre (6500,5700), zone (6100,5900); Stare Vinohrady zone (6900,4900); Santon hill (3900,2500); Olmutz road y ~3400-3500. The French are west and face east (90); the Allies east and face west (270).
Against the ground (village coordinates, [U] from memory, not checked this session) the map is compressed about 0.6x north of Sokolnitz: Sokolnitz to the Pratzeberg is ~2.9 km east on the ground and 2.05 km on the map; the Santon lies ~2.6 km east of Sokolnitz on the ground but 0.55 km *west* of it on the map. The keyframes therefore use the map's own features, with position sds of 200-600 m. A re-map is an open item, not done here.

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
