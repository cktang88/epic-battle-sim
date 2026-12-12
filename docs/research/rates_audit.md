# Rates audit: every rate, threshold, multiplier and time constant in the sim engine

Update for historical-v3.4 — [accepted surrender](audit/surrender.md) takes every remaining soldier alive. The mortality fractions discussed under R11 below describe the earlier engine.

Date: 2026-11-29. Scope: `crates/sim/src/*.rs` (tuning.rs first, then morale, combat, movement,
tactics, physio, command, world, env, terrain, sim, data) and the per-type rate fields in
`crates/sim/data/*.json`. Checked against `docs/research/**` and `docs/VALIDATION.md`. No code or
data was edited.

Owner's rule: very few things are constant set rates; most depend on other factors. A hard-coded
rate must cite a specific source.

## Classification key

- **S**: sourced. The cited doc gives the value (or a range that contains it), and the doc rests on
  a named source (primary text, study, or a named secondary book or paper). "S(weak)" means the doc
  marks the source as secondary, a blog, [K]/[E] or low confidence, or the doc supplies the
  observation and the engine converts it with a judgment step.
- **D**: derived from simulated factors, or calibrated to a sourced observation through the model
  (the calibration target is named). A pure identity knob (a 1.0 multiplier) is also D.
- **U**: unsourced. This includes values that copy a "suggested coefficient" from
  `morale_cohesion.md` section 9 or `charge_nerve.md` rules R1-R9. Those docs label such numbers as
  "engine proposals, not measured values" or [J], so they do not meet the owner's rule.
- **P**: marked PROVISIONAL in code or docs.
- **DEAD**: the constant is defined but does not affect the run. It is still classified.

Priority (H/M/L) reflects how much the constant drives outcomes, judged from where it is used.
Per-minute morale drains, thresholds, rally, pursuit and lethality terms are H.

## Summary

### Counts (one row per constant or tight constant group; 262 rows)

| Class | Rows | of which High priority |
|---|---|---|
| S (incl. S(weak)) | 28 | 7 |
| D | 10 | 1 |
| U | 214 | 77 |
| P | 10 | 5 |
| **Total** | **262** | **90** |

- About 82% of rows (86% of high-priority rows) are unsourced. Most H-priority constants are U. The best-sourced parts of the
  engine are the physiology (Pandolf, Askew, Skiba, Poole, Knapik, Zamparo), `melee_mult` and the
  melee killed fraction (Ilerda), and the cavalry gallop and charge distances (weak sources).
- 9 tuning fields are DEAD: `melee_fatigue`, `f_walk`, `f_quick`, `f_run`, `f_recover`, `misread`,
  the movement heat factor, side `reputation`, and in effect `f_fire`, because physio.rs recomputes
  `fatigue` every tick. The comment at tuning.rs:186 cites terrain_movement.md for values that are
  never used.
- About 20 morale constants copy `morale_cohesion.md` section 9 "suggested coefficients". That doc
  says these are engine proposals with "Low" confidence on "all numerical coefficients". Citing it
  does not make them sourced.
- Almost every rate is a fixed number with at most a quality term. The research names other
  factors: culture and era (`civ_era_morale.md`), experience, leadership, fatigue, visibility and
  terrain (contagion radius), and success or failure. Few constants depend on these.

### Top 15 high-priority U/P constants, and what research would settle them

| # | Constant (ID) | Why it matters | Research that would settle it |
|---|---|---|---|
| 1 | Loss-rate morale drain `m_loss_k` 0.03, `m_loss_ref` 0.01, unbounded amplifier above 3%/min, 5-min window (M01-M04) | Main per-minute driver of every break | Timed unit casualty and break sequences: Clark 1954 ORO report (actual text); Napoleonic regimental journals and Muir chs. on morale; Bodart tables split by phase. Fit drain to the "rate dominant, 2-3x cumulative" finding (`morale.md` s6). |
| 2 | Rout, waver and shaken thresholds `th_rout` 0.25 ±0.05 by quality, `th_waver` 0.38, `th_shaken` 0.5; rout on cohesion below 0.1 (M32-M35) | Decides when every body breaks | No fixed threshold exists (Clark). Fit the distribution: about one third of battalions over 40% loss before breaking, with units holding at 60-70% (27th Inniskilling, Albuera). Add culture and era terms (`civ_era_morale.md` open items: Livy 10.28, Thuc 5.70, Hdt 7.223). |
| 3 | Push to cohesion loss 0.3/min x magnitude, and `m_push` 0.12/min, `push_speed` 0.35 m/s (X24-X26, M25) | VALIDATION: decides Thermopylae and Cannae | Metres given per hour before a break: Polybius 3.115, 18.25; BG 1.25; Sabin 2000 (OCR the gwern scan); `ground_given.md`. Make disorder depend on drill, depth and whether the retreat is controlled. |
| 4 | Flank and rear fear `m_flank` 0.10, `m_rear` 0.18 (M10-M11, P) | Decides envelopment battles | Timed flank-to-break cases: Albuera (Colborne's brigade vs the Vistula lancers), Quatre Bras 69th, Pydna (Plutarch Aem. 20-21), Zama (Polybius 15.14). Should depend on drill (refusing a flank), formation and visibility. |
| 5 | Melee flank and rear casualty multipliers `flank_mult` 2.0, `rear_mult` 3.0 (X10-X11) | Multiplies losses wherever an envelopment happens | `melee_dynamics.md` s6 has no quantitative source. Need loss splits for enveloped bodies (Cannae, Polybius 3.116-117; Daly 2002). |
| 6 | Rally: `rally_base` 0.03/min, Broken x0.08-0.3, `rally_min_s` 300 s, rally duration 120-300 s (M40-M45) | VALIDATION: "routed horse rallies within minutes" | Napoleonic memoirs and Muir on rally times; Jena fugitives; Pharsalus horse fleeing to the hills (Caesar BC 3.93-95). The docs disagree with the code (see Contradictions). |
| 7 | Pursuit kill rate: `pursuit` field x engaged pursuers x 10 (R02, D04) | Most of the losers' casualties | Kill rates per pursuit hour: Sabin *Lost Battles*, Goldsworthy *Cannae*, Chandler *Jena 1806* (`rout_pursuit.md` open list). Rate should depend on the speed difference, the fugitives' head start, terrain and light. |
| 8 | Army break `army_break` per scenario 0.4-0.97 (default 0.45), 180-s persistence, value weight q^1.5, resolve 0.85+0.3 courage (M48-M53) | Ends the battle; VALIDATION calls it an outcome knob | Army-level collapse cases (`collapse_triggers.md`: 21 battles, break mechanisms). Derive from composition, cohesion and command, not per scenario. |
| 9 | Charge contest: `p_break` = (r-0.45)x2, `p_falter` = (0.55-r)x2, era_k 0.35, steadiness formula, cavalry refusal and break-before formulas (C02-C09) | Decides every charge | Charge outcome statistics (`charge_nerve.md` s7 is empty). Read Muir, Nosworthy and Griffith on bayonet charges reaching contact; du Picq (Gutenberg retry); Waterloo square refusals (6-15 charges, none broke a square). |
| 10 | Contagion: shock 0.07, saturation x4, radius 200 m (fixed for all terrain), elite x2, continuing 0.02/min (M14-M19) | Cascading routs across a line | The doc's own 80 m close-terrain radius is not implemented. Need cases of panic spreading (Marathon, Bannockburn, Pharsalus, Leuctra in `collapse_triggers.md`) with distances and delays. Should depend on visibility (smoke, terrain) and culture. |
| 11 | Leader loss: death shock 0.3 (C-in-C) or 0.15, wounded 0.05, succession 40/25 min; leader hit probability exposures (X46-X47, K19-K20) | Hastings, Leuctra, Gaugamela | Narratives of command succession (Leuctra after Cleombrotus, Xenophon Hell. 6.4.13-14); Napoleonic brigade succession times. The doc proposes 0.05 morale, 0.10 cohesion and a 10-min replacement, which contradicts the code. |
| 12 | Surrender: quarter by era 0.5/0.45/0.85, trap weights 0.35/0.25/0.2/0.3, spared 0.35/0.45/0.95 (R06-R11) | Captured counts; VALIDATION says the killed:wounded:captured split is off 2-3x | Prisoner counts against the dead per battle: Cannae (Polybius 3.117), Pharsalus 24,000, Agincourt, Bailén, Erfurt. Rate should depend on culture, ransom value and the victor's orders. |
| 13 | Melee bouts `bout_end_k` 1.0, `bout_lull_s` 90 s (P); exhaustion lull at fatigue 0.75 (X31-X34) | Sets the tempo of every infantry melee | Sabin 2000 p.14 (OCR); Zhmodikov 2000; Goldsworthy 1996; Appian BC 3.68. Tie the lull to the physio work:rest budget (`combat_exertion.md`: 2:1). |
| 14 | `morale_factor` table 1/0.8/0.55/0.4/0.15 and `sens` 1.3-0.6q-0.25exp (X03, M27) | Multiplies all fire, melee and morale drains | Degradation of performance by morale state (Rowland 1986, the primary RUSI text); combat-psychology data in `combat_psychology.md`. |
| 15 | `EFFORT_CHARGE` 0.90 VO2max (P21, P) | Decides whether men arrive blown (Agincourt) | Measured assault or sprint-with-load intensity (military obstacle-course and assault-simulation studies). |

Also high-priority and unsourced, just outside the top 15: the depth push factor (contradicts the
doc), fire quality and condition stacking, first-volley values, `m_unanswered`, `m_recover` and
`m_leader`, overhang wrap rates, impact 0.04/file, unit `shock` and `terror`, courier speed and
order loss, staff delays, pursuit temptation and stop rules.

### Constants that contradict the research docs

| Constant | Code | Doc | Doc says |
|---|---|---|---|
| Depth push factor (combat.rs:1212) | 1+0.5 ln(1+ranks/4): x1.55 at 8 ranks, x2.3 at 50; no cap below 50 | `melee_dynamics.md` s9 | 0.05 of front pressure per extra rank, capped at 4 extra ranks (max ~x1.2) |
| `first_volley` musket 2.0, rifle_musket 1.8 (data) | 2.0 | `musket_fire.md` s9 | "modest, 1.1-1.3x (1.0-1.5x)" |
| Broken-state rally (morale.rs:267) | Broken rallies at x0.08-0.3 of the Routing rate | `morale_cohesion.md` s7, s9.1 | Broken base 0.04 is higher than Routing 0.02 |
| Rally duration (morale.rs:277) and `rally_min_s` 300 | 2-5 min to Shaken; 5-min minimum rout | `morale_cohesion.md` s7; `rout_pursuit.md` table | 10-30 min to Wavering; 60 min (30 min-3 h) for a broken unit |
| Suppression decay (morale.rs:218) | tau 30 s (~86% gone per min) | `morale_cohesion.md` s6 | decays 0.1-0.2 per min |
| Army break delay (morale.rs:380) | 3 min | `morale_cohesion.md` s8 | 5-10 min for information to propagate |
| Leader death (combat.rs:484; command.rs:718-729) | morale -0.3x(1.3-0.6q), cohesion -0.12; successor after 25-40 min | `morale_cohesion.md` s9.1 | morale -0.05, cohesion -0.10; replacement within 10 min restores 50% |
| Contagion radius (tuning `m_contagion_r`) | 200 m everywhere | `morale_cohesion.md` s5 | 150-300 m open, 50-100 m woods and built-up |
| Loss-rate morale (M01-M04) | a1 0.03, 5-min window, linear amplifier without bound | `morale_cohesion.md` s9.1 | a1 0.10, 10-min window, x1.5 above 3%/min (all doc values are proposals) |
| Morale coefficients | m_flank 0.10, m_rear 0.18, m_unanswered 0.03, th_shaken 0.5, th_waver 0.38, th_rout 0.20-0.30 | `morale_cohesion.md` s9.1 | 0.15, 0.30, 0.05, 0.70, 0.50, 0.25-0.40 (proposals only) |
| Cohesion regeneration (morale.rs:216) | 0.06/min x regen | `morale_cohesion.md` s9.1 | c3 = 0.005/min (12x lower) |
| Pursuit kill rate (combat.rs:1254) | 0.08 x 10 = 0.8 kills per engaged trooper per min (cuirassier) | `rout_pursuit.md` table; `melee_dynamics.md` s9; `data.rs` field doc | ~1%/min of fugitive strength (cavalry), 0.3% (infantry); 0.01 per engaged man per min in collapse; the field doc says "fraction of routers ... per minute" |
| Medieval `spared` 0.45 (morale.rs:504) | 55% of men who surrender are killed | `rout_pursuit.md` | quarter refused ~20% (0-50%) |
| Courier speed (command.rs:21-23) | 3.5-4.5 m/s (13-16 km/h), no terrain or mud effect | `command_control.md` (params) | 12 km/h road (8-15), 5 km/h mud |
| Order loss (command.rs:80-84) | 1-2.5% + 1%/km, 0 within 250 m | `command_control.md` (params) | 10% per dispatch (5-20%), 25% under contact (priors, Low) |
| Misinterpretation (`misread`, DEAD) | never happens | `command_control.md` (params) | 2-15% by route |
| Rain misfire (combat.rs:201) | additive: 0.15+0.55 = 70% at full rain; bows misfire (indian_longbow 0.5) | `data_audit.md` item 2-3; `missile_and_firearms.md` 2.3 | multiplicative 1.5-2.5x on base; bows do not misfire |
| Musket `lethality` 0.95 (data) | 0.95 | `missile_and_firearms.md` s6; `data_audit.md` item 5 | 0.3 per hit |
| `canister_12` pellets 100 (data) | 100 | `data_audit.md` item 1 | 27 balls (the only checked figure) |
| `army_break` per scenario | 0.4-0.97 tuned per battle | `VALIDATION.md` (scripting principle) | outcome knob; must be derived |

---

## Full table

Columns: **ID** | **Name (file:line)** | **Value** | **What it does** | **Cls** | **Source check / notes** |
**Should depend on** | **Pri**. "q" is quality, "exp" experience, "mot" motivation, "disc"
discipline, "coh" cohesion, "fat" fatigue. All rates are per minute unless stated.

### 1. Morale, cohesion state, contagion, rally, army collapse (morale.rs, tuning.rs)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| M01 | `m_loss_k` tuning.rs:161; morale.rs:141 | 0.03 | morale drain per unit of normalised loss rate | U | morale_cohesion.md s9.1 proposes a1=0.10 ("engine proposal"); code is 3x lower. No source. | culture or era staying power (civ_era_morale.md: Gauls), primary-group cohesion, cumulative time in action, winning or losing the exchange | H |
| M02 | `m_loss_ref` tuning.rs:162 | 0.01/min | normaliser: 1%/min loss rate = 1 unit | U | doc proposal L/0.01 | (scale only) | H |
| M03 | loss amplifier morale.rs:139 | 1+(lr-0.03)/0.03 above 0.03/min | extra drain for concentrated losses | U | doc: x1.5 above 3%/min, "inference, not a published law". Code is linear without bound (x3 at 9%/min). | cohesion, officers, reserves near | H |
| M04 | loss EMA window morale.rs:136 | 300 s | smoothing of loss rate | U | doc uses 10 min | leader and officer recovery speed | M |
| M05 | `m_supp_k` tuning.rs:163 | 0.015 | drain from suppression | U | doc a2 0.02 (proposal) | experience, cover, weapon noise (artillery vs bow) | M |
| M06 | suppression cap in drain morale.rs:141 | 1.5 | caps suppression term | U | none | - | L |
| M07 | suppression decay morale.rs:218 | tau 30 s | suppression fades | U | contradicts doc s6 (0.1-0.2/min) | experience, cover, whether fire continues | M |
| M08 | `m_fatigue` tuning.rs:170 | 0.02 | drain at full fatigue | U | = doc a7 proposal | heat and thirst (physio), sleep deficit, culture | M |
| M09 | elephant horse fear morale.rs:108-112 | 0.15/min within 200 m | cavalry morale drain near enemy elephants | U | qualitative only (Zama, Hydaspes narratives); no doc number | horse training or acclimatisation, number of elephants, distance | M |
| M10 | `m_flank` tuning.rs:164; morale.rs:152-156 | 0.10 x threat weight | drain while threatened in flank | P | flank_attack_break.md: "remain PROVISIONAL: no timed source". Doc proposal a3 0.15. Weight by threat men (D). | drill (ability to refuse a flank), formation flank_exposure, visibility, reserves | H |
| M11 | `m_rear` tuning.rs:165 | 0.18 x weight | drain while threatened in rear | P | as M10; doc proposal a4 0.30 | as M10 | H |
| M12 | fortified damping morale.rs:156,168 | x(1-0.7 fort) | walls reduce flank and contagion fear | U | none | wall height, garrison size, line of retreat | M |
| M13 | `m_unanswered` tuning.rs:169 | 0.03 | drain when fired on and unable to reply | U | doc a6 0.05 (proposal); Rowland qualitative | cover, experience, weapon type (artillery vs musketry), duration | H |
| M14 | `m_contagion` tuning.rs:166; morale.rs:168 | 0.02 x min(contagion,1) x steady x (1-0.7 fort) | continuing drain while friends in view run | U | = morale_cohesion.md s5 value, which that doc proposes without a source. Leader halving (x0.5 aura) also from doc. | visibility (smoke, woods, night), culture, distance band | H |
| M15 | contagion saturation morale.rs:104 | 4.0 x fleeing/seen | saturates at 1/4 of seen men running | U | none | - | M |
| M16 | `m_contagion_r` tuning.rs:168 | 200 m | radius of what a man "sees" | U | doc s5: 150-300 m open, 50-100 m close terrain. Terrain dependence not implemented. | terrain, smoke, fog, light | M |
| M17 | `m_contagion_shock` tuning.rs:167; morale.rs:317-325 | 0.07 x scale (4 x share, cap 2) x (1.3-0.6q) | one-time shock when a visible friend breaks | U | = doc s9.1 proposal 0.07 | visibility, culture, the breaking unit's reputation | H |
| M18 | elite rout shock morale.rs:317 | x2.0 | guard or elite tag doubles contagion shock | U | Waterloo "La Garde recule" mechanism (doc: legend, mechanism supported) | the army's reliance on the elite (share of value) | M |
| M19 | elite rout demoralisation morale.rs:331 | +min(frac x 8, 0.3) | side-wide demoralisation | U | none | as M18 | M |
| M20 | `m_army_drain` tuning.rs:174 | 0.06 x demoralization | per-minute drain from army-level gloom | U | none | how the news reaches the unit (distance, sight of the event), leader present | H |
| M21 | `m_recover` tuning.rs:171; morale.rs:180 | 0.04 x deficit x (1 quiet / 0.25 not) x (0.4+0.6 officers) | morale recovery toward baseline | U | doc b1 0.02 x C x (1-M) (proposal); 0.25, 0.4/0.6 unsourced | experience, cohesion, time out of contact, food and rest | H |
| M22 | `m_leader` tuning.rs:172; morale.rs:182 | 0.03 x aura | recovery from a leader in reach | U | doc b2 0.02 (proposal) | leader charisma (used), visibility, culture | H |
| M23 | `m_support` tuning.rs:173; support geometry morale.rs:117-121 | 0.012; friend >30 m behind, <350 m, query 300 m | recovery from a supporting body behind | U | doc b3 0.01 within 300 m (proposal) | size and freshness of the support | M |
| M24 | formation and motivation recovery morale.rs:186 | 0.01 x morale_bonus + 0.004 x mot | constant recovery from close order and motivation | U | none | - | M |
| M25 | `m_push` tuning.rs:183; morale.rs:189 | 0.12 x push_tick | drain from being driven back | U | none; VALIDATION lists the push chain as unsourced | room behind, depth, drill, whether retreat is controlled | H |
| M26 | `m_shock` tuning.rs:182; morale.rs:190 | 0.35 x fear-weighted casualty fraction x sens | instant shock from frightening losses | U | none | experience (familiarity with artillery), cover | H |
| M27 | sensitivity morale.rs:140 | max(1.3-0.6q-0.25exp, 0.3) | multiplies every drain | U | none; doc lists class multipliers 0.7-0.85 (proposal) | culture or era, motivation, fatigue, rest | H |
| M28 | morale cap above baseline morale.rs:208 | morale0+0.08 aura+0.05 | how far leaders lift morale | U | none | - | L |
| M29 | cohesion loss per casualty morale.rs:213 | 1.2 x cas/men | order lost with casualties | U | doc c1 0.05 x L_norm (proposal) | drill, depth (files close up), officers | M |
| M30 | cohesion regen morale.rs:216 | 0.06 x regen x (0.5+0.5 drill) when halted | dressing ranks | U | doc c3 0.005/min (12x lower) | officers, drill, ground | M |
| M31 | blown recovery modifiers morale.rs:222-223 | x2 when <0.5 m/s; only when <4 m/s | horses recover wind | U | none (base rate is C22) | horse physiology model (physio.rs already has one) | L |
| M32 | `th_shaken` tuning.rs:175 | 0.5 | Steady/Shaken threshold | U | doc proposal 0.70 | culture, quality | M |
| M33 | `th_waver` tuning.rs:176 | 0.38 | Shaken/Wavering threshold (Wavering will not close) | U | doc proposal 0.50 | as M34 | H |
| M34 | `th_rout` tuning.rs:177; morale.rs:226 | 0.25+0.1(0.5-q)-0.03 mot | rout threshold | U | doc proposals 0.25/0.30/0.40 by class; Clark: no fixed threshold. Code spread 0.20-0.30 is narrower. | culture or era, cohesion, leader present, line of retreat | H |
| M35 | cohesion rout path morale.rs:231 | coh<0.1 and morale<th_waver | disorder triggers rout | U | "both thresholds must be crossed" (morale.md s5, design) | - | H |
| M36 | hysteresis morale.rs:238 | 0.03 | state hysteresis | U | = doc proposal | - | L |
| M37 | `broken_after_min` tuning.rs:179 | 15 min | Routing becomes Broken | U | = doc s9.1 proposal | rally point reached, officers alive | M |
| M38 | `broken_strength` tuning.rs:180 | 0.25 of men0 | Routing becomes Broken | U | = doc proposal | - | M |
| M39 | `rally_clear_m` tuning.rs:184 | 400 m | enemy-free radius to rally | U | none | terrain, cavalry presence, light | M |
| M40 | `rally_min_s` tuning.rs:181 | 300 s | minimum rout before rally | U | contradicts rout_pursuit.md (60 min, 30 min-3 h, L) | culture, officers, how the rout began | H |
| M41 | `rally_base` tuning.rs:178 | 0.03/min | base rally chance | U | doc 0.02 Routing, 0.04 Broken (proposals) | officers, standards, culture, camp or rally point | H |
| M42 | rally multipliers morale.rs:254-264 | aura 1+1.5a; under fire 0.3 else 2.0; support 1.3 | rally modifiers | U | = doc s7 proposals (x2, x0.3, x2, x1.3) | - | M |
| M43 | Broken rally factor morale.rs:267 | x0.3 if aura>0.3 else x0.08 | broken men rally slowly | U | contradicts doc (Broken base higher than Routing) | officers, rally point, pursuit | H |
| M44 | rally quality, demor, officers, cap morale.rs:269-273 | (0.5+q); x0.2 if demor>1; (0.3+0.7 off); cap 0.5 | rally modifiers | U | cap 0.5 = doc proposal | - | M |
| M45 | rally duration and reset morale.rs:277-279 | 120-300 s; morale=th_waver+0.05; coh>=0.3 | Rallying lasts, then Shaken | U | contradicts doc s7 (10-30 min to Wavering) | officers, drill | M |
| M46 | leader aura morale.rs:18-24 | radius 300 m (anc/med) / 450 m; front x1.5; -0.15/hop | leader morale reach | U | doc: "leader within 100 m and visible" | visibility, noise, terrain | M |
| M47 | `leadership()` morale.rs:47-56 | 0.85+0.3 x skill; radius 400 x (0.7+0.6 skill); -0.2/hop | multiplies fire and melee effectiveness | U | comment cites Dupuy; no doc gives 0.85-1.15 | leader alive, in sight, command chain | H |
| M48 | army value weight morale.rs:353 | q^1.5 (clamped 0.05-1) | weights bodies in army break | U | idea supported (Cowpens militia plan); exponent unsourced | role (core vs screen) rather than quality | H |
| M49 | routing share counted morale.rs:359 | 0.5 x men | routing men count half | U | none | - | M |
| M50 | army resolve morale.rs:371 | 0.85+0.3 x courage; 0.6 if C-in-C gone | scales army threshold | U | none | - | H |
| M51 | demoralisation on threshold morale.rs:372 | x(1-0.3 x demor) | lowers army threshold | U | none | - | M |
| M52 | break persistence morale.rs:338,376-380 | 180 s (30-s cadence) | break must persist | U | doc s8: 5-10 min delay | size of army, signalling era | M |
| M53 | `army_break` scenario.rs:170 (per side) | default 0.45; scenarios 0.4-0.97 | army break fraction | U | morale.md: "30% VERY LOW, no citation". VALIDATION: outcome knob, must be derived. | composition, cohesion, command, line of retreat | H |
| M54 | army broken consequences morale.rs:384-396 | demor +0.8; morale -0.15(1.3-0.6q); withdraw 3000 m | general retreat | U | none | - | M |

### 2. Melee, charges, impact, push, bouts, envelopment, elephants (combat.rs, movement.rs, tactics.rs)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| X01 | `melee_mult` tuning.rs:137 | 0.1 | global melee lethality scale | S(weak) | calibrated to melee_dynamics.md s9 band 0.0003-0.0006/engaged man/min. The band rests on Sabin JRS 2000 (victors <=5% over hours) [S]; the per-minute conversion is [J]. | (global; per-type `melee` carries variation) | H |
| X02 | `morale_factor` combat.rs:84-91 | Steady 1, Shaken 0.8, Wavering 0.55, Rallying 0.4, else 0.15 | multiplies fire rof, melee power and wrap | U | none | - | H |
| X03 | melee fatigue factor combat.rs:1136,1177 | 1-0.6 x fat | tired men fight worse | U | combat_exertion.md gives exertion, not effect on striking | (could be derived from physio W' and capacity) | H |
| X04 | melee q combat.rs:1179 | (0.5+0.7q+0.2exp) x leadership | quality effect on melee | U | none | weapon training, culture | H |
| X05 | `fighting_order` combat.rs:1318-1320 | coh^0.7, floor 0.05 | order to fighting power | U | none | - | H |
| X06 | `files_intact` combat.rs:1312-1314 | smoothstep(0.3, 0.8, coh) | hedge holds, depth reaches front | S(weak) | Polybius 18.31 (broken phalanx "useless", qualitative); thresholds [J] | - | M |
| X07 | crowding combat.rs:1182 | 1/(1+0.6(sides-1)) | pressed on several sides, men cannot use weapons | U | Cannae qualitative | depth, room | M |
| X08 | surrounded casualty mult combat.rs:1239 | 1+0.5(sides-1) | surrounded men cannot defend | U | Cannae qualitative | - | M |
| X09 | `flank_mult` tuning.rs:138; combat.rs:1137,1229 | 2.0 x flank_exposure | casualties taken in flank | U | melee_dynamics.md s6: no quantitative source. The x2/x3 in morale_cohesion s3 is a morale weight proposal. | formation, drill, depth of the struck body | H |
| X10 | `rear_mult` tuning.rs:139 | 3.0 x rear_exposure | casualties taken in rear | U | as X09 | as X09 | H |
| X11 | naked shield side combat.rs:1234 | x1.15 | right flank of left-shield formation | U | qualitative (hoplite drift) | - | L |
| X12 | forming penalty combat.rs:1241 | x1.4 casualties | caught changing formation | U | none | drill | M |
| X13 | `reach_gap_m` tuning.rs:140 | 2.0 m | reach gap that counts | U | Polybius 18.29-30 qualitative | - | M |
| X14 | `reach_penalty` tuning.rs:141 | 0.4 | shorter weapon's effect against intact hedge | U | Polybius 18.29-30 (five points per man), qualitative | cohesion (used), ground | H |
| X15 | long-weapon liability combat.rs:1192 | 0.45+0.55 x intact (x0.6 if breached) | pike useless once broken into | U | Polybius 18.31 qualitative | - | M |
| X16 | slope combat.rs:1197 | 1+2 dz/dist, clamp 0.7-1.3 | uphill or downhill fighting | U | none | footing, formation | M |
| X17 | push mass by kind combat.rs:1204-1206 | cav 1.6, elephant 6, chariot 2.5 | mass in push pressure | U | none (horses.md has masses that could derive it) | animal and rider mass (D possible) | M |
| X18 | depth push factor combat.rs:1212 | 1+0.5 ln(1+ranks/4) x intact, ranks capped at 50 | rear ranks add push | U | CONTRADICTS melee_dynamics.md s9 (0.05/rank, cap 4 extra ranks) | cohesion (used), formation push_depth | H |
| X19 | armour in pressure combat.rs:1216 | 0.6+melee prot+0.5 x shield | armour lets front rank lean in | U | Hanson, Krentz qualitative | - | M |
| X20 | formation melee_mult in pressure combat.rs:1217 | sqrt(melee_mult) | formation effect on push | U | none | - | L |
| X21 | protection aspect combat.rs:54-63 | flank shield 0.35, rear 0; melee uses shield x0.5; cap 0.97 | protection by aspect | U | none | shield size and side | M |
| X22 | `defeat_prob` slope combat.rs:47 | sigmoid(6(pen-prot)) | penetration vs protection | U | none | - | M |
| X23 | `push_speed` tuning.rs:149; combat.rs:956 | 0.35 m/s x magnitude | how fast the loser is driven back | U | none; ground_given.md qualitative | depth, room, drill | H |
| X24 | deform and step shares combat.rs:958,982 | 0.6 and 0.5 x push | split of push into dent and retreat | U | none | - | M |
| X25 | push to cohesion combat.rs:997 | 0.3/min x mag x share x (1-0.8 held) x cramped | disorder from being pressed | U | VALIDATION: "this unsourced constant decides Thermopylae and Cannae" | room behind (used), drill, depth | H |
| X26 | fortified push resistance combat.rs:963 | x(1-0.85 fort) | walls stop push | U | none | - | M |
| X27 | `breach_m` tuning.rs:153; combat.rs:752,777 | 6 m (or 0.8 depth), coh<0.35 | breach condition | U | none | - | M |
| X28 | breach effects combat.rs:783-786 | 60 s flank exposure; coh -0.2; morale -0.12(1.3-0.6q) | line broken through | U | none | - | M |
| X29 | segment relax movement.rs:449 | tau 45 s | dents straighten | U | none | drill, officers | L |
| X30 | `bout_end_k` tuning.rs:146; combat.rs:1021 | 1.0/min x mag | a bout ends | P | marked PROVISIONAL (tuning.rs:45; melee_bouts_lulls.md); Sabin p.14 "brief", qualitative | fatigue (W' budget), weapons | H |
| X31 | `bout_step_m` tuning.rs:147 | 8 m | step back after a lost bout | S(weak) | Sabin p.14 "a few yards" [V via melee_bouts_lulls.md] | - | L |
| X32 | `bout_lull_s` tuning.rs:148 | 90 s | pause after a bout | P | marked PROVISIONAL; melee_bouts_lulls: "lull length not found" | fatigue recovery (physio W' tau) | H |
| X33 | exhaustion lull combat.rs:1039-1046 | both fatigue > `lull_fatigue` 0.75 and mag<0.3; 90 s; 12 m apart | Sabin pulse | U | qualitative Sabin; work:rest 2:1 in combat_exertion.md could derive it | physio fast fatigue | M |
| X34 | `melee_fatigue` tuning.rs:144 | 0.035 | (none) | U | DEAD: unused, replaced by physio energy budget | - | L |
| X35 | cavalry recoil from infantry combat.rs:1057-1070 | 0.25 per 10 s if not winning (mag>0.35); mill 40 s; coh -0.1; 10 m | cavalry does not stay in static melee | U | qualitative (Waterloo squares) | horse fatigue, infantry steadiness | M |
| X36 | recoil re-form time movement.rs:183-186 | 300 s | cavalry re-forms before next charge | D | from Waterloo 6-15 charges in ~2 h (melee_dynamics.md s7 [S], "nobody counted") | officers, horse wind | M |
| X37 | overhang wrap combat.rs:1123-1165 | min overhang 8 m; develops over 180 s; men = len/file_w x ranks x 0.6, cap 0.4 men; q 0.5+0.7q; terror x1.3 | envelopment by overlapping wings | U | none; Cannae, Marathon qualitative | drill (used), command (ordered wheel), ground | H |
| X38 | killed share, Melee combat.rs:418 | 0.11 | killed fraction of melee casualties | S | Caesar BC 1.46 Ilerda 70 killed / 600 wounded (classical_melee_passages.md [V]); VALIDATION notes Vegetius thrust vs cut | weapon (thrust vs cut), armour | M |
| X39 | killed share, Fire combat.rs:413 | 0.25 | killed fraction of fire casualties | U | musket_fire.md 3:1 wounded:killed marked "memory; verify" | range, weapon | M |
| X40 | killed share, Artillery 0.35, Impact 0.3, Trample 0.5 combat.rs:414-425 | as listed | killed fractions | U | none | shot type, armour | M |
| X41 | officer exposure combat.rs:397,437-441 | fire 1.6, melee/impact 2.0, rifles x4 | officers fall disproportionately | U | qualitative ("aim for the epaulettes") | era, officer dress, leading from front | H |
| X42 | discipline from officers combat.rs:453 | disc0 x (0.5+0.5 officers) | officer loss lowers discipline | U | none | NCO depth, experience | M |
| X43 | wounded escort combat.rs:446 | k=0.6(1-disc)(1.15-0.5 officers), cap 0.8 | men leave helping wounded | U | qualitative (militia) | culture, regulations | M |
| X44 | absentee return morale.rs:174 | 25 min time constant | escorts drift back | U | none | distance to rear, officers | L |
| X45 | leader hit risk combat.rs:457-476 | radius +25 m; melee 1.5, art 1.5, fire 0.5 (anc/med) or 1.0; behind-line x0.4; p cap 0.5; killed 0.55; `leader_exposure` 1.0 | leaders wounded or killed | U | none | armour, bodyguard, leads_from_front (used) | H |
| X46 | leader loss shock combat.rs:484,489 | killed 0.3 (C-in-C) / 0.15; wounded 0.05 | shock to command | U | doc s9.1: morale 0.05, cohesion 0.10 (contradiction); morale.md: -0.15 cohesion (Low) | visibility of the death, succession, culture | H |
| C01 | charge decision distance combat.rs:568 | 25 m | moment of truth | U | none | speed, visibility | M |
| C02 | `steadiness` combat.rs:509-521 | state 1/0.75/0.45/0.3; forming 0.45; (0.4+0.6coh); (1-0.3fat); (0.6+0.4q); +0.1 fb; +0.1 exp | steadiness facing a charge | U | none | culture, support, prior volleys | H |
| C03 | `refuse_k` tuning.rs:152; combat.rs:598 | 1.0 x resist x smoothstep(0.3,0.85,s) x aspect (1/0.3/0.1) x (1-0.35 aq) | horses refuse | U | charge_nerve.md R-rules [J]; Keegan qualitative | horse training, speed, ground, prior refusals | H |
| C04 | refusal modifiers combat.rs:599-609 | elephants x0.5; horses vs elephants >=0.75; volley +0.05; cap 0.97 | refusal modifiers | U | none | - | M |
| C05 | refusal consequences combat.rs:614-617 | mill 30-90 s; coh -0.12; morale -0.04; withdraw 300 m | after a refusal | U | none | - | M |
| C06 | cavalry break-before combat.rs:633-643 | `break_before_k` 1.0 x shock x terror x aspect (0.5/1.3/1.8) x (1.15-s)^2 x (1-0.9 resist)^1.5 x coh; elephant vs cavalry +0.3; cap 0.95 | target breaks before horses arrive | U | charge_nerve.md R1 (militia 0.6-0.8, veteran 0.2-0.4) is [J] | culture, prior volleys, support | H |
| C07 | infantry charge contest combat.rs:648-661 | a=sa(0.5+0.5 shock) terror x aspect (1/1.6/2.2) x coh; d=s(0.8+0.4 fired) sqrt(def) x hedge; hedge 1+min(gap/3,1.5) x coh | contest of nerve | U | du Picq idea (not read); numbers unsourced | size and depth ratio (charge_nerve R5) | H |
| C08 | p_break and p_falter combat.rs:672-673 | (r-0.45) x 2 x era_k, cap 0.9; (0.55-r) x 2, cap 0.9 | outcome probabilities | U | charge_nerve R1-R4 [J] | - | H |
| C09 | era_k combat.rs:667-671 | 0.35 for pre-gunpowder heavy (melee prot>=0.4 or shield>=0.15) | ancient close order usually collides | U | Hanson, Sabin qualitative; the number is unsourced | - | H |
| C10 | falter morale loss combat.rs:687 | -0.05 | attacker falters | U | none | - | L |
| C11 | impact casualties combat.rs:707 | `impact_k` 1.0 x files x 0.04 x shock x speed_f (0.2-1.2) x (1-0.5 blown) x (1-held) x pen x coh | casualties at impact | U | none | horse mass and speed (could derive), ground | H |
| C12 | recoil casualties combat.rs:708 | mounted 0.03 x held x (1+resist)/file; foot 0.005/file | attacker losses at impact | U | none | - | M |
| C13 | impact fear combat.rs:712 | terror x 1.5 | morale shock from impact | U | none | - | M |
| C14 | impact deform combat.rs:715 | shock x 3 x speed_f x (1-held) m | dent at impact | U | none | - | M |
| C15 | `charge_bonus` combat.rs:718; tactics.rs:304 | shock x speed_f x blown_f x 0.6, decays 1/min | first-minute melee bonus | U | none | - | H |
| C16 | break-before morale combat.rs:730 | th_rout-0.05 | sets broken morale | D | follows M34 | - | L |
| C17 | `cav_charge_dist` tuning.rs:158 | 250 m | cavalry starts charge | S(weak) | cavalry_charges.md: "Most charges were started at 150-300 m" [K] | doctrine, ground, horse wind | M |
| C18 | `inf_charge_dist` tuning.rs:159 | 70 m | infantry starts charge | U | close_order_infantry.md ~50 m Roman [estimate]; drill_paces Napoleonic 100-200 m (U) | era, doctrine, fire received | M |
| C19 | cavalry gallop trigger movement.rs:103 | gap<150 m and blown<0.9 | gallop phase | S(weak) | cavalry_charges.md: gallop last ~100-200 m [K] | - | L |
| C20 | `gallop_cohesion_per_100m` tuning.rs:155; movement.rs:365 | 0.04 x (1.3-0.5 drill) | order lost at gallop | S(weak) | cavalry_charges.md 4-8% per 100 m [E] | ground (rough_sens), horse quality | M |
| C21 | `gallop_blow_s` tuning.rs:156 | 150 s | gallop until blown | S(weak) | cavalry_charges.md 100-200 s [K]; horses.md 1-2 km [A] | horse physiology (physio has a horse VO2 model), load, heat | M |
| C22 | `blown_recover_s` tuning.rs:157 | 2400 s | wind recovery | S(weak) | cavalry_charges.md 30-60 min [K]; horses.md: "No source found for recovery time" | heat, water, rest | M |
| C23 | blown speed cap movement.rs:145-146 | walk x1.6 if blown>0.8 | blown horses can't gallop | U | none | - | L |
| C24 | foot run cohesion movement.rs:368 | 0.02 per 100 m | order lost running | U | none | drill, ground | L |
| E01 | elephant madness tactics.rs:323-324 | hazard ((morale<0.35) x 0.08 + 2 loss_rate + 0.002 fear) x 6 per min | elephants run amok | U | Zama, Hydaspes qualitative | wounds, mahout skill, noise (Zama trumpets) | M |
| E02 | trampling combat.rs:1279-1284 | 1.5 cas/beast/min; coh -0.03/s (1.8/min); fear 3.0 | rampage damage | U | none | density of victims | M |
| E03 | mahout kill combat.rs:1289 | 0.12/min | maddened beast killed | U | Livy (chisel) qualitative | - | L |

### 3. Fire (combat.rs compute_fire, env.rs, tactics.rs)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| F01 | `fire_mult`, `art_mult` tuning.rs:122-123 | 1.0 | global fire scales | D | identity; p_hit tables carry the values | - | L |
| F02 | fire quality combat.rs:123 | (`fire_q_lo` 0.6 + `fire_q_span` 0.8 x (0.7q+0.3exp)) x leadership | shooter quality | U | data_audit.md: the factor stacks on "battle" p_hit tables | training system, era | H |
| F03 | fire condition combat.rs:124 | (1-0.6 supp)(1-0.3 fat) x morale_factor x (0.5+0.5 coh) x (0.3 if changing) | condition of shooters | U | none | - | H |
| F04 | `fire_cone` tuning.rs:126 | 0.58 (tan 30) | lateral fire spread | U | none | - | L |
| F05 | `fire_arc_deg` tuning.rs:127; tactics.rs:132 | 60 (artillery x1.4) | fire arc | U | none | formation, weapon | L |
| F06 | `smoke_k` tuning.rs:128 | 0.6 | smoke to visibility | U | missile_and_firearms.md: "No quantitative smoke-to-hit data" | - | M |
| F07 | `smoke_half_life_s` tuning.rs:129; sim.rs:27 | 150 s | smoke dissipation | U | none | wind (advection used), humidity | M |
| F08 | smoke deposit and rain decay env.rs:101,61 | 0.0025 per shot; x(1-0.01 rain) | smoke units | U | none | - | L |
| F09 | visibility env.rs:55,58,121; combat.rs:122 | fog floor 30 m; twilight 2400 s; light vis 50+4000 light^2; fog falloff (vis/r)^2 | fog and light | U | none | moon, terrain | L |
| F10 | `ricochet_wet_k` tuning.rs:130; combat.rs:254-255 | 0.6 x wet x mud_sens, floor 0.3 | wet ground kills ricochet | S(weak) | artillery.md grazes 7 dry [S2] vs 3 wet [S6,S7, Low]: ratio ~0.43, consistent with the floor | soil type | M |
| F11 | roundshot geometry combat.rs:250-258 | lane 0.7 m; files^0.85; `roundshot_max_files` 20; mounted x1.4 | men struck per ball | U | artillery.md: kills per shot line 1.5, column 3 (Low); not checked against | depth (used) | M |
| F12 | roundshot suppression combat.rs:259 | x2 | fear of roundshot | U | none | - | L |
| F13 | shell density cap and wet dud combat.rs:263-265 | density cap 3; dud 0.3 x wet x mud | shell effect | U | none | fuze type | L |
| F14 | canister switch and target size combat.rs:162,241 | at 0.9 x range; sqrt(target_mult) | canister rules | U | none | - | L |
| F15 | controlled volleys combat.rs:206-216 | n_ctl Napoleonic 2, ACW 1, else 0; rof x0.6, acc x1.3; at will acc 0.75+0.25 disc; needs officers>0.4 | volley then fire at will | U | Muir, Nosworthy, Hughes named but not read; numbers unsourced | drill system, nation (British vs French platoon fire) | H |
| F16 | drill on rof combat.rs:221 | drill clamped 0.5-1.6 | drill speeds loading | U | none | - | M |
| F17 | misfire formula combat.rs:201,221 | w.misfire + rain_misfire x wet; rate floor 0.05 | misfires | U | data_audit.md item 2: WRONG as implemented (additive) | lock type, cover | M |
| F18 | first-volley window combat.rs:343-371 | idle>90 s gives 30 s of first-volley bonus | loaded first volley | U | none | time since last fire (used) | M |
| F19 | fire discipline combat.rs:146-153 | doctrine range x (1+max(0.5-disc,0)); reply if loss_rate>0.003; threatened <150 m | when to open fire | U | doctrine ranges are S (D21); modifiers U | officers, experience | M |
| F20 | `effective_range` tactics.rs:755-761 | direct 0.5 x range, other 0.8; x(1+max(0.6-disc,0)) | preferred open-fire range | U | none | weapon (S ranges exist in musket_fire.md) | M |
| F21 | square fire share combat.rs:193 | 0.3 of fire ranks | one face fires | U | none | - | M |
| F22 | elevation bonus combat.rs:167-170 | 1+dz/r, clamp 0.85-1.15 | firing downhill | U | none | - | L |
| F23 | suppression per shot combat.rs:230 | shots x w.suppression/men x (0.25+0.75 defeat) | suppression input | U | none | experience, cover | M |
| F24 | `f_fire` tuning.rs:190; combat.rs:366 | 0.002/min | fatigue from firing | U | DEAD in effect: physio.rs:258 recomputes fatigue each tick | (physio: firing cost) | L |

### 4. Movement and physiology (movement.rs, physio.rs, terrain.rs, env.rs, world.rs)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| P01 | `f_walk`, `f_quick`, `f_run` tuning.rs:187-189 | 0.0007, 0.0017, 0.04 | old per-pace fatigue | U | DEAD (movement.rs:347 discards); comment cites terrain_movement.md 7.2 | - | L |
| P02 | `f_recover` tuning.rs:191 | 0.02 | old fatigue recovery | U | DEAD | - | L |
| P03 | heat factor movement.rs:15 | 1+0.05/C above 26 C | old heat on fatigue | U | DEAD (physio heat balance replaces it) | - | L |
| P04 | quick step movement.rs:129 | walk x1.44 | quick pace | S | 108 vs 75 paces/min (Dundas via command_control.md, drill_paces.md) | nation, era | M |
| P05 | flight speed movement.rs:134-141 | run x0.85 foot / x0.6 mounted; walk x1.1; formation floor 0.8 | fugitive speed | U | rout_pursuit.md: 4 km/h (L, "no source"); morale_cohesion s4: 1.5-2x march | load (thrown shields), fatigue (physio), terrain | H |
| P06 | run decay with fatigue movement.rs:140 | (1-fat)^1.5 | spent men cannot run | U | none (physio W' is the physical basis) | - | M |
| P07 | non-run fatigue speed movement.rs:143 | x(1-0.5 fat) | tired men slower | U | partly double-counts physio effort_speed | - | M |
| P08 | shaken speed movement.rs:149 | x0.9 | shaken men hesitate | U | none | - | L |
| P09 | rout flight phases movement.rs:83-93 | turn from enemy within 300 m; run until enemy >450 m and >120 s, stop when >900 m and >180 s; 200-m goals | how far and long fugitives run | U | rout_pursuit.md: no flight distance found | cavalry pursuit, terrain, camp, culture | H |
| P10 | formation change time movement.rs:37 | change_s/drill x (1.4-0.8q) x (1+0.5 fat) x (2-coh), min 5 s | time to re-form | U | change_s partly vs command_control.md 3-5 min (Low) | officers, under fire | M |
| P11 | terrain disorder cap movement.rs:360-362 | 1-disorder x rough_sens x 20 x (1.3-0.5 drill), relax 0.5/min | broken ground disorders | D | calibrated: sarissa phalanx to ~0.3 on rough ground (Polybius 18.31), line ~0.7 | - | H |
| P12 | about-face movement.rs:286-287 | coh -0.01, speed x0.3 | turning about | U | none | drill | L |
| P13 | wheel rate movement.rs:442 | walk x1.3/(w/2) x turn x (0.6+0.4 drill) | pivot wheel | D | pivot geometry; drill factor U | - | L |
| P14 | dressing check movement.rs:265-266 | lead >3 m slows, /20, floor 0.15 | line keeps line | U | line_dressing.md PROVISIONAL (40 m bound) | drill | L |
| P15 | routers through friends movement.rs:477-480 | friends lose coh 0.3/min, morale 0.06/min | fugitives disorder supports | U | collapse_triggers.md qualitative (Leuctra, Crecy, Zama) | density, formation, size ratio | H |
| P16 | slope factor terrain.rs:303-310 | exp(-3.5 abs(s+0.05)) normalised; kind exponents art 1.6, horse 1.2, vehicle 0.7 | slope speed | S | Tobler hiking function (self_paced_effort.md 2b [V]); kind exponents U | load | M |
| P17 | mud by kind terrain.rs:291-298 | inf 0 (physio), mounted inf 0.6, cav 0.9, eleph 0.7, art 1.4, veh 0.5 | wet ground slows | U | none | soil, traffic | M |
| P18 | soft ground and snow movement.rs:499-506 | eta to 1.8 as wet; snow 1.3+0.08 cm | energy factors | S | Pandolf 1977 (bog 1.8; snow 2.5/3.3/4.1 at 15/25/35 cm) | - | M |
| P19 | ground wetting env.rs:54 | +0.5 x rain per h; dries 1/24 h | wetness | U | none | soil, sun, wind, traffic | M |
| P20 | `EFFORT_MARCH` 0.40, `EFFORT_QUICK` 0.55 physio.rs:47-48 | VO2max fractions | self-paced effort | S | Knapik 1989 via self_paced_effort.md (~45% VO2max for 1-3.5 h) | - | H |
| P21 | `EFFORT_CHARGE` physio.rs:49 | 0.90 | charge effort | P | marked PROVISIONAL: "no measured assault intensity found" | motivation, order | H |
| P22 | `SINK_SAND` physio.rs:53 | 1.30 J/kg/m | yielding-ground cost | S | Zamparo 1992 (soft_ground_energetics.md); mud analogy PROVISIONAL | soil | M |
| P23 | `man_p_max` physio.rs:57-60 | VO2 42+13q ml/kg/min | work capacity | P | 49-50 anchor sourced (endurance_recovery.md); quality slope PROVISIONAL | diet, era, age | M |
| P24 | `MAN_KG` physio.rs:41 | 65 kg | body mass | S | energy_cost_locomotion.md (stature by era) | era, culture | L |
| P25 | `capacity` physio.rs:64-66 | -0.08/K above 38.5 C; -0.03 per % above 2% water loss; floor 0.4 | heat and thirst cut capacity | P | thresholds Cheuvront & Kenefick 2014; slopes PROVISIONAL | acclimatisation | M |
| P26 | limb load factor physio.rs:102 | +1.7 x limb kg | limb-borne armour cost | S | Askew et al. 2011 fit | - | M |
| P27 | fighting cost physio.rs:114 | 10 W/kg x 2/3 of time (load at 0.5) | melee energy | S | Compendium 2024, HEMA 2:1 (combat_exertion.md) | weapon weight | H |
| P28 | critical power physio.rs:207 | 0.75 x VO2max power | CP | S | Poole et al. 2016 (70-80%) | training | H |
| P29 | W' physio.rs:215 | 80 kJ metabolic | short-term reserve | S | Black et al. 2016 ~18 kJ at ~23% efficiency (endurance_recovery.md) | training, mass | H |
| P30 | W' recovery tau physio.rs:220 | 546 e^(-0.01 D)+316 s | W' reconstitution | S | Skiba 2012 (endurance_recovery.md, equation [S]) | - | M |
| P31 | slow store draw physio.rs:227-228 | 0.015 x rr^2 per min above rr 0.2 | long-term endurance | D | calibrated so 8 h at 0.33 VO2max nearly exhausts it ("occupational physiology", not named) | food, sleep | M |
| P32 | slow store recovery physio.rs:231 | 0.05/h at rest | food and rest | P | marked PROVISIONAL | food, water, shelter | M |
| P33 | fatigue composition physio.rs:256-258 | 1-(1-0.85 fast)(1-slow) + 0.6 x smoothstep(1.5,3,core) | the single fatigue number | U | none | - | H |
| P34 | core cooling physio.rs:240 | 0.5 K/h | thermoregulation | U | none | - | L |
| P35 | cold storage physio.rs:148 | e_req x 0.15 | vasoconstriction | U | none | clothing, wind | L |
| P36 | drinking physio.rs:246 | 0.4 kg/h (x0.25 moving or in contact) | water intake | P | marked PROVISIONAL (water carriage by era) | era, supply, water sources on map | M |
| P37 | heat dropout physio.rs:249-254 | 0.01/min per K above 39 C | heat exhaustion losses | P | marked PROVISIONAL | acclimatisation, hydration | M |
| P38 | foot sweat ceiling physio.rs:199 | 0.8 L/h | evaporative limit | S(weak) | ISO 7933 0.65-1.0 midpoint (heat_strain.md marks [verify]) | acclimatisation | M |
| P39 | heat transfer constants physio.rs:122-143 | hc 8.3 v^0.6 (PROVISIONAL), hr 4.7, im 0.38, Lewis 16.5, ISO 7933 corrections | heat balance | S | ISO 7933, ISO 9920, ASHRAE (heat_strain.md); hc marked PROVISIONAL | - | L |
| P40 | clothing defaults physio.rs:184-200 | clo 0.5+0.03 load; wet clo x(1-0.4 soak); soak adds 2.5 kg | kit insulation | U | none | material (wool, linen) | M |
| P41 | solar load physio.rs:164-166,209 | 900 x elev x (1-0.75 cloud); absorbed 0.25 foot / 0.6 mounted x 0.7 x 1/(1+0.5 clo) | sun heat | U | none | armour colour or polish, latitude | M |
| P42 | horse model physio.rs:191-193 | 500 kg, VO2max 130, walk 20%, linear to 13 m/s; sweat 10 L/h; load (carried-100)/500 (PROVISIONAL); fight 0.5 | horse effort | S | horses.md (Thoroughbreds 131-153), Lindinger 2022; load and fight terms P/U | breed, condition | M |
| P43 | Pandolf terms physio.rs:103-109 | 1.5W, 2(W+L)(L/W)^2, eta(1.5v^2+0.35 v G); run 4 W/kg per m/s; climb efficiency 0.25 | locomotion cost | S | Pandolf 1977; ACSM | - | M |
| P44 | initial state world.rs:632-634,702,728 | experience 0.4, mot 0, rest 0.85, fatigue (1-rest) x 0.35 | defaults | U | none | march before battle, sleep (scenario inputs) | M |
| P45 | baseline morale world.rs:662 | 0.55+0.3q+0.12exp+0.12mot-0.12(1-rest), clamp 0.2-1 | morale0 | U | morale_cohesion s3 class table baselines (0.60-0.90) are proposals | culture, recent success, cause | H |

### 5. Command and control, tactical decisions (command.rs, tactics.rs)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| K01 | courier speed command.rs:20-24 | anc 3.5, med 4.0, later 4.5 m/s | messenger speed | U | command_control.md (params): 12 km/h road (8-15), 5 km/h mud, Medium/Low. 4.5 m/s exceeds the range; no terrain dependence. | terrain, mud, roads, relays, danger | H |
| K02 | `courier_mps`, `staff_min`, `order_loss`, `leader_exposure`, `succession_min` tuning.rs:193-198 | 0 / 1.0 | override or scale knobs | D | identity scales | - | L |
| K03 | voice range command.rs:77 | <250 m at 30 m/s | near-instant orders | U | command_control.md: voice within 100 m; drum or bugle 300 m (Low) | noise (firing), wind | M |
| K04 | staff processing command.rs:28-41 | (top, mid, low) min: anc 2/1.5/0.7, med 3/2/1, early modern 6/3.5/1.5, Nap 8/4/1.5, ACW 10/5/2 | order turnaround | U | command_control.md: commander to brigade 20 min incl. travel, +10 min per echelon (Low-Medium) | staff size, written vs verbal, leader | H |
| K05 | issuer drafting command.rs:73 | base x 0.5 x (1.5-skill) | time to issue | U | none | - | M |
| K06 | order loss command.rs:79-84 | 0.01 anc / 0.02 med / 0.025 later + 0.01/km; 0 within 250 m | courier lost | U | contradicts command_control.md 10% per dispatch (5-20%), 25% under contact (priors) | enemy cavalry, terrain, fire | M |
| K07 | resend delay command.rs:92 | (25-15 skill) min | general notices nothing happened | U | none | visibility of the front | M |
| K08 | discretionary acceptance command.rs:117 | 0.2+0.6 agg+0.3 ini-0.6 cau, clamp 0.05-0.95 | "if practicable" orders | U | Gettysburg Ewell (command_control.md qualitative) | situation (enemy strength seen) | M |
| K09 | receive delay command.rs:147-148 | base x (1.5-skill) x (0.7+0.6 caution); leaderless skill 0.3 | leader processing | U | none | as K04 | H |
| K10 | `misread` tuning.rs:196 | 1.0 | misinterpretation scale | U | DEAD: no misread mechanism (command_control.md gives 2-15%) | - | L |
| K11 | deployment gaps command.rs:304,311,323; world.rs:643,656 | line gap 60 m anc / 150 m; gap 10 m; world line gap 80 m, spacing 60 m | default spacing | U | formations_spacing.md not checked against | doctrine | L |
| K12 | retarget interval command.rs:242 | 90 s | order follows moving enemy | U | none | - | L |
| K13 | leader post and speed command.rs:607,617 | 400 m (C-in-C) / 120 m behind; trots 3 m/s | where leaders stand | U | none | personality, era | M |
| K14 | leader flight command.rs:652-657 | courage<0.45 and enemy <250 m; p=(0.45-courage) x 0.9 x (1+routing) per min; shock 0.25 | Darius flees | U | Gaugamela, Issus qualitative (collapse_triggers.md) | threat to his person, escort | H |
| K15 | initiative attacks command.rs:671-684 | p=0.1 x ai x (1-obed) x (2 if enemy vulnerable else 0.3); +0.08 cav; x0.3 beyond 1000 m; within 1500 m; 600 s cooldown | unordered attacks | U | command_control.md: cavalry deviation 40% (Low) | orders received, culture | H |
| K16 | caution halt command.rs:703-704 | loss > 0.25+0.4(1-caution); p 0.3 x caution | halts a costly attack | U | none | - | M |
| K17 | leader_lost_shock command.rs:714-723 | morale -shock x (1.3-0.6q); coh -0.4 shock; demor +1.5 shock | command shock | U | see X46 | - | H |
| K18 | succession command.rs:725-729 | 40 min anc/med, 25 min later | leaderless time | U | contradicts doc s9.1 (10 min) | succession practice, staff depth | H |
| K19 | line relief command.rs:734-766 | tired: fat>0.6, morale<0.75 m0, men<0.6 men0; fresh: fat<0.3, morale>0.85 m0; 30 s; engage 150 m | relief of front lines | U | Thermopylae, Roman line relief qualitative | drill (Roman system), contact | M |
| K20 | `perceive_every`, `cell_m` tuning.rs:200-201 | 3 ticks, 120 m | technical | D | performance knobs, not rates | - | L |
| T01 | auto-square tactics.rs:351-363 | form when cav <400 m; unform when >700 m for 90 s | squares vs cavalry | U | none | drill (time to form), officers | M |
| T02 | skirmisher evasion tactics.rs:373-379 | from cav at 200 m, inf 70 m; 60 s; 180 m back | skirmishers fall back | U | VALIDATION: mounted skirmishers cannot keep a stand-off | relative speed | M |
| T03 | pursuit temptation tactics.rs:395-413 | (1-disc)(0.35+0.65 aggr) x 1.8 cav x 1.6 feint; ordered 0.9; never: min(0.4 t, 0.6); exponent 4/min; within 120 m | breaking ranks to pursue | U | command_control.md: cavalry deviation 40% (20-60%), infantry 10%, both Low | culture (Spartan restraint), plunder (camp), leader present | H |
| T04 | pursuit stop tactics.rs:442-465 | 500 m ordered / 1800 m free; fresh enemy 60 m cav / 90 m inf, coh>0.55, morale>0.45; fat>0.85; blown>0.95; disobedient coh -0.15 | when pursuit ends | U | rout_pursuit.md duration 60 min (20-180, L); dusk (M+) not implemented | light, orders, leader, horse wind | H |
| T05 | stall under fire tactics.rs:573-579 | (1-disc) x 0.4 x 3 per min within 200 m when Shaken | attack halts into firefight | U | charge_nerve R3 0.3-0.5 for a line [J] | fire received, officers | M |
| T06 | un-stall tactics.rs:583 | 0.02 per second (1.2/min) when Steady | resume attack | U | none (note per-second rate) | officers, orders | M |
| T07 | engage radius tactics.rs:546-549; world.rs:744 | default 300 m; mounted >=600 m; pick within 80 m | target acquisition | U | none | orders, visibility | M |
| T08 | FireThenCharge defaults tactics.rs:645-662 | 2 volleys; charge from 1.5 x charge_d; fire within min(range,100) | fire then charge | U | doctrine presets override with sources (D21) | - | M |
| T09 | threat detection tactics.rs:144-191 | contact gap 2.5 m; nearest 60 m; flank score 2.5x; cav threat 600 m / 120 m | perception | U | none | visibility | L |
| T10 | Hold wheel tactics.rs:517-525 | enemy <250 m within 1.6 rad | face a threat | U | none | - | L |

### 6. Pursuit and surrender (combat.rs pursuit_hit, morale.rs surrender_phase)

| ID | Name (file:line) | Value | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| R01 | `pursuit_mult` tuning.rs:142 | 1.0 | global pursuit scale | D | identity | - | L |
| R02 | pursuit kill factor combat.rs:1254 | engaged x pursuit x 10 per min | casualties in pursuit | U | unit mismatch with the data.rs field doc; ~100x rout_pursuit.md 1%/min of fugitive strength (L) | speed difference (VALIDATION 2/5), head start, terrain, light | H |
| R03 | pursuit modifiers combat.rs:1252-1253 | surrounded 1+0.7(sides-1); blown 1-0.4b | pursuit modifiers | U | none | - | M |
| R04 | killed share, Pursuit combat.rs:420 | 0.45 | killed fraction | U | none | quarter custom (R06) | M |
| R05 | `capture_frac` tuning.rs:143; combat.rs:420-424 | 0.35 x era (anc 0.4, med 0.6, later 1.0) | captured in pursuit | S(weak) | rout_pursuit.md capture 20% (10-35%) [M]; 0.35 is the top of the range; era factors U | ransom value, victor's orders, culture | H |
| R06 | quarter by era morale.rs:412-416 | anc 0.5, med 0.45, later 0.85 | willingness to surrender | U | Agincourt qualitative | culture, enemy reputation, ransom | H |
| R07 | trap weights morale.rs:487 | blocked 0.35, cav 0.25, hemmed 0.2, caught 0.3 | surrender hazard | U | morale_cohesion s9.1: 0.1-0.3/min enclosed (proposal) | - | H |
| R08 | exhaustion and resolve morale.rs:488-490 | 0.4+fat; 1-0.9 q x mot (floor 0.03) | spent and elite men | U | Sacred Band, Thermopylae qualitative | culture | H |
| R09 | surrender geometry morale.rs:447-471 | scan 150 m; near 60 m; blocked <120 m, dot>0.7, men>0.3 own; cav <100 m; cav men x2; needs enemy >=0.4 own men | when trapped | U | none | terrain (water, bog: VALIDATION 2/5) | M |
| R10 | caught and fresh rout morale.rs:481-482 | fat>0.85; first 60 s of rout is flight | spent men taken | U | none | - | M |
| R11 | `spared` morale.rs:502-506 | anc 0.35, med 0.45, later 0.95 | surrenderers taken alive | U | contradicts rout_pursuit.md (quarter refused ~20%, 0-50%) | culture, ransom, the victor's situation (Agincourt) | H |
| R12 | trapped fugitive movement.rs:237-240 | cohesion to 0 | fugitive against water or cliff | U | none | - | M |

### 7. Data files (crates/sim/data/*.json, data.rs defaults, scenarios)

| ID | Field (file) | Values | What it does | Cls | Source check / notes | Should depend on | Pri |
|---|---|---|---|---|---|---|---|
| D01 | unit `melee` (all unit files) | 0.002 (guns) - 0.09 (Indian elephant); hoplite 0.013-0.016; Nap. line 0.006; cuirassier 0.026 | casualties per engaged man per min, before x0.1 | U | relative values are judgment; the absolute scale is calibrated through X01 | weapon (thrust vs cut), armour of target | H |
| D02 | unit `shock` | 0.3-3.0 | charge impact, pressure, p_break | U | data.rs examples only; cavalry_charges.md qualitative | mass x speed (could be derived), formation depth | H |
| D03 | unit `terror` (default 1.0) | 1.1-2.6 | fear of facing the unit; impact and melee fear | U | none | the enemy's familiarity (horses vs elephants, M09), reputation | H |
| D04 | unit `pursuit` (default 0.02) | 0.008-0.1 | pursuit lethality (x10 in code) | U | rout_pursuit.md: no kill rates found | speed, weapon | H |
| D05 | unit `quality`, `discipline`, `drill` | e.g. Spartan 0.97/0.97/1.6; militia 0.32/0.28/0.75 | feed nearly every formula | U | judgment per type; not audited in data_audit.md | training system, campaign experience | H |
| D06 | `bonus_vs` | 1.15-2.5 | matchup multipliers | U | none | - | M |
| D07 | weapon `rof` | musket 2.0, rifle_musket 2.0, roundshot 1.2-1.5, longbow 6 (S); others (carbines, bows, sling, scorpion, canister) | sustained battle rate | S | musket, rifle_musket, roundshot, longbow checked OK in data_audit.md; carbine, baker, breech, canister_12 (1.6 vs 3/min) UNVERIFIED or CHECK | fatigue, fouling (musket_fire.md: 2.5 then 1.2/min after 20-30 rounds) | H |
| D08 | weapon `first_volley` | musket 2.0, rifle_musket 1.8, baker 1.5, breech_carbine 1.3 | first-volley multiplier | U | contradicts musket_fire.md 1.1-1.3 (1.0-1.5); data_audit: UNVERIFIED | load care, range | H |
| D09 | weapon `lethality` | firearms 0.95; bows 0.45-0.6; roundshot 0.25-0.5; shell 0.05-0.06 | casualty per hit | U | data_audit.md CHECK/WRONG vs missile_and_firearms.md s6 (0.3) | range, armour (pen handles part) | H |
| D10 | weapon `fear` (default 1.0) and `suppression` | fear 0.8-2.0; suppression 0.6-3.0 | morale shock and suppression per hit or shot | U | data_audit.md: no source | experience of target | H |
| D11 | weapon `misfire`, `rain_misfire` | musket 0.15 / 0.55; rifles 0.12 / 0.45-0.5; carbine 0.18 / 0.6; indian_longbow rain 0.5 | misfires | U | musket 0.15 supported (Ross 1979 via musket_fire.md, S); rain values unsourced and additive (data_audit WRONG); bow category error | lock type | M |
| D12 | weapon `p_hit` tables | e.g. musket 0.12 at 0 m to 0.002 at 250 m | battle hit probability | U | data_audit.md: UNVERIFIED (Hughes not reached) | - | H |
| D13 | formation `morale_bonus` | -0.1 to 0.35 | recovery and steadiness | U | none | - | M |
| D14 | formation `regen` | 0.1-1.0 | cohesion regeneration | U | none | drill | L |
| D15 | formation `cav_resist` | 0 (cavalry) - 0.95 (square) | horses refuse; break-before resistance | U | none; Waterloo squares qualitative | steadiness (used), bayonets or pikes, depth | H |
| D16 | formation `melee_def`, `melee_mult`, `missile_def`, `target_mult`, `flank_exposure`, `rear_exposure` | 0.3-1.4; 0.2-1.25; 0.9-1.6; 0.3-2.5; 0-1.5 | formation combat multipliers | U | none | - | H |
| D17 | formation `fatigue` | 0.8-1.5 | multiplies fight cost and terrain eta in physio | U | none | depth, press (armour_breathing_press.md) | M |
| D18 | formation `change_s` | 45-300 s | re-forming time | U | command_control.md column to line 3-5 min (Low prior); line 180 s fits | drill | M |
| D19 | formation `rough_sens` | 0.2-3.0 | terrain disorder sensitivity | D | phalanx calibrated with P11 (Polybius 18.31) | - | M |
| D20 | terrain `disorder`, `cover_fire`, `cover_art`, `melee_def`, `mud_sens`, `foot`/`horse` costs | e.g. forest disorder 0.02, cover 0.5; town melee_def 1.4 | terrain effects | U | `eta` and `sink` are S (Pandolf, Soule & Goldman, Zamparo); the rest unsourced | - | M |
| D21 | doctrine presets (ancient, medieval, napoleonic) | attack_style, volleys_before_charge, pursuit, fire_range 60-265 m | army doctrine | S | each preset cites a source in its note (Thuc 5.73, Polybius 6.23, Strickland & Hardy, Oman, Spring, Steuben) | - | M |
| D22 | data.rs defaults data.rs:332-343 | pursuit 0.02, quality and discipline 0.5, terror/shock 1.0, load 25 kg, eye 1.7 m | defaults for missing fields | U | none | - | L |
| D23 | side `reputation` scenario.rs:166-168 | 0 | (none) | U | DEAD: read into the world, never used (morale_cohesion s3 proposes x1.2 for bad reputation) | - | L |
| D24 | zone control sim.rs:87 | 0.75 of men present | zone ownership | U | scoring only | - | L |

## Notes on method

- The "S" rows were checked against the doc text: tuning value inside the doc's range, and the doc
  names a source for it. `morale_cohesion.md` section 9 and `charge_nerve.md` section 6 values are
  [J]/proposals, so rows that copy them are U.
- Use sites were found by grepping every `tun.<field>` reference. Fields with no use site, or whose
  effect is overwritten, are marked DEAD.
- Counts were produced by tallying the Cls column of the tables above (S(weak) counted as S).

---

## Corrections applied

Pass of 2026-11-29. Rule used: change the engine only where the research doc's value rests on a cited source. A value marked [J], [E], [M], "suggested", "prior", "placeholder" or "design assumption" is not a sourced contradiction. **Result: no engine or data constant was changed.** Battle fidelity is therefore unchanged (no before/after runs were needed).

| Item | Code value | Doc value and what the doc rests on | Decision |
|---|---|---|---|
| Musket `first_volley` | 2.0 | `params/musket_fire.md` s9: 1.1-1.3x, Low, "design assumption from unattributed sources" (s1: "unattributed in the Wikipedia snippet") | skipped: not sourced |
| Depth push factor | 1+0.5 ln(1+ranks/4), uncapped | `params/melee_dynamics.md` s9: 0.05/rank, cap 4 extra ranks, Low, "no measured value [J]"; s3 says "the sources give no measured effect of depth on push" | skipped: not sourced (the cap is a judgement) |
| Suppression decay | tau 30 s | `morale_cohesion.md` s6: 0.1-0.2/min, "low; inferred from modern doctrine ... verify exact FM numbers before citing" | skipped: not sourced |
| Leader succession / leader-death effect | 25-40 min; morale -0.3x.., cohesion -0.12 | `morale_cohesion.md` s9.1: ~10 min, -0.05/-0.10. The whole s9 is a proposed parameter set; s9.3 rates "all numerical coefficients" Low. `command_control.md` calls succession delays "my engineering estimates" | skipped: not sourced |
| Pursuit kill rate | ~0.8 kills/trooper/min | `params/rout_pursuit.md` table: 1%/min of fugitives, basis "no source with rate"; s3: "Kill rates must be assumptions". `melee_dynamics.md` 0.01/man/min is [J] | skipped: not sourced |
| Medieval surrender kill share | 55% (`spared` 0.45) | `params/rout_pursuit.md`: "probabilistic 20%" (0-50%), Low. Basis is Agincourt ">3,000" executed with no denominator (prisoner total not given), so the 20% is not derived from the source | skipped: not sourced |
| Courier speed / terrain | 3.5-4.5 m/s, no mud term | `params/command_control.md`: 12 km/h road (8-15) rests on a Wavre lag that is hours, not a speed, and a march-rate appendix the doc says is "not courier-with-message figures"; mud 5 km/h is Low from an uncited popular site. `command_control.md` (top level) gives 13-16 km/h with relays [K/E], which matches the code | skipped: not sourced, and the two docs disagree |
| Order loss | 1-2.5% + 1%/km | `params/command_control.md`: 10%/dispatch, "No sourced figure; prior"; `command_control.md`: 5-15% [E] | skipped: not sourced |
| Broken vs Routing rally order; rally duration 10-30+ min | Broken x0.08-0.3 of Routing; 2-5 min, `rally_min_s` 300 | `morale_cohesion.md` s7: "Rally probability per minute (suggested) ... tune per class"; s9.3 rally probabilities Low. `params/rout_pursuit.md` rally 60 min: "no hour figure" | skipped: not sourced |
| Rain misfire additive vs multiplicative; bows misfire | 0.15+0.55·rain; `indian_longbow` 0.5 | `missile_and_firearms.md` s2.3: "anecdotal and unverified multiplier of 1.5-2.5 [E]"; `data_audit.md`: "No checked source on rain misfire". Bow x0.9 accuracy is [E] | skipped: not sourced. The bow misfire is still a category error and the unclamped `env.rain` input is a code issue, but neither has a sourced replacement value |
| Musket `lethality` | 0.95 | `missile_and_firearms.md` s2.1/s6: "Use 0.3 per hit as a rough aggregate [E]" | skipped: not sourced |
| `canister_12` pellets | 100 | `data_audit.md` item 1: 27 balls, cited (Wikipedia M1841 12-pdr howitzer; HistoryNet). But that source covers the US M1841/M1857 12-pdr (1841-1857), not the Napoleonic weapon this entry models. The period source checked in this pass (Wikipedia, "Canon de 12 Gribeauval" / "Gribeauval system") gives 41 balls for large canister and 112 for small canister in the Gribeauval 12-pdr. 100 falls inside 41-112 | skipped: the cited source is for a different gun; the period source does not contradict 100. Open question: should the entry model light case (~112) or heavy case (41)? |

The other rows of "Constants that contradict the research docs" (army break delay, contagion radius, loss-rate morale, morale coefficients, cohesion regen, misinterpretation, per-scenario `army_break`) were outside the scope of this pass. Each rests on `morale_cohesion.md` s9 proposals, [E] estimates in `command_control.md`, or a validation principle. None is a sourced value.
