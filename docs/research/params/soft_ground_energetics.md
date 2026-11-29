# Soft-ground energetics: walking, wading and running on mud, snow, sand and water

Status: partial. Web search hit its per-turn limit after the first pass, so only the
sources marked **[checked]** were read this session. Everything else is from memory and
marked **[memory, unverified]**; confirm the citations before using a number in code.

Purpose: parameters for the simulator's terrain movement and fatigue model (eta multiplier
on load-carriage cost, achievable speeds, self-selected pace under load, charge endurance).

---

## 1. Terrain factor and the Pandolf equation

**[checked]** Pandolf, Givoni & Goldman (1977), *J Appl Physiol* 43(4):577-581, as
summarised on Wikipedia ("Pandolf equation", https://en.wikipedia.org/wiki/Pandolf_equation):

    M = 1.5W + 2.0(W+L)(L/W)^2 + eta(W+L)(1.5V^2 + 0.35VG)

- M: metabolic rate (W); W: body mass (kg); L: load (kg); V: speed (m/s); G: grade (%).
- eta: dimensionless terrain factor, multiplying the whole velocity-dependent term.

**[checked]** eta values from the same source (originally from the Soule & Goldman
1972 terrain coefficients):

| Surface | eta |
|---|---|
| Blacktop road / treadmill | 1.0 |
| Dirt road | 1.1 |
| Light brush | 1.2 |
| Heavy brush | 1.5 |
| Swampy bog | 1.8 |
| Loose sand | 2.1 |
| Soft snow, 15 cm | 2.5 |
| Soft snow, 25 cm | 3.3 |
| Soft snow, 35 cm | 4.1 |

Note: the source lists no "mud" or "water" entries. Wikipedia's reference list also
includes several later critiques (Drain et al. 2017, *J Sci Med Sport*; Bach et al. 2016,
*Ergonomics*; Looney et al. 2018, *Military Medicine*). These report that Pandolf
under-predicts metabolic cost for modern loads and some terrains. **Do not** take those
citations as verified until checked. Treat the table as a lower-bound reference.

**Depth dependence (snow).** The three snow points fit a line exactly:

    eta_snow(d) ~= 1.3 + 0.08 * d     (d = depth in cm, valid 15-35 cm)

So each additional 10 cm of soft snow adds about 0.8 to eta. This is a fit to the
table, not a measured function outside that range.

**Sand.** **[memory, unverified]** Lejeune, Willems & Heglund (1998), "Mechanics and
energetics of human locomotion on sand", *J Exp Biol* 201:2071-2080. The reported result
is that walking on loose sand costs roughly 1.5-2.5 times the level-ground cost of
transport, the penalty is largest at low speed, and it rises with depth of sinkage. The
Pandolf value (2.1) falls in that range.

**Mud, wet ploughed field, wet clay, marsh.** No verified study found this session.
Engineering estimates for the simulator (low confidence):

| Ground | Depth | eta (estimate) | Confidence |
|---|---|---|---|
| Wet grass, firm mud | < 5 cm | 1.2-1.4 | low |
| Wet ploughed field / sticky clay | ankle, 5-10 cm | 1.5-2.0 | low |
| Deep mud / bog | knee, ~30 cm | 2.0-2.5 | low (Pandolf bog 1.8 is the floor) |
| Deep mud | thigh, ~50 cm | 3.0-4.0 | very low |

**Water (wading).** Cost is drag and buoyancy plus leg-lift, not sinkage. No verified
source was read. Estimate (very low confidence):

| Depth | eta (estimate) | Practical speed (m/s) |
|---|---|---|
| Ankle | 1.3-1.6 | ~1.0 |
| Knee | 2.0-3.0 | 0.5-0.8 |
| Thigh | 3.5-5.0 | 0.3-0.5 |
| Waist (no footing) | not walkable | swimming |

Drag check (order of magnitude): for a body cross-section of about 0.5 m^2 and drag
coefficient about 1, drag at 0.7 m/s is about 0.5 x 1000 x 0.5 x 1 x 0.7^2 = 120 N, which is
a large fraction of a soldier's leg-driving force. That supports eta of roughly 2-3 at knee
depth. Treat as a sanity check only.

**Terrain cost summary (use for the simulator).**

| Ground | eta range | Confidence |
|---|---|---|
| Firm road/field | 1.0-1.1 | high (Pandolf table) |
| Light/heavy brush | 1.2-1.5 | high |
| Wet ploughed field / clay | 1.5-2.0 | low |
| Loose sand | 2.1 (1.5-2.5 range) | moderate |
| Bog/deep mud, knee | 2.0-2.5 | low |
| Snow 15/25/35 cm | 2.5/3.3/4.1 | high (fitted line above) |
| Water knee/thigh | 2-3 / 3.5-5 | very low |

---

## 2. Achievable speeds on soft ground

**[checked]** Agincourt (25 Oct 1415), from the Wikipedia article
(https://en.wikipedia.org/wiki/Battle_of_Agincourt):

- Recent heavy rain had made the field very muddy and tiring to walk in full plate armour.
- The deep, soft mud favoured the English.
- Monk of St. Denis: the French advanced "through the middle of the mud where they sank up
  to their knees".
- Ground: recently ploughed land, narrow strip between the woods of Tramecourt and
  Azincourt, about 750 yards (690 m) wide.
- Some knights, encumbered by armour, drowned in their helmets, a claim that Barker
  (cited in the article) makes and that should be read as a hyperbolic chronicle detail.

Simulator reading: the French advance was slow and fatigued, roughly walking pace at
0.3-0.6 m/s in knee-deep mud, not charging speed.

**[memory, unverified]** Measured walking speeds in deep mud/snow/sand (order of magnitude
only, from general biomechanics): sand 0.6-1.0 m/s at moderate load; deep soft snow 0.5-0.8
m/s; knee-deep mud 0.3-0.6 m/s.

**[memory, unverified, not checked this session]** Waterloo (wet rye and clay after rain,
June 1815) and Eylau (snow, Feb 1807) are commonly described as slowing movement and
artillery, but I did not verify primary text or numbers. Passchendaele-type rates (advance
of about 1-2 km per week in mud) are a well-known figure for the 1917 campaign but also
unverified here. Do not use these as calibration without checking.

---

## 3. Self-selected pace under load and on hard ground

**[memory, unverified]** The classic finding is that people choose speeds that keep
metabolic rate near a preferred level. Sustained marching is usually around 30-40% of
VO2max. Shorter or ordered efforts go higher. Load-carriage self-pacing work by Knapik,
Pandolf and Weyand is the likely source; citations not confirmed this session.

Working recommendation for the simulator (low-moderate confidence):

| Pace order | Duration | Self-selected % VO2max |
|---|---|---|
| Route march, unloaded | hours | 30-40% |
| Route march, loaded (20-30 kg) | hours | 35-45% |
| Forced march / hurried | 1-2 h | 50-60% |
| Assault on foot, uphill, armour | minutes | 70-85% |
| Sprint / charge | < 1 min | above 100% VO2max (anaerobic) |

On soft ground the self-selected pace drops, so the same % VO2max gives a lower speed.
Under the Pandolf structure this means the simulator should lower speed on soft ground
until metabolic cost returns to the ordered level, not only add a fixed time penalty.

---

## 4. Running and charging in armour

**[memory, unverified]** Typical values for armoured or heavily loaded running (for
simulator use, not history):

- Max sprint in mail or plate, dry ground: about 3-4 m/s for a few seconds.
- Sustained trot/charge in armour: about 2-3 m/s for 30-60 s before fatigue.
- Sustained run at 60-75% VO2max: a few minutes to about 15 min.
- Soft or wet ground: roughly halve sustained speed and cut endurance by about half
  (eta-scaled estimate).

---

## Recommended parameter table

| Parameter | Value | Range | Confidence |
|---|---|---|---|
| eta firm ground | 1.0 | 1.0-1.1 | high |
| eta loose sand | 2.1 | 1.5-2.5 | moderate |
| eta snow | 1.3 + 0.08 * depth_cm | 2.5-4.1 for 15-35 cm | high |
| eta wet clay/mud, ankle | 1.7 | 1.5-2.0 | low |
| eta bog/mud, knee | 2.2 | 2.0-2.5 | low |
| eta water, knee | 2.5 | 2.0-3.0 | very low |
| Speed knee-deep mud | 0.45 m/s | 0.3-0.6 | low |
| Speed deep snow | 0.65 m/s | 0.5-0.8 | low |
| Self-selected %VO2max, route march | 35% | 30-40% | low-moderate |
| Self-selected %VO2max, assault uphill | 78% | 70-85% | low |
| Sustained charge speed, armour, dry | 2.5 m/s | 2-3 | low |
| Sprint speed, armour, dry | 3.5 m/s | 3-4 | low |

---

## Sources

Checked this session:
- https://en.wikipedia.org/wiki/Pandolf_equation (Pandolf 1977 equation, eta table)
- https://en.wikipedia.org/wiki/Battle_of_Agincourt (ground conditions, chroniclers)

From memory, not verified (verify before relying on them):
- Pandolf, Givoni & Goldman 1977, *J Appl Physiol* 43:577-581 (primary paper, eta table)
- Soule & Goldman 1972, *J Appl Physiol* 32:706-708 (terrain coefficients)
- Lejeune, Willems & Heglund 1998, *J Exp Biol* 201:2071-2080 (sand)
- Richmond 2019 (cited in the task; not located this session)
- Knapik, Pandolf, Weyand self-pacing studies (not located this session)
- Waterloo, Eylau, Passchendaele figures (not located this session)

## Cost per metre vs speed on yielding ground (pass 2)

Status: still partial. The web search budget for this turn ran out on the first batch of four
searches, so Zamparo 1992, Pinnington & Dawson 2001, the snow and mud studies, and the
wading studies were not searched for. One new source was fetched directly. Its full text is
paywalled, so the brief's "open access" assumption for JEB does not hold for this paper.

### Verified this pass

**[checked, abstract only]** Lejeune, Willems & Heglund (1998), *J Exp Biol* 201:2071-2080,
abstract at https://journals.biologists.com/jeb/article/201/13/2071/7687/Mechanics-and-Energetics-of-Human-Locomotion-on
(doi 10.1242/jeb.201.13.2071).

| Mode | Measure | Sand / hard ground at same speed |
|---|---|---|
| Walking | mechanical work | 1.6-2.5 |
| Walking | energy expenditure | 2.1-2.7 |
| Running | mechanical work | about 1.15 |
| Running | energy expenditure | about 1.6 |

The abstract attributes the extra energy mainly to work done on the sand and to lower
efficiency of positive muscle and tendon work.

Not obtained: net cost of transport in J/kg/m at each speed, sinkage depths, the speed range,
and the firm-ground baseline. These are in the full text only.

What this changes in the section 1 table:
- The walking energy ratio (2.1-2.7) brackets the Pandolf sand eta of 2.1 at its low end.
  eta is applied only to the velocity term, so comparing it with a whole-body energy ratio
  is approximate. Keep eta = 2.1 as the Pandolf-consistent value, with 2.3 as a midpoint
  option for energy-based fitting.
- The running penalty (about 1.6 in energy) is not the walking penalty. Do not apply walking
  eta to running on sand.

### Model form for cost per metre

Power per kg of body plus load, with v in m/s and P_stand the standing metabolic rate per kg:

    P/(W+L) = P_stand + eta * 1.5 * v^2 + c_sink * v

Cost per metre C = P/((W+L) v) is then:

    C(v) = P_stand / v + eta * 1.5 * v + c_sink

- The P_stand / v term is what makes cost per metre rise at low speed. This is already
  implicit in Pandolf through the 1.5W term.
- The c_sink term is a constant cost per metre, independent of speed. It is a per-step
  extraction cost (sinkage work per stride times strides per metre). Pandolf's eta term
  instead falls per metre as 1.5 * eta * v.
- So the answer to the brief is: Pandolf alone does not keep cost per metre high at low speed
  on soft ground. Only c_sink does, and only if it is present.

**Illustrative calibration (not a fit).** Assume P_stand = 1.5 W/kg, which is the Pandolf
standing term per kg. Firm ground has eta = 1 and c_sink = 0. Values in J/kg/m:

| v (m/s) | Firm C | Sand, c_sink = 0 | Sand ratio, c_sink = 0 | Sand ratio, c_sink = 1.6 |
|---|---|---|---|---|
| 0.5 | 3.75 | 4.58 | 1.22 | 1.60 |
| 1.0 | 3.00 | 4.65 | 1.55 | 2.08 |

c_sink = 1.6 J/kg/m is the value that makes the sand/firm ratio at 1.0 m/s equal the lower
energy ratio of about 2.1 under these assumptions. The result depends on the assumed P_stand
and has no per-speed data behind it. Treat it as a placeholder, not a fitted value. The
ratio at low speed is not measured by this study.

Recommended parameters, provisional:
- c_sink on loose sand: 1.6 J/kg/m, range 0.8-2.0. Confidence: low. The range comes from the
  ratio band above, not from a measured speed series.
- c_sink on snow, mud and water: not estimated. No source checked.

### Status of other targets

- Zamparo et al. 1992 (sand): not searched.
- Pinnington & Dawson 2001 (running on sand): not searched.
- Richmond snow studies, Pandolf 1977 wading, mud and paddy biomechanics: not searched.
- Earlier estimates in sections 1 to 4 are unchanged. Only the Lejeune row has moved from
  [memory, unverified] to [checked, abstract only].

### Sources (this pass)

- https://journals.biologists.com/jeb/article/201/13/2071/7687/Mechanics-and-Energetics-of-Human-Locomotion-on (abstract, checked)
- https://doi.org/10.1242/jeb.201.13.2071 (redirect to the above)

## Pass 3: mud, snow, water, sand per-speed data

Status: partial. Seven web searches and about 10 fetches this pass. Sand has per-speed data
(abstract level). Snow, mud and water have no usable per-speed net cost-of-transport (CoT)
numbers yet. Confidence is stated per item below. Nothing in sections 1 to 4 or the pass 2
section was changed.

### Sand: Zamparo et al. 1992 (checked, abstract only)

Zamparo P, Perini R, Orizio C, Sacher M, Ferretti G (1992), "The energy cost of walking or
running on sand", *Eur J Appl Physiol* 65(2):183-187, doi 10.1007/BF00705078, PMID 1327762.
Full text not open access. Abstract read via https://archive-ouverte.unige.ch/unige:10151.

- Walking on sand: CoT rises roughly linearly with speed, 3.1 J/kg/m at 3 km/h and 5.5 J/kg/m
  at 7 km/h.
- Walking on firm ground: minimum 2.3 J/kg/m at 4.5 km/h, higher at both lower and higher speeds.
- Running on sand: roughly flat at about 5.3 J/kg/m, about 1.2 times firm-ground running.
- Walking ratio above 3 km/h: about 1.8 on sand versus firm.
- The abstract does not say whether values are net or gross. The sand-to-firm walking ratio
  is compared with the Lejeune abstract figures in pass 2.

Fit to the walking sand data (two points from the abstract, so this is a line through two
points, not a regression; v in m/s, CoT in J/kg/m, 3 km/h = 0.833 m/s, 7 km/h = 1.944 m/s):

    C_sand(v) = 1.30 + 2.16 * v        (net CoT assumed; 3 km/h and 7 km/h points only)

Mapping to the model form P/(W+L) = eta*1.5*v^2 + c_sink*v, with C = P/((W+L)v):

- eta_sand (velocity term) = 2.16 / 1.5 = 1.44
- c_sink,sand = 1.30 J/kg/m

Ratios to firm ground, using the firm minimum 2.3 at 1.25 m/s as the baseline at that speed
(a crude firm line, C_firm = 1.5v + 0.43, is used for the two speeds where no firm measurement is given):

| Speed (m/s) | Sand C (J/kg/m) | Firm C (J/kg/m) | Ratio | Confidence |
|---|---|---|---|---|
| 0.83 (3 km/h) | 3.1 (measured) | about 1.7 (model) | about 1.9 | low |
| 1.25 (4.5 km/h) | 4.0 (fit) | 2.3 (measured min) | about 1.7 | moderate |
| 1.94 (7 km/h) | 5.5 (measured) | about 3.3 (model) | about 1.65 | low |

Running on sand, from the abstract: CoT about 5.3 J/kg/m, ratio about 1.2 to firm. Do not use
the walking eta for running.

Comparison with the pass 2 placeholder: pass 2 set c_sink = 1.6 from an assumed P_stand of
1.5 W/kg. The Zamparo-based fit gives c_sink about 1.3 and eta about 1.44 for the velocity term.
The Pandolf eta of 2.1 (table, section 1) is larger than this fit. The two differ because the
Pandolf eta multiplies a gross-cost term, while the fit here is on net CoT from an abstract
with unknown net/gross basis. Use with caution. Confidence in the sand fit: low to moderate.

### Snow: no per-speed cost data this pass (not obtained)

- Pandolf, Haisman & Goldman (1976), "Metabolic energy expenditure and terrain coefficients for
  walking on snow", *Ergonomics* 19:683-690. Found as a citation; full text not obtained. The
  DTIC search did not return a copy. ADA056625 (apps.dtic.mil) returned HTTP 403 and was not read.
- Richmond, Potter, Looney & Santee (2019), *Applied Ergonomics* 74:48-54, doi
  10.1016/j.apergo.2018.08.017, PMID 30487109. Abstract read via PubMed snippet only. It proposes
  a snow terrain coefficient eta built from depth h and density rho0, with z = h(1 - rho0/1.186),
  and eta = 0.0005 z. Units and the depth/density inputs are not confirmed from the full text, so
  do not use this formula in code yet. PubMed page itself returned a cookie prompt, not the text.
- No CoT-vs-speed numbers for snow were obtained. The pass 1 eta table (2.5, 3.3, 4.1 at 15, 25,
  35 cm) is still the only usable snow data. Confidence: high for eta at the three depths, no
  per-speed information.

### Water (wading): qualitative data only (checked, abstract/body text)

Halsey, Tyler & Kuliukas (2014), "The energy costs of wading in water", *Biology Open* 3(7):571-574,
doi 10.1242/bio.20147831, PMC4154292. Full text read.

- Knee-height (n = 10) and thigh-height (n = 10) wading compared with land walking (control n = 16)
  at four cadences (33, 45, 60, 90 steps/min) and one extra cadence (75 steps/min) for wading.
- Differences between conditions at each speed were small. One-way ANOVAs at four speeds all gave
  p > 0.15. Knee-height wading was slightly lower than the other conditions at every speed except
  the highest.
- Ghesquiere & Bunkens (chest-deep, 0.3-0.7 m/s): wading cost rose above land cost only above about
  0.35 m/s. Curves for chest, waist and no-water converged below about 0.3 m/s.
- Exact VO2 values are in Table 2 and Figure 1, which were not in the text. No CoT numbers obtained.

Implication: this contradicts the pass 1 water estimates (knee eta 2.0-3.0, thigh 3.5-5.0). The
drag-based sanity check in section 1 does not match these data at slow speed. Pohl et al. (2003,
EWAC PDF) reports waist-deep water costs less than thigh-deep for running. Ivaniski-Mello et al.
(2022) reports non-monotonic depth dependence. Confidence in pass 1 water eta: now low. Recommend
setting knee-deep eta near 1.2-1.5 at speeds below 0.5 m/s, and treating faster or deeper cases as
unresolved until Table 2 is checked.

### Mud, wet clay, marsh, paddy: no data found

One search on soldier mud/wet-clay energetics returned only general load-carriage work (USARIEM
Military Medicine study on complex terrain: predictive equations underestimate cost; surfaces not
confirmed to include mud). A second search on deformable substrates found no mud study. The
closest measured surfaces are natural terrain: Kowalsky et al. (2021, PLoS One, PMC7806134), 10
adults, outdoor, net metabolic rate at about 1.25-1.33 m/s:

| Surface | Net metabolic rate (W) | Net CoT (as reported, unitless) | Ratio to sidewalk CoT |
|---|---|---|---|
| Sidewalk | 189.1 | 0.232 | 1.00 |
| Dirt | 204.4 | 0.241 | about 1.04 |
| Gravel | 218.9 | 0.272 | about 1.17 |
| Grass | 223.2 | 0.275 | about 1.19 |
| Woodchips | 240.8 | 0.294 | about 1.27 |

These are not soft-deformable surfaces, and the CoT unit is unlabelled in the source. Use only as a
bound that surface roughness alone costs roughly 5-30 percent. Mud remains unquantified.
Confidence on mud: none (no number). Keep the pass 2 mud estimates, marked low or very low.

### Other sources noted, not read

- Pinnington & Dawson (2001), *Eur J Appl Physiol* 86(1):62-70, titled "Running economy of elite surf
  iron men and male runners, on soft dry beachsand and grass". Search snippet only. It reports sand
  running cost significantly higher than grass, in J/kg/m, aerobic plus anaerobic. A ratio of about
  1.5-1.6 at 8 km/h appears in a separate snippet and could not be matched to this paper. Not used
  in the fit.
- Lejeune, Willems & Heglund (1998): full text PDF (LJMU mirror, /24141/8/) returned raw PDF
  binary, not readable with WebFetch. Pass 2 abstract figures stand.
- Davies & Mackinnon (2006), cited in an LJMU review: walking energy on sand up to 1.34 times
  firm. Not checked at source. This is well below the Lejeune and Zamparo ratios, so sand ratios are
  study-dependent.
- Grant et al. (2022), J R Soc Interface, foam-substrate walking: CoT rises with foam thickness,
  mechanism is longer strides. Not a soft-ground field study. Not used.

### Pass 3 parameter updates (provisional)

| Parameter | Pass 2 value | Pass 3 value | Range | Confidence |
|---|---|---|---|---|
| eta sand (velocity term) | 2.1 (Pandolf) | 1.44 (Zamparo fit) or 2.1 (Pandolf) | 1.4-2.1 | low-moderate |
| c_sink sand | 1.6 (placeholder) | 1.3 (Zamparo fit) | 0.8-2.0 | low |
| Sand walk ratio, 1.25 m/s | 2.1-2.7 (Lejeune energy) | about 1.7 (Zamparo, CoT) | 1.3-2.7 | low-moderate |
| eta water, knee, speed < 0.5 m/s | 2.0-3.0 | 1.2-1.5 | 1.0-2.0 | low (Halsey 2014) |
| eta snow | 1.3 + 0.08 d | unchanged | 2.5-4.1 at 15-35 cm | high at those depths |
| c_sink snow, mud | none | none | none | no data |

### Sources (this pass)

- https://archive-ouverte.unige.ch/unige:10151 (Zamparo 1992 record and abstract numbers, checked)
- https://doi.org/10.1007/BF00705078 (Zamparo 1992 DOI, not fetched)
- https://pubmed.ncbi.nlm.nih.gov/30487109/ (Richmond 2019, cookie page only, abstract via search snippet)
- https://www.biorxiv.org/content/biorxiv/early/2019/12/30/2019.12.29.890434.full.pdf (search result only, not read)
- https://pmc.ncbi.nlm.nih.gov/articles/PMC4154292 (Halsey 2014 wading, checked)
- https://pmc.ncbi.nlm.nih.gov/articles/PMC7806134 (Kowalsky 2021 natural surfaces, checked)
- https://apps.dtic.mil/sti/pdfs/ADA056625.pdf (HTTP 403, not read)
- https://researchonline.ljmu.ac.uk/24141/8/Human%20walking%20biomechanics%20on%20sand%20substrates%20of%20varying%20foot%20sinking%20depth.pdf (binary PDF, not readable)
