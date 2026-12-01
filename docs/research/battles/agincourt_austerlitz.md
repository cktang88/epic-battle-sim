# Battle research: Agincourt (1415) and Austerlitz (1805)

Scope: inputs for validating a battle simulator. Each section flags where figures are sourced, conflicting, or inferred. Items marked **[unverified]** came from memory or the task brief and were not confirmed in a fetched source.

---

## Part A: Battle of Agincourt (25 October 1415)

### A1. Sources and reliability

| Source | Type / date | Reliability notes |
|---|---|---|
| *Gesta Henrici Quinti* | English, written c.1417–1422, probably by a royal chaplain with the baggage | Eyewitness-adjacent, pro-Henry. Gives the English figures usually quoted (about 900 men-at-arms and 5,000 archers). Curry argues from English financial records that the English army was larger. Overstates French numbers (Curry, Mortimer). |
| Jean Le Fèvre de Saint-Remy | French herald, c.1420s | Pro-French but close to the events. Source of the ~900–1,000 English men-at-arms figure, cited by Barker and Sumption. |
| Enguerrand de Monstrelet | Burgundian chronicler, 1440s | Secondhand. Gives 600 English dead (per Curry). Burgundian sympathies. |
| Jean de Wavrin | Burgundian, 1470s | Late. Claims 1,600 English dead and an outnumbering of six to one; the six-to-one figure is widely treated as unreliable. |
| Berry herald / Monk of St Denis / Walsingham | Mixed | Walsingham gives 3,069 knights and squires killed on the French side. Berry gives the 10,000 men-at-arms figure cited by Rogers and Mortimer. |
| Curry (2000, 2006), Barker (2015), Sumption (2015), Rogers (2008), Mortimer (2009), Keegan *The Face of Battle* (1976) | Modern | Keegan's *Face of Battle* is the main source for crowding, mud, prisoner-killing and archer effects (pp.90–91 on stakes, pp.112 on prisoners). Mortimer gives 8,000–9,000 English as "the most extreme imbalance which is credible." |

Primary-source conflicts:
- **English strength:** Gesta / Barker / Sumption ~6,000 (5,000 archers, 900–1,000 men-at-arms). Curry ~9,000. Mortimer 8,000–9,000. Infobox range 6,000–8,100. Most modern estimates put the English at 6,000–9,000.
- **French strength:** Curry 12,000; Schnerb 12,000–15,000; Sumption 14,000; Mortimer 14,000–15,000; Rogers 14,000–15,000 rising to ~24,000–25,000 if armed servants (gros valets) are counted. Berry gives 10,000 men-at-arms, and Rogers, Mortimer and Sumption accept that figure.
- **English dead:** 112 identified (Barker, from record evidence), up to 600 (infobox, Monstrelet), 1,600 (Wavrin).
- **French dead:** ~6,000 (Curry, Sumption); Walsingham's ~3,069 knights and squires; Curry 2000 ~1,500 knights. Infobox and secondary sources disagree on the split.
- **Shakespeare** (10,000 French dead vs under 30 English) is dramatic, not historical. Do not use.

Sources to cite: https://en.wikipedia.org/wiki/Battle_of_Agincourt ; https://www.nationalarchives.gov.uk/agincourt/campaign-and-battle/ ; https://explorethearchive.com/battle-of-agincourt-myths-and-truths ; https://medievalsoldier.org/about/agincourt/the-french-army-in-1415/ ; https://deremilitari.org/RESOURCES/SOURCES/agincourt.htm

### A2. Order of battle

**English (Henry V), roughly 6,000–9,000:**
- About 5/6 archers (longbow), 1/6 dismounted men-at-arms (Mortimer, p.566). Men-at-arms ~900–1,500 depending on source (Gesta 900; Sumption deployment ~1,500).
- Deployed in three divisions (vanguard, main "battle", rearguard). **[unverified: divisional commanders York, Henry, Exeter from memory; not in fetched text]**.
- Archers on the wings and in V- or wedge-shaped formations pushed forward on the flanks, with men-at-arms in the centre. Angled wooden stakes ("palings") set in front, pulled up from the previous position and reinstalled (Keegan, pp.90–91).
- Equipment: longbows (draw ~ 100–120 lb), hand weapons, mallets and hatchets for the melee. Men-at-arms in plate or mail with bascinets.
- Frontage: the English line was about 750 yd (~690 m), narrowed by woodland on both flanks (Sumption; Rogers).

**French (Constable d'Albret, Duke of Bourbon, etc.), roughly 12,000–15,000 (up to ~25,000 with servants):**
- Three "battles": vanguard ~4,800 men-at-arms; main battle ~3,000; wings ~600 each (1,200 total). Flank cavalry 800–1,200 (the charge force under Clignet de Bréban and Louis de Bosredon). Rear cavalry ~200 (Rogers / Mortimer, as cited in the fetched Wikipedia summary).
- Missile troops 4,000–5,000 (crossbowmen and some archers; Curry, Rogers, Mortimer).
- Men-at-arms deployed on foot, dismounted, in dense blocks, sharing narrow ground. Mud and crowding limited their movement.
- Armour: plate/mail, bascinets, heavy shields for some. Horses were unarmoured except on the head (Keegan), which made their backs and flanks vulnerable to arrows.
- The lines were roughly one bowshot apart (Rogers, p.63), unquantified.

Note on the brief: "English 3 battles men-at-arms with archers on wings/in wedges, stakes" is consistent with the sources above, but the exact three-division breakdown is not in the fetched text and should be checked against Curry or Barker before being used as a validation input.

### A3. Terrain

- Field: recently ploughed, rain-soaked, muddy clay. Bounded by woodland on both flanks (the Tramecourt and Agincourt woods). The narrowest point was about 690–750 m (~750 yd) per Sumption; the task brief's 900–1,200 m is wider than this and should be treated as an upper bound unless a primary survey says otherwise. **[conflict with brief]**
- Armies 1,000 m apart at the start (brief; not verified in fetched text). English advanced ~250–300 m during the standoff (brief); this matches the archers' effective range of ~270 m (300 yd). Longbow hit-to-limb ~200 m (Rogers).
- Armies camped in the open on the night of 24 October, within sight of each other.
- No elevations were given in fetched sources. **[unverified]**

### A4. Timeline (25 October 1415)

Clock times are not recorded in the sources. Times below are relative to sunrise (sources: Wikipedia, Curry, Barker, Sumption):

- **Dawn (~6:00–7:00 local time):** French still awaiting reinforcements. Henry halts a retreat and moves the army, relocating the stakes.
- **~Sunrise + 3 h (~9:00–10:00):** No fighting for roughly three hours; the English hold their line; standoff.
- **Approx. 11:00 (brief):** English advance to ~250–300 m; archers begin shooting at ~270–300 m.
- **Initial volley:** English archers shoot; French cavalry charge launched (after the volley, per Gilles le Bouvier and Barker).
- **Cavalry charge (800–1,200 men-at-arms):** Fails. Cannot outflank through woodland; cannot pass the stakes. Arrows strike horses; wounded horses scatter and trample French infantry (Barker, p.297).
- **French infantry advance (~11:30–12:00):** Vanguard and main battle move forward through the ploughed mud, compressed by the narrowing ground.
- **Compression and melee (~12:00–15:00):** Melee lasts roughly three hours. Men-at-arms are so packed they cannot lift their arms (Keegan). Archers leave their missile posts and join with mallets, hatchets and daggers.
- **Victory (~15:00):** Rear French formations appear to regroup; Henry orders prisoners killed (Gesta, Le Fèvre, Wavrin; Keegan, p.112 says ~200 archers involved). Contemporary chroniclers did not criticise Henry (Barker, pp.305–308). Some English men-at-arms refused to participate.
- **Baggage attack:** Ysembart d'Azincourt with men-at-arms, varlets and ~600 peasants. Timing disputed (start or end of battle).
- **Afterwards:** Burial and count. Henry returns to England on 16 Nov, London triumph 23 Nov (dates from the brief and Wikipedia; confirmed in Wikipedia summary).

**Sim note:** Overall battle ~4 h of contact, preceded by a ~3–4 h standoff. Use relative sim time (T+0 = English advance start) and map to the clock only as a secondary check.

### A5. Mechanics a simulator must reproduce

1. **Mud:** Heavy armour plus ploughed, rain-soaked ground slowed movement and drained stamina. Move speeds in mud should be a fraction of dry-ground speed for armoured men (Keegan; Barker).
2. **Compression / crowding:** Densely packed men-at-arms could not lift weapons or move. Frontage narrowing (~700 m) forces density high enough that effective damage per man falls to near zero until the front collapses. A pressure/density term is needed.
3. **Archer arrow storm:** Effective volley density against horses (unarmoured below the head) and against men at 200–300 m. Horses scatter on hit, creating morale and collision effects.
4. **Stakes:** Block cavalry frontal approach. Cavalry that reaches them must slow or stop; cavalry that stops becomes a target.
5. **Cavalry-to-infantry collision:** Panicked horses trample their own infantry (Barker, p.297).
6. **Melee with mallets / hatchets:** Archers switching to close combat late in the fight; their short-weapon dps is low but reaches armour gaps.
7. **Prisoner-killing:** A morale/discipline event that triggers when the victorious side perceives a renewed threat (rear division movement). Needs a rule for the trigger and an outcome count (thousands, per most chroniclers).
8. **Command:** Henry's personal leadership (morale bonus) and the three-battle sequencing.

### A6. Casualties and outcome bands

| Side | Claimed | Estimated / modern | Plausible band |
|---|---|---|---|
| French killed | Walsingham ~3,069 knights/squires; Monk of St Denis; Gesta-type "10,000" (inflated) | ~6,000 (Curry, Sumption), ~1,500 knights (Curry 2000) | 4,000–6,500 (mostly nobility) |
| French captured | Not reliably stated | 700–2,200 (Barker) | 700–2,500 |
| English killed | 112 identified (Barker, record); 600 (infobox / Monstrelet); 1,600 (Wavrin) | 112 (record minimum) to 600 | 100–600 |
| English army size | Gesta 5,000 archers + 900 men-at-arms (~6,000) | 6,000–9,000 | 6,000–9,000 |
| French army size | Berry 10,000 men-at-arms; Rogers 24,000 with servants | 12,000–15,000 (fighting) | 12,000–15,000 |

Outcome: English win decisively. Ratio of French to English losses roughly 30–60 : 1 by killed-to-killed. Validation band for "English win" should be near-certain; the margin is what matters.

### A7. Validation checkpoints (Agincourt)

Sim time T = 0 at English advance start (~11:00 historically). Assertions:

1. **C-A1 (standoff):** Pre-advance phase lasts 3–4 h of sim time without contact (sources: ~3 h after sunrise).
2. **C-A2 (distance at advance):** English line advances from ~1,000 m to 250–300 m before first volley. Tolerance ±50 m.
3. **C-A3 (cavalry charge):** Cavalry charge begins after first English volley, within 0–2 min of volley. At least 50% of the 800–1,200 charging men-at-arms fail to reach the English line; fewer than 100 reach it.
4. **C-A4 (stakes):** No cavalry unit that enters the stake zone reaches the archers at full speed. Stake-blocked units at T+10 min must still be ≥50 m short of the line.
5. **C-A5 (infantry advance):** French infantry move at <0.5× dry-ground speed through mud, measured over the first 10 minutes of advance.
6. **C-A6 (compression):** Density in the central melee exceeds a threshold (~5 men / m² or equivalent) for at least 60 min of sim time.
7. **C-A7 (melee duration):** Contact lasts 2.5–3.5 h from first French step to last organised French resistance.
8. **C-A8 (prisoners):** Trigger event occurs in the window T+2.5 h to T+3.5 h, and results in ≥1,000 (preferably thousands) of French deaths in the 30 min after the trigger, if the trigger is armed.
9. **C-A9 (final counts):** French killed 4,000–6,500; English killed 100–600; English win with ≥95% probability over Monte Carlo runs.

---

## Part B: Battle of Austerlitz (2 December 1805)

### B1. Sources and reliability

| Source | Notes |
|---|---|
| Napoleon's own bulletins (Ch. 1805 *Bulletins de la Grande Armée*) | Propaganda; inflates Allied losses and French delay. |
| Allied after-action reports (Weyrother, Kutuzov, Langeron, Miloradovich) | Self-serving; blame Austrian plan or Russian command. |
| Mikhailovsky-Danilevsky (1844), Novitsky (1911) | Russian official histories; Novitsky gives Russian losses ~21,000. |
| Chandler, *The Campaigns of Napoleon* (1966) | Standard Anglophone reference. Casualties 15,000–16,000 killed/wounded, 12,000–20,000 captured. |
| Duffy, *Austerlitz 1805* (1977); Goetz, *1805 Austerlitz* (2005) | Detailed narratives; Goetz is strong on Allied plans and Austrian staff work. |
| Sokolov (2019), Roberts (2014), Bowden (1997) | Modern casualty and material figures. Sokolov gives Russian losses ≥28,000. |
| Castle (2018?) **[unverified]** | Brief cites Castle; not checked in fetched text. |

Conflicts:
- **French strength:** Wikipedia infobox 65,000–75,000; text ~72,000 men, 157 guns on day; ~75,000 with Mortimer-type reinforcements (Davout, Mortier). Some sources give Napoleon ~68,000 on the field.
- **Allied strength:** Infobox 73,000–89,000; text ~85,000, 318 guns; ~70% Russian. Buxhoeveden's left wing ~43,000 (text).
- **French dead:** 1,288–1,537 (Roberts; Sokolov); wounded 6,708–6,991 (Bowden); captured/missing 573–760. Total French 8,569–9,288.
- **Allied total:** 27,000–36,000. Killed/wounded 15,000–16,000; captured 12,000–20,000. Russian losses vary most (~21,000 Novitsky to ≥28,000 Sokolov).
- **Material:** Roberts 2014: 186 Allied cannon captured, 400 ammunition wagons, 45 standards.

Sources: https://en.wikipedia.org/wiki/Battle_of_Austerlitz ; https://www.britannica.com/event/Battle-of-Austerlitz ; https://www.worldhistory.org/article/2253/battle-of-austerlitz/ ; https://www.historyofwar.org/articles/battles_austerlitz.html ; https://www.frenchempire.net/battles/austerlitz/

### B2. Order of battle

**French (Napoleon), ~72,000 on the day (65,000–75,000 range):**
- **IV Corps, Soult:** ~16,000; central thrust, Pratzen Heights. Commanded the decisive attack.
- **III Corps, Davout:** ~7,000 arrived early; holds the Goldbach / Sokolnitz line on the French right. Friant's division retakes Sokolnitz. Davout's forced march: 110 km (68 mi) in 48 h (Wikipedia, as fetched).
- **I Corps, Bernadotte:** Held in reserve / deployed late; Drouet's 2nd Division committed on the flank (per fetched text).
- **V Corps, Lannes:** Northern sector.
- **Imperial Guard (Grenadiers, Chasseurs, Mamelukes) and reserve cavalry:** Reserve. Murat commands cavalry; Bessières and Saint-Hilaire attached.
- Other named: Oudinot, Legrand, Vandamme (cavalry-infantry clash ~13:00 per brief).
- Corps artillery 36–40 guns each.
- **Deployed deliberately weak on the right:** Napoleon abandoned the Pratzen Heights and invited the Allies to take the high ground (task brief; Wikipedia, Goetz).

**Allied, ~85,000 (73,000–89,000 range), ~318 guns, ~70% Russian:**
- **Column 1:** Allied right attack; Kienmayer's Austrians on Telnitz (dawn attack ~08:00).
- **Column 2 (Langeron):** Pushes toward Sokolnitz / Telnitz from north-east.
- **Column 3 (Przybyszewski):** Attacks Sokolnitz castle; fights 07:00–16:00 (fetched text).
- **Column 4 (Kutuzov, centre-right):** Descends toward Kobelnitz; leaves Pratzen with reduced strength.
- **Column 5 (cavalry):** Liechtenstein's Austrian cavalry.
- **Bagration:** Guards the Allied right / Pratzen approach; part of the rear (task brief).
- **Russian Imperial Guard:** Grand Duke Constantine; reserve. Cavalry counterattack vs Vandamme ~13:00 (brief).
- **Buxhoeveden:** Left wing, responsible for main attack (43,000 per text).
- **Command:** Alexander I (nominal), Kutuzov (field), Weyrother (Austrian chief of staff, author of the plan).

**Terrain positions:**
- Pratzen Heights: centre of the Allied line, the decisive ground.
- Santon Hill: ~210 m (700 ft). Steep, on the Olmütz road. Held by one infantry regiment with 18 guns to protect the French left. (Note: Santon is on the French left; the brief's "Santon hill" use is correct for the Allied / French flank.)
- Žuráň Hill: ~270 m (880 ft).
- Goldbach / Říčka: flows past Kobelnitz, Sokolnitz, Telnitz. Joined by the Bosenitz (Roketnice). Stream crossings control the flanks.
- Telnitz: 3rd Line Regiment; changes hands; Davout retakes it.
- Sokolnitz: 26th Light and tirailleurs; most contested sector; changes hands several times.

### B3. Terrain

- **Pratzen Heights:** "Gently sloping hill" per Wikipedia. Heights found in the re-map (2026-12-01, `docs/research/review/austerlitz_remap.md`): the Pratzeberg (Pracky kopec, Cairn of Peace) 324 m (OSM peak tag; austerlitz.org trail PS20 "324 above sea level") [S], SRTM 30 m 323 m [S]; the Stare Vinohrady 296 m (austerlitz.org PS7) or 290 m (komoot) [S], SRTM 292 m; the Goldbach at Kobelnitz 205-210 m, Sokolnitz 204-207 m, Telnitz 194-198 m (SRTM) [S]. So the Pratzeberg stands **115-125 m** above the Goldbach valley below it, and the northern plateau (Stare Vinohrady) about 75-80 m above the brook at Puntowitz. The brief's "about 100 m" holds for the southern summit. Pratze village lies in the brook ravine at ~248 m.
- **Goldbach:** the Ricka of today (OSM relation 7052180, `alt_name` Zlaty potok), through Puntowitz, Kobelnitz, Sokolnitz and Telnitz to the Littawa below Menitz [S]. Width and depth not in fetched sources **[unverified]**.
- **Frozen ponds (Satschan / Menitz ponds):** confirmed. The Satschan (Zatcany) pond lay between Telnitz, Augezd and Satschan on the Littawa, the Menitz pond south-west of it, with a dam between them (austerlitz.org trail PS13-14 [S]); drained 1834-36 and 1819-22 (Zatcany municipal trail text, via search [S]). Outlines read from the USMA Department of History maps of the battle (Wikimedia Commons) [S]. The same maps show a large pond west of Kobelnitz and a small one below Puntowitz (austerlitz.org PS22 "Ponetovice pond") [S].
- **Santon:** a knoll on the Olmutz road west of Bosenitz (Tvarozna), OSM peak 296 m, SRTM 284 m, about 35-40 m above the Bosenitz brook [S]; 3.1 km east of Sokolnitz.
- **Bosenitz** is Tvarozna (Wikipedia [S]); the Bosenitz brook is the Tvarozensky potok and Roketnice, joining the Goldbach at Puntowitz (OSM) [S].
- **Morning fog / mist:** In the valleys; clears ~08:45 (Wikipedia). Concealment until about 09:00.
- **Allied concentration:** Allied troops formed up in the valleys east of the Pratzen; French bivouac west of the Goldbach.

### B4. Timeline (2 December 1805)

- **1 Dec, afternoon:** Allied council adopts Weyrother's plan. Napoleon shifts units to the left bank of the Bosenitz. Corps commanders meet; deployment map ~18:00.
- **2 Dec, ~07:00:** Allied columns move out in the dark and fog. Marshals report to Napoleon at 07:30.
- **~07:00–08:00:** Column 3 (Przybyszewski) and Column 1 engage at Sokolnitz / Telnitz.
- **~08:00:** Battle opens with Kienmayer's attack on Telnitz (Wikipedia, sources).
- **~08:45:** Mist clears. Napoleon asks Soult how long to the Pratzen. Answer: "Less than twenty minutes, sire."
- **~09:00:** Napoleon orders the attack. "One sharp blow and the war is over" (about 15 min after the question).
- **~09:00–10:00 (brief: 08:30–09:00 "sun of Austerlitz"):** Soult's IV Corps storms Pratzen. Over an hour of combat on the Heights.
- **~10:00–11:00:** Kollowrat and Miloradovich counterattack Pratzen; Soult holds.
- **~11:00–13:00:** French centre-right collapses the Allied centre; Allied columns split; Kutuzov's column retreats.
- **~13:00 (brief):** Russian Guard cavalry counterattacks Vandamme; French infantry and Grenadiers hold.
- **~13:00–15:00:** Davout / Friant clear Sokolnitz; Allied rearguard (Przybyszewski) fights until 16:00.
- **~15:00–16:30 (brief):** Allied left and centre collapse toward the frozen ponds; crossings jammed; rout. Losses in the ice and water.
- **Evening:** Napoleon's bulletin issued the same night; Austrians sign armistice 6 Dec, Peace of Pressburg 26 Dec.

**Sim note:** Austerlitz is a coordination puzzle. The key times are the decision to attack the Pratzen (~08:45–09:00), the Pratzen storm (~09:00–10:00), and the collapse of the Allied left (~14:00–16:30). Use relative time from the first shot (T+0 = ~08:00).

### B5. Mechanics a simulator must reproduce

1. **Fog concealment:** Units in the valleys cannot see the Pratzen until ~08:45. A visibility state that flips at a set time.
2. **Deliberate weakness on the French right:** Napoleon's decision to give up the heights. The sim must allow the Allied AI (or scripted plan) to move toward the heights and leave them under-defended.
3. **Flank march:** Davout's 110 km (68 mi) in 48 h. Movement rate and fatigue model: sustained ~2.3 km/h for 48 h is a forced march; this must be slower than normal march but stoppable.
4. **Timing of reinforcements:** Davout arrives early (~7,000) but not in full; Bernadotte and Lannes arrive late. Arrival delays must be modelled explicitly.
5. **Corps-level command delay:** Orders take time to reach corps (dispatch, travel). Napoleon's question-to-order gap (~15 min) is a useful calibration point.
6. **Allied column congestion:** Five columns through narrow valleys; the Pratzen descent is a bottleneck. Throughput limit per column.
7. **Stream crossings:** Goldbach and Bosenitz crossings slow infantry and artillery; bridges are chokepoints.
8. **Counter-attacks and reserves:** Russian Guard and Austrian cavalry counter-attack; reserve release timing matters.
9. **Rout on ice / water:** Allied left collapses toward ponds; flight casualties (drowning, capture) are high. Casualty model for routing units should include a water/ice term.

### B6. Casualties and outcome bands

| Side | Claimed | Estimated | Plausible band |
|---|---|---|---|
| French total (killed, wounded, missing) | Napoleon bulletin: low; modern 8,569–9,288 | 8,500–9,500 | 8,000–10,000 |
| French killed | 1,288–1,537 (Roberts / Sokolov) | 1,300–1,550 | 1,200–1,600 |
| Allied total | 27,000–36,000 | 27,000–36,000 | 25,000–38,000 |
| Allied killed/wounded | 15,000–16,000 (Chandler, Roberts) | 15,000–16,000 | 14,000–17,000 |
| Allied captured | 12,000–20,000 | 12,000–20,000 | 11,000–21,000 |
| Russian total | ~21,000 (Novitsky) to ≥28,000 (Sokolov) | 21,000–28,000 | 20,000–30,000 |
| Allied guns captured | 186 (Roberts) | ~180–190 | 160–200 |

Outcome: French win decisively (Allied surrender of the field). Probability of French victory in sim runs should be ≥0.95 at historical parameters.

### B7. Validation checkpoints (Austerlitz)

T = 0 at ~08:00 (first Allied attack on Telnitz). Assertions:

1. **C-B1 (start):** First combat contact at ~08:00 ±15 min, on the Allied right (Telnitz).
2. **C-B2 (fog clear):** Visibility over the Pratzen transitions from fog to clear between 08:30 and 09:00. Napoleon's attack order is issued within 15 min of clearing.
3. **C-B3 (Pratzen storm):** IV Corps takes the Pratzen between 09:00 and 10:30. Over 60 min of combat on the heights (fetched text: "over an hour").
4. **C-B4 (Allied counterattack):** Allied counterattack on the Pratzen between 10:00 and 11:00. Fails to retake.
5. **C-B5 (Davout arrival):** Davout's corps (~7,000 initially) on the Goldbach line by 08:00 or earlier; full corps by ~11:00.
6. **C-B6 (Sokolnitz):** Sokolnitz changes hands at least 3 times between 07:00 and 14:00; French hold it by 14:00.
7. **C-B7 (Guard counterattack):** Russian Guard cavalry counterattack on Vandamme around 13:00 (±30 min). Vandamme's division holds.
8. **C-B8 (Allied left collapse):** Allied left and centre collapse to rout between 14:00 and 16:30, with crossings of the ponds / Goldbach becoming bottlenecks.
9. **C-B9 (Przybyszewski):** Rearguard fights until ~16:00 (fetched text: "7 a.m. to 4 p.m.").
10. **C-B10 (casualties):** French total 8,000–10,000; Allied total 25,000–38,000; Allied captured 11,000–21,000; French win ≥95% over Monte Carlo runs.

---

## Part C: Open items and conflicts with the brief

1. Agincourt width: brief says 900–1,200 m; Sumption gives ~690–750 m (750 yd). Use ~750 m as the primary target with 690–1,200 m tolerance until primary survey data.
2. Agincourt "English 3 battles" division breakdown: not confirmed in fetched text; verify with Curry / Barker.
3. Austerlitz Pratzen elevation and size: found in the 2026-12-01 re-map (B3): Pratzeberg 324 m, ~115-125 m above the Goldbach.
4. Austerlitz frozen ponds: located (B3). Goldbach width: not found. Verify.
5. Castle (in brief) not checked.
6. Keegan's *Face of Battle* was not fetched directly; page references (pp.90–91, 112) come from a secondary fetched summary and should be verified against the book.
7. Several Austerlitz clock times are inferred from the brief; the fetched Wikipedia text gave ~08:00, ~08:45, ~09:00 only.

Total length: approximately 2,500 words.
