# Battlefield Command and Control: Parameter Research (Ancient to Napoleonic)

Status: research note, 2026-11-29. Written by a web-search pass with limited depth, then a second pass that read a few primary texts (Dundas 1795, the 1797 British light infantry regulation). Confidence is stated per item. Several figures are secondary (popular-history sites) and are flagged as such. Items marked [GK] come from general background knowledge and were not re-verified in this session. Nothing here has been checked against a primary dispatch register. Web search became unavailable partway through the second pass (per-turn budget exhausted), so the courier, Wavre, Balaclava, and Cynoscephalae items below were not re-checked.

## Summary of findings

1. Courier and ADC timings for Napoleonic-era orders are poorly documented in accessible sources. The most concrete data points are the Waterloo/Wavre dispatch times (Soult 13:00 order arriving after 18:00; Grouchy's 06:00 and 10:00 reports; 16:00 order at Wavre), taken from the Wikipedia Battle of Wavre article, which cites Hofschröer (1999) and Roberts (2005).
2. The "20-60 min per echelon" planning figure is plausible for mounted couriers on mixed ground but is not supported by a verified source. Treat it as a prior, not a measured value.
3. Balaclava (1854) is the clearest documented case of an ambiguous order chain: Raglan's order drafted by Airey, carried by Nolan, interpreted by Lucan and Cardigan. Multiple sources attribute the failure to all links.
4. Ney's unsupported cavalry charge at Waterloo (about 15:30) and Napoleon's comment that it came "an hour too early" are well attested in general accounts. Ney was not the only actor: Guard light cavalry joined the charge after waiting for an order (de Brack account, secondary).
5. Rupert at Edgehill (1642) pursued and plundered while the Royalist foot were left exposed. This is well attested in multiple popular and British Civil Wars sources, but not quantified.
6. Cynoscephalae (197 BC): an unnamed tribune's decision to wheel 20 maniples against the Macedonian rear is attested in Polybius and Livy (via secondary summaries). Count of maniples and tribune identity are disputed.
7. Drill cadences: Dundas 1795 (second edition, OCR) gives ordinary march about 80 steps/min at 30-inch steps (about 2¼ mph), quick march 120/min (may be raised to 150). Earlier search-snippet figures for the 1807 British manual (75 ordinary, 108 quick, 120 quickest) remain unverified and differ from Dundas. Measured deployment times under fire were not found.
8. Signal ranges (drum, bugle, voice) lack a primary or academic source in this pass. A "few hundred metres" figure appears only in a popular site. Confidence is low.
9. Commander position: Wellington rode the line and personally directed; Napoleon stayed further back and relied on reports and subordinates at Waterloo. Epaminondas and Alexander led from the strike wing. Sources here are weak on how they controlled the army after contact.
10. Recommended model values are given in the table below with explicit ranges. Most values are low to medium confidence and should be validated before the sim relies on them.

## 1. Order transmission

### 1a. Courier and ADC speeds and reliability

| Source | Claim | Quality |
|---|---|---|
| Wikipedia, "Battle of Wavre" (fetched 2026-11-29; cites Hofschröer 1999 pp. 155-170, Roberts 2005 p. 53) | Soult's 13:00 letter ordering Grouchy to move toward Bulow arrived "after 18:00", a delay of more than 5 h. Napoleon's 16:00 order repeated the instruction. Grouchy's 06:00 and 10:00 reports went to Napoleon. Exelmans reported Prussian positions 5 km away shortly after 11:30. Article notes its own inconsistency on the Soult letter timing. | Medium (secondary summary of Hofschröer; internal inconsistency noted) |
| historyrise.com, Waterloo communications articles | Courier ride of ~15 km as the crow flies took "several hours" (20+ km by road); a ride that normally took 10 min could stretch to 30-40 min under mud and fire. | Low (popular site, no citation) |
| Wikipedia talk page, Wavre | Claims 5 h between writing and Grouchy's receipt. Same figure as Hofschröer, but discussion-page source. | Low |
| historyrise.com, Austerlitz article | Relay stations cut centre-to-flank transmission to under 30 min. | Low (no citation) |
| Study-aid page (studyraid) | French 3+ h per cycle, Allies 1-2 h. | Low (unverifiable, conflicts with above) |
| Engels-type march rate appendix (lerugray.github.io, fetched) | Caesar's courier speed with cavalry escort and relay horses: 80-100 mi/day. Napoleonic corps sustained march 15 mi/day, forced 20-25, cavalry strategic 25-30, up to 50 in pursuit. These are march rates, not courier-with-message figures. | Medium for march rates (attributes to Chandler, Dupuy, Engels, Nafziger; page does not separate primary from secondary) |

Consensus across sources: a mounted courier on campaign roads covers 8-15 km/h in good conditions and roughly half that across mud or broken ground. Relay posts or fresh horses roughly double the effective speed. Loss rate (courier killed, captured, or lost) is not quantified in any source found. Wavre shows a delivery-to-receipt lag of hours when the courier path was long, not minutes.

Recommended planning figures (see table at the end). Loss rate and misinterpretation rate have no sourced number. Use low-confidence priors.

### 1b. Aides-de-camp and voice

A historyrise article says commanders on the Waterloo field relied on three channels: mounted couriers, flag signals, and voice through ADCs. The same source notes the system lacked redundancy and a feedback mechanism. This is a plausible framing but is not independently cited. Confidence: low to medium on the qualitative point, low on any number.

### 1c. Balaclava (25 Oct 1854), the misunderstood-order case

Sources: Wikipedia "Charge of the Light Brigade" and "Louis Nolan" (fetched via search snippet), plus an analytic summary in search results. Key claims:
- Raglan's order was ambiguous; drafting was by Airey.
- Nolan carried it and was killed early in the charge, so he could not clarify.
- Lucan asked for clarification; Cardigan did not seek it further.
- Multiple modern analyses apportion blame to Raglan, Airey, Nolan, Lucan and Cardigan.

This is a case where the order had a single carrier and no feedback loop. For model purposes: one-hop verbal relay with no confirmation. Confidence: high that the case occurred and that the order was ambiguous; low on the exact time delays, which are not in the sources found.

### 1d. Grouchy at Waterloo (18 June 1815)

Sources: Wikipedia Battle of Wavre (see table above), Britannica "first hours of battle" and "crisis" pages (not fetched in full), Clausewitz-related study (not read in full).

Timeline that the Wavre article supports (with the caveat that it mixes sources):
- 06:00 Grouchy reports Prussians moving off.
- 10:00 Grouchy's second report, including Prussian requisition as proof.
- 11:30 Grand battery opens at Waterloo; Gerard urges marching to the guns; Grouchy declines.
- 13:00 Soult's letter dispatched (arrival time disputed: article gives both "before 16:00" and "after 18:00").
- 16:00 Another Napoleonic order arrives repeating the Wavre instruction.
- 23:00 Grouchy reaches Limal.
- 10:30 19 June: Grouchy learns of Napoleon's defeat.

Causal claim: the 13:00 order's delay is a principal cause of Grouchy's non-participation at Waterloo. This is the standard reading; the sources agree on the broad narrative, but dispute the exact arrival time. Confidence on the chain: medium.

### 1e. Signals: trumpets, drums, flags, standards, voice

- Cambridge (peer-reviewed, found via search snippet): bugles and trumpets were crucial for relaying tactical commands to dispersed skirmishers and cavalry; British drums were less often heard under fire. Confidence: medium on the qualitative point.
- **Primary text (1797 British *Light Infantry Exercise*, napoleon-series.org, read this pass):** signals "are to be always considered as fixed and determined ones, and are never to be changed" (advance, retreat, halt, cease firing, assemble). Each company bugler must "make himself perfect master of them," and "all signals are to be repeated." Signals from the line are passed to companies "by word or signal." No range, time, or drum-signal figure given. Confidence: High for the wording; Medium for applicability to the line.
- The same regulation states that light companies "are never to run unless particularly directed" and that the velocity "must never exceed that at which the divisions can keep together." Relevant to the sim's cohesion-speed rule. Confidence: High for the wording.
- Oxford DPhil on British military music (indexed; snippet only).
- A book summary (Everand, "Instruments of Battle") says drums had limited battlefield signalling utility, bugles were handier but also limited, and voice was the most effective method. Confidence: medium.
- historyrise on Wagram: thunderstorm disrupted flag signals for nearly an hour; commanders relied on drums and mounted messengers. Single-event anecdote. Confidence: low.
- Range: historyrise says "a few hundred metres", easily drowned by artillery. No primary source. Confidence: low.
- Acoustic signals are unencrypted and can be mimicked. Secondary source only.

Ancient-era signals (horns, trumpets, standards, Roman signa) were not researched in this pass.

## 2. How far a commander could see and control

- Wellington rode the line at Waterloo, personally moving troops and supplies, and handed cavalry to Uxbridge (weaponsandwarfare.com; FutureLearn; History Hit). History Hit gives a front of ~3,000 m; FutureLearn says 2-3 miles. Confidence: medium on personal presence, medium on front length (the two sources roughly agree once units are converted).
- Napoleon stayed behind the front for much of the battle and left Ney to manage much of the troop arrangement (History Hit). This is a judgment in a popular source; the claim that Napoleon was too far back is widely repeated but not strongly quantified. Confidence: medium on position, low on the causal claim.
- Jaycock and David, *Wellington's Command* (reappraisal of Peninsula and Waterloo) is the scholarly source to check. Not read in this pass.
- Ancient: Epaminondas took overall command while Pelopidas led the Sacred Band on the Theban left at Leuctra (371 BC). Alexander led the decisive cavalry charge at Gaugamela. Neither source said how they directed the army after contact. Confidence: high that both fought at the decisive point; low on control detail.
- Model implication: commanders who fight at the decisive point lose the ability to see the rest of the line. The sim should cap commander "span" by terrain and frontage rather than by a fixed count.

## 3. Subordinate initiative and disobedience

- **Ney at Waterloo:** Launched a mass cavalry attack around 15:30 without infantry or artillery support. Napoleon reportedly said it was "an hour too early" (search snippet; Britannica says Napoleon was critical but backed Ney's action). Guard light cavalry followed the charge; Capt. de Brack later said his unit had waited for an order and believed one had come. Confidence: high that the charge was unsupported; medium on the Napoleon quote; low on exact timing.
- **Lannes, Murat:** Searched, nothing found. No data in this pass.
- **Roman tribune at Cynoscephalae (197 BC):** An unnamed tribune took 20 maniples (per HistoryOfWar and HistoryNet, attributing Polybius and Livy respectively) and attacked the Macedonian phalanx in the rear. Flamininus kept his right stationary and advanced his left uphill. Britannica and Livius.org describe the tribune as unnamed. Confidence: high that the flank action decided the battle in Polybius's account; low on exact maniple count. Primary text: Polybius Book 18 (not read here).
- **Rupert at Edgehill (23 Oct 1642):** After initial success, the Royalist horse chased fleeing Parliamentarian cavalry off the field, stopped to plunder the baggage train, and returned late (about 17:00 per one account). The Royalist foot were left exposed. Lindsey and Rupert disagreed over timing before the battle (search results). Rupert's late return is attested in several secondary sources; British Civil Wars source explicitly says the men stopped to steal baggage. Confidence: medium-high on the pattern; low on exact time.
- **Naseby (1645):** Same pattern: cavalry rode off after fleeing enemy or for plunder (search snippet). Low confidence on detail.

Frequency of deviation from orders: no quantified study found. Qualitative pattern across the sources: cavalry pursuit or plunder is the most common deviation, followed by unsupported attacks by subordinates who had heard the guns. Recommended model: a per-unit deviation probability triggered by (a) enemy routing nearby, (b) cavalry, (c) loss of commander or messenger.

## 4. Execution speed: drilled vs raw troops

- Drill cadences (search snippets citing 1807 British manual and French/Prussian regulations): British ordinary 75 paces/min, quick 108, quickest 120 (1807). Prussian ordinary 75, quick 108. French route march 85-90, accelerated 100, charge step 120. Attribution to a specific French regulation year varies between sources. Confidence: medium on the numbers, low on the attribution.
- Dundas 1795 (second edition, archive.org OCR; read this pass): ordinary march "eighty in a minute; each step thirty inches," about "two miles and one quarter per hour"; quick march "one hundred and twenty in a minute, each step 30 inches," which "may be increased to one hundred and fifty." File march uses 24-inch steps. Cross-check: 80 steps/min × 30 in is about 3.7 km/h, consistent with the stated 2¼ mph. Confidence: Medium (OCR, page numbers partly legible).

Arithmetic correction to the earlier version of this note: 75 paces/min at a 75 cm pace is about 56 m/min, or 0.94 m/s, not 0.56 m/s as previously written.

Wargaming article (designer judgement, not historical measurement): troops could hold 75 for long periods and 108 briefly; 120 breaks formation quickly. Treat as opinion.
- Engels-type march rates (lerugray appendix): sustained army march 10-16 mi/day for Alexander and Roman legions; Napoleonic 15 sustained. These are per day, not per minute, and include halts.
- Deployment time (line from column, column from line) under fire was not found in any source. Estimates for drilled line units deploying in a few minutes at drill, and much longer under fire, are plausible but unsourced.
- Raw vs drilled: no quantified comparison in the sources reviewed. Qualitative consensus (Napoleonic and Civil War sources) is that conscripts and militia lost cohesion faster in manoeuvre, especially in column-to-line changes. Confidence: low on numbers, medium on direction.

## 5. Reserves and commitment

- Waterloo: Napoleon committed the Guard heavy cavalry at about 17:00 to support the cavalry attack (search snippet, Britannica). Guard light cavalry followed Ney's charge without clear orders. Confidence: medium.
- Wellington held cavalry under Uxbridge as the mobile reserve and committed it at key points. Confidence: low-medium (FutureLearn).
- Cynoscephalae: Flamininus's reserve/left-wing advance decided the timing. Confidence: low.
- No sourced general rule for reserve commitment timing was found. The common pattern in the literature is commitment at the decisive moment (after the enemy line has been seen to crack), with a dedicated reserve kept back for exploitation. Confidence: low on the rule as a numeric parameter.

## Recommended model values

Units: minutes unless stated. "Echelon" means one level in the chain: commander to ADC/courier, to brigade, to division, etc.

| Parameter | Recommended value | Range | Confidence | Basis |
|---|---|---|---|---|
| Mounted courier speed, good road | 12 km/h | 8-15 km/h | Medium | Wavre distance/time, march rate appendix |
| Mounted courier speed, broken ground or mud | 5 km/h | 3-7 km/h | Low | Historyrise anecdote, Wavre |
| Courier speed with relay horses (effective) | 2x base | 1.5x-2.5x | Low | Austerlitz relay claim (unverified) |
| Courier loss rate (killed/captured/lost), per dispatch, open field | 10% | 5-20% | Low | No sourced figure; prior |
| Courier loss rate, under artillery or cavalry contact | 25% | 15-40% | Low | No sourced figure; prior |
| Order delay, commander to brigade (one echelon, ADC or courier, 2-5 km) | 20 min | 10-45 min | Low-medium | Napoleonic planning figure (20-60 min in the prompt); Wavre shows hours on long routes |
| Order delay per additional echelon | +10 min | 5-20 min | Low | Prior; stacking from prompt estimate |
| Order delay, long route (10+ km, cross-country) | 60-180 min | 45-300 min | Low-medium | Wavre: Soult's 13:00 letter arrived after 18:00 (5+ h) over a long cross-country route |
| Voice order, within 100 m | ~0 min | 0-1 min | Medium | Common sense; Everand summary |
| Drum/bugle signal, audible range | 300 m | 200-800 m | Low | historyrise; no primary source |
| Flag signal, visibility range | 1-2 km (clear day) | 0.5-3 km; 0 in fog or rain | Low | Wagram anecdote; no source |
| Probability of misinterpretation, single-hop verbal | 5% | 2-15% | Low | Balaclava as one case; prior |
| Probability of misinterpretation, written order | 2% | 1-5% | Low | Prior |
| Probability of misinterpretation, multi-hop (3+ echelons) | 15% | 8-25% | Low | Balaclava, Wavre; prior |
| Drilled line unit, ordinary march | 80 steps/min at 30 in (~3.7 km/h) | 75-80 | Medium | Dundas 1795 (OCR); 1807 British 75/min unverified |
| Drilled line, quick step | 120 steps/min at 30 in (~5.5 km/h; up to 150) | 108-150 | Medium | Dundas 1795 (OCR) |
| Raw/conscript, ordinary march | 60-70 paces/min | 50-75 | Low | Prior; no source |
| Column-to-line deployment, drilled, no contact | 3-5 min per battalion | 2-8 min | Low | No source; prior |
| Column-to-line deployment, under fire or raw | 8-15 min | 5-25 min | Low | No source; prior |
| Cavalry pursuit deviation, per cavalry unit after routing enemy | 40% | 20-60% | Low | Edgehill, Naseby pattern |
| Infantry deviation after an unsupported neighbour charge | 10% | 5-20% | Low | Ney/Guard pattern |
| Reserve commitment, commander decision lag after a crack is seen | 10 min | 5-30 min | Low | Waterloo Guard commitment timing (rough) |
| Commander span, Napoleonic brigade-scale battle | 2-3 km front | 1.5-4 km | Low-medium | Waterloo front estimates |

Notes on use:
- Ranges are wide because the research did not find measured values. Calibrate against Waterloo, Austerlitz and Wavre dispatch records if those can be obtained.
- Deviations (pursuit, plunder, unsupported attacks) should be triggered by events, not applied as a flat per-turn rate.
- Ancient-era values (horn/trumpet signal range, courier speed, order delay) were not researched. Do not apply Napoleonic values to ancient armies without a separate check.

## Gaps and next steps

- Hardee 1855 (archive.org) and the Thucydides/Xenophon passages on signals and depth were not reachable in this pass.
- Vegetius 3.14-15 (signal and distance passages) was not reached; the Wikisource, Tertullian, and Thayer URLs returned 404.
- Primary dispatch registers and ADC memoirs (e.g., Fleury's and Gourgaud's memoirs, Berthier staff registers) for actual message timestamps.
- Clausewitz, *On War*, Book 2 ch. 1-2 ("friction" and the "courier" anecdotes). Not read in full.
- Jaycock and David, *Wellington's Command*; Chandler, *Campaigns of Napoleon*; Hofschröer, *1815: The Waterloo Campaign*; Roberts, *Napoleon and Wellington* (2005).
- Polybius Book 18 and Livy Book 33 for Cynoscephalae.
- Naval analogies are out of scope.
- Lannes and Murat disobedience: no sources found in this pass.
- Ancient horn/trumpet signal ranges and courier times: not searched.

## Sources consulted

- Wikipedia, "Battle of Wavre" (fetched 2026-11-29): https://en.wikipedia.org/wiki/Battle_of_Wavre
- Wikipedia, "Charge of the Light Brigade" (search result): https://en.wikipedia.org/wiki/Charge_of_the_Light_Brigade
- Wikipedia, "Louis Nolan" (search result): https://en.wikipedia.org/wiki/Louis_Nolan
- Britannica, Battle of Waterloo, "The first hours of battle" and "Crisis and the French collapse" (search result): https://www.britannica.com/event/Battle-of-Waterloo/The-first-hours-of-battle
- Engels-style march rate appendix (fetched 2026-11-29): https://lerugray.github.io/wargame-design-book/appendix_d_march_rates.html
- historyrise.com Waterloo and Wagram communication articles (search results; low reliability): https://historyrise.com/article/the-significance-of-communications-technology-in-the-waterloo-campaigns-outcome/
- Irish Times, "Why news of victory at Waterloo took three days to travel 250 miles to London" (search result, not read): https://www.irishtimes.com/culture/books/why-news-of-victory-at-waterloo-took-three-days-to-travel-250-miles-to-london-1.2195595
- HistoryOfWar, Cynoscephalae (search result): https://www.historyofwar.org/articles/battles_cynoscephalae_197.html
- Livius.org, Cynoscephalae (search result): https://livius.org/battle/cynoscephalae-197-bce
- Britannica, Battle of Cynoscephalae (search result): https://www.britannica.com/print/article/148467
- HistoryNet, "What we learned from Cynoscephalae" (search result): https://historynet.com/what-we-learned-from-cynoscephalae/
- World History Encyclopedia, Battle of Edgehill (search result): https://www.worldhistory.org/article/1899/battle-of-edgehill
- British Civil Wars, Edgehill (search result): https://britishcivilwars.ncl.ac.uk/?p=724
- Weapons and Warfare, Waterloo and Leuctra pages (search results; low reliability): https://weaponsandwarfare.com/?p=6057 and https://weaponsandwarfare.com/?p=10432
- FutureLearn, "Wellington and Waterloo" course (search results): https://www.futurelearn.com/courses/wellington-and-waterloo/0/steps/24850
- History Hit, Waterloo articles (search results): https://www.historyhit.com/?p=7644
- Emerging Civil War, "A Matter of Tactics revisited" (drill cadence context, search result): https://emergingcivilwar.com/2015/07/18/a-matter-of-tactics-revisited-1815-vs-1863-part-two-of-a-series
- Cambridge Repository, military music article (search result, not read in full): https://www.repository.cam.ac.uk/items/85dcba5a-d981-4ea4-b435-16f952f1b5ed
- Jaycock and David, *Wellington's Command* (listing, not read): https://www.everand.com/book/677184589/Wellington-s-Command-A-Reappraisal-of-His-Generalship-in-the-Peninsula-and-at-Waterloo
