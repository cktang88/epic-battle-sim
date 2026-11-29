# Metabolic energy cost of soldiers walking and running with loads

Research note for the battle simulator. Compiled from web search and fetched abstracts/secondary summaries. Items marked **[unverified]** were not checked against the original paper text. Where a number is from a secondary source, the source is named.

Repo status: no other files edited, nothing committed.

**Verification pass, 2026-11-29 (partial).** The turn's WebSearch budget ran out after 5 searches, all of which returned no results. Only two direct page fetches succeeded in confirming content: Askew et al. 2011 full text (PMC, see section 4b, now **[verified]**). The Soule & Goldman 1972 journal page returned HTTP 403, and the PubMed record for Richmond et al. 2019 (PMID 30487109) returned only a cookie notice. Everything else in this file is **still [unverified]**. Items that were searched for but not found: Soule & Goldman 1972 grass and plowed-field values, Pandolf 1976 snow table, Richmond 2019 snow equation and its z units, Epstein 1987 coefficients, Santee 2001 corrected equation, Soule & Goldman 1969 multipliers, mail armour and Roman legionary kit masses (Roth), Napoleonic kit with and without pack, and skeletal stature and mass (Koepke & Baten; Komlos). A follow-up session with search budget is needed for these.

---

## 1. Pandolf (1977) load-carriage equation

**Citation:** Pandolf KB, Givoni B, Goldman RF (1977). "Predicting energy expenditure with loads while standing or walking very slowly." *J Appl Physiol* 43(4):577–581. doi:10.1152/jappl.1977.43.4.577

**Form** (as given on the Wikipedia summary; the original was not retrieved in full):

    M = 1.5 W + 2.0 (W + L) (L/W)^2 + η (W + L) (1.5 V^2 + 0.35 V G)

| Symbol | Meaning | Units |
|---|---|---|
| M | metabolic rate | W (watts) |
| W | body mass (no load) | kg |
| L | external load mass | kg |
| V | walking speed | m/s |
| G | grade | percent slope (e.g. 5 = 5%) |
| η | terrain coefficient (dimensionless) | see section 2 |

- Term 1: resting/standing cost of the body.
- Term 2: cost of carrying the load while standing, scaling with (L/W)^2.
- Term 3: walking cost (speed and grade dependent), scaled by η.

**Worked check** (75 kg soldier, 30 kg load, 1.34 m/s, level, η = 1.0): M = 428.9 W, i.e. 5.72 W/kg. This is the value the simulator should reproduce from this form.

**Divide by (W+L)** if an energy cost per kg of total mass is wanted, or convert to kcal/h with 1 W = 0.86 kcal/h.

**Validity ranges:** the summary source states none. The title says "standing or walking very slowly", so the design range is low speed (roughly ≤1.5 m/s) and modest loads.

**Known errors / limitations** (from the Wikipedia summary and cited studies):
- Underpredicts metabolic rate at higher loads and higher speeds.
- Underpredicts for contemporary military kit: Drain et al. 2017 (J Sci Med Sport 20:S104–S108, doi:10.1016/j.jsams.2017.08.009) and Bach et al. 2016 (Ergonomics 60(3):430–438, doi:10.1080/00140139.2016.1173233, explosive ordnance disposal clothing).
- Underpredicts over prolonged periods: Epstein et al. 1988 (Eur J Appl Physiol 57(2):243–247, doi:10.1007/BF00640670).
- No downhill term in the original. The summary cites Pimental & Pandolf 1979 (Ergonomics 22(8):963–973, doi:10.1080/00140137908924670) for a proposed correction, but the grade term above is the uphill/level term.
- The low-speed error figure was not found. Treat "low speed" as the design regime, not as a quantified accuracy claim.

### Later corrections

**Santee downhill correction.** Santee WR, Allison WF, Blanchard LA, Small MG (2001). "A proposed model for load carriage on sloped terrain." *Aviat Space Environ Med* 72(6):562–566.
- Related report: Santee WR, Blanchard LA, Speckman KL, Gonzalez JA, Wallace RF (2003). Technical Note, USARIEM, ADA415788. Some sources cite the year as 2003, so check which paper a given equation comes from.
- A Military Medicine study (Looney/Santee group, doi:10.1093/milmed/usx099, Mil Med 183(9–10):e357–e362) found that applying the Santee correction to Pandolf gave the smallest bias on complex terrain: bias −13 ± 87 W, RMSE 99 W (values as reported in that summary). It also reports that the printed Santee equation had a sign error on the S2 term; the corrected form uses a multiplication sign.
- The exact corrected Santee equation was not retrieved. **[unverified]** Use the corrected form from the original paper only.

**Looney et al. 2019.** "Estimating Energy Expenditure during Level, Uphill, and Downhill Walking." *Med Sci Sports Exerc* 51(9):1954–1960 (2019).
- Validates the LCDA walking equation for standing and level walking below 2 m/s and adds a grade term for uphill and downhill walking in one equation.
- Reported fit: bias 0.09 ± 0.40 W/kg, SEE 0.42 W/kg (as summarised).
- Authors state that earlier equations (Pandolf included) underestimate heavy military load carriage, especially at slow walking speeds and steep downhill grades.
- Coefficients not retrieved. **[unverified]** Use only after checking the paper.

**Ludlow & Weyand updates.** Not found in this search. The user's reference to these was not confirmed. **[unverified / not found]**

**Other notes:**
- Field test anecdote (non-peer-reviewed Outside article): Looney equation 17% error, ACSM 13%, Pandolf 20% on one hike. Anecdotal only.
- Lankford et al. 2020 (Eur J Appl Physiol, doi:10.1007/s00421-020-04428-z) compares ACSM, Pandolf, Minetti and LCDA equations against a new fit; useful for cross-validation.

---

## 2. Terrain coefficients (η) and snow

### 2a. Table (Pandolf 1977 summary; based on Soule & Goldman 1972)

Source: Wikipedia "Pandolf equation" summary, which lists these as in the original Pandolf 1977 usage. Original table not retrieved.

| Surface | η |
|---|---|
| Blacktop road or treadmill | 1.0 |
| Dirt road | 1.1 |
| Light brush | 1.2 |
| Heavy brush | 1.5 |
| Swampy bog | 1.8 |
| Loose sand | 2.1 |
| Soft snow, 15 cm depth | 2.5 |
| Soft snow, 25 cm depth | 3.3 |
| Soft snow, 35 cm depth | 4.1 |
| Plowed field | **not retrieved** |
| Grass | **not retrieved** |

- Plowed field and grass values from Soule & Goldman 1972 (J Appl Physiol 32(5):706–708, doi:10.1152/jappl.1972.32.5.706) were not found. **[unverified]** Use a range of roughly 1.2–1.5 for grass and 1.4–1.7 for plowed field pending checking against the paper. Confidence low.
- The review by Richmond, Potter & Santee (2015, J Sport Hum Perf 3(3), doi:10.12922/jshp.v3i3.67; "Terrain Factors for Predicting Walking and Load Carriage Energy Costs: Review and Refinement") states that the 1970s USARIEM factors came from a limited set of surface classes and that little has been done to refine them since. It proposes refinements based on CRREL vehicle trafficability work. Its coefficient values were not retrieved.

### 2b. Snow

Richmond PW, Potter AW, Looney DP, Santee WR (2019). "Terrain coefficients for predicting energy costs of walking over snow." *Applied Ergonomics* (PubMed 30487109). **Note: the snow equation is in this 2019 paper, not the 2015 review.**

As reported in a search snippet:

    η = 0.0005 z^3 + 0.0001 z^2 + 0.1072 z + 1.2604
    z = snow depth × (1 − snow density / 1.186)

**Problem found:** if z were plain snow depth in cm, η at 15 cm would be 4.58, against the legacy Pandolf value of 2.5 at 15 cm. The density term reduces z, so the two may agree for typical densities, but the units and definition of z could not be confirmed. **[unverified]** Check the paper before using this formula. Until then, use the legacy table (linear interpolation in depth).

---

## 3. Running energy cost and running with a load

### 3a. Running without load (ACSM)

    VO2 (ml O2/kg/min) = 0.2 × speed (m/min) + 0.9 × speed (m/min) × grade (fraction) + 3.5

- Converted: 0.2 ml/kg/m × 1000 m = 200 ml O2/kg/km. At 5 kcal per litre O2, that is **≈1.0 kcal/kg/km ≈ 4.2 kJ/kg/km** for level running. This matches the "~1 kcal/kg/km" rule of thumb.
- Valid for running above about 5.0 mph (8 km/h); jogging ≥3.0 mph.
- Accuracy: a 1999 JSCR study found the ACSM running equation overestimated submaximal VO2 in 29 of 33 subjects. The equation was built on a few average-height adult men.

### 3b. Running with a load

- **Epstein, Stroschein & Pandolf (1987)** built a running equation covering speed, external load (0–30 kg, 12 men) and grade. The abstract gives no per-kg number in the snippet. Full citation **[unverified]**: Epstein Y, Stroschein LA, Pandolf KB. Eur J Appl Physiol (1987). Obtain the coefficients from the paper.
- Backpack running studies (2019 J Sports Med Phys Fitness; 2020 Front Physiol, doi via frontiersin 10.3389/fphys.2020.571221) tested only 1–3 kg. They report reduced running economy with load at higher speeds, but no per-kg scaling usable for kit weights of 20–40 kg.
- Walking-with-load linear slope: about 7.6 W per extra kg (from a load-carriage study in the search results; source not identified). Walking only.
- **Askew et al. 2011/2012 (armoured running)** is the best available high-load running number: armoured running ≈1.9× unloaded running Cmet (see section 4).
- Vine/Ludlow/Weyand running-with-load paper: **not found**.

Recommended approach for the simulator: running cost = ACSM base (≈1 kcal/kg/km) × a load factor. Use the Epstein 1987 equation once verified. Until then, use 1.9× for full armour and an intermediate factor (≈1.3–1.5 at 20–30 kg backpack) with low confidence.

---

## 4. Load placement and armour

### 4a. Soule & Goldman 1969 (load on feet, hands, head)

Paper: Soule RG, Goldman RF (1969). "Energy cost of loads carried on the head, hands, and feet." *J Appl Physiol* (exact volume/pages not retrieved).

Secondary summaries (Lloyd et al. 2010, Ergonomics; Extra Load Index table):

| Load position | Extra Load Index (ELI), Soule & Goldman data | Notes |
|---|---|---|
| Feet | 1.45 – 1.73 | ELI = 1 means cost equals unloaded cost plus load cost for torso carriage |
| Head | 0.96 – 1.22 | Roughly proportional to mass, consistent with Datta & Ramanathan 1971 |
| Hands | small | One summary: 4 kg per hand adds only 16.5 ml O2/min/kg to walking cost |

- Interpretation: feet-borne load about **1.5–1.7×** torso-equivalent cost; head about **1.0–1.2×**; hands small (exact per-kg multiplier for hands not verified).
- Disagreement: some African field studies report head-carried loads up to 20% body mass with almost no added cost (sources not identified here). This argues for a lower head-load multiplier in some populations.
- Confidence: medium for feet (≈1.5–1.7), low-medium for head.

### 4b. Askew, Formenti & Minetti (Proc R Soc B, armour)

**Citation:** Askew GN, Formenti F, Minetti AE (2011; print vol. 279, pp. 640–644, 2012). "Limitations imposed by wearing armour on Medieval soldiers' locomotor performance." *Proc R Soc B* 279(1729):640–644. doi:10.1098/rspb.2011.0816. PMCID PMC3248716. (Year: online 2011, print volume 2012 — the user's "2012" is the print year.)

**Subjects [verified, PMC full text]:** 4 male subjects experienced in replica armour; height 175 ± 4 cm, mass 79 ± 10 kg, age 36 ± 4 y.

**Armour [verified, PMC full text]:** 35 ± 5 kg (44 ± 3% of body mass), including arming doublet. Distributed over the whole body (head, neck, trunk, limbs); lower limbs carry sabatons, greaves and cuisses. Armour types: English (1470–1480), Milanese (mid to late 15th c.) and Germanic Gothic (late 15th c.). Field armour of the period: 30–50 kg (**[unverified]**, not checked in the paper).

**Energetics (net Cmet, treadmill) [verified, PMC full text]:**
- Walking: armoured Cmet **2.1–2.3×** unloaded.
- Running: armoured Cmet **1.9×** unloaded (p = 0.009).
- The increase exceeds the 1.4× rise in body mass.
- Cited comparison to backpack loads: the +70% (walking) and +50% (running) figures and the "≈1.9×" ratio are **[unverified]**. They came from a secondary summary and were not seen in the fetched text.
- Absolute Cmet values are **not in the text**. They appear only in Figure 2 (not extracted). Do not state J kg⁻¹ m⁻¹ values until the figure is read.

**Mechanics:** stride kinematics largely unchanged. Mechanical power to swing the legs rose about **63%**, mainly from leg armour.

**Breathing:** ventilation and breathing frequency rose sharply at fast walking (p < 0.05). Tidal volume did not change significantly (p > 0.3). Authors interpret this as an inspiratory capacity limit.

**Performance (iso-metabolic):** at 32 ml O2/kg/min, a 38-year-old could sustain 2.7 m/s unloaded but 1.7 m/s in armour.

**Interpretation for the simulator:**
- Full plate (30–50 kg, distributed): use ~2.0× walking and ~1.9× running on unloaded Cmet.
- Plate is not equivalent to a backpack: armour cost is roughly 1.4–1.9× that of backpack-equivalent loads.
- Include a breathing/ventilatory penalty at speeds above ~1.5 m/s in armour (scale-free, qualitative).

### 4c. Torso vs limb: summary of load-placement multipliers

| Placement | Multiplier vs torso-carried load (per kg) | Confidence |
|---|---|---|
| Torso / back (pack) | 1.0 (reference) | — |
| Head | 1.0–1.2 | low–medium |
| Feet / legs (distal) | 1.5–1.7 | medium (Soule & Goldman via Lloyd 2010) |
| Hands (per kg) | low; one summary implies small cost | low |
| Whole-body armour (plate) | ≈2.0 walking, ≈1.9 running (of unloaded Cmet, not per-kg) | medium (single study, n = 4) |

---

## 5. Historical loads by era

| Era / kit | Total load (kg) | Limb-borne share | Source quality |
|---|---|---|---|
| Hoplite panoply (armour, shield, helmet, spear, tunic) | 20–32 (estimates: ~21; 22.7–31.7) | Shield (≈7–9 kg) is arm-borne; helmet (≈2.4) head; cuirass (≈3.6–6) torso; greaves **[unverified]** on legs. Roughly 30–40% of load is on the arm/hand. | Museum/encyclopedia summaries; no primary weight study |
| Roman legionary (marching, Marius period) | ~20–45 (Marius' mules: 36.5 central; up to 45.5; one estimate 22.5; another 38.5; Polish site ~55 including ~20 kg equipment) | Pack on frame, shoulder straps (torso-borne); weapons and shield partly hand-carried. Estimated 30–40% of load on arm/hand, the rest on torso/shoulder. | Secondary; wide disagreement |
| Medieval man-at-arms, full plate (15th c.) | 30–50 (Askew: 35 ± 5 kg, 44% body mass) | Whole-body distributed; significant leg and head/neck share | Askew et al. (experimental, n = 4) |
| Medieval mail-armoured infantry | **not retrieved** | — | — |
| Napoleonic line infantry, full kit with pack | ~20 (regulation); 25–30 (practice on roads); British at Waterloo ~27 | Knapsack on back (torso); musket (~4–5 kg) hand-carried **[unverified]** | Napoleon.org (French article); Waterloo figure secondary |

Notes:
- The limb-borne share is an estimate, not sourced, for most entries. Treat as ranges.
- Napoleonic "with and without pack": the without-pack (manoeuvre) condition was not retrieved. **[unverified]** Assume ~50% of full-kit load when the knapsack is stowed.

---

## 6. Body mass and stature by era

| Group | Height (cm) | Mass (kg) | Source / confidence |
|---|---|---|---|
| Ancient Greek (hoplite / general adult male) | ~165–170 (popular summary) | **not found** (use ~60–65 [unverified]) | Popular article, no primary; low |
| Roman legionary / adult male | ~165–170 (English skeletal trend 167→170 cm, 200–410 AD; Roman-wide estimate ~5′6″ from Pompeii/Herculaneum) | **not found** (~65–70 [unverified]) | Oxford/Southampton skeletal studies (English population, not Roman soldiers); low for soldiers |
| Medieval man-at-arms (reenactor, Askew) | 175 ± 4 | 79 ± 10 | Askew et al. 2011; n = 4; **not a medieval skeletal sample** |
| Napoleonic recruits / line infantry | ~163–165 (Waterloo battalions mean 163.6 cm, median 164) | **not found** (~60–65 [unverified]) | Single study of Waterloo campaign soldiers (citation not identified); minimum conscript height 157 cm (1818), 165 cm (1789) per 19th-century table; ~1.65 m French male average c. 1820 |

Caveat: French inch 2.7 cm vs British 2.54 cm; some Napoleon sources mix them.

Mass estimates in italics-brackets above are not sourced. Do not use them without checking.

---

## 7. Recommended simulator values

Confidence: H = high (multiple consistent primary sources), M = medium (one primary study or consistent secondary), L = low (single secondary or estimate).

| Parameter | Recommended value | Range | Confidence | Notes |
|---|---|---|---|---|
| Pandolf form | As in §1 (M in W, W/L kg, V m/s, G %) | — | H (form), M (validity) | Reproduce worked example: 428.9 W for 75 kg + 30 kg at 1.34 m/s |
| Pandolf validity speed | ≤1.5 m/s for accuracy | 0–2 m/s | M | Looney 2019 validates to <2 m/s |
| Downhill correction | Santee (2001/2003) corrected form | not quantified | L | Verify coefficients and sign from primary |
| Terrain η: road | 1.0 | 1.0 | H | Pandolf 1977 table |
| η: dirt road | 1.1 | 1.05–1.2 | M | |
| η: light brush | 1.2 | 1.1–1.3 | M | |
| η: heavy brush | 1.5 | 1.3–1.7 | M | |
| η: bog | 1.8 | 1.5–2.0 | M | |
| η: loose sand | 2.1 | 1.8–2.5 | M | |
| η: grass | 1.2 (provisional) | 1.0–1.4 | L | Soule & Goldman 1972 value not retrieved |
| η: plowed field | 1.5 (provisional) | 1.3–1.8 | L | Not retrieved |
| η: snow, depth 15 / 25 / 35 cm | 2.5 / 3.3 / 4.1 | ±0.5 | M (legacy table) | Richmond et al. 2019 formula disputed; do not use until checked |
| Running base (ACSM level) | 1.0 kcal/kg/km (4.2 kJ/kg/km) | 0.9–1.1 | H | Derived from ACSM |
| Running with pack (20–30 kg) | ×1.3–1.5 on base | ×1.2–1.8 | L | Epstein 1987 to replace once verified |
| Running in full plate | ×1.9 | ×1.6–2.1 | M | Askew et al. (n = 4) |
| Walking in full plate | ×2.2 | ×2.0–2.3 | M | Askew et al. |
| Feet-borne load multiplier (per kg vs torso) | 1.6 | 1.45–1.75 | M | Soule & Goldman via Lloyd 2010 ELI |
| Head-borne load multiplier | 1.1 | 0.95–1.25 | L–M | Disputed for African field studies (lower) |
| Hand-borne load multiplier | 1.0–1.2 | — | L | Small effect per Soule & Goldman summary |
| Hoplite panoply total | 22 (equipment) | 20–32 | L | Museum/encyclopedia summaries |
| Roman legionary total | 35 | 20–45 | L | Disputed (Marius) |
| Medieval plate total | 35 | 30–50 | M | Askew et al. |
| Napoleonic full kit | 22 (regulation); 27 (campaign) | 20–30 | M | Napoleon.org; Waterloo secondary |
| Soldier mass, Roman | 65–70 | 60–75 | L | Not sourced |
| Soldier mass, Greek hoplite | 60–65 | 55–70 | L | Not sourced |
| Soldier mass, medieval man-at-arms | 79 (Askew sample); use 75 for general | 70–85 | M (sample n = 4) | Askew |
| Soldier mass, Napoleonic | 60–65 | 55–70 | L | Not sourced |
| Soldier height, Roman / Greek | 167 | 163–172 | L | |
| Soldier height, Napoleonic | 164 | 160–168 | M | Waterloo study |
| Breathing penalty in armour | qualitative: ventilation rises sharply above ~1.5 m/s | — | M | Askew et al. |

---

## 8. Disagreements between sources

1. **Pandolf underprediction.** Wikipedia summary and multiple military studies (Drain 2017, Bach 2016, Epstein 1988) say Pandolf underestimates. Some earlier sources (ACSM-based comparisons) show different error direction at low speed. Treat as systematic underprediction for heavy and long loads.
2. **Downhill.** The Santee correction is reported to work best (Looney group, Mil Med). The Looney 2019 equation is a different model. Sources disagree on which is best for steep downhill.
3. **Snow η.** The legacy table (2.5 at 15 cm) and the 2019 formula (≈4.6 at 15 cm if z = depth) are inconsistent unless z is defined with the density term. Unresolved.
4. **Head load.** Soule & Goldman and Datta & Ramanathan: head ≈ back in proportion to mass. African field studies: head loads up to 20% of body mass nearly free. Population dependence.
5. **Roman load.** Estimates from ~22 kg to ~55 kg. Marius' mule story is a late ancient attribution; the mass estimates are modern calculations.
6. **Napoleonic load.** Regulation ~20 kg vs practice 25–30 kg. Waterloo British ~27 kg.
7. **Year of Askew paper.** Online 2011, print 2012. The user's "2012" matches the print volume.
8. **Year of Santee paper.** 2001 (Aviat Space Environ Med) vs 2003 (technical note). The equation's source must be checked.
9. **Snow paper year.** Richmond et al. snow equation: 2019 (Applied Ergonomics), not 2015 as in the request. The 2015 review is the terrain-factor review.
10. **Soldier stature.** Skeletal studies are for general populations, not soldiers. Napoleonic conscripts were taller than the national average (minimum height rules), which affects the mass estimate.

---

## 9. Items not resolved (to check next)

- Soule & Goldman 1972 full terrain table (grass, plowed field) and 1969 per-kg multipliers: obtain from J Appl Physiol.
- Santee 2001 corrected equation coefficients.
- Looney 2019 MSSE grade coefficients.
- Richmond et al. 2019 snow formula: definition and units of z.
- Epstein, Stroschein & Pandolf 1987 running-with-load equation.
- Ludlow & Weyand updates (not found).
- Hoplite greaves / leg armour weight; medieval mail infantry load; Napoleonic kit with and without pack; body mass for all eras.
- Absolute Cmet values from Askew et al. 2011/2012: only in Figure 2 of the paper, which the text fetch did not include. Read the figure or the supplementary data.
- Soule & Goldman 1972 and 1969 terrain and placement values: journal page returned HTTP 403. Try the DTIC or archive.org copies.
- Richmond et al. 2019 snow equation: PubMed record gave no abstract. Try the Applied Ergonomics article page directly.
- Pandolf 1976 snow table: the file cites Pandolf 1977 for the legacy snow values. The "1976" date has not been checked against any source.

---

## 10. Key references

1. Pandolf KB, Givoni B, Goldman RF (1977). J Appl Physiol 43(4):577–581. doi:10.1152/jappl.1977.43.4.577
2. Soule RG, Goldman RF (1972). Terrain coefficients for energy cost prediction. J Appl Physiol 32(5):706–708. doi:10.1152/jappl.1972.32.5.706
3. Soule RG, Goldman RF (1969). Energy cost of loads carried on the head, hands, and feet. J Appl Physiol. (details not retrieved)
4. Pimental NA, Pandolf KB (1979). Energy expenditure while standing or walking slowly uphill or downhill with loads. Ergonomics 22(8):963–973. doi:10.1080/00140137908924670
5. Santee WR, Allison WF, Blanchard LA, Small MG (2001). A proposed model for load carriage on sloped terrain. Aviat Space Environ Med 72(6):562–566.
6. Santee WR, Blanchard LA, Speckman KL, Gonzalez JA, Wallace RF (2003). Load carriage model development and testing with field data. USARIEM Technical Note, ADA415788.
7. Looney DP, Santee WR, et al. (2019). Estimating energy expenditure during level, uphill, and downhill walking. Med Sci Sports Exerc 51(9):1954–1960.
8. Looney DP, et al. (2018). Metabolic costs of military load carriage over complex terrain. Mil Med 183(9–10):e357–e362. doi:10.1093/milmed/usx099
9. Richmond PW, Potter AW, Santee WR (2015). Terrain factors for predicting walking and load carriage energy costs: review and refinement. J Sport Hum Perf 3(3). doi:10.12922/jshp.v3i3.67
10. Richmond PW, Potter AW, Looney DP, Santee WR (2019). Terrain coefficients for predicting energy costs of walking over snow. Applied Ergonomics. PubMed 30487109.
11. Potter AW, et al. (2013). Comparative analysis of metabolic cost equations: a review. J Sport Hum Perf 1(3). doi:10.12922/9
12. Drain JR, et al. (2017). The Pandolf equation under-predicts the metabolic rate of contemporary military load carriage. J Sci Med Sport 20:S104–S108. doi:10.1016/j.jsams.2017.08.009
13. Bach AJE, et al. (2016). The Pandolf load carriage equation is a poor predictor of metabolic rate while wearing explosive ordnance disposal protective clothing. Ergonomics 60(3):430–438. doi:10.1080/00140139.2016.1173233
14. Epstein Y, Stroschein LA, Pandolf KB (1987). Predicting metabolic cost of running with and without backpack loads. Eur J Appl Physiol. (details unverified)
15. Epstein Y, et al. (1988). External load can alter the energy cost of prolonged exercise. Eur J Appl Physiol 57(2):243–247. doi:10.1007/BF00640670
16. Askew GN, Formenti F, Minetti AE (2011/2012). Limitations imposed by wearing armour on Medieval soldiers' locomotor performance. Proc R Soc B 279(1729):640–644. doi:10.1098/rspb.2011.0816. PMC3248716.
17. Lloyd R, et al. (2010). Ergonomics (Leeds Beckett eprint 322). Extra Load Index table.
18. Lankford DE, et al. (2020). Eur J Appl Physiol. doi:10.1007/s00421-020-04428-z
19. ACSM Guidelines for Exercise Testing and Prescription (running equation, as summarised in secondary sources).
20. Napoleon.org, "Le paquetage du fantassin napoléonien" (French; kit weights).
