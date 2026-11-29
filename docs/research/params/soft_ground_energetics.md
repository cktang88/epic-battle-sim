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
