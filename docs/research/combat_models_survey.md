# Survey of Combat Models and Simulations: What the Epic Battle Sim Should Borrow

Status: research note, not validated against primary texts. Confidence is flagged per claim. Several primary sources (notably Dupuy's TNDM tables and the Rowland DOAC trials) could not be retrieved in this pass; where a number is given without a source it is a design proposal, not a finding.

## 1. Aggregate attrition theory

**Lanchester laws.** The two canonical forms, for red strength R and blue strength B with fire-effectiveness coefficients alpha and beta:

- Square law (aimed fire, unit-level fire at range): dR/dt = -alpha * B, dB/dt = -beta * R. Invariant: alpha * R^2 - beta * B^2 = const.
- Linear law (unaimed or area fire in a dense melee): dR/dt = -alpha * R * B, dB/dt = -beta * R * B. Invariant: alpha * R - beta * B = const.

A useful generalization, used by Bracken and others, is dR/dt = -alpha * B^p * R^q, with square at (p=1, q=0) and linear at (p=1, q=1). Fitting q as a free parameter is the standard way to let data choose between the two. Confidence: high on the forms; the generalization is standard but I did not verify Bracken's exact notation.

**Engel (1954)** claimed to verify the square law on the Iwo Jima campaign: J. H. Engel, "A Verification of Lanchester's Law," *Operations Research* 2(2):163-171, 1954. https://econpapers.repec.org/RePEc:inm:oropre:v:2:y:1954:i:2:p:163-171 . Samz (1972) revisited it with revised Iwo Jima data and reported that the revised data also fit the difference and differential equations closely, judged by Theil's inequality coefficient: https://pubsonline.informs.org/doi/10.1287/opre.20.1.49 . Confidence: medium, since I read abstracts only.

**Ardennes and Kursk fits.** The reported picture is mixed:

- Bracken (1995) introduced the generalized form and applied it to the Ardennes data.
- Fricker (1998, RAND) refit with linear regression over the full campaign, added air sorties, and concluded that neither pure linear nor pure square law fits: https://ideas.repec.org/a/wly/navres/v45y1998i1p1-22.html
- Lucas and Turkes (2004, *Naval Research Logistics* 51(1):95-116) fit daily Kursk and Ardennes data and found no basic law (square, linear, log) consistently better, and no constant-coefficient law fitting well: https://ideas.repec.org/a/wly/navres/v51y2004i1p95-116.html
- Hung et al. (2005) argued the square law suits Ardennes as a direct-fire fight. Stymfal (NPS thesis, 2022) tested linear and log alternatives against Iwo Jima and noted not all battles conform to the square law.
- A separate US study reported the linear law fits Kursk best, and that Lanchester models fit better when restricted to actively engaged forces.

**Failure modes to design around** (confidence: high that these are the recognized problems):
1. Exponent and coefficient instability across the campaign; the fitted law depends on the window chosen.
2. Non-engaged forces counted in strength; restricting to engaged forces improves fit. Our engine must track engaged vs. reserve.
3. Reinforcements, withdrawals and data-recording artifacts in casualty series.
4. Constant alpha and beta ignore morale, terrain and command, which dominate real outcomes.
5. Willard's earlier historical study (per Fain's 1977 review, as summarized in search) concluded Lanchester equations were not justified at large scale.

## 2. Dupuy: QJM, TNDM and the Operational Lethality Index

Trevor N. Dupuy's lineage runs from the Quantified Judgment Model (QJM) to the Tactical Numerical Deterministic Model (TNDM). Primary sources: *Numbers, Predictions and War* (1979) and *Attrition* (1990). I could not retrieve the tables. Key structure, from secondary summaries (Dupuy Institute site and a 1996 TNDM newsletter article):

- Combat power = force strength x combat effectiveness value (CEV), where CEV is a behavioral term.
- Operational Lethality Index (OLI) for a weapon combines a Theoretical Lethality Index (TLI) with operational adjustments.
- Daily attrition is a chain of multipliers: a standard personnel loss factor, force size, a posture/mission factor, opponent CEV, a surprise factor, a force-ratio opposition factor, and others.
- Surprise is classed complete, substantial or minor, judged by the analyst, and shifts casualties toward the surprised side.
- Dupuy explicitly restricted the TNDM to roughly 1939 onward; it is not meant for pre-WWII combat.

Validation: a 1996 TDI battalion test used 76 engagements from WWI to the post-WWII era, scoring winner prediction and casualty prediction. Performance was better on WWII and modern battles. The authors flagged that CEV was sometimes tuned to match the historical result, which weakens the test. Confidence: medium, from a secondary summary by the Dupuy Institute, which advocates the model, so treat its characterization skeptically.

Rowland's field-trial work (Rowland, "Assessments of Combat Degradation," *RUSI Journal*, June 1986) is cited by the Dupuy Institute as showing that exercise results (MILES-based) differ from historical combat. I could not locate the DOAC pulsed-laser trial data the brief mentions; treat that item as unverified and do not build on it until a primary source is found.

## 3. Ancient and pre-modern models: Sabin, Lost Battles

Philip Sabin, *Lost Battles: Reconstructing the Great Clashes of the Ancient World* (Hambledon Continuum, 2007; Bloomsbury 2nd ed.). Pairs a generic grid-based movement-and-combat framework with 35-36 battle scenarios (Marathon, Cannae and others) and a Cyberboard game. Reported finding: troop quality and command mattered more than equipment. Useful to us as: (a) an explicit grid with zone-based movement, (b) quality classes (veteran / average / levy) as multipliers, (c) using one shared model across many battles to test which source accounts are plausible. Confidence: medium; I read reviews, not the book. Source: https://en.wikipedia.org/wiki/Philip_Sabin (overview only).

## 4. Professional and commercial simulations

- **JANUS, CASTFOREM, JCATS (entity-level, US Army analysis):** Janus and CASTFOREM are described as entity-level; VIC, EAGLE and JWARS as aggregated-force. Janus and CASTFOREM use the ACQUIRE model for target acquisition. The National Academies classify Janus as theater/campaign-tier outputs (days-weeks). Source: https://nap.nationalacademies.org/read/5869/chapter/185.html . Aggregate combat is represented by attrition and engagement duration. Confidence: medium.
- **Hierarchical aggregation:** Rodriguez, Miller and Bauer (Huntsville Simulation Conference, 2007) develop procedures to aggregate lower-level models into higher ones, using network theory to decide what information crosses levels. Paul Davis's variable-resolution (IHVR) design principle: variables at one level must be interpretable at another. Source: https://www.academia.edu/30522029/Variable_Resolution_Combat_Modeling_Motivations_Issues_and_Principles
- **OneSAF:** I found no usable source on its aggregation design. Gap.
- **Combat Mission (Battlefront):** morale states from OK to Routed; suppression tracked separately but raises the chance of morale failure; pinning and unit quality (experience/leadership) govern decay. Source: https://combatmission.fandom.com/wiki/Morale?oldid=4100 (community wiki, not developer documentation). Confidence: medium-low.
- **Total War:** ACOUP argues morale is set so high that casualties and fatigue are indecisive unless stacked, and that routing is produced by spiking morale negative with shocks; in its tests a unit broke only after about one-third losses. Source: https://acoup.blog/2022/07/01/collections-total-generalship-commanding-pre-modern-armies-part-iiic-morale-and-cohesion/ . Lesson: chain-routing (proximity morale debuffs) makes whole armies collapse once one unit breaks, which is a known exaggeration.
- **Graviteam Tactics, Battle Academy, Scourge of War, Ultimate General, Command: Modern Operations, TacOps, Ultimate Epic Battle Simulator:** not researched in this pass. Gap, and I should not state their mechanics.

## 5. Validation methods

- **Dupuy's position:** validation means the model realistically and reliably represents combat; code correctness is separate; history is the only real test, with the caveat that future weapons differ. Source: https://dupuyinstitute.org/2017/10/12/military-history-and-validation-of-combat-models/ . Dupuy also noted that single cases can mislead due to data error or atypical conditions, and that human combat has irreducible chance.
- **Back-testing practice:** a battle database (Dupuy used 76 battalion engagements), scored on winner and on casualty ratio. Guard against post-hoc CEV tuning: hold out a set of battles for final testing.
- **Stochastic output:** I did not retrieve sources on Monte Carlo practice in combat models. Recommendations below rely on general simulation practice.
- **Sensitivity analysis:** not researched; recommendations are general.

## 6. Scale techniques

- Aggregate vs. entity: aggregate models (Lanchester-type ODEs per unit) are cheap, enabling 100k+ soldiers; entity models give geometry and LOS but cost per agent.
- Hierarchical LOD: a unit is entity-level when it is near the front or in contact, and aggregate otherwise. Promotion/demotion must conserve strength, casualties and morale.
- Spatial hashing for contact detection; GPU for per-cell fire calculations; fixed time step for determinism.

## 7. Recommendations for our engine

### 7.1 Core attrition law (parameterized family)
Per engaged cell pair, per time step dt:

- Casualties to defender D from attacker A: dD = dt * alpha * A^p * D^q * M, with p = 1 and q in [0, 1] fitted (q=0 square-like, q=1 linear-like). Expose q as a per-battle-type parameter, not a global constant.
- M = product of multipliers: terrain cover, posture (attack / defend / delay / ambush), surprise (complete 0.7 / substantial 0.85 / minor 0.95 on defender-favored side, to be calibrated), weather visibility, quality/CEV, and suppression.
- Morale and cohesion are a separate state variable per unit with a rout threshold; casualties feed morale; rout spreads to neighbors with a small, capped debuff (avoid ACOUP's cascade problem).
- Reserves and non-engaged strength do not enter the attrition sum.

Flag: the constants 0.7/0.85/0.95 are placeholders, not sourced. Calibrate them against historical data before use.

### 7.2 Command and delay
Orders take effect after a delay proportional to the chain-of-command distance (in time steps), with a per-unit stochastic delay. This is a design choice, not from the surveyed sources.

### 7.3 Scale and LOD
- Aggregate unit = a brigade-equivalent ODE state; entity unit = soldier-group agents when within a contact radius R_c (initial 1-2 km, tune).
- Promotion/demotion must preserve total strength and casualty tally exactly (integer conservation tests).
- Spatial hashing with cell size around the typical weapon range.
- Determinism: fixed dt, seeded RNG per (unit, step), fixed-point or ordered reductions; the same seed must produce identical output across thread counts. Test this in CI.
- Stochastic mode: sample the casualty draw from a binomial or normal approximation around the deterministic mean; report P10/P50/P90.

### 7.4 Validation methodology
1. Unit tests: Lanchester closed-form checks (square-law invariant error < 1% over a 100-step run at dt = 0.1 unit).
2. Conservation checks: strength, LOD transfers, and casualty bookkeeping, exact to integer equality.
3. Historical back-test: assemble a database of 40-80 engagements at battalion/regiment level across at least three eras; hold out 25% for final test. Dupuy's 76-battle set is a candidate but must be reconstructed from primary sources.
4. Acceptance bands (proposals, to refine):
   - Winner correctly predicted: at least 70% on held-out set; at least 80% on training set.
   - Casualty ratio (red/blue) within a factor of 1.5 of historical in at least 60% of engagements.
   - Historical outcome within the simulated P10-P90 band in at least 80% of runs (calibration coverage).
5. Sensitivity: one-at-a-time and Sobol indices on alpha, q, M-factors; any parameter with a total-order index above 0.3 needs a documented calibration source.
6. Checkpoints: (a) closed-form ODE match; (b) single-battle replay; (c) 10-battle batch; (d) full held-out back-test. Each checkpoint has a written pass/fail record in docs/research.
7. Anti-overfitting rule: no parameter may be tuned on the held-out set; log every calibration run.

### 7.5 Open items
- Obtain Dupuy *Attrition* (1990) tables for posture and surprise factors.
- Locate the Rowland DOAC trial primary source before relying on it.
- Research OneSAF, Graviteam, Scourge of War and Ultimate General mechanics.
- Confirm Bracken's generalized form notation from the 1995 paper.

## Sources
- Engel, J.H. (1954), *Operations Research* 2(2): https://econpapers.repec.org/RePEc:inm:oropre:v:2:y:1954:i:2:p:163-171
- Samz (1972), *Operations Research*: https://pubsonline.informs.org/doi/10.1287/opre.20.1.49
- Fricker (1998), *Naval Research Logistics* 45(1): https://ideas.repec.org/a/wly/navres/v45y1998i1p1-22.html
- Lucas and Turkes (2004), *Naval Research Logistics* 51(1): https://ideas.repec.org/a/wly/navres/v51y2004i1p95-116.html
- Hung et al. (2005) and Stymfal (NPS 2022): cited by name from search summaries; no URLs retrieved.
- Dupuy Institute, validation essay (2017): https://dupuyinstitute.org/2017/10/12/military-history-and-validation-of-combat-models/
- Dupuy Institute, weapons scoring and aggregation (2018): https://dupuyinstitute.org/2018/05/07/scoring-weapons-and-aggregation-in-trevor-dupuys-combat-models/
- Dupuy, *Numbers, Predictions and War* (1979); *Attrition* (1990): cited by title, not retrieved.
- Rowland, "Assessments of Combat Degradation," *RUSI Journal* (1986): cited via Dupuy Institute, not retrieved.
- Sabin, *Lost Battles* (2007): https://en.wikipedia.org/wiki/Philip_Sabin
- National Academies, combat model tiers: https://nap.nationalacademies.org/read/5869/chapter/185.html
- Rodriguez, Miller, Bauer (2007), Huntsville Simulation Conference: cited by title.
- Davis, variable-resolution combat modeling: https://www.academia.edu/30522029/Variable_Resolution_Combat_Modeling_Motivations_Issues_and_Principles
- Combat Mission morale (community wiki): https://combatmission.fandom.com/wiki/Morale?oldid=4100
- ACOUP, "Total Generalship, Part IIIc: Morale and Cohesion" (2022): https://acoup.blog/2022/07/01/collections-total-generalship-commanding-pre-modern-armies-part-iiic-morale-and-cohesion/
