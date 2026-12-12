# Grading reference: Waterloo (18 June 1815)

Companion to `scenarios/waterloo.json` and `docs/research/conduct/waterloo.md`. Scope: aims of each side, aspect weights, position and loss checks for grading the sim.

Source status for this file:
- The conduct doc (`docs/research/conduct/waterloo.md`) is the base for timings, unit behaviour and CW-1 to CW-15. Its sources are Wikipedia, napoleon-empire.org, napoleonguide.com and historyhit, not the primary Siborne or Adkin texts.
- Four web searches this session, all returning search snippets rather than full pages: (1) Wellington's dispatch to Bathurst (Wikisource), (2) Napoleon's aim, (3) Blucher's promises to Wellington, (4) Uxbridge's wound and Ponsonby's death. One search remains unused.
- Not verified: the exact "Night or the Prussians must come" wording, the exact Blucher letter, and any clock time for Uxbridge's wound or Ponsonby's death. These are marked [U] where used.
- The [current order of battle](../../../scenarios/waterloo.json) gives 66,176 French, 54,666 under Wellington and 35,118 under Blücher, or 89,784 on the Allied side. These are sums of count × men over each command tree. The original grading proposal used 54,904 under Wellington. The [La Haye Sainte review](../audit/waterloo_source_check.md) records the later change from 54,750 to 54,666. The historical estimates and grading bands remain unchanged.

Tags: [S] stated in a fetched or searched source; [K] background knowledge; [U] unverified or conflicting; [D] derived arithmetic.

---

## 1. Aims of each side

### Wellington (allies)

- **Aim:** hold the Mont-Saint-Jean ridge until the Prussians arrive. Wellington's dispatch to Bathurst (19 June 1815) records that Blucher "had promised me that, in case we should be attacked, he would support me with one or more corps, as might be necessary" [S, search snippet of the Wikisource transcription; full text not read].
- **Commitment:** after a 15 June meeting he reported "the most satisfactory promises of support" from Blucher [S, Clausewitzstudies note citing a letter from Gerlach; search snippet].
- **Willing to pay:** a defensive battle on a reverse-slope position with the infantry in the open, with cavalry committed at its discretion. Uxbridge's cavalry charge (Union Brigade) was part of this, and it was lost [S, Wikipedia via conduct doc §5.1].
- **Clock aim:** survive until the Prussians arrive. The often-quoted "Night or the Prussians must come" is [U]; it is in the conduct doc but not in any primary text read.

### Napoleon (French)

- **Aim:** defeat Wellington before the Prussians can join in. Searched sources describe Napoleon wanting to beat Wellington "before the Prussians could arrive in force" [S, Britannica and National Geographic search snippets; secondary].
- **Method:** a diversion against Hougoumont, then a main assault on the centre to open the road to Brussels [S, same snippets].
- **Why speed mattered:** Wellington had withdrawn after Ligny and planned to hold until the Prussians came to his aid [S, search snippet]. Grouchy's absence meant no help from the south-east [S, search snippet].
- **Willing to pay:** the Guard and most of the cavalry, committed late in the day. The Middle Guard attack at about 19:30 was the last throw [S, conduct doc §5.2 and §8.1].

### Blucher (Prussians)

- **Aim:** join Wellington at Waterloo with enough corps to make a decisive difference. Wellington's dispatch records Blucher's promise of support [S, as above]. The 17 June aide-de-camp reached Blucher at about 11:00 and reported that Wellington was fighting a defensive battle [S, search snippet, Clausewitzstudies/napoleon.org material].
- **Willing to pay:** the Prussian march from Wavre under Bulow, with Zieten and Pirch following. Historians credit the Prussian arrival with the decisive effect [S, search snippet; conduct doc §8].
- **Blucher's own letter** to Wellington with "we will" wording was not found [U]. Do not grade on that wording.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | The outcome is the best-attested fact in the battle: the allied hold of the ridge, the French defeat, and the collapse after the Guard's repulse. Wellington's dispatch, Napoleon's aim and Blucher's arrival are all in the searched sources. |
| position | **2** | Historic positions (ridge, Hougoumont, La Haye Sainte, Plancenoit) are well attested in maps and secondary text. But the sim's coordinates are derived, not sourced, and the strengths differ from history (see section 4), so weight below objective. |
| event | **2** | The d'Erlon attack (about 13:30) and the Guard attack (about 19:30) have wide agreement. The cavalry timing (16:00 vs 17:00) and the La Haye Sainte fall (17:30 to 18:30) conflict across sources [U]. |
| losses | **2** | Totals agree in outline (Allied about 17,000; Prussian about 6,600-7,000; French about 25,000 killed and wounded plus about 8,000 captured) but the denominators do not. The sim's army sizes are below the historical ones. Bands, not points. |
| leaders | **2** | Picton's death in the bayonet charge is well attested (Wellington's dispatch, conduct doc §7). Ponsonby's death is attested without a time [U]. Uxbridge's leg wound is attested, late in the action, without a clock time [U]. Ney's horses and Napoleon's presence are narrative, not checkable. |

Note on losses weight: the sim's French strength is 66,176 against a historical 72,000 to 74,500, and Wellington's is 54,666 against 68,000 to 74,326. Losses are graded as fractions of the sim's own start strength, so the sim's smaller armies make the bands tighter for the French and looser for Wellington. See section 4.

**Ready-to-paste:**
```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 2, "leaders": 2, "note": "Outcome and aims are attested in Wellington's dispatch, Napoleon's aims and Blucher's arrival; positions are derived from the map, not sourced; event timings conflict for the cavalry and La Haye Sainte; loss totals agree in outline but the sim's army sizes differ from history."}}
```

---

## 3. Position checkpoints

### Coordinate frame

- Map 9000 x 6000 m (`map.width`, `map.height`). Allied ridge zone centre (4500, 1950), size 3500 x 200 (`zones.ridge`).
- Wellington's army faces south from the reverse slope. The Ohain road and crest run near y 2000–2040 on the elevation map.
- The French approach from the south. The Brussels road crosses the ridge near (4000, 2000).
- Plancenoit zone centre (5450, 4450), size 320 x 260 (`zones.plancenoit`), so the east edge is x 5610 and the north edge y 4320.
- Prussians arrive from the east (Bulow at x 8650).

### Checkpoints

The original proposals below have been superseded in part by §§8–10. The retained `wellington_ridge_centre` samples the men-weighted centre of fighting troops under `wellington`, excluding Blücher's separate command. It cannot locate the commander personally or establish all-day occupation. The reverse-slope deployment supports the choice of ground. The point, sampling time and tolerance are reconstruction choices.

```json
{"id": "bulow_plancenoit_contact", "grade": "B", "kind": "position", "command": "hiller", "at": "17:00", "pos": [5610, 4450], "tol": 200, "desc": "Prussian IV Corps (Hiller's brigade) at the eastern edge of Plancenoit by 17:00. Sources: conduct doc CW-11 (Prussians reach Plancenoit 16:30-17:00, +/-30 min) and section 8.1 (Prussian pressure on Plancenoit 16:30-20:00). Coordinates: the east edge of zones.plancenoit (5450 + 160). Prussians came from the east. Overlap: the script's Hiller target is near this point, so the check tests contact at the village edge rather than the order's target."}
```

```json
{"id": "wellington_ridge_centre", "grade": "A", "kind": "position", "command": "wellington", "at": "15:00", "pos": [4000, 2000], "tol": 250, "desc": "The fighting army under Wellington is centred near the ridge and Brussels road junction at 15:00. This measures the army centroid. Wellington's own location is a separate question. The junction at approximately (4000, 2000) and the 250 m tolerance are reconstruction choices based on the reverse-slope deployment in conduct/waterloo.md section 7."}
```

```json
{"id": "middleguard_ridge", "grade": "B", "kind": "position", "command": "middleguard", "at": "19:30", "pos": [3600, 2050], "tol": 300, "desc": "Middle Guard column reaches the allied crest about 19:30, between La Haye Sainte and the Brussels road, opposite Maitland and Adam. Sources: conduct doc CW-13 (Middle Guard attack about 19:30, repulsed by Maitland's Foot Guards and Chassé's Dutch) and section 8.1. Coordinates: midway between La Haye Sainte (3965, 2240) and Maitland's brigade (3250, 1935). Overlap: the script's Middle Guard target is about 100 m away, so the check tests arrival at the crest, not the order."}
```

```json
{"id": "union_charge_valley", "grade": "C", "kind": "position", "command": "union", "at": "14:15", "pos": [4300, 2350], "tol": 300, "desc": "Union Brigade has charged down the reverse slope into the valley south of the crest, near La Haye Sainte. Sources: conduct doc section 5.1 (Union Brigade charge 14:00-15:00, after d'Erlon's repulse; Ponsonby's counter-charge). Coordinates: an estimate of the charge's extent in the valley, derived from the brigade's start (4600, 1770) and the French column front. Only the direction is sourced; grade C."}
```

```json
{"id": "derlon_mid_slope", "grade": "B", "kind": "position", "command": "derlon", "at": "13:50", "pos": [4500, 2500], "tol": 300, "desc": "I Corps columns about halfway up the slope toward the allied crest at 13:50, having begun the attack at about 13:30. Sources: conduct doc section 6.2 and CW-2 (d'Erlon's attack begins no earlier than 13:00, reaches the allied line by 13:30, +/-15 min). Coordinates: the French start line at y about 3300 and the crest at y about 2000, halved and rounded. Overlap: the script's Donzelot target is at (4470, 2060), but the check is the midpoint of the approach, not the crest."}
```

```json
{"id": "milhaud_front_squares", "grade": "C", "kind": "position", "command": "milhaud", "at": "16:00", "pos": [3800, 2300], "tol": 300, "desc": "Milhaud's cuirassiers in the valley below the squares near La Haye Sainte at about 16:00, first wave. Sources: conduct doc section 5.2 and CW-7 (first Ney cavalry attack 15:30-16:00, about 4,800 sabres). Coordinates: the valley just south of the crest and west of La Haye Sainte, derived from Milhaud's start (4300-4450, 3720) and the squares' line. Only the timing and direction are sourced; grade C."}
```

What is not checkpointed, and why: the Gallic and Prussian arrival at Plancenoit before 16:30 (not supported); Uxbridge's wound (no clock time); Ponsonby's death (no time and no sourced position).

---

## 4. Prisoner and killed checks

### Starting strength (sum of count x men from `waterloo.json`)

- French `napoleon`: **66,176**
- Wellington `wellington`: **54,666**
- Blucher `blucher`: **35,118**
- Side `al` (Wellington plus Blucher): 89,784
- Side `fr`: 66,176

Historical start strengths for comparison: French 72,000-74,500 [S, Wikipedia]; Anglo-allied field army 68,000-74,326 [S, Wikipedia]; Prussians about 50,000 present [S, Wikipedia].

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| French killed and wounded | Wikipedia | 24,000-27,000 | 24,000/66,176 = 0.363; 27,000/66,176 = 0.408 |
| French captured | Wikipedia | about 8,000 | 8,000/66,176 = 0.121 |
| French casualties (killed+wounded+captured) | derived | 32,000-35,000 | 0.483-0.529 |
| Wellington killed | Wikipedia | 3,500 | 3,500/54,666 = 0.064 |
| Wellington total | Wikipedia | 17,000 (killed 3,500, wounded 10,200, missing 3,300) | 17,000/54,666 = 0.311; without missing 13,700/54,666 = 0.251 |
| Prussian total | Wikipedia | 6,604-7,000 | 6,604/35,118 = 0.188; 7,000/35,118 = 0.199 |

Denominator caution: against the historical strengths the fractions shift. Wellington's 17,000 against 68,000 is 0.250; against 74,326 it is 0.229. Prussians' 7,000 against 50,000 is 0.140. The bands below take the wider of the sim-based and history-based values.

### Scenario semantics (from `crates/sim/src/scenario.rs` and `sim.rs`)

- The default count is "casualties" (killed+wounded+captured). `killed` is killed only. `captured` applies to a side only.
- The user's format lists only "captured" or "killed". Casualty totals are therefore written without a `count` key, which selects the default. The `count` key is listed where the source gives killed or captured alone.

### Checks

```json
{"id": "fr_casualties", "grade": "B", "kind": "losses", "side": "fr", "min": 0.42, "max": 0.56, "desc": "French casualties (killed+wounded+captured, default count) 42-56% of the sim's 66,176. Sources: Wikipedia, 24,000-27,000 killed and wounded plus about 8,000 captured = 32,000-35,000 (0.48-0.53 of 66,176). Band widened to cover the historical denominator (72,000-74,500 gives 0.43-0.49) and the sim's own range. Deserters (about 15,000, Wikipedia) are excluded. The scenario's loss_french check (24,000-45,000 absolute) is consistent with this."}
```

```json
{"id": "fr_captured", "grade": "B", "kind": "losses", "side": "fr", "count": "captured", "min": 0.10, "max": 0.14, "desc": "French captured 10-14% of 66,176. Source: Wikipedia, about 8,000 captured (8,000/66,176 = 0.121). Band covers about 6,600 to 9,300."}
```

```json
{"id": "wellington_killed", "grade": "B", "kind": "losses", "command": "wellington", "count": "killed", "min": 0.05, "max": 0.08, "desc": "Wellington's army killed 5-8% of 54,666. Source: Wikipedia, 3,500 killed (3,500/54,666 = 0.064; against a 68,000 historical strength, 0.051). Killed only; wounded and missing are excluded."}
```

```json
{"id": "wellington_casualties", "grade": "B", "kind": "losses", "command": "wellington", "min": 0.22, "max": 0.34, "desc": "Wellington's army casualties (killed+wounded+captured) 22-34% of 54,666. Source: Wikipedia, 17,000 total of which 3,300 missing; excluding missing gives 13,700 (0.251), and the total gives 0.311. Lower bound covers the missing-excluded figure. Upper bound covers the total against the sim's smaller strength. Consistent with the scenario's loss_wellington check (0.18-0.32), which is widened to 0.34 here."}
```

```json
{"id": "blucher_casualties", "grade": "B", "kind": "losses", "command": "blucher", "min": 0.13, "max": 0.22, "desc": "Prussian casualties 13-22% of the sim's 35,118. Source: Wikipedia, 6,604-7,000 total. Against the sim's strength: 0.188-0.199. Against the historical 50,000 present: 0.132-0.140. The band covers both."}
```

Ratio check: French casualties 32,000-35,000 against Allied 17,000 + Prussian 6,600-7,000 gives 1.5 to 1.9. The scenario's ratio check (1.0-2.2) already covers this range.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 2, "leaders": 2, "note": "Outcome and aims are attested in Wellington's dispatch, Napoleon's aims and Blucher's arrival; positions are derived from the map, not sourced; event timings conflict for the cavalry and La Haye Sainte; loss totals agree in outline but the sim's army sizes differ from history."}}
```

---

## Open items

- Full text of Wellington's Waterloo dispatch (Wikisource) to confirm the Blucher support sentence and any "Night or the Prussians" line.
- Blucher's letter to Wellington, if it exists in the form the conduct doc suggests; not found.
- Clock times for Uxbridge's wound and Ponsonby's death (Union Brigade timing, conduct doc section 5.1).
- Whether the sim's `killed` count should include wounded in the Prussian and Wellington checks, or stay killed-only as written.
- The French strength gap (66,176 in the sim against 72,000-74,500 historical) and the Wellington gap (54,666 against 68,000-74,326) should be decided before losses are read as pass or fail.

---

## 8. Disposition keyframes (realism review, 2026-12-01)

The position checks `derlon_mid_slope`, `union_charge_valley` and `milhaud_front_squares` are replaced by 20 disposition keyframes (`dp_*`). `wellington_ridge_centre` is kept. Tags: [V] read in the source this session; [S] secondary source read this session (Wikipedia, *Battle of Waterloo*, sections Preparation to Pursuit, read in full this session) or carried from the conduct doc; [U] unverified. Siborne, Adkin, Hamilton-Williams, Barbero and Hofschroer were not reachable; the times below are Wikipedia's, which follow them.

### Map frame (checked against the ground)
Mont-St-Jean crest and Ohain road y 2000-2040; Brussels road x ~4000; La Haye Sainte (3965,2240), ~250 m in front of the crossroads (ground ~250-300 m); Hougoumont (2750,2650); Papelotte (5600,2340), ~1.6 km east of the road; La Belle Alliance ridge y ~3400, ~1.4 km from the Allied crest (ground ~1.3-1.4 km); Plancenoit (5450,4450); Bois de Paris (6300-6800,3650-4250). Wellington's front 2000-5890 = 3.9 km against the sourced "about 2.5 miles (4 km)" [S]. The map is a fair frame, so position sds are 80-150 m for the deployment and 120-450 m later.

### Sourced facts used [S, Wikipedia]
- Allied infantry "in a line just behind the crest" along the Ohain road (reverse slope); La Haye Sainte held by 400 KGL light infantry; Hougoumont the right, Papelotte the left.
- "A little after 13:00, I Corps' attack began in large columns": Donzelot, Marcognet and Durutte each in one deep column of 8-9 battalions with a front of 160-200 files, echeloned from the left ~400 paces apart, "advancing at about 13:30 over a front of about 1,000 m"; Quiot's brigades against the south/west and east sides of La Haye Sainte. The Household and Union Brigades charged downhill, took the 45e and 105e eagles and were counter-attacked.
- Ney's cavalry "a little before 16:00" (Milhaud and Lefebvre-Desnouettes, ~4,800 sabres), then Kellermann and Guyot (67 squadrons) into the ~950 m between Hougoumont and La Haye Sainte.
- Bulow: the way to Plancenoit open at 16:30; 15th Brigade drove Lobau out of Frichermont; 8 Young Guard battalions to Plancenoit, which changed hands five times; Zieten on Wellington's left from ~18:00.
- "At around 19:30" five Middle Guard battalions in battalion squares, led by Ney obliquely onto Wellington's centre-right, against Maitland, Halkett, Chasse and the 52nd. At the pas ordinaire (76 a minute, ~0.8 m/s, 1791 Reglement [V]) the ~1 km to the crest takes 15-25 min, so the keyframe is at 19:50.

### Keyframes

The [three crest-sector checks](../audit/relative_landmarks.md#waterloo) use the common frontage between Hougoumont and La Haye Sainte, x 2960–3920 and y 2000–2040. For Milhaud, Kellermann and the Middle Guard the coordinates below are map markers. The original uncertainties apply to the distance outside that sector. Section 10 explains why the four 14:15 ridge and farm observations are unscored.

| id | at | command | pos (sd) | facing (sd) | spread sd |
|---|---|---|---|---|---|
| dp_picton_deployed (A) | 11:00 | picton | 5150,1930 (120) | 180 (15) | 15 |
| dp_alten_deployed (A) | 11:00 | alten | 3900,1900 (120) | 180 (15) | 20 |
| dp_maitland_deployed (A) | 11:00 | maitland | 3335,1935 (80) | 180 (15) | 10 |
| dp_derlon_deployed (A) | 11:00 | derlon | 4750,3320 (150) | 0 (15) | 15 |
| dp_reille_deployed (A) | 11:00 | reille | 2800,3380 (200) | 0 (15) | 15 |
| dp_donzelot_ridge (setup) | 14:15 | donzelot | 4470,2120 (120) | 0 (20) | 15 |
| dp_marcognet_ridge (setup) | 14:15 | marcognet | 4850,2120 (120) | 0 (20) | 15 |
| dp_quiot_lhs (setup) | 14:15 | quiot | 3990,2300 (150) | 0 (30) | |
| dp_kempt_hedge (setup) | 14:15 | kempt | 4600,1980 (80) | 180 (20) | |
| dp_union_charge | 14:15 | union | 4800,2700 (300) | 180 (30) | |
| dp_household_charge | 14:30 | household | 4100,2500 (300) | 180 (30) | |
| dp_milhaud_squares | 16:15 | milhaud | 3450,2050 (200) | 0 (35) | |
| dp_alten_squares | 16:15 | alten | 3850,1900 (120) | | |
| dp_kellermann_squares (C) | 16:50 | kellermann | 3450,2100 (250) | 0 (35) | |
| dp_lobau_faces_east | 17:00 | lobau | 5900,3850 (300) | 90 (25) | |
| dp_bulow_plancenoit | 17:30 | bulow | 6300,4050 (400) | 270 (25) | |
| dp_youngguard_plancenoit | 18:15 | youngguard | 5450,4400 (200) | 90 (40) | |
| dp_middleguard_attack | 19:50 | middleguard | 3550,2100 (150) | 350 (25) | |
| dp_maitland_guard | 19:50 | maitland | 3335,1950 (100) | 180 (25) | |
| dp_zieten_left (C) | 19:45 | zieten | 5700,2500 (450) | 240 (45) | |

The d'Erlon keyframes carry `spread_sd` 15 deg: the sources describe each division as one column on one axis of advance, so a division whose bodies face many ways fails them.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Wikipedia's Battle of Waterloo (read in full; it follows Siborne, Adkin, Hamilton-Williams, Barbero and Hofschroer) and the conduct doc [S]: Reille's attack on Hougoumont from ~11:30 and all day; d'Erlon's columns on Picton and Bylandt and Quiot on La Haye Sainte at ~13:30-14:00; the Household and Union Brigades' charge and the counter-charge of Milhaud's cuirassiers and Jacquinot's lancers; Ney's cavalry on the squares a little before 16:00; Bulow on Lobau at Frichermont from ~16:30 and the Young Guard at Plancenoit; the Middle Guard against Maitland, Halkett, Adam and Chasse at ~19:30-20:00. Sds 15-30 min.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_hougoumont_first` | jerome, foy | hougoumont | first_contact | first contact 11:30 (20) | any | B |
| `k_hougoumont_day` | jerome, foy | hougoumont | engaged | 12:00-17:00 (30) | any | B |
| `k_derlon_ridge` | donzelot, marcognet | picton, bylandt | first_contact | first contact 14:00 (30) | any | A |
| `k_quiot_lhs` | quiot | baring | engaged | 14:00-14:30 (20) | any | B |
| `k_heavies` | union, household | donzelot, marcognet, quiot | first_contact | first contact 14:15 (20) | melee | A |
| `k_counter_charge` | milhaud, jacquinot | union | first_contact | first contact 14:35 (20) | melee | B |
| `k_cav_squares` | milhaud, guardcav_light, guardcav_heavy, kellermann | alten, cooke, brunswick, adam | first_contact | first contact 15:55 (20) | any | A |
| `k_bulow_lobau` | bulow | lobau | first_contact | first contact 16:30 (30) | any | B |
| `k_plancenoit` | youngguard | bulow | engaged | 18:00-19:30 (30) | any | B |
| `k_guard_attack` | middleguard | maitland, halkett, adam, chasse | first_contact | first contact 19:50 (15) | any | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_hougoumont_first`: The attack on Hougoumont opens; Allies pushed out of the wood and orchard (Brown [S]; Wikipedia [S]; the start is given as 10:00-11:30, the scenario starts at 11:00).
- `k_hougoumont_day`: Reille's divisions fight for Hougoumont all afternoon (Wikipedia [S]; waterloo_review 11:30-13:00 onwards). Missile or melee.
- `k_derlon_ridge` compares the first missile or melee contact with Picton and Bylandt against the midpoint of the estimated 13:30–14:30 attack window. See §10 for Siborne and Houssaye and the 30-minute uncertainty.
- `k_quiot_lhs`: Quiot's brigades attack La Haye Sainte on its south and west and east sides (Wikipedia [S]). Missile or melee.
- `k_heavies`: The Household and Union Brigades charge downhill into d'Erlon's columns and take the 45e and 105e eagles (Wikipedia [S]). Time: the sources give the charge as 14:00-15:00 (waterloo.md, Brown [S]); 14:15 with sd 20, before the counter-charge.
- `k_counter_charge`: The Union Brigade, out of hand, is counter-charged by Milhaud's cuirassiers and Jacquinot's lancers (Wikipedia [S]; existing routs window 14:00-15:30). Time: after the charge, inside the 14:00-15:00 window.
- `k_cav_squares`: Ney's cavalry, 'a little before 16:00', rides into the ~950 m between Hougoumont and La Haye Sainte against the squares (Wikipedia [S]). Time: disposition dp_milhaud_squares (16:15).
- `k_bulow_lobau`: The way to Plancenoit open at 16:30; the 15th Brigade drives Lobau out of Frichermont (Wikipedia [S]). Missile or melee.
- `k_plancenoit`: Eight Young Guard battalions go to Plancenoit, which changes hands five times (Wikipedia [S]). Missile or melee. Window: disposition dp_youngguard_plancenoit (18:15), design.
- `k_guard_attack`: 'At around 19:30' five Middle Guard battalions are led obliquely onto Wellington's centre-right against Maitland, Halkett, Chasse and the 52nd (Wikipedia [S]); ~1 km at the pas ordinaire is 15-25 min. Missile or melee. Time: disposition dp_middleguard_attack (19:50).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `dp_picton_deployed`: deployment (at the start)
- `dp_alten_deployed`: deployment (at the start)
- `dp_maitland_deployed`: deployment (at the start)
- `dp_derlon_deployed`: deployment (at the start)
- `dp_reille_deployed`: deployment (at the start)

- `dp_household_charge` moved from 14:15 to 14:30: the sources give the charge only as 14:00-15:00 (`docs/research/battles/waterloo.md`, Brown [S]), so 14:15 was an unsourced point; the contact keyframes `k_heavies` (14:15, sd 20) and `k_counter_charge` (14:35) follow the same window.
- `lhs_holds_midday` is scored on Baring's KGL garrison not breaking before 17:15 (`routs` never, 11:00-17:15) instead of the zone majority: the zone passes to Quiot's brigades as soon as they surround the farm, as they historically did at ~13:30, while the garrison held until ~18:00.

## 9. d'Erlon's attack: windows re-sourced from Siborne and Houssaye (2026-12-04)

The checks tied to d'Erlon's columns used a Wikipedia timeline ("a little after 13:00 ... advancing at about 13:30").
Siborne and Houssaye give no clock time for the columns reaching the hedge or the Wavre road. Each window below is
therefore computed from the sourced start, the distance and the sourced pace.

**Inputs.**
- **Start, Siborne 1848** [V]:
  - The order for the attack went at "about half past one, or perhaps a quarter before two o'clock"
    (pp. 391-392), i.e. 13:30-13:45.
  - The columns had already "advanced to the inner brow of the intervening ridge" (p. 385), which lies 600-800
    yards from the Duke's line (p. 384).
  - The four divisions advanced simultaneously (p. 391).
- **Start, Houssaye** *1815 Waterloo* (tr. 1900) p. 193 [V]:
  - The battery opened at "about half-past one", and d'Erlon advanced after half an hour's cannonade, i.e. about
    14:00.
  - The divisions went "in echelons by the left, with intervals of 400 yards": Allix, then Donzelot, then
    Marcognet, then Durutte.
  - They set out from the corps' position, 1,300-1,400 m from the crest (dp_derlon_deployed). **Provenance error
    (corrected in section 10):** Houssaye gives no such distance; 1,300-1,400 m is Wikipedia's morning position. Houssaye
    has the battery suspend its fire "to permit the infantry of d'Erlon to pass", i.e. the columns started behind the
    battery line, as in Siborne.
- **Pace:** *Règlement concernant l'exercice et les manoeuvres de l'infanterie du 1er août 1791* [V] (archive.org
  bub_gb_oVAf_0KIv-gC; 1825 printing bub_gb_E8hRU7bnL4UC, art. 208). The pace is two feet (0.65 m); the pas
  accéléré is 100 a minute; "dans la charge ... ce pas pourra être porté jusqu'à cent vingt par minute". That is
  65-78 m/min. The same article warns that a troop marching long at that rate comes apart.
- **Rule:**
  - Earliest = earliest start + shortest distance at 78 m/min.
  - Latest = latest start + longest distance (with the echelon interval, for Houssaye) at 65 m/min.
  - Disposition times take the middle of the window; an engagement `sd` is half its width.
- **Distances** (map: line y 2020):
  - The hedge position is 100 m before the line, and Bylandt 65 m before it.
  - Quiot's attack position at La Haye Sainte is 280 m before the line.

| Check | Old (Wikipedia) | Siborne | Houssaye | New |
|---|---|---|---|---|
| dp_quiot_lhs | 13:55 | 13:33-13:52 | 14:13-14:17 (1st echelon) | 13:55 (mid of 13:33-14:17; unchanged) |
| k_quiot_lhs | 13:45-14:15 | 13:33-13:52 | 14:13-14:17 | 13:33-14:17 |
| dp_donzelot_ridge | 13:55 | 13:36-13:55 | 14:20-14:26 (2nd echelon) | 14:01 |
| dp_kempt_hedge | 13:55 | as Donzelot | as Donzelot | 14:01 |
| dp_marcognet_ridge | 13:55 | 13:36-13:55 | 14:25-14:31 (3rd echelon) | 14:04 |
| k_derlon_ridge | 13:50 sd 20 | 13:36-13:55 | 14:21-14:26 | 14:01 sd 25 |
| picton_killed | 13:30-14:30 | 13:36-13:55 | 14:20-14:26 | 13:36-14:26 (Donzelot's arrival at the hedge) |
| derlon_repulsed | 13:15-14:45 | -- | -- | 13:33-15:00 |

derlon_repulsed:
- From: the first column's earliest arrival, Quiot at 13:33.
- To: the end of Houssaye bk III ch. III, "From half-past eleven to three o'clock". That chapter covers d'Erlon's
  attack, the heavy cavalry's charge and the counter-charge. The next chapter, "From three to seven o'clock", opens
  with the second attack on La Haye Sainte.

Not changed: k_heavies, k_counter_charge, union_destroyed, dp_union_charge and dp_household_charge. They follow the
fight at the hedge, not the columns' march, and neither source gives the lag in minutes.

**Note for the scenario owner.** Siborne has the columns already at the inner brow of the intervening ridge when the
order came. The scenario starts them on the La Belle Alliance ridge (y 3300), about 1,300 m out. That start is
Houssaye's.

**Effect** (24 seeds, sims identical, scores only): Waterloo fidelity 77.50 -> 78.07.
- Changed: k_derlon_ridge 0.46 -> 0.85; derlon_repulsed 0.70 -> 0.82; k_quiot_lhs 0.44 -> 0.17; picton_killed
  0.34 -> 0.32.
- Unchanged: dp_donzelot_ridge and dp_marcognet_ridge stay 0.06 and dp_quiot_lhs 0.06. The sim's columns start
  1,300 m out at 13:45 and reach the line at about 14:25, after the dispositions' sampling times (see the note
  above); this is now a scenario question, not a grading one.

## 10. d'Erlon's attack graded on attested events, not on the march model (2026-12-04, adversarial review)

**Why section 9 was circular.** Its windows were computed as *sourced start + distance / drill pace*. The scenario
uses the same start and the engine marches at about the same pace, so the checks graded the march model against
itself (hillclimb_review.md, top 10 no. 1). Its Houssaye column also used a 1,300-1,400 m start that is Wikipedia's,
not Houssaye's (see the note added to section 9). Corrected provenance: both Siborne (p. 385) and Houssaye (bk III
ch. III.iii) start the columns behind the battery on the intervening ridge, so the "Houssaye" bounds in section 9 were
40-60 min too late.

**Attested clock times read** [V] (none is derived from a pace):
- The advance: Uxbridge, "very large masses of the Enemy, both D'Erlon's Cavalry and Infantry (supported, too, by a
  tremendous discharge of Artillery from all parts of their line), moving upon our left ... at about 1.30 p.m."
  (Waterloo Letters, ed. Siborne 1891, No. 5 p. 8). Siborne 1848 pp. 391-392: the order "about half past one, or
  perhaps a quarter before two o'clock". Houssaye bk III ch. III.iii: the battery opens at "nearly half-past one" and
  the infantry passes it "after a half-hour's cannonade" (~14:00).
- The repulse: Siborne 1848 p. 435, "the French were repulsed in their grand attack upon the Centre and Left ... It
  might be about half past two o'clock."
- The heavy cavalry's charge, by its officers: Lord E. Somerset, "About 1 p.m., simultaneously with the attack on the
  left of the high road" (Waterloo Letters ~p. 41); Clark Kennedy (Royals), "somewhere about one o'clock or a little
  sooner, but I cannot be certain as to time" (No. 35 ~p. 67); Tomkinson (16th LD), "being about one o'clock" (No. 59).
  These are an hour earlier than Uxbridge's own 13:30, who gave the order to charge after seeing the advance, and than
  Siborne, who had these letters. Watches on the field disagreed by up to an hour (Nofi 1998 p. 182 via Wikipedia);
  they are recorded, not used.
- Picton's death: in the bayonet fight at the hedge, before the charge (Houssaye bk III ch. III.iv); no clock time
  in any source read.

**Envelope.** d'Erlon's attack ran from the advance (~13:30) to the repulse (~14:30). Each check is now graded on it:

| Check | Section 9 (pace-derived) | Now (attested) |
|---|---|---|
| k_derlon_ridge | 14:01 sd 25 | 14:00 sd 30 (centre and half-width of 13:30-14:30) |
| picton_killed | 13:36-14:26 | 13:30-14:30 |
| derlon_repulsed | 13:33-15:00 | 13:30-14:45 (Siborne's "about half past two" + 15 min) |
| k_quiot_lhs | 13:33-14:17 | 14:00-14:30 (latest attested start, Houssaye, to the repulse; the farm is ~500 m from the battery line, the first resistance per Siborne p. 393) |
| dp_donzelot_ridge, dp_marcognet_ridge, dp_quiot_lhs, dp_kempt_hedge | scored at 13:55-14:04 | reported, not scored (aspect `setup`), sampled at 14:15 |

The four dispositions lose their score because no source gives the clock time at which the columns stood there: any
time chosen inside the envelope is a pace assumption. Their positions are still printed in the eval.
k_heavies, k_counter_charge, dp_union_charge, dp_household_charge and union_destroyed are unchanged (they follow the
fight at the hedge; the eyewitness times above conflict and are recorded).

**Test of circularity** (24 seeds, the same sims graded three ways; local regrade of identical runs):

| Sim | Wikipedia windows (pre-69d4d7a) | Section 9 windows (69d4d7a) | Attested envelope (this section) |
|---|---|---|---|
| without 97dd4d8 (columns start 1,300 m out) | 77.50 | 78.07 | 80.15 |
| with 97dd4d8 (start at the inner brow, main) | 79.03 | 79.65 | 81.09 |
| 97dd4d8's effect | +1.53 | +1.58 | +0.94 |

- 69d4d7a's +0.57 came only from its windows (sims identical): circular, superseded here.
- 97dd4d8 is **not** circular: its start place is attested by both authors, and its gain holds under the Wikipedia
  windows (+1.53), which it could not have been tuned to, and under the attested envelope (+0.94). The 12:45 order time
  and the exact spot stay [U]. With it, contact comes at 14:02 (24-seed median) against 14:14 without it, and the
  heavies at 14:20 against 14:28.
- The +1.44 from section 9 to this section on main is the four unscored dispositions (they lost 1.23, 1.09, 0.76 and
  0.18 points), not a sim change. Their 14:15 sample: Donzelot 0.81, Marcognet 0.85, Quiot 0.77, Kempt 0.73 on main
  against 0.19, 0.27, 0.51, 0.77 without 97dd4d8.
- Still failing on history, not on windows: picton_killed (0.34: Picton is killed in the window in 1 of 24 runs), derlon_repulsed
  (0.77: the rout comes at 14:51, after Siborne's ~14:30), k_counter_charge (0.11), dp_union_charge (0.09).
