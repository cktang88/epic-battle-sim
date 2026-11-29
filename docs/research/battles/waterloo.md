# Battle of Waterloo, 18 June 1815: Research Brief for Simulator Validation

Tags used throughout: **[S]** = stated in a fetched or searched source (URL in Section 1). **[K]** = author's background knowledge, not verified in this pass. **[U]** = uncertain or conflicting across sources. Numbers are given as ranges where sources disagree. Do not hard-code a single value where a range is listed.

Research gaps in this pass: the Siborne and Hofschröer texts, Adkin, Barbero, Muir and Field were not accessed directly. Only Wikipedia (main article, Hougoumont, La Haye Sainte), a Brown University Library timeline, a napoleonguide order-of-battle index, and general search snippets were read. Terrain measurements in metres were not obtained from any source and are marked [K/U].

---

## 1. Sources and Reliability

| Source | Use | Reliability notes |
|---|---|---|
| William Siborne, *Waterloo Letters* (ed. H.T. Siborne, 1891) and his 1844 *History of the War in France and Belgium* | Eyewitness letters from British officers; basis for the Siborne model and many Allied positions | [K] High value for British unit positions. Collected in the 1830s and 1840s to correct the record, with a pro-British and anti-Prussian slant (Siborne was in dispute with Wellington and Zieten's defenders). Not independently checked here. |
| Peter Hofschröer, *Wellington's Smallest Victory* (2004) and *1815: The Waterloo Campaign* | Revisionist work on the Siborne dispute and Prussian/Zieten movements | [K] Strong on Prussian timing. A Wikipedia talk-page excerpt notes that Hofschröer's *Waterloo 1815* agrees with Siborne on Zieten's movements [S: https://www.wikipedia.com/wiki/Talk:Battle_of_Waterloo/Archive_12]. |
| Gareth Glover / Andrew Uffindell (Adkin, *The Waterloo Companion*, 2001) | Unit-level reference, casualties, and a detailed battle narrative | [K] Good for orders of battle. Use as a cross-check for unit strengths. |
| Alessandro Barbero, *The Battle: A New History of Waterloo* (2005, Eng. 2005) | Narrative synthesis; source of the casualty figure of 24,000 cited in Wikipedia | [S: Wikipedia infobox cites Barbero for total casualties of 24,000 and for deserters]. Good on social/psychological causation. |
| Jonathan Hamilton-Williams, *Waterloo: New Perspectives* (1993) | Source of Wellington's 156 guns (per Wikipedia) | [S: Wikipedia infobox]. |
| Rory Muir, *Wellington: Waterloo* (1996) | Campaign and command analysis; British strategic decisions | [K] Strongest on Wellington's decisions and the defence of the ridge. |
| Andrew Field, *Waterloo: The French Perspective* (2015) | French corps structure, Ney's command, and Napoleon's decisions | [K] Essential for French timing. Relevant to d'Erlon and Reille sequencing. |
| Wikipedia, "Battle of Waterloo" (infobox, armies, casualties) | Strengths, guns, casualty totals with citations (Clodfelter 2017, Bodart 1908, Hamilton-Williams 1994, Bowden 1983, Barbero 2005) | [S: https://en.wikipedia.org/wiki/Battle_of_Waterloo]. Internally inconsistent on some strengths (see Section 2). |
| Wikipedia, "Hougoumont" | Garrison and French force totals | [S: https://en.wikipedia.org/wiki/Hougoumont]. No physical dimensions given. |
| Wikipedia, "La Haye Sainte" | Garrison size, fall time | [S: https://en.wikipedia.org/wiki/La_Haye_Sainte]. No physical dimensions given. |
| Brown University Library, Waterloo timeline (https://library.brown.edu/cds/askb/waterloo/battle.html) | Clock times used in Sections 4 and 5 | [S]. Gives a single, unhedged timeline; it does not flag disputed times and its ranges overlap. Treat as one source, not as truth. |
| Napoleonguide order-of-battle pages (https://www.napoleonguide.com/waterloo_broob1.htm and related) | Corps strengths and guns | [S via search snippet only]. Snippets were incomplete. The IV Corps entry shown in snippets is a campaign-level listing; Gérard's IV Corps fought at Wavre under Grouchy, not at Waterloo [K]. |
| historyireland.com, "The butcher's bill" | Alternative casualty figures | [S: https://historyireland.com/the-butchers-bill]. Gives approx. 3,000 Anglo-Allied dead (1,419 British) and 1,200 Prussian dead; French 25,000 to 30,000 dead and wounded. |

**Reliability ranking for simulator use:** (1) primary-based Siborne/Adkin figures for British and Allied unit strength and casualties; (2) Wikipedia infobox figures, which cite Clodfelter, Bodart and Barbero; (3) timeline summaries such as the Brown page, which are useful for ordering but not for exact times; (4) snippets and general web pages.

**Key historiographical disputes that affect validation:**
- Siborne vs. Prussian accounts of when Zieten and Bülow arrived.
- The number and timing of Ney's cavalry charges (sources say 12 assaults on squares by British witnesses; numbers of squadrons vary).
- Whether Hougoumont was a designed diversion or a serious attack (Napoleon's intention).
- Clock times for the battle's opening, which vary by 1.5 hours across sources.

---

## 2. Order of Battle and Strengths

### 2.1 Totals (use as ranges)

| Army | Strength | Guns | Source |
|---|---|---|---|
| French (at Waterloo) | 72,000 to 73,000 (infobox); about 74,500 (article text: 54,014 inf, 15,830 cav, 8,775 artillery and engineers) | 246 to 254 (or 252) | [S: Wikipedia] |
| French (alternative count) | About 54,000 infantry, 16,000 cavalry, 246 guns | 246 | [S: napoleonguide snippet] |
| Wellington's army | Approx. 68,000 (infobox); 74,326 (article text: 53,607 inf, 13,400 cav, 5,596 art, plus engineers and staff) | 156 | [S: Wikipedia; guns per Hamilton-Williams] |
| Wellington's contingents (infobox) | British about 31,000; Netherlands about 17,000; Hanover about 11,000; Brunswick about 6,000; Nassau about 3,000 | — | [S: Wikipedia] |
| Blücher's army (arrived in part) | Approx. 50,000 | 126 | [S: Wikipedia; guns per Bowden 1983] |
| Combined coalition | 118,000 to 120,000 | 282 to 288 | [S: Wikipedia] |

**Caveat [U]:** the infobox strength for Wellington (68,000) and the text figure (74,326) differ by about 6,000. Simulator should accept either. Ration strength and present-on-field strength differ. Define which the sim uses.

### 2.2 French order of battle (by corps)

| Formation | Commander | Strength | Guns | Notes |
|---|---|---|---|---|
| I Corps | d'Erlon | about 21,000 [S, napoleonguide] | 46 [S] | Four infantry divisions: Allix, Quiot, Donzelot, Marcognet [S for Allix/Quiot/Donzelot; Marcognet K]. Assigned to attack Wellington's left-centre (Picton's sector). |
| II Corps | Reille | about 25,000 [S] | 46 [S] | Divisions of Bachelu, Foy, and Jérôme (6th Division, detached to Hougoumont) [S for Bachelu and Jérôme]. |
| VI Corps (reserve) | Lobau | about 10,300 [S] | 32 [S] | Held in reserve; deployed against Prussians at Plancenoit late afternoon [S: Brown]. |
| Cavalry | Kellermann, Milhaud, Guyot, Lefebvre-Desnoëttes | about 14,400 to 15,800 total [S] | — | Milhaud's cuirassiers and Lefebvre-Desnoëttes' light cavalry (about 4,800 sabres) led the first charges [S: Brown]. Kellermann's and Guyot's heavy cavalry followed. About 9,000 cavalry in 67 squadrons charged in total [S: Brown]. |
| Grand Battery | Artillery | about 80 guns [S: Brown] | 80 | Opened fire around 11:50 to noon [S: Brown; U]. |
| Imperial Guard | Napoleon / Ney | — | — | Old, Middle and Young Guard [K]. Middle Guard attack (about 19:30) led by Ney [S: Brown]. Young Guard at Plancenoit [K]. |

**Note on IV Corps:** Gérard's IV Corps appears in some lists but was detached to Grouchy's force at Wavre [K]. Do not include it in the Waterloo field army unless you are simulating the Wavre diversion.

### 2.3 Allied (Anglo-allied) order of battle

Wellington's army was in three infantry corps and one cavalry command [S: napoleonguide snippet]. Unit-level detail was not verified in this pass. From background knowledge [K]:

| Formation | Commander | Notes |
|---|---|---|
| I Corps (Prince of Orange) | Orange | Anchored the left at Hougoumont/Braine-l'Alleud side; includes Cooke's and Alten's divisions and Dutch-Belgian units [K]. |
| II Corps | Hill | Centre-right, including La Haye Sainte area [K]. |
| Reserve | Picton | Picton's 5th Division (British) and others, on the left-centre; Picton was killed during d'Erlon's attack [K, timing U]. |
| Cavalry | Uxbridge | Household Brigade and Union Brigade (Scots Greys, Inniskillings, etc.) [K]. |
| Garrisons | — | Hougoumont (Nassau, Hanoverian light infantry, Guards light companies) [S: Hougoumont page]. La Haye Sainte (2nd Light Battalion KGL, about 400 men, Major Baring) [S: La Haye Sainte page]. |

**Hougoumont garrison [S]:** the French detachment was 33 battalions, about 14,000 men (Jérôme's 6th Division and others). Wellington committed 21 battalions, about 12,000, to hold the position and the hollow way [S]. 1st Battalion, 2nd Nassau Regiment garrisoned the farm; footnote gives 685 Nassau killed at Hougoumont out of about 6,180 Nassau infantry in the two regiments [S].

### 2.4 Prussian order of battle and arrival

| Corps | Commander | Strength | Arrival at field (sources) |
|---|---|---|---|
| IV Corps (Bülow) | Bülow | about 30,000 [K] | First sighted by Napoleon near Lasne-Chapelle-Saint-Lambert around 13:15 [S: Brown]. Bülow reports the way to Plancenoit is open at 16:30 [S: Brown]. |
| II Corps (Pirch I) | Pirch I | — | Arrived late in the day; not timed in sources read [U]. |
| I Corps (Zieten) | Zieten | about 30,000 [K] | Engaged on Napoleon's right flank by about 18:00 [S: Brown]. Some accounts put his arrival at about 19:00 [U]. |

**Total Prussian strength present** [S: Wikipedia]: about 50,000 with 126 guns, though not all were present at once.

---

## 3. Terrain

**Measurements in metres were not obtained from any source in this pass. All distances below are [K/U] and should be checked against a survey, for instance the Siborne model dimensions or a modern GIS map.**

| Feature | Description | Status |
|---|---|---|
| Mont-Saint-Jean ridge (Allied line) | Wellington's position along a crest; reverse slope shelters infantry from direct artillery fire | Description [K]. Position fixed. |
| French ridge (La Belle Alliance / Rossomme side) | Opposing ridge facing Mont-Saint-Jean | Separation [K/U]: approximately 1,000 to 1,300 m between crests. |
| Ohain road (sunken lane) | Runs east-west along Wellington's position; sunken in places, giving cover and obstruction | [K]. Depth and width unknown. |
| Hougoumont (château complex) | Walled compound with main house, barns, stables, chapel, orchard, garden, and wood; sits at the bottom of an escarpment on the Allied right, near the Nivelles road [S] | Dimensions not given in source [U]. Common figure (walled garden roughly 200 by 200 m, with wood to the north) is [K/U] and needs checking. |
| La Haye Sainte (farm) | Walled farmhouse compound, sandstone and red brick [S]; garrisoned by about 400 KGL [S] | Dimensions not given [U]. Sim should model as a walled strongpoint with a gate that French infantry can force. |
| Papelotte / La Haie / Smohain | Farms and hamlets on the Allied left and Prussian approach | [K]. Position relative to Plancenoit not measured. |
| Plancenoit | Village on the Prussian approach from Lasne; fought over by Young/Old Guard and Prussians | [K]. Distance from Napoleon's centre (La Belle Alliance) roughly 2 km [K/U]. |
| Paris wood / Lasne valley | Terrain on Napoleon's right; screens Prussian approach | [K]. |
| Soaked ground | Overnight rain on 17/18 June; mud reduced roundshot ricochet and slowed artillery and cavalry | [K]. Qualitative; apply as a movement and ricochet penalty. |

---

## 4. Timeline (clock times, with discrepancies)

Times below are the best-supported ranges. Where sources differ, both are given. Source tags follow Section 1.

| Time | Event | Source and confidence |
|---|---|---|
| 13:00 (17 June) | Napoleon joins Ney at Quatre Bras, finding it empty [S: Wikipedia] | Pre-battle context. |
| Mid-day (18 June) | Napoleon receives Grouchy's message at La Caillou and responds [S] | Pre-battle context. |
| 06:00 | Allies take position north of Hougoumont; French deploy around La Belle Alliance [S: Brown] | Brown. |
| 09:00 | Wellington orders changes to Hougoumont's defence [S: Brown] | Brown. |
| 10:00 | Napoleon begins "a furious attack" on Hougoumont, per Wellington's despatch [S: Wikipedia] | Wellington's account. |
| 11:00 | Napoleon decides to attack the French left opposite Hougoumont [S: Brown] | Brown. |
| 11:20 | "The first shots of the battle are fired" [S: Brown] | Brown. |
| 11:20 to 11:30 | Hougoumont attack; common secondary figure is 11:30 [S: Wikipedia summary; U] | Conflicting (10:00 vs 11:20 vs 11:30). Use a window of 10:00 to 11:30 for start. |
| 11:20 to 12:20 | Allies pushed out of Hougoumont woods and orchard, then counter-attack [S: Brown] | Brown. |
| 11:50 | Lord Hill gives 11:50 as the time the 80-gun Grand Battery opens [S: Brown] | Single source. Other sources give noon to 13:30 [U]. |
| 12:20 to 13:15 | Hougoumont fighting intensifies; French force entry [S: Brown] | Brown. |
| 13:00 | d'Erlon's columns begin to advance a little after 13:00 [S: Brown] | Brown. |
| 13:15 | Napoleon sees the Prussians near Lasne-Chapelle-Saint-Lambert, about three hours' march from his right [S: Brown] | Brown. |
| 13:30 | d'Erlon's three main divisions move against Wellington's left; Napoleon attacks the centre [S: Brown] | Brown. |
| c. 13:30 to 14:00 | d'Erlon's attack. Picton killed [K; no time in source read] | [K]. Picton's death time is not in any source read. Sim window: 13:30 to 14:30. |
| 14:00 | "Napoleon was winning" at this point, per Brown [S] | Brown; characterisation, not a time event. |
| 14:00 to 15:00 | Union and Household cavalry charge after d'Erlon's infantry push back Allied units [S: Brown, no time]. Scots Greys capture eagle of 45e Ligne; Ponsonby killed by Jacquinot's lancers [S] | Clock times not given in source; use this window [K]. |
| 15:00 to 16:00 | d'Erlon's corps reforms after the charge; Union Brigade reduced to three squadrons by 18:00 [S: Brown] | Brown. |
| 15:00 to 16:00 | Hougoumont buildings set on fire; La Haye Sainte reinforced but short of ammunition; Grand Battery fire continues; Prussian and French cavalry clash in the east [S: Brown timeline] | Brown. |
| c. 15:30 to 16:00 | First Ney cavalry attack ("a little before 16:00"): Milhaud's cuirassiers and Lefebvre-Desnoëttes (about 4,800 sabres) [S: Brown]. Napoleon reportedly said it was an hour too soon [S: Brown] | Brown; the "a little before 16:00" wording is loose. |
| c. 16:00 | Heavy cavalry (Kellermann, Guyot) join. About 9,000 cavalry in 67 squadrons in total [S: Brown] | Brown. |
| c. 16:00 to 18:00 | Wellington's infantry form squares. British witnesses record 12 cavalry assaults [S: Brown] | Brown. |
| c. 16:00 to 18:00 | Bachelu's division and cavalry attack; Uxbridge's cavalry halts the infantry attack (about 6,500 infantry) [S: Brown, no time] | Brown. |
| 16:00 | An Anglo-Allied witness dates the cuirassiers' advance to about 16:00 [S: Brown, "about four p.m."] | Brown. |
| 16:30 | Prussians reach Plancenoit; Bülow notes road open. Prussians attack Lobau [S: Brown] | Brown; other sources date Plancenoit to about 19:00 [U]. |
| 17:30 to 18:30 | La Haye Sainte falls to Ney's assault (13e Léger and engineers) [S: Wikipedia, 18:00]. Brown gives 18:00 to 18:30 window [S] | Strong. One outlier at 16:30 in a secondary web source [U]. |
| 18:00 | Zieten's I Corps engages on Napoleon's right [S: Brown]. Some sources put arrival at about 19:00 [U] | Conflicting. |
| 18:00 to 18:30 | Plancenoit falls to the Prussians [S: Brown] | Brown. |
| 18:30 to 19:00 | Plancenoit attacks and counter-attacks; French hold the village [S: Brown] | Brown. |
| 19:00 to 20:30 | Prussians retake Plancenoit. Napoleon orders the Guard north; Guard under Allied artillery fire [S: Brown] | Brown. |
| c. 19:30 | Middle Guard attack led by Ney against Wellington's centre [S: Brown]. Repulsed | Brown. |
| c. 19:30 to 20:00 | Maitland's Foot Guards rise and volley; 52nd Light Infantry hits Chasseurs' flank [S: Brown, no time] | Brown; clock time [K ~19:45 to 20:00]. |
| 20:00 (approx.) | Wellington signals general advance; French cry "La Garde recule. Sauve qui peut!" [S: Brown] | Brown. |
| 20:30 to 22:30 | Wellington rides to La Belle Alliance and meets Blücher; Prussian pursuit [S: Brown] | Brown. |
| Before 21:00 | Allies recapture La Haye Sainte during the French retreat [S: Wikipedia] | Wikipedia. |

**Summary of disputed points:**
- Hougoumont start: 10:00 to 11:30 [U].
- Grand Battery opening: 11:50 to 13:30 [U].
- Picton killed: no time in any source read [K].
- Ney cavalry start: "a little before 16:00" to 16:00 [S: Brown; U].
- Prussian arrival: 13:15 sighting, 16:30 Plancenoit, 18:00 Zieten engagement, 19:00 Zieten arrival in some accounts [U].
- La Haye Sainte fall: 16:30 (outlier), 18:00 (Wikipedia), 18:00 to 18:30 (Brown) [U].

---

## 5. Key Mechanics a Simulator Must Reproduce

Each mechanic is paired with the historical evidence it must match.

1. **Infantry squares vs. cavalry.** Allied squares held against repeated cavalry charges. Sources record 12 assaults and no square broken by cavalry alone [S: Brown; Waterloo summaries]. Squares were vulnerable to artillery at close range (La Haye Sainte, canister) and to infantry assault when combined with fire. Sim rule: cavalry alone cannot break a formed square with intact fire; a square may be broken by cavalry after artillery or infantry damage.

2. **Reverse-slope protection.** Allied infantry on the reverse slope were largely shielded from direct French artillery fire until they formed for an attack or charge [K]. Sim: artillery effectiveness against units on reverse slope reduced to near-zero except for shells and ricochet.

3. **Column vs. line firepower.** d'Erlon's divisional attack columns were exposed to Allied line musketry and artillery at close range [K]. Sim: columns take heavy losses from line fire at range below about 150 m.

4. **Buildings as strongpoints.** Hougoumont and La Haye Sainte absorbed large numbers. Hougoumont held all day with about 14,000 French committed against about 12,000 Allied [S]. La Haye Sainte fell only after ammunition ran out [S]. Sim: buildings must have a garrison-strength threshold and an ammunition counter; attackers should take casualties at rates matching the historical garrison.

5. **Ammunition depletion.** The KGL garrison of La Haye Sainte exhausted its rifle ammunition [S]. Sim: each unit tracks ammunition; resupply is possible only from baggage trains or reserves, and this is slow.

6. **Cavalry pursuit and counter-charge.** Heavy cavalry (Union/Household) overran the Grand Battery and destroyed it but then suffered from lancers and infantry counter-fire [S]. Sim: cavalry charging into artillery should succeed against unsupported guns but expose the cavalry to counter-attack and disorder.

7. **Army morale.** The French collapse after the Guard attack was repulsed and the "la Garde recule" cry circulated [S]. Sim: morale break threshold should trigger when the Guard is repulsed, with cascading unit collapse.

8. **Reinforcement timing.** Prussian arrival at Plancenoit and Zieten's engagement shift the balance of the afternoon [S]. Sim: Prussian corps must enter at timed points with reduced strength until fully deployed. Use sensitivity bands, not fixed hours, given source conflict.

9. **Mud and ricochet.** Overnight rain made the ground soaked [K]. Sim: roundshot bounce distance reduced by a wet-ground factor; artillery roundshot less effective at range.

10. **Smoke.** Black powder smoke obscured the battlefield, limiting visibility and fire control [K]. Sim: visibility reduction after sustained artillery fire.

11. **Cavalry vs. artillery.** Ney's cavalry failed to take the Allied squares; Grand Battery's guns were repeatedly taken and retaken [K]. Sim: guns can change hands without being destroyed.

---

## 6. Casualties and Outcome Bands

### 6.1 Casualties by side (historical bands)

| Side | Killed | Wounded | Missing / captured | Other | Source |
|---|---|---|---|---|---|
| Wellington (Anglo-allied) | 3,500 | 10,200 | 3,300 (total 17,000) | — | [S: Wikipedia, Clodfelter/Barbero] |
| Anglo-allied dead (alternative) | about 3,000 (British 1,419) | — | — | — | [S: historyireland] |
| Blücher (Prussians) | 1,144 to 1,200 | 4,155 to 4,400 | 1,305 to 1,400 (total 6,604 to 7,000) | — | [S: Wikipedia] |
| French | about 25,000 (killed plus wounded) | included | about 8,000 captured (6,000 to 7,000 wounded among them); about 15,000 deserted after the battle | 220 guns lost | [S: Wikipedia; Barbero] |
| French (alternative) | 25,000 to 30,000 dead and wounded | — | — | — | [S: historyireland] |
| Horses (both sides) | at least 7,000 dead or wounded | — | — | — | [S: Wikipedia] |

**Hougoumont:** 685 Nassau killed [S footnote, Hougoumont page].

**Note [U]:** the total of about 24,000 killed and wounded from Barbero conflicts with the French figure of 25,000 killed and wounded in the same infobox. Simulator validation should accept 24,000 to 27,000 total for the French side and 17,000 to 20,000 for the Anglo-allied side.

### 6.2 Outcome bands for validation

- **Final result:** French defeat, Prussian and Allied victory, Napoleon's army broken.
- **Allied losses:** 15,000 to 20,000 (Anglo-allied); 6,000 to 7,500 (Prussian).
- **French losses:** 24,000 to 30,000 killed and wounded; 6,000 to 15,000 captured or deserted.
- **Guns lost:** 180 to 230 French guns [S: 220 from Wikipedia].
- **Cavalry losses:** heavy on both sides; Union Brigade reduced to three squadrons by 18:00 [S].

---

## 7. Validation Checkpoints

Each checkpoint states a measurable assertion, the time window, and the confidence grade. Grade A = multiple sources agree; B = one source or a minor conflict; C = conflicting or derived from background knowledge only. Use grade C checkpoints as warnings, not hard failures.

**Hougoumont**
1. Hougoumont remains Allied-held all day. [A]
2. Hougoumont's attack begins between 10:00 and 11:30. [B]
3. The French commit about 14,000 troops (33 battalions) against Hougoumont's garrison of about 12,000 Allied troops (21 battalions) over the day. [B]
4. Nassau casualties at Hougoumont approximately 685 killed. [B]
5. Hougoumont buildings are set on fire during the 15:00 to 16:00 window. [B]

**d'Erlon and the Allied left**
6. Grand Battery opens fire between 11:50 and 13:30 with about 80 guns. [B]
7. d'Erlon's columns advance no earlier than 13:00 and reach the Allied left by 13:30. [B]
8. d'Erlon's corps is repulsed by 14:30 with heavy losses. [C]
9. Picton is killed during d'Erlon's attack, between 13:30 and 14:30. [C]

**Cavalry**
10. Union and Household brigades charge between 14:00 and 15:00. [C]
11. The Scots Greys capture the eagle of the 45e Ligne during the Union charge. [B]
12. Ponsonby is killed by lancers during the Union charge. [B]
13. The Union Brigade is reduced to three squadrons by 18:00. [B]
14. Ney's first cavalry attack begins between 15:30 and 16:00. [B]
15. The Allied infantry form squares against Ney's cavalry; no square is broken by cavalry alone. [A]
16. The number of cavalry assaults on squares is 12 or more. [B]
17. Ney's total cavalry is about 9,000 in 67 squadrons. [B]

**La Haye Sainte**
18. La Haye Sainte falls between 17:30 and 18:30. [A]
19. La Haye Sainte garrison (KGL 2nd Light Battalion, about 400 men) is overwhelmed after exhausting its rifle ammunition. [A]
20. La Haye Sainte is recaptured by the Allies before 21:00. [B]

**Prussians**
21. Bülow sights the French right flank at about 13:15 and is in position near Lasne by 14:00. [B]
22. Prussians reach Plancenoit between 16:00 and 16:30. [B]
23. Plancenoit changes hands at least twice between 17:00 and 20:30. [B]
24. Zieten's I Corps engages Napoleon's right flank by 18:00. [C]

**Imperial Guard and collapse**
25. The Middle Guard attack against Wellington's centre begins about 19:30 and is repulsed. [B]
26. Maitland's Foot Guards rise and volley, followed by the 52nd Light Infantry flank attack, before 20:00. [C]
27. The French army routs after 20:00, with the "la Garde recule" cry. [A]
28. Wellington signals a general advance about 20:00. [B]
29. Wellington meets Blücher at La Belle Alliance after 20:30. [B]

**Casualty bands**
30. Anglo-allied total casualties at the end of the day fall between 15,000 and 20,000. [A]
31. Prussian total casualties at the end of the day fall between 6,000 and 7,500. [A]
32. French total killed and wounded fall between 24,000 and 30,000. [A]
33. French guns lost fall between 180 and 230 (220 cited). [B]
34. No Allied square is broken by cavalry alone. [A]
35. Allied artillery casualties are lower than French due to reverse-slope protection. [C]

**Strength**
36. French starting strength falls between 72,000 and 74,500. [A]
37. Allied starting strength falls between 68,000 and 74,326. [B]
38. Prussian strength on the field at the end of the day is about 50,000 (not all engaged at once). [B]

---

## 8. Open Items for the Simulator Team

- Obtain Siborne's *Waterloo Letters* and the Adkin companion to verify Allied unit positions and the Picton timing.
- Obtain a survey or GIS for Hougoumont, La Haye Sainte, and the ridge spacing. All metre figures in Section 3 are unverified.
- Decide whether the sim uses infobox or text strengths for Wellington and the French (see Section 2.1).
- Resolve the Zieten arrival time (18:00 vs. 19:00) and the La Haye Sainte fall time before locking checkpoints 18 and 24.
- Decide whether the IV Corps (Gérard/Wavre) diversion is in scope.
