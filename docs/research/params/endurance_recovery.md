# Endurance and Recovery Parameters for Soldiers

Research note for the battle simulator. Scope: short-term exhaustion (W' and its reconstitution) and long-term endurance (sustained work, marching, sleep loss).

Confidence key: **V** = verified in this session against the source text or abstract; **S** = verified only through a secondary snippet or summary; **U** = not verified in this session (citation from memory or unsourced estimate). Treat U items as hypotheses to check.

---

## 1. VO2max: trained soldiers, recruits, pre-industrial labourers

| Population | Value (ml/kg/min) | Source | Conf. |
|---|---|---|---|
| Young US soldiers (representative) | ~50 | Older US Army report on basic trainees (US and Korea), as summarised in search results | S |
| Volunteer young men (measured) | 49.4 ± 4.5 | Recent volunteer study; compared with 50th percentile of 48 for men aged 20–29 in a national database | S |
| British Army infantry and artillery recruits, pre-training | ~56–58 | Predicted from cycle ergometry, several British Army studies | S |
| Junior infantry recruits, change over 5 months training | −2.4% predicted VO2max | British Army study (possible ceiling effect for already-fit recruits) | S |
| Pre-industrial labourers | **No source found** | Searched; nothing on historical aerobic capacity | U |

Caveats: most modern values are predicted from submaximal or field tests, not measured. Populations and decades differ. The pre-industrial value is not sourced. As a placeholder only, a range of 40–50 ml/kg/min for labourers is my unsourced estimate (**U**). Do not use it as a calibrated number without a primary source.

## 2. Critical power, CP as % VO2max, and W'

**Poole DC, Burnley M, Vanhatalo A, Rossiter HB, Jones AM (2016). Critical Power: An Important Fatigue Threshold in Exercise Physiology. Med Sci Sports Exerc 48(11):2320–2334. doi:10.1249/MSS.0000000000000939.** (**V**, fetched)
- CP at 70–80% VO2max in healthy young subjects (LT/GET at 50–65%). Well-trained individuals: CP approx. 80–90% VO2max (the review gives both ranges, see text).
- W' is expressed in kJ, with time to intolerance above CP given by T_lim = W'/(P − CP).
- Exhaustion above CP occurs within roughly 2–15 min. Above CP by 10%: about 12 min to exhaustion.
- W' half-time of recovery approx. 5 min, slower than PCr resynthesis.
- W' reduced ~45% at altitude, and ~30–50% in CHF and COPD versus controls.

**Black MI, Jones AM, Kelly JA, Bailey SJ, Vanhatalo A (2016). The constant work rate critical power protocol overestimates ramp incremental exercise performance. Eur J Appl Physiol 116(11):2415–2422. doi:10.1007/s00421-016-3491-y.** (**V**, fetched)
- W' best-fit 18.4 ± 5.7 kJ; worst-fit 18.5 ± 4.6 kJ (Table 1).
- CP = 66 ± 4% of ramp peak power; CP 242 ± 48 W (best fit). Population not checked in this session.

**Jones AM et al. (2010), Monod & Scherrer (1965):** requested values not verified. Jones 2010 is cited from memory as *Med Sci Sports Exerc* 42(10):1876–1890; Monod & Scherrer as *Ergonomics* 8:329–338. Both **U**. Search returned only secondary references to them.

Summary of W' values: ~16–18.5 kJ in the two data points found (**S/V**). No verified value for soldiers or for CP as % VO2max of soldiers. Working range 12–25 kJ (**U**).

Time-to-exhaustion at a given %VO2max for soldiers: not found in this session (**U**). Use CP model: T_lim = W'/(P − CP) for above-CP work.

## 3. W' reconstitution (recovery of work capacity)

**Skiba PF, Chidnok W, Vanhatalo A, Jones AM (2012). Modeling the expenditure and reconstitution of work capacity above critical power. Med Sci Sports Exerc 44(8):1526–1532. doi:10.1249/MSS.0b013e3182517a80.** (**S** for the equation; the paper itself was not fetched)
- Equation as implemented in open-source tools: τ = 546 · exp(−0.01 · DCP) + 316, in seconds, where DCP = CP − mean power of recovery intervals below CP (watts). Reconstitution is taken as exponential with rate 1/τ.
- Model was built from 60 s severe / 30 s recovery intermittent protocol (**S**).
- Implied τ for DCP = 0, 50, 100 W: 862 s, 647 s, 517 s (≈ 8.6–14.4 min). Mono-exponential with a 5 min half-time (Poole 2016) implies τ ≈ 433 s. The Skiba τ is therefore roughly 1.2–2× slower than the half-time-derived τ (**computed from V and S values**).

**Sign convention and reproduction disagreement (S):** one R implementation writes exp(+0.01·dp), so check the definition of dp before porting. A GoldenCheetah user reported τ = 408 s from their own DCP calculation versus 395 s in a file. Possible cause: static vs dynamic DCP, or smoothing.

**Critiques and later models (S, secondary only):**
- Skiba 2015 differential form. Time constant depends only on CP and W'; not individualisable as currently formulated.
- Chorley and colleagues (2019; cited in secondary summaries): reconstitution slows after repeated severe-intensity efforts. Not verified against the paper.
- Caen (2019): cited in secondary summaries for individual variation in τ. **Not verified**: searches returned unrelated particle-physics results. Treat the attribution as unconfirmed.
- Mono-exponential underestimates W' reconstitution at short recovery (≲2 min) and overestimates at longer recovery (secondary summary).
- Bi-exponential fits better from 15 s to 15 min (Caen 2021; Chorley 2022, per secondary summary). **Chorley, Lamb et al. (2023), "A dynamic model of the bi-exponential reconstitution and expenditure", Eur J Sport Sci (doi 10.1080/17461391.2023.2238679)** appears in search; abstract not fetched (**S**).
- Hydraulic model reported to outperform three work-balance models on five datasets (arXiv 2108.04510; **S**).
- Clark & Macdermid (2021), Curr Res Physiol 4:139–144 (**V**, fetched): four CP models give different CP and W' values, inversely related (higher CP ⇒ lower W').

**Recovery time for practical use:** a half-time around 5 min (Poole 2016) for short-term recovery; τ ≈ 7–14 min for Skiba-type model. Individual variation is large and unresolved.

## 4. Sustainable work intensity over hours; glycogen; halts

- **Bink, B. (1962). The physical work capacity in relation to working time and age. Ergonomics 5:25–28.** (**S**: title and citation via secondary). Bink's own % VO2max figure **not found**.
- Åstrand (1960), as cited in a secondary paper: 40% VO2max limit for construction work. (**S**)
- Secondary summary of a 1985 *Ergonomics* review: general tolerance limit for an 8-hour day of mixed physical work ≈ 30–35% VO2max (**S**).
- DTIC report: 21–50% VO2max for an 8-hour day, depending on activity and test mode (**S**).
- Polish occupational study: 30–40% VO2max well tolerated for daily work (**S**).
- 4-hour and 12-hour sustainable intensities: **not found** (**U**). Suggested placeholders: ~40–50% for 4 h, ~30–35% for 8 h, ~25–30% for 12 h. These are unsourced interpolations.
- Glycogen depletion timescales, effects of food and rest, and 50/10 march patterns: **not searched in this session**. Use only after a proper search (**U**).

## 5. Historical march capacities

**Vegetius, Epitoma rei militaris (De re militari), I.9 (V/S):** recruits were trained to march 20 Roman miles in five summer hours at military pace; 24 Roman miles at quick pace. Practice marches of this length were required three times a month. Roman mile ≈ 1,000 paces of 5 Roman feet ≈ 1,480 m (**S**, from a reference table).
- 20 Roman miles ≈ 29.6 km in 5 h ≈ 5.9 km/h (≈ 18–19 modern miles). 24 Roman miles ≈ 35.5 km in 5 h ≈ 7.1 km/h.
- Sources agree on the figures (UMass Lowell and Classics for All translations, Clarke 1767 translation). Verify against the Latin text or a scholarly edition before citing.

**Davout, III Corps, Austerlitz (1805):**
- Secondary sources give ~80 miles (≈129 km) from the camp near Vienna to the battlefield, with a planned 40 miles/day for two days (**S**). The user's figure of ~110 km in 48 h is **not confirmed** by sources found here.
- Sources conflict on duration: one says 32 marching hours over 48 elapsed hours with heavy packs (**S**); another describes a "forced march of 48 hours" (**S**).
- Corps did not arrive in time or in full strength; leading elements reached Telnitz area (**S**).
- Straggler numbers: **not found**. Corps strength ~6,600 men is a baseline only (**S**).

**Light Division / Craufurd, Navalmoral to Talavera (1809):**
- Secondary account: 42 miles (≈68 km) in 26 hours, starting before dawn, with a halt in the heat of the day and a final 21-mile stretch in the afternoon (**S**, military history blog and reenactment site). Average ≈ 2.6 km/h including halts.
- Brigade arrived too late for the battle. Verify against Oman, *History of the Peninsular War* vol. 2 (Project Gutenberg, not yet read).

**Harold Godwinson, York to Hastings (1066):**
- Traditional: ~200 miles in ~10 days. Tom Licence (UEA; presented 2026) argues the land march is largely unsupported and the army moved substantially by sea (**S**, news coverage). Note for the simulator: the march premise itself is disputed. Do not use as a calibration point.
- Mounted housecarls at 25–40 miles/day were proposed by Rex and others (**S**); these are speculative.

**Straggler fraction:** no verified figure for any historical march found in this session (**U**).

## 6. Sleep deprivation

**Van Dongen HPA, Maislin G, Mullington JM, Dinges DF (2003). The cumulative cost of additional wakefulness. Sleep 26(2):117–126.** (**S**, via abstract summary)
- n = 48 healthy adults (21–38 y). 14-day sleep restriction at 4, 6 or 8 h in bed per night, plus a 3-night total deprivation arm.
- Lapses in alertness rose near-linearly with cumulative wakefulness beyond a threshold of ~15.84 h (s.e. 0.73 h), regardless of schedule.
- Subjective sleepiness: acute jump, then small further increases.

**Systematic review in military personnel (Petrofsky et al., 2021; author/year from secondary, **U**):** cognitive performance declines with sleep deprivation; reaction time, processing speed, response accuracy and decision making most affected.

**36-hour military study (**S**):** simple reaction time slowed and perceived exertion rose, while shooting accuracy and technical skill were preserved.

**Summary:** complex cognition degrades before simple psychomotor and physical performance (**S**, older summaries). A "~25% per 24 h" figure was found only in a patent document. **Rejected** as unreliable. Day-by-day figures for 24/48/72 h were not found in verified sources (**U**).

"Lowe 2017" (Nutr Rev, 25 trials) was found in search but is a caffeine review, not a 24–72 h breakdown. Not used for numbers (**S**).

---

## Recommended model values

| Parameter | Recommended value | Range | Confidence | Basis |
|---|---|---|---|---|
| VO2max, trained soldier | 50 ml/kg/min | 45–58 | Medium | Sec. 1 (S) |
| VO2max, untrained recruit | 45–50 ml/kg/min | 40–50 | Low | Inferred; no verified value |
| VO2max, pre-industrial labourer | 40 ml/kg/min | 35–48 | Very low | Unsourced estimate (U) |
| CP as % VO2max, fit young men | 75% | 70–80% (up to 80–90% for well-trained) | Medium | Poole 2016 (V) |
| CP as % peak power (ramp) | 66% | 60–70% | Medium | Black 2016 (V) |
| W' capacity | 18 kJ | 12–25 kJ | Low–medium | Black 2016 (V), SSE data (S); no soldier data |
| Short-term W' recovery half-time | 5 min | 3–8 min | Medium | Poole 2016 (V) |
| Skiba τ (short-term fatigue recovery) | 500–860 s, use 650 s | 400–900 s (from DCP 0–100 W) | Low–medium | Skiba 2012 eqn (S); disputed |
| Long-term sustained work intensity, 8 h | 30–35% VO2max | 21–40% | Medium | Secondary reviews (S) |
| Sustained intensity, 4 h / 12 h | 40–50% / 25–30% | — | Low | Interpolation (U) |
| Long-term fatigue time constant | **Not found** | — | None | (U) |
| Daily march, normal | 20 Roman miles ≈ 30 km in 5 h | 25–35 km/day | Medium | Vegetius (S) |
| Forced march, short burst | 42 mi (68 km) in 26 h incl. halts | 35–70 km per 24 h | Low | Light Division (S); Davout ~129 km/48 h (S) |
| Sleep loss cognitive threshold | ~16 h continuous wakefulness | 15–17 h | Medium | Van Dongen 2003 (S) |
| Straggler fraction | **Not found** | — | None | (U) |

## Disagreements

1. **Skiba τ vs bi-exponential models.** Mono-exponential misfits at short and long recovery (S). Chorley/Caen claim individual variation; the Skiba model fixes it by formula.
2. **Skiba sign convention and reproduction.** Implementations disagree (S).
3. **CP models.** Different CP and W' values from the same data (Clark & Macdermid 2021, V).
4. **Davout duration.** 32 vs 48 h, and 80 vs 110 km (S).
5. **Light Division.** Secondary account only; no primary confirmation.
6. **Harold's march.** Traditional account vs Licence's sea-based reconstruction (S).
7. **Sustained intensity limit.** 21–50% (DTIC) vs 30–35% (1985 review) vs 40% (Åstrand). Bink's own figure not found.
8. **Vegetius pace.** Sources agree; one forum source gives 25 miles in 5 h with full gear (not Vegetius; **U**).

## Gaps to close before use

Research status (this session): the WebSearch budget for the turn was exhausted on the first query, so no new sources were searched. One direct WebFetch of PubMed 22382171 (Skiba 2012) returned only a cookie notice, with no abstract. No values in this file were changed, and no U or S item was upgraded. All items below remain open.

- Primary text of Skiba 2012 (abstract at PubMed 22382171) and Caen 2019 / Chorley 2019 (attributions unverified).
- Jones 2010 and Monod & Scherrer 1965 W' values for trained men (**U**).
- Bink 1962 full text (*Ergonomics* 5:25–28).
- Glycogen, food and 50/10 march patterns; long-term fatigue time constant.
- Straggler data (Austerlitz literature: Petre, Chandler; Oman for Talavera).
- Sleep-loss day-by-day data (Van Dongen 2003 full text; military systematic review author/year).
- Historical VO2max estimates for pre-industrial labourers.
