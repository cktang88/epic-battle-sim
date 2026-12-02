# Morale, Cohesion, Panic and Rout: Research Notes for the Battle Simulation Engine

Scope: aggregate units (company/battalion), state machine for morale and cohesion, rout dynamics, suppression, army-level collapse. Confidence is marked per claim. Items marked **[UNVERIFIED]** came from memory or secondary summaries and need a primary-source check before being hard-coded.

## 1. Core literature

- **Ardant du Picq, *Etudes sur le combat* (Battle Studies), 1880.** Posthumous (he died in 1870). Central thesis: battle is dominated by moral force; the tactical problem is keeping men cohesive under terror. Use the Greely and Cotton translation (Project Gutenberg, https://gutenberg.org/ebooks/7294). The popular "four brave men who know and trust each other beat eight or ten who do not" line is widely attributed to him; exact wording **[UNVERIFIED]**.
- **S.L.A. Marshall, *Men Against Fire*, 1947.** Claimed fewer than ~25% of riflemen fired in WWII, and used ~15% in popular citations. Roger Spiller ("S.L.A. Marshall and the Ratio of Fire", RUSI Journal, 1988, https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf) argues the statistical base is undocumented. Kelly Jordan's 2002 reply (https://www.gwern.net/doc/history/s-l-a-marshall/2002-jordan.pdf) defends the broader point that many soldiers did not fire. **Treat the percentages as unusable inputs. Keep the qualitative mechanism (fire-ratio and disengagement) as a low-weight behaviour.**
- **John Keegan, *The Face of Battle*, 1976.** Case studies at Agincourt, Waterloo and the Somme. Key contribution: fear and cohesion, not casualty totals, decide when men stop. Good qualitative anchor (see https://acoup.blog/2023/03/31/michael-taylor-on-john-keegans-the-face-of-battle-a-retrospective/ for a critical retrospective).
- **Richard Holmes, *Acts of War*, 1985.** Emphasises primary-group cohesion, leadership, and the gradual "battle sickness" that accumulates over days. Useful for fatigue and exhaustion terms.
- **Dave Grossman, *On Killing*, 1995.** Builds on Marshall; the specific claims (killing-reluctance rates, "stimulus-response" conditioning) are weakly sourced and should not drive coefficients. Usable only as a justification for a low-weight "firing willingness" term.
- **David Rowland, *The Stress of Battle: Quantifying Human Performance in Combat*, 2006 (Defence Operational Analysis Establishment work, earlier RUSI article "Assessments of Combat Degradation", 1986).** Per Dupuy Institute summaries (https://dupuyinstitute.org/tag/david-rowland), Rowland found a degradation factor of roughly 1/7 to 1/10 applied to performance under fire, derived from MILES-based exercises and historical comparison. This is the most useful quantitative anchor for "combat performance under fire is far below peacetime training." Primary text not checked; treat the numbers as secondhand.
- **Rowland & Speight on panic.** I could not confirm this paper or its content. **[UNVERIFIED / do not cite until found.]**
- **Trevor N. Dupuy.** *Numbers, Predictions and War* (1979; QJM), *Understanding War* (1987), *Understanding Defeat* (1990), and the TNDM. Dupuy's Combat Effectiveness Value (CEV) is a behavioural multiplier on force strength, with casualty effectiveness as one of several inputs. Dupuy explicitly criticised pure Lanchester models for ignoring morale. Institute site: https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/.
- **Lanchester (1916), "Aircraft in Warfare".** Square law (aimed fire) and linear law (area fire). Neither contains morale; they predict strength decay only. Any morale model must sit on top of, not inside, a Lanchester-type attrition term.

## 2. Breakpoint data

The most-cited quantitative source is the **Dorothy Clark (1954) study of 43 WWII battalions**, as summarised by the Dupuy Institute (https://dupuyinstitute.org/2024/03/26/the-40-rule/):

- Mean battalion casualties about 40%, range about 1% to nearly 100%.
- In 15 of 43 cases (~35%), battalions exceeded 40% casualties before breaking.
- Clark herself warned against using a fixed percentage.

The 1964 Army Maneuver Control manual (FM 105-5) turned this into charts: an attacker at battalion level approaches a halt (Type I) near 20% casualties and a 40% chance of breaking (Type II) at that point. A defender approaches breaking near 40%. The Institute says no supporting data have been found for those charts. A Soviet 1928 source (cited via Harrison) says a unit's "fall begins approximately with losses of 40%", with no stated basis.

**Interpretation for the engine:**

| Era / unit | Plausible break (not halt) casualty fraction, single battle | Confidence |
|---|---|---|
| Ancient / hoplite (losses concentrated in rout) | 15-25% in the line; most losses occur after break | Low |
| Napoleonic battalion/regiment | 25-40%, earlier if flank exposed | Low-medium |
| WWII battalion (Clark) | ~40% mean, wide spread (1-100%) | Medium (single dataset) |
| Modern (suppressed, dispersed) | Break more often by suppression/withdrawal than by casualties | Low |

Key message: **a fixed % break threshold is an oversimplification.** Use casualties as one input to a stochastic/continuous morale state, not as a hard switch.

**Rate matters more than total.** Several sources (Dupuy's time-based combat models, Holmes's and Keegan's narratives of collapse) suggest that units break when losses concentrate in a short window: a company losing 30% in 10 minutes breaks more readily than one losing 30% over an afternoon. The mechanism is that casualties in a short window overwhelm the cohesion-restoration rate (leaders, reserves, rear-area stabilisation). This is plausible and consistent with the sources, but **the quantitative form is my inference, not a published result** [UNVERIFIED as a law].

## 3. Modifiers (qualitative ranking with suggested weights)

Weights are on a morale-loss scale where 1.0 = baseline per-minute morale loss at 10% casualties-per-hour. These are engine proposals, not measured values.

**Accelerators (increase loss):**
- Surprise / unexpected fire: x1.5-2.0 for the first 2-3 minutes (Keegan, Holmes).
- Flank or rear threat: x2.0 for flank within 90-degrees of facing; x3.0 for rear (du Picq's "turned flank" effect; standard in US/UK doctrine).
- Seeing neighbours rout: contagion (see section 5).
- Leader casualties (officer/sergeant killed or wounded in last 10 min): x1.3 per lost leader, capped at x2.0.
- Being fired on without being able to reply: x1.4 (unanswered fire; Rowland's degradation factor is the best anchor).
- Artillery bombardment: x1.2 for untrained/conscript, x0.9 for veterans (fear factor, noise, not just casualties).
- Cavalry threat in open terrain, unsupported infantry: x1.5 (historical pattern, Napoleonic squares).
- Night: x1.2 for conscripts, x1.0 for veterans; lower for units in known terrain.
- Fatigue (cumulative exertion, sleep deficit): x1.0 + 0.5 x fatigue (0-1).
- Hunger / thirst / exposure: x1.1 per 24 h without rations (Holmes; WWII logistics literature), weather (rain/cold) x1.1 (low confidence).
- Enemy reputation (unit's perceived ferocity): x1.2 for units with bad rep (Dupuy's CEV and Napoleonic "Guard" reputation).

**Dampeners (decrease loss or accelerate recovery):**
- Primary-group cohesion (unit has been together > 6 months, high NCO retention): cohesion multiplier 0.6-0.8.
- Elite / veterans: 0.7-0.85.
- Leader presence within 100 m and visible: 0.8.
- Reserve behind the line within 300 m: 0.9 (reserves stiffen the line; also the "fresh troops" effect below).
- Rest / out of contact for > 15 min: enables recovery (section 7).

**Quality classes (suggested starting coefficients):**

| Class | Baseline morale | Cohesion | Break threshold | Recovery rate |
|---|---|---|---|---|
| Elite / veteran | 0.90 | 0.85 | 0.25 | high |
| Regular | 0.75 | 0.70 | 0.30 | medium |
| Conscript / militia | 0.60 | 0.45 | 0.40 | low, higher variance |

## 4. Rout dynamics

- **Pursuit causes most casualties in many battles.** Hanson (*The Western Way of War*, 1989) argues this for hoplite battles; Dupuy and others argue it for later periods. Quantitatively, a fleeing unit suffers losses at 2-5x the rate of a holding unit against cavalry or artillery, and 1.5-2x against infantry in pursuit **[estimated, low confidence]**.
- **Flight speed:** a routing unit moves at roughly 1.5-2x normal march speed for the first 2-5 minutes, then falls off as fatigue and disorder accumulate (typical Napoleonic and Civil War accounts). Simulate as an initial burst followed by decay.
- **Surrender:** rate depends on enemy intent and whether the rout is enclosed. Surrender is most probable when (a) the enemy has cut off the routing unit's retreat path, (b) the enemy is in contact and not in a pursuit-mode, and (c) the unit has no leader. Surrender at a rate of 10-30% of routing troops is a reasonable starting range in an enclosed rout **[low confidence]**.
- **Rout spread:** a routing unit adjacent to a friendly unit raises that unit's loss rate; see contagion section.
- **Reserves and fresh troops:** a fresh reserve behind the line halts or slows rout (Waterloo: the reserve cavalry and Prussians' arrival; general accounts of French reserves). Simulate as a stopping effect within 200-300 m.

## 5. Contagion

- Radius: 150-300 m for a company-sized unit in open terrain; shorter (50-100 m) in woods or built-up areas. Contagion decays with distance squared (or linear, in simple form).
- Trigger: neighbour in Routing or Broken state within radius and visible.
- Effect: one-time morale hit of 0.05-0.10 plus a continuing loss rate of 0.02/min while the neighbour is still routing.
- Counter: leader present and visible reduces contagion by 0.5.

## 6. Suppression (modern)

- Suppression is best modelled as a separate scalar, distinct from morale: it reduces the unit's fire rate and accuracy but not its cohesion.
- Going to ground: suppressed units reduce exposure and return-fire rate. Suggested: return-fire multiplier 0.3-0.5 while suppressed, decaying with time and with fire cessation.
- Suppression builds quickly under concentrated fire (artillery or machine guns) and decays at 0.1-0.2/min after the fire stops. Confidence: low; values inferred from modern doctrine and training manuals (verify exact FM numbers before citing).
- A suppressed unit can still break if morale falls below its threshold; suppression alone should not make it rout.

## 7. Rallying

- Recovery requires: out of direct fire (or low fire), leader present, rally point reachable, and time.
- Rally probability per minute (suggested): base 0.02 for Routing, 0.04 for Broken (since broken units are more disorganised but more recent) — tune per class. Multiply by: leader present x2.0; out of contact x2.0; reserve within 300 m x1.3; rally point within 200 m x1.5; under fire x0.3.
- Rallying takes 10-30 minutes to restore to Wavering, and 30-90 minutes to Steady. Veteran units faster; conscripts slower with higher variance.
- Rally points: physically defined; units head there during rout. A unit that reaches a rally point with a leader moves to Rallying.

## 8. Army-level collapse

- Armies do not break from a single unit's rout; they break when a critical fraction of frontline units is broken, typically in a concentrated sector. Dupuy's army-level breakpoints and historical cases (Waterloo's French right after the Guard's repulse) suggest collapse thresholds around 25-40% of frontline units broken within an hour, lower when the army is already exhausted.
- Waterloo: the cry "La Garde recule!" (the Guard is falling back) is traditional but its exact wording and timing are debated (Britannica, https://www.britannica.com/event/Battle-of-Waterloo/Crisis-and-the-French-collapse, describes the French-right rout). Treat the specific quote as legend, but the mechanism (elite failure as a signal to other units) is supported.
- Simulation: army morale is a function of the fraction of frontline units in Routing or Broken, weighted by their combat value, with a delay of 5-10 minutes for information to propagate.

## 9. Simulation parameters

### 9.1 State machine

States: **Steady, Shaken, Wavering, Routing, Rallying, Broken, Surrendered.**

Define morale M in [0,1], cohesion C in [0,1], strength S (men, fractional), suppression P in [0,1], and loss rate L (casualties per minute as fraction of initial strength, over the last 10 min).

Per-minute update (dt = 1 min):

```
dM = -[a1*L_norm + a2*P + a3*flank + a4*rear + a5*contagion + a6*unanswered + a7*fatigue]
     + [b1*C*(1 - M) + b2*leader + b3*reserve + b4*rest]
M = clamp(M + dM*dt, 0, 1)
```

Suggested coefficients (regular-class baseline; scale by class). **None of these numbers has a source**: they are this
note's own suggestions (section 9.3: "Low: all numerical coefficients"). In particular, a1's linear law in the loss
rate is an inference, not a published result (section 2). The sourced data are the cumulative break points in section
2. The engine's values differ: m_loss_k 0.03, not 0.10 (repulse_report.md).

Suggested coefficients (regular-class baseline; scale by class):

- a1 (loss rate): L_norm = L / 0.01, so 1% of strength per minute contributes 0.10 per minute. Use a1 = 0.10, giving a 3%/min loss rate about -0.30 M/min before modifiers. Tune against Clark's 40% over a battle (which implies a much slower average rate).
- a2 (suppression): 0.02 per minute at P = 1.
- a3 (flank): 0.15 while flanked; a4 (rear): 0.30.
- a5 (contagion): contagion term as in section 5.
- a6 (unanswered fire): 0.05 per minute.
- a7 (fatigue): 0.02 per minute at full fatigue.
- b1 (cohesion recovery): 0.02 per minute at C=1.
- b2 (leader present): 0.02 per minute.
- b3 (reserve within 300 m): 0.01 per minute.
- b4 (rest, out of contact): 0.03 per minute.

Cohesion decays with loss rate: dC = -c1*L_norm - c2*leaderLoss + c3*(time in unit and no major change) with c1 = 0.05, c2 = 0.10 per leader lost, c3 = 0.005/min.

**Transitions** (evaluated each minute; hysteresis of 0.03 on all thresholds):

- Steady -> Shaken: M < 0.70 or S loses > 5% in 10 min.
- Shaken -> Wavering: M < 0.50 or C < 0.40.
- Wavering -> Routing: M < threshold_class (0.30 / 0.25 / 0.40 for conscripts) or flanked-and-rear-threat active with M < 0.45.
- Shaken/Wavering -> Steady: M > 0.75 and C > 0.60 for 3 consecutive minutes.
- Routing -> Broken: S < 0.25 * initial strength, or Routing continues > 15 minutes without reaching a rally point.
- Routing -> Surrendered: enclosed (enemy occupies retreat path) and enemy in contact, probability per minute 0.1-0.3.
- Broken -> Rallying: leader present or rally point reached, and P < 0.3.
- Rallying -> Wavering: rally roll succeeds (see below) while under fire.
- Rallying -> Steady: M > 0.6 and C > 0.5 for 10 minutes out of contact.
- Any -> Surrendered: enemy takes control of the unit's position and the unit is Broken with no escape path.

**Rally roll per minute:** p = p_base * product(multipliers) where p_base = 0.02 (Routing) or 0.04 (Broken); leader present x2.0; out of contact x2.0; reserve within 300 m x1.3; rally point within 200 m x1.5; under fire x0.3. Clamp to [0, 0.5].

**Contagion:** radius 200 m open / 80 m close terrain; one-time morale hit 0.07 per routing neighbour in view; continuing 0.02 M/min while the neighbour routs. Leader presence halves the effect.

**Leader effects:** leader presence in 100 m: b2 applied, contagion x0.5. Leader killed or wounded: cohesion drop 0.10, and an immediate morale loss of 0.05. Replacement leader within 10 min restores 50%.

**Casualty rate feed:** L is computed over a sliding 10-minute window. Use L_norm = L/0.01 as above; add a nonlinear amplifier when L > 0.03/min (e.g., multiply a1 by 1.5) to reflect the short-window collapse effect described in section 2. This is an inference, not a published law; make it a tunable parameter.

**Surrender rule:** surrender transitions only from Routing or Broken with a valid enclosure check. Probability 0.1-0.3 per minute while enclosed; set to zero for elite units unless M < 0.1.

### 9.2 Calibration checks

- Clark's dataset (mean 40% losses, 35% of battalions above 40% before break): the model should produce breaks in roughly one-third of battalions above 40% loss over a battle, not at a fixed threshold.
- Rowland's degradation (1/7-1/10 under fire): compare simulated hit rates and suppression times against peacetime vs. combat training; tune the unanswered-fire and suppression terms to reproduce this.
- Waterloo: a sequence where the elite reserve fails and the army's frontline breaks at 25-40% broken units within an hour is the target pattern. Qualitative only.

### 9.3 Uncertainty summary

- High confidence: qualitative mechanisms (flank, rear, leader loss, contagion, cohesion as the major driver).
- Medium: Clark (1954) break data and its distribution.
- Low: all numerical coefficients, rally probabilities, flight speed, surrender rates.
- Unverified: the Rowland and Speight panic paper; the du Picq quote wording; the Waterloo quote; Marshall's percentages (treat as invalid); Grossman's conditioning rates (do not use for coefficients).

## Sources

- Ardant du Picq, *Battle Studies* (Greely & Cotton trans.), Project Gutenberg: https://gutenberg.org/ebooks/7294
- S.L.A. Marshall, *Men Against Fire* (1947), no URL checked.
- Roger Spiller, "S.L.A. Marshall and the Ratio of Fire", RUSI Journal (1988): https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf
- Kelly Jordan (2002) on Marshall: https://www.gwern.net/doc/history/s-l-a-marshall/2002-jordan.pdf
- John Keegan, *The Face of Battle* (1976); retrospective by Michael Taylor: https://acoup.blog/2023/03/31/michael-taylor-on-john-keegans-the-face-of-battle-a-retrospective/
- Richard Holmes, *Acts of War* (1985), no URL checked.
- Dave Grossman, *On Killing* (1995), no URL checked.
- David Rowland, *The Stress of Battle* (2006), and "Assessments of Combat Degradation", RUSI Journal (1986), as summarised by the Dupuy Institute: https://dupuyinstitute.org/tag/david-rowland
- Dorothy Clark (1954) on 43 WWII battalions, and FM 105-5 (1964) breakpoints, as summarised in: https://dupuyinstitute.org/2024/03/26/the-40-rule/ and https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/
- Trevor N. Dupuy, *Numbers, Predictions and War* (1979), *Understanding War* (1987), *Understanding Defeat* (1990), no URLs checked.
- Victor Davis Hanson, *The Western Way of War* (1989), no URL checked.
- F.W. Lanchester, "Aircraft in Warfare" (1916), no URL checked.
- Britannica, "Battle of Waterloo: Crisis and the French collapse": https://www.britannica.com/event/Battle-of-Waterloo/Crisis-and-the-French-collapse

Note on source quality: most online material on Dupuy and Rowland comes from the Dupuy Institute, an advocate for Dupuy's methods, so its characterisations of Rowland are secondhand. Primary texts should be checked before any coefficient is hard-coded.
