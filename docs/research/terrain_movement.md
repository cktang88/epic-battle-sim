# Terrain, Movement and Environment: Research Notes for the Battle Simulator

Scope: movement rates, terrain effects, cover and concealment, environment, and fatigue, with parameters for a heightmap-plus-terrain-type engine that aggregates units as rectangles.

Confidence tags: [S] = sourced in this search (see Sources), [E] = my estimate or design proposal with no direct source, [U] = source conflict or weak evidence. Numbers tagged [E] should be treated as placeholders to be calibrated.

---

## 1. Marching rates

### 1.1 Napoleonic infantry cadence
- British 1807-era manual: ordinary step 75 paces/min at 30 in (about 187 ft/min, 62.5 yd/min); quick step 108 paces/min (90 yd/min); "wheeling or quickest" 120 paces/min (100 yd/min). [S]
- Nafziger-derived cadences (ft/min): British 188 ordinary, 270 quick; French 165–195 ordinary to route, 217 accelerated, 260 charge; Prussian 156 ordinary, 225 quick; Austrian 188–219, 250 double; Russian 150–175 slow, 250–275 quick. [S]
- Sustainability: 75/min can be held for long periods; 108/min for short periods on good ground; 120 is a burst rate that disorders units if held. [S, one wargaming source, treat as opinion]
- Battalion line frontage: about 560–760 ft depending on nation and date (British 640 ft in 1792; French 480 ft in 1808; Prussian 344 ft in 1808). [S]

### 1.2 Sustained march distances (miles/day unless noted)
- Napoleonic corps sustained: 15; forced (several days): 20–25; extreme (Davout to Austerlitz, ~70 mi/48 h): 30+. Artillery train: 10–12. Cavalry strategic: 25–30, up to 50 in pursuit. [S, Chandler/Dupuy as summarized]
- Campaign averages, km/day (Dupuy 1979): Marengo 11, Ulm 22, Jena 23, Friedland 23, Aspern-Wagram 14, Russia 1812 12, Lützen-Bautzen 15. [S]
- Napoleonic advance rates are dominated by rest days and combat days, so the campaign average is roughly half the march rate. [E]
- American Civil War: infantry 10–15 mi/day on good roads, 20–25 forced (unsustainable beyond 2–3 days); cavalry 25–35, forced 40+; wagons 10–15 on good roads, 5–8 on bad roads or mud. [S, secondary]
- WWI approach march on road 15–20 mi/day; tactical advance under fire 1–5. [S]
- WWII: infantry on road 15–20, cross-country 10–15; armour on road 30–50 but 5–15 against organized defense; FM 101-10 (1959) combat advance 12–15 light resistance, 3–6 heavy. Administrative road moves for armour 100–150 mi/day, cross-country 50–75. [S]

### 1.3 Cavalry and horse gaits
- Biological gait speeds: walk about 6 km/h (5.6–8); trot 9–12; canter 16–27 (highly variable); gallop about 45 average, sprint peaks far higher. [S, Wikipedia-type sources; wide variance]
- Military manual values (walk about 6.4 km/h / 4 mph, trot about 8 mph, gallop 14–16 mph) are widely quoted in wargaming literature but I did not verify them against a primary manual. [U]
- Horse endurance data for daily distance was not found. Mongol cavalry: 30–40 mi/day normal, 60–80 forced, 3–5 remounts per warrior [S, May 2007]. Use Section 6 placeholders for horses. [E]

### 1.4 Artillery
- Horse artillery should be modelled as cavalry-speed on road and roughly cavalry-speed-minus-20% off road, with a 10–12 mi/day train constraint for sustained movement. Foot artillery follows the infantry column. Napoleonic artillery train is the pacing element of a corps column. [S for train rate; E for horse artillery split]

---

## 2. Terrain movement multipliers

Dupuy's terrain multipliers (1979, as reproduced in the Appendix D source) use rolling bare ground as 1.00 and are tuned for whole-formation daily rates. [S]

| Terrain (Dupuy) | Multiplier |
|---|---|
| Flat, bare, hard | 1.05 |
| Flat desert | 0.95 |
| Flat, mixed vegetation | 0.90 |
| Rolling, bare (baseline) | 1.00 |
| Rolling, mixed | 0.80 |
| Rolling, heavily wooded | 0.60 |
| Urban | 0.70 |
| Rugged, bare | 0.60 |
| Rugged, mixed | 0.50 |
| Rugged, heavily wooded | 0.40 |
| Swamp, mixed/open | 0.40 |
| Swamp, jungled | 0.30 |
| Dunes | 0.30 |

Weather multipliers (Dupuy 1979): dry temperate 1.00; dry extreme heat or cold 0.90; light rain/snow 0.80; heavy rain/snow temperate 0.60; heavy rain/snow extreme 0.50. [S]

Use these as the daily-scale rates. For minute-scale movement within a tick, see Section 2.3 for slope and Section 3 for the wet-ground penalty.

### 2.1 Road versus off-road
- Foot on road vs cross-country: roughly 1.3–1.5x (15–20 vs 10–15 mi/day WWII). [S, secondary]
- Wheeled supply on mud falls to about 0.4–0.6x of good-road speed (5–8 vs 10–15). [S]
- Columns on roads: a column's speed is set by its slowest element and its length. Napoleonic corps columns were many miles long, so a corps on one road is a road-capacity problem, not a unit-speed problem. [E on capacity model]

### 2.2 Line versus column
- Line formation: frontage-limited; movement is slowed to dressing pace, and a line of 640 ft frontage with 75/min ordinary step moves at the same speed as the column but with a much higher cohesion cost. [E]
- Column of route: fastest on road; cohesion cost depends on sight lines. Disorder accumulates faster when a column leaves a road. [E]

### 2.3 Slope
Tobler's hiking function (Eduard Imhof's data, Waldo Tobler's form):

W(S) = 6 · exp(−3.5 · |S + 0.05|) km/h, S = rise/run.

- Flat: about 5.0 km/h. Peak about 6 km/h at S = −0.05 (a mild downhill, about −2.86°). [S]
- Naismith's rule (original): 1 hour per 3 miles on the map plus 1 hour per 2,000 ft of ascent; metric restatement about 5 km/h flat plus about 10 min per 100 m ascent. Naismith ignores descent. [S]
- A 2023 arXiv study (2303.16065) tested these on about 88,000 km of UK GPS tracks and found Tobler's peak on mild descent is unrealistic for many walkers. [S]

For a battle simulation, I recommend Tobler for infantry on foot, with a floor on speed so descents do not become free:

v_foot(S) = v_flat · max(0.25, exp(−3.5 · |S + 0.05|) / exp(−3.5 · 0.05)) for S in [−0.3, +0.5] [E]

Cavalry and wheeled/tracked vehicles should use a steeper slope penalty because they cannot gain speed on descent without losing control. Proposed:

- Horse: v = v_flat · max(0.2, 1 − 2.5 · max(0, S)) for uphill; downhill capped at 1.0 · v_flat. [E]
- Wheeled: v = v_flat · max(0.1, 1 − 4 · max(0, S)) uphill; downhill at most 1.1 · v_flat on road only. [E]
- Tracked: v = v_flat · max(0.1, 1 − 2 · max(0, S)) uphill; slope above about 0.6 (31°) is impassable for most vehicles. [E]

### 2.4 Specific obstacles
- Fords: crossing speed for infantry in waist-deep water is typically a fraction of dry speed. Wargaming rule of thumb: 0.5x; no source confirmed. [E]
- Marsh/swamp: Dupuy 0.3–0.4. [S]
- Forest: Dupuy 0.4–0.6 for heavily wooded; infantry can keep close order along paths, so a path cell should carry road-like movement. [E on path rule]
- Hedges, walls, sunken roads: mainly a cohesion and LOS question, not a speed one. A hedgerow requires a breach or a gap; crossing a hedge at a non-gap point should cost 2–4 minutes per unit. [E]

---

## 3. Mud, rain and ground state

- Agincourt (1415): accounts describe a ploughed, rain-soaked field, churned by the French advance and an earlier cavalry charge. The armour-exhaustion claim (plate suction, men unable to rise) is popular but contested; a Birkbeck Journal of Medical Humanities article argues the deterministic conclusions of a recent study are too strong. [S; U on fatigue]
- Waterloo (18 June 1815): heavy rain on 17 June and overnight left the fields soft. Napoleon's delay of the main attack to around midday is widely reported, with Hougoumont engaged from about 11:00. Heavy guns reportedly sank in mud, reducing rate of fire and accuracy. The "waiting for the ground to dry" motive is repeated in popular sources and is not settled. [S; U on causation]
- Dupuy's rain multiplier (0.6 for heavy rain, temperate) is a daily-scale number and is too coarse for a mud model. [S/E]

Proposed ground-state model:

- Ground wetness W in [0,1], rising by 0.1 per hour of steady rain and drying at a rate that depends on soil (clay: 0.02/h; loam 0.04/h; sand 0.08/h in dry air). [E]
- Movement multiplier for infantry: m_mud = 1 − 0.4·W on open ground, 1 − 0.6·W on ploughed clay. [E]
- Artillery: wheeled guns and limbers get m = 1 − 0.7·W; heavy guns in clay stop at W > 0.7 until a hard-ground cell is reached. Rate-of-fire multiplier 1 − 0.3·W. [E]
- Ricochet and fire suppression: wet ground absorbs round shot. Bounce (ricochet) effect is reduced by a factor of about 0.5 on soft ground, which affects the area-of-effect of artillery; I did not find a quantitative source. [E]

---

## 4. Linear obstacles, towns, and sunken roads

### 4.1 Sunken roads (hollow ways)
- The Chemin d'Ohain at Waterloo was a sunken lane whose hedges limited what attackers could see and disrupted cohesion at the moment of attack. Sources disagree on its exact position relative to La Haye Sainte. [S; U on geometry]
- Modelling: a sunken road cell is a depression of 1.0–2.5 m relative to adjacent cells. Units inside it have LOS blocked from outside beyond about 15–30 m for a standing man. Units in it get a small-arms cover factor of about 1.5–2 vs frontal fire, and the lane is a cohesion hazard when crossed. [E]

### 4.2 Stone walls and hedges
- Gettysburg: the Angle wall was built by local farmers, originally 2–3 ft high, and was used by both sides for cover. [S]
- Fredericksburg (1862): a stone wall sheltered Confederates, with about 300 hit against about 8,000 Union casualties. This is an exposure ratio, not a protection factor, and should not be used to calibrate. [S; U]
- Model: a 0.6–0.9 m wall gives a prone or kneeling defender cover against direct fire, and little against plunging artillery. Treat as a linear LOS blocker at 1.0 m height. [E]

### 4.3 Towns and buildings
- Hougoumont (Waterloo) was a walled château complex with a small orchard and a hedge line; the French attack began about 11:00 and the defense relied on loopholed walls and buildings. [S]
- La Haye Sainte: a farm complex; the defenders' position was held partly by barricade and a loopholed wall. [S, general]
- Urban and built-up cells: Dupuy multiplier 0.7. Buildings give high cover against small arms (factor 3–5 for inside, loopholed), but blocking artillery LOS only when the building is intact. [E on factors]

### 4.4 Hedgerows and bocage (Normandy 1944)
- Sight lines were very short and the bocage sharply reduced effective weapon ranges. Allied advance estimates proved too optimistic; the campaign took about 8 weeks to break out. [S]
- No source gave infantry advance in yards/day or tank cross-country speed for the bocage. Use Dupuy's "rolling, heavily wooded" (0.6) for infantry and 0.3–0.4 for armour in fields with banks. [E]

### 4.5 Beaches and obstacles (Omaha, 6 June 1944)
- Tidal flat was wide and open with no cover; obstacles in the intertidal zone (four lines reported) were impassable at high tide for many craft. [S]
- Shelf of about 200 yd between sea wall and bluffs; bluffs 100–170 ft high; mines on the bluff slopes and wire behind the shingle. [S]
- Casualties: Britannica reports about 2,400 US casualties; other sources give "over 2,000" for the first day, with definitions varying (wounded, missing, killed). [S; U on totals]
- Model: beach cells with movement multiplier 0.4 on sand and 0.2 under fire-zone obstacles; obstacles as blocked cells with a tide-dependent passability flag. [E]

---

## 5. Cover, concealment and LOS

### 5.1 Reverse-slope defence (Wellington)
- Most of Wellington's infantry stood behind the Mont-Saint-Jean crest, with Foot Guards lying down until the French columns were close. Artillery shot overshot the crest or struck the slope. [S; standard in literature, specifics unverified]
- Modelling: a unit on the reverse slope behind a crest of height h_c relative to the attacker's gun LOS gets an artillery cover factor of 2–4 (prone infantry) because direct fire is blocked and only plunging fire reaches them. Units visible to guns but on the reverse side of a crest get the crest's cover only for direct-fire arcs. [E]
- LOS test: a target is hidden from an observer if the sightline passes below the blocking height at any intermediate cell. Blocking heights below: infantry standing 1.8 m, prone 0.3 m, mounted 2.5 m, guns 1.2 m.

### 5.2 Uphill and downhill melee
- Historic doctrine (and many wargame rules) gives an uphill attacker a penalty and a downhill charge a bonus. Quantitative evidence is thin. [U]
- Proposed: melee attack modifier = 1 + 0.15 × (height delta in m / 5), capped at ±0.3, applied to the attacker's combat value. Downhill charging cavalry: +0.1 cap. [E]

### 5.3 Rough terrain and cohesion
- Cohesion loss scales with terrain roughness and formation depth. Moving in line over rough ground: cohesion disorder rate of about 0.02–0.05 per minute depending on roughness. Column in rough ground: 0.03–0.06 per minute. [E]
- Note: the Dupuy advance-rate verities say closed, wooded, and urban terrain are harder to advance through than open ground, consistent with these magnitudes. [S, qualitative]

### 5.4 Concealment
- Fog and smoke give concealment, not protection. Concealment reduces the range at which units are targeted; it does not reduce damage. [E]
- Austerlitz (2 December 1805): dense morning fog hid Soult's IV Corps in the Goldbach valley; a claim that visibility was around ten paces comes from secondhand accounts. Sources conflict on when the Pratzen heights were taken (around 08:00 to 09:30) and when the fog lifted (around 08:00 to 08:30). Napoleon's "about twenty minutes" exchange with Soult is attributed to Thiébault and is reported, not verified. [S; U]

### 5.5 Cover factors (design table in Section 7)
- Dupuy's Quantified Judgment work found defenders in field fortifications historically gained substantial advantage and attackers were significantly slowed. The actual protection-factor values were not confirmed in this search; the 1986 HERO handbook (ADA278728) and Dupuy's *Numbers, Predictions and War* are the places to check. [S for the qualitative claim; U for numbers]

---

## 6. Environment

### 6.1 Daylight and dawn/dusk
- Waterloo, 18 June 1815 (about 50.7°N): sunrise roughly 04:50 local, sunset around 21:30. [E, computed approximately; verify]
- Austerlitz, 2 December 1805 (about 49.1°N): sunrise roughly 07:30, sunset around 16:30 local. [E, verify]
- Night movement: Dupuy's advance-rate verities give night movement as slower than day. Proposed: night speed multiplier 0.5 for infantry without guides, 0.7 with a moon or lantern-lit road, 0.3 for cavalry off road. [E]
- Visibility at night: 50–100 m for a human observer without lights; flash at night gives artillery a detection cue. [E]

### 6.2 Fog and smoke
- Napoleonic and Civil War fields were commonly choked by black-powder smoke. I did not find a study of wind direction clearing or concentrating smoke. [U]
- Proposed smoke model: smoke density per cell rises with rounds fired and decays with wind speed w (m/s): decay rate k = 0.05 + 0.05·w per minute, so a 5 m/s wind clears smoke in about 6–7 minutes. Calm air keeps smoke over the field for 15–30 minutes. [E]
- Smoke blocks LOS above a density threshold; it does not block sound, which is how commanders read a battle. [E]

### 6.3 Rain, heat and humidity
- Rain: see Section 3. Heavy rain reduces visibility and musket effectiveness (wet priming). [E on effect size]
- Heat: a 2020s heat-chamber loaded-march study found core temperature kept rising under uncompensable heat stress and few participants completed 60 min of marching, with experience a strong factor. [S]
- Dehydration: 2% body-mass loss degrades physiological and metabolic function; core temperature rises 0.15–0.20 °C per 1% body-mass loss (commonly cited consensus). Prolonged high sweat loss can produce 2–8% body-mass loss (DTIC 1996). [S, secondary]
- Heat multiplier for infantry on march (proposed): 1.0 below 25 °C, linearly to 0.8 at 35 °C and 0.7 at 40 °C with full pack. [E]

### 6.4 Visibility ranges by era (proposed, [E] unless noted)

| Era | Clear day, ground-level | Smoke / fog | Night, unaided | Notes |
|---|---|---|---|---|
| Napoleonic | 1–2 km for unit-scale shapes | 50–200 m in dense smoke or fog | 100 m, lantern-lit roads to 300 m | Musket aimed fire range 100–150 m [E]; smoke from rounds fired |
| ACW | 1.5–3 km open | 100–300 m | 100 m | Rifled muskets extend effective range |
| WWII | 3–5 km open | 200–500 m (smoke screens) | 300 m with illumination | Bocage cells: 20–50 m sight lines |

---

## 7. Fatigue

### 7.1 Sourced facts
- Forced marches (20–25 mi/day Napoleonic) are sustainable for several days; Civil War forced marches (20–25) unsustainable beyond 2–3 days without heavy straggling. [S]
- Kluck's First Army in August 1914: sixteen consecutive marching days before the Marne, physically spent. [S, Tuchman]
- WWII armour combat advance degraded to 5–10 mi/day by autumn 1941 as logistics broke down. [S]
- Anzio: combat effectiveness degraded measurably below 65% supply delivery. [S, Dupuy]
- Dupuy admitted he did not study fatigue's effect on advance rates directly; he assumed it degrades advance rates as much as weapons effectiveness. [S]
- Supply constraints: pack animal consumes about 20 lb/day of its cargo; practical supply radius 75–100 mi from a fixed depot (5–7 march days). [S, Van Creveld/Engels as summarized]

### 7.2 Proposed model
Let F be fatigue in [0,1].

dF/dt = a_m · L_m + a_c · L_c − r_rest · F − r_contact · F

- L_m: march load factor = (speed / nominal speed) × (1 + heat_term) for the time spent marching, capped at 1.5. [E]
- L_c: combat load factor, 0 outside contact, 1 under fire, 0.5 in skirmish. [E]
- a_m = 0.04 per hour of normal march (about 15 mi/day equivalent); a_m = 0.10 per hour of forced march. [E]
- a_c = 0.15 per hour in contact. [E]
- r_rest = 0.08 per hour of halted rest; r_contact = 0.00 (no recovery in contact). [E]

Effects:
- Movement speed multiplier: 1 − 0.3 · F. [E]
- Cohesion disorder rate multiplier: 1 + 1.0 · F. [E]
- Combat value multiplier: 1 − 0.25 · F for infantry, 1 − 0.35 · F for cavalry (horses are more fatigued than men). [E]
- Units with F > 0.8 must halt or risk straggling at 2% strength per hour. [E]

Horse fatigue (cavalry and horse artillery): separate state H, with a_h = 0.06 per hour of trot or faster, 0.02 per hour walking, recovery 0.05 per hour of grazing/feeding, and a remount threshold at H > 0.8. Mongol-style remounts of 3–5 per warrior are the historical extreme. [E on coefficients; S on remount counts]

Sample check: an infantry unit marching 15 hours at normal pace (a_m = 0.04) reaches F = 0.6 before combat; with 6 hours of rest at 0.08/h it recovers about 0.4 back. Neither number is validated against data.

---

## 8. Limitations and gaps

- Most numbers in Sections 2–6 marked [E] are design proposals, not sourced. Calibrate against Dupuy's *Understanding War* (1987, pp. 158–163 on advance rates) and *Numbers, Predictions and War* (1979), and against a primary-source study of Waterloo or Austerlitz if one can be obtained.
- Cover and protection factors for fieldworks and buildings were not confirmed from any source here.
- No source for bocage infantry or tank speeds in yards/day; no source for cavalry field-manual daily distances; no source for smoke-wind interaction.
- Popular sites (historyrise.com, Rallypoint, Minute Mirror, Drinks Business) were used only to identify claims, not as evidence.
- The Mail on Sunday "plate suction" claim is journalistic and should not be modelled.

---

## Simulation parameters

### A. Terrain-type table
Columns: move multiplier (relative to flat, bare, daytime, dry) for foot / horse / wheeled / tracked; cover vs small arms (protection factor, 1 = none); cover vs artillery (protection factor); concealment (0–1); LOS blocking height (m); cohesion disorder per minute when moving (line / column).

| Terrain | Foot | Horse | Wheeled | Tracked | Cover SA | Cover Arty | Conceal | LOS block (m) | Disorder/min line / column |
|---|---|---|---|---|---|---|---|---|---|
| Flat, hard, bare | 1.00 | 1.00 | 1.00 | 1.00 | 1.0 | 1.0 | 0.0 | 0 | 0.00 / 0.00 |
| Flat, mixed crop | 0.90 | 0.85 | 0.80 | 0.85 | 1.1 | 1.0 | 0.3 | 0.5 | 0.00 / 0.01 |
| Rolling, bare | 1.00 | 0.90 | 0.85 | 0.95 | 1.2 | 1.1 | 0.1 | 0 | 0.00 / 0.00 |
| Rolling, hedged / enclosed | 0.80 | 0.45 | 0.40 | 0.70 | 1.5 | 1.3 | 0.5 | 1.5 | 0.02 / 0.01 |
| Rolling, wooded | 0.60 | 0.35 | 0.30 | 0.55 | 1.8 | 1.5 | 0.7 | 4 | 0.03 / 0.02 |
| Rugged, bare | 0.60 | 0.50 | 0.35 | 0.60 | 1.4 | 1.3 | 0.2 | 1 | 0.03 / 0.03 |
| Forest, dense | 0.40 | 0.20 | 0.10 | 0.35 | 2.5 | 2.0 | 0.9 | 8 | 0.05 / 0.04 |
| Marsh / swamp | 0.30 | 0.20 | 0.10 | 0.20 | 1.2 | 1.0 | 0.4 | 0.5 | 0.06 / 0.06 |
| Ploughed clay (dry) | 0.70 | 0.55 | 0.45 | 0.70 | 1.1 | 1.0 | 0.0 | 0 | 0.03 / 0.03 |
| Sunken road / hollow way | 0.90 | 0.40 | 0.45 | 0.70 | 2.0 | 1.5 | 0.8 | 1.5 | 0.04 / 0.03 |
| Stone wall (per cell, linear) | 0.20 (crossing) | 0.10 | 0.00 | 0.00 | 1.8 | 1.2 | 0.4 | 1.0 | 0.05 / 0.00 |
| Hedgerow / bocage | 0.25 (crossing) | 0.10 | 0.05 | 0.05 | 2.0 | 1.3 | 0.7 | 2.0 | 0.06 / 0.00 |
| Built-up (town, farm) | 0.70 | 0.20 | 0.15 | 0.30 | 3.0 | 2.0 | 0.8 | 6 | 0.04 / 0.04 |
| Reverse slope (prone behind crest) | 1.00 | 0.90 | 0.85 | 0.95 | 1.5 | 3.0 | 0.6 | crest h_c | 0.00 / 0.00 |
| Beach, sand | 0.40 | 0.30 | 0.20 | 0.40 | 1.0 | 1.0 | 0.0 | 0 | 0.02 / 0.02 |
| Mud (W = 1, see Sec. 3) | 0.50 | 0.35 | 0.25 | 0.40 | 1.0 | 1.0 | 0.0 | 0 | 0.08 / 0.08 |

All values [E] except the Dupuy-derived move multipliers for generic terrain classes, which are [S] at daily scale and rescaled here for per-tick movement. Cover factors are protection multipliers on expected casualties; a value of 2.0 halves them.

### B. Slope formula
- Foot (Tobler, floored): v = v_flat · max(0.25, exp(−3.5·|S+0.05|)/exp(−0.175)), S in [−0.3, +0.5]. [S for base; E for floor]
- Horse: v = v_flat · max(0.2, 1 − 2.5·max(0, S)); downhill capped at 1.0. [E]
- Wheeled: v = v_flat · max(0.1, 1 − 4·max(0, S)); downhill ≤ 1.1 on road only. [E]
- Tracked: v = v_flat · max(0.1, 1 − 2·max(0, S)); impassable for |S| > 0.6 without road. [E]
- Melee modifier: 1 + clamp(0.15 · Δh / 5, −0.3, +0.3), Δh = attacker height minus defender height in m (positive = attacker uphill is negative; sign convention to be fixed in code). [E]

### C. Fatigue model
- dF/dt = 0.04·L_m (normal march) | 0.10·L_m (forced) + 0.15·L_c − 0.08·(halted) · F; no recovery in contact. [E]
- Speed multiplier 1 − 0.3F; disorder multiplier 1 + F; combat multiplier 1 − 0.25F (infantry), 1 − 0.35F (cavalry); straggle 2%/h when F > 0.8. [E]
- Horse state H: +0.06/h trot or faster, +0.02/h walk, −0.05/h grazing; remount at H > 0.8. [E]
- Heat multiplier on march speed: 1.0 at ≤25 °C, 0.8 at 35 °C, 0.7 at 40 °C, linear between. [E]

### D. Weather and visibility table

| Condition | Movement multiplier (Dupuy, daily) | Ground wetness rise / hr | Visibility (ground unit, approx.) | Notes |
|---|---|---|---|---|
| Dry, temperate | 1.00 | 0 | Era default (Sec. 6.4) | Baseline |
| Dry, extreme heat or cold | 0.90 | 0 | Era default | Heat term applies (Sec. 6.3) |
| Light rain / snow | 0.80 | 0.05 | −20% range | Wet priming penalty for muskets [E] |
| Heavy rain / snow temperate | 0.60 | 0.10 | −50% range | Mud rules Sec. 3 |
| Heavy rain / snow extreme | 0.50 | 0.10 | −50% range | Combined with heat or cold |
| Dawn / dusk | 1.00 | 0 | 50% of day range at ground level | Fog onset possible |
| Night, unlit | 0.50 (foot), 0.30 (horse off road) | 0 | 50–100 m | Lantern-lit roads 0.7 [E] |
| Dense fog | 0.90 | 0 | 50–200 m | Duration: until burn-off, 0.5–2 h [E] |
| Dense smoke | 1.00 | 0 | 50–200 m | Decay k = 0.05 + 0.05·w per min [E] |

Movement multipliers in this table are from Dupuy (1979) as reproduced in a wargame-design appendix and are daily-scale [S]. Visibility and smoke values are [E] and need validation.

---

## Sources

1. Appendix D: Historical Movement Rates (wargame design book; compiles Dupuy 1979, Chandler 1966, Van Creveld 1977, Engels 1978, Tuchman 1962, FM 101-10 1959, and others). https://lerugray.github.io/wargame-design-book/appendix_d_march_rates.html
2. British 1807 manual cadence figures, as summarized in: "A Matter of Tactics revisited: 1815 vs. 1863." https://emergingcivilwar.com/2015/07/18/a-matter-of-tactics-revisited-1815-vs-1863-part-two-of-a-series
3. Tobler's hiking function. https://en.wikipedia.org/wiki/Tobler%27s_hiking_function
4. Improved prediction of hiking speeds using a data-driven approach (arXiv:2303.16065). https://arxiv.org/pdf/2303.16065
5. Dupuy Institute, advance-rate verities and fatigue notes. https://dupuyinstitute.org/2016/07/27/trevor-dupuys-combat-advance-rate-verities/ ; https://dupuyinstitute.org/2017/07/26/human-factors-in-combat-fatigue/
6. Dupuy, Quantified Judgment Method DTIC report (ADA129095). https://apps.dtic.mil/sti/pdfs/ADA129095.pdf
7. Dupuy, *Understanding War* (1987) and *Numbers, Predictions and War* (1979). Not accessed; cited from secondary references.
8. HERO handbook *Ground Forces Attrition in Modern Warfare* (1986, ADA278728). https://apps.dtic.mil/sti/pdfs/ADA278728.pdf
9. Agincourt accounts: National Archives https://www.nationalarchives.gov.uk/agincourt/campaign-and-battle/ ; Britannica https://www.britannica.com:443/event/Battle-of-Agincourt ; Birkbeck Journal of Medical Humanities article (armour and exhaustion critique) https://ojs.gold.ac.uk/index.php/bjmh/article/download/632/754/845
10. Waterloo terrain and weather: Britannica "The first hours of battle" https://www.britannica.com/event/Battle-of-Waterloo/The-first-hours-of-battle ; Wikipedia "Battle of Waterloo" https://www.wikipedia.org/wiki/Waterloo_Battle ; Clausewitz Studies 1815 https://www.ClausewitzStudies.org/readings/1815/five40-49.htm (not fully read)
11. Waterloo reverse slope and Chemin d'Ohain: Wikipedia "Reverse slope defence" https://en.wikipedia.org/wiki/Reverse_slope_defence ; Britannica as above.
12. Austerlitz fog and Pratzen: Frenchempire.net https://www.frenchempire.net/battles/austerlitz/ ; Wikipedia Pratzen plateau https://www.wikipedia.org/wiki/Pratzen_plateau (secondary, conflicting times).
13. Gettysburg stone wall: National Park Service "The Angle" https://www.nps.gov/places/the-angle.htm ; Civil War Monitor "To Dig or Not To Dig" https://www.civilwarmonitor.com/to-dig-or-not-to-dig/
14. Omaha Beach: Britannica "Omaha Beach" https://www.britannica.com/place/Omaha-Beach ; HyperWar USA-A-Omaha https://ibiblio.org/hyperwar/USA/USA-A-Omaha/USA-A-Omaha-2.html ; American GI Museum https://americangimuseum.org/history-snap-shot-omaha-beach-d-day/
15. Normandy bocage: HyperWar CSI Bocage study https://www.ibiblio.org/hyperwar/USA/CSI/CSI-Bocage/ ; Chemins de Mémoire "Battle of the Hedgerows" https://www.cheminsdememoire.gouv.fr/en/battle-hedgerows . Doubler, *Busting the Bocage* (not accessed) is the recommended primary.
16. Heat and march performance: Journal of Military and Veterans' Health, "Loaded March and FORCE Combat Performance Effects of Heat Exposure and Previous Experience" https://jmvh.org/article/loaded-march-and-force-combat-performance-effects-of-heat-exposure-and-previous-experience/ ; DTIC ADA307206 (1996 dehydration report) https://apps.dtic.mil/sti/pdfs/ADA307206.pdf
17. Horse gaits: Wikipedia "Horse gait" https://en.wikipedia.org/wiki/Horse_gait
18. Napoleonic smoke: Wikipedia "Napoleonic tactics" https://Www.Wikipedia.org/wiki/Napoleonic_tactics ; Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (preview only) https://www.everand.com/book/472062329/Tactics-and-the-Experience-of-Battle-in-the-Age-of-Napoleon
19. Chandler, *The Campaigns of Napoleon* (1966), Nafziger cadence tables, Van Creveld *Supplying War* (1977), Engels *Alexander the Great and the Logistics of the Macedonian Army* (1978), Tuchman *The Guns of August* (1962), May (2007) on Mongols, Howard (1961) on 1870 — all as cited in Source 1; not accessed directly.
