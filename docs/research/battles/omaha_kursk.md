# Validation Research: D-Day Omaha Beach (6 June 1944) and Prokhorovka / Kursk Southern Face (12 July 1943)

Status: working research for simulator validation. Confidence tags: [H] high (multiple concordant sources or primary data), [M] medium (single credible secondary source), [L] low (memory or inference, must be verified before use as a hard checkpoint).

Research limits: this pass used a small number of fetches. The Wheatley 2024 PDF could not be read (only metadata was returned), and the Omaha timeline is drawn from one secondary page plus the dday-overlord landing tables seen in search results. Items marked [L] need primary-source checking before they become pass/fail thresholds.

---

## Part A: D-Day Omaha Beach, 6 June 1944

### A1. Sources and reliability

| Source | Type | Use | Reliability notes |
|---|---|---|---|
| US Army Historical Division, *Omaha Beachhead (6 June - 13 June 1944)*, 1945 | Official history (primary-derived) | Unit actions, sector narrative, casualties | Authoritative but written soon after the battle with incomplete data; the Scribd copy seen was only a table of contents. Source: https://www.scribd.com/document/497489845/Omaha-Beachhead |
| Joseph Balkoski, *Omaha Beach: D-Day, June 6, 1944* (Stackpole) | Secondary, archive-based | Company-level movement, obstacle and casualty detail | Strong on archival detail; best single English secondary for sector timing. |
| Stephen Ambrose, *D-Day* (1994) | Popular secondary | Narrative, quotations | Good for color; known for compressing timelines and for uncritical use of veteran accounts. Use only for corroboration. |
| Gordon A. Harrison, *Cross-Channel Attack* (US Army Center of Military History, 1951) | Official history | Planning, organization, casualties (cited as V Corps figures) | Primary-derived, careful. The historyofwar.org page below attributes its casualty figures to the V Corps history and its unit organization to Harrison. |
| Hans Severloh, WN-62 gunner, veteran interviews | Participant testimony | German fields of fire, MG crossfire, bunker sectors | Vivid, but memory-based, and Severloh's claimed kills are unverifiable. Useful for WN-62 positions only. |
| dday-overlord.com landing tables (e.g. https://www.dday-overlord.com/en/d-day/beaches/omaha-beach/landing-table/h-hour70) | Compiled order-of-battle / timing tables | Wave timings (H+1, H+40 etc.) | Useful for structure; order-number-based, so cross-check before use. |
| Britannica "Omaha Beach" https://www.britannica.com/place/Omaha-Beach | Reference | Overview, 1st Div main assault with 116th attached | Good for orientation, not for timing. |

Reliability ranking for sim use: official history (Historical Division 1945, Harrison 1951) > Balkoski > dday-overlord tables > Ambrose > participant memoir.

### A2. Order of battle

**US assault forces**
- 1st Infantry Division: 16th RCT assault on Easy Red and Fox Green (two battalions landed in the first wave on the Easy sector, one battalion in the second wave) [H for assignment, M for wave split].
- 29th Infantry Division: 116th RCT (1st and 2nd Battalions and attached units) on Dog Green, Dog White, Dog Red and Easy Green [H]. 116th was assigned to the Dog sectors with Easy Green as the eastern-most assault.
- Second wave: 18th RCT (1st ID) and 115th RCT (29th ID) [H, per historyofwar.org].
- 2nd and 5th Ranger Battalions at Pointe du Hoc (approx. 225 men landed in the initial assault; the 2nd Ranger Battalion's Company D and others; reinforcement by Companies at Pointe du Hoc) [H for battalions, M for 225].
- Ranger "Charlie" company (one company of 2nd Rangers) assigned to Omaha to support Pointe du Hoc [M, historyofwar.org].
- Armour: 741st Tank Battalion (left, DD tanks) and 743rd Tank Battalion (right, DD tanks), 48 DD tanks per battalion [H for battalion names; the 48-per-battalion count is from the historyofwar.org tank data, M].
- Engineers: Navy Combat Demolition Units (UDT) and Army Engineer Special Brigade Group (Army Engineer Special Brigade, 6th and 146th Engineer Combat Battalions, others) for obstacle clearance; 16 Gap Assault Teams at Pointe du Hoc per historyofwar.org (Pointe du Hoc, not Omaha) [M].
- Naval fire support: battleship and cruiser force plus destroyers (USS Carmick, Doyle, McCook and others) [M for the list, H that destroyers closed to close range].

**German defenders**
- 352nd Infantry Division (Generalleutnant Dietrich Kraiss), which held the coast with the 726th, 914th and 916th Regiments and the 915th/916th Regiments in the sector [M for regimental mapping].
- 716th Infantry Division (static, coastal defence; 726th Regt and 716th artillery) at Omaha's western and eastern ends in the Vierville/Colleville area [M].
- Widerstandsnester (WN) strongpoints WN-60 through WN-74 on Omaha (standard designations; WN-62 is the Severloh bunker). Typical armament: 75 mm casemate guns (in the larger WN), 50 mm or 20 mm guns, machine-gun pits, and mortar positions. Counts per WN [L]; verify against Balkoski's sector charts.
- German strength in the sector: approximately 1,200 to 1,500 combat personnel within the Omaha beach zone; the three battalions of the 726th and 916th were the main defenders [M]. The historyofwar page says only that "the three defending battalions had suffered heavy casualties."

**Assignment confusion to resolve:** The dday-overlord tables list Company A on Dog Green in the first wave and Company E on Easy Green, while another account gives E, F and G Companies to Easy Green, Dog Red and Dog White. Both can be right for different waves. The sim should model company-level sectors only where the official history confirms them.

### A3. Terrain (metres)

- Beach length: roughly 8 km from Vierville-sur-Mer (west) to Colleville-sur-Mer/Vierville (east), with the operational beach between Pointe du Hoc and the Vire estuary [M; the 8 km figure is the widely cited length, and the historyofwar page gives no beach length].
- Tidal flat at H-Hour (about 06:30, low-to-mid tide rising): approximately 150 to 275 m of hard sand at low tide, narrowing to about 30 to 60 m at high tide [L; exact values depend on tide table; use Harrison's tide data].
- Shingle bank: "ten feet high in places" per historyofwar.org, which is about 3 m [H for that quote]. Shingle bank height is the key cover feature for men on the beach.
- Bluffs: 30 to 50 m high at most points, with the highest near Pointe du Hoc at about 30 m+ [M]. Use 30 to 50 m as the planning band. Note that the Vierville and Colleville bluffs are lower in places and have draws.
- Five draws (exits): D-1 (Vierville-sur-Mer, the west draw, adjacent to Dog Green), D-3 (Les Moulins, Dog White/Dog Red boundary), E-1 (Colleville-sur-Mer, Easy Red), E-3 (Easy Red/Easy Green, the Colleville-St-Laurent road), F-1 (Easy Green / Fox Green, the eastern draw) [H for names, M for exact locations].
- Obstacle belts: Element C (Hedgehogs), Rommel's asparagus (wooden stakes), mined and wire obstacles, and tetrahedrons, located at the high-tide line and into the surf [M]. The sim needs obstacle density per 100 m of frontage, which is not in the sources reviewed [L].
- Escarpment vegetation and wire on the bluff top; the German trenches on the bluff edge [M].

### A4. Timeline (6 June 1944)

Times are approximate and reflect the historyofwar.org timeline plus standard secondary accounts. Items marked [L] need checking against Balkoski and the Historical Division.

- 05:45: Naval bombardment begins [H, historyofwar.org].
- 06:25: Bombardment ends (about 40 minutes of naval fire; 9 LCT(R) rocket ships fired about 9,000 rockets, many short) [H].
- 06:29: First DD tanks land on Dog Green and Dog Red (1 minute before H-Hour; H-Hour is 06:30 for the first infantry, with the 1/116th on Dog Green and Dog White landing at H+1) [H].
- 06:30 to 06:40: Assault wave lands. Dog Green (116th) is hit by MG and mortar fire; Company A and others are cut down on the open sand. Company A losses are severe within minutes [M].
- The 743rd Tank Battalion landed 40 of its 48 DD tanks on the western end. On the eastern flank the 741st landed 18 of 48 intact, and 33 men were lost when DD tanks sank [H, historyofwar.org; exact figures are as the source gives].
- c. 07:00 to 08:00: Men take shelter behind the shingle bank; the tide is rising. Engineers and demolition teams attempt obstacle clearance under fire [M].
- c. 08:00 to 09:00: Destroyers close to 1,000 to 1,500 m and fire on strongpoints. c. 08:30: USS McCook begins close-range fire on German strongpoints [H, historyofwar.org].
- c. 07:30 to 09:00: Breakthroughs at the draws, especially D-1 (Vierville), E-1 and E-3 (Colleville), by small groups led by platoon and company leaders. Not a single unified bluff assault [M].
- 09:30: Morning pattern established: Americans hold a narrow strip of beach, with the German line holding the bluffs and the draws mostly under fire [H, historyofwar.org].
- Mid-morning: Brig. Gen. Cota's "The Rangers lead the way" and the action by Ranger and infantry groups at the draws. Cota's exhortation is widely reported but the wording is disputed [M].
- 10:00: Americans have a foothold at Vierville [H, historyofwar.org].
- 11:00 to 13:00: Continued infiltration of bluffs; draws progressively opened. Bradley considers diversion of follow-on forces and possible evacuation to Utah (the diversion/evacuation consideration around 13:30) [M, Balkoski, Harrison].
- 12:25: General Gerow is informed that American troops are advancing up the slopes; East Red becomes relatively safe [H, historyofwar.org].
- Pointe du Hoc: Rangers landed on D-Day and held the position; relief came on 8 June, not 6 June. The exact landing time was not verified in this pass [M for relief date, L for timing].
- Afternoon: Draws D-1, D-3, E-1, E-3 and F-1 are all in American hands by end of day [H, historyofwar.org].
- Nightfall: Eastern beachhead one mile (about 1.6 km) deep; about 34,000 troops landed on Omaha by end of D-Day [H, historyofwar.org gives 34,000]. The beachhead depth at nightfall is typically 1.5 to 2.5 km; treat the 2 km figure as a midpoint with a band of 1.5 to 2.5 km [M].

### A5. Key mechanics the sim must reproduce

1. Tide and obstacles: beach width shrinks from low to high water; obstacles sit in the surf at the high-tide line. Time-dependent frontage.
2. Landing craft drift: the tide and currents pushed the Americans left of their targets [H, historyofwar.org]. Model a systematic leftward (westward) drift of about 1 to 2 km for some craft, with random scatter.
3. Mis-landings: landing units split between sectors (Dog Green, Easy Red). Model unit cohesion loss.
4. MG crossfire on open sand: German WN-60 to WN-74 fields of fire covering the beach from bluff positions. Model rates of fire and sight lines.
5. Suppression and shelter: men behind the shingle bank are protected from direct fire but are suppressed; advance is only possible when suppression drops.
6. Small-unit initiative: platoon and company leaders broke the deadlock at draws independently of higher command. Model local decision rules, not centralized orders.
7. Naval gunfire direct support: destroyers at close range (1,000 to 1,500 m) with observed fire, and bombardment (rockets, LCT(R)) that is inaccurate. Use a hit probability per shot and a time-to-silence per strongpoint.
8. Bunker fields of fire: enfilade fire along the beach from WN-60s and WN-62/64 positions; the bluff casemates cover draws.
9. Tank survivability: DD tanks swimming in the surf; sinkings in heavy seas (33 men lost on sinkings as per the historyofwar.org figure). Tank armour and penetration are secondary to swimming losses.
10. Close-range tank action: the Sherman/DD was only effective once on dry sand; Army tanks did not reach the bluffs in strength on D-Day.
11. Draw bottleneck: all exits are constrained to five draws; mine-clearing and obstacles reduce throughput.

### A6. Casualties

- US: V Corps history figures (as cited by historyofwar.org): 694 dead, 331 missing, 1,349 wounded, total 2,374 [H for the cited figure; the page notes later sources give a higher number of dead]. The sim band: 2,000 to 2,400 total is consistent [M].
- German: no figure given by the page; the three defending battalions "had suffered heavy casualties." The sim band of about 1,000 to 1,400 casualties (killed, wounded, captured) is a planning band [L; use Balkoski's German casualty estimate after checking].

### A7. Validation checkpoints (Omaha)

- CP-O1: First US infantry wave at 06:30 to 06:40 on Dog Green, with heavy loss in the first 10 minutes (company-scale casualty rate above 30% in the Dog Green sector).
- CP-O2: 741st and 743rd DD tanks: 743rd lands 40 of 48 on western end; 741st 18 of 48 intact on the eastern flank; 33 men lost to sinking. Tolerance: plus or minus 5 tanks and plus or minus 5 men.
- CP-O3: Naval bombardment 05:45 to 06:25; rocket ships fire about 9,000 rockets.
- CP-O4: Foothold at Vierville by 10:00; morning pattern (narrow beach strip) by 09:30.
- CP-O5: East Red relatively safe by 12:25 (Gerow report).
- CP-O6: All five draws in US hands by end of 6 June; beachhead one mile (about 1.6 km) deep; about 34,000 troops landed.
- CP-O7: US casualties 2,000 to 2,400 on D-Day.
- CP-O8: Pointe du Hoc relief on 8 June (not 6 June); sim should not model Ranger relief inside 6 June.

---

## Part B: Battle of Prokhorovka / Kursk southern face, 12 July 1943

### B1. Sources and reliability

| Source | Type | Use | Reliability notes |
|---|---|---|---|
| Valeriy Zamulin, *Demolishing the Myth: The Tank Battle at Prokhorovka, Kursk, July 1943* (Helion, 2011) | Archive-based Russian scholar, English translation | Soviet and German loss data, operational narrative | Strong Soviet archival base; argues Prokhorovka was not the largest tank battle. Helion page: https://www.helion.co.uk/military-history-books/demolishing-the-myth-the-tank-battle-at-prokhorovka-kursk-july-1943-an-operational-narrative.php |
| Glantz & House, *When Titans Clashed* and *The Battle of Kursk* (University Press of Kansas, 1999) | Western scholarly, Soviet archives | Operational context, order of battle | Standard reference; consistent with Zamulin on the operational picture but more cautious on the German end. |
| Niklas Zetterling & Anders Frankson, *Kursk 1943: A Statistical Analysis* (2000) | Statistical analysis | Tank numbers and loss sets | Cited by Tank Museum article; careful definitions. |
| Ian Hudson, "Prokhorovka and the Myth of the Largest Tank Battle," The Tank Museum, 18 July 2017 https://tankmuseum.org/?p=12801 | Secondary, museum, cites Zetterling/Frankson and Zamulin | Headline tank counts and losses | Accessible; defers to the underlying sources. Figures used below are as he cites them. |
| Ben Wheatley, "Slain Tiger: Confirming the Total Loss of a Fabled Tiger Tank at Prokhorovka," *Journal of Slavic Military Studies* 37(2) (2024), pp. 228-236, doi:10.1080/13518046.2024.2373633 | Peer-reviewed | Tiger loss question | The PDF could not be read in this pass; the claim (a Tiger lost, with LSSAH inventory evidence) is taken from the Osprey blog https://ospreypublishing.com/us/osprey-blog/2023/slain-tiger-confirming-the-total-loss-of-a-fabled-tiger-tank-at-prokhorovka [M]. Check the article before use. |
| Rotmistrov, *Tankovoe srazhenie pod Prokhorovkoi* (memoir) | Participant | Claimed figures | Exaggerates (700 to 800 tanks a side; Germans lost "over 400"). Do not use as ground truth. |

Reliability ranking: Zamulin and Zetterling/Frankson (archival and statistical) > Glantz & House > Tank Museum summary > Rotmistrov.

### B2. Order of battle

**Soviet**
- 5th Guards Tank Army (Lt. Gen. P. A. Rotmistrov), including XVIII Tank Corps (Maj.-Gen. V. V. Butkov) and XXIX Tank Corps (commander not verified in this pass) [M for corps membership]. Note: the 2nd Guards Tank Corps and 3rd Guards Tank Corps are also associated with the 5th Guards Tank Army in some accounts and should be verified [L].
- Zetterling and Frankson / Tank Museum figure for Soviet tanks in the narrowest engagement definition: 616 Soviet tanks (and 870 with neighbouring units). [H as cited by Hudson]
- Soviet losses on 12 July: 359 tanks and assault guns lost, of which 207 could not be repaired [H as cited by Hudson, citing Zetterling & Frankson/Zamulin].
- Soviet personnel 12 to 16 July (5th Guards Tank Army): 2,240 killed and 1,157 missing [H as cited].

**German (II SS Panzer Corps, Obergruppenführer Paul Hausser)**
- Divisions: 1st SS Panzer Division Leibstandarte SS Adolf Hitler (LSSAH), 2nd SS Panzer Division Das Reich, 3rd SS Panzer Division Totenkopf [H].
- Tanks in the narrowest engagement definition: 294 German tanks (and 429 with neighbouring units) [H as cited by Hudson].
- German tank losses on 12 July: 193 lost, of which 20 were completely lost, according to Hudson's citation of Zetterling & Frankson [H as cited]. Note that definitions of "lost" differ.
- German personnel (II SS Panzer Corps, 12 to 16 July): 503 killed and 57 missing [H as cited].
- Tiger and Panther counts per division: not established in this pass. Verify against Glantz & House and Zamulin before setting per-division tank types [L]. Do not assume zero Panthers without checking.

**Total tank count in combat, 12 July**
- Narrowest definition: about 910 total (294 German, 616 Soviet) [H as cited].
- Wider definition including neighbouring units: 1,299 total (429 German, 870 Soviet) [H as cited].
- Popular claims of 1,200 to 2,000 tanks and up to 1,200 destroyed are not supported by the archival data [H, Hudson].

### B3. Terrain (metres)

- Corridor: between the Psel river and the railway embankment, roughly 3 to 5 km wide at the Prokhorovka sector, depending on whether the railway and the Psel valley are included [M, the range is typical of Kursk maps; verify from Glantz].
- Hill 252.2 (the Soviet-held height, approximately 252 m elevation) lies at the centre of the field. The hill is the focal point of the battle [M].
- Anti-tank ditch: a ditch and anti-tank obstacle system defended by the Soviets lies in the path of the German attack, and Soviet armour units entered it, causing losses [M; the exact depth and width are [L]].
- Railway embankment: raised about 3 to 6 m, forming the southern boundary of the corridor [L].
- Visibility on 12 July: good summer day, dust and smoke reduced visibility over the fields [M].

### B4. Timeline (12 July 1943)

Times are approximate and need checking against the Soviet and German war diaries (Zamulin, Glantz & House).

- Early morning: 5th Guards Tank Army concentrated in the Prokhorovka sector [M].
- c. 08:30: Soviet attack begins with armour across the corridor toward Hill 252.2 and the German advance [M].
- c. 08:30 to 10:00: Meeting engagement. German LSSAH and Totenkopf armour advance, Soviet armour attacks at close range [M].
- Late morning: Soviet losses mount in close-range engagement; Soviet armour units enter the anti-tank ditch and suffer heavy losses [M].
- Midday: German Panzer units hold the corridor and the Soviet counterattack loses momentum [M].
- Afternoon: Soviet forces withdraw from the immediate Prokhorovka field and German forces hold the line; Soviet losses mount to 359 tanks and assault guns for the day [H as cited].
- Evening: German advance halted; Soviet forces hold Hill 252.2 area [M].
- 12 to 16 July: Soviet 5th Guards Tank Army losses continue (2,240 killed, 1,157 missing) [H as cited].

### B5. Key mechanics the sim must reproduce

1. Close-range tank melee: German range advantage (Tiger and Panther gun range) is negated when armour fights at under 500 m; the outcome is decided by numbers and close-range penetration.
2. Anti-tank ditch: units that enter the ditch lose mobility and become easy targets; model entrapment probability.
3. Hill and corridor terrain: the Soviet hold on Hill 252.2 gives observation and a direct-fire advantage.
4. Tank armour and penetration: German Tiger and Panzer IV frontal armour and 75 mm and 88 mm gun penetration against T-34 frontal armour; model with realistic penetration numbers.
5. Losses definition: separate "destroyed", "damaged and repairable", and "recovered" states; claimed losses differ from losses verified in archives.
6. Command and control: Rotmistrov's piecemeal entry of corps and Soviet attack timing; model staggered entry.
7. Dust and visibility: reduced effective range at midday.

### B6. Casualties and tank losses

- Soviet tank and assault gun losses on 12 July: 359, with 207 not repairable [H as cited by Tank Museum, citing Zetterling & Frankson and Zamulin].
- German tank losses on 12 July: 193 lost, 20 completely lost [H as cited].
- Claimed (Rotmistrov): Germans lost over 400 tanks, Soviets 700 to 800 tanks engaged [M, memoir, exaggerated; do not use as truth].
- Plausible bands for the sim: Soviet 300 to 400 tanks and assault guns lost or damaged; German 50 to 200 tanks lost or damaged depending on definition. The sim should target the archival numbers (359 Soviet, 193 German) with a tolerance of plus or minus 15%.
- Note: the "few dozen German tanks" claim in the request is lower than the archival 193 lost-or-damaged figure. The archival band should be used. Several German destroyed-beyond-repair counts (20 completely lost) are much lower.

### B7. Validation checkpoints (Prokhorovka)

- CP-P1: Soviet attack at c. 08:30 (window 08:00 to 09:30).
- CP-P2: Tank count in engagement: narrow definition 616 Soviet, 294 German (plus or minus 10%).
- CP-P3: Soviet losses on 12 July: 359 tanks and assault guns (window 300 to 400), of which 207 unrepairable (window 180 to 230).
- CP-P4: German losses on 12 July: 193 tanks lost or damaged (window 150 to 220), of which 20 completely lost (window 10 to 30).
- CP-P5: Soviet 5th Guards Tank Army personnel 12 to 16 July: 2,240 killed and 1,157 missing (plus or minus 10%).
- CP-P6: II SS Panzer Corps personnel 12 to 16 July: 503 killed and 57 missing.
- CP-P7: Total tanks combat engagement (wider definition): 1,299 vehicles (429 German, 870 Soviet).
- CP-P8: Hill 252.2 contested through the afternoon; Soviet holds at evening.
- CP-P9: Anti-tank ditch produces entrapment losses in the Soviet attack (qualitative check; quantitative once ditch data is found).
- CP-P10: No validated Tiger loss in the 12 July engagement is required; Wheatley 2024 is a live dispute and should be treated as a scenario toggle, not a fixed checkpoint.

---

## Part C: Open items before the sim treats these as hard checkpoints

1. Read Balkoski for Omaha company-level sector assignments, obstacle counts per 100 m, and German casualties.
2. Confirm the Omaha tide state at H-Hour from the official tide tables used in Harrison's account.
3. Confirm Prokhorovka corps composition for 5th Guards Tank Army (2nd and 3rd Guards Tank Corps question) from Glantz & House.
4. Confirm Tiger and Panther numbers per SS division on 12 July (Glantz & House, Zamulin).
5. Read Wheatley 2024 (doi:10.1080/13518046.2024.2373633) to settle the Tiger loss question.
6. Obtain the anti-tank ditch geometry for Prokhorovka.
7. Verify the Omaha beach length (about 8 km) and bluff heights against a survey or Balkoski.

Primary URLs used in this pass:
- https://www.historyofwar.org/articles/battles_omaha_beach.html
- https://www.dday-overlord.com/en/d-day/beaches/omaha-beach/landing-table/h-hour70
- https://www.britannica.com/place/Omaha-Beach
- https://www.scribd.com/document/497489845/Omaha-Beachhead
- https://tankmuseum.org/?p=12801
- https://www.helion.co.uk/military-history-books/demolishing-the-myth-the-tank-battle-at-prokhorovka-kursk-july-1943-an-operational-narrative.php
- https://ospreypublishing.com/us/osprey-blog/2023/slain-tiger-confirming-the-total-loss-of-a-fabled-tiger-tank-at-prokhorovka
- https://ueaeprints.uea.ac.uk/98147/1/Wheatley_2024_JSMS.pdf (metadata only)
