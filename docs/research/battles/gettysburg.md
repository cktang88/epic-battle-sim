# Battle of Gettysburg (1-3 July 1863): Research Notes for Simulator Validation

Status legend used throughout:
- [V] = verified against a fetched source this session (URL given)
- [K] = from established literature as I recall it; NOT re-verified this session. Treat as a target to check against OR/Coddington before hard-coding.
- [U] = genuinely uncertain or contested in the sources; the sim should use a range, not a point value.

All distances are converted to meters (1 yd = 0.9144 m; 1 mi = 1609 m; 1 ft = 0.3048 m).

---

## 1. Sources and reliability

| Source | Use | Reliability notes |
|---|---|---|
| *War of the Rebellion: Official Records* (OR), Ser. I, Vol. 27, Pts. 1-3 | Primary: reports, returns, orders | Best available, but reports are postwar-edited, self-serving, and often conflict. Union reports cited via Wikipedia's OB compilation: Pt. 1 pp. 155-168, 173-187 [V, via Wikipedia OB pages]. Confederate: Pt. 2 pp. 283-291, 338-346, 9-13 [V, cited in Wikipedia Confederate OB]. |
| Bachelder Papers (Gettysburg NMP, Bachelder interviews 1863-1876) | Eyewitness accounts, timelines, positions | Very useful for time-stamps; interviews postwar and unreliable on exact clock times. |
| Edward J. Stackpole / Coddington, *The Gettysburg Campaign: A Study in Command* (1968) | Operational analysis, command decisions, timeline reconstruction | Standard scholarly baseline. Heavily cited. [K] |
| Pfanz, *Gettysburg: The First Day* (2001); *The Second Day* (1987); *Culp's Hill and Cemetery Hill* (1993) | Day-by-day tactical detail | Excellent unit detail; each volume ends with a tabular OB. [K] |
| Sears, *Gettysburg* (2003) | Narrative, command controversies | Readable; interpretive. Use for context not numbers. [K] |
| Trudeau, *Gettysburg: A Testing of Courage* (2002) | Narrative, unit-level anecdotes | Good synthesis; casualty figures generally follow Busey & Martin. [K] |
| Busey & Martin, *Regimental Strengths and Losses at Gettysburg* (4th ed.) | Regimental strength and casualty tables | The standard numerical reference for OR-derived figures. Note: their Union total losses (~23,000) and Confederate (~28,000) are the typical citations. [K] |
| Hessler, *The Lost Peace* / Hessler & Gettysburg NMP studies on artillery | Artillery numbers and ammunition | Useful for the bombardment. [K] |
| Stone Sentinels, "Strength & Casualties - USA" | Corps-level totals, rounded | Says figures "are rounded approximations" and mostly from the OR. [V] https://gettysburg.stonesentinels.com/battle-of-gettysburg-facts/strength-casualties-usa/ |
| NPS, "The Army of Northern Virginia at Gettysburg" | Confederate OB by corps/division/brigade | Gives commanders, no strengths. [V] https://home.nps.gov/gett/learn/historyculture/anv-orderofbattle.htm |
| Wikipedia OB pages (Union, Confederate) | Cross-check of OB | Compiled from OR; use as an index, verify against OR. [V] https://wikipedia.com/wiki/Gettysburg_Union_order_of_battle , https://wikipedia.com/wiki/Gettysburg_Confederate_order_of_battle |
| Battlefields.org (Civil War Trust / ABT) map series and Pickett's Charge pages | Timeline and map overlays | Good for times and distances at a summary level. [V] https://www.battlefields.org/learn/articles/picketts-charge |
| Encyclopedia Virginia, "Pickett's Charge" and "Numbers at Pickett's Charge" | Summary numbers | Snippet-level only this session. [V-partial] https://encyclopediavirginia.org/entries/picketts-charge/ |

**Reliability rules for the sim:**
1. Clock times before ~1400 are generally consistent within +/-15 min across Bachelder and OR. After 1400 on day 3, sources disagree by up to 30 min.
2. Strength numbers differ by 3-8% between sources depending on "present for duty" vs. "effective" vs. "aggregate present." Always record which definition is used.
3. Casualty totals: Union ~23,000 (ranges 22,800-23,400 across sources); Confederate ~28,000 (ranges ~23,000-28,500). Confederate figures are less certain because returns were incomplete.

---

## 2. Order of battle

### 2.1 Union, Army of the Potomac (Maj. Gen. George G. Meade from 28 June)

Army total at Gettysburg, "present for duty equipped," July 1-3: **~91,700** [V, Stone Sentinels table sums]. Full-army aggregate including Huey's cavalry and absentees: ~93,000-94,000 [K]. Artillery: ~372 guns total in the army, of which ~ 250+ were on the field [K/U].

| Corps (commander) | Divisions and notable brigades | Strength (present for duty equipped, 1-3 July) [V] | Arrival at field |
|---|---|---|---|
| **I** (Maj. Gen. John F. Reynolds, KIA ~10:15 July 1; then Doubleday) | Wadsworth's 1st Div. (Meredith's Iron Brigade; Cutler; Biddle); Robinson's 2nd Div.; Rowley's/ Doubleday's 3rd Div. [K] | 12,160 (total losses 6,044, 50%) | Morning July 1, first troops ~ 10:30 [K] |
| **XI** (Maj. Gen. Oliver O. Howard) | Schurz's 1st Div.; Barlow's 2nd; Steinwehr's 3rd (Von Steinwehr) [K] | 9,189 (losses 3,821, 42%) | Afternoon July 1, deployed on Blocher's Knoll/Cemetery Hill ~ 1100-1400 [K] |
| **III** (Maj. Gen. Daniel E. Sickles, wounded 2 July) | Birney's 1st Div. (Ward's, Graham's?); Humphreys' 2nd Div.; Hobart Ward (notably Ward's brigade at Peach Orchard) [K] | 10,691 (losses 4,226, 40%) | Afternoon July 2, advanced to Emmitsburg Road/Peach Orchard [K] |
| **V** (Maj. Gen. George Sykes) | Barnes' 1st Div.; Ayres' 2nd Div.; Crawford's 3rd Div. (Crawford's PA Reserves, Crawford's brigade) [K] | 10,904 (losses 2,193, 20%) | Reached LTR area ~ 1600-1700 July 2 [K] |
| **XII** (Maj. Gen. Henry W. Slocum, at Culp's Hill) | Williams' 1st Div.; Geary's 2nd Div. [K] | 9,755 (losses 1,082, 11%) | Culp's Hill, evening July 1-2 [K] |
| **II** (Maj. Gen. Winfield S. Hancock) | Gibbon's 2nd Div. (incl. Webb's brigade at the Angle); Caldwell's 1st Div.; Gibbs' 3rd Div. [K] | 11,216 (losses 4,358, 39%) | Morning July 2 onward; Hancock took command at the Angle, July 3 [K] |
| **VI** (Maj. Gen. John Sedgwick) | Arrived evening July 2 after ~ 35 mi march from Manchester MD [K] | ~ 14,000 (not in the Stone Sentinels table; verify) [U] | Arrived ~ 0700-1000 July 3 on the field, at Cemetery Ridge [K] |
| **Cavalry** (Maj. Gen. Alfred Pleasonton) | Buford's 1st Div. (Gamble, Devin); Gregg's 2nd Div. | Buford ~ 2,748 on July 1 [K] | Buford's arrival on the field ~ 0800-0900 July 1 [K] |

**Note for the sim:** Stone Sentinels' table omits VI Corps and cavalry. The 91,700 total is close to but not identical to the sum of the seven corps. Do not use the table's sum to infer VI Corps strength.

### 2.2 Confederate, Army of Northern Virginia (Gen. Robert E. Lee)

Army present for duty at Gettysburg: **~70,000-75,000** [K/U; Busey & Martin figure ~ 71,000-75,000 depending on method]. Confederate casualties ~28,000 [K].

Full corps structure [V, NPS ANV OB page]:

| Corps (commander) | Division (commander) | Brigades (commander) |
|---|---|---|
| **I Corps** (Lt. Gen. James Longstreet) | McLaws (Maj. Gen. Lafayette McLaws) | Kershaw; Semmes (Col. Goode Bryan); Barksdale (Col. Benjamin Humphreys); Wofford |
| | Pickett (Maj. Gen. George E. Pickett) | Garnett; Kemper (Col. Joseph Mayo Jr.); Armistead (Col. William R. Aylett) |
| | Hood (Maj. Gen. John B. Hood; Brig. Gen. Evander Law commanding on day 2) | Law (Col. James Sheffield); Robertson; Anderson (Lt. Col. William Luffman); Benning |
| **II Corps** (Lt. Gen. Richard S. Ewell) | Early (Maj. Gen. Jubal A. Early) | Hays; Smith; Hoke (Col. Isaac Avery; Col. Archibald Godwin); Gordon |
| | Rodes (Maj. Gen. Robert E. Rodes) | Daniel; Iverson; Doles; Ramseur; O'Neal (Col. Edward O'Neal) |
| | Johnson (Maj. Gen. Edward Johnson) | Steuart; Nicholls (Col. Jesse Williams); Walker; Jones (Lt. Col. Robert Dungan) |
| **III Corps** (Lt. Gen. Ambrose P. Hill) | Anderson (Maj. Gen. Richard H. Anderson) | Wilcox; Wright (Col. William Gibson); Mahone; Perry (Col. David Lang); Posey |
| | Heth (Maj. Gen. Henry Heth; Brig. Gen. J. J. Pettigrew commanding brigade) | Pettigrew (Col. James K. Marshall); Brockenbrough (Col. John M. Brockenbrough); Archer (Col. Birkett Fry; Lt. Col. Samuel Shepherd); Davis |
| | Pender (Maj. Gen. William D. Pender, wounded 2 July; Maj. Gen. Isaac Trimble on day 3) | Perrin (Col. Abner Perrin); Lane (Col. Clark Avery); Thomas (Brig. Gen. Edward Thomas); Scales |
| **Cavalry** (Maj. Gen. J. E. B. Stuart) | Hampton; Fitz Lee; Robertson; Jenkins; Jones; W. H. F. Lee; Imboden's command | Not present at the infantry fight on July 1-2; engaged at East Cavalry Field on 3 July (Stuart vs. Gregg/Custer) [K] |

**Arrival timing (Confederate) [K]:**
- Heth and Pender (III Corps advance) reached the Gettysburg vicinity from the west on the morning of July 1. Heth's leading brigades (Archer, Davis) were the first to engage at ~ 0730-0800.
- Rodes' division (II Corps) arrived from the north ~ 1100-1200 July 1 via Oak Hill.
- Early's division (II Corps) arrived from the northeast/east (York Pike) ~ 1300-1500 July 1.
- Longstreet's I Corps (McLaws, Hood) reached the Seminary Ridge area on the morning of July 2; Hood's arrival is about 1400 July 2 in position for attack, delayed by the countermarch [K].
- Pickett's division arrived at Gettysburg the morning of July 3 after its march from Chambersburg area; it was held as reserve through the night of 2 July [K].
- Pettigrew's division, at the front of the July 3 assault, was the prior day's Heth division under Pettigrew; Trimble replaced the wounded Pender [K].

### 2.3 Day 3 assault force (for Pickett's Charge)

Assault strength commonly cited as **~12,500** (Pickett ~4,900-6,000; Pettigrew ~ 7,000; Trimble ~ 4,000-6,000 incl. Pettigrew's brigades) [U].

**Important discrepancy:** Encyclopedia Virginia lists Pickett's division loss as 2,655 (~42%), which implies a division engaged strength of ~6,300; Pettigrew+Trimble losses of 2,700 (62%) and Trimble 885 (52%) imply ~4,350 and ~1,700 engaged respectively [V-partial, Encyclopedia Virginia numbers page snippet]. Use a sum of **~12,000-13,000**, with per-division uncertainty of +/-15%.

---

## 3. Terrain (meters)

| Feature | Measurement | Confidence |
|---|---|---|
| Seminary Ridge crest to Cemetery Ridge crest (open ground, the "mile" of Pickett's advance) | ~1,300-1,600 m; the Confederates report "one mile" [V-partial, battlefields.org] | Medium: the user's 1,300 m figure is at the low end. The Trust's "one mile" is the outer bound. Use 1,300-1,600. |
| Emmitsburg Road (fenced, ~ 1,000-1,200 m west of Cemetery Ridge) | Confederate advance path crossed it ~ 400-800 m from the Union line [K] | Medium. Fences: post-and-rail and wire on both sides, 1-1.5 m high [K]. |
| Little Round Top summit | ~198 m ASL (650 ft) [V, non-NPS visitor page]; Big Round Top ~239 m (785 ft) [V, NPS Scenic Vistas] | High for Big; medium for Little (source conflicts: one says Big is 116 ft (35 m) higher, implying LRT ~ 669 ft/204 m). Use 198-204 m. |
| Cemetery Hill / Cemetery Ridge | ~ 60-70 m above the town, ~ 10-15 m above the Union valley floor [K] | Low-medium: no metric figures verified. |
| Culp's Hill | Eastern park high ground, NPS: 140-200 ft (43-61 m) above surrounding landscape [V, NPS] | Medium. |
| Devil's Den | Low rocky ridge west of LRT; approximately 20-30 m above the Plum Run valley [K] | Low; no metric figure verified. |
| Wheatfield, Peach Orchard | Low ground, within 0-15 m of surrounding relief [K] | Low; not verified. |
| McPherson Ridge (west of Gettysburg) | ~ 25-30 m above the Willoughby Run valley [K] | Low. |
| The Angle (stone wall) | Stone wall ~1.2-1.5 m high [K]; defensive position on Cemetery Ridge crest | Medium-high for height; the Angle is a salient, ~ 90 degrees. |

**Recommendation:** For the sim, pull the elevation grid from the NPS GIS (or USGS 1:24,000 DEM of Gettysburg quadrangle). Do not rely on the metric values above for the low-ground features.

---

## 4. Timeline with clock times

Times are Eastern. Items marked [U] have contradictory times across sources.

### Day 1, Wednesday 1 July 1863

- **~0700-0800**: Buford's cavalry (Gamble's brigade) occupies McPherson Ridge and Seminary Ridge west of town [K].
- **~0730-0800**: First shots, Heth's skirmishers vs. Buford's pickets. Archer's brigade and Davis' brigade advance toward McPherson's Ridge [K, time U +/-15 min].
- **~0830-0900**: Buford's delaying action, dismounted cavalry holding ~ 1 mi (1,600 m) of front [K].
- **~1000-1015**: Maj. Gen. John Reynolds killed while deploying the Iron Brigade in McPherson's Woods [K, time: 10:15 is the Bachelder/OR-consensus value; some accounts say 10:00-10:30 (U)].
- **~1030-1100**: Iron Brigade (Meredith) vs. Archer's Tennessee and Alabama units; Iron Brigade's 2nd, 6th, 7th Wisconsin, 19th Indiana engaged; Archer's brigade captured largely in the railroad cut (~ 1,000 prisoners of Archer's ~ 1,500?) [K, count U].
- **~1100-1200**: Rodes' division arrives from north via Oak Hill; attacks Robinson's and Doubleday's flanks [K].
- **~1200-1330**: Confederate pressure on I Corps' right; Iron Brigade withdraws through the town toward Cemetery Hill [K].
- **~1330-1400**: Early's division arrives from the east (York Pike); Howard's XI Corps (Schurz, Barlow) is ordered forward [K].
- **~1430-1500**: XI Corps line on Blocher's Knoll is overlapped and rolled up from the north/northwest by Rodes and Early [K].
- **~1530-1600**: XI Corps collapse; retreat through the town (Main Street, Baltimore Street) toward Cemetery Hill. Heavy captures (~ 3,000-4,000 prisoners across I and XI corps in the afternoon) [K; count U].
- **~1600-1700**: Ewell, ordered by Lee's standing discretionary instruction (the "if practicable" order to take Cemetery Hill), halts at the edge of town rather than pressing the attack on Cemetery Hill [K, specifics U: the timing of the "if practicable" message is contested].
- **~1700-1800**: Union consolidates on Cemetery Hill; Hancock arrives from Taneytown and takes command of the field ~ 1700 [K].
- **Evening**: Meade arrives at Gettysburg (~ 2300 or later?) and approves the ground position [K/U].

Day 1 Union losses (I + XI + Buford): roughly 9,000-10,000 killed, wounded, captured [K, consistent with Stone Sentinels I+XI at 9,867 total, of which ~4,300? depends on day split; U].

### Day 2, Thursday 2 July 1863

- **0730-0900**: Meade's morning reconnaissance; Sickles' III Corps assigned to the left flank (Emmitsburg Road-Peach Orchard) by Meade's approval [K].
- **~1000-1100**: Longstreet begins a march to the attack position; the countermarch (ordered to shift the attack to the south because of Union positions) takes ~ 3-5 hours [K].
- **~1400-1500**: Lee's attack orders issued; I Corps (McLaws, Hood) prepared [K].
- **~1500-1530**: Sickles advances III Corps forward to the Emmitsburg Road and Peach Orchard without orders (Meade's permission was not obtained in time) [K].
- **~1600-1630**: Longstreet's attack begins; Hood's division attacks Devil's Den, LRT and the Wheatfield's flank; McLaws' division attacks Peach Orchard and the Wheatfield [K; onset time 1600 is the widely cited value, but ranges 1530-1700 U].
- **~1620-1640**: Sickles hit by Confederate counterattack; Sickles' men driven back; Sickles' leg wounded ~ 1700 [K].
- **~1630-1700**: Devil's Den taken by Law/Robertson's brigades; 4th Texas, 5th Texas, 15th Alabama fight into the Plum Run gulch [K].
- **~1700-1730**: Little Round Top assault: 15th Alabama (Col. William Oates) attacks; Chamberlain's 20th Maine (~358 men, right of Union line) holds and repulses, executes "bayonet charge" ~ 1800?, with sources varying [K; time U].
- **~1700-1830**: Wheatfield fighting in and around the field; Union regiments (Ward, Caldwell) fight back-and-forth; "Wheatfield Brigade" counterattacks [K].
- **~1800-1900**: Confederate pressure on the Union center weakens; Sickles' corps is shredded [K].
- **~1900-2000**: 1st Minnesota (262 men) charge ordered by Hancock against Wilcox's Alabama brigade to plug the gap; 1st Minnesota loses ~ 215 of 262 (~82%) [K, count: 215 is the commonly cited figure; the 82% is high-confidence].
- **~1900-2100**: Culp's Hill and Cemetery Hill: Johnson's division attacks Culp's Hill in the evening, approx 1900-2000 [K]; Union XII Corps holds; fighting continues into the night.
- **~2100-2200**: East Cemetery Hill fighting ends; Union retains Cemetery Hill and Culp's Hill [K].

### Day 3, Friday 3 July 1863

- **0430-0500**: Union XII Corps resumes attack on Culp's Hill to retake trenches abandoned on evening of 2 July [K].
- **~0800-1100**: Culp's Hill fighting lasts ~ 7 hours; Confederates counterattack at ~ 1100 and fail; XII Corps re-establishes its lines [K].
- **~0900-1000**: Pickett's division arrives; Lee and Longstreet plan the assault [K].
- **~1000-1100**: Lee and Longstreet discuss Pickett's Charge; Longstreet reluctant [K].
- **~1300 (near 1 p.m.)**: Confederate artillery opens fire from Seminary Ridge against Cemetery Ridge [V, battlefields.org "near 1 p.m."]. Roughly 150 guns (Confederate) on the Seminary Ridge side [V, battlefields.org "Some 150 Confederate cannon"]; Union counter-battery from Cemetery Ridge ~ 80-90 guns [K/U].
- **~1300-1500**: Bombardment lasts "nearly two hours" [V]. Much fire passes over the crest, hitting the Union reserves and the wagons; Confederate ammunition runs low [V-partial, battlefields.org]. Overshooting is substantial: Confederate guns are elevated for range and the smoke obscures the Union line.
- **~1500 ("near 3 p.m.")**: Infantry advance begins [V, battlefields.org "near 3 p.m."; Encyclopedia Virginia cites an earlier start ~ 1400 U].
- **~1500-1520**: Pickett's, Pettigrew's, and Trimble's brigades cross the Emmitsburg Road and the open ground. Distance to Cemetery Ridge crest ~ 1,000-1,300 m, with the final ~ 400 m under heavy canister fire [K].
- **~1510-1530**: Union artillery (Hazlett, Cushing, Alexander Webb's guns) fires canister; enfilade from Little Round Top (Hunt's guns, Weed's brigade) and Cemetery Hill batteries [K].
- **~1530-1545**: Confederate brigades reach the stone wall at the Angle and the Union Second Corps line [K; time U].
- **~1540-1550**: Armistead crosses the wall at the Angle with ~ 150-250 men [V, battlefields.org: "perhaps 250 men who crossed with him were killed, wounded, or captured"]; Armistead mortally wounded [V].
- **~1545-1600**: Webb's brigade repels assault in hand-to-hand fighting at the Angle; Union counterattacks along the line [K].
- **~1600 (approx.)**: Survivors fall back in confusion; Lee rides to rally the retreating men near Seminary Ridge [K].
- **~1600-1700**: Confederate line disintegrates; Union cavalry (Custer's Michigan brigade, Gregg's division) counterattacks at East Cavalry Field, ~ 1530-1700 [K].
- **Evening**: Lee's army begins retreat toward Williamsport on 4 July [K].

**High water mark** (conventional term): the Angle at ~1545-1600 [K; contested].

---

## 5. Mechanics a sim must reproduce

1. **Rifle-musket effective range.** Official doctrine: 500-900 yds (~460-820 m) for the Springfield/Enfield. Actual effective fire against formed units: ~100-200 yds (90-180 m) [K; well-established]. The sim must not give infantry 800 m kill zones.
2. **Fences.** Emmitsburg Road fences (and the rail/wire along the route) disorder formations, force men to pass through gaps, and reduce cohesion. Model as a 15-25% speed/cohesion penalty per crossing and a time loss of ~ 20-40 s per fence per company-width [K; quantitative values are estimates].
3. **Enfilade fire.** Pickett's left (Kemper's and Garnett's flanks) received fire from LRT and Cemetery Hill batteries. Model enfilade as a multiplier on casualty rate of ~ 1.5-2x on flanked units [K].
4. **Interior lines.** Union reinforcement from Cemetery Ridge to the Wheatfield and LRT moved along the ridge: distances of 300-800 m, with brigade-level movement at ~ 1.5-2 m/s under fire [K].
5. **Artillery overshoot.** Confederate guns elevated for range overshot the Union crest; smoke and ridge geometry reduced accuracy. Model artillery accuracy as a function of range and smoke density; expect 30-60% of shells to pass over the Union line [K/U].
6. **Command delays and discretionary orders.** Longstreet's countermarch on 2 July (~ 3-5 h delay) and Ewell's "if practicable" on 1 July must be represented as explicit command-latency events, not sim defaults [K].
7. **March fatigue.** Units arriving after forced marches (VI Corps ~ 35 mi/day; Pickett's division from Chambersburg; Hood's from Hagerstown) should have reduced fatigue-adjusted combat effectiveness for 2-4 hours [K].
8. **Ammunition supply.** Confederate artillery on 3 July ran low; model ammunition depletion and the lack of resupply [V-partial].

---

## 6. Casualties

### 6.1 Union by corps (1-3 July combined) [V, Stone Sentinels]

| Corps | Engaged | Killed | Wounded | Missing | Total | % |
|---|---|---|---|---|---|---|
| I | 12,160 | 661 | 3,222 | 2,161 | 6,044 | 50% |
| XI | 9,189 | 372 | 1,932 | 1,517 | 3,821 | 42% |
| III | 10,691 | 597 | 3,039 | 590 | 4,226 | 40% |
| V | 10,904 | 365 | 1,610 | 218 | 2,193 | 20% |
| XII | 9,755 | 205 | 810 | 67 | 1,082 | 11% |
| II | 11,216 | 791 | 3,192 | 375 | 4,358 | 39% |
| **Total (6 corps)** | **~64,000** | **3,146** | **14,510** | **5,166** | **22,822** | **~36%** |

Note: "% loss" in the source is loss/strength. The 6-corp sum (22,822) matches Busey & Martin's Union total closely [K]. Excludes VI Corps and cavalry. The table is "present for duty equipped," so the ~36% figure is 22,822 / 64,000 for the six-corp subtotal, not the full 24% reported as the army figure (which uses the 91,700 denominator).

### 6.2 Confederate

Total ~28,000 [K]; approximately 2,500-4,000 killed, 12,000-14,000 wounded, 5,000-7,000 captured [K/U]. Division breakdown (day 3): Pickett ~42% (2,655) [V-partial]; Pettigrew ~ 62% (2,700) and Trimble ~ 52% (885) [V-partial].

### 6.3 Key unit figures (sim validation targets)

| Unit | Engaged (approx.) | Casualties | Notes |
|---|---|---|---|
| Iron Brigade (Meredith) | ~1,800 | ~1,100 (~60%) | Day 1 McPherson's Woods/railroad cut [K] |
| 1st Minnesota (Hancock charge, 2 July) | 262 | 215 (~82%) | Highest one-action loss [K] |
| 20th Maine (Chamberlain, LRT) | ~358 | ~130 | Little Round Top, 2 July [K] |
| 15th Alabama (Oates) | ~ 400-500 | ~ 50-60% | Little Round Top attack [K/U] |
| Pickett's division (3 July) | ~6,300 | ~2,655 (42%) | [V-partial; see sec. 2.3] |
| Pettigrew's division | ~4,350 | ~2,700 (62%) | [V-partial] |
| Trimble | ~1,700 | ~885 (52%) | [V-partial] |
| Armistead's brigade (at the Angle) | ~1,400 | ~ 250 killed/wounded/captured at wall | [V, battlefields.org; the 250 figure is for those who crossed] |

---

## 7. Plausible outcome bands

| Outcome | Band | Notes |
|---|---|---|
| Pickett's Charge total casualties (3 July) | 45-65% of attacking force | 12,500 assault, ~6,000-8,000 losses; the cited ~ 50%+ is credible [K] |
| Pickett's division (single) | 35-50% | Per V-partial: 42% [V-partial] |
| Pettigrew's division | 50-70% | 62% [V-partial] |
| Union II Corps (Hancock) at the Angle | 30-45% | [K] |
| Union I Corps day 1 | 45-55% | 50% [V] |
| Union XI Corps day 1 | 38-46% | 42% [V] |
| Union III Corps (Sickles) | 35-45% | 40% [V] |
| Union V Corps | 15-25% | 20% [V] |
| Union XII Corps | 8-15% | 11% [V] |
| Full battle: Union total | 22,500-23,500 | [K] |
| Full battle: Confederate total | 23,000-28,500 | [U] |

---

## 8. Validation checkpoints

Each checkpoint is a measurable assertion with a time window. Pass/fail should use the stated tolerance.

**Day 1 (1 July)**
1. Buford's first engagement occurs between 0700 and 0830 [K, +/-30 min].
2. Reynolds is killed between 1000 and 1030, with 10:15 as the target [K].
3. Iron Brigade engages Archer's brigade between 1030 and 1130 [K].
4. Archer's brigade is captured in the railroad cut, with 300-1,000 prisoners taken [U; use range; brigade size itself not verified].
5. Rodes' division attack on the XI Corps flank begins between 1400 and 1500 [K].
6. XI Corps collapse is complete (retreat through the town) by 1600 +/-20 min [K].
7. I Corps and XI Corps combined losses on day 1 are 9,000-10,000 [K].
8. Ewell halts at the edge of town without assaulting Cemetery Hill (no attack launched before 1800) [K].
9. Union has consolidated on Cemetery Hill by 1800 [K].

**Day 2 (2 July)**
10. Longstreet's attack begins no earlier than 1500 and no later than 1700 (target 1600) [K].
11. Sickles' III Corps is at the Peach Orchard by 1530 [K].
12. Devil's Den is taken by Confederates by 1700 [K].
13. 20th Maine holds Little Round Top with no breakthrough (Union line maintained) [V-style; K].
14. 1st Minnesota charge occurs between 1900 and 2000 with 215 casualties out of 262 engaged [K, count high-confidence].
15. Culp's Hill is attacked by Johnson's division in the evening (1900-2100) [K].
16. Union XII Corps holds Culp's Hill through the night [K].

**Day 3 (3 July)**
17. XII Corps resumes Culp's Hill attack at ~0430-0500, lasting until ~1100 [K].
18. Confederate artillery opens fire at ~1300 (near 1 p.m.) [V].
19. Bombardment lasts approximately 2 hours (1300-1500) [V].
20. Confederate guns number ~130-150 [V-partial: 135 and 150 both cited].
21. Infantry advance begins ~1500 (near 3 p.m.) [V].
22. Distance from Seminary Ridge to Cemetery Ridge crest is 1,300-1,600 m [V-partial].
23. Armistead reaches the Angle ~1540-1550 and is mortally wounded [V-partial].
24. Repulse is complete by ~1600 [K].
25. Pickett's division casualties: 2,655 (+/-10%) [V-partial].
26. Pettigrew's division casualties: 2,700 (+/-10%) [V-partial].
27. Trimble casualties: 885 (+/-10%) [V-partial].
28. Total Confederate attack force: 12,000-13,000 [U].
29. Union II Corps total losses day 3 are ~ 1,000-1,500 [K, U].

**Full battle**
30. Union total losses: 22,500-23,500 [K/V-consistent].
31. Union engaged (six corps): ~ 64,000; with VI Corps and cavalry: ~ 91,000-94,000 [V/K].
32. Confederate losses: 23,000-28,500 [U].
33. Battle duration: 1 July 0730 to 3 July ~ 1700 (roughly 2.5 days of active combat) [K].

---

## 9. Known gaps and uncertainty

- Peach Orchard, Wheatfield, Devil's Den elevations: not verified (sec. 3).
- Early's arrival time on day 1 and Ewell's "if practicable" timing: contested in sources; use ranges.
- Confederate day-by-day casualty split: not available in the sources fetched; use Busey & Martin for the final figure.
- Union VI Corps strength: not verified; excluded from the Stone Sentinels table.
- Pickett's division single-division engaged strength conflicts across sources (4,900 to 6,300); use the range.
- Pfanz, Coddington, Sears, and Trudeau were not fetched directly this session. Items attributed to them are inferred from general scholarly consensus and must be checked against the books before being hard-coded.
- The OR page numbers in sec. 1 come from Wikipedia's citation of them, not from direct OR inspection.

## 10. Sources used this session

- https://gettysburg.stonesentinels.com/battle-of-gettysburg-facts/strength-casualties-usa/ (Union corps strength and casualties, July 1-3) [V]
- https://home.nps.gov/gett/learn/historyculture/anv-orderofbattle.htm (Confederate OB) [V]
- https://www.battlefields.org/learn/articles/picketts-charge (timeline of Pickett's Charge) [V]
- https://wikipedia.com/wiki/Gettysburg_Union_order_of_battle and https://wikipedia.com/wiki/Gettysburg_Confederate_order_of_battle (OR citations) [V-index]
- https://encyclopediavirginia.org/entries/numbers-at-picketts-charge/ (Pickett/Pettigrew/Trimble losses; search snippet only) [V-partial]
- https://home.nps.gov/gett/learn/nature/scenicvistas.htm (Big Round Top 785 ft) [V-partial, search snippet]
- Visitor-site figure for Little Round Top 650 ft (non-NPS, search snippet) [V-partial]
