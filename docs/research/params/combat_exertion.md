# Combat exertion: parameters for the battle simulator

Scope: metabolic cost of hand-to-hand combat and of standing under arms; how long fighting lasts before exhaustion; work:rest structure and lulls; front-rank relief; cost of pushing, loading and firing; effect of exhaustion on striking.

Status: research notes compiled from web search and page fetches in one session. Items marked **[verified]** were read in a fetched page or abstract. Items marked **[secondary]** come from a summary of a source I did not read directly. Items marked **[inference]** are my derivations or assumptions, not published values.

Update (second pass, 2026-11-29): the web-search budget for this turn ran out after four queries, so no new source was checked in this pass. The gaps and [secondary]/[inference] items below were NOT closed. The only changes made are: the continuous-contact row in section 5 now says its 5–15 min figure is my own judgement, and section 6 lists the open items against the requested priorities. Every [verified] label above still reflects the earlier session, not a re-check today.

---

## 1. Metabolic cost of combat sports and armed combat

### 1a. Compendium of Physical Activities (2024 Adult edition) [verified]
Source: https://pacompendium.com/sports/ (2024 Adult Compendium). MET = 1 kcal/kg/h = 3.5 mL O2/kg/min. Conversion to W/kg: 1 MET = 1.163 W/kg [inference from definition].

| Code | Activity | MET | W/kg (derived) |
|---|---|---|---|
| 15730 | Wrestling, competitive (one match = 5 min) | 6.0 | 7.0 |
| 15100 | Boxing, in ring, general | 12.3 | 14.3 |
| 15125 | Boxing, simulated round, exercise | 9.3 | 10.8 |
| 15120 | Boxing, sparring | 7.8 | 9.1 |
| 15118 | Boxing, punching bag, 180 b/min | 10.8 | 12.6 |
| 15110 | Boxing, punching bag, general | 5.8 | 6.7 |
| 15433 | Judo | 11.3 | 13.1 |
| 15430 | Martial arts, moderate pace (judo, jujitsu, karate, kickboxing, taekwondo, Muay Thai) | 10.3 | 12.0 |
| 15432 | Taekwondo, combat simulation | 14.3 | 16.6 |
| 15425 | Martial arts, slower pace, novice | 5.3 | 6.2 |
| 15200 | Fencing, general | 6.0 | 7.0 |
| 15203 | Fencing, epee, competitive | 9.8 | 11.4 |

Caveats: these are whole-activity averages for adults in ordinary kit, not armoured fighting. The Compendium says its values are estimates and not precise energy measures. Earlier editions (2000 and 2011) give different values for some of these codes; cite the edition used. Karate has no separate code (it falls under 15430).

### 1b. Armoured combat (HEMA-type) [verified, n = 1]
Mohammadalizadeh M, Jaiswal S, Semken S, Mikkola A. "Kinematic and Physiological Analysis of Medieval Combat Sport Using Motion Analysis, Blood Lactate Measurement, and Heart Rate Monitoring: A Case Study." *Sensors* 2024;24(11):3443. doi:10.3390/s24113443. Open access (PMC11174425).

- One male combatant, 31 y, 89.5 kg (109.5 kg with armour), 179.6 cm, experienced medieval combat sport practitioner with judo background.
- Protocol: 3 maximum-output rounds, then one duel set of 3 rounds of 90 s with 45 s rest between rounds (active time 4.5 min, set ~6 min).
- Heart rate (bpm): warm-up peak 154; end R1 180; end R2 188; end R3 peak 193 (above the age-predicted max of 189 used by the authors). Mean over R1–R3 170.3 (reported as 90.1% of their HRmax estimate). Minimum HR during R2 rest 144.
- Blood lactate (mmol/L): pre-warm-up 1.0; before MO rounds 1.2; end R1 4.7; end R2 6.9; end R3 8.2; recovery 5.8. Ergometer peak 14.4; lactate threshold 2.9 mmol/L at 150 W.
- Strike impact velocity fell progressively from MO through R3; the largest drop was in the fourth strike. Numeric velocities are in the authors' Figure 4 and were not available to me.
- Limitation: one person, one set of kit, one protocol. The authors call it proof-of-concept. The paper also has an internal inconsistency about the ergometer end point (HRmax 189 vs. 275 W), which the authors do not reconcile.

Derived: this bout averaged roughly 170 bpm. Converting bpm to metabolic power needs an individual HR-VO2 calibration that the paper does not give, so no W/kg figure is taken from it.

### 1c. Armour and locomotion (energetics of wearing it) [verified via abstract]
Askew GN, Formenti F, Minetti AE. "Limitations imposed by wearing armour on Medieval soldiers' locomotor performance." *Proc R Soc B* 2012;279:640–644 (online 2011).

- Net cost of locomotion in replica 15th-century armour (30–50 kg, four experienced re-enactor/fight-interpreter subjects in replicas of several armour types): walking 2.1–2.3 times the unloaded cost at the same speed; running 1.9 times.
- Most of the excess is attributed to limb-swinging cost and impaired breathing, not to mass alone. The abstract says the cost exceeds what trunk loading would predict.
- Subject count and speeds were not in the abstract I read; treat the n as small (approximately four, per the summary).

Use: multiplier for movement cost, not a striking cost. Do not apply it to standing or fighting without a separate source.

### 1d. Fencing physiology [secondary]
Reviews of Olympic sport fencing (e.g., the Hertfordshire narrative review "Physiological demands of fencing") report 75–100% of HRmax across competition, roughly 75% VO2max in direct-elimination fights, and low blood lactate, implying phosphocreatine and aerobic dominance. This is sport fencing in light kit, not armoured. Use only as a lower bound for fencing-type exchanges.

### 1e. Judo and MMA physiology [secondary]
- Judo: a review reports [La-] of 8–14 mmol/L in combat studies, and states randori and competition are not equivalent demands. A simulated cadet competition (four 4-min bouts, 15 min recovery) reported that rising lactate was not the limiting factor across repeated matches. Figure: Judo lactate studies in the Biology of Sport / Frontiers reviews.
- Combat sports generally: Crisafulli et al. (2009, MMA simulation) reported near-maximal HR and VO2 in simulated competition. Cited second-hand; I did not read the paper.
- MMA amateurs: HR at end of rounds in simulated bouts above 80% HRmax [secondary].

### 1f. Military combatives, riot shields, shield walls, weapons in armour
No study found with metabolic data for shield-wall or riot-shield work, military combatives, or re-enactor shield-wall exercises. Treat these as gaps.

---

## 2. Duration of hand-to-hand fighting, work:rest and lulls

### 2a. Work:rest in combat sports [verified / secondary]
- Judo effort:pause: 2:1 to 3:1, effort 20–30 s, pauses ~10 s. Barreto et al. (2022), *Frontiers in Psychology* (doi:10.3389/fpsyg.2022.1012517), report 2016 female weight divisions at 2.5:1–3.4:1 [secondary]. Lightweight women's judo at the 2010 Worlds (Challis et al. 2015; Cole et al. 2015) found work-to-rest segments similar to other judo studies [secondary].
- MMA: one review reports 1:4 to 1:1 work:rest depending on whether the 1-min inter-round break is counted. A simulated-bout study (Kirk thesis, UCLan) reports about 1.01:1 by accelerometry [secondary]. The two figures disagree; resolve by counting the inter-round break.
- HEMA duel: 90 s effort : 45 s rest (2:1) [verified, Sensors 2024].

### 2b. Duration of battle and of sustained contact
- Sabin P. "The Face of Roman Battle." *JRS* 90 (2000) 1–17. Sabin argues Middle and Late Republican battles lasted "several hours (typically one to three)" and that continuous sword contact over that span is inconsistent with casualty figures and endurance. He describes a "natural stand-off punctuated by period and localized charges into contact", with whole maniples withdrawing to javelin range to rest. He is quoted as saying contact cannot be sustained for much beyond "thirty-or-so minutes" [secondary, via ACOUP, 2025; the author of that post calls the claim unevidenced].
- Goldsworthy A. *The Roman Army at War 218 BC–AD 100* (OUP). He argues that most front-rank men did little actual fighting, staying behind shields, and that lines could withdraw during lulls to recover [secondary, via ACOUP, p. 222 as cited].
- Zhmodikov A. "Roman Republican heavy infantrymen in battle (IV–II centuries BC)." *Historia* 49/1 (2000) 67–78. Argues pila were thrown throughout the engagement, a "long exchange of throwing weapons" [secondary; not read directly].
- Hanson V.D. *The Western Way of War* (1989): no durations or rotation claims found in the sources I read [gap].
- Appian, *BC* 3.68 (Forum Gallorum, 43 BC): legions "drew apart... for a brief space to take breath" when fatigued; no times given; treated as embroidered [secondary].
- Macro-lulls (full disengagement) vs. micro-pulses (stepping in and out of measure): one ACOUP author argues micro-pulses occurred continually, and macro-lulls are rarely attested. He estimates micro-pulse phases "many minutes... to an hour or more" but gives no source [secondary, opinion].

Battle-length data points:
- Towton (29 Mar 1461): ~10 h is the common figure (Britannica, English Heritage); the Tudor chronicle source (Hall, 1548) gives ~9 h; modern estimates ~2–3 h. Source base is weak: no 15th-century source describes the fighting in detail [verified, Battlefields Trust, secondary].
- Hastings (1066): not found.

Summary: no source gives a measured contact-time figure for a historical battle. The 1–3 h battle length and the "~30 min of contact" claim come from ancient-battle reconstructions and are argued, not measured.

### 2c. Front-rank relief
- Roman: Karwansaray essay and forum sources say the second line replaced tired front-liners; the ACOUP reading of Sabin/Goldsworthy says rotation was not systematized, and that men stayed in place unless wounded [secondary]. No durations sourced; a forum estimate of rotation every 5–15 min is unsourced.
- Hoplite: no source with rotation times found.
- Napoleonic: no source with relief timing found in this session.

---

## 3. Energy cost of standing under arms, loading, pushing

### 3a. Standing under load
- Pandolf KB, Givoni B, Goldman RF (1977). "Predicting energy expenditure with loads while standing or walking very slowly." *J Appl Physiol* 43:577–581. Empirical equation with a standing term for the load. Several validation studies show it underpredicts at high loads and kit weights (e.g., EOD gear; 2022 study at 40–60 kg) [secondary].
- I found no published watt or MET value for a soldier standing still in armour. Standing quiet is roughly 1.2–1.5 MET [inference from general physiology; not checked against a Compendium entry in this session].

### 3b. Musket loading and firing
- Drill rate: about 3–4 rounds/min for trained troops; British drill of the 1790s–1810s reported 4/min [secondary, HistoryNet and blogs].
- Drill steps: French 8, British 10 steps (1815) [secondary].
- Fatigue: rate-of-fire decline described anecdotally; no measurement found [gap].
- No metabolic study of musket loading or re-enactor firing was found.

### 3c. Pushing (othismos) and scrum analogies
- Milburn PD (1990). "The kinetics of rugby union scrummaging." *J Sports Sci* 8:47–60. Force data only: side row added about 20–27% to forward force at the cost of higher vertical front-row load; loose-head carried ~60% of forward force after engagement [secondary]. No energy cost given. Scrum-machine rigidity is a known limitation.
- Othismos: a scholarly argument over whether mass shoving decided hoplite fights. Krentz rejects the rugby-scrum model; others accept that pushing occurred in some form. No physics or energy study found [secondary, disputed].

---

## 4. Effect of exhaustion on fighting performance

- Lower-body fatigue and punch force: a 2025 study of six punch types found post-fatigue punch force down 4.26% (p = 0.027), largest reductions in cross and left hook; RFD variable [secondary; Bioengineering 2025].
- Rowing-induced fatigue (9 × 1-min bouts) in 28 highly trained amateur boxers reduced peak punch force and RFD (PubMed PMID 33858296; Eur J Sport Sci, 2021/22) [verified via search summary; the PubMed page did not load for full text].
- Reaction time: lower-body fatigue slowed punch RT by about 10.5% in amateur karate athletes; upper-body fatigue did not impair RT (PeerJ 2023, PMC9897062) [secondary].
- Within-bout data: the HEMA case study (section 1b) showed strike impact velocity falling across rounds, with clear increases in HR and lactate. Numeric decline not extracted.
- Gap: no study measured strike velocity across a real competitive bout; most fatigue studies use non-combat protocols (rowing, circuits).

---

## 5. Recommended simulator values

Units: W/kg is metabolic power per kg of body mass. "Active" means striking or grappling exchange. "Lull" means standing in formation without active contact.

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Unarmoured active exchange, bout-averaged metabolic power | 10 W/kg | 8–13 W/kg | Medium | Compendium sparring 9.1, simulated round 10.8, judo 13.1 W/kg [verified codes] |
| Armoured active exchange, bout-averaged | 12 W/kg | 10–15 W/kg | Low | Compendium boxing-in-ring 14.3 W/kg as upper bound; armour raises limb cost ~2× for locomotion [Askew], striking cost unmeasured [inference] |
| Standing under arms in formation (lull), W/kg | 2.5 W/kg | 1.5–4 W/kg | Low | Standing quiet ~1.3 MET (1.5 W/kg); armour load adds cost per Pandolf-type models [inference, no direct value] |
| Peak HR during combat | ~95% HRmax at end of hard exchange | 85–100% | Medium | Sensors 2024 case (193 bpm peak; 90% mean); fencing and MMA reviews |
| Time to exhaustion at full intensity (single exchange) | 2–3 min | 1–5 min | Low–medium | HEMA duel: 3 × 90 s rounds lead to HRmax and lactate 8.2 mmol/L; judo effort periods 20–30 s; no direct armoured measurement [inference] |
| Continuous contact before one line gives way (historical) | 5–15 min of active contact per engagement, with micro-pulses | 2 min–30 min | Low [inference] | Sabin "~30 min" claim (secondary) and micro-pulse estimates (opinion). The 5–15 min midpoint is my own judgement; no source gives that range. |
| Work:rest in sustained fighting | 2:1 active:rest | 1:1 to 3:1 | Medium | Judo 2:1–3:1; HEMA 90:45 s; MMA 1:4 to 1:1 (counting breaks) |
| Recovery during lulls (strike output) | Partial; ~50% recovery after 2–3 min | 1–5 min half-time | Low | No source; judo 10 s pauses are too short for full recovery of lactate (2010 Worlds data, secondary) [inference] |
| Output loss from fatigue (punch force) | −4% per fatiguing phase | 0 to −10% | Low–medium | 2025 boxing study −4.26% after lower-body fatigue [verified via secondary] |
| Reaction time increase when fatigued (lower-body) | +10% | +5% to +15% | Low | Karate PeerJ 2023 (~10.5%) [secondary] |
| Front-rank relief interval (Roman) | Model as rare, order-driven, not systematic | — | Low | Sabin and ACOUP reading; forum 5–15 min unsourced |
| Musket rounds per minute, trained | 3–4 | 2–4 | Medium | HistoryNet, Redcoat drill (secondary) |
| Musket fatigue degradation | Not modelled from data | — | — | No measured study found |

---

## 6. Disagreements and gaps

1. Battle length: Sabin (1–3 h) vs. Towton (~10 h, Hall, 1548; modern ~2–3 h). Towton sources are weak; use Sabin's range as a prior.
2. Continuous contact: Sabin ~30 min claim vs. the ACOUP argument that micro-pulses were continuous and macro-lulls were rare. Both are argued from texts, not measured.
3. Roman rotation: Goldsworthy's withdrawals during lulls vs. the ACOUP-cited view that rotation was not systematized. Zhmodikov's throwing-weapon model is disputed by the same ACOUP author.
4. MMA work:rest: 1:4–1:1 (review) vs. 1:1 (Kirk thesis). Counting inter-round breaks changes the result.
5. Compendium MET values differ across editions (2000, 2011, 2024). Cite the edition.
6. Othismos: scholars disagree about whether pushing decided hoplite battles.

Open items against the requested priorities (none closed in the second pass):

- Re-enactor or HEMA studies in mail/plate (HR, lactate, VO2): one case study (Sensors 2024, n = 1) only. No further study found.
- Shield-wall or riot-shield exercise physiology: none found.
- Military combatives VO2 (e.g. Modern Army Combatives): not searched in the second pass; the earlier session found nothing.
- Metabolic cost of standing with load (Pandolf standing term validation): Pandolf 1977 is cited only as [secondary]. The standing-term validation was not checked, and the 2022 validation study details are unconfirmed.
- Cost of loading and firing a musket: none found.
- Sabin 2000 full text (JSTOR or academia): not read. Sabin figures are [secondary] via ACOUP.
- Goldsworthy on lulls: not read directly; [secondary] via ACOUP.
- Zhmodikov 2000 on heavy infantry rotation: not read; [secondary].
- Hastings fighting duration: not found.
- Towton duration with primary sources: not found; the Hall (1548) figure is [secondary].
- How long front-rank men fought before relief, with sources: none found. Section 2c is unsourced.

Missing (not found in session): Hastings duration; Hanson's durations; Hoplite relief timing; any energy measurement of standing in armour; musket loading energy cost; shield-wall or riot-shield metabolic data; armoured strike velocity over multiple rounds; Crisafulli 2009 full text; Goldsworthy and Zhmodikov read directly; the Compendium's standing-in-armour value.

Suggested next steps for the simulator: (a) read Sabin 2000 and Zhmodikov 2000 full text for exact figures; (b) search for "Crisafulli 2009 combat sport simulated competition VO2" and "shield wall physiology reenactment"; (c) if a new measurement is needed, a small re-enactor study measuring HR and lactate in mail or plate across a timed sword exchange would be the cheapest source.

---

## Sources

- Ainsworth BE et al. Compendium of Physical Activities (2024 Adult), https://pacompendium.com/sports/ [verified]
- Ainsworth BE et al. (2000). Compendium of physical activities: an update of activity codes and MET intensities. *Med Sci Sports Exerc* 32(9 Suppl):S498–504. PMID 10993420.
- Mohammadalizadeh M, Jaiswal S, Semken S, Mikkola A (2024). *Sensors* 24(11):3443. doi:10.3390/s24113443. PMC11174425 [verified]
- Askew GN, Formenti F, Minetti AE (2012). *Proc R Soc B* 279:640–644. [abstract verified via Medievalists.net summary]
- Sabin P (2000). The Face of Roman Battle. *JRS* 90:1–17. [secondary]
- Zhmodikov A (2000). Roman Republican heavy infantrymen in battle (IV–II centuries BC). *Historia* 49/1:67–78. [secondary]
- Goldsworthy A (1996/1997). *The Roman Army at War 218 BC–AD 100*. OUP. [secondary]
- Hanson VD (1989). *The Western Way of War*. [not read]
- Pandolf KB, Givoni B, Goldman RF (1977). *J Appl Physiol* 43:577–581. [secondary]
- Milburn PD (1990). The kinetics of rugby union scrummaging. *J Sports Sci* 8:47–60. [secondary]
- Barreto et al. (2022). *Front Psychol*, doi:10.3389/fpsyg.2022.1012517. [secondary]
- Judo work:rest review (International Journal of Performance Analysis in Sport). [secondary]
- Boxing fatigue and punch force study, PubMed PMID 33858296 [secondary; page did not load]
- Boxing lower-body fatigue study, *Bioengineering* 2025 (DOAJ 3718204568934c0d802ea3be99cf5b13) [secondary]
- Karate striking RT, *PeerJ* 2023, PMC9897062 [secondary]
- ACOUP, "Intermission: Battle Pulses," 18 Dec 2025, https://acoup.blog/2025/12/18/intermission-battle-pulses/ [fetched, secondary commentary]
- Battlefields Trust and English Heritage, Battle of Towton; Britannica, "Battle of Towton" [secondary]
- HistoryNet, "Napoleonic wars soldiers" [secondary]
</content>
