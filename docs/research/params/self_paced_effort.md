# Self-paced effort, pace orders and speed under load, terrain and slope

Research note for the battle simulator. Scope: what effort soldiers choose when they move on their own or under a pace order; how speed adjusts to load, terrain and slope; a proposed pace model with values, ranges and confidence.

Status legend: **V** = verified against a fetched text in this session; **S** = secondary or search-snippet only; **D** = derived by arithmetic in this note; **U** = recalled, not confirmed in this session; **G** = gap, not found.

Search budget used: 6 web searches and 5 page fetches. Several primary texts returned HTTP 403 (DTIC ADA212050, the Knapik 1989 review; the Ludlow & Weyand 2017 JAP article was not fetched). Treat S and U items as leads to check, not as settled values.

Conversions: 1 m/s = 3.6 km/h; 1 mph = 1.609 km/h; 1 L O2/min ≈ 348 W gross (energy equivalent 20.9 kJ/L, RER-independent approximation).

---

## 0. Bottom line

1. Self-paced load carriage is regulated by **metabolic intensity**, not by a fixed speed. The best-supported figure is about **45% VO2max** for self-paced marches of 1 to 3.5 h, falling to about **32% VO2max** over multi-day marches (Knapik 1989 review, S).
2. A Load-Speed Index review uses **45% VO2max** as the sustained target and **47% VO2max** as the point above which intensity rises steeply with load and speed (S).
3. Load changes speed through a trade-off at roughly constant energy cost. One military study (S, source not identified from the snippet) reports equal energy cost at **5.5 km/h with 20 kg, 4.5 km/h with 35 kg and 3.5 km/h with 50 kg**, about **-1 km/h per 15 kg**.
4. Pandolf's equation (U, form recalled from a repo note) with a 75 kg soldier, 30 kg load, VO2max 2.75 L/min and 40 to 45% VO2max gives **flat-ground marching speeds of 1.23 to 1.34 m/s (4.4 to 4.8 km/h)**. The 425 W figure in the brief is reproduced at 1.34 m/s (D).
5. **Slope is the largest uncertainty.** The Pandolf grade term (U) cuts loaded speed much harder than Tobler's unloaded hiking function (V). At 5% grade the two give about **-37%** and **-16%** respectively (D). Use a blend, not either alone.
6. Formed troops are also capped by **drill cadence** (see `drill_paces.md`, section 1). The cap binds on the flat for a sustained march; metabolic limits bind first on grades and under heavy loads.
7. Attack and charge intensities are not measured in any source found. The proposed 85 to 100% VO2max for short bursts is an assumption (low confidence).
8. Downhill with load is poorly constrained. The Ludlow & Weyand model (S) and the LCDA work (V) both say load-downhill economy is hard to predict; no downhill numbers were extracted.

---

## 1. Self-selected effort: the %VO2max literature

### 1a. Knapik (1989) and the Knapik, Harman & Reynolds (1996) review

- The 1996 Borden Institute monograph *Load Carriage in Military Operations* is by Knapik and Reynolds (S; listed on the GPO record https://www.govinfo.gov/content/pkg/GOVPUB-D104-PURL-gpo13946/pdf/GOVPUB-D104-PURL-gpo13946.pdf). Its text on self-selected pace was not retrieved (G).
- Knapik 1989 precursor review, as summarised in a lecture slide deck (S; the DTIC PDF returned 403: https://apps.dtic.mil/sti/pdfs/ADA212050.pdf):
  - Self-paced short marches (1 to 3.5 h): **about 45% VO2max**.
  - Self-paced multi-day marches (2 to 6 days): **about 32% VO2max**.
  - Self-pacing gives a **lower energy cost than a forced pace**.
  - Higher VO2max soldiers march faster at the same %VO2max (aerobic capacity sets absolute speed).
- Load-Speed Index review (S; search snippet, PMC11295085: https://pmc.ncbi.nlm.nih.gov/articles/PMC11295085):
  - Keep exercise intensity near **45% VO2max** to delay fatigue on prolonged marches.
  - **47% VO2max** is a threshold above which intensity rises faster with load and speed.
  - The index is stated to need predictive validation.
- Heavy-load marching (S, study unidentified from snippet): heavy marches pushed soldiers to **65 to 75% VO2max**.

**Interpretation for the model.** The literature supports *fixed relative intensity*, with the fraction falling as duration grows. It does not directly show that soldiers keep **absolute** metabolic power constant across grades; that is an extrapolation (see section 3).

### 1b. Huang & Kuo (2014), fixed-speed loaded walking

- Huang TW, Kuo AD (2014). "Mechanics and energetics of load carriage during human walking." *J Exp Biol* 217(4):605–613. doi:10.1242/jeb.091587. Fetched via PMC3922835 (V).
- Speed was fixed at **1.25 m/s**. The authors note that "typical load carriage is often performed at self-selected, non-constant speed". No self-selected speeds were tested (V).
- Unloaded gross metabolic rate ≈ **344 W**, net ≈ **232 W** at 1.25 m/s (V).
- Added metabolic power ≈ **7.62 W per kg of backpack load** at 1.25 m/s, level treadmill (V).
- Use: a clean incremental cost per kg at a fixed speed, usable as a check on the slope of the load term.

### 1c. Looney et al. (2021), LCDA backpacking equation

- Looney et al. (2021), *Med Sci Sports Exerc*. Fetched via PMC8919998 (V: https://pmc.ncbi.nlm.nih.gov/articles/PMC8919998).
- 30 adults, treadmill, speeds 0.45, 0.89, 1.34 m/s plus each person's maximum (to 1.97 m/s); loads 0, 22, 44, 66% of body mass; level walking only.
- Mean measured walking metabolic rate **6.12 ± 2.14 W/kg**.
- Bias (estimate minus measured, W/kg), external data (7 datasets, 81 participants) (V):
  - LCDA: −0.08 ± 0.59 (CCC 0.926)
  - Pandolf: −0.46 ± 0.67 (CCC 0.863)
  - Minimum Mechanics (Ludlow & Weyand): −1.23 ± 1.02 (CCC 0.513)
- Earlier USARIEM equations underestimate heavy-load costs "particularly at slower walking speeds" and on "steep downhill grades" (V, citing prior work). Speed-specific bias values are only in figures (G).
- Use: the Pandolf form is roughly unbiased at moderate load; the Minimum Mechanics form under-predicts heavy loads badly.

### 1d. Equal-energy speed-load trade-off

- Speed-load combinations of **5.5 km/h / 20 kg, 4.5 km/h / 35 kg, 3.5 km/h / 50 kg** have similar energy cost (S, search snippet; a military study, not identified).
- Implied trade: about **-1 km/h per 15 kg** added at constant energy (D).
- Vine et al. (S: https://research.stmarys.ac.uk/id/eprint/4139/1/Vine%20et%20al.2019_The%20Metabolic%20Cost%20of%20Load%20Carriage_JSCR_2020%20FINAL%20%283%29.PDF) compared five predictive equations across 72 military speed-load combinations; accuracy varied with the combination.
- Fast-march treadmill protocol (S): VO2 rose **7.4%** going from 5.1 to 6.5 km/h, showing a steep cost above about 5 km/h.

---

## 2. Speed-load-grade models

### 2a. Pandolf et al. (1977) load-carriage equation (U)

Cited as Pandolf KB, Givoni B, Goldman RF (1977). *J Appl Physiol* 43(4):577–581. doi:10.1152/jappl.1977.43.4.577. Form as recalled, not checked against the original:

    M = 1.5 W + 2.0 (W + L)(L/W)^2 + η (W + L)(1.5 V^2 + 0.35 V G)

M in W; W body mass kg; L load kg; V speed m/s; G grade in percent; η terrain factor (≈1.0 firm, higher on rough or soft ground; check `energy_cost_locomotion.md` and `soft_ground_energetics.md`, both also unverified in this repo).

Caveats: the grade term dominates uphill (0.35 V G versus 1.5 V^2); the equation was calibrated at slow speeds and modest grades.

### 2b. Tobler's hiking function (V)

Wikipedia, https://en.wikipedia.org/wiki/Tobler%27s_hiking_function (secondary, fetched):

    W = 6 exp(−3.5 |S + 0.05|)   [W in km/h, S = dh/dx = tan θ]

- Flat: 5.04 km/h. Peak 6 km/h near S = −0.05 (about −2.86°). Off-path: multiply by 3/5 (V).
- Unloaded. Does not include load or soldier mass.

Examples (D): +10% → 3.55 km/h; +20% → 2.50 km/h; −5% → 6.00 km/h.

### 2c. Naismith's rule (S; search snippet)

About 1 h per 3 map miles (≈5 km) plus 1 h per 2000 ft (≈600 m) of ascent. No speed gain on descents. Consistent with Tobler at flat (5 km/h).

### 2d. Minimum Mechanics model (Ludlow & Weyand 2017, S)

Ludlow LW, Weyand PG (2017). "Walking economy is predictably determined by speed, grade, and gravitational load." *J Appl Physiol*. doi:10.1152/japplphysiol.00504.2017. Abstract-level only. Reported that metabolic rate scales with load in proportion to support force across speed and grade (S). Under-predicts heavy loads in independent testing (V, Looney 2021; see 1c).

---

## 3. Does the soldier hold metabolic power constant on grades?

**Evidence for a constant-power or constant-intensity choice:**
- Self-paced %VO2max targets (1a) imply that a soldier who slows on a grade is holding intensity.
- The Load-Speed Index (1a) is built around holding intensity under changing load and speed.

**Evidence against exact constancy:**
- Tobler's function (2b) is a time-based fit with no load term; its grade sensitivity differs from Pandolf's.
- Naismith (2c) ignores descent gains.
- No study found measured self-selected speed on constant grades with load (G). The claim that people keep metabolic power constant on grades is therefore an **assumption**, supported only by the intensity framing.

**Working assumption (medium-low confidence):** for sustained march, the self-chosen speed is the one that holds metabolic power at the target fraction (section 4), limited by drill cadence on the flat.

---

## 4. Proposed pace model for the simulator

### 4a. Pace orders and intensity targets (fraction of VO2max, gross)

| Order | Target intensity | Range | Duration logic | Confidence |
|---|---|---|---|---|
| March (sustained) | 0.40 | 0.32–0.47 | 0.45 for hours; 0.32 for multi-day | Medium |
| Quick march | 0.55 | 0.50–0.65 | Derived from 47% threshold and 65–75% heavy-march data | Low |
| Double / charge | 0.90 | 0.85–1.00 | Assumption; limited to a few minutes by the endurance model | Low (no measured values) |

- Multi-day or long campaign movement: use 0.32 to 0.40 (D from Knapik).
- Load above about 40% body mass: move targets up to the top of range (heavy-load data, S).

### 4b. Speed rule

    v = min( v_cadence , v_metabolic(target, L, G, η) )

- **v_cadence**: maximum speed of the formed drill pace (see `drill_paces.md`, section 1; not re-verified here).
- **v_metabolic**: the speed V solving M(V, G, L, W, η) = target × VO2max_power, with VO2max_power = VO2max (L/min) × 348 W, using the Pandolf form (2a).
- Floor at 0. For downhill (G < 0), the Pandolf grade term becomes negative, which is unreliable. Use a Tobler-shaped downhill factor (2b) times the flat metabolic speed, with **low confidence**, until a loaded downhill source is found.

Implementation note for the sim: the repo already has an energy-cost and endurance model (per commit history, `docs/research/params/endurance_recovery.md` and `energy_cost_locomotion.md`). Feed the target power into that model rather than re-solving Pandolf inline, if the sim's units allow it.

### 4c. Worked example (D, using Pandolf form, U)

Soldier 75 kg, load 30 kg, VO2max 2.75 L/min (≈37 ml/kg/min, average soldier), η = 1.0, firm flat ground. Gross power at VO2max ≈ 957 W.

| Order | Target | Target power (W) | Speed on flat (m/s) | Speed (km/h) |
|---|---|---|---|---|
| March | 0.40 | 383 | 1.23 | 4.4 |
| March (heavy-day) | 0.45 | 430 | 1.34 | 4.8 |
| Quick | 0.55 | 527 | 1.56 | 5.6 |
| Double | 0.90 | 861 | 2.13 | 7.7 (outside Pandolf validated range; treat as indicative) |

Notes:
- The 0.45 row reproduces the brief's ~425 W figure at 1.34 m/s (D).
- A fitter soldier (VO2max 3.75 L/min) marches at about 1.52 m/s (5.5 km/h) at 0.40 target (D).
- Load effect: at the same 0.40 target (383 W), an unloaded 75 kg soldier reaches about 1.55 m/s (D: M = 1.5·75 + 1.5·75·V² = 383 gives V² ≈ 2.40). Carrying 30 kg cuts that to 1.23 m/s, about -21% (D). The sim's load term should reproduce this order of magnitude.

Grade effect at 0.40 target, 30 kg load (D):

| Grade | Pandolf-metabolic speed (m/s) | Tobler unloaded speed (m/s) | Ratio Pandolf/flat |
|---|---|---|---|
| 0% | 1.23 | 1.40 | 1.00 |
| +5% | 0.78 | 1.18 | 0.63 |
| +10% | 0.71 (D) | 0.99 | 0.58 |

Read as: the two models disagree on how fast slope cuts speed; the sim should not use Tobler for loaded uphill work.

---

## 5. Military march standards (for calibration)

| Source | Load | Distance and time | Implied speed | Status |
|---|---|---|---|---|
| Vegetius, military step (recruits) | 20.5 kg (S) | 20 Roman miles (29.6 km) in 5 summer hours | 1.6 m/s; with a 6-hour summer hour 1.4 m/s (D) | S (secondary: Wikipedia Military step; Vegetius 1.9) |
| Vegetius, full step | same | 24 miles in same time | 2.0 m/s (D) | S |
| Forum-sourced US "weight-load march" (low reliability) | 24.5 kg total (per post) | 13 km in 2 h 26 min | 1.48 m/s (D) | Low (army.ca forum thread, https://army.ca/forums/threads/physical-fitness-march-training.12826/latest) |
| Research 20 km march (mean) | 46 kg (S) | 20 km at mean 3.82 km/h (S) | 1.06 m/s | S |
| British Annual Fitness Test | 15 to 25 kg (S) | 12.9 km (time not extracted) | G | S |
| US approach/combat load guidance (older) | 33 kg approach, 22 kg combat (S) | n/a | n/a | S |

Observation: sustained recruit and loaded marches cluster at **1.0 to 1.5 m/s**, which matches the Pandolf 0.40 to 0.45 targets (D). The Roman military step is the upper end of that range.

Drill-cadence cap: see `drill_paces.md`. Not re-verified in this note (G).

---

## 6. Gaps and next steps

- Primary text for Knapik 1989 and 1996 (DTIC 403): needed for the exact self-pace values and the grade behaviour, if any.
- Ludlow & Weyand 2017 full text (speed and grade coefficients): needed to replace Pandolf's grade term if its validity is in doubt.
- Loaded downhill economy and self-selected speed on grades: no source found (G).
- Measured attack and charge intensity in combat or timed assault courses: no source found (G). The 0.85–1.00 double/charge target is an assumption.
- Pandolf 1977 original: needed to confirm the equation coefficients and η values (U).
- Identify the "equal energy" 5.5/4.5/3.5 km/h study (S).

---

## 7. Sources

- Knapik JJ, Harman EA, Reynolds KL (1996). *Load Carriage in Military Operations*. Borden Institute. https://www.govinfo.gov/content/pkg/GOVPUB-D104-PURL-gpo13946/pdf/GOVPUB-D104-PURL-gpo13946.pdf (S)
- Knapik 1989 review, DTIC ADA212050. https://apps.dtic.mil/sti/pdfs/ADA212050.pdf (403 on fetch; figures via slide-deck summary, S)
- Load-Speed Index review. https://pmc.ncbi.nlm.nih.gov/articles/PMC11295085 (S)
- Huang TW, Kuo AD (2014). J Exp Biol 217:605–613. https://pmc.ncbi.nlm.nih.gov/articles/PMC3922835 (V)
- Looney et al. (2021). Med Sci Sports Exerc. https://pmc.ncbi.nlm.nih.gov/articles/PMC8919998 (V)
- Ludlow LW, Weyand PG (2017). J Appl Physiol. doi:10.1152/japplphysiol.00504.2017 (S, abstract and press)
- Vine et al. (2019/2020). J Strength Cond Res. https://research.stmarys.ac.uk/id/eprint/4139/1/Vine%20et%20al.2019_The%20Metabolic%20Cost%20of%20Load%20Carriage_JSCR_2020%20FINAL%20%283%29.PDF (S)
- Pandolf KB, Givoni B, Goldman RF (1977). J Appl Physiol 43:577–581. doi:10.1152/jappl.1977.43.4.577 (U)
- Tobler W. Hiking function, via Wikipedia. https://en.wikipedia.org/wiki/Tobler%27s_hiking_function (V, secondary)
- Naismith rule, via search snippets (S)
- Vegetius, *Epitoma rei militaris* 1.9, via Wikipedia Military step. https://en.wikipedia.org/wiki/Military_step (S)
- Repo notes: `docs/research/params/drill_paces.md`, `energy_cost_locomotion.md`, `soft_ground_energetics.md`, `endurance_recovery.md`.
