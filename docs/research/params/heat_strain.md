# Heat strain of soldiers in historical kit: model parameters

Status: partial, second pass. Values were checked against primary or secondary full text where noted; the rest are still estimates. Confidence: H = high, M = medium, L = low. Items still unverified are marked **[verify]**.

Legend for the "Checked" column: **Full text** = equation or number read in an open-access paper; **Snippet** = taken from a search summary only; **Wiki** = secondary encyclopaedia text; **Recall** = standard value not re-fetched in this pass; **None** = still unsourced.

## 1. Heat-balance parameters (ISO 7933 / ISO 9920)

| Parameter | Recommended value | Range | Conf. | Checked | Source / note |
|---|---|---|---|---|---|
| Lewis relation (evap. / conv. coefficient ratio) | 16.5 K/kPa (ASHRAE) | 16.5–16.7 K/kPa | M | Full text (16.7) | ISO 7933 as used in the PHS dynamic-clothing paper (PMC7558563) writes R_t,dyn = I_tot,dyn / (i_mt,dyn / 16.7), i.e. 16.7 K/kPa. ASHRAE 16.5 is the older value. Use 16.7 for ISO-consistent work. |
| Convective coefficient vs air speed | h_c not confirmed | — | L | None | ISO 7933 h_c equation not retrieved. Neither PMC7446225 nor PMC7558563 gives h_c. Still needs ISO 7933:2004 text. |
| Radiative coefficient | ~4.7–6.0 W/(m²·K) | — | M | Recall | Standard linearised form, ε≈0.95. Not re-checked. |
| Skin temperature (rest, hot) | 33–35 °C | 33–36 °C | M | Recall | ISO 7933 / Gagge practice. Not re-checked. |
| Max water loss, ISO 7933 limit | 5% body mass; rectal temp limit 38 °C (average subject) | — | M-H | Full text (secondary, PMC7558563) | Quoted from the PHS paper summarising ISO 7933. This is a better-supported limit than the sweat-rate values below. |
| Max sweat rate, acclimatised | ~1.0 L/h (1000 g/h) | 0.9–1.2 L/h | L **[verify]** | None | Attributed to ISO 7933 Dmax; the formula and value were not seen in full text. |
| Max sweat rate, not acclimatised | ~0.65 L/h (650 g/h) | 0.5–0.8 L/h | L **[verify]** | None | As above. |
| Sustained sweat, field marching (acclimatised) | 0.8–1.5 L/h | up to 2–3 L/h peak | M | Snippet | GSSI/Cheuvront summaries. Not re-checked against primary text. |
| Latent heat of vaporisation at ~35 °C | 2.42 MJ/kg | 2.40–2.43 | H | Recall | Standard steam tables. |
| Body specific heat (whole body) | ~3.47 kJ/(kg·K) | 3.3–3.5 | L **[verify]** | None | Gagge two-node value; not checked. |
| Solar load, standing man, clear sun, noon | ~300–400 W absorbed | 200–500 W | L | None | Derived estimate. Shade roughly halves it. Not sourced. |
| Solar load, walking | similar to standing; wind raises convection, offsets part | — | L | None | Derived. |

### 1a. Clothing correction equations (ISO 7933 and ISO 9920), verified

From Table 1 of the ISO 7933 vs ISO 9920 comparison (PMC7446225, Full text). Var = relative air velocity (m/s), Vw = walking speed (m/s), Icl = clothing insulation (clo). Written as in that paper:

- **Dynamic total insulation, nude (CorrIa), ISO 7933:** exp(−0.472 Var + 0.047 Var² − 0.342 Vw + 0.117 Vw²)
- **ISO 9920, nude:** exp(−0.533(Var − 0.15) + 0.069(Var − 0.15)² − 0.462 Vw + 0.201 Vw²)
- **Icl ≥ 0.6 (CorrIT), ISO 7933:** exp(0.043 − 0.398 Var + 0.066 Var² − 0.378 Vw + 0.094 Vw²)
- **Icl ≥ 0.6, ISO 9920:** exp(−0.281(Var − 0.15) + 0.044(Var − 0.15)² − 0.492 Vw + 0.176 Vw²)
- **0 < Icl < 0.6:** linear blend, ISO 7933: ((0.6 − Icl)·CorrIa + Icl·CorrIT)/0.6
- **Evaporative resistance correction, ISO 7933:** CorrE = 2.6·CorrIT² − 6.5·CorrIT + 4.9; i_mdyn = i_mst × CorrE, capped at 0.9
- **Evaporative resistance correction, ISO 9920 (walking-speed form):** exp(−0.468(Var − 0.15) + 0.080(Var − 0.15)² − 0.874 Vw + 0.358 Vw²)
- **Evaporative resistance correction, ISO 9920 (alternative):** 0.3 − 0.5·CorrIT + 1.2·CorrIT²

Also from that source: 1 clo = 0.155 m²·°C/W; ISO 9920 static permeability index for normal clothing i_mst = 0.38 (as stated in the paper). The validity range is 0 ≤ Var ≤ 3 m/s and 0 ≤ Vw ≤ 1.5 m/s.

What remains unverified: ISO 9920 Annex C im tables; the absolute h_c(v) form; the sweat-rate formulas (Dmax); the constants for body mass and specific heat.

Evaporative resistance (ISO 9920 basis): R_e,cl = R_cl / (Lewis × im). Wool coatee-class fabrics have low im (≈0.3–0.4), so evaporation is the binding constraint, not insulation. The ISO 9920 correction for evaporation is now verified (above), but the static im values for historical fabrics are still estimates.

## 2. Clothing insulation (clo) and permeability (im)

| Kit | Icl / clo (est.) | im (est.) | Conf. | Checked | Source / note |
|---|---|---|---|---|---|
| Linen tunic, shirt only (summer) | 0.10–0.15 clo | 0.45–0.60 | L | None | Typical ISO 9920 garment tables; not confirmed. |
| Wool tunic + trousers, unlined | 0.6–0.9 clo | 0.30–0.40 | L–M | Snippet | DTIC BDU fabric tables (ADA237510); not read. |
| Napoleonic wool coatee + shako + shirt | ~1.0–1.3 clo | ~0.25–0.35 | L | None | Estimate from wool-layer tables; no measured reenactor data found. |
| Padded gambeson/aketon (~1 cm quilted wool/linen) | ~0.5–0.8 clo | ~0.25–0.35 | L | None | Estimate. |
| Mail (hauberk) over gambeson | +0.05–0.1 clo over gambeson; im ~0.6–0.8 | — | L | None | Estimate; mail is near-zero insulation. |
| Full plate harness over arming doublet | ~0.5–0.8 clo (arming clothes dominate) | ~0.3–0.6 (open gaps) | L | None | Estimate. Sweat trapped under pads. |
| Bronze hoplite panoply (Dendra-type) | low clo (~0.3–0.5 incl. under-tunic) | open; ~0.5+ | L | None | **Not in Flouris et al. 2024.** That paper does not report clo or im (see §4). These values are estimates only. |
| Linothorax (layered linen) | ~0.3–0.5 clo | ~0.4–0.5 | L | None | Estimate. |

Analogues for validation: USARIEM Technical Report T18-02 (22 cold-weather ensembles, im ≈ 0.31–0.55, im/clo ≈ 0.14–0.40) gives the best published im range for layered wool/synthetic systems. Not re-read this pass. Military total-ensemble "im" and ISO intrinsic imf are not interchangeable (ASTM F1868).

**Armour mass and metabolic cost (Askew, Formenti & Minetti, Proc R Soc B 2011; PMC3248716; Full text).** Four experienced male wearers, mean age 36 ± 4 y, body mass 79 ± 10 kg. Armour mass 35 ± 5 kg (44 ± 3% of body mass). Net metabolic cost in armour versus unloaded: walking 2.1–2.3× higher, running 1.9× (p = 0.009). The paper's stated causes are limb-swing energy and impaired breathing. **Heat strain was not measured or discussed.** No direct heat-strain study on medieval plate was found.

Analogue data from firefighter/EOD suit literature: **not retrieved.** Still open.

## 3. Core-temperature thresholds and work/rest

| Threshold | Value | Conf. | Checked | Source |
|---|---|---|---|---|
| Performance decline begins | core ~38.5 °C | M | Recall | Standard heat-stress literature. |
| Heat exhaustion | core 39–40 °C, symptoms | M | Recall | Standard clinical definitions. |
| Heat stroke | core >40 °C with CNS dysfunction | H | Recall | Standard. |
| Core limit used in Flouris model | 38.5 °C stop | — | Full text | Flouris et al. 2024 Study 4 stopped the model at 38.5 °C core. |
| WBGT flag categories (TB MED 507, 2022 ed.) | Cat 1 ≈ <78 °F (≤25.5 °C) up to Cat 5 >90 °F (>32 °C) | H | Recall | TB MED 507 (12 Apr 2022) supersedes 2003 ed. Not re-read. |
| Work/rest, very heavy work, Cat 5 | 10 min work / 50 min rest; 1 qt/h water | M | Recall | Field poster extracted from TB MED 507 Table 1. |
| Body armour WBGT add-on | +5 °F in humid climates | M | Recall | Army Bavaria card (secondary). |

Military heat-injury rates in marching troops: **not quantified** (still open).

## 4. Historical heat casualties

| Event | Evidence | Conf. | Checked | Source |
|---|---|---|---|---|
| Monmouth 1778 | Wikipedia states temperatures "frequently exceeded 90 °F (32 °C)" and "caused casualties from heat exhaustion" (British march). It says "the majority were from heat-related illness and exhaustion rather than combat" for both armies, with no number. It states "a third of the German Auxiliaries were overcome by heat" (footnote 142). Doc's earlier figures (~100 British heat-stroke deaths; 304 bodies on field) are from McHenry/battlefield sites. They were **not** re-checked against those primary texts. | M for qualitative; L for counts | Wiki | Wikipedia (Battle of Monmouth, footnotes 38, 39, 118, 120, 142). McHenry, Dearborn and Stryker still unread. |
| Hattin 1187 | Wikipedia's article does not mention heat or hot weather. It documents thirst: the army passed the "Springs of Turan, which were entirely insufficient"; Franks camped on an "arid plateau"; Guy's soldiers were "overwhelmed by thirst and wounds" (Housley, Runciman, Richard). No casualty total. The doc's earlier claim that Nicolle argues heat was "not decisive" was **not verified**. | M (thirst); L (heat as a factor) | Wiki | Wikipedia (Battle of Hattin). Fordham and Cambridge sources still unread. |
| Carrhae 53 BC | Wikipedia gives the date as 9 June 53 BC (Ovid, Fasti 6). It does not discuss a date dispute, and it does not mention heat, midsummer, dust or noon. Casualties from Plutarch, Crassus 31.7: ~20,000 killed, ~10,000 captured. Doc's earlier attribution to Dio was wrong. Plutarch also says the army was led into desert "far from any water" and 4,000 wounded were killed the next morning. | M (losses); L (heat) | Wiki | Wikipedia (Battle of Carrhae, citing Plutarch). Doc's "midsummer, noon, dust" claim is unconfirmed by this source. |
| Talavera 1809 | Wikipedia's article does **not** mention heat or soldiers collapsing from heat before battle. It does say wounded men were burned when the dry grass caught fire ("roasted alive", Elley). Casualties: British 5,363–6,268 (Oman, Napier); French 7,268–7,394 (Napier, Oman); Spanish "several hundred" to 1,200. The doc's heat-collapse claim is **unsupported** and has been removed. | M (casualties); none (heat) | Wiki | Wikipedia (Battle of Talavera). |
| Vimeiro 1808 | Not searched. | — | None | — |
| Bunker Hill 1775 | Not searched. | — | None | — |
| Gettysburg / Bull Run | Not searched. | — | None | — |
| Roman summer marches | No quantified source found. | — | None | — |

## 5. Dehydration and water carriage

| Parameter | Recommended value | Range | Conf. | Checked | Source |
|---|---|---|---|---|---|
| Performance loss threshold | ≈2% body mass deficit | 2–3% | M | Snippet | Cheuvront & Kenefick 2014 (Compr Physiol, PubMed 24692140). PubMed page was not readable in this pass (cookie wall). Snippet-level only. |
| Hypohydration definition | body-water deficit >2% of body mass | — | M | Snippet | Sawka, Cheuvront & Kenefick review, as quoted in a search summary. Not read. |
| Performance loss per % body mass | ~2–6% per % BM in heat | 1–8% | L | None | The doc's earlier figure is still unverified. The search turned up a 2019/2015 meta-analysis (Savoie/Goulet; Sports Med) with a VO2peak decrement of 2.6 ± 0.8% per % BM above a 2.8% threshold (95% CI 0.7–4.5%). Its link to the 2010 review is not confirmed, so treat this as one published estimate, not a rule. |
| Endurance meta-analysis (Goulet 2011, 2013) | 2.20% mass loss gave no significant change in self-paced time-trial performance (change 0.06%, p = 0.94). Only with NEV protocols did ≥2% body mass loss impair performance (p = 0.03). | — | M | Snippet | Search summary only. |
| Cheuvront et al. 2010 | Identified: Cheuvront SN, Kenefick RW, Montain SJ, Sawka MN. "Mechanisms of aerobic performance impairment with heat stress and dehydration." J Appl Physiol 109(6):1989–95. This is a mechanistic review. Its quantitative content was **not retrieved** (DOI and PubMed fetches failed). | — | — | Snippet | Full text still needed. |
| Sweat rate, marching in heat, unacclimatised | 1.0–1.5 L/h | 0.8–2.0 L/h | M | Snippet | GSSI / Cheuvront summaries. |
| Water needs, marching 8 h at 30 °C | ~8–12 L total | — | L | None | Derived from sweat rate; not verified. |
| Water carried by era | Not researched in this pass (Wikipedia "Canteen (military)" returned 404). | — | — | None | Gap. |

## Gaps (still open after this pass)

- ISO 7933 convective coefficient h_c(v), sweat-rate (Dmax) formulas and their g/h values; ISO 9920 Annex C im table. Need ISO text or a paper that reproduces them. The clo wind-correction equations are now verified (§1a).
- Cheuvront et al. 2010 full numbers (mechanistic review; DOI and PubMed fetches failed).
- Flouris et al. 2024 does not report clo, im, rectal temperature, sweat rate, body mass loss or thermal sensation (see §2 and §4). The "30–36 °C" ambient in earlier notes is not in the main text; the text gives estimated June conditions at Troy of 24–29 °C and 70–85% RH for the battlefield, with no measured lab range.
- Reenactor or museum kit weights and im measurements; firefighter/EOD analogue studies.
- Vimeiro, Bunker Hill, Gettysburg, Roman summer marches: heat casualty counts.
- Monmouth: primary counts from McHenry, Dearborn and Stryker (Wikipedia gives qualitative statements only).
- Hattin: Fordham and Cambridge sources (heat and historians' disagreement) not read.
- Historical water carriage (skins, canteens, carriers) with capacities.
- Military heat-injury rates per 1000 marching soldiers.
- Search budget for this session was exhausted after four web searches; later work used targeted fetches only.

## Sources consulted

Full text read this pass:
- Flouris AD, Petmezas SB, et al. "Analysis of Greek prehistoric combat in full body armour based on physiological principles." PLoS ONE 19(5): e0301494 (2024). doi:10.1371/journal.pone.0301494. Full text via dx.plos.org redirect.
- ISO 7933 vs ISO 9920 clothing correction comparison, "Comparison of correction factor for both dynamic total thermal insulation and evaporative resistance between ISO 7933 and ISO 9920." PMC7446225.
- PHS dynamic thermophysical clothing paper, "The Effects of the Dynamic Thermophysical Properties of Clothing and the Walking Speed Input Parameter on the Heat Strain of a Human Body Predicted by the PHS Model." PMC7558563.
- Askew GN, Formenti F, Minetti AE. Proc R Soc B (2011). PMC3248716.
- Wikipedia: Battle of Monmouth; Battle of Talavera; Battle of Hattin; Battle of Carrhae (secondary; footnotes followed where visible).

Identified but not read in full (search snippets or abstract-level only):
- Malchaire et al. (2001), PHS model, Annals of Occupational Hygiene 45:123–135. Abstract only.
- Cheuvront SN, Kenefick RW, Montain SJ, Sawka MN (2010). Mechanisms of aerobic performance impairment with heat stress and dehydration. J Appl Physiol 109(6):1989–95.
- Cheuvront SN, Kenefick RW (2014). Dehydration: physiology, assessment, and performance effects. Compr Physiol. PubMed 24692140.
- GSSI Sport Science Exchange 214 (fetch returned 503).
- Goulet ED et al., meta-analysis of hypohydration and endurance (2011, 2013). Snippet only.
- Savoie FA et al. meta-analysis, Sports Med (2015; 2019 record). Snippet only; attribution unclear.
- USARIEM Technical Report T18-02; DTIC ADA237510; TB MED 507 (12 Apr 2022); ASTM F1868; ISO 9920:2007; ISO 7933:2004. Titles and summaries only; not read.
- Monmouth primary: McHenry, Dearborn, Stryker. Not read.
