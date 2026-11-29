# Heat strain of soldiers in historical kit: model parameters

Status: partial. Several items were not confirmed from primary text (see "Gaps"). Values marked **[verify]** are recalled from standard references and were not checked against the source text in this pass. Confidence: H = high, M = medium, L = low.

## 1. Heat-balance parameters (ISO 7933 / ISO 9920)

| Parameter | Recommended value | Range | Conf. | Source / note |
|---|---|---|---|---|
| Lewis relation (evap. / conv. coefficient ratio) | 16.5 K/kPa at sea level | 16.2–16.8 K/kPa | H | ASHRAE HoF (1993) via search summary; varies slightly with T |
| Convective coefficient vs air speed | h_c ≈ 3.0–3.5 W/(m²·K) still air (clothed), rising roughly with v^0.5–0.6 | — | L | ISO 7933 Annex form; exact equation **not confirmed** |
| Radiative coefficient | ~4.7–6.0 W/(m²·K) | — | M | Standard linearised form, ε≈0.95 |
| Skin temperature (rest, hot) | 33–35 °C | 33–36 °C | M | ISO 7933 / Gagge two-node practice |
| Max sweat rate, acclimatised | ~1.0 L/h (1000 g/h) | 0.9–1.2 L/h | M **[verify]** | ISO 7933 limit basis |
| Max sweat rate, not acclimatised | ~0.65 L/h (650 g/h) | 0.5–0.8 L/h | M **[verify]** | ISO 7933 limit basis |
| Sustained sweat, field marching (acclimatised) | 0.8–1.5 L/h | up to 2–3 L/h peak | M | GSSI/Cheuvront summaries (sweat loss 1–2 L/h typical, 3–4 L/h in some trained athletes) |
| Latent heat of vaporisation at ~35 °C | 2.42 MJ/kg | 2.40–2.43 | H | Standard steam tables |
| Body specific heat (whole body) | ~3.47 kJ/(kg·K) | 3.3–3.5 | M **[verify]** | Gagge two-node value |
| Solar load, standing man, clear sun, noon | ~300–400 W absorbed (≈ 0.4–0.6 × projected area × ~1000 W/m² direct+diffuse) | 200–500 W | L | Derived estimate; no source checked. Shade halves it roughly |
| Solar load, walking | similar to standing; wind raises convection, offsets part | — | L | Derived |

Evaporative resistance (ISO 9920 basis): R_e,cl = R_cl / (Lewis × im). Wool coatee-class fabrics have low im (≈0.3–0.4), so evaporation is the binding constraint, not insulation. Search confirmed that ISO 9920 gives two empirical equations for clothing evaporative resistance (one using relative air velocity and walking speed) but the coefficients were not retrieved.

## 2. Clothing insulation (clo) and permeability (im)

| Kit | Icl / clo (est.) | im (est.) | Conf. | Source / note |
|---|---|---|---|---|
| Linen tunic, shirt only (summer) | 0.10–0.15 clo | 0.45–0.60 | L | Typical ISO 9920 garment tables; not confirmed |
| Wool tunic + trousers, unlined | 0.6–0.9 clo | 0.30–0.40 | L–M | Military ensemble data: DTIC BDU fabric tables (ADA237510) |
| Napoleonic wool coatee + shako + shirt | ~1.0–1.3 clo | ~0.25–0.35 | L | Estimate from wool-layer tables; no measured reenactor data found |
| Padded gambeson/aketon (~1 cm quilted wool/linen) | ~0.5–0.8 clo | ~0.25–0.35 | L | Estimate |
| Mail (hauberk) over gambeson | +0.05–0.1 clo over gambeson; im ~0.6–0.8 (metal is evaporation-permeable only in gaps) | — | L | Mail is near-zero insulation but poor cover; not confirmed |
| Full plate harness over arming doublet | ~0.5–0.8 clo (plate ~0; arming clothes dominate) | ~0.3–0.6 (open gaps) | L | Plate is a radiant/convective shell; sweat trapped under pads |
| Bronze hoplite panoply (Dendra-type) | low clo (~0.3–0.5 incl. linen under-tunic) | open; ~0.5+ | L–M | Flouris et al. 2024 (see §4) found acceptable heat burden |
| Linothorax (layered linen) | ~0.3–0.5 clo | ~0.4–0.5 | L | Estimate |

Analogues for validation: US military ensemble comparisons (USARIEM Technical Report T18-02, 22 ensembles, im ≈ 0.31–0.55, im/clo ≈ 0.14–0.40) are cold-weather kit and give the best published im range for layered wool/synthetic systems. Note: military "im" (total-ensemble) and ISO imf (intrinsic) are not interchangeable (ASTM F1868).

Heat strain in armour: the best-known work (Askew, Formenti & Minetti, Proc R Soc B, 2011; PMC3248716) measured metabolic cost of replica armour, not heat strain. Net cost of walking in armour ~2.1–2.3× unloaded, running ~1.9×. Heat was not a headline variable. A direct heat-strain study on medieval plate was **not found**.

Analogue data from firefighter/EOD suit literature was **not retrieved** in this pass.

## 3. Core-temperature thresholds and work/rest

| Threshold | Value | Conf. | Source |
|---|---|---|---|
| Performance decline begins | core ~38.5 °C | M | Standard heat-stress literature |
| Heat exhaustion | core 39–40 °C, symptoms | M | Standard clinical definitions |
| Heat stroke | core >40 °C with CNS dysfunction | H | Standard |
| WBGT flag categories (TB MED 507, 2022 ed.) | Cat 1 ≈ <78 °F (≤25.5 °C) up to Cat 5 >90 °F (>32 °C) | H | TB MED 507 (12 Apr 2022) supersedes 2003 ed. |
| Work/rest, very heavy work, Cat 5 | 10 min work / 50 min rest; 1 qt/h water | M | Field poster extracted from TB MED 507 Table 1 |
| Body armour WBGT add-on | +5 °F in humid climates | M | Army Bavaria card (secondary) |

Military heat-injury rates in marching troops were **not quantified** in this pass.

## 4. Historical heat casualties

| Event | Evidence | Conf. | Source |
|---|---|---|---|
| Monmouth 1778 | Sgt McHenry: ~100 British deaths from heat stroke on the march, plus 30–40 from skirmishing. Continental burial parties counted 304 bodies on battlefield (both sides). Henry Dearborn diary notes heat deaths on both sides. No reliable total heat-death figure. | M (secondary-cited) | battlefields.org; monmouthhistory.org; Stryker, *The Battle of Monmouth* (not read) |
| Hattin 1187 | Heat and thirst central in accounts (Springs of Turan insufficient, Saladin burning brush). Historians disagree on weight: Nicolle (Cambridge chapter) argues heat was not decisive. No casualty total. | M | Fordham Medieval Sourcebook; Cambridge J. Medieval Mil. Hist. |
| Carrhae 53 BC | Heat and thirst before battle; Plutarch: midsummer, noon, dust. Date disputed (June 53 vs 6 May 53). Losses >20,000 killed, ~10,000 captured (Dio-derived). | M | Britannica; UChicago Encyclopaedia Romana |
| Talavera 1809 | Secondary sources: soldiers collapsing from heat before fire; battle casualties ~6,268 (British 5,363). Heat deaths not separated. | L | Wikipedia; History-Rise (popular); Oman vol. II (not read) |
| Vimeiro 1808 | Nothing found | — | — |
| Bunker Hill 1775 | Not searched | — | — |
| Gettysburg / Bull Run | Not searched | — | — |
| Roman summer marches | No quantified source found | — | — |

## 5. Dehydration and water carriage

| Parameter | Recommended value | Range | Conf. | Source |
|---|---|---|---|---|
| Performance loss threshold | 2% body mass deficit | 2–3% | M | Cheuvront & Kenefick 2014 (Compr Physiol); GSSI summary; 41/60 observations (68%) significant at ≥2% |
| Performance loss per % body mass | ~2–6% per % BM in heat (roughly linear above 2%) | 1–8% | L | Cheuvront et al. 2010 **not retrieved**; cited value is a widely-quoted rule of thumb, verify |
| Sweat rate, marching in heat, unacclimatised | 1.0–1.5 L/h | 0.8–2.0 L/h | M | GSSI / Cheuvront summaries |
| Water needs, marching 8 h at 30 °C | ~8–12 L total | — | L | Derived from sweat rate; verify |
| Water carried by era | Not researched | — | — | Gap |

Cheuvront 2010 specifically was **not located**. The closest confirmed reviews are Cheuvront & Kenefick 2014 (PubMed 24692140) and the 2003 Cheuvront review (2–7% BM significantly reduces endurance performance in heat).

## Gaps (not resolved this pass)

- ISO 7933 convection and sweat-limit equations; ISO 9920 clo wind-correction and Annex C im table (paywalled; only summary-level values here).
- Cheuvront et al. 2010 full numbers.
- Reenactor or museum kit weights and im measurements; firefighter/EOD analogue studies.
- Vimeiro, Bunker Hill, Gettysburg, Roman summer marches: heat casualty counts.
- Historical water carriage (skins, canteens, carriers).
- Military heat-injury rates per 1000 marching soldiers.

## Sources consulted

- Flouris AD, Petmezas SB, et al. "Analysis of Greek prehistoric combat in full body armour based on physiological principles." PLoS ONE 19(5): e0301494 (2024). (Via search summaries: 13 Hellenic Marines, 11 h protocol, 30–36 °C.)
- Askew GN, Formenti F, Minetti AE. Proc R Soc B (2011); PMC3248716.
- USARIEM Technical Report T18-02 (cold-weather ensemble im/clo comparison).
- ASTM F1868 (im definition); DTIC ADA237510 (BDU im tables).
- TB MED 507, *Heat Stress Control and Heat Casualty Management*, 12 Apr 2022.
- Cheuvront SN, Kenefick RW. "Dehydration: physiology, assessment, and performance effects." Compr Physiol (2014); PubMed 24692140.
- GSSI Sport Science Exchange 214, "Does dehydration really impair endurance performance?"
- Battlefields.org, Monmouth; Monmouth Historical Society; Fordham Medieval Sourcebook (Hattin); UChicago Encyclopaedia Romana (Carrhae).
- ISO 7933:2023 and ISO 9920:2007 (titles, structure and summaries only).
