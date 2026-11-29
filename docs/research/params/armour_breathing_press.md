# Armour, breathing restriction, and crowd pressing: parameter research

Scope: three questions for the battle simulator's physiology and crowd models.
1. Breathing restriction from armour and closed helmets.
2. Exertion of men pressed in a dense crowd or column.
3. Pace of troops crossing a beaten zone under missile fire.

Research date: 2026-11-29. Sources were fetched directly where open access was available. Search results were used only as pointers, and any figure taken from a secondary page is marked as such.

---

## 1. Breathing restriction in armour and closed helmets

### 1a. Askew, Formenti & Minetti (2011), primary source

Askew, G. N., Formenti, F., & Minetti, A. E. (2011). Limitations imposed by wearing armour on Medieval soldiers' locomotor performance. *Proc. R. Soc. B* 279(1729), 640-644. doi:10.1098/rspb.2011.0816. PMC3248716.

- Subjects: 4 male Royal Armouries fight-interpreters. Height 175 +/- 4 cm, mass 79 +/- 10 kg, age 36 +/- 4.
- Armour: replica mid-to-late 15th-century harness. Mean armour mass 35 +/- 5 kg, which is 44 +/- 3% of body mass, including arming doublet.
- Protocol: treadmill walking 0.5-2.0 m/s and running 1.7-2.0 m/s, armoured and unloaded. Each speed held to steady-state VO2 for at least 1 min.
- Equipment: Cosmed K4b2 breath-by-breath.

Ventilation findings:
- Respiratory frequency and ventilation rose sharply in armour. Frequency was significantly higher than unloaded at fast walking speeds (p < 0.05). Exact values are only in the paper's Figure 4, not the text.
- Tidal volume showed no significant armour effect at any speed (p > 0.3).
- Peak armoured ventilation was similar to values seen in intense exercise, sustained at high frequency with small tidal volumes.
- Authors' interpretation: a limitation of inspiratory capacity, consistent with externally applied thoracic restriction. Armour raises respiratory mechanical work per unit ventilation and lowers respiratory efficiency. They propose impaired breathing as a possible performance limiter. This is a hypothesis, not a measured VO2max effect.

Other quantitative findings (locomotion, which is the main cost of armour):
- Net metabolic cost (Cmet) armoured vs unloaded: walking 2.1-2.3x, running 1.9x (p = 0.009). This exceeds the 1.4x increase in body mass.
- Swing-limb mechanical power up about 63% across walking speeds (p < 0.001), from armour on the lower limbs.
- Illustrative speed limit: at metabolic power 32 ml O2 kg^-1 min^-1, a 38-year-old could sustain 2.7 m/s unloaded but 1.7 m/s armoured.
- Comparison: backpack loads raised Cmet about 70% in walking and 50% in running, so armour is the costlier load.

### 1b. Breathing-restriction literature (indirect, from search)

These are respirator and resistive-load studies, not armour studies. They bound the size of breathing-limitation effects.
- Navy NEDU (2010), air-purifying respirator, n = 31: incremental treadmill time down 14%, endurance run time down 57%. Breathing difficulty was the stop reason for most subjects. (Secondary citation; original not fetched.)
- Dead-space dose-response, treadmill at 80-85% VO2max: each 350 mL of external dead volume gave about 19% less performance time and about 18% less comfort. (Secondary citation.)
- Inspiratory resistance, nine men (CDC-hosted paper): resistive respirator loads reduce maximal work about 10%, citing earlier work. Their own data showed significantly lower maximal power with load.
- Chest wall restriction: I found no direct study of chest compression on VO2max or endurance. A Brunel paper notes that chest-wall restriction raises respiratory motor output. This gap is real.

### 1c. Closed bascinet and visor

- Visor and bascinet sources are museum and popular pages, not peer-reviewed. Claims: visors cut the field of view; closed great helms gave very restricted vision; ventilation holes grew larger and more numerous over time; bascinet shape gave internal breathing room; visors were often lifted for air and vision.
- No quantitative study of visor-closed breathing or vision found. Historical sources for later verification: Claude Blair, *European Armour*; Kelly DeVries on medieval military technology.

### 1d. Recommended model values (breathing)

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Armour metabolic cost multiplier, walking | 2.2x | 2.0-2.4x | Medium | Askew 2011, n = 4 |
| Armour metabolic cost multiplier, running | 1.9x | 1.7-2.0x | Medium | Askew 2011 |
| Effective VO2max reduction from full armour plus closed helm | 10% | 5-15% | Low | Askew breathing inference plus respirator resistance data |
| Effective VO2max reduction from closed visor alone | 3% | 0-6% | Low | Inferred from respirator data |
| Breathing-cost penalty when visor is lifted | 0 | 0 | Low | Assumed |

Notes:
- The 10% figure is a judgement. It is the respirator-resistance number (about 10% maximal work) applied to armour and helm. Askew measured higher ventilation but no VO2max loss, so treat the range as a sensitivity band, not a finding.
- Endurance, not VO2max, is probably the more affected quantity. Respirator endurance losses (up to 57%) are far above the VO2max number, so this should be modelled as a separate fatigue-rate effect if the simulator supports one.

---

## 2. Exertion of men pressed in a dense crowd or column

### 2a. Crowd-crush force figures (Fruin, Hopkins et al.)

Primary values below come from a secondary page (gkstill.com, summarising Fruin 1993 and Hopkins et al. 1993). The original Fruin 1993 volume and Hopkins et al. 1993 were not fetched.

Density thresholds:
- Wikipedia and secondary sources put crush risk around 5 persons/m^2. Other summaries give flow breakdown at 2-3/m^2 and significant risk above about 4/m^2. A figure of 7/m^2 is cited as very dangerous. Sources disagree, so treat these as ranges.

Forces (Fruin 1993 as cited):
- Pushing forces: 3 persons 1370 N (Australian study, combined lean and push); 5 persons 3430 N (simulated panic); bent steel railings imply forces above 4500 N.
- Leaning force, 3 persons: 792 N (NBS). Pushing force, 3 persons: 609 N (NBS).
- Guardrail loading: 30-75% of participant body weight.
- Chest pressure in a stacked pile at 3 m height: 3600-4000 N to the lowest persons (assumes half the upper weight on the chest).

Tolerance and injury (Hopkins et al. 1993, subjective and clinical):
- Tolerable push against a flat bar, men: 623 N (140 lbf), rising to 800 N (180 lbf) when subjects could push back.
- Death estimates: 1112 N sustained 4-6 min (asphyxia); 6227 N for 15 s.
- Chest: about 20% chest compression can break ribs at about 3000 N (Viano & King, as cited on the page).

Mechanics:
- Fruin: forces come from pushing and from the domino effect of leaning. Horizontal loads are dynamic, as people push off each other to gain breathing room.
- Cincinnati concert incident (cited via Fruin): crowd pressure came from both sides, with rear ranks pressing forward against front ranks pushing back.

### 2b. Application to Agincourt (French vanguard)

- Sources: Curry (BBC History Magazine) on funnelling and the inability to raise weapon arms in the crush. GKToday summary on men slipping and being unable to rise under armour and the weight of troops behind. Some sources describe a vanguard of roughly 8,000 men, which I did not verify.
- Keegan's *The Face of Battle* and Anne Curry's scholarly work were not directly checked. Treat the Agincourt crowd claims as qualitative.

### 2c. Recommended model values (crowd pressing)

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Sustained push force, rear-rank man in deep crowd | 200 N | 150-350 N | Medium | NBS 609 N for 3 persons, about 200 N each |
| Push force, men pressed in a crowd of 5+ deep | 300 N | 200-500 N | Low | Fruin 3430 N for 5 persons, divided by 5, with panic loading |
| Added energy cost of pressing (rear ranks) | 15% of walking cost | 10-30% | Low | Judgement. Pushing about 30% of body weight over a sustained period |
| Crush threshold: sustained load causing collapse | 1100 N for 4-6 min | - | Medium | Hopkins et al. 1993 (asphyxia) |
| Density at which crowd fatigue begins | 4/m^2 | 3-5/m^2 | Low | Secondary summaries, Fruin levels of service |

Notes:
- The 15% effort figure is a placeholder, not a measured value. No study found gives energy cost for pushing a crowd. Treat it as a tunable fatigue parameter.
- The forces above are for crowds, not armoured men in combat. Armour adds weight that the Askew data make expensive. Crush loads are much larger than fatigue loads, so model crushing as a separate injury/collapse mechanism.

---

## 3. Pace under fire

### 3a. What sources give

- Period drill rates (Napoleonic British table, via secondary page): pace 30 in (0.76 m). Slow step 75 paces/min, quick step 90, double 150.
  - Slow: 75 x 0.76 m = about 0.95 m/s.
  - Quick: 90 x 0.76 m = about 1.14 m/s.
  - Double: 150 x 0.76 m = about 1.9 m/s.
- Talavera 1809 (Light Division): forced march alternated quick march and double. Men stayed organised but exhausted, with stragglers.
- Skirmish line advancing in the open under fire described as the most dangerous moment (wargaming article, secondary).
- Summerville's *March of Death* (via secondary mirror): under sustained fire a column's stress can lead men to start running. Not verified against the book.
- Agincourt: accounts describe French infantry slowing under arrow fire, with the charge reduced to a stumbling walk through mud and fallen men and horses. Advance to arrow range given as 250-300 yards. Walking pace figures were not found in any source.
- Keegan (*The Face of Battle*) and Muir (*Tactics and the Experience of Battle in the Age of Napoleon*) were not verified. The search did not return their text on pace changes.

### 3b. Recommended model values (pace under fire)

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Cohesive column advancing under fire, speed | 0.95 m/s (slow step) | 0.9-1.15 m/s | Medium | Period drill rates |
| Cohesive column, quickened advance under fire | 1.14 m/s (quick step) | up to 1.3 m/s | Low | Drill rate, Talavera anecdote |
| Disordered or crowded men under arrow fire | 0.5 m/s (stumbling walk) | 0.3-0.7 m/s | Low | Agincourt accounts, qualitative |
| Double-time under fire | 1.9 m/s | not recommended as sustained | Low | Drill rate, short bursts only |
| Effort level when advancing under fire | 1.2x normal walking effort | 1.1-1.5x | Low | Judgement based on Askew Cmet and stress-running anecdote |

Notes:
- The simulator should not default to a quick or double advance under fire. The evidence supports slowing when the formation is crowded or disordered. Quickening is a short-duration exception, not the norm.
- The effort multiplier is a judgement. Askew gives armoured walking speed limits, which are a better anchor for armoured men than the drill rates.

---

## Summary of confidence

- Askew 2011 is the strongest source (open access, measured data), but n = 4 and it gives no direct VO2max figure.
- Crowd force data are secondary summaries of Fruin and Hopkins. Use with care.
- Pace under fire has the weakest evidence. Drill rates are solid. The behaviour under fire is anecdotal.

## Items to verify before use

1. Original Fruin (1993), *Engineering for Crowd Safety* / *The Causes and Prevention of Crowd Disasters*, for crowd forces and density thresholds.
2. Hopkins, Poutney, Hayes & Sheppard (1993), "Crowd Pressure Monitoring".
3. Askew 2011 Figure 4 for exact ventilation values.
4. Keegan (1976), *The Face of Battle*, Agincourt chapter, for any advance-pace description.
5. Muir (1998), *Tactics and the Experience of Battle in the Age of Napoleon*, for pace and marching under fire.
6. Gesta Henrici Quinti and Monstrelet for Agincourt advance details.
7. Any study of chest-wall restriction and VO2max (none found).

## Sources

- Askew, Formenti & Minetti 2011, *Proc. R. Soc. B*. https://pmc.ncbi.nlm.nih.gov/articles/PMC3248716/ (doi:10.1098/rspb.2011.0816)
- Crowd force and pressure figures (secondary): https://gkstill.com/CV/Modelling/CrowdCollapse.html
- Crowd pressure density summaries (secondary): https://gkstill.com/CV/Modelling/Pressure.html ; https://en.wikipedia.org/wiki/Crowd_crush
- Respirator and dead-space studies (secondary search results): https://apps.dtic.mil/sti/pdfs/AD1000606.pdf ; https://bura.brunel.ac.uk/bitstream/2438/33957/2/FullText.pdf
- Agincourt crowding (secondary): https://www.nationalarchives.gov.uk/agincourt/campaign-and-battle/ ; https://www.pressreader.com/uk/bbc-history-magazine/20150910/283356176034953
- Napoleonic drill rates (secondary): https://www.armyheritage.org/wp-content/uploads/ref-bibs/subjects/Marching/Marching%20Rates.pdf
- Bascinet and visor (secondary): https://en.wikipedia.org/wiki/Visor_(armor) ; https://myarmoury.com/feature_spot_bascinet.html
