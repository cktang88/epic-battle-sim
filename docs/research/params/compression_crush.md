# Compression and crush: pressed bodies, weapon use, and kill rates

Research note for the battle simulator. Scope: what happens to a body of soldiers pressed on several sides (Cannae, Carrhae, Adrianople, Agincourt, Towton), how many can still fight, and how fast they die. Output is a recommended model with ranges and confidence.

Status: web-search budget used (8 searches, plus direct fetches). Items marked **[verified]** were read in a fetched or search-returned primary text. Items marked **[secondary]** come from a summary or a popular source and need checking against the original. Items marked **[assumption]** are my modelling choices, not sourced.

---

## 1. Primary-text findings

### Cannae (216 BC)

- **Polybius 3.116 [verified, Paton via Fordham]:** As the Roman mass is enveloped, "the circle becoming more and more contracted, they at last were all killed on the field." Polybius describes the Romans fighting "no longer in line, yet singly, or in maniples" as the ring tightens. He does not, in the passages checked, say the Romans were so packed they could not use their weapons.
- **Polybius 3.117 [verified, Paton via Fordham]:** "all the rest died nobly, to the number of seventy thousand"; "only about three thousand perhaps escaped to the towns of the surrounding district." Hannibal's losses: 4,000 Celts, 1,500 Iberians and Libyans, about 200 horse.
- **Livy 22.47 [verified, Roberts translation, yorku.ca]:** The Roman cavalry fight is described as "till at last the horses were standing in a closely pressed mass." The infantry were "not only ... hemmed in on all sides, but wearied with the previous fighting."
- **Livy 22.49 [verified, Roberts translation, yorku.ca]:** "men preferred to die where they stood rather than flee." Total dead: "45,500 infantry, 2700 cavalry - almost an equal proportion of Romans and allies."

**Correction to the premise.** The phrase "pressed so tightly they could not use their weapons" is not in Polybius 3.116-117 or in the Livy 22.47-49 text I could read. The closest match I found was a Perseids/Roberts snippet labelled 9.23.16-17, which is a different passage and cannot be used as Cannae evidence. The crush-immobility mechanism at Cannae is therefore an inference from the encirclement and the "closely pressed mass" wording, not a direct statement. Livy 22.49 gives the "died where they stood" image, which supports the physical picture.

Gaps: Polybius 3.115 and the full text of Livy 22.47-49 were not reached (the Perseus Polybius page truncated, and the Livy URL returned 404 or was cut off). Daly's and Sabin's analyses were not found in this session.

### Adrianople (378 AD)

- **Ammianus 31.13 [verified via search-returned translations; Rolfe on cts.perseids.org, Yonge on Fordham; not read as full fetched text]:** Rolfe: "their companies were so crowded together that hardly anyone could pull out his sword or draw back his arm." Yonge: "The companies and regiments were shoved together so closely that a soldier could scarcely draw his sword, or even withdraw his hand after he had once stretched it out." Yonge also: "They were so closely packed that it became impossible for us to escape by forcing a path through them."
- The Gothic cavalry strike is described as the moment the line broke. The compression is the reason the Roman infantry could not retreat or fight back, and it is an explicit, primary statement in the source. This is the strongest primary support in the set.

Latin text was not checked. The two English versions differ in detail.

### Carrhae (53 BC)

Not researched in this pass. Plutarch's *Crassus* and Dio 40.21-27 (Parthian lancers, the Roman square and the encirclement by cataphracts and mounted archers) are the sources to check next. Carrhae is a case of a formed square being **surrounded and shot into**, not pressed by its own mass. It is a different mechanism (static encirclement under missile fire) and should be modelled separately from the crush.

### Agincourt (1415), French front ranks

- **Jehan de Wavrin, via Rallypoint [secondary]:** the French men-at-arms were so packed "they could barely lift their arms," then fell under the arrows. Source is a popular summary. Check against Hardy's translation of Wavrin.
- **National Archives (agincourt campaign pages) [secondary]:** many French men-at-arms fell as they advanced on foot, "pressed forward by eager soldiers behind them."
- **Monstrelet (Gutenberg vol. 4) [not read]:** the longest list of named dead (273 individuals) comes from Monstrelet, per Southampton material. Use this for named-casualty checks, not for the crush mechanism.
- Suffocation in armour in the press is an inference by modern writers, not a contemporary claim, per the sources I could see.

### Towton (1461)

- The "bridge of bodies" over Cock Beck is a **legend** [secondary, National Archives report on Towton as cited in search]. The contemporary figure is 28,000 dead (contested). Edward Hall (1548) is the source of much of the popular narrative.
- Drowning and suffocation at the river (men sliding down the banks and drowning in armour; the Cock "filled up" with bodies) is in several local and popular sources [secondary]. No primary 15th-century source describing the crush was found.
- Treat the Towton crush as **real but not quantifiable from sources**. Use it as a qualitative flight-crush case only.

---

## 2. Crowd-crush biomechanics

### Density thresholds

- **Fruin 2002, as summarised in Wikipedia [secondary]:** risk of crush above about **5 persons/m²**.
- **Fruin 1993, as quoted by Grunge [secondary]:** at about **7 persons/m²** the crowd becomes "almost a fluid mass."
- These two figures are not reconciled in my sources. Check Fruin's own text before relying on either.

### Mechanism and tolerance

- Fruin's claim that compressive asphyxia accounts for "virtually all" crowd deaths, rather than trampling [secondary, via Still's pages and a 2017 paper citing Fruin].
- **Kroll, Still, Neuman, Graham, Griffin (2017), *Medicine, Science and the Law*, "Acute forces required for fatal compression asphyxia" [verified as a citation; full text not read]:** modelled bilateral fracture of six adjacent ribs as flail chest, with a dynamic force of about **4,050 N** from short-term compression (per the repository PDF snippet). Historical comparisons are in the paper.
- A 2017 paper citing Fruin's review gives a fatal threshold of about **1,500 N**. This is a different measure (sustained or pressure force) and is **not** directly comparable with the 4,050 N figure.
- UBC wiki chapter on compressive asphyxia [secondary]: tolerance to compression about **162 N** for young women and **242 N** for middle-aged men. The source does not specify the loading condition, and it conflicts in scale with the 1,500 N figure. Treat the lower values as an unresolved range.
- Still [secondary, NPR quote]: about 30 s to loss of consciousness and about 6 min into compressive/restrictive asphyxia, in a dense crush. Use as an order-of-magnitude timescale.
- Still's pages also report bent steel railings as evidence of loads above 4,500 N in crushes [secondary].

### What this means for weapon use

No source I found gives a quantitative table of "fraction of men who can raise arms vs density." This has to be modelled. What the sources do support:

- At 5+/m² the body is incompressible-to-motion: people cannot move their own limbs independently and cannot generate the thrust needed for a weapon blow.
- Compression deaths happen **without any enemy contact**. They are a separate kill channel from combat.
- Arms are restricted before the chest is. Men on the front rank can often still strike; men in the mass cannot.

---

## 3. Kill-rate arithmetic (Cannae)

All numbers below are arithmetic on the sourced figures plus stated assumptions.

**Dead.** Livy 22.49: 45,500 infantry + 2,700 cavalry = **48,200**. Polybius 3.117: **70,000** Romans. Use 48,200 as the low end, 70,000 as the high end.

**Duration of the crush phase.** The decisive encirclement at Cannae is generally placed in the afternoon. Assumption [assumption]: the crush-and-kill phase lasted **60-180 min**, central estimate 120 min.

**Death rate.**
- 48,200 / 120 min = **~400 deaths/min** (range 48,200/180 = 268 to 48,200/60 = 803).
- With Polybius' 70,000: 70,000/120 = ~580/min (range ~390 to ~1,170).

**Attackers engaged at once.** Hannibal's line was roughly 40-50k infantry plus ~10k cavalry [assumption, from the figures commonly cited in Livy and Polybius; not re-checked here]. Only the perimeter can strike. Assumption: **5,000-15,000 attackers** actively engaged at any moment.

**Deaths per attacker per minute (observed-implied).**
- 400 / 10,000 = **0.04 kills/min per attacker** (range 268/15,000 = 0.018 to 803/5,000 = 0.16).
- Equivalently, one kill every ~6 to ~55 minutes per attacker, central ~25 min.

**Unopposed kill speed (upper bound on attacker rate).** A trained man killing a pinned, unarmed target takes perhaps 5-10 s per kill: ~6-12 kills/min. At 400 deaths/min, only **~35-70 men working full-time** would be needed. Observed engagement (10,000 attackers) is therefore far above what killing speed requires.

**Interpretation.** The rate of killing at Cannae was not limited by how fast the attackers could kill. It was limited by how many attackers could reach the mass and by fatigue, and it was also limited by compression deaths, which happen without attackers. Modelling the crush as "the attacker kills faster" would be wrong. The model should cap kill rate by perimeter contact and by the fraction of the mass that is still defending.

Caveat: these are order-of-magnitude figures. Attacker numbers and the duration are the weakest inputs. A 2x change in either moves the per-attacker rate by 2x.

---

## 4. Recommended model

### Core quantity

Let a body of N men be pressed on k sides (k = 0 open, 1 flank or rear, 2 wings or front and rear, 3-4 encirclement or square with mass). Let ρ be the local packing density (persons/m²).

Define **f(ρ, k)** = fraction of the body able to deliver or defend against a blow (weapon use, raising arms).

### Proposed f(ρ) [assumption; no direct source]

| Density ρ (persons/m²) | Fraction able to fight f | Confidence |
|---|---|---|
| < 2 | 0.9-1.0 | moderate (normal fighting order) |
| 2-4 | 0.5-0.8 | low-moderate (arms raisable, thrust limited) |
| 4-6 | 0.2-0.4 | low (front rank only) |
| ≥ 5-7 | 0.05-0.15 | low-moderate (consistent with Fruin's crush threshold and "fluid mass" language; no direct arm-use data) |

Use Fruin's 5/m² as the crush onset and 7/m² as the fluid limit. The Agincourt wording ("barely lift their arms") and Ammianus ("could scarcely draw his sword") both fit the 4-7/m² band.

### Casualty multiplier

Assume kill rate per attacker against a passive target is unchanged; the defender's kill-back scales with f. The casualty ratio of a pressed body against an open-order body is:

**M(ρ, k) ≈ 1 / f(ρ)**, applied to the defender's loss rate, with k setting how many attackers can engage at once (perimeter factor).

| Pressed on | Typical ρ | f | M (casualty multiplier vs open order) | Confidence |
|---|---|---|---|---|
| k = 0 | <2 | 0.9-1.0 | 1.0-1.1 | moderate |
| k = 1 (flank) | 2-4 | 0.5-0.8 | 1.3-2.0 | low-moderate |
| k = 2 (front and rear) | 4-6 | 0.2-0.4 | 2.5-5 | low |
| k ≥ 3 (encirclement) | ≥5-7 | 0.05-0.15 | 7-20 | low |

The k ≥ 3 upper bound is poorly constrained. Cannae's ~400 deaths/min implies a large multiplier, but the attacker-count assumptions dominate the result.

Add a **separate compression-death channel** for bodies at ρ ≥ 5/m² with no enemy contact: roughly 30 s to unconsciousness and ~6 min to asphyxia in a dense crush (Still, secondary). Use this for deaths in the mass during routs and crowd-crush events, not for battlefield melee.

### Simulator implementation sketch

1. Each unit carries a local density estimate ρ from its frontage, depth, and whether it is in a dense mass.
2. f(ρ) scales the unit's effective melee and return-fire output.
3. The number of attackers that can engage a unit = perimeter contact (sides exposed x frontage / 1 m per attacker).
4. Passive-target kill speed: 5-10 s per kill per attacker, capped by perimeter contact and by a fatigue term.
5. Optional: at ρ ≥ 5/m², apply a compression-death rate with a time constant of about 6 min.

---

## 5. Confidence and open items

**High confidence (sourced, primary text):**
- Livy 22.49 total dead (45,500 infantry, 2,700 cavalry) and the "died where they stood" image.
- Polybius 3.117 (70,000 dead; 3,000 escaped).
- Ammianus 31.13 crowding (Adrianople); the strongest primary support for "could not draw sword or arm."

**Medium confidence (secondary, consistent across sources):**
- Fruin's 5/m² crush onset.
- Kroll et al. 2017 flail-chest force (~4,050 N); the 1,500 N fatal threshold conflicts in scale and needs reading.
- Still's ~30 s / ~6 min timescales.

**Low confidence / unverified:**
- Fraction able to fight at each density (the whole f(ρ) table is my assumption).
- Cannae attacker counts and the crush duration (60-180 min) — the largest source of error.
- Agincourt (Wavrin, Monstrelet) wording: secondary summaries only.
- Towton: legend, no primary crush source.
- Carrhae: not researched.
- The 162/242 N tolerance figures: source does not state loading condition.

**Not done:** Polybius 3.115 and full Livy 22.47-49 text; Daly and Sabin on Cannae; Keegan on crush; Kroll et al. full text (thoracic methodology and historical cases); Fruin's original 2002 and 1993 texts; Monstrelet and Wavrin Agincourt passages; Carrhae (Plutarch *Crassus*, Dio 40).

### Suggested next steps

1. Read Kroll et al. 2017 full text for loading conditions and the historical comparison table.
2. Fetch Livy 22.47-49 in Latin (Perseus) or a stable translation to confirm the "closely pressed mass" wording.
3. Fetch Monstrelet vol. 4 and Hardy's Wavrin for the Agincourt press passages.
4. Check Fruin 2002 for the 5/m² source and whether it supports the 7/m² "fluid" figure.

---

## Sources

- Polybius 3.116-117, Paton translation (Fordham Sourcebook): https://sourcebooks.web.fordham.edu/ancient/polybius-cannae.asp
- Livy 22.47-49, Roberts translation (York University, Livy Book 22): https://www.yorku.ca/pswarney/Texts/livy-22.htm
- Ammianus 31.13, Rolfe (Perseus/Perseids): https://cts.perseids.org/read/latinLit/stoa0023/stoa001/perseus-eng2/31.13.1-31.13.19 (fetch returned a 502; content seen only in search snippets)
- Ammianus 31.13, Yonge (Fordham): https://sourcebooks.web.fordham.edu/Halsall/source/378adrianople.asp
- Kroll et al. 2017, Acute forces required for fatal compression asphyxia (PubMed): https://pubmed.ncbi.nlm.nih.gov/28372525/ (abstract not retrieved; redirect to repository: https://repository.mmu.ac.uk/articles/journal_contribution/Acute_forces_required_for_datal_compression_asphyxia_A_biomechanical_model_and_historal_comparisons/32499069)
- Crowd crush overview and density thresholds: https://en.wikipedia.com/wiki/Crowd_crush (secondary, via search)
- Still, pressure modelling page: https://gkstill.com/CV/Modelling/Pressure.html (fetch returned no content; search snippet only)
- UBC wiki, Compressive Asphyxiation: https://wiki.ubc.ca/Documentation:FIB_book/Compressive_Asphyxiation:_The_Dynamics_and_Consequences_of_Large_Crowds (secondary, via search)
- Goldsworthy on Cannae packing (126,000 men and 16,000 horses in a few km²), via book review: https://www.nyjournalofbooks.com/book-review/cannae-hannibals (secondary)
- Wavrin on Agincourt, via Rallypoint: https://www.rallypoint.com/shared-links/the-battle-of-agincourt-1415 (secondary)
- National Archives, Agincourt campaign and battle: https://www.nationalarchives.gov.uk/agincourt/campaign-and-battle/ (secondary)
- Towton, National Archives report: https://cdn.nationalarchives.gov.uk/documents/towton.pdf (secondary)
- Towton, Genuki: https://www.genuki.org.uk/big/eng/YKS/WRY/Saxton/TowtonHistory (secondary)
