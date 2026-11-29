# Formed-body movement over real ground: research notes and recommended parameters

Scope: how bodies of troops (battalions, companies, squadrons, phalanxes, manipular lines, artillery sections) move over ground, as opposed to individuals. Covers formation drag, wheeling, terrain, night and fog, passage of lines, and artillery movement.

Confidence key: **H** = figure read from a source reproduced in this session; **M** = secondary or popular source, or a source whose figure is secondhand; **L** = my own estimate from first principles or analogy, with no source found. Treat every **L** value as a placeholder to be tuned.

Important limits of this research:
- The Ordonnance of 1791 and the 1808 regulations were not accessible. Cadence figures come from Nafziger (1996) as reproduced in an appendix, and from a 1800 letter.
- Several planned fetches failed (a Wikipedia page for passage of lines and a Wikisource Vegetius page returned 404; a Gutenberg text was not readable; a Cambridge abstract redirected and was not followed). The Gutenberg book `72886` was not identified.
- No source found gives a measured wheel time, a column-versus-line speed in the field, a ploughed-field or slope multiplier, or a passage-of-lines duration. Those values below are **L**.

---

## 1. Why formed bodies are slower than individuals

### 1.1 Drill cadence (the individual baseline)

| Army / pace | Paces per min | Feet per min | Source |
|---|---|---|---|
| French ordinary (*pas ordinaire*) | 76 | 165 | **H**: Nafziger 1996, as tabulated in the Rules appendix at https://lerugray.github.io/wargame-design-book/appendix_d_march_rates.html |
| French route march | 85–90 | 184–195 | **H**: same appendix |
| French accelerated | 100 | 217 | **H**: same appendix; also **H** in a 9 May 1800 letter from Vicomte de Noailles to Hamilton, https://founders.archives.gov/documents/Hamilton/01-24-02-0384 (gives 76 ordinary, 100 accelerated, step fixed at two French feet) |
| French charge (*pas de charge*) | 120 | 260 | **H**: Nafziger 1996 via the appendix above |
| Prussian / British ordinary | 75 | 156 / 188 | **H**: Nafziger 1996 via the appendix above |
| Russian slow | 60–70 | 150–175 | **H**: Nafziger 1996 via the appendix above |

Derived speed: 76 paces/min at 76 cm is about 58 m/min, which is about **3.5 km/h**. A route march at 85–90 paces/min is about **3.9–4.1 km/h**. A source in the armyheritage PDF (https://www.armyheritage.org/wp-content/uploads/ref-bibs/subjects/Marching/Marching%20Rates.pdf) gives "3 mph" for ordinary French marching, which is higher than the step arithmetic. Use 3.5 km/h as the drilled-step value and treat 4–5 km/h as the upper bound for a route march (**M**, the two sources disagree).

### 1.2 Why a formed body is slower than the drill cadence

The drill step is the speed of a single file on a straight road with no contact. A formed body loses speed for these reasons (all qualitative sources are **M** or **L** unless stated):

1. **Dressing halts.** Lines halt to re-align and re-dress after each obstacle or change of ground. Drill manuals assume this; the cost is not quantified in any source I found. **L**: 5–20 s per halt, one halt every 100–200 m on uneven ground.
2. **The slowest man.** The body moves at the pace of its least-able file or of the guide. A line that has to keep alignment is limited by the rear rank and the markers, not the front.
3. **Frontage.** A line is 8–10 times longer than a file. Anything that holds the whole line to one speed, plus alignment, halves effective progress across broken ground. The French battalion frontage was 560 ft in 1791 and 480 ft in 1808 (**H**, Nafziger 1996 via the appendix). A 1791 battalion in line is about 170 m of front; at 3.5 km/h that is a long dressing distance.
4. **Guides and markers.** Drill keeps the line aligned to a centre or flank guide, and to markers who walk a fixed number of paces ahead. Losing the guide breaks alignment. Napoleonic-era guidance (not verified here) put the marker pace the same as the battalion step.
5. **Accordion effect in columns.** In a column of companies or battalions, each unit must close up after the one ahead. A column moves at the speed of its slowest unit plus the compression at each stop. Columns on a road lengthened to 10–15 miles for a 20,000-man corps, and 16 miles for Alexander's army of about 65,000 (**H** in the appendix, which cites Engels 1978 for the latter).

### 1.3 Column versus line speeds

No source I found gives a measured column-versus-line speed in the field. What is available:
- Columns march faster on roads; lines are slower because they dress (qualitative, Wikipedia "Napoleonic tactics" page at https://en.wikipedia.org/wiki/Napoleonic_tactics says columns were "suited for soldiers marching down a road or moving quickly towards the enemy across an open field"; **M**).
- Square was slower than column (same page, **M**).

**Recommended (L):** Line on open ground 0.7–0.85 of drill-step speed; column on road 0.9–1.0; column across open ground 0.75–0.9. A line in cross-country motion should not exceed about 2.5–3 km/h average.

### 1.4 Overall march rates (for campaign-scale calibration)

From the appendix (**H** from the cited authors, who are secondary):
- Roman legion: standard (*iter justum*) about 14 mi/day; full (*iter magnum*) about 18 mi/day; forced 22+ mi/day, not sustainable beyond a few days (Vegetius, Roth 1999).
- Vegetius training standard: 20 Roman miles in about five hours at the military pace, 24 at the full pace (Vegetius, *Epitoma* I.9). The Wikisource fetch failed, so the citation is via the appendix and the earlier search, **M**.
- Alexander's army sustained about 15 mi/day, with 12.3 on Babylon–Susa and 19.5 on Gaza–Pelusium (Engels 1978, as tabulated).
- Napoleonic sustained corps march about 15 mi/day; forced 20–25; artillery train 10–12 (Chandler 1966; Dupuy 1979, both as tabulated).
- 18th-century standard 12–15 mi/day (Duffy 1974, 1987).
- Davout's III Corps covered about 70 miles in 48 hours to Austerlitz (as tabulated; **M**).

Use these for campaign-scale distance per day, not for in-battle movement.

---

## 2. Wheeling and changing direction

### 2.1 What the sources give

- **No source found gives a measured time for a battalion or squadron to wheel 90°.** The search did not return the French 1791 or 1808 text.
- The Austerlitz re-enactment blog (https://www.austerlitz.org/en/wp-json/wp/v2/posts/124 and https://www.austerlitz.org/en/?p=124) suggests the regulation's turns to the guide side are not always 90°. **M**, hobbyist.
- A formation-change figure from a re-enactment-oriented search result (page not identified precisely) cites the French regulation as saying a line should form square within 100 s, and an attack column within 30 s (companies in column at full or half intervals). The same result says field performance would be longer, and cites Nafziger for a column-to-square change of about 60 s. **M** and not a wheel time; unverified against the regulation.
- A company wheel is described as a pivot on the first corporal, executed in one motion, with no timing given (**M**, reenactor write-up).

### 2.2 Geometry (what the model should compute, not an assumption)

For a unit of frontage `F` (m) wheeling 90° about its end:
- **Pivot wheel** (one end stays put, the other end marches an arc of radius `F`): the outer man covers `π/2 · F` ≈ `1.57 F`. For a 170 m battalion that is about 270 m, which at 3.5 km/h is about 4.6 min. This is why the drill has the wheel pivot on a man who barely moves and the outer files lengthen their step.
- **Moving pivot** (the unit wheels about its centre): the outer file covers `π/2 · F/2`, about `0.79 F`, but at a fixed rate the centre must move. In practice the pivot is a moving file, so the cost is shared.
- Wheeling at double pace is the standard fix. The outer files at 120 paces/min (charge cadence) cover ground about 1.6 times faster than at ordinary cadence.

**Recommended (L):**
- Company (~50 m frontage) pivot wheel 90°, drilled at step: 40–60 s.
- Battalion (~170 m frontage) wheel 90° at step: 90–150 s (outer file at about 3.5–4 km/h, plus dressing).
- Battalion wheel under fire or on uneven ground: 150–300 s.
- Squadron (~60–80 m frontage at the trot): 30–60 s.

Confidence: low. The model should prefer the geometry above and apply a dressing penalty.

### 2.3 Ancient phalanx wheeling and turning

From the Wikipedia "Phalanx" page (https://en.wikipedia.org/wiki/Phalanx, **M**, citing Phifer 2012, Hanson 1991, Krentz & Kagan 2011, Dahm 2018):
- Hoplite files wheeled at Marathon (wings wheeled inward, per Krentz & Kagan 2011). No angles or times.
- A phalanx tends to drift to the right because each hoplite steps behind his neighbour's shield (Hanson 1991, pp. 91–92). **Use this as a disorder parameter** (see §6): a lateral drift per turn of order 0.2–0.5 of a file width is plausible (L).
- Oblique order at Leuctra is described by echelon (Dahm 2018). No times.
- Macedonian phalanx: depth typically 16 ranks (Phifer 2012, p. 207). Interval about 2 m in loose formation, 1 m in dense (figure captions, **M**). At 2 m interval and 16 ranks, a phalanx file spans about 32 m of depth.

**Recommended (L):** A phalanx wheel of 90° takes 60–120 s at walking pace for a 16-deep block with 2 m files.

---

## 3. Terrain

### 3.1 Multipliers available in the sources

The only quantitative terrain table found is Dupuy (1979), reproduced in the appendix (**H** as tabulated; secondary, not for formed bodies):

| Terrain | Multiplier (baseline rolling, bare = 1.00) |
|---|---|
| Flat, bare, hard ground | 1.05 |
| Flat, mixed vegetation | 0.90 |
| Rolling, mixed | 0.80 |
| Rolling, heavily wooded | 0.60 |
| Rugged, bare | 0.60 |
| Rugged, mixed | 0.50 |
| Rugged, heavily wooded | 0.40 |
| Swamp, mixed/open | 0.40 |
| Swamp, jungled | 0.30 |
| Urban | 0.70 |

Weather (Dupuy 1979, same appendix): dry 1.00; light rain/snow 0.80; heavy rain/snow temperate 0.60; heavy rain/snow in extreme heat or cold 0.50. These are for whole-army march rates. Use them as a sanity bound only.

Dupuy's table has no entries for ploughed ground, standing crops, sunken roads, streams, or slope. Those need the **L** values below.

### 3.2 Battle-specific evidence

**Waterloo, 18 June 1815 (ground, crops, mud):**
- Rye up to about 6 ft tall, which the front ranks of attacking columns had to trample down. A search hit (HistoryRise, "The Role of Terrain and Weather at Waterloo," https://historyrise.com/the-role-of-terrain-and-weather-in-the-battle-of-waterloo/, not fetched in full) is the closest match; **M**, single popular source for the infantry effect, needs checking against a scholarly account.
- High corn slowed the Guard's advance and gave Anglo-Allied troops concealment (same kind of popular source, **M**).
- Heavy rain the night before left standing water and mud; artillery sank into the mud, reducing accuracy and rate of fire (**M**, secondary summaries).
- Napoleon delayed giving battle until about noon to let the ground dry (**M**). Clausewitz's account, as summarised in a search result, suggests the delay was partly deliberate (corps left bivouacs late). Wikipedia's "Battle of Waterloo" page at https://en.wikipedia.org/wiki/Battle_of_Waterloo confirms the rain and mud for 17–18 June, but the fetch was truncated before the battle section, so the crop-height claim is not verified there.
- Cavalry: cuirassiers and Guard cavalry trotted through the rye (**M**). A critical account argues mud sapped French cavalry momentum (**M**, contested).

**Agincourt, 25 October 1415 (mud):**
- Popular sources say the mud turned the charge into a walk, that knights sank to their knees, and that falling knights could not rise easily (**M**, popular history: Ancient Origins, The Collector, National Archives summary). None gave measured rates.
- A GCSE revision source describes heavy wet clay soil (**M**).
- The Mail on Sunday essay argues armour created suction (**M**, contested, do not use as a parameter source).

**Cynoscephalae, 197 BC (slopes and broken ground):**
- Both armies marched along the slopes of the Cynoscephalae hills. Philip was reluctant to send the phalanx into "broken, hilly terrain," and the phalanx was driven back to the peaks and away from level ground (Wikipedia "Battle of Cynoscephalae," https://en.wikipedia.org/wiki/Battle_of_Cynoscephalae, **M**, citing The Past and Polybius).
- The right phalanx advanced down the ridge "at a slow pace." Other phalangites were still "in a column march" when they reached the ridge (**M**).
- Heavy rain during the night before the battle, then fog next morning hiding the hills and fields between the camps (**M**). The fog caused light infantry of both armies to collide in confused hand-to-hand fighting (**M**).
- The phalanx lost cohesion because the rear attack by a tribune's detachment of about 20 maniples was decisive (**M**).

**Pydna, 22 June 168 BC (rough ground):**
- Macedonians advanced toward the Roman centre at about 3 PM on the fighting day (**M**, Wikipedia "Battle of Pydna," https://en.wikipedia.org/wiki/Battle_of_Pydna, citing Livy in summary).
- The Romans retreated in planned order over rough ground to draw the pikes apart; the phalanx "lost its cohesion" as the ground became more uneven moving into the foothills (**M**).
- Battle lasted about an hour, with pursuit until nightfall (**M**).
- The Macedonian position was on a "fairly level plain" well suited to the phalanx (**M**).

**Austerlitz, 2 December 1805 (fog, Goldbach ravine, Pratzen slopes):**
- Morning mist mixed with campfire smoke hid Saint-Hilaire's and Vandamme's divisions on the flats east of the Goldbach (Sigler 2011, as summarised on https://www.napoleon.org/en/history-of-the-two-empires/articles/the-battle-of-austerlitz-and-the-principles-of-war/, **M**).
- Soult said his men needed about 20 minutes to reach the top of the Pratzen; the distance was about 2,000 m (Sigler 2011 footnote, **M**). Napoleon waited about 15 minutes before ordering the advance.
- A Russian battalion hidden on the far side of the Goldbach ravine ambushed the leading French battalion at the edge (**M**).
- The Pratzen ridge is about 5 km long, running from about 290 m to 325 m elevation (**M**). That implies an average gradient under 1% along its length; this is my arithmetic from the elevation span, not a source figure (**L**).

**Gaugamela, 331 BC (night march terrain):**
- No terrain or rate detail was usable from the sources reached.

### 3.3 Recommended terrain multipliers for formed bodies

These are speed multipliers on the formed-body speed in §1.3 (open ground column/line), with the disorder effect separated in §6.

| Terrain | Speed multiplier (range) | Disorder per 100 m of traverse (range) | Confidence |
|---|---|---|---|
| Hard flat open ground (reference) | 1.00 | 0 | M (Dupuy relative) |
| Ploughed field, dry | 0.60–0.80 | low | L |
| Ploughed field, wet / soft | 0.40–0.60 | medium | L |
| Standing crops (rye/wheat, >1.5 m) | 0.70–0.85 (line); 0.55–0.75 (dense column) | medium, rises with frontage | L; M for Waterloo narrative |
| Mud, churned by many feet/hooves | 0.40–0.60 | high | L; M for Agincourt, Waterloo |
| Wet meadow / marsh | 0.20–0.40 | very high | L |
| Woods, open (trees >10 m apart) | 0.50–0.70 | medium | L (Dupuy woods 0.60 scale) |
| Woods, dense | 0.30–0.50 | very high | L (Dupuy 0.40) |
| Orchards / hedges (line crossing a hedge) | 0.40–0.60 at the obstacle; 0.8 otherwise | high at the obstacle | L |
| Sunken road / deep ditch | 0.10–0.30 at crossing (band of 20–50 m) | very high | L |
| Stream, fordable (<1 m) | 0.30–0.50 at the crossing | high | L |
| Stream, unfordable | 0 (bridge only) | — | L |
| Rocky broken ground | 0.40–0.60 | high (phalanx: very high) | L; M for Cynoscephalae and Pydna |
| Slope 5–10% | 0.80–0.90 | low | L |
| Slope 10–20% | 0.60–0.75 | medium | L |
| Slope above 20% | 0.30–0.50 | high | L |
| Snow, deep (>30 cm) | 0.30–0.50 | high | L |
| Snow, light / crusted | 0.60–0.80 | medium | L |

Uphill attacks: no source gave a grade figure for formed infantry in combat. The table above encodes that a line can climb grades up to about 20% at reduced speed, with disorder rising sharply past about 10%. Confidence low.

Cavalry on slopes: a charge is usually made at a trot up to the final stretch (see §4.3), so the slope multiplier for cavalry should be stricter than for infantry. **L**: cavalry multiplier 0.5–0.7 on slopes over 10%.

---

## 4. Night and fog

### 4.1 Night marches

- Gaugamela: Arrian says Alexander began the night march about the second watch to arrive at dawn (Arrian Book III, section number not confirmed; quoted in Cambridge, "Stealing Victory at Gaugamela," https://resolve.cambridge.org/core/journals/greece-and-rome/article/stealing-victory-at-gaugamela-the-manipulation-of-time-in-arrians-narrative/75E7BBB9CC84D6E995F9415674F6C935, **M**). The same article says Arrian blurs the chronology of the night advance, so the timing is uncertain. A stadia-per-hour figure for the night march was not recovered.
- A 2022 Antichthon paper (https://www.cambridge.org/core/journals/antichthon/article/abs/alexander-the-great-in-mesopotamia-in-331-bce/8BCEBE84B2450518744CF340ED21AFC7) argues the Macedonian marching rate was not slow, against Atkinson's reading of Curtius. **M**.
- Curtius's 80 stadia figure (4.9.10) appears to refer to Darius's advance, not Alexander's night march (per the same search summary). Do not use it as a night rate.

**Recommended (L):** Night march rate about 0.5–0.7 of the day rate for the same column, with a stop every 2–3 hours for closing up. Night formation drift should be double the day value. Lines should not attempt a night advance across unknown ground at more than 2 km/h.

### 4.2 Fog

- Austerlitz: the fog and smoke delayed visibility, and the French columns crossing the Goldbach did so before daylight; the Allied columns moved about 0830 (Sigler 2011, as summarised, **M**). The sources disagree on when the fog lifted (roughly 0800–0900, **M**).
- Cynoscephalae: the fog caused light infantry collisions and delayed reserves until it cleared (Wikipedia Cynoscephalae, **M**).

**Recommended (L):** In fog with visibility under 200 m, formed bodies move at 0.5 of their clear-weather speed and suffer a disorder jump; a line cannot re-dress. Fog should also delay the commitment of reserves by the time the model sets for the fog to clear (30–60 min typical in morning fog).

### 4.3 Cavalry gait speeds (for completeness)

- Trot: 7.8–14 km/h; gallop: 13.3–19 km/h. These come from a forum compilation (https://forum.slitherine.com/viewtopic.php?p=886331) that cites a French academic text on OpenEdition (https://books.openedition.org/pur/132756), which was not opened. **M-low**.
- Wikipedia "Horses in the Napoleonic Wars" gives a maximum charge speed of 20 km/h, tagged [citation needed] (https://en.wikipedia.org/wiki/Horses_in_the_Napoleonic_Wars). **M-low**.
- Charges usually began at a walk, then trot, then gallop over the last 100 m (secondary summary, **M**).

---

## 5. Passage of lines and congestion

### 5.1 What the sources say

- Roman manipular passage: the spaced maniples let retreating troops disengage through the gaps (Cynoscephalae, as summarised on the Wikipedia page above, **M**). No timings given.
- Napoleonic passage of lines (Albuera, a French account summarised in a Napoleonic-tactics essay): described as difficult, but no timings in the excerpt reached (**M**).
- Disorder in line changes: broken first-line battalions running back through the second line and disordering it, with fleeing troops causing panic in the second line (a tactics article, **M**). Jomini is quoted on wavering and disorder in continuous lines (**M**).
- Quatre Bras: Picton's division was expected to suffer disorder in attack waves; several British regiments were thrown into disorder and a battery overrun (**M**).

No timing for passage of a battalion through intervals was found.

### 5.2 Recommended values (L)

| Event | Time / effect | Confidence |
|---|---|---|
| Battalion passes through open intervals of a line (one-off) | 60–120 s dressing time, no casualties if the friendly unit holds | L |
| Battalion passes through a line that is under fire or in melee | 2–4 min; disorder on both units | L |
| Routing unit enters a friendly line | immediate disorder of the receiving unit by 1 level; 2–5% casualties from panic | L |
| Routers passing through a formed block (in deep order) | disorder spreads to adjacent files, 1–2 min to recover | L |
| Phalanx passes through a phalanx | not feasible; treat as blocked until the front rank thins | L |

---

## 6. Artillery movement

### 6.1 What the sources give

- Unlimbering time: "usually less than one minute" (search summary on Napoleonic artillery, https://www.wtj.com/articles/napart, **M**). This is the only figure found.
- Foot artillery moved at infantry pace; horse artillery crews dismounted to unlimber and fire rapidly (https://www.napoleon-series.org/military-info/organization/France/Artillery/c_artilleryhorses.html and https://www.wtj.com/articles/napart, **M**).
- Prolonge: a rope of about 30 ft used to tow the gun when retiring or to cross difficult ground (**M**, search summary).
- Field artillery could keep up with the army in good weather at about 10–15 mi/day; a British 6-pounder and limber occupied about 60 ft of road in transit (**M**, search summary).
- Artillery train pace 10–12 mi/day (Chandler 1966; Dupuy 1979, as tabulated in the appendix, **H** as tabulated).
- Horse artillery used 6-pounders with six horses; British 9-pounder horse batteries used eight horses for extra speed (Wikipedia "Horses in the Napoleonic Wars," **M**).
- Artillery horses: heavy guns needed 12 horses; battery of six guns required 160–200 horses (Nofi, *The Waterloo Campaign*, pp. 128–130, as cited on the Wikipedia horses page, **M**).
- Mud at Waterloo: artillery sank and fire slowed (**M**, see §3.2).

### 6.2 Recommended values (L)

| Parameter | Value | Range | Confidence |
|---|---|---|---|
| Foot battery unlimber (guns off limbers, in action) | 45 s | 30–60 s | M for upper bound (<1 min), L otherwise |
| Foot battery limber (prepare to move) | 60 s | 40–90 s | L |
| Horse battery unlimber | 20–30 s | 15–40 s | L |
| Horse battery limber | 30–45 s | 20–60 s | L |
| Gun manhandling (no team), flat dry | 0.3 m/s | 0.2–0.5 m/s | L |
| Gun manhandling, mud | 0.1 m/s | 0.05–0.2 m/s | L |
| Gun team speed, road, trot | 2.5 m/s | 2–3.5 m/s | L |
| Gun team speed, mud / churned ground | 1.0 m/s | 0.5–1.5 m/s | L |
| Gun team in mud, stall risk | stall probability per 100 m: 10% at moderate mud, 30% in deep mud | — | L |
| Artillery speed as a fraction of infantry formed speed | 0.5–0.8 on open ground; 0.3–0.5 in mud | — | L |

Confidence for all artillery values except the "under a minute" unlimbering upper bound is low. A proper source would be a period drill manual, such as the Gribeauval, Austrian or British regulations, none of which were reached.

---

## 7. Recommended model table (summary)

Speeds are fractions of the formed-body reference speed (3.5 km/h drilled step, §1.1) unless stated.

| Parameter | Recommended value | Range | Confidence |
|---|---|---|---|
| Drilled step speed, infantry | 3.5 km/h | 3.2–4.0 km/h | H (cadence) |
| Infantry line, open ground | 0.80 | 0.70–0.85 | L |
| Infantry column, road | 0.95 | 0.90–1.00 | L |
| Infantry column, open ground | 0.85 | 0.75–0.90 | L |
| Dressing halt (per halt) | 10 s | 5–20 s | L |
| Dressing halt frequency | every 150 m | every 100–200 m | L |
| Company wheel 90° (pivot, step) | 50 s | 40–60 s | L |
| Battalion wheel 90° (pivot, step) | 120 s | 90–150 s | L |
| Battalion wheel under fire or rough ground | 240 s | 150–300 s | L |
| Squadron wheel 90° (trot) | 45 s | 30–60 s | L |
| Phalanx wheel 90° (16 deep, 2 m files) | 90 s | 60–120 s | L |
| Terrain: ploughed dry | 0.70 | 0.60–0.80 | L |
| Terrain: ploughed wet | 0.50 | 0.40–0.60 | L |
| Terrain: standing crops, line | 0.78 | 0.70–0.85 | L (M for Waterloo) |
| Terrain: mud (churned) | 0.50 | 0.40–0.60 | L (M for Agincourt, Waterloo) |
| Terrain: woods open | 0.60 | 0.50–0.70 | L (Dupuy-scaled) |
| Terrain: woods dense | 0.40 | 0.30–0.50 | L (Dupuy-scaled) |
| Terrain: hedge crossing (at obstacle) | 0.50 | 0.40–0.60 | L |
| Terrain: sunken road crossing band | 0.20 | 0.10–0.30 | L |
| Terrain: ford crossing band | 0.40 | 0.30–0.50 | L |
| Terrain: slope 5–10% | 0.85 | 0.80–0.90 | L |
| Terrain: slope 10–20% | 0.65 | 0.60–0.75 | L |
| Terrain: slope >20% | 0.40 | 0.30–0.50 | L |
| Terrain: rocky broken ground | 0.50 | 0.40–0.60 | L (M for Cynoscephalae) |
| Terrain: snow deep | 0.40 | 0.30–0.50 | L |
| Night march vs day | 0.60 | 0.50–0.70 | L |
| Fog, visibility <200 m | 0.50 | 0.40–0.60 | L |
| Cavalry trot | 11 km/h | 8–14 km/h | M-low |
| Cavalry gallop | 16 km/h | 13–19 km/h | M-low |
| Cavalry charge, final 100 m at gallop | 16 km/h | 13–20 km/h | M-low |
| Passage of lines, open intervals | 90 s | 60–120 s | L |
| Passage of lines, under fire | 3 min | 2–4 min | L |
| Foot battery unlimber | 45 s | 30–60 s | M upper bound |
| Horse battery unlimber | 25 s | 15–40 s | L |
| Gun team speed, road | 2.5 m/s | 2–3.5 m/s | L |
| Gun team speed, mud | 1.0 m/s | 0.5–1.5 m/s | L |

Disorder rates (per 100 m of formed traverse, beyond the speed effect) are given as qualitative tiers in §3.3 (low, medium, high, very high). A numeric scale is not supported by any source found, so the model should map low/medium/high/very high to roughly 0.5, 1.0, 2.0, 4.0 disorder units per 100 m, and the mapping itself is **L**.

---

## 8. Gaps and next steps

1. Obtain the 1791 French regulation text and the 1808 regulation via the French Ministry of Defence digital library (search hits listed the catalogue entry only) or Gallica. This would settle the cadence, the wheel, and the dressing values.
2. Read Chandler, *The Campaigns of Napoleon* (1966), and Nafziger's *Napoleonic Infantry Tactics* for the wheel and passage-of-lines timings. Neither was accessed directly; figures are via the appendix.
3. Read Sigler (2011) on Austerlitz for the exact fog and timing sequence.
4. Read Bosworth's *Historical Commentary on Arrian* (pp. 285–313 for Book III) and Atkinson's commentary on Curtius for Gaugamela night-march rates.
5. Read Phifer (2012) and Hanson (1991) on phalanx depth and drift.
6. Check whether an existing file, `docs/research/terrain_movement.md`, in this repo overlaps with these values. It was not read in this session.

---

## 9. Sources cited

Primary/classical (cited second-hand only; not read in this session):
- Arrian, *Anabasis* Book III (Gaugamela); Vegetius, *Epitoma rei militaris* (marching rates; chapter reference from memory).

Secondary, reproduced in this session:
- Nafziger, G. (1996), pace cadences and battalion frontages, as tabulated in https://lerugray.github.io/wargame-design-book/appendix_d_march_rates.html
- Dupuy, T.N. (1979), terrain and weather multipliers, as tabulated in the same appendix.
- Chandler, D. (1966), Napoleonic army rates; Engels, D. (1978), Macedonian marching rates; Van Creveld, M. (1977), early-modern army rates; Roth, J. (1999), Roman march types; Duffy, C. (1974, 1987), 18th-century march rates; May, A. (2007), Mongol cavalry rates; all as tabulated in the appendix above (full titles not checked).
- Vicomte de Noailles to Alexander Hamilton, 9 May 1800, https://founders.archives.gov/documents/Hamilton/01-24-02-0384
- Sigler (2011) on Austerlitz, as summarised at https://www.napoleon.org/en/history-of-the-two-empires/articles/the-battle-of-austerlitz-and-the-principles-of-war/
- Nofi, A., *The Waterloo Campaign*, pp. 128–130 (year not checked), as cited on https://en.wikipedia.org/wiki/Horses_in_the_Napoleonic_Wars
- Phifer (2012, p. 207); Hanson, V.D. (1991, pp. 88–92); Krentz & Kagan (2011); Dahm (2018); Goldsworthy (p. 102), as cited on https://en.wikipedia.org/wiki/Phalanx (full titles not checked)
- Simms, 2014, p. 29; Mikaberidze, 2020, on the 17–18 June 1815 ground, as cited on https://en.wikipedia.org/wiki/Battle_of_Waterloo

Web pages (secondary, popular or re-enactment; use only for orientation):
- https://en.wikipedia.org/wiki/Napoleonic_tactics
- https://en.wikipedia.org/wiki/Battle_of_Waterloo (truncated read)
- https://en.wikipedia.org/wiki/Battle_of_Cynoscephalae
- https://en.wikipedia.org/wiki/Battle_of_Pydna
- https://en.wikipedia.org/wiki/Phalanx
- https://en.wikipedia.org/wiki/Horses_in_the_Napoleonic_Wars
- https://historyrise.com/the-role-of-terrain-and-weather-in-the-battle-of-waterloo/
- https://resolve.cambridge.org/core/journals/greece-and-rome/article/stealing-victory-at-gaugamela-the-manipulation-of-time-in-arrians-narrative/75E7BBB9CC84D6E995F9415674F6C935
- https://www.cambridge.org/core/journals/antichthon/article/abs/alexander-the-great-in-mesopotamia-in-331-bce/8BCEBE84B2450518744CF340ED21AFC7
- https://www.armyheritage.org/wp-content/uploads/ref-bibs/subjects/Marching/Marching%20Rates.pdf
- https://www.wtj.com/articles/napart
- https://www.napoleon-series.org/military-info/organization/France/Artillery/c_artilleryhorses.html
- https://forum.slitherine.com/viewtopic.php?p=886331 (forum compilation, low reliability)
- https://www.austerlitz.org/en/?p=124 (re-enactment blog)
