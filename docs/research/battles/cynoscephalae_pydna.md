# Cynoscephalae (197 BC) and Pydna (168 BC): Legion vs Phalanx Validation Research

Purpose: validation checkpoints for the epic-battle-sim phalanx and legion models.
Confidence labels: **[A]** attested in ancient text and consistent across secondary sources; **[B]** attested but contested or single-source; **[C]** reconstructed or estimated by this document, not in any ancient source.

---

## Part 1: Cynoscephalae, 197 BC (Flamininus vs Philip V)

### 1.1 Sources and reliability

| Source | Coverage | Reliability notes |
|---|---|---|
| Polybius 18.18-27 | Battle narrative, primary | Best source. Polybius was a near-contemporary and interviewed participants. Formation and terrain detail is strong. |
| Polybius 18.28-32 | Digression: maniple vs phalanx | Argumentative, not neutral. Written to justify the Roman system. Mechanical claims (phalanx immobile once disordered, legion flexible) are the core of the model question. |
| Livy 33.3-10 | Battle narrative, derived from Polybius and annalists | Dramatizes. Reports that phalangites dropped sarissas for swords. This conflicts with Polybius and Plutarch and is treated as **[B]**. |
| Plutarch, *Flamininus* 7-8 | Brief summary | Late and derivative. Use only to cross-check Polybius. |
| Modern: Hammond (1988, *JRS*/Cambridge work on Macedonian army), Errington (1989, *Philip V* / Macedonian history), Taylor, Sekunda (Macedonian army studies) | Reconstruction of formations and terrain | Useful for organisation and sarissa length. Disagreement persists on depth and the position of the Roman tribune's flank attack. |

Key links:
- Britannica: https://www.britannica.com/print/article/148467
- Livius.org: https://livius.org/battle/cynoscephalae-197-bce
- Historyofwar.org (Polybius figures): https://www.historyofwar.org/articles/battles_cynoscephalae_197.html
- Fordham Sourcebook, Polybius 18.28-32 (full English text of the digression): https://sourcebooks.web.fordham.edu/ancient/polybius-maniple.asp

### 1.2 Order of battle

| Element | Flamininus (Rome + allies) | Philip V (Macedon) |
|---|---|---|
| Total infantry | ~26,000 **[A]** (Britannica; Livy 33.4-8 consistent) | ~25,000-25,500 **[B]** (Livy); similar scale per Polybius |
| Heavy infantry core | Roman legions (2 legions, consular) with allies | ~16,000 phalangites **[A]** (Britannica) |
| Cavalry | ~2,000 **[B]**, including Aetolian horse on the Roman side | ~2,000 **[B]** |
| Greek allies | ~8,000 Greek allied troops **[A]** (Britannica) | Light troops and Thracian/Illyrian auxiliaries **[B]** |
| Elephants | **[B / unverified]**. The brief says Romans had elephants. Neither search result confirmed this. Check Livy 33.8 and Polybius 18.21 before using in sim. | Not confirmed in the sources consulted |

Quality notes:
- Macedonian phalangites: 16 files deep in standard order **[B]**. Philip's right wing doubled to ~32 ranks on the ridge (Polybius 18.21-25) **[B]**. Sarissa length in the 14-16 cubit range (~6-7 m) **[B]**.
- Roman legionaries: manipular order, three lines (hastati, principes, triarii), with velites **[A]**.

### 1.3 Terrain (metres)

Polybius describes the ridge as "rough, precipitous and of considerable height" **[A]** (quoted via historyofwar.org). Exact heights are not given in any source consulted.

- Ridge: **[C]** estimated 300-450 m above the surrounding plain, with steep northern and western faces.
- Fog: Polybius and Livy describe a morning fog that hid the two armies from each other **[A]**.
- Philip's right wing (phalanx) occupied the high ground, with the left still deploying in column over broken ground to the east **[A]**. Length of broken ground: **[C]** ~1,000-1,500 m.
- Roman left was pushed back on the lower slopes **[A]**.

Terrain claim to flag: the brief states the phalanx's right was on high ground. Polybius supports this. Livy's version reverses some positions. Use Polybius.

### 1.4 Timeline (phase by phase)

Durations marked [C] are reconstructed. Sources give sequence, not clock times.

| Phase | Event | Duration | Confidence |
|---|---|---|---|
| P0 | Fog. Armies cannot see each other. Both sides march toward contact. | ~1-2 h (fog lifts late morning) | [A] sequence, [C] duration |
| P1 | Skirmish on the ridge. Roman and Macedonian advance parties collide. Philip sends his right to hold the high ground. | ~30-60 min | [A] sequence, [C] duration |
| P2 | Philip's right phalanx, doubled in depth, charges downhill and drives in the Roman left. | ~20-30 min | [A] |
| P3 | Roman right (with the allied and cavalry wing) attacks Macedonian left, which is still in column over broken ground. The left is routed. | ~20-40 min | [A] sequence |
| P4 | An unnamed Roman tribune takes ~20 maniples (~2,400-3,000 men, [C]) and attacks the victorious Macedonian right from the rear. | ~15-30 min | [A] (Polybius); number of maniples [B] |
| P5 | Phalangites in the rear of the right raise sarissas, signalling surrender. Roman troops kill them. | ~10-20 min | [B] (Polybius implies surrender; Livy differs) |
| P6 | Rout. Macedonian casualties: ~8,000 dead, ~5,000 captured. | Final ~1 h | [A] casualties (see 1.5) |

Total battle duration estimate: **[C] 3-5 hours** from first contact to rout.

### 1.5 Casualties

| Side | Claimed | Estimated band | Notes |
|---|---|---|---|
| Macedonia | ~8,000 dead, ~5,000 captured (Polybius 18.27; Livy 33.10) | 7,000-9,000 dead; 3,000-6,000 captured | Both sources agree on dead. Captured figure varies. |
| Rome | ~700 dead (Polybius, Livy) | 500-900 | Low. Consistent with armies that retained cohesion after the rout. |

Historyofwar.org gives the Polybius figures: https://www.historyofwar.org/articles/battles_cynoscephalae_197.html

### 1.6 Key mechanics (for the sim)

1. **Frontal invincibility of an intact sarissa phalanx.** A correctly ordered phalanx, facing a front, is near-invulnerable to direct frontal legion attack. This is Polybius's claim and it is the mechanic the sim must reproduce.
2. **Total vulnerability once gaps, flank, or rear are exposed.** Once the formation is disordered (by terrain, by doubling, or by a second unit's attack), it cannot turn quickly. Polybius 18.28-32 says this directly.
3. **Terrain-driven gaps.** The left wing in column over broken ground could not deploy. Model gaps as a function of ground roughness and formation state.
4. **Unit-level initiative.** The Roman tribune's flank attack is an example of manipular flexibility. Model as a discrete decision by a subunit commander, not a scripted event.
5. **Doubling depth.** Philip's doubled right is a deliberate choice that increases shock and reduces frontage. Expect higher momentum, lower width.
6. **Fog.** Reduces information and delays contact. Model as a visibility penalty on the first 1-2 hours.
7. **Elephants vs unformed column.** Unverified on the Roman side. If included, elephants should be effective against a column, not a phalanx front. Mark as optional until verified.
8. **Sarissa raised = surrender.** This is **[B]**. Polybius implies it. Livy says the phalangites dropped their sarissas and fought with swords, which contradicts it. Do not hardcode surrender behaviour from a raised sarissa. Model surrender as a rout-state transition based on morale and encirclement.

---

## Part 2: Pydna, 168 BC (Aemilius Paullus vs Perseus)

### 2.1 Sources and reliability

| Source | Coverage | Reliability notes |
|---|---|---|
| Polybius | Original narrative of Pydna | **Lost** for the battle itself. The GRBS article notes this. |
| Livy 44.35-44 | Main narrative | Substantial lacuna in the battle account (GRBS article). Casualty numbers follow annalistic conventions. |
| Plutarch, *Aemilius Paullus* 16-22 | Full narrative (survives complete) | Derived from Livy and Polybius. Dramatic detail: the loose horse, the Paelignians, Paullus's reaction. |
| Modern: Walbank (commentary on Polybius), Hammond, Errington, Sekunda | Reconstruction | Disagree on the exact location of the Elpeus and Leukos and on phalanx depth. |

Key links:
- Wikipedia: https://en.wikipedia.org/wiki/Battle_of_Pydna
- Livius.org: https://www.livius.org/articles/battle/pydna-168-bce/
- GRBS article on Livy/Plutarch sources (Johstono and Taylor): https://grbs.library.duke.edu/index.php/grbs/article/download/16636/7487/21895
- Warfare History Network, Tim Miller: https://warfarehistorynetwork.com/article/battle-of-pydna-roman-army-pluck/

### 2.2 Order of battle

| Element | Aemilius Paullus (Rome) | Perseus (Macedon) |
|---|---|---|
| Total infantry | ~21,000 legionaries plus ~15,000 allies **[B]** (Livy 44.41 range) | ~39,000 **[B]** (Livy); Plutarch consistent in range |
| Cavalry | Roman and allied cavalry, smaller than Macedonian **[B]** | ~4,000 **[B]**. **Never engaged** (Livy, Plutarch). |
| Heavy core | Legions with maniples | Phalanx, ~16 files deep **[B]**. Agema (royal guard, ~3,000) **[A]** (Wikipedia, Livy). |
| Elite infantry | | Chalkaspides and leukaspides (bronze and silver shields) **[B]** |
| Thracians | Not present | Thracian auxiliaries **[B]** |
| Elephants | **Not confirmed** | **Not confirmed**. The brief lists elephants for Perseus. No source consulted confirmed this. Treat as unverified. |

Estimated total: **[C] 38,000-44,000 Macedonian**, **[C] 35,000-40,000 Roman and allied**.

### 2.3 Terrain (metres)

- Pydna plain: **[C]** flat to gently rising ground, with a rising slope toward the Macedonian position.
- Watercourses: the Elpeus and the Leukos (Livy's spelling is Leucus). Their courses are **contested**. Some reconstructions put the Macedonian left near the Elpeus with the Leukos as a broken ground feature **[B]**.
- Broken ground: stones, scrub, and irrigation/drainage channels caused gaps in the phalanx as it advanced **[A]** (Plutarch, Livy). Width and exact location: **[C]** 200-400 m of broken ground between the phalanx's centre and its left.
- The phalanx advance over this ground produced **gaps** that Roman swordsmen used to infiltrate **[A]**.

### 2.4 Timeline (phase by phase)

| Phase | Event | Duration | Confidence |
|---|---|---|---|
| P0 | Late-afternoon approach. Paullus delays the start. | ~1 h | [C] |
| P1 | Skirmish over a loose horse. A horse breaks loose from a Roman baggage or cavalry line and runs into the Macedonian lines. Skirmishers engage. This escalates into general action. | ~10-20 min | [A] (Plutarch 18-19, Livy 44.40) |
| P2 | Phalanx advance. Macedonian phalanx moves forward. The advance appals Paullus. | ~15-20 min | [A] |
| P3 | Paelignian (Italian allied) infantry charge into the sarissas and are impaled. Losses are heavy. | ~10 min | [A] (Plutarch, Livy) |
| P4 | Phalanx gaps open on uneven ground. Roman legionaries infiltrate with swords. | ~20-30 min | [A] sequence, [C] duration |
| P5 | Phalanx collapses. Roman swordsmen fight into the formation. | ~30-60 min | [A] (Plutarch: about an hour) |
| P6 | Perseus flees. Rout. | Final | [A] |

Total: **[C] roughly 2-3 hours** from first contact to rout. Plutarch's "about an hour" refers to the phalanx collapse, not total battle.

### 2.5 Casualties

| Side | Claimed | Estimated band | Notes |
|---|---|---|---|
| Macedonia | ~20,000 dead, ~11,000 captured (Livy, via Wikipedia summary) | 20,000-25,000 dead; ~11,000 captured | Livy reports up to 20,000 dead across sources. Lacuna makes this uncertain. |
| Rome | ~100 dead (Weapons and Warfare summary) | 80-100 dead; few hundred wounded | Plutarch gives a similar figure. Primary-source confirmation not found in search results. |

Important: the Roman loss figure is not verified against Livy's text in this research. Confirm before using as a hard checkpoint.

### 2.6 Key mechanics (for the sim)

1. **Frontal invincibility of an intact phalanx.** Holds only while ordered.
2. **Terrain-driven gaps.** Uneven ground breaks the phalanx's alignment. Model as a per-segment cohesion loss on broken ground.
3. **Unit-level infiltration.** Roman swordsmen enter gaps. Model as a probabilistic penetration rate that scales with gap count.
4. **Psychological effect.** The phalanx's advance frightened Paullus, per Plutarch. This is an anecdote, not a mechanic. Do not model it as a sim input.
5. **Cavalry never engaged.** Macedonian cavalry (~4,000) did not decide the battle. The sim must allow cavalry to be inactive and still produce a valid outcome.
6. **Perseus's flight.** The commander's departure triggers collapse. Model as a command-cohesion failure.

---

## Part 3: Validation checkpoints

Each checkpoint has a measurable assertion and a time window. Tolerances reflect source uncertainty.

### Cynoscephalae

| ID | Assertion | Window | Source tolerance |
|---|---|---|---|
| C-1 | Roman army strength is 25,000-27,000 infantry at start. | t=0 | ±5% |
| C-2 | Macedonian army strength is 24,000-26,500 infantry at start, with ~16,000 phalangites. | t=0 | ±5% |
| C-3 | Fog reduces contact visibility to under 200 m for the first 60-120 min. | t=0-120 min | Duration [C] |
| C-4 | Macedonian right wing occupies high ground (elevation gain of 100+ m over Roman left). | Setup | [A] qualitative |
| C-5 | Macedonian right doubles depth (to ~32 ranks) before charge. | Pre-charge, t≈60-90 min | [B] |
| C-6 | Macedonian left is still in column over broken ground when the Roman right attacks. | t≈90-150 min | [A] sequence |
| C-7 | Roman tribune's flank attack with ~20 maniples (~2,400-3,000 men) hits Macedonian right rear. | t≈150-210 min | Maniple count [B] |
| C-8 | Macedonian casualties at end: 7,000-9,000 dead; 3,000-6,000 captured. | Final | [A] dead, [B] captured |
| C-9 | Roman casualties at end: 500-900. | Final | [A] |
| C-10 | Total battle duration 3-5 hours. | Full run | [C] |

### Pydna

| ID | Assertion | Window | Source tolerance |
|---|---|---|---|
| P-1 | Roman army 35,000-40,000 total; Macedonian 38,000-44,000 total. | t=0 | ±10% |
| P-2 | Macedonian cavalry (~4,000) is never engaged. | Full run | [A] |
| P-3 | Skirmish over a loose horse starts general action within 10-20 min. | t≈0-30 min | [A] sequence |
| P-4 | Paelignian charge into sarissas produces heavy losses (order of hundreds). | t≈30-45 min | [A] qualitative |
| P-5 | Phalanx gaps open on broken ground (200-400 m wide zone). | t≈45-75 min | [C] width |
| P-6 | Phalanx collapse completes within ~60 min of gap formation. | t≈75-135 min | [A] Plutarch |
| P-7 | Macedonian dead 20,000-25,000; captured ~11,000. | Final | [B] |
| P-8 | Roman dead 80-100. | Final | [B] |
| P-9 | Perseus leaves the field before final collapse. | Final | [A] |

### Cross-battle rules

- X-1: An intact phalanx front has a casualty rate under 1/3 that of an equal legion front in the first 60 min of frontal contact. Basis: Polybius 18.28-32 argument, [B] quantified.
- X-2: Once a phalanx gap exceeds 1 file width, the infiltrated sector's casualty rate rises by 3x or more. [C] estimate, to calibrate.
- X-3: Commanders who depart the field produce collapse within 30 min. Basis: Pydna Perseus flight [A].

---

## Part 4: Open questions

1. Elephants at Cynoscephalae (Roman side) and at Pydna (Macedonian side): verify in Livy 33.8, Polybius 18.21, and Livy 44.41.
2. Exact sarissa length and phalanx depth at each battle. Sources give ranges only.
3. Location and width of the Elpeus and Leukos in relation to the phalanx. The GRBS article and Livius.org give partial figures.
4. Whether Livy's "drop the sarissa" account at Cynoscephalae should be preferred. Polybius and Plutarch disagree. Treat as [B] until resolved.
5. Roman casualties at Pydna (~100). Find the Livy 44.42 wording before hard-coding.

## Part 5: Source list

- Britannica, Cynoscephalae: https://www.britannica.com/print/article/148467
- Britannica, Pydna: https://www.britannica.com/event/Battle-of-Pydna
- Livius.org, Cynoscephalae: https://livius.org/battle/cynoscephalae-197-bce
- Livius.org, Pydna: https://livius.org/battle/pydna-168-bce
- Wikipedia, Pydna: https://en.wikipedia.org/wiki/Battle_of_Pydna
- Historyofwar.org, Cynoscephalae: https://www.historyofwar.org/articles/battles_cynoscephalae_197.html
- The Collector, Cynoscephalae: https://www.thecollector.com/battle-of-cynoscephalae/
- Fordham Sourcebook, Polybius 18.28-32: https://sourcebooks.web.fordham.edu/ancient/polybius-maniple.asp
- GRBS (Duke), Livy and Plutarch on Pydna: https://grbs.library.duke.edu/index.php/grbs/article/download/16636/7487/21895
- Warfare History Network, Pydna: https://warfarehistorynetwork.com/article/battle-of-pydna-roman-army-pluck/
- Warfare: The Collector, Pydna: https://www.thecollector.com/battle-of-pydna/

Primary texts to check directly: Polybius 18.18-32; Livy 33.3-10 and 44.35-44; Plutarch, *Flamininus* 7-8 and *Aemilius Paullus* 16-22.
