# Grading reference: Cowpens (17 January 1781)

This reference accompanies `scenarios/cowpens.json` and `docs/research/conduct/cowpens.md`. It covers aims, aspect weights, position, losses and surrender.

The aims below rely on search summaries. Figures attributed to Babits (*A Devil of a Whipping*) come from secondary accounts. Sections 4 and 7 identify the primary texts and later narrative checked for the surrender of the 71st.

Evidence tags distinguish primary texts checked directly **[V]**, secondary accounts read directly **[S]**, material from the conduct notes **[D]**, search summaries **[W]**, local estimates **[C]** and Babits figures reported second-hand **[B]**.

---

## 1. Aims of each side

### Americans (Morgan)

- **Aim: fight on a chosen position with the Broad River at his back, rather than keep retreating.** Crossing the flooded Broad with Tarleton on his heels risked being caught in the ford; Morgan decided to stand [W, NPS summary and NCpedia summary]. The conduct doc has Morgan choosing the ground deliberately after crossing the Broad [D, NPS].
- **Aim: militia to fire two volleys, then retire behind the Continentals.** Morgan's order as relayed by NPS and Wikipedia: fire "a heavy, galling fire", then retire through the regiments behind [D]. Two-volley count [W, search summary: militia "firing two volleys before pulling back"]. Babits may give five at close range [B, SC Encyclopedia snippet; unresolved, see conduct doc §10.1].
- **Aim, once the British front is engaged: turn the line and volley-and-charge the British regulars.** Morgan's letter as quoted in JAR: "formed, advanced on the Enemy & gave them a fortunate Volley which threw them into Disorder" [D].
- **Willing to pay:** the militia's first line, which is meant to take the heaviest fire and then withdraw; and the risk of a refused flank (Virginia company on Howard's right) [D].

### British (Tarleton)

- **Aim: catch and destroy Morgan's column before it can cross the Broad River.** Cornwallis's dispatch (as summarised by Mount Vernon and NCpedia) told Tarleton to oblige Morgan to repass the Broad, and Tarleton pushed hard to catch him before the river [W]. The brief's wording "destroy Morgan's force" is the intent of the attack, not a quoted order; the sources state it as pursuit to cut Morgan off [W, C].
- **Aim, at the attack: strike at once, without waiting for the 71st or for study of the American line.** NPS and Wikipedia [D]; scenario note "without waiting for the 71st" [D].
- **Willing to pay:** a line advancing into the militia's fire at close range, and Tarleton's own reading that the dragoons would clear the militia [D]. The Legion cavalry refused a charge, so the risk was not uniformly accepted [D, JAR].

Neither side's aim requires a stand at a fixed point beyond the first clash; the battle was a meeting engagement in the sense that Morgan had halted to fight and Tarleton attacked at once on the morning of the 17th [D].

---

## 2. Aspect weights

| Aspect | Configured weight | Justification |
|---|---|---|
| objective | **3** | Both aims are sourced in summaries [W] and the conduct doc [D]: Morgan's river-at-back stand and two-volley militia plan; Tarleton's pursuit to cut Morgan off before the Broad. Outcome (British line broken, surrender) is attested in NPS and Wikipedia [D]. |
| event | **2** | Ordered sequence is well attested (skirmish, militia volleys, dragoon pursuit, 71st flank, Howard's misread, volley and charge, envelopment, surrender) [D]. Only two clock times are sourced: about 07:45 for the Virginia company's withdrawal and about 08:00 for the end [D, Wikipedia]. Start and intermediate times are estimates. |
| losses | **2** | British 110 killed and 229 wounded agree across Babits (infobox), NPS and Young within a few men [B, D]. Prisoners disagree: 531 (Morgan), 600 (NPS, Young), 629 (infobox), 712 (Wikipedia text) [D]. American 25 killed, 124 wounded (Babits) against 12 killed (NPS preliminary) and 24 (Young) [D]. Babits unread, and the scenario's strength denominators are design choices (see section 4). |
| surrender | **1** (default) | The only check asks whether anyone from the 71st surrendered. The evidence supports an occurrence but gives no reliable number. |
| leaders | **2** | Cowpens has no leader checkpoint, so this configured weight contributes nothing to its current score. |

A single grade C check supplies one of the six evidence points required for full weight. The surrender aspect therefore receives 1/6 before normalization across the battle. The losses aspect keeps its weight of 2.

The defaults for disposition and contact are 3 each, physical plausibility 2 and setup 0. Section 8 describes the disposition keyframes that supersede the position proposals in section 3.

---

## 3. Original position proposals (superseded by section 8)

### Coordinate frame (derived from the JSON)

- Map 2400 x 2400 m. Americans face 180 (toward +y). Rifles at y 1140, militia at y 990, Howard at y 850, Washington behind the second ridge at y 470 (facing 180). American `retreat_bearing` 0, so the rear (and the river) is toward -y.
- British face 0 (toward -y). Their line is at y 1460, their right flank (17th LD, `drag_r`) at x 1600, their left (`drag_l`) at x 820. British `retreat_bearing` 180, so their rear is toward +y.
- The rise zone (`rise`) is centred at (1200, 820), size 800 x 300 m, so it spans x 800-1600, y 670-970.
- Script moves already in the JSON, not restated here: 71st to (880, 860) via (860, 1300); Howard withdraw to (1150, 740); militia attack on 71st via (700, 900); Washington to `drag_r`/`brline`; `drag_r` to pursue militia. Initial `retire_to` points for rifles (1200, 960) and militia (760, 760) are not script moves, but the checkpoints below avoid testing them directly.

### Checkpoints

```json
{"id": "cp_rifles_fall_back", "grade": "B", "kind": "position", "command": "rifles", "at": "07:10", "pos": [1200, 1040], "tol": 60, "desc": "Skirmish screen has fired and withdrawn from its forward line toward the militia. NPS unit 6: the screen withdraws 100 yd (91 m) behind the militia's front; JAR gives 91-137 m. From the forward line at y 1140, 91-137 m back is y 1003-1049, so the centre is y 1040 with tolerance 60. The screen should be neither still forward nor well behind the militia line. Time is an ordered estimate (after first contact, about 07:00-07:10, conduct doc §9 T0 estimate)."}
```

```json
{"id": "cp_militia_through_intervals", "grade": "B", "kind": "position", "command": "militia", "at": "07:18", "pos": [980, 900], "tol": 80, "desc": "Pickens's militia, after its volleys, are retiring back through the Continental line rather than routing. The point is midway between the militia line (y 990) and Howard's line (y 850), on the militia's own flank near the Virginia militia on the right (x 860-960). Sources: militia retire through the intervals of the line after two volleys (NPS, Wikipedia, Morgan's letter) and JAR says the orders were to fire one third at a time. Time is ordered; the scenario's militia retire is gated on frac 0.25 or 07:14, so 07:18 is a window, not a sourced clock."}
```

```json
{"id": "cp_washington_strikes_br_right", "grade": "B", "kind": "position", "command": "washington", "at": "07:32", "pos": [1480, 1420], "tol": 160, "desc": "Washington's dragoons have come round to the British right and rear, at the 17th LD's flank (x 1450-1600, just in front of y 1460). NPS and Wikipedia: Washington struck the British flank and rear after the militia's rally. British right is +x, since British face -y. Time is the scenario's 07:28 trigger plus travel; no source gives a minute for this charge. Tolerance is wide because the charge direction, not the exact spot, is sourced."}
```

```json
{"id": "cp_howard_on_rise", "grade": "B", "kind": "position", "command": "howard", "at": "07:55", "pos": [1200, 840], "tol": 110, "desc": "Howard's Continental line is back on the rise after the volley and bayonet charge, and has not been driven off it. The rise zone centre is (1200, 820). Sources: JAR and NPS have the line standing on the low hill and the bayonet charge carrying it forward; Wikipedia gives about 07:45 for the Virginia company's withdrawal, and Howard's line held (`howard_holds`). Time is 07:55 (after the 07:45 turning point, before the 08:00 end)."}
```

```json
{"id": "cp_brline_driven_back", "grade": "C", "kind": "position", "command": "brline", "at": "07:50", "pos": [1200, 1560], "tol": 170, "desc": "British front line has been driven back from its deployment line (y 1460) toward its rear (+y, British retreat_bearing 180), after the volley-and-charge and the envelopment. Sources: Wikipedia and NPS give a surrender about 08:00 and a line that broke; neither gives a distance. The point is about 100 m behind deployment, with wide tolerance. Grade C because the displacement is design-derived, not sourced."}
```

What is not checkpointed, and why:
- The 71st's flank position is a script target (880, 860), so checking it would restate the script.
- Morgan's own position during the fight: the sources only say he rode up to Howard, with no coordinates.
- Washington's pursuit off the map (16 mi, about 26 km): off-map, so no position in the 2400 m frame. It belongs in a flag test (conduct doc §13 item 9).

---

## 4. Deaths, prisoners and surrender

### Starting strength (count x men from `cowpens.json`)

Americans (`us`), using count x men as in the pydna file:
- rifles: 4 x 51 = 204
- militia (Pickens): 4 x 245 = 980
- howard group: Virginia militia left 1 x 100 = 100; Continentals 3 x 97 = 291; Virginia militia right 2 x 100 = 200; subtotal 591
- washington: 82 + 75 = 157
- **Total 1,932**

British (`br`):
- brline: 7th Foot 2 x 85 = 170; Legion infantry 3 x 67 = 201; light infantry 2 x 100 = 200; subtotal 571
- brguns: 2 x 14 = 28
- 71st: 3 x 111 = 333
- drag_r: 1 x 50 = 50
- drag_l: 1 x 50 = 50
- legion_cav: 3 x 50 = 150
- **Total 1,182**

Assumption: `count` is the number of elements and `men` is men per element. Under that reading the conduct doc's §12 totals (American 1,648, British 1,098) do not match the JSON; they appear to use another convention or to be stale. Those totals are not used here.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| British killed | Babits infobox [B], NPS [D] | 110 | 110 / 1,182 = **0.093** |
| British killed | Young (NPS unit 6) [D] | "more than 100" | 100 / 1,182 = 0.085 |
| British wounded | Babits infobox [B] | 229 | 229 / 1,182 = 0.194 (not checked, not a killed or captured count) |
| British captured | Morgan to Greene, 19 January 1781 [V] | 531 (502 NCOs/privates + 29 officers) | 531 / 1,182 = **0.449** |
| British captured | Babits infobox [B] | 629 | 629 / 1,182 = 0.532 |
| British captured | NPS / Young [D] | about 600 | 600 / 1,182 = **0.508** |
| British captured | Wikipedia text [D] | 712 | 712 / 1,182 = 0.602 |
| American killed | Babits / Wikipedia [B] | 25 | 25 / 1,932 = **0.013** |
| American killed | Young (NPS unit 6) [D] | 24 | 24 / 1,932 = 0.012 |
| American killed | NPS first pass [D] | 12 | 12 / 1,932 = 0.006 (preliminary; outside the band) |
| American wounded | Babits [B] | 124 | 124 / 1,932 = 0.064 (not checked) |

Caveat: the British total of 1,182 is the JSON's count x men. Morgan's "1,150" and Babits's 1,158 are the source figures. The 1,182 denominator is the one the checks use, so each fraction is 2-3% lower than against the source total.

### Deaths and total prisoners

| Check | Grade | Scope | Accepted fraction of starting strength |
|---|---|---|---|
| `cp_br_killed` | B | British dead | 0.08–0.11 |
| `cp_br_captured` | B | All British prisoners, including those taken during pursuit | 0.45–0.60 |
| `cp_us_killed` | B | American dead | 0.008–0.016 |

The overall checks `br_losses` (0.55–0.97) and `us_losses` (at most 0.15) combine killed, wounded and captured. A soldier who surrenders enters the prisoner total once. Adding surrenders to prisoners would count that soldier twice.

### Surrender of the 71st

```json
{"id": "cp_71st_surrender", "grade": "C", "kind": "losses", "command": "71st", "count": "surrendered", "absolute": true, "min": 1}
```

This check asks whether **at least one soldier of the 71st surrendered and was taken alive** by the end of the battle. The three simulated companies start with 111 men each. The minimum of one tests occurrence only. The sources give no basis for requiring a fraction of the 333 men or a precise time. Deaths, dispersal and captures during pursuit cannot satisfy the check.

Tarleton (1787, p. 217) says the British infantry “surrendered or dispersed.” Morgan’s letter of 19 January 1781 discusses treatment after surrender and mentions stragglers still being taken. Neither commander gives a surrender count for the 71st.

The unit identification rests on a later account. Graham (1859, pp. 300, 305) identifies McArthur’s battalion as the 1st Battalion of the 71st and describes the men grounding their arms in response to Howard’s summons. In his letter of 20 January 1795, American officer James Jackson recalls trying to seize the 71st’s colors and taking McArthur prisoner. The letter corroborates the officer’s capture. The grade C check relies on Graham for the surrender of men from the battalion.

---

## 5. Scenario grading values

```json
{"grading": {"objective": 3, "event": 2, "losses": 2, "leaders": 2}}
```

The scenario inherits the default surrender weight of 1.

---

## 6. Corrections and discrepancies found

1. **Strength totals.** The conduct doc's §12 totals (American 1,648, British 1,098) do not match count x men from the JSON (1,932 and 1,182). The checks here use the JSON. The author should decide which convention is intended.
2. **Tarleton's aim.** The brief says "destroy Morgan's force". Sources as summarised say pursuit to catch Morgan before the Broad River, with Cornwallis ordering him to oblige Morgan to repass it [W]. The sim script does not model the river, so the aim is effectively "catch and destroy" in the sim.
3. **Militia volleys.** Two per NPS and the search summary [D, W]. Babits may give five; unresolved (conduct doc §10.1). The `militia` `volleys_then_retire` value of 2 is kept.
4. **Skirmish screen spacing.** The conduct doc says 100 yd (NPS unit 6) and 150 yd (NPS first pass) conflict. The check at `cp_rifles_fall_back` uses 91-137 m, which covers both.
5. **Washington's charge and the 71st.** No source time. The checkpoints use the scenario's trigger times as windows, not as sourced times.
6. **British prisoners.** The four estimates are 531, 600, 629 and 712. The rounded `cp_br_captured` band accepts integer totals of 532–709 out of 1,182, slightly inside both extremes. The figures are army-wide estimates with different counting conventions. They cannot establish how many of the 71st surrendered.
7. **Wounded checks.** The schema's `losses` aggregates killed, wounded and captured. There is no wounded-only check here. Add one if the engine can split them (conduct doc §13 item 11).

---

## 7. Source list

- NPS, "Battle of Cowpens": https://www.nps.gov/articles/000/battle-of-cowpens.htm (fetched in conduct doc) [D]
- NPS, Unit 6 education page: https://www.nps.gov/cowp/learn/education/unit6thebattleofcowpens.htm (fetched in conduct doc) [D]
- Journal of the American Revolution, "Morgan's Victory at the Cowpens" (2025): https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/ (fetched in conduct doc) [D]
- Wikipedia, Battle of Cowpens: https://en.wikipedia.org/wiki/Battle_of_Cowpens (fetched in conduct doc) [D]
- [Daniel Morgan to Nathanael Greene, 19 January 1781](https://www.battlefields.org/learn/primary-sources/obtain-compleat-victory-daniel-morgans-letter-after-battle-cowpens). The American Battlefield Trust transcription reports 502 noncommissioned officers and privates, excluding wounded, and 29 officers. [V]
- [Banastre Tarleton, *A History of the Campaigns of 1780 and 1781* (1787), p. 217](https://archive.org/details/historyofcampaig00tarl/page/217/mode/1up). British infantry surrender and dispersal. [V]
- James Graham, *The Life of General Daniel Morgan* (1859), [p. 300](https://archive.org/details/lifeofgeneraldan00grah/page/300/mode/1up) and [p. 305](https://archive.org/details/lifeofgeneraldan00grah/page/305/mode/1up). Later account identifying the battalion and describing its surrender. [S]
- [James Jackson to Daniel Morgan, 20 January 1795, in Graham, appendix D, p. 472](https://archive.org/details/lifeofgeneraldan00grah/page/472/mode/1up). Retrospective eyewitness account of McArthur’s capture. [V]
- SC Encyclopedia, "Cowpens, Battle of" (snippet only): https://www.scencyclopedia.org/sce/entries/cowpens-battle-of/ [B]
- NPS "Battle of Cowpens" and NCpedia "Cowpens, Battle of" (search summaries for aims): https://www.nps.gov/articles/000/battle-of-cowpens.htm ; https://ncpedia.org/node/2279 [W]
- Mount Vernon, "Battle of Cowpens" (search summary for Tarleton's pursuit): https://www.mountvernon.org/library/digitalhistory/digital-encyclopedia/article/battle-of-cowpens [W]
- Babits, *A Devil of a Whipping* (1998): not read [B]

---

## 8. Disposition keyframes (realism review, 2026-12-01)

The five position checkpoints of section 3 are replaced by disposition keyframes (`dp_*` in `scenarios/cowpens.json`). `cp_militia_through_intervals` was wrong on the facts: it put the retiring militia behind the American *right*, but Morgan's plan and the event send them "around the American left to the rear" (Wikipedia after Babits [S]), where the 17th Light Dragoons on the British right pursued them (NPS brochure, "Getting Around Cowpens Battlefield" [V]).

Tags: [V] read in the source text this session; [S] secondary source read this session; [U] unverified.

### Map frame
Americans face south (180), British north (0). American left = east (+x), British right = east. Rifle screen y 1140, Pickens y 990, Howard y 850 on the forward crest (ridge y 840), second rise y 520. Green River road x ~1220.

### Sourced spacing
- Sharpshooters to Pickens: 90 yd (NPS brochure [V]); 150 yd (Walker, Armchair General [S]). Scenario 150 m.
- Pickens to Howard: "About 150 yards behind Pickens, stretching along the forward crest" (NPS brochure [V]). Scenario 140 m.
- British line "400 yds in Front of our advanced Corps" (Morgan to Greene [S]) = 366 m from the rifle line: y 1506. Scenario 1460 (inside the 70 m sd).
- Howard's command "about 600 men" (NPS brochure [V]). Two ranks of open files (awi_line 0.9 m a file) = ~270 m of files + Steuben's 20-pace intervals = **300 m, sd 80 m** (no source gives the frontage; one popular summary says a 200-yd front [U]).
- Washington "behind that crest" (NPS brochure [V]), behind a second rise (Walker [S]); distance unsourced, sd 150 m.

### Keyframes
| id | at | command | pos (sd) | facing (sd) | front (sd) | spread sd | source |
|---|---|---|---|---|---|---|---|
| dp_howard_deployed | 06:56 | howard | 1185,850 (60) | 180 (10) | 300 (80) | 10 | NPS brochure [V] |
| dp_militia_deployed | 06:56 | militia | 1200,990 (60) | 180 (10) | | 10 | NPS brochure [V] |
| dp_washington_reserve | 06:56 | washington | 1200,520 (150) | 180 (20) | | | NPS brochure [V], Walker [S] |
| dp_brline_formed | 06:56 | brline | 1215,1506 (70) | 0 (10) | 400 (150) | 10 | Morgan's letter [S] |
| dp_71st_reserve | 06:56 | 71st | 990,1660 (150) | 0 (15) | | | NPS brochure [V] |
| dp_militia_retired_left | 07:22 | militia | 1420,760 (150) | | | | Wikipedia/Babits [S], NPS [V] |
| dp_howard_holds_rise | 07:35 | howard | 1185,850 (60) | 180 (15) | 300 (90) | 15 | NPS brochure [V] |
| dp_brline_on_howard | 07:35 | brline | 1200,925 (60) | 0 (15) | | 20 | NPS [V]; 30-yd volley, JAR [S] |
| dp_71st_on_right | 07:45 | 71st | 960,900 (120) | 20 (30) | | | NPS [V], Wikipedia [S] |
| dp_howard_charges | 07:55 | howard | 1185,880 (80) | 180 (20) | | | NPS [V], Morgan [S] |
| dp_washington_br_right | 07:55 | washington | 1450,1000 (150) | | | | Wikipedia [S], NPS [V] |
| dp_militia_br_left | 07:55 | militia | 900,920 (150) | | | | NPS [V], Wikipedia [S] |

Timing: only 07:45 (Howard's misread order) and ~08:00 (end) are clock times in the sources (Wikipedia [S]); the fight had lasted "nearly an hour" by 07:45, so contact ~06:50-07:00. The 07:22 and 07:35 keyframes are placed by that sequence and carry wide position sds.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from the NPS brochure [V], Morgan's letter to Greene, Wikipedia after Babits and JAR [S]: the dragoons drove in the rifle screen; the militia gave their volleys and retired round the American left, pursued by the 17th Light Dragoons, who were driven off by Washington; the British line closed on Howard; the 71st came up on the right; Howard's line retired, turned and charged with the bayonet. The Legion horse refused to charge. Times: contact ~06:50-07:00 and Howard's misread order ~07:45 are the sources' only clock anchors, so sds are 8-10 min in a 75-minute battle.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_dragoons_rifles` | drag_r, drag_l | rifles | first_contact | first contact 06:52 (8) | any | B |
| `k_rifles_fire` | rifles | brline | first_contact | first contact 06:55 (8) | missile | B |
| `k_militia_volleys` | militia | brline | engaged | 07:00-07:12 (8) | missile | A |
| `k_dragoons_militia` | drag_r | militia | first_contact | first contact 07:15 (10) | melee | B |
| `k_washington_dragoons` | washington | drag_r | first_contact | first contact 07:20 (10) | melee | A |
| `k_line_howard` | brline | howard | engaged | 07:25-07:42 (10) | any | B |
| `k_71st_right` | 71st | howard | first_contact | first contact 07:42 (10) | any | B |
| `k_bayonet` | howard | brline, 71st | engaged | 07:50-08:00 (8) | melee | B |
| `k_legion_refused` | legion_cav | morgan | not_engaged | start-end (10) | melee | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_dragoons_rifles`: Tarleton's dragoons drive in the sharpshooters as the vanguard emerges (Wikipedia [S]; NPS brochure [V]). Missile or melee.
- `k_rifles_fire`: The sharpshooters fire on the British line as it forms and advances, then fall back on Pickens (NPS brochure [V]). Missile.
- `k_militia_volleys`: Pickens' militia give their two volleys at killing range before retiring (NPS brochure [V]; Wikipedia [S]). Missile.
- `k_dragoons_militia`: The 17th Light Dragoons on the British right pursue the retiring militia round the American left (NPS brochure [V]). Time: disposition dp_militia_retired_left (07:22).
- `k_washington_dragoons`: The dragoons are 'driven back in a fierce charge by Washington's cavalry' (Wikipedia [S]; NPS brochure [V]).
- `k_line_howard`: The British line closes with Howard's Continentals on the forward crest and the lines exchange fire (NPS brochure [V]; JAR [S]). Missile or melee. Window: design, before the misread order at ~07:45.
- `k_71st_right`: The 71st Highlanders come up on Howard's right, which prompts his order to refuse the flank at ~07:45 (Wikipedia [S]; NPS [V]). Missile or melee.
- `k_bayonet`: Howard's line turns, fires at ~30 yd and charges with the bayonet (Wikipedia [S]; JAR 2025 [S]; Morgan to Greene 'at the point of the bayonet' [S]). Hand to hand.
- `k_legion_refused`: The British Legion cavalry in reserve refused Tarleton's order to charge (JAR; Tarleton's own account [D], see grading section 1).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `dp_howard_deployed`: deployment (on its starting ground (3 m), before contact, max z 0.03)
- `dp_militia_deployed`: deployment (on its starting ground (0 m), before contact, max z 0.00)
- `dp_washington_reserve`: deployment (on its starting ground (51 m), before contact, max z 0.24)
- `dp_71st_reserve`: deployment (on its starting ground (0 m), before contact, max z 0.00)
