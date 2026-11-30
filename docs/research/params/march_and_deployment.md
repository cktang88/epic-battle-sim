# March, approach and deployment, 1700-1815 (with notes on earlier eras)

Research note for the battle simulator. Scope: how formed troops moved onto the field (road and cross-country), approach-march formations, deployment from column into line (distance, method, time, vulnerability), changes of front, the ordre mixte, and the square against cavalry.

Date of research: 2026-11-30. Only one file was written (this one). No other repository file was edited.

**Grading key (as requested):**
- **[V]** read by me in a fetched text. Where the fetch was a Wikisource transcription summarised by a fetch tool, the quoted wording is what the tool returned, not a page-by-page check of the scan.
- **[S]** secondary source, or a search snippet / fetch summary of a secondary article. Includes quotations of primary texts that I could only see second-hand.
- **[M]** from memory, not confirmed in this session.
- **[D]** derived by arithmetic from [V]/[S] inputs (conversion shown).
- **[G]** gap: searched for, not found.

Units: 1 French pied du roi = 0.3248 m (≈ 0.65 m for 2 pieds). 1 English foot = 0.3048 m; 2 ft = 0.6096 m. 1 yard = 0.9144 m. 1 Roman mile = 1.479 km.

---

## 0. Headline findings

1. **The primary drill texts that matter most for cadence are confirmed for two armies.** Steuben 1779 (common step 75/min, quick step 120/min, both two feet) is read [V]. The French 1791 pas ordinaire (76/min) and pas accéléré (100/min) are confirmed only via a 1800 letter to Hamilton quoting the Règlement [S]. I did not read the 1791 Règlement text itself.
2. **Drill step rates convert to slow speeds.** Converted to speed, the paper rates give about 2.7 to 3.0 km/h for the common or ordinary step and 3.9 to 4.4 km/h for the quick step [D]. These are drill cadences on the level, not campaign rates. I could not find a source that reconciles these with reported corps-level daily marches; see gaps.
3. **Deployment distances, deployment times and change-of-front times were not found in any source I could read.** The only deployment timings I found are narrative and clock-time fragments from Leuthen, Austerlitz and Waterloo [S]. I have no sourced minute-per-battalion deployment time and no sourced distance from which deployment was ordered.
4. **The Leuthen "15 minutes" and "2-3 hours" figures are not confirmed.** The 15-minute figure comes from one popular article [S, weak]. The "2-3 hours" figure in the brief could not be sourced and is treated as unverified.
5. **The Oman/Muir debate could not be read in primary or scholarly form.** Search returned Oman's "musket counting" argument and a critique of his Albuera claim [S]. I did not find Muir's own position.

---

## 1. Sources table

| # | Source | What I used it for | Grade | Access notes |
|---|---|---|---|---|
| S1 | Steuben, *Regulations for the Order and Discipline of the Troops of the United States* (1779), Wikisource transcription, https://en.wikisource.org/wiki/Revolutionary_War_Drill_Manual | Common step, quick step, march by files, wheel, battalion interval, column closing | [V] (fetched; summarised by fetch tool) | Full PDF at americanrevolutioninstitute.org exceeded the fetch size limit. Wikisource text was truncated at ~100k of 151k characters; later chapters unread. |
| S2 | Règlement concernant l'exercice et les manoeuvres de l'infanterie, 1 août 1791 | Pace rates | [S] only, via #S3 | Defense digital library and Persée/iiif results are scans or not text-searchable in my fetches. fr.wikisource guessed URL returned 404. Article numbers not read. |
| S3 | Vicomte de Noailles to Alexander Hamilton, 9 May 1800 (and 20 May 1800), founders.archives.gov/documents/Hamilton/01-24-02-0384 (and -0425) | Quotes the 1791 pas: 76/min ordinary, 100/min accéléré, two feet; English common step 75/min | [S] (search snippet; quoted text is a primary 1800 letter quoting the 1791 Règlement) | Snippet only; full letter not fetched. |
| S4 | Wikipedia, "Military step" (revision 1320160792), fetched | Vegetius 20 Roman miles / 5 summer hours; modern quick-time 116-120/min, double 180/min | [S] | Modern rates mostly uncited in article. |
| S5 | Wikipedia, "Battle of Leuthen" | Four columns, 4:00 a.m. move, Zieten position, Prussian line "two to three men deep" | [S] | Article's weekday for 5 Dec 1757 is wrong (it was a Monday). |
| S6 | Wikipedia, "Oblique order" | Oblique order mechanism; "line to column ... then redeploy either normally, or en echelon"; "long march ... through the night or in the early hours" | [S] | No distances or times given. |
| S7 | Wikipedia, "Battle of Austerlitz" | Soult's "less than twenty minutes" reply; order about 15 min later (~9:00); IV Corps 16,000 | [S] | Article text truncated; ascent duration not stated. |
| S8 | Austerlitz anecdote (Thiébault memoir via Uffindell, p.21; search summaries) | Soult's 20-minute estimate | [S] (anecdote, not a timed record) | Cited secondhand. |
| S9 | Waterloo: d'Erlon's corps (search snippets: ClausewitzStudies five40-49; warhistory and Waterloo Association pages; Holmes 2002 as cited) | 4 columns, ~17,000 men; attack ~1:30 pm; deployment described as unnecessary by Clausewitz; 57th Ligne formed battalion columns then deployed on slope | [S] | Formation (battalion-deep vs column-by-division) is disputed in the sources. |
| S10 | Wikipedia, "Infantry square" | Square size (500-1,000 men; 4-6 ranks), firing at ~30 m, artillery at ≥600 m, forming options from Darrow 1821 | [S] | No forming times given. |
| S11 | Wikipedia, "Napoleonic tactics" | Line volley fire "less than 100 yards (91 m)"; cavalry "final 50 yards (46 m)" under one volley | [S] | Both uncited. Article does not contain the Oman/Muir debate. |
| S12 | balagan.info, "Battalion line, column and square" | Intended source for line/column numbers | [G] | 403 Forbidden on fetch. |
| S13 | balagan.info, "Attack column or ordre mixte: how did the French deploy at Albuera" (search snippet) | Oman claimed ordre mixte at Albuera from a pre-battle order; blog argues V Corps was in colonne serrée | [S] (blog) | Not fetched. |
| S14 | Napoleon Series / Waterloo Association Maida pages (search snippets) | Oman "musket counting"; 2004 JMH critique of Oman | [S] | Not fetched. Napoleon Series page returned in search only. |
| S15 | Oman, *Wellington's Army 1809-1814*, Gutenberg 56318 | Intended for French/British march and deployment passages | [G] | Gutenberg fetch returned 503 (Retry-After 6h). |
| S16 | Dundas, *Rules and Regulations ... of His Majesty's Forces* (1792; 2nd ed. 1794) | Quick step; deployment | [G] | Catalogue records only (Wellcome, Penn, Canadiana). No full text fetched. Search did not find a 110/min pace; treat that figure as unverified. |
| S17 | Prussian Exerzierreglement, 13 Feb 1743; 1788 Reglement | Pace; cadence; deployment | [G] | Archivportal and Halle catalogue records only. No text read. |
| S18 | Guibert, *Essai général de tactique* (1772) | Column / line / ordre mixte | [G] | Not searched in depth; time-limited. |
| S19 | Duffy, *The Army of Frederick the Great*; *The Military Experience in the Age of Reason* | Prussian drill and cadence | [G] | No text found. |
| S20 | Nosworthy, *With Musket, Cannon and Sword*; *The Anatomy of Victory* | Pace, deployment and Leuctra/Leuthen notes | [G] | Not reached in this session. |
| S21 | Muir, *Tactics and the Experience of Battle* | Oman/Muir debate; position on line vs column | [G] | Only a passing mention (Muir "bad-tempered" review of Oman critique), no position found. |
| S22 | Ross, *From Flintlock to Rifle*; Lynn, *Bayonets of the Republic*; Chandler, *Campaigns of Napoleon*; Quimby, *Background of Napoleonic Warfare* | Scholarship on deployment and column | [G] | Not reached. |
| S23 | Clausewitz, *On Waterloo* (ClausewitzStudies, search) | d'Erlon deployment criticism | [S] | Snippets only. |

---

## 2. Findings per question

### Q1. Moving onto the field: pace, road vs field, column length

#### 1a. Cadence and speed, by army

**Steuben 1779 (American, drawn from Prussian practice) [V]**
- "The Common Step Is two feet, and about seventy-five in a minute." (Chapter V, "The Common Step"; S1)
- "The Quick Step Is also two feet, but about one hundred and twenty in a minute." (Chapter V, "The Quick Step"; S1)
- March by files: "Which, being of great importance, must be carefully attended to." (Chapter V; S1)
- Wheel: "The right hand man serving as a pivot for the rest to turn on, gains no ground, but turns on his heel." Taught first at the common step, then the quick step. (Chapter V; S1)
- Interval between battalions in a regiment: "with an interval of twenty paces between them." (Chapter IV; S1)
- Open column platoons "close to within two paces of each other." (Chapter IX, Art. 9; S1)

Note: S1 is read through a fetch summary of the Wikisource transcription. The fetch returned the sentences above; I did not compare them word-for-word with a scan.

**French Règlement 1791 [S via S3]**
- Ordinary step (pas ordinaire): 76 per minute. Accelerated step (pas accéléré): 100 per minute. Step length two French feet. (S3, Noailles to Hamilton, 1800: "la cadence de 76 pas par minute pour le pas ordinaire et de 100 pour le pas accéléré"; "le pas fait deux pieds français".)
- The same 1800 letter says the English common step was 75 per minute, the French 76. (S3, Hamilton's notes.)
- I did not read the 1791 text, so pas de charge, pas de course and the Règlement's step length in metres (2 ft vs 2 ft 2 in is ambiguous in S3) are unverified. The pas de charge at 120/min is [M].

**Roman [S]**
- Military step: 20 Roman miles in 5 summer hours; full step 24 miles in the same time (Vegetius 1.9 via S4). No cadence given. Vegetius also says beyond these "they no longer march but run, and no certain rate can be assigned." (S4.)

**British Dundas 1792 [G]**
- Quick step figure of 110/min (from the brief) could not be confirmed. The search returned only a table-of-contents page reference. Treat as unverified.
- Light infantry quick march at 140/min appears in a modern table (S4, modern uncited). Not a period figure.

**Prussian 1743 / 1788 [G]**
- Regulation exists (13 Feb 1743, archivportal-d catalogue). Pace figures not read. "Cadenced marching" introduced under Leopold, per one search summary [S, weak]. The "75 steps per minute" figure in the brief is unverified.

**Modern comparison [S, uncited in S4]**
- Quick time 116/min with 76 cm pace; double 180/min with 36 in pace (US/British variants listed in S4).

#### 1b. Converted speeds [D]

| Pace | Rate | Step | Speed (m/s) | Speed (km/h) | Basis |
|---|---|---|---|---|---|
| Steuben common step | 75/min | 0.610 m | 0.76 | 2.74 | S1 [V] |
| Steuben quick step | 120/min | 0.610 m | 1.22 | 4.39 | S1 [V] |
| French pas ordinaire (1791) | 76/min | 0.65-0.66 m | 0.82-0.84 | 2.96-3.0 | S3 [S] |
| French pas accéléré (1791) | 100/min | 0.65-0.66 m | 1.08-1.10 | 3.9-4.0 | S3 [S] |
| French pas de charge (1791) | 120/min [M] | 0.65 m [M] | ~1.3 | ~4.7 | [M] |
| Roman military step (Vegetius) | 20 mi / 5 h | — | 1.64 | 5.9 | S4 [S] |
| Roman full step | 24 mi / 5 h | — | 1.97 | 7.1 | S4 [S] |
| Modern quick time (116/min, 76 cm) | 116/min | 0.76 m | 1.47 | 5.3 | S4 [S] |
| Modern double (180/min, 36 in) | 180/min | 0.914 m | 2.74 | 9.9 | S4 [S] |

Interpretation: on paper, the drilled ordinary step moves a battalion at about 3 km/h and the quick step at about 4 km/h. Doubling time (about 180/min at 0.9 m) gives roughly 10 km/h. These are drill speeds on flat ground, measured with the column standing still between paces.

#### 1c. How long each pace could be kept up [G]

- No sourced endurance figure for the 1791 or Steuben paces was found. The Vegetius "5 summer hours" figure is the only sustained-march duration I read [S].
- The brief asked "how long each pace could be kept up". I could not find a source. Any figure here would be [M].

#### 1d. Road congestion, elongation and accordion effects [G]

- No source read covers column elongation or accordion effects in detail. The Steuben "two paces" and "twenty paces" intervals [V] set nominal spacing; these are the only intervals I can cite.
- Column length estimates from the brief (e.g. a battalion column of 100+ metres) were not checked.

### Q2. Deployment from column into line

#### 2a. Typical deployment distance [G, with partial S]

- No source read gives a deployment distance in metres or yards. The "300-600 m" range in the brief is not confirmed.
- Partial: line volleys were "normally begin at ranges of less than 100 yards (91 m)" (S11, uncited). Cavalry in line could cross "the final 50 yards (46 m)" under a single volley (S11, uncited).
- Partial: smoothbore hit probability at man-sized targets was about "50 to 70 yards" in one search summary (S14, weak). Not a deployment-distance source.
- Partial: artillery typically fired from "at least 600 m" at a square (S10, S). Implies artillery was a deployment-relevant threat at that range.

#### 2b. Deployment manoeuvres [S/G]

- Frederick's oblique order (Leuthen, Hohenfriedberg): battalions "line to column, maintain its place in the column, and then redeploy either normally, or en echelon for the final attack" (S6, S). Attack by wheeling the lines 90 degrees to roll up the enemy line (S6, S).
- Leuthen specifics (S5, S): Frederick moved "toward the Austrian right wing in four columns" starting "at 4:00 a.m." on 5 December 1757. Infantry in the two inner columns, cavalry in the two outer. Columns kept spacing equal to each platoon's front width, passed the Austrian left, then veered left at Lobetinz. The Prussian line formed "two to three men deep," at a nearly right angle to the Austrian left. The artillery waited on reverse slopes.
- One popular article (S, weak) says each battalion followed "at 50 paces behind the battalion to its right", producing successive blows "over a 15-minute period". This was not confirmed in S5 or S6.
- Prussian oblique order required "a long march, either through the night, or in the early hours of the morning of the assault" (S6, S).
- d'Erlon at Waterloo (S9, S): four columns, ~17,000 men. Historians disagree whether the columns were battalion-deep (Holmes 2002) or battalion-by-division with successive battalions in line. Clausewitz (via S23) described the deployment as unnecessary, since the corps had to re-form into column to attack.
- Waterloo 57th Ligne (S9, S): formed battalion columns, struggled up the Hausen ridge under artillery and musketry, then deployed into line on the slope.
- Napoleonic general practice (S9, S, citing a Waterloo source): columns "sometimes advanced to actual contact ... but it was more common to halt, deploy into line and decide the contest with firepower."
- En échelon: described by S6 as Frederick's method for the final attack. No further detail read.
- Wheeling by oblique march (Napoleonic) and deploy-on-the-move in Dundas: [G].

#### 2c. Time to deploy a battalion, brigade or division [G]

- No sourced figure in minutes was found for any of the four.
- Austerlitz (S7, S8): Napoleon asked Soult how long Soult's column would take to reach the Pratzen. Soult said "less than twenty minutes" (Thiébault memoir via Uffindell p.21; S8). This is an estimate. The ascent itself was not timed in any source I read. Napoleon gave the attack order about 15 minutes after the conversation (about 8:45 + 15 = ~9:00, S7).
- Leuthen: 15-minute window for successive battalion attacks (S, weak). Not a deployment time.
- The brief's "about 2-3 hours" for Leuthen: [G]. Not found in any source read. S5 gives only the 4:00 a.m. start.

#### 2d. Vulnerability while deploying [S/G]

- Waterloo: d'Erlon's columns under artillery and musketry on the slope (S9). Clausewitz criticised the deployment as unnecessary (S23).
- Cavalry: a charging cavalry unit could close the last few hundred metres in "about 60 seconds" (search summary, S-weak; this is hobbyist content, graded [M] for use).
- No primary or scholarly source on deployment vulnerability was read.

#### 2e. Which armies deployed and which attacked in column [S/G]

- French: columns of attack in the 1791 Règlement (colonne d'attaque, cited in S12/S, not read); Waterloo (S9) shows columns used on the attack, deployed to line in the final stage.
- British: line for firepower; columns for advance and manoeuvre (S, general). Specific sources not read.
- Prussian: linear tactics with oblique march (S6, S5); deployment from column into line before the decisive attack.
- Austrian and Russian practice: [G].
- Oman/Muir debate: Oman's "musket counting" model of French columns versus British line, and his claim that French used ordre mixte at Albuera on the basis of a pre-battle order (S13, S14, S). A 2004 Journal of Military History critique (via S14) argues Oman misread French tactics and the 1806 Maida action. Muir "partially accepted" the critique and called it "bad-tempered" (S, search snippet). Muir's own argument: [G].

### Q3. Changes of front

- No source read gives a time or distance for a battalion or brigade wheeling to face a threat from another direction.
- Steuben (S1, V): the wheel is taught from the common step, then quick step, with the right-hand man as pivot "gains no ground, but turns on his heel." Gives the mechanics, not timings.
- Leuthen (S5): the Prussian cavalry (Zieten) "took up a position at a 45-degree angle to the Austrian flank." Not a front change time.
- Gap: no sourced figure in seconds or minutes. [G]

### Q4. Ordre mixte, and the square against cavalry

#### 4a. Ordre mixte [S/G]
- Definition (S13, S, blog): any combination of lines and columns. Usual depiction: lines in centre, columns on flanks, or vice versa.
- Napoleonic source (S, via S13): the ordre mixte praised by Napoleon placed "from seven-twelfths to two-thirds of the rank and file in positions where they could not fire" (Castalia Library essay, not read).
- Wikipedia "Napoleonic tactics" (S11): ordre mixte "placing some battalions or sub-units in line and others in column"; cites Rapport (2005) for companies in line "to offset some of the column formation's vulnerability to fire." Uncited in part.
- Albuera: Girard's division as "four central battalions, one behind the other, in column of double companies" with flanking battalions in line (S13, blog). Oman says ordre mixte here; blog says V Corps was in closed column. Unresolved.
- Numerical parameters for ordre mixte (frontage, depth, split): [G].

#### 4b. Square from column against cavalry [S/G]
- Wikipedia "Infantry square" (S10): a battalion of about 500-1,000 men was the smallest unit forming a square; square of 4-6 ranks; "generally 1 to 2 rows of men on each side" fired. Forming manoeuvres from Darrow (1821): "to form the square by battalion from line"; "by wings from column of platoons"; "hollow square by battalion, from open column of platoons on the march".
- Firing against cavalry (S10): "infantry would often withhold the volley until the charging horses ... were about 30 m from the square". Firing too late with cavalry within 20 m could leave a fallen horse in the ranks.
- Square at Waterloo (S10): a 500-man, four-rank square "less than 20 m long on any side".
- Time to form square: [G]. No sourced minutes or seconds. The one search summary (S, forum) said infantry without warning could complete a square; a charge arriving unexpectedly often caught troops before forming. This is hobbyist opinion [M].
- The 31st Foot at an unspecified action "had sufficient time to form square and survived" (S, weak). No interval.

---

## 3. Parameter table

Values are for the simulator's parameter file. "Range" is the spread I would use, not a sourced range, where marked.

| Parameter | Value | Range | Confidence | Source / grade |
|---|---|---|---|---|
| Steuben common step rate | 75 steps/min | 75 | High | S1 [V] |
| Steuben quick step rate | 120 steps/min | 120 | High | S1 [V] |
| Steuben step length | 2 ft = 0.61 m | 0.61 | High | S1 [V] |
| Steuben common step speed | 0.76 m/s (2.7 km/h) | 0.74-0.78 | High (arithmetic) | [D] from S1 |
| Steuben quick step speed | 1.22 m/s (4.4 km/h) | 1.18-1.25 | High (arithmetic) | [D] from S1 |
| French pas ordinaire (1791) | 76 steps/min | 75-76 | Medium | S3 [S] |
| French pas accéléré (1791) | 100 steps/min | 100 | Medium | S3 [S] |
| French step length (1791) | 2 pieds, ~0.65-0.66 m | 0.65-0.66 | Medium (S3 ambiguous: French or English 2 ft 2 in) | S3 [S] |
| French ordinary speed | 0.82-0.84 m/s (~3.0 km/h) | 0.8-0.9 | Medium (arithmetic) | [D] from S3 |
| French accelerated speed | 1.08-1.10 m/s (~3.9-4.0 km/h) | 1.05-1.15 | Medium (arithmetic) | [D] from S3 |
| French pas de charge | 120 steps/min | 110-130 | Low | [M] |
| British quick step (Dundas 1792) | 110 steps/min (brief) | 100-120 | **Unverified** | [G]; search gave only a table-of-contents page reference |
| Prussian common step (1743/1788) | 75 steps/min (brief) | 70-80 | **Unverified** | [G] |
| Roman military step | 20 mi / 5 h = 1.64 m/s (5.9 km/h) | 1.3-1.7 | Medium (summer-hour length uncertain) | S4 [S], [D] |
| Roman full step | 24 mi / 5 h = 1.97 m/s (7.1 km/h) | 1.6-2.0 | Medium | S4 [S], [D] |
| Double time (modern, reference) | 180/min, 0.914 m ≈ 2.74 m/s (9.9 km/h) | — | High for modern; not period | S4 [S], [D] |
| Battalion interval (regiment, Steuben) | 20 paces | — | High | S1 [V] |
| Open column platoon interval (Steuben) | 2 paces (close) | — | High | S1 [V] |
| Leuthen: columns from 4:00 a.m. | 4:00 a.m. start | — | Low-medium (one secondary source; weekday error) | S5 [S] |
| Leuthen: echelon spacing | 50 paces | 40-60 | Low (popular article) | [S weak] |
| Leuthen: successive attack window | 15 min | 10-20 | Low (popular article) | [S weak] |
| Leuthen: from night march to attack | "2-3 hours" (brief) | — | **Unverified** | [G] |
| Austerlitz: Soult ascent estimate | <20 min | — | Low (anecdote) | S7/S8 [S] |
| Austerlitz: attack order | ~9:00 a.m. | — | Low-medium | S7 [S] |
| Waterloo d'Erlon: columns | 4 columns, ~17,000 men | — | Medium | S9 [S] |
| Waterloo d'Erlon: attack | ~13:30 | — | Low-medium | S9 [S] |
| Deployment distance from enemy | **not found** (brief: 300-600 m) | — | **Gap** | [G] |
| Deployment time per battalion | **not found** | — | **Gap** | [G] |
| Deployment time per brigade/division | **not found** | — | **Gap** | [G] |
| Change of front time | **not found** | — | **Gap** | [G] |
| Line volley start range | <100 yd (91 m) | 50-100 yd | Low (uncited) | S11 [S] |
| Smoothbore man-sized hit range | 50-70 yd (46-64 m) | 50-100 yd | Low | S14 [S weak] |
| Cavalry final approach under one volley | 50 yd (46 m) | 40-60 | Low (uncited) | S11 [S] |
| Cavalry closing time from ~a few hundred m | ~60 s | 40-90 s | Low (hobbyist source) | [M] |
| Square fire point vs cavalry | ~30 m | 20-40 m | Low-medium | S10 [S] |
| Square battalion size | 500-1,000 men | — | Medium | S10 [S] |
| Square depth | 4-6 ranks | 4-6 | Medium | S10 [S] |
| Square forming time | **not found** | — | **Gap** | [G] |
| Artillery range vs square | ≥600 m | 600-1,000 m | Low-medium | S10 [S] |

---

## 4. Implications for a sim

1. **Use the drill cadences as the parade rate, not as the battle rate.** The 1791 and Steuben rates imply about 3 to 4 km/h on flat, unobstructed ground. This is consistent with formed infantry in drill but must be treated separately from whatever rate the sim uses for campaign or approach marches, which I could not source. Do not derive approach-march speed from the step rate alone.
2. **Cadence for the charge is the least-sourced item.** The pas de charge (120/min) is [M]. Steuben's quick step is the only quick-step rate read [V]. The sim should label the charge pace as an assumption until the 1791 text or Dundas is read.
3. **Keep deployment distance and deployment time as explicit uncertain parameters.** No source I read gives either. The brief's 300-600 m and the ~15-minute and 2-3 hour figures should not be hard-coded. Set wide priors, e.g. deployment distance 150-600 m, flagged as assumption.
4. **Model deployment as a vulnerability window, not a delay.** Waterloo (S9) and Clausewitz's criticism (S23) support the idea that columns on a slope under fire were exposed. A sim should apply a fire-vulnerability multiplier while in column and during the forming transition. The multiplier value is [G].
5. **Oblique order and echelon need a wheel model, not a fixed time.** Leuthen (S5, S6) shows multi-column approach at night, then a late-morning change to line. Model the approach as column-of-battalions moving on a parallel bearing, with a separate wheel or deploy step that starts when the lead unit is inside the planned distance. Time costs are [G].
6. **Square: keep it cheap in time and expensive in exposure.** The sourced points are square size (500-1,000 men, 4-6 ranks), fire at ~30 m, and artillery at ≥600 m [S]. A sim that forms squares in a fixed number of seconds is not contradicted by any source I read, but the number is [G].
7. **Ordre mixte should be a formation state, not a separate unit type.** Sources disagree (Oman vs the Albuera blog, S13). The sim should allow a mixed battalion fraction parameter with a wide range and not pick one historian's reading.
8. **Column length and road elongation are unmodelled here.** No source read quantifies them. If the sim has road segments, use the Steuben intervals [V] as the nominal spacing (20 paces between battalions; platoons close to 2 paces), then add elongation as an explicit assumption.

---

## 5. Gaps and what to check next

Not read in this session (highest value first):
1. **Règlement 1791 full text**, especially the pas de charge, pas de course, the deployment (déploiement) articles, and the step length in metres. Defense digital library (bibliotheques-numeriques.defense.gouv.fr) and Gallica need a fetch that returns text, not images.
2. **Dundas 1792 / 1794**: quick-step rate, deployment and wheeling passages. The Penn Libraries catalogue says the 1794 second edition has full text online; ECCO has the 1792. Canadiana (oocihm.42232, Montreal 1793) has full-text search.
3. **Prussian Exerzierreglement 1743 and 1788**: step rate, deployment, oblique march instructions. Duffy (*The Army of Frederick the Great*) would give the drill context.
4. **Guibert, *Essai général de tactique* (1772)**: column and line, ordre mixte, deployment. Not searched in depth.
5. **Oman, *Wellington's Army 1809-1814*** (Gutenberg 56318): fetch failed (503, Retry-After 6 h). Retry after the window.
6. **Nosworthy, *With Musket, Cannon and Sword*; *The Anatomy of Victory*; Muir, *Tactics and the Experience of Battle*; Ross, *From Flintlock to Rifle*; Lynn, *Bayonets of the Republic*; Chandler, *Campaigns of Napoleon*; Quimby, *Background of Napoleonic Warfare***: none reached. Google Books snippet search for "pas de charge", "deploy", "oblique" and "ordre mixte" is the next step.
7. **Leuthen timings**: Frederick's columns at 4:00 a.m. (S5) and the "2-3 hours" in the brief are the only clock data. The Oxford *Great Battles: Leuthen* (Showalter) is the scholarly source.
8. **Austerlitz Pratzen ascent**: Thiébault memoir and Uffindell; Sokolov (2019, pp.314-315) as cited in S7.
9. **Salamanca** (requested in the brief): not searched in this session. Third Division's and Clausel's movements are the test case for changes of front.
10. **Austrian and Russian practice**: no source searched.

Known errors and limitations:
- Wikipedia "Battle of Leuthen" gives "Sunday" for the 5 December 1757 attack; 5 December 1757 was a Monday (S5). Its clock times may be from a single source and not checked.
- The S3 letter's "deux pieds" for the French step is ambiguous between French feet and English 2 ft 2 in. I used 0.65-0.66 m.
- Search results were often popular-history or hobbyist pages. Where I used them, they are graded [S weak] or [M].
- Nothing in this note is [V] for deployment distance, deployment time or change-of-front time.
