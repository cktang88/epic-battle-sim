# Grading brief: Agincourt, 25 October 1415

Scope: grading inputs for `scenarios/agincourt.json`. Built from `docs/research/conduct/agincourt.md` plus five web searches. Source confidence matters here. I did **not** read Gesta Henrici Quinti, Le Fèvre, Monstrelet, Wavrin, Curry or Barker directly in this pass. Where a claim is attributed to one of them, the attribution is to the conduct note, a Wikipedia passage, or a search summary, and the citation says which.

Confidence tags: [H] high, [M] medium, [L] low or contested, [X] inference or sim assumption.

---

## 0. Sim frame and derivations

- **Frame.** Map y increases southward. The English face north at y = 1560 and receive orders at 10:32 to advance to y = 1200. The French face south with the van at y = 900, the main battle at y = 700 and the mounted rear at y = 480 and 420.
- **Frontage:** woods at x=655 (west) and x=1345 (east), so the open width is 690 m. Source: Sumption p.454 via Wikipedia, "750 yd, about 690 m" [M]. The JSON woods and the 690 m figure match. The brief's 900–1,200 m is not supported by this source and is not used.
- **Centre x:** (655+1345)/2 = 1000. Field zone centre is (1000,1150) in the JSON.
- **Stakes.** The two English archer wings and both wedges carry stakes (`stakes: true`). The *Gesta* places them before the archers, according to the earlier source summary. The y = 1176 line in §3 belongs to the earlier estimate.
- **Bowshot distance:** archers shot at about 300 yd (about 275 m) (Mortimer pp.436–439 via conduct §4.3) [M]. Archer line at y=1200 against the French vanguard deployment at y=900 gives 300 m, which is the right order of magnitude [X].
- **Strength base:** the JSON `count` is the number of elements and `men` is men per element. Starting strength is `count × men`: English 5,998 (about 6,000, matching Gesta, Barker and Sumption) and French 13,200 (vanguard 2,400+2,400 = 4,800; main 1,600+1,600 = 3,200; mounted rear 700 + 700 + 200; flank mounted 600+600; crossbows 1,200+1,200; sum 13,200). All loss fractions below use 13,200 for the French and 5,998 for the English.

---

## 1. Aims of each side

### 1.1 Henry V (English)

| Claim | Source and confidence |
|---|---|
| After the siege of Harfleur, Henry did not sail home. He marched his army toward Calais, the English-held port, and chose that over a return by sea that he judged would look like retreat. | Search summary of the National Archives "why the battle happened" and Wikipedia material [M]. The Gesta text itself was not read. |
| The French tried to cut the road to Calais. Henry was forced south to find a ford, crossed the Somme on 19 October, then turned north, and was caught near Azincourt about 45 miles south of Calais. | Search summary, Wikipedia/NA framing [M]. |
| Henry's stated fear before the battle was that the French would "compasse him a boute", so he placed stakes, "bound wt iron sharp at both endes ... of v or vi foote", in front of the archers. | Gesta Henrici Quinti, Latin, quoted in a National Archives blog summary (conduct §4.2) [M]. |
| The English separated living and dead to hold prisoners for ransom, before the killing order. | Gesta Latin, via summary (conduct §9) [M for sense, L for wording]. |

So Henry's aim was to **get through to Calais**, which needed the French blocking army to be beaten or avoided, and to hold a defensive position against a cavalry attack while doing so. The "to get through to Calais" claim is well attested from secondary sources and only partly from the Gesta text. The Gesta's explicit Calais wording was not confirmed in this pass (flagged by the search: "does not show what the Gesta says about Henry's aims in marching to Calais").

### 1.2 Constable d'Albret and the French

| Claim | Source and confidence |
|---|---|
| The French blocked the English route south and cut them off from Calais, which was the main French aim before the battle. | Search summary of the campaign history [M]. |
| The French waited for reinforcements before fighting; they stood in the open overnight, drinking and boasting (the boasting is a later embellishment). | Barker p.290 via Wikipedia; drinking and boasting is weakly sourced (conduct §4.1) [M / L]. |
| The French aim was to **destroy the English army**, and their Burgundian chroniclers (Le Fèvre, Monstrelet) present the battle as a French defeat by treachery and mud. | Conduct §1 and §9; Le Fèvre and Monstrelet not read directly [L]. |
| Ransom mattered to the French nobility. Ambühl examined about 100 ransom contracts for captives taken at Agincourt, so the knightly prisoners were valuable. | Search summary of the Southampton prisoner work (Curry, Ambühl, Lobanov) [M]. |

So the French aim was to **destroy or capture the English army** (for ransom as well as for victory), and to get the French vanguard and the mounted wings to decide the battle. The French ransom motive is well attested in the contract evidence, though the chronicles do not state it as the battle aim.

---

## 2. Recommended aspect weights

Scale 0 to 3. Weights reflect how much the sim should be judged on each aspect given aim and source confidence.

| Aspect | Weight | Justification |
|---|---|---|
| **objective** | **3** | Who held the field and whether the French army broke is the single most attested fact. Every source agrees the English held the field and the French army collapsed. Source confidence is high. Maps directly to Henry's and d'Albret's aims. |
| **position** | **2** | The 690 m frontage, the stakes, the bowshot line and the centre x are all attested. But no source gives coordinates for mid-battle positions, so the position checks are partly derived (§3). Medium confidence. |
| **event** | **2** | The mounted wing failure, the vanguard contact and the prisoner killing are each attested in direction by Gesta, Barker and the Chronique (conduct §4.4, §4.9). Timings and the scale of the killing are disputed (Keegan vs Barker, §4.9 below). Weight 2 rather than 3 because the sim should not be marked strictly on timing. |
| **losses** | **2** | The direction is well attested: French losses far exceed English. The totals are contested: French dead about 6,000 (Curry, Sumption) against about 500 identified individuals (Curry's database, via BBC History Magazine search summary); English 112 identified (Barker p.324 via Wikipedia) against 600 (Monstrelet) and 1,600 (Wavrin). Weight 2 reflects that the bands are wide. |
| **leaders** | **1** | Henry surviving is well attested (Gesta, Wikipedia, conduct §6.3) [M]. York's death and d'Albret's death are widely reported but were not verified in this pass [L]. One weight-1 aspect is enough for a small number of discrete facts. |

Note: the sim's `en_losses` band (max 0.12, about 720 English dead) is consistent with the Barker/Monstrelet range. The `fr_losses` band in the JSON is wider than the sources support on the low side. See §4.

---

## 3. Position checkpoints

These five proposals preceded the disposition checks in §7. The woods bound x at 655 and 1345. The French stand north of the advancing English, toward decreasing y.

Derivations:
- x-centre of the field is 1000 (woods symmetry, JSON).
- English archers on the flanks: x from the JSON left-wing line (665–790) and right-wing line (1204–1329). Their centres are 727 and 1266.
- Stakes at y=1176, so anything that "reaches the stakes" has its front edge near y≈1176 and its centroid about a half-depth behind.
- Vanguard depth: 16 ranks at about 1.2 m per rank gives about 20 m. Centroid sits about 10–20 m behind the front, so y≈1160 (X).

```json
{"id": "pos_eng_centre_bowshot", "grade": "B", "kind": "position", "command": "eng_ma_c", "at": "10:38", "pos": [1000, 1200], "tol": 60, "desc": "King's battle (Henry) at the centre of the field after the bowshot advance. Sources: Henry fought in the centre (Gesta; Wikipedia via conduct §2.1, §6.3); field centre x=1000 from the woods at 655 and 1345 (Sumption p.454 via WP, 690 m frontage). Timing from the walking advance at 10:32 over about 360 m at walk pace (X)."}
{"id": "pos_eng_archers_w_flank", "grade": "B", "kind": "position", "command": "eng_arch_w", "at": "10:38", "pos": [728, 1200], "tol": 40, "desc": "Left-wing archers forward on the flank, between stakes and the west woods. Sources: archers on the flanks, forward, woods both sides (Mortimer pp.436-439; Wikipedia via conduct §2.1, §3.1). x=728 is the centre of the JSON left-wing line (665-790), which is itself derived from the 690 m frontage."}
{"id": "pos_eng_archers_e_flank", "grade": "B", "kind": "position", "command": "eng_arch_e", "at": "10:38", "pos": [1266, 1200], "tol": 40, "desc": "Right-wing archers forward on the east flank, mirror of the west wing. Same sources as pos_eng_archers_w_flank. x=1266 is the centre of the JSON right-wing line (1204-1329)."}
{"id": "pos_van_a_contact", "grade": "C", "kind": "position", "command": "van_a", "at": "11:10", "pos": [915, 1160], "tol": 60, "desc": "Constable's vanguard battle reaches the English stakes. Sources: the French vanguard walked a few hundred metres through thick mud and engaged the English line (Barker p.301 via Wikipedia; Curry p.159 'finally engaged the English line'; conduct §4.5-4.6). Front edge at stakes y=1176, centroid about 16 m behind (X). The 11:10 time is T+40 min from conduct §4.5 and is an assumption, which is why the grade is C."}
{"id": "pos_van_b_contact", "grade": "C", "kind": "position", "command": "van_b", "at": "11:10", "pos": [1085, 1160], "tol": 60, "desc": "Bourbon/Orleans vanguard battle reaches the English stakes on the east half of the vanguard. Same sources as pos_van_a_contact. x=1085 is the centroid of the JSON deployment line (1000-1170)."}
```

Caveats on the checkpoints:
- Only the English bowshot positions have a source that is close to the sim's own script (archers at about 300 yd). The check there tests the script's execution more than history.
- The French contact positions are derived from the stakes line and the vanguard depth, not from a sourced coordinate. The grade is C.
- The original proposals omitted the mounted wings because Keegan pp. 92–96 and Barker p. 297 report the failed attack without giving a distance. The current setup checks place the mounted wings on either side of the van.
- The original check used Henry alone. The [later source review](../audit/agincourt_position_sources.md) follows the *Gesta* in placing York on the right and Camoys on the left. The intervals remain uncertain.

---

## 4. Prisoner and killed checks

French starting strength from the JSON: `count × men` over the French OOB = **13,200**. All fractions use this base.

### 4.1 Captured

- Barker 2015 pp.337–368 (via Wikipedia and conduct §4.9): **700–2,200 captured**.
  - 700 / 13,200 = 0.053; 2,200 / 13,200 = 0.167.
- Monstrelet, Le Fèvre, Wavrin (via search summary, not read directly): **1,500–1,600 claimed**. This is a chronicle figure, which the search summary notes historians treat as unreliable. 1,500 / 13,200 = 0.114; 1,600 / 13,200 = 0.121. Inside the band, so not a conflict.
- Identified captured individuals in Curry's database (via BBC History Magazine search summary): **at least 320**. 320 / 13,200 = 0.024. Below the band. This is a floor from named individuals, not a total, so it is not used as a lower bound.

Proposed check (grade B):

```json
{"id": "fr_captured_total", "grade": "B", "kind": "losses", "side": "fr", "count": "captured", "min": 0.05, "max": 0.17, "desc": "French prisoners taken at the battle, total before the killing order: 700-2,200 (Barker 2015 pp.337-368, via Wikipedia). Arithmetic: 700/13,200 = 0.053, 2,200/13,200 = 0.167. Chronicle claims of 1,500-1,600 (Monstrelet, Le Fevre, Wavrin; via search summary) fall inside the band. Identified-name floor of about 320 (Curry database, via BBC History) is below it and is not a total."}
```

This check counts prisoners **taken** before the killing order. The historical death estimate below includes prisoners killed later. Adding the two historical estimates could count the same people twice. The simulator records accepted surrender as capture and does not model that later event. This limits the comparison with `fr_killed_total`.

### 4.2 Killed

- French dead: about 6,000 (Curry 2000 pp.38, 121, 127; Sumption 2015 pp.459, 461, via conduct §10) [M]. 6,000 / 13,200 = 0.45.
- Band from sources: Curry 4,000 to 6,500 (conduct §10) gives 4,000 / 13,200 = 0.30 and 6,500 / 13,200 = 0.49.
- Walsingham's 3,069 knights and squires killed, and Berry's 10,000 men-at-arms, are partisan or inflated (conduct §1). Not used as bounds.
- Identified dead: about 500 (Curry's database, via search summary). 500 / 13,200 = 0.038. This is a floor from named individuals and is not used as a bound.

Proposed check (grade B):

```json
{"id": "fr_killed_total", "grade": "B", "kind": "losses", "side": "fr", "count": "killed", "min": 0.30, "max": 0.50, "desc": "French dead at the battle, all causes including prisoners killed: about 6,000 (Curry 2000 pp.38, 121, 127; Sumption 2015 pp.459, 461; via conduct §10). Band 4,000-6,500 (Curry, via conduct §10). Arithmetic: 4,000/13,200 = 0.303, 6,500/13,200 = 0.492. Identified names (about 500, Curry database) are a floor and not used. Walsingham 3,069 and Berry 10,000 men-at-arms are partisan and not used."}
```

Tightened from the JSON `fr_losses` band (min 0.25, max 0.6). The 0.25 floor is not supported by the sources and the 0.6 ceiling is above every sourced figure. Recommend changing `fr_losses` to these values or keeping the looser band as a sweep.

### 4.3 Killed prisoners (no band)

Sources do not agree on the number of prisoners killed, so no `count: killed` check is proposed for prisoners specifically:
- Barker and the chroniclers: a mass killing of "possibly thousands" (Wikipedia, via conduct §4.9) [L].
- Keegan pp.107–112: about 200 archers were involved, and few were killed before the order was rescinded (via conduct §4.9 and §9) [M].
- Gesta, Latin, via summary: the killing was ordered "without regard to persons" after a fresh attack from the rear (conduct §9) [M for sense].
- Chronique de Normandie: the fear was of the Sicilian troops, and the proclamation was "each man should put to death his prisoner, except the nobles" (conduct §9) [M].

The sim should grade the killing order as an event (see the JSON `ratio` and `henry_lives` checks, and the event weight in §2), not as a numeric prisoner-death band. If a number is needed, use the French dead band above, which includes prisoners.

### 4.4 English losses (for reference, not a requested check)

- Barker p.324: 112 identified dead (1.9% of 5,998).
- Monstrelet: 600 (10.0%). Wavrin: 1,600 (26.7%).
- The JSON `en_losses` max 0.12 (about 720) covers Barker and Monstrelet. Wavrin's 1,600 is excluded as an outlier. This is a sensible band.

### 4.5 Loss ratio

The JSON `ratio` check (min 6.0, French:English) is safe. Under the proposed bands the ratio is 4,000 / 720 = 5.6 at the lowest, so the check can fail at the low corner of the band. Use min 5.0 if the bands above are adopted, or keep 6.0 and treat any ratio below it as a warning. Sourced ratios (6,000 / 112 = 54; 6,000 / 600 = 10) are all above 6.0.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 2, "leaders": 1, "note": "Field outcome and French collapse are the best-attested facts; positions are partly derived and the killing and loss totals are contested, so event and losses are held at 2."}}
```

---

## 6. Source list and what each was used for

- Conduct note, `docs/research/conduct/agincourt.md`: stakes, frontage, mud, prisoner order, casualties (§1–§10, and the "Ground, fatigue and the French advance" section). Primary input.
- Scenario JSON, `scenarios/agincourt.json`: OOB (strengths, lines), script timings, existing checkpoints.
- Search summary, National Archives and Wikipedia material on the Calais march and route blocking (§1.1, §1.2).
- Search summary of the Southampton/Curry prisoner work and BBC History Magazine: identified dead (about 500), identified prisoners (about 320), ransom contracts (about 100) (§1.2, §4).
- Search summary of Monstrelet, Le Fèvre and Wavrin prisoner claims (1,500–1,600) (§4.1).
- Not read directly in this pass: Gesta Henrici Quinti (Latin or Taylor & Roskell translation, 1975), Le Fèvre, Monstrelet, Wavrin, Curry 2000/2005/2006, Barker 2005/2015, Keegan 1976, Sumption 2015, Mortimer 2009. All citations to them above are through the conduct note or a search summary, and must be checked against the books before the grades are final.

Open items to verify:
1. Gesta text on Henry's Calais intention (Taylor & Roskell 1975 translation).
2. Barker pp.337–368 for the 700–2,200 captured band and the exact killing order wording.
3. Curry 2000 pp.38, 121, 127 for the 6,000 French dead.
4. Whether d'Albret's death is attested in a primary chronicle (leaders weight depends on it).
5. Vanguard contact time (11:10 assumed from conduct §4.5).

---

## 7. Disposition keyframes (realism review, rvM)

These replace the five position checkpoints of section 3 (`pos_eng_*`, `pos_van_*`). Tags: [V] read in the source; [S] secondary; [U] unverified. Monstrelet was read in Johnes's translation (deremilitari.org) [V]; the Gesta, Le Fevre and Waurin were not read in this pass and are cited through Curry, Barker and Wikipedia [S].

### 7.1 Map frame

Woods at x = 655 and 1345: an open gap of 690 m (750 yd, Wikipedia [S]). Burne's 940 yd (~860 m) is the other common figure [S], and the user's brief also quotes 900-1,000 yd, so frontage keyframes use 680 m with sd 110 m to cover 690-860 m. Field centre x = 1000. French face 180 (south), English 0 (north). French vanguard deployed at y = 900 (front edge 906); bowshot about 300 yd = 275 m (Mortimer pp.436-439 via Wikipedia [S]), so after the advance the English front edge is at about y 1180 and their centroid about 1190.

### 7.2 Timeline and keyframes

For the [nine relative checks](../audit/relative_medieval.md#agincourt), the table preserves the original map points as plotting references. The main battle stands a bowshot behind the van and the rear behind the main battle. The mounted wings flank the van. The outer English archers flank the men-at-arms and Henry lies between Camoys and York. At the press the van is measured against the king's battle and the main battle against the English front. The original position uncertainties apply beyond those bounds.

| Time | What the sources say | Checkpoints, map markers and uncertainty |
|---|---|---|
| 10:30 | Both armies drawn up; the French stood in battle order "until between nine and ten o'clock" (Monstrelet [V]). English in one line between the woods, men-at-arms four deep in three battles, archers on the flanks with stakes (Gesta, Sumption via Wikipedia [S]; Monstrelet: archers in front [V]). French van of ~4,800 men-at-arms ~16 deep (Rogers p.63 [S]); main battle a bowshot behind (Rogers [S]); rearguard behind (Monstrelet [V]); mounted wings on the flanks, slightly forward "like horns" (Curry, Rogers, Barker [S]). | `disp_en_1030` (1000,1560) sd 60, facing 0 sd 10, front 680 sd 110, spread sd 10. `disp_vanguard_1030` (1000,900) sd 100, facing 180 sd 10, spread sd 10. `disp_main_1030` (1000,690) sd 100. `disp_rear_1030` (1000,470) sd 120. `disp_cav_w_1030`/`disp_cav_e_1030` (720/1280, 880) sd 80. |
| 10:50 | The English "marched toward them in handsome array" (Monstrelet [V]) to about 300 yd and replanted the stakes; the mounted wings charged and failed (Monstrelet [V]). | `disp_en_1050` (1000,1190) sd 50, front 680 sd 110, facing 0 sd 10, spread sd 15. `disp_eng_arch_w_1050`/`disp_eng_arch_e_1050` on their flank sectors (728/1266, 1195) sd 60. |
| 11:15 | The van at the English line, crowded so that only its front rank could fight (Monstrelet [V]), drawn toward the English men-at-arms in the centre (Keegan, Curry [S]). Contact window 10:50-11:50 (`van_contact`). | `disp_en_1115` (1000,1200) sd 40, front 680 sd 110, facing 0, spread sd 20. `disp_eng_ma_c_1115` (1000,1203) sd 50, facing 0 sd 15, spread sd 20. `disp_vanguard_1115` (1000,1180) sd 55, facing 180 sd 15, front 420 sd 150. |
| 11:45 | The main battle comes up behind the van and into the press (Rogers pp.95-98 [S]; Gesta via Curry p.37 [S]). The rearguard still at its station, watching (Monstrelet [V]). | `disp_main_1145` (1000,1140) sd 80, facing 180 sd 20. `disp_rear_1145` (1000,470) sd 150. |
| 12:30 | The English hold the field and take prisoners; the French rear flees, and ~600 under Marle and Fauquembergues charge and are killed or taken (Monstrelet [V]). | `disp_en_1230` (1000,1180) sd 100, facing 0 sd 30. |

### 7.3 The mounted rear

The [deployment review](../audit/agincourt_position_sources.md#french-rear) cites the *Gesta*, p. 49, and Monstrelet, Johnes, vol. IV, pp. 180–182. Both put the rear on horseback. Monstrelet estimates about 600 men for the final attack. Their continued mounted status is inferred.

The [scenario](../../../scenarios/agincourt.json) mounts all 1,600 men of the French rear. The retained command ID `rear_foot` identifies Marle's two 350-man bodies. The other 700 in `rear_rest` and 200 in `rear_cav` receive orders to leave. All three orders depend on the main battle reaching the 50% rout threshold, a reconstruction of the sequence. The starting rear centre is (1000, 472.5). Its setup check compares it with the main battle. The 11:45 check retains (1000, 470) with 150 m uncertainty to test waiting near the original position.

### 7.4 Earlier measurements (8 seeds, local)

The following comparison concerned order timing when 1,400 rear troops still fought on foot. It predates the change to mounted troops and relative scoring.

Disposition closeness 90% before the rearguard fix, 96% after (`disp_rear_1145` 0.06 to 1.00). The [earlier review](../review/agincourt_review.md) attributed frequent failures at `disp_eng_ma_c_1115` to the two bodies facing their own opponents at −47° and +35° in melee.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Monstrelet [V] (Johnes) with the Gesta, Le Fevre and Waurin through Curry, Barker and Rogers [S]. The arrows met the mounted wings first; no horseman reached the archers in order; the van crossed the mud under arrows to the English men-at-arms; the archers joined the melee; the main battle came into the press; most of the rearguard fled unengaged and only Marle's and Fauquembergues' 600 charged at the end. Clock times are those of the disposition section.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_arrows_cav` | eng_arch_w, eng_arch_e, eng_wedge_w, eng_wedge_e | cav_w, cav_e | first_contact | first contact 10:45 (10) | missile | B |
| `k_cav_no_archers` | cav_w, cav_e | eng_arch_w, eng_arch_e, eng_wedge_w, eng_wedge_e | not_engaged | start-end (10) | melee | A |
| `k_arrows_van` | eng_arch_w, eng_arch_e, eng_wedge_w, eng_wedge_e | vanguard | engaged | 10:55-11:10 (10) | missile | B |
| `k_van_ma_first` | vanguard | eng_ma_l, eng_ma_c, eng_ma_r | first_contact | first contact 11:10 (15) | melee | A |
| `k_van_ma_press` | vanguard | eng_ma_l, eng_ma_c, eng_ma_r | engaged | 11:15-11:45 (15) | melee | A |
| `k_archers_melee` | eng_arch_w, eng_arch_e, eng_wedge_w, eng_wedge_e | vanguard, main | contact_in_window | 11:10–13:00 (20) | melee | B |
| `k_main_press` | main | english | engaged | 11:50-12:15 (20) | melee | B |
| `k_rear_fled` | rear_rest, rear_cav | english | not_engaged | start-end (15) | melee | A |
| `k_rear_charge` | rear_foot | english | first_contact | first contact 12:30 (30) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_arrows_cav`: The mounted wings charge and the arrows wound their horses (Monstrelet [V]: only 'seven score' actually charged, the horses galloped back on the van). Missile contact. Time: disposition section 10:40-10:50.
- `k_cav_no_archers`: No mounted body reaches the archers' line in order: the stakes and arrows turn them (Monstrelet [V]; Gesta [S]). No hand-to-hand contact.
- `k_arrows_van`: The van walks a few hundred yards through the newly sown mud under the arrows (Monstrelet [V]; Barker [S]). Missile contact through the approach.
- `k_van_ma_first`: The van reaches the English men-at-arms, drawn toward them in the centre (Monstrelet [V]; Keegan, Curry [S]). Time: disposition 11:15 and the existing window 10:50-11:50.
- `k_van_ma_press`: The press at the line, so packed that 'excepting the front line, the enemy could not raise their hands' (Monstrelet [V]).
- `k_archers_melee`: [Monstrelet, Johnes CXLVI](../audit/command2_report.md#5-citations-marked-from-memory-triggers_reportmd) and the [Gesta summary](../conduct/agincourt.md#8-what-the-archers-did) support participation in hand fighting. Neither dates the first encounter. The van can reach a wedge before a wing moves. The older `archers_melee` observes first contact of the western wing alone. The engagement check covers either wing or wedge against the van or main battle, with one melee tick during 11:10–13:00 sufficient. Keep the original 20-minute uncertainty for near misses. The former 11:35 target was an estimate. This check cannot establish who initiated contact or how many arrows remained.
- `k_main_press`: The main battle comes up into the press, 'the living fell on top of the dead' (Gesta via Curry [S]; Rogers pp.95-98 [S]). Time: disposition 11:45.
- `k_rear_fled`: The rear division 'witnessing the defeat of the two others, began to fly' without fighting (Monstrelet [V]).
- `k_rear_charge`: About 600 men-at-arms kept back by Marle and Fauquembergues charge at the end and are 'all killed or made prisoners' (Monstrelet [V]). Time: after the main battle broke, design (disposition 12:30).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `disp_en_1030`: deployment (at the start)
- `disp_vanguard_1030`: deployment (at the start)
- `disp_main_1030`: deployment (at the start)
- `disp_rear_1030`: deployment (at the start)
- `disp_cav_w_1030`: deployment (at the start)
- `disp_cav_e_1030`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `ratio`.
