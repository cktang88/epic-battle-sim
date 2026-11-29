# Morale, Breaking Points and Cohesion: Parameter Research (Ancient to Napoleonic)

Status: research notes for model parameters. Built from web search and one page fetch in this pass. Most primary texts (Clark 1954, Rowland 1986, Muir, Nosworthy, the Maneuver Control chart) were NOT read directly; claims about them come from secondary or advocacy sources and are marked. Do not hard-code any value marked LOW confidence without a primary check.

Overlap: `docs/research/morale_cohesion.md` already covers the core literature and state machine. This file adds the numeric parameter table and the sourcing status of each figure. Nothing else in the repo was edited.

---

## 0. Source status (read this first)

| Source | Status in this pass |
|---|---|
| Dorothy Clark, *Casualties as a Measure of the Loss of Combat Effectiveness of an Infantry Battalion*, ORO, 1954 | Not read. Described via Dupuy Institute posts (43 battalions in one source, 44 in another). Average casualties about 40%, range about 1% to near 100%. Clark herself called a fixed casualty threshold "a gross oversimplification not supported by combat data" and said "average loss percentages alone have limited meaning." Source: https://dupuyinstitute.org/2024/03/26/the-40-rule/ and https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/ |
| FM 105-5 *Maneuver Control* (1964 chart; 1967 edition cited elsewhere) | Not read. Secondhand: defender break chance approaches 100% at about 40% casualties; attacker halt approaches 100% at about 20%. The Dupuy Institute says it has found no data behind these charts. Treat as an unsupported planning rule, not evidence. |
| Dupuy, *Numbers, Predictions and War* (1978) | Book not read. Only its existence and the Institute's summaries were found. |
| David Rowland, "Assessments of Combat Degradation," *RUSI Journal*, June 1986; book *The Stress of Battle* (2006) | Not read. Secondhand: small-arms effectiveness under fire roughly one-seventh to one-tenth of training-exercise values (MILES-based). Source is advocacy-leaning. |
| S.L.A. Marshall, *Men Against Fire* (1947) | Not read. Percentages of riflemen firing (about 15 to 25%) are not usable: Spiller (1988) found the statistical basis undocumented; Jordan (2002) disputes the Korea explanation. |
| Ardant du Picq, *Etudes sur le combat* (*Battle Studies*), Greely & Cotton translation | Project Gutenberg #7294 exists (https://gutenberg.org/ebooks/7294). The "four brave men" passage was NOT located; wording unverified. |
| Brent Nosworthy, *With Musket, Cannon and Sword* (Da Capo, 1995) | Table of contents has a Morale and Cohesion chapter (pp. 193-216 per JSTOR listing). Not read. Quoted line: "Aimed fire and volley fire were by their very nature mutually exclusive practices" (secondhand). Firepower thesis challenged by Hughes and by Bidwell (battalion guns did most of the damage in India). |
| Rory Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (Yale, 1998) | Not read. Review-level summary: casualties matter less than cohesion; units can rout after few losses and hold after heavy ones. No threshold numbers found. |
| Keegan, *The Face of Battle* (1976) | Not read. Qualitative thesis: fear and cohesion, not casualty totals, decide when men stop. |
| Hastings, Leuctra, Gaugamela, Chaeronea | Narrative sources only (Xenophon, Plutarch, Arrian, William of Poitiers, Bayeux Tapestry, via encyclopedic summaries). Details below are as reported by those summaries. |

---

## 1. Loss levels at which units broke

**What is actually supported**

- The single most-cited number, "a battalion breaks at about 40% losses," traces to Clark (1954). The sample mean was roughly 40%, with a very wide spread (about 1% to near 100%). A mean is not a breakpoint: the same source notes that about a third of cases had already exceeded 40% before they broke (Dupuy Institute summary, figure as reported: 15 of 43 cases, 35%). LOW-MEDIUM confidence in the mean; LOW in every derived threshold.
- The Maneuver Control 20% (attacker) / 40% (defender) pair is a secondhand chart with no known underlying data. Do not treat it as validated.
- Napoleonic-period loss figures: the Muir and Nosworthy material (not read) is the place to look for battalion-level breaking data. No number was verified in this pass.

**Loss rate vs cumulative loss, and other causes**

- Clark's own conclusion was that casualties were probably not the primary cause of the break and that more data was needed. Muir (via review) makes the same point: cohesion, not casualties, drives the outcome. Rate of loss in a short period is the likely driver, but no published quantitative weighting was found.
- Flank threats, inability to reply (artillery or cavalry without answer), seeing friends flee, loss of officers, and fatigue are all named in the literature. None was quantified in the sources retrieved.

**Recommendation:** model break probability as a function of a cohesion state, not a casualty threshold. Feed casualties into cohesion as a rate-weighted term with a cumulative term of lower weight. Use the Clark mean (about 30-40% cumulative) only as the centre of a broad probability curve, not as a switch.

---

## 2. Differences by troop quality

No numeric sources were retrieved for this section. The following are design judgments that the literature supports qualitatively (Keegan, Holmes, Muir, Nosworthy as summarised in `morale_cohesion.md`). They should be treated as hypotheses to tune, not findings.

- Veterans hold longer and recover faster; conscripts and militia break earlier and rout further. Expect a higher cohesion ceiling and slower decay for veterans (planning multiplier range 1.2-1.5 on the cohesion threshold; LOW confidence).
- Elites with strong primary-group bonds (Spartiates, Sacred Band, Old Guard): the sources describe them fighting to the last. The Sacred Band reportedly fell where they stood at Chaeronea (338 BC), per Plutarch as summarised; the "300" figure is a common reading, and sources disagree on whether it was 150 couples. Model as very high break threshold but catastrophic loss when it does break (LOW confidence).
- Triarii, home defence and militia, religious or ideological motivation, mercenaries: no sources retrieved. Mercenaries are commonly modelled as lower loyalty and faster to abandon a losing fight; this is unverified.

---

## 3. Rallying

- Napoleonic rallying: sources note that battalions were supposed to rally on colours and that regimental officers and veteran NCOs (colour sergeants) held the colours. Fanions (battalion markers) were used before 1815 but not universally by then. A memoir account of 1815 shows rallies forming near colour guards and being broken up by pursuit. No time-to-rally figure was found. Source: https://weaponsandwarfare.com/?p=17749 (LOW-MEDIUM for the qualitative points).
- Music and drums: one memoir says the Emperor ordered bands centred in each battalion, contrary to custom. Not a general rule.
- Rally time: NOT FOUND. Placeholder: a unit that is ordered to rally with officers and colours present reforms in roughly 1-5 minutes of game time; without officers or colours, reform should be unlikely while under pursuit. LOW confidence; needs Muir or primary memoirs.

---

## 4. Army-level breaking

- Not quantified in any source retrieved. The usual claim that an army gives up after losing about a third of its strength is repeated widely; no citation was found, so it is NOT used here as a value.
- Commander death or flight (retrieved narrative):
  - **Leuctra (371 BC):** Cleombrotus, king of Sparta, was killed (Wikipedia infobox; Plutarch's account summarised). The Spartan army fought on after his death and then broke in a severe rout. Source numbers: 10,000 infantry and 1,000 cavalry per Plutarch (scholarly favoured figure). Oblique attack by Epaminondas on the Spartan left.
  - **Gaugamela (331 BC):** the Persian centre broke, and Darius led the flight, which took the fight out of the troops who saw it (WHE; Britannica). Arrian is the main source; Iranica judges Arrian unsatisfactory on details and Curtius/Diodorus unreliable for this. Darius was later killed by Bessus (330 BC).
  - **Hastings (1066):** the shield wall held through repeated attacks and feigned flights; it broke after a final cavalry attack following infantry assault. Harold's death is disputed in the sources (arrow-in-eye tradition; Bayeux Tapestry panel; some sources say death came late and unseen). William of Poitiers is the key narrative; not read directly.
- Modelling implication (judgment, LOW confidence): a leader's death or flight should be a one-time cohesion shock to units within command radius, plus a raised break probability for the army as a whole. Do not model it as a single global collapse rule.

---

## 5. Cohesion (order) vs morale (will)

- The literature treats them as separate: cohesion is the unit's ability to act together (order, formation, leadership, primary-group bonds); morale is willingness to keep fighting (fear, expectation of victory, fatigue, faith in the leader). Keegan and Holmes emphasise cohesion; du Picq emphasises moral force; Muir frames the outcome as a cohesion question at both unit and army level.
- Recommended model split: a cohesion variable that drops with formation damage, flank threat, and officer loss, and that governs whether a unit can execute orders; and a morale variable that drops with casualties rate, fear sources (artillery, cavalry, elephants), and fatigue, and that governs willingness to stay in contact. A unit can be ordered but unwilling (morale low, cohesion high), or willing but disordered (the reverse). Both thresholds must be crossed to rout.

---

## 6. Recommended model values

| Parameter | Central | Range | Confidence | Basis |
|---|---|---|---|---|
| Battalion cumulative loss at which break probability reaches 50% | 30% | 20-40% | LOW | Clark 1954 mean about 40% (secondhand); Maneuver Control 20/40 (unsupported) |
| Break probability vs cumulative loss | smooth curve, not a step | n/a | MEDIUM (design) | Clark's own caveat against a fixed threshold |
| Weight of loss rate vs cumulative loss | rate dominant | rate 2-3x cumulative | LOW | Muir/Clark qualitative |
| Fire effectiveness under combat vs training | 1/7 to 1/10 of training values | 1/5 to 1/10 | LOW | Rowland 1986 (secondhand, advocacy) |
| Marshall ratio of fire (riflemen firing) | do not use as input | n/a | NONE | Spiller 1988, Jordan 2002 dispute the data |
| Veteran cohesion ceiling multiplier vs conscript | 1.3x | 1.2-1.5x | LOW | Qualitative (Keegan, Holmes, Muir) |
| Elite unit break threshold | high (about 50%+) but catastrophic on break | n/a | LOW | Sacred Band, Spartiates narratives |
| Rally time, officers and colours present | 2 min game time | 1-5 min | LOW | No source found; placeholder |
| Rally time, no officers or colours | unlikely under pursuit | n/a | LOW | Memoir evidence (1815) |
| Commander death, one-time cohesion shock in command radius | -15 cohesion points | -10 to -25 | LOW | Leuctra, Gaugamela, Hastings narratives |
| Army-level break share (fraction of army broken before surrender/rout) | 30% of units | 20-40% | VERY LOW | No citation found; placeholder |
| Flank threat weight | high | n/a | LOW | Qualitative in all sources |

Confidence key: HIGH = primary source read and figure confirmed; MEDIUM = secondary source with consistent figures; LOW = secondhand or design judgment; VERY LOW / NONE = no usable basis.

---

## 7. Open items for primary checking

1. Clark (1954), ORO report: confirm battalion count (43 vs 44), distribution of breaking losses, and the actual percent-at-break table.
2. Muir (1998), Morale and Cohesion chapters: any casualty thresholds or rally times.
3. Nosworthy (1995), Morale and Cohesion chapter (pp. 193-216).
4. Rowland (1986) RUSI article and 2006 book: exact degradation factor and its derivation.
5. Du Picq, Gutenberg text: locate the "four brave men" passage and confirm wording.
6. Dupuy (1978), *Numbers, Predictions and War*: breakpoint chapter, if it exists.
7. Plutarch, *Agesilaus* and *Pelopidas* (Leuctra), Arrian *Anabasis* III (Gaugamela), William of Poitiers (Hastings): direct reading for commander-death passages.
8. Chaeronea (338 BC) numbers for the Sacred Band: Plutarch, *Pelopidas* 18-19 or equivalent.

---

## 8. Sources consulted

- https://dupuyinstitute.org/2024/03/26/the-40-rule/
- https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/
- https://dupuyinstitute.org/2018/04/27/what-is-a-breakpoint/
- https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf (Spiller, RUSI 1988)
- https://www.gwern.net/doc/history/s-l-a-marshall/2002-jordan.pdf (Jordan 2002)
- https://acoup.blog/2023/03/31/michael-taylor-on-john-keegans-the-face-of-battle-a-retrospective/
- https://gutenberg.org/ebooks/7294 (du Picq, Greely and Cotton translation)
- https://www.everand.com/book/472062329/Tactics-and-the-Experience-of-Battle-in-the-Age-of-Napoleon (Muir, listing and summary)
- https://en.wikipedia.org/wiki/Battle_of_Leuctra and https://www.worldhistory.org/Battle_of_Leuctra/
- https://www.britannica.com/event/Battle-of-Gaugamela and https://www.iranicaonline.org/articles/gaugamela-
- https://english-heritage.org.uk/learn/1066-and-the-norman-conquest/8-facts-about-1066
- https://www.worldhistory.org/Sacred_Band/
- https://weaponsandwarfare.com/?p=17749 (Napoleonic rally and colours)
