# American Revolution: asymmetric battle research for the simulator

Scope: Cowpens (17 Jan 1781) in detail, plus Bunker Hill (17 Jun 1775) and Freeman's Farm / First Saratoga (19 Sep 1777). Compiled 2026-11-29 from web fetches of NPS, Battlefields.org and Wikipedia, plus search snippets and background knowledge. Anything not traced to a fetched page is marked **[memory]** or **[unverified]**. Numbers are as reported by sources; where sources conflict, both values are given.

Units: distances are given in the units the sources use, with metric conversions in parentheses. 1 yd = 0.9144 m; 1 mi = 1.609 km.

---

## 0. Source reliability: summary

| Source | Type | Reliability notes |
|---|---|---|
| Lawrence E. Babits, *A Devil of a Whipping: The Battle of Cowpens* (UNC Press, 1998) | Scholarly monograph | Primary reference for Cowpens OOB, strengths and casualties. Revises earlier counts (e.g. American strength ~1,900 vs Morgan's ~800). Publisher page: https://uncpress.org/book/9780807849262/a-devil-of-a-whipping. Full OOB tables not reachable in my fetches; figures below are taken from the NPS/Wikipedia summary of Babits. |
| Babits & Howard, *Long, Obstinate, and Bloody* (2009) | Scholarly | Cited by NPS for Cowpens sequence; pp. 188-189 cited. Not directly read. |
| Daniel Morgan, official report (Jan 1781) | Primary, self-serving | Gives ~800 American strength and 73 casualties (Babits says the 73 counts only Continental troops). Use as a bias check, not as ground truth. |
| Banastre Tarleton, *A History of the Campaigns of 1780 and 1781* (1787) | Primary, self-serving | Defends his conduct; says his horse was shot under him and that his men were brought under control. Omits the Washington duel. Treat casualty and intent claims with caution. |
| Richard Ketchum, *Saratoga: Turning Point of America's Revolutionary War* (1997) | Popular-scholarly | Named as the main Saratoga source in Battlefields.org bibliography. Specific passages on Freeman's Farm not verified in this pass. |
| Kevin Weddle, *The Compleat Victory* (2017) | Scholarly | Named as further reading for Saratoga; not read. |
| Philbrick (named in brief) | n/a | No Philbrick source located for these battles in this pass. Do not attribute claims to him without checking. |
| NPS Cowpens article | Official, secondary | https://www.nps.gov/articles/000/battle-of-cowpens.htm. Good sequence and terrain; draws on Babits. |
| Wikipedia, Battle of Cowpens | Tertiary | https://en.wikipedia.org/wiki/Battle_of_Cowpens. Useful for infobox numbers; cites Babits. |
| Battlefields.org (Cowpens, Freeman's Farm, Bunker Hill) | Secondary, advocacy-funded | https://www.battlefields.org/learn/articles/battle-freemans-farm-september-19-1777 ; https://www.battlefields.org/learn/maps/bunker-hill-june-17-1775. Short on numbers; cites no sources for casualty figures. |
| NPS Bunker Hill article | Official, secondary | https://www.nps.gov/articles/000/the-battle-of-bunker-hill.htm. Not fetched in detail. |
| allthingsliberty.com (2025) | Popular | https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/. Title frames the "fortunate volley" debate; not read in full. |

Reliability ranking for simulator calibration: Babits > NPS (which relies on Babits) > Morgan/Tarleton reports (bias-checked) > Wikipedia/Battlefields summaries.

---

## 1. Battle of Cowpens, 17 January 1781

### 1.1 Context
Brig. Gen. Daniel Morgan commanded a light detachment in the Carolina backcountry. Lt. Col. Banastre Tarleton pursued it with a mobile British force. Morgan had crossed the flooded Broad River behind him, which removed any retreat and committed him to a decisive fight. He chose the open ground at Cowpens deliberately (NPS).

### 1.2 Order of battle

**American (Morgan), per Babits as summarised by NPS / Wikipedia**
- Continental infantry: Howard's battalion, Lt. Col. John Eager Howard, ~300 men (Maryland, Delaware, Virginia lines). Quality: high; veteran, drilled, bayonet-capable.
- State infantry: ~150 men in state companies (Virginia, South Carolina, North Carolina). Quality: moderate.
- Militia infantry: ~1,255-1,280 men:
  - Pickens's SC brigade, ~730
  - McDowell's NC battalion, 260-285
  - Triplett's Virginia battalion, ~160
  - Campbell's Virginia companies, ~50
  - Cunningham's Georgia companies, ~55
  Quality: low-to-moderate, but with a high proportion of rifle-armed frontiersmen. Several militia had served at Kings Mountain (Oct 1780), so combat experience was not zero.
- Dragoons: 82 Continental light dragoons under Lt. Col. William Washington; ~55 state dragoons; ~45 militia dragoons.
- Sharpshooter screen: the NPS describes a forward skirmish line of picked marksmen hidden behind trees. Babits's OOB does not give a separate sharpshooter unit; they were drawn from the militia and state companies [unverified composition]. Simulator should model them as a sub-set of rifle-armed militia with superior aimed fire.
- Stated strength: Babits ~1,887-1,912. Morgan's report ~800. Buchanan est. 800-1,000. Wikipedia infobox 1,887-1,912. **Use Babits.**

**British (Tarleton), per Babits**
- British Legion: ~250 dragoons and ~200 light infantry (mixed British and Loyalist).
- 17th Light Dragoons: one 50-man troop.
- Royal Artillery: 24 men with two 3-pounder guns.
- 7th Regiment of Foot: 177 men.
- 16th Regiment of Foot: light company, 42.
- 71st Regiment of Foot (Fraser's Highlanders): 334 men under Maj. Arthur MacArthur. Quality: high; veteran, regular bayonet doctrine.
- Prince of Wales' American Regiment: light company, 31.
- Loyalist guides: ~50.
- Stated total: ~1,150 (Babits). Breakdown: ~300 cavalry; 553 British regulars; 231 Loyalist regulars; 24 artillery; 50 irregulars. About 481 of 1,158 were Loyalists (per the fetched summary). Quality: the regulars were the most experienced force in the southern theatre; the Legion was aggressive but hard to control.

**Fatigue (critical for simulation)**
- Tarleton's men were roused about 02:00 and marched again around 03:00 rather than camp (Babits, via NPS fetch). The British had marched all night after a long pursuit, so they arrived fatigued and their formations were less controlled.
- Morgan's men camped overnight in a swale between two small hills; Pickens arrived that night (16 Jan, after nightfall).

### 1.3 Terrain

- Field: an open, park-like pasture about **500 yd (~457 m)** long and roughly as wide, with scattered trees, no undergrowth, and grazed by cattle. (NPS)
- Centre: a low hill where the Continentals were placed. (NPS / Babits summary.) The NPS text gives no height in metres or feet.
- Morgan's line spacing: front (sharpshooters) to militia about **150 yd (~137 m)**; militia to Continentals about **150 yd (~137 m)**. (NPS.) Note: the original brief's "~150 m" is about 10 m too large. Use 150 yd.
- Flanks: ravine protecting the American right; creek protecting the left (Babits summary via fetch).
- Rear: Broad River flooded, **~6 mi (~9.7 km)** behind the position. No safe retreat. The NPS text does not say the river is "at the back" in a strict geometric sense; it is a distant rear barrier for escape purposes.
- Washington's pursuit ran about **16 mi (~26 km)** (Babits, via fetch).
- Dawn 17 Jan 1781 was clear and bitterly cold (NPS).

### 1.4 Lines and deployment
1. **Forward skirmish line**: marksmen behind trees, aimed at dragoons and officers.
2. **Second line (militia, ~150 yd back)**: Pickens's militia, told to fire two volleys and then withdraw.
3. **Third line (Continentals, ~150 yd further back, on the low hill)**: Howard's battalion, with state infantry and the flank units. Dragoons held in reserve behind the Continental line.

Tarleton's line stretched across the meadow: artillery in centre, cavalry on the flanks (about 50 dragoons per flank), 71st in reserve. (NPS.)

### 1.5 Minute-level timeline

Sources give no clock times for most of the fight. The battle is described as lasting "less than an hour" (NPS/Babits). Relative timings below are reconstructed; absolute clock values are approximate and should be treated as ±10 min.

| T (approx.) | Event | Source / confidence |
|---|---|---|
| 02:00 | Tarleton rouses his men. | Babits via NPS. High. |
| 03:00 | British march resumes. | Babits via NPS. High. |
| ~07:00 (dawn, sunrise ~07:20 [memory]) | British vanguard comes into contact; dragoons press the skirmish line. | NPS, moderate. |
| T+0 | Skirmish line fires aimed shots at dragoons/officers, then withdraws 150+ yd to the militia line. | NPS. Aimed-fire count: source says "fired at officers"; the "2 shots" figure in the brief is not confirmed. |
| T+5 | Tarleton orders infantry advance and cavalry pursuit of the skirmishers. | NPS, Babits. |
| T+5-10 | Militia fire two volleys as the British approach, then retire behind the Continentals. | NPS. High. |
| T+10 | Tarleton's dragoons pursue retiring militia; militia fight them off with rifles and trees. | NPS. High. |
| T+12 | Washington's cavalry charges into the scattered dragoons; ~18 British lost in this clash (Babits). | NPS. Moderate-high. |
| T+15-30 | Infantry exchange volleys on both fronts. Morgan rallies the militia ("form, form, my brave fellows!"). | NPS. High. |
| T+25 | 71st Highlanders advance against the American right. | NPS. High. |
| T+30 (~07:45 by one fetched summary) | Howard orders his right to face right to meet a flanking threat. The order is misunderstood as a retreat; companies on that flank (Virginia militia) withdraw. Morgan confirms the line is intact. | NPS / summary. The brief said "Continental line misinterprets order". Per sources the misheard order went to the **militia on the right of the Continental line**, not to the Continentals themselves. Flag. |
| T+31 | Morgan orders the retreating units to turn and fire in unison. The volley hits British troops who have advanced in disorder, at close range. The source says Tarleton's men were "within about 30 yards" (~27 m) during the counter-action. | NPS/summary. The brief's "~30 m" is consistent with ~30 yd, not 30 m; note the unit difference. |
| T+32 | Continentals bayonet-charge; Pickens's militia and Washington's cavalry strike the British flanks and rear (double envelopment). | NPS. High on sequence, low on precise minute. |
| T+35-40 | British infantry break and surrender en masse. 71st Highlanders and Legion infantry hit by envelopment. | NPS. High. |
| T+~50-60 | Tarleton escapes with a handful of cavalry. Washington nearly killed in a hand-to-hand fight with Tarleton and two officers; saved by his bugler shooting one officer. Washington later pursued Tarleton ~16 mi. | NPS / Babits. Moderate. The bugler episode is traditional; treat as anecdote. |
| ~T+60 | Battle over. | NPS: "less than an hour". High. |

Simulator note: the morale-break cascade is the critical event. The Continental/militia volley plus bayonet charge plus cavalry envelopment should cause a rapid surrender (~10-15 min) once the 71st flank is hit.

### 1.6 Period mechanics to model

1. **Militia fragility and planned withdrawal.** Morgan's militia were not expected to hold. Their two-volley-and-withdraw order was part of the plan, and the planned withdrawal was itself a mechanic. Model: militia should break or retire after a fixed number of volleys or on a leader order, not by morale only. Fatigued dragoons pursuing them were then exposed to Continental fire and flank cavalry.
2. **Rifles vs musket.** The rifles (sharpshooters and some militia) gave aimed fire at longer range and killed officers. They were slow to reload (roughly 1 round per 60-90 s in the field [memory]) and had no bayonet. Model accordingly: high single-shot lethality at range, low rate, no melee.
3. **Targeting officers.** Morgan's skirmish line deliberately aimed at dragoon and infantry officers. Leader casualties should degrade formation cohesion. (Source for officer targeting: NPS; the brief's "2 shots" count is unverified.)
4. **British bayonet doctrine and Tarleton's aggression.** British regular doctrine favoured the bayonet charge and volley-then-charge. Tarleton attacked piecemeal and ahead of his infantry, an aggressive style that the source tradition attributes to him. Model: British attack tempo should be high; the 71st advance should be forced in a single line.
5. **Fatigue from forced marching.** British troops had been awake and marching since 02:00-03:00 and fought after roughly 4-5 h of disturbed rest. Model a fatigue penalty on cohesion and fire rate for the British side; the Americans were rested overnight.
6. **Fieldworks and rail fences.** Cowpens had no fieldworks; the only obstacles were trees, the ravine on the right, and the creek on the left. Sharpshooters used tree cover. Treat trees as partial cover.
7. **Irregular skirmishing in open woods.** The NPS describes open park-like ground with scattered trees, not dense forest. Skirmish cover is partial.
8. **Misinterpreted order producing beneficial withdrawal.** The Howard flank order was misheard as retreat; the men who withdrew then turned and fired at close range. The simulator should allow a withdrawal that results in a more concentrated volley; this is the decisive mechanic in the battle.

### 1.7 Casualties

| Side | Source | Killed | Wounded | Captured / missing | Total | Notes |
|---|---|---|---|---|---|---|
| American | Babits / NPS / Wikipedia | 25 | 124 | - | 149 | Wikipedia and SC Encyclopedia agree. |
| American | Morgan's report | - | - | - | 73 | Babits says this counts Continentals only. |
| American | Babits, names identified | - | - | - | 128 (by name) | Babits pp. 150-152. |
| American | NC records | - | - | - | 68 Continental + 80 militia = 148 | Babits pp. 150-152. |
| American | EBSCO | - | - | - | ~70 | Outlier. |
| British | Babits / Wikipedia | 110 | 229 | 629 | 968 | Wikipedia infobox. |
| British | Battlefields.org | - | - | - | ~868 | Estimate. |
| British | SC Encyclopedia | - | - | - | ~800 | Estimate. |
| British | EBSCO | - | - | - | ~900 | Estimate. |
| British | Morgan took | - | - | 712 prisoners (200 wounded) | 712 | Babits / Buchanan, per NPS fetch. Conflicts with 629 captured in row above. |
| British | Guns | - | - | 2 guns | - | Babits p. 142. |

Reliable range: British total 800-970; American total 73-149 depending on whether militia are counted. Use American 149 (Babits/Wikipedia) and British 968 (Babits) as the calibration target, with a ±10% band. Flag the 629 vs 712 prisoner conflict.

---

## 2. Battle of Bunker Hill (Breed's Hill), 17 June 1775

### 2.1 Sources and reliability
- Battlefields.org map page: https://www.battlefields.org/learn/maps/bunker-hill-june-17-1775. Narrative only; no unit OOB; casualty figures uncited.
- NPS: https://www.nps.gov/articles/000/the-battle-of-bunker-hill.htm (not fetched in detail).
- Britannica, Wikipedia, New World Encyclopedia: derivative.
- Specialist sources: Nafziger's order of battle (Center of Military History); Charles Bahne; Richard Frothingham's 1851 history; Thomas Fleming's narrative. Not reached in this pass. **OOB for Bunker Hill is the largest gap in this file.**

### 2.2 Order of battle (sourced)
- American: under Artemas Ward (overall); on the field under William Prescott (~1,200 at redoubt, per one summary); Stark's New Hampshire men on the left; militia from Connecticut, New Hampshire, Rhode Island, and the future Vermont. Total engaged ~2,400 (Wikipedia infobox, per search snippet). **Quality: militia; powder and bayonet shortage.** Most muskets had no bayonets (New World Encyclopedia snippet).
- British: Regulars and grenadiers landed at lower Charlestown; a flanking column of 11 companies of light infantry; William Howe led the assault. Total engaged 3,000+ (infobox snippet). **Quality: high; regular drill, some grenadier-quality units.** Some estimates in the literature are ~2,200 in the attacking force [memory, unverified].

### 2.3 Terrain (sourced and memory)
- Charlestown Peninsula, bordered by the Mystic and Charles Rivers. British reached it only by amphibious landing (Battlefields.org).
- Breed's Hill is closer to the British and about **40 ft (~12 m) lower** than Bunker Hill (Battlefields.org).
- Americans fortified Breed's Hill first, then extended to Bunker Hill. Stark's split-rail fence on the left covered the exposed south bank of the Mystic.
- Main redoubt on top of the hill. **Dimensions: not in the fetched sources. [unverified]** Do not hard-code until checked against Frothingham or a primary redoubt survey.
- Distances between the landing beach and the redoubt: not in the sources; **open item**.

### 2.4 Assault phases (sourced; times not given)
1. **First assault**: flanking column of light infantry stopped while moving along the narrow beach.
2. **Second assault**: simultaneous attack on the rail-fence position and frontal assault on the redoubt. Repulsed.
3. **Third assault**: British assault on the fortifications atop Breed's Hill succeeded after the defenders ran out of ammunition (Battlefields.org; NPS per search snippet).

Times: landing on a "sultry afternoon" (Battlefields.org). Assault interval: not given. **[unverified]** Commonly ~15-30 min between assaults; treat as a range.

### 2.5 Ammunition and period mechanics
- Powder and ball shortage was decisive. Americans had ~1 round or less per man in the redoubt at the third assault [memory; not confirmed in fetched text; the fetch says only "lack of ammunition on American side"].
- Most American muskets had no bayonets; the final phase was close combat with clubbed muskets and bayonet-less weapons (New World Encyclopedia snippet).
- Model: ammunition as a hard depletion resource; no melee capability for militia; British grenadiers and light infantry bayonet-capable.

### 2.6 Casualties
| Side | Killed | Wounded | Captured | Total | Source |
|---|---|---|---|---|---|
| American | 115 | 305 | 30 | 450 | Battlefields.org (estimate, uncited) |
| British | 226 | 828 | - | 1,054 | Battlefields.org (estimate, uncited) |
| Total | | | | 1,532 (per fetched summary) | |

British losses were ~one-third of the force engaged (Battlefields.org). **Uncertainty: high.** The British figure is the most cited value and is consistent across search snippets (1,054). The American figure is consistent (450). Use with ±10%.

---

## 3. Battle of Freeman's Farm (First Saratoga), 19 September 1777

### 3.1 Sources and reliability
- Battlefields.org article: https://www.battlefields.org/learn/articles/battle-freemans-farm-september-19-1777. Narrative only; cites no sources for casualty figures; bibliography lists Ketchum and Weddle.
- Battlefields.org map: https://www.battlefields.org/learn/maps/saratoga-freemans-farm-september-19-1777 (not fetched).
- NPS Freeman's Farm place page: https://www.nps.gov/places/freeman-s-farm-6-john-freeman-farm-balcarres-redoubt-continued.htm (search snippet only).
- Ketchum (1997) and Weddle (2017) are the principal modern sources; neither was read in full. Specific claims about Morgan's officer targeting are not confirmed from Ketchum in this pass.
- Philbrick: no source located. Do not attribute.

### 3.2 Order of battle (sourced)
- British: Burgoyne's army in three columns on 19 Sep. Centre: Gen. James Inglis Hamilton's brigade including the 62nd Regiment of Foot. Right: Gen. Simon Fraser's brigade. Left: ~700 mostly German troops under Baron von Riedesel.
- American: Gates's army ~7,000 on Bemis Heights. Benedict Arnold led ~2,000 on the left, including Morgan's riflemen and New York Continentals. Poor's New Hampshire brigade reinforced Morgan.
- Unit strengths beyond these: not in fetched sources. **Open item.**

### 3.3 Terrain
- Clearing on John Freeman's farm, with woods around it where Americans were concealed. Fighting centred on the south end of the farm.
- British army ~4 mi (~6.4 km) north of the American line on 18 Sep.
- British later fortified the farm, ~1.5 mi (~2.4 km) from Bemis Heights.
- The Battlefields article mentions no cabin. (The brief said "the cabin" with an officer-kill event: the cabin is in other sources; not confirmed here.)

### 3.4 Sequence (sourced)
- Morning 19 Sep: Burgoyne's three columns advance south. Arnold presses Gates to move; Gates agrees.
- Early afternoon: Morgan's corps fires into British scouts and charges. Hamilton's brigade (incl. 62nd) drives Morgan's men back to the south end of the farm.
- Afternoon: heavy firefight. The 62nd's commander Lt. Col. John Anstruther orders four bayonet charges into the woods; each time the Americans fall back, reform and return.
- Around 15:00: fighting along Arnold's whole line; Fraser engages New York Continentals on the American left.
- Sunset: Riedesel ordered to attack the American right; marches ~700 men. Dusk: Gates refuses Arnold's request for reinforcements. Riedesel fires into the American right; Arnold's men withdraw as darkness falls.

### 3.5 Riflemen and officer targeting
- Battlefields: American riflemen concealed in woods caused heavy British losses; artillery came up and was picked off by riflemen; cannon rounds mostly hit trees rather than Arnold's men.
- Search snippets (not fetched): "Morgan's men picked off every officer in Burgoyne's advance guard" and "virtually every officer in the advance company". Attributed to unspecified popular accounts. **Treat as anecdote; the fetched Battlefields text implies officer targeting but does not quantify it.**
- The riflemen overreached: after the initial success they pushed forward and were driven back south of the farm and scattered; then regrouped in the woods and resumed fire on officers and artillerymen (search snippets).
- Simulator mechanic: rifle-armed skirmishers in woods; target priority = officers and artillery crews; overreach leads to counter-attack and rout.

### 3.6 Casualties (conflicting)
- Battlefields article text: nearly 600 British killed/wounded/captured; more than 300 Americans; the 62nd lost 210 men (more than half its strength).
- Battlefields "Battle Facts" sidebar: total 1,465 (330 American, 1,135 British). **Conflicts with the text's ~600 British.** Unexplained.
- Search snippet (source not identified): 319 total (8 officers + 57 men killed; 21 officers + 197 men wounded; 36 missing). Note the snippet calls the figures uncertain.
- Simulator target: American 300-330; British 319-600 (text) or 1,135 (sidebar). **The British figure is unresolved; do not calibrate to the sidebar number without checking Ketchum or Weddle.**

---

## 4. Consolidated casualty table (calibration)

| Battle | Side | Killed | Wounded | Captured/missing | Total | Confidence |
|---|---|---|---|---|---|---|
| Cowpens | American | 25 | 124 | - | 149 | High (Babits) |
| Cowpens | British | 110 | 229 | 629 (712 per Morgan) | 968 | Moderate (Babits; prisoner count conflicts) |
| Bunker Hill | American | 115 | 305 | 30 | 450 | Moderate (Battlefields, uncited) |
| Bunker Hill | British | 226 | 828 | - | 1,054 | Moderate |
| Freeman's Farm | American | - | - | - | 300-330 | Low-moderate |
| Freeman's Farm | British | - | - | - | 319 or ~600 or 1,135 | Low (sources conflict) |

---

## 5. Validation checkpoints

Format: assertion, time window (relative to first contact or battle start), tolerance. These are meant to be measurable in the simulator. Cowpens checkpoints use T0 = first contact with the skirmish line.

### 5.1 Cowpens (17 Jan 1781)

- CP-C1: At T0-300 to T0 min, British march has run continuously from 03:00; British fatigue modifier active. (Source: NPS/Babits.)
- CP-C2: Skirmish line fires aimed volleys at officers/dragoons between T0 and T0+5 min, then retires ≥137 m (150 yd) to militia line. Tolerance: retire distance ±10%.
- CP-C3: Militia line fires exactly two volleys between T0+5 and T0+10 min, then withdraws behind Continental line. Tolerance: 2 volleys, withdrawal starts ≤T0+12 min.
- CP-C4: British dragoons pursue militia from T0+10 to T0+12 min; Washington's cavalry charges at T0+12 ±2 min; British dragoon losses ≥18 in this clash (Babits).
- CP-C5: 71st Highlanders advance on American right at T0+20 to T0+30 min.
- CP-C6: Howard's flank order misunderstood at T0+28 to T0+32 min; the withdrawing companies turn and fire at T0+31 min at ≤30 yd (27 m).
- CP-C7: Continental bayonet charge begins ≤T0+33 min; double envelopment by Washington and Pickens complete by T0+40 min.
- CP-C8: British infantry surrender en masse between T0+35 and T0+45 min; battle ends ≤T0+60 min ("less than an hour", NPS).
- CP-C9: American final casualties 149 ±15 (25 killed, 124 wounded). British total casualties 968 ±100; 2 guns captured.
- CP-C10: American strength at start 1,887-1,912 (Babits); British strength ~1,150.
- CP-C11: Tarleton escapes with a small cavalry group at ≤T0+55 min; Washington pursues ~26 km (16 mi).

### 5.2 Bunker Hill (17 Jun 1775)
- CP-B1: British landing in lower Charlestown on a sultry afternoon; no fire before landing.
- CP-B2: First assault (light infantry flank column) is repulsed on the narrow beach.
- CP-B3: Second assault (rail fence + frontal redoubt) is repulsed; British casualties ≥ one-third of engaged.
- CP-B4: Third assault succeeds after American ammunition is exhausted; assault begins after a documented ammunition shortage (no quantity given; treat as exhaustion).
- CP-B5: Breed's Hill is ~12 m (40 ft) lower than Bunker Hill (Battlefields.org), and it sits closer to the British landing. Do not assert a height above the British approach; not in sources.
- CP-B6: American total 450 (115 KIA, 305 WIA, 30 captured); British total 1,054 (226 KIA, 828 WIA). Tolerance ±10%.
- CP-B7: Total engaged ~2,400 American and 3,000+ British (Wikipedia infobox, search snippet). Tolerance ±15%.

### 5.3 Freeman's Farm (19 Sep 1777)
- CP-F1: Morgan's riflemen fire into British scouts early afternoon, then charge.
- CP-F2: Hamilton's brigade (incl. 62nd) drives Morgan back to the south end of the farm.
- CP-F3: 62nd Regiment conducts four bayonet charges into the woods; each met by reformation and counter-fire.
- CP-F4: British artillery crews and officers are preferentially hit by riflemen (qualitative; no numbers in fetched sources).
- CP-F5: Fighting along Arnold's line by ~15:00; Riedesel's ~700 attack on the American right at dusk.
- CP-F6: American casualties 300-330 (all causes); British 319 or ~600 (text) or 1,135 (sidebar). **Unresolved; do not use as a pass/fail assertion until sources conflict is fixed.**
- CP-F7: Gates's army ~7,000 on Bemis Heights; Arnold ~2,000 on the left.

---

## 6. Open items and flagged uncertainties

1. Cowpens sharpshooter composition is not in the sources; modelled as militia riflemen.
2. Cowpens timeline is relative; clock times are approximate (±10 min).
3. Brief's "Continental line misinterprets order": sources say the misheard order went to the militia on the right (Virginia militia) of the Continental line. Confirm against Babits.
4. Brief's "~30 m": source says ~30 yd (~27 m).
5. Brief's "150 m" line spacing: source says 150 yd (~137 m).
6. Brief's "2 shots aimed at officers": not confirmed; source says "aimed fire" without a count.
7. Cowpens British prisoners: 629 (Babits infobox) vs 712 (Morgan per NPS fetch). Flag.
8. Bunker Hill OOB: no unit-level data obtained. Needs Nafziger / Frothingham.
9. Bunker Hill redoubt dimensions and assault times: not obtained.
10. Freeman's Farm casualties: three conflicting sets (319; ~600; 1,135). Sidebar 1,135 vs text ~600 unexplained.
11. Freeman's Farm cabin and officer-kill anecdotes: from search snippets only.
12. Ketchum, Weddle, Babits OOB tables not directly read.
13. Philbrick: no source located for any of these battles.
14. The brief's "Washington's dragoons" and "Tarleton's British Legion" are both verified as units in Babits's OOB.

**Citations used:**
- https://www.nps.gov/articles/000/battle-of-cowpens.htm
- https://en.wikipedia.org/wiki/Battle_of_Cowpens
- https://uncpress.org/book/9780807849262/a-devil-of-a-whipping
- https://www.battlefields.org/learn/maps/bunker-hill-june-17-1775
- https://www.nps.gov/articles/000/the-battle-of-bunker-hill.htm
- https://www.battlefields.org/learn/articles/battle-freemans-farm-september-19-1777
- https://www.battlefields.org/learn/maps/saratoga-freemans-farm-september-19-1777
- https://www.nps.gov/places/freeman-s-farm-6-john-freeman-farm-balcarres-redoubt-continued.htm
- https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/
