# Combat psychology: why formed bodies stand off and what makes them break

Status: research notes for sim mechanisms. Built in one pass with a ~10-fetch budget. Tags: **[V]** = primary text read in this run (local or archive.org copy); **[S]** = secondary (Wikipedia, blog or review summary, or a source quoted by one); **[M]** = my own inference or recollection, not checked here; **[U]** = unknown / open. Existing coverage is not repeated in depth: see `morale.md` (Marshall/Spiller 15%/25% figures, Rowland), `dupicq_battle_studies.md` (Pharsalus duration, du Picq's casualty-threshold gap) and `morale_cohesion.md`.

## 0. Source status (read first)

| Source | Status | What was actually read |
|---|---|---|
| du Picq, *Battle Studies* | [V] | Local copy `scratchpad/dupicq2/dupicq.txt`, passages at lines ~1125-1146, ~1960-1985, ~2655-2670. |
| Grossman, *On Killing* (2014 ed.) | [V] | archive.org `on-killing-...-2014`, Marshall/Glenn section (lines ~296-400). Grossman's own claims, not independent evidence. |
| Keegan, *The Face of Battle* (1976) | **Primary NOT read.** archive.org copies return "Item not available" / 401 (lending-restricted). | Only the acoup.blog retrospective (Michael Taylor, 2023) [S]. |
| Randall Collins, *Violence: A Microsociological Theory* (2008) | **NOT read.** Not on archive.org; Wikipedia's page only lists the title [S]. | All Collins-specific terms (confrontational tension, forward panic, violent minority, emotional dominance) are **[M]** and must be checked against the book before any coefficient is set. |
| Spiller, "S.L.A. Marshall and the Ratio of Fire," RUSI 1988 | pp. 63-65 read earlier (see `morale.md`). Later pages: PDF binary, not extractable in this run. | Critique details only via acoup and Wikipedia [S]. |
| Wikipedia, S. L. A. Marshall | [S] | Summary of critiques (see §3). |

Archive.org search was used to find editions; the Keegan copies that exist are access-restricted, so no Keegan quote is verified here.

---

## 1. Collins, *Violence* (2008): confrontational tension

**Status: [M] for all claims in this section.** Wikipedia's Randall Collins entry confirms only that the 2008 book exists and that Collins later wrote on "tunnel of violence" and emotional entrainment (Current Sociology 2013, 61(2):132-151) [S]. The following are the book's theses as I recall them and as usually cited; they were **not checked** in this run:

- Violence is blocked by **confrontational tension / fear** at the face-to-face encounter; most violence fails at the stage of the confrontation, not after it.
- Most participants are **incompetent at violence**; a small **violent minority** does most of the killing.
- **Forward panic**: when tension breaks, the crowd pushes into the enemy rather than fleeing, because the flight option is itself dangerous; this is used to explain high casualties among those who break late.
- **Emotional dominance** (entrainment) decides the encounter: the side whose rhythm and emotion synchronise wins the confrontation.

Use: these are candidate mechanisms only. Before implementing, read the book (or a review with quotes) and replace the [M] tags.

## 2. Du Picq: moral cohesion, rear ranks, contagion [V]

Quotes from the local text (`dupicq.txt`):

- Combat between masses is "a series of individual conflicts, juxtaposed, with the front rank man alone fighting. If he fell... he was replaced by the man of the second rank who had watched and guarded his flanks... Man is always physically and morally fatigued in a hand-to-hand tournament where he employs all his energy. These contests generally lasted but a short time. With like morale, the least fatigued always won." (lines ~1960-1968)
- Rear ranks: "the men of the rear ranks waited inactive at two paces distance for their turn... They were impressed by the violent fluctuations of the struggle of the first rank... They saw the wounded, the exhausted crawl through the intervals... These men were subjected to the poignant emotions of combat without being supported by the animation of the struggle... Often they could not stand it until their turn came; they gave way." (lines ~1970-1983)
- Organisation's job: "to make easiest a succession of efforts by assuring the relief by ranks... keeping the rest as a support or reserve outside of the immediate sphere of moral tension." (line ~1986-1990)
- Contagion on a flank: "The wing taken in rear in this way loses ground; more and more the contagion of fear spreads to the rest." (Pharsalus/Cannae passage, line ~2660)
- Fear budget (rhetorical, cited by du Picq from Turenne's era): "Man is capable of but a given quantity of fear. To-day one must swallow in five minutes the dose that one took in an hour in Turenne's day." (line ~1129). This is a single rhetorical comparison, not a rate. Tag [V-src, rhetorical].
- Cohesion: "Combat exacts a moral cohesion, a solidarity more compact that ever before... The more men think themselves isolated, the more need they have of high morale." (lines ~1140-1146)

Keegan (via Taylor's retrospective) reports du Picq's point that battles turned on the collapse of an army's psychological state, and that only "the most spirited troops" could advance into rising firepower [S].

## 3. Marshall, Spiller, Grossman: ratio of fire [V/S]

- Marshall's percentages (≤25% fired; ~15% in some citations) are recorded in `morale.md` from Spiller pp. 63-65 [V]. Do not use as inputs.
- **Critiques [S, via Wikipedia summary]:**
  - Williams (1990), comparing Marshall's notes to his books, found he "occasionally increased numbers... or distances by twenty to fifty percent" [S].
  - Cole (1994, official Bulge historian): Marshall's interviews matched other testimony [S].
  - Holmes (2003): even supporters doubt the data were systematically collected [S].
  - Engen (2011) calls the 15-20% WWII claim "factually incorrect" and says Marshall "wilfully disregarded" contrary evidence [S].
  - Spiller 1988 pp. 63-71 and Jordan 2002 p.137 are cited for the claim that some interviews "did not exist, or were fabricated" [S]; I did not read those pages in this run.
- **Grossman's defence [V, his claim]:** "every available parallel scholarly study replicates his basic findings", citing du Picq, Holmes, Keegan, Griffith (Napoleonic and Civil War killing rates) and the FBI nonfiring studies. Most of these are themselves anecdotal or Marshall-derived; treat the "replication" as weak.
- **Grossman on Vietnam [V]:** Glenn's finding of a 95% firing rate. Two officers doubted it because of low ammunition expenditure in rear elements; Grossman says the data "revolved around two questions: 'Did you see the enemy?' and 'Did you fire?'" and that isolated men away from comrades did not fire. **Use this:** the firing rate is conditional on seeing the enemy and on isolation; it is a visibility/cohesion effect, not a fixed per-man propensity.
- Veteran quote in Grossman [V, reported by Grossman]: squad leaders "had to move up and down the firing line kicking men to get them to fire... two or three men out of a squad to fire."

Conclusion for the sim: the percentages are not usable as parameters. The mechanism (non-firing under low visibility and low cohesion) is supported; the rate is not.

## 4. Keegan, *The Face of Battle*: why men did not close, crushes and flights [S]

Primary not read. From Taylor's retrospective (acoup, 2023) [S]:

- Keegan's method: look at soldiers at "the point of maximum danger", asking how social and psychological pressure decided whether men stood, fought, or broke into flight or surrender.
- **Agincourt:** French men-at-arms were killed by archers at close quarters; Keegan argued they withdrew because being butchered by social inferiors was beneath them. The sim-relevant point is a social-status trigger, not a casualty trigger.
- **Waterloo:** Imperial Guard column "rout began at the rear of the column"; rear ranks fled before exposed front ranks gave way. Keegan: "Psychological collapse, rather than physical annihilation, ended the battle." Rear-first dissolution is the key mechanism here.
- **Somme:** lack of communication and cohesion between units, not casualty totals, slowed the attack [S].
- **Crushes:** the retrospective does not discuss them; the only reference is a reader comment about men-at-arms pressed together at Agincourt. **[U]** Crush mechanics are not supported by anything read in this run. Check `compression_crush.md` for the physics side rather than inventing a psychological rule.
- **Critiques [S, Taylor]:** Keegan underweights physical factors (exhaustion, thirst, ammunition, disruption). Example: the 20th Maine's charge at Little Round Top succeeded partly because the 15th Alabama was exhausted. American divisions reportedly lost up to 200% of strength and kept fighting, so casualties alone do not explain breaking.

## 5. Group size, sight of comrades, leaders, time

- **Sight and mutual observation** [V-du Picq, V-Grossman, S-Taylor]: cohesion is maintained by seeing comrades and the enemy together; isolation suppresses firing. Loss of visibility (smoke, dispersion) reduces cohesion. Consistent across du Picq, Grossman's Vietnam data and Keegan's Somme.
- **Leaders** [V-du Picq]: masses "commanded and supervised by leaders with a definite mission". Keegan's Somme points to communication breakdown as the failure mode [S]. Leader presence is a modifier on cohesion recovery; no ratio is given anywhere in the read texts.
- **Group size** [U]: du Picq's relief-by-rank works with small files of 2-8 men; Marshall's "primary group" is cited by Keegan [S]. No measured group-size effect was found. Treat as an assumption.
- **Time** [V-du Picq, S]: "these contests generally lasted but a short time" (front-rank contact); "physically and morally fatigued" accumulates within a contact. Pharsalus contact "some four hours" is du Picq's inference (see `dupicq_battle_studies.md`). **No source read here shows fear habituating or accumulating over hours of a formed standoff.** Du Picq's "dose" comparison is rhetorical. Treat "fear accumulates vs habituates" as **[U]**, and do not hard-code either.

---

## Mechanisms a sim should model

Each row: evidence, and whether the mechanism **accumulates** (grows with time or exposure), **decays** (recovers), or is a **trigger** (discrete event).

| # | Mechanism | Evidence | Type |
|---|---|---|---|
| M1 | **Rear-rank moral pressure while waiting.** Men not engaged but within sight of the front accrue anxiety; they break when their turn is delayed too long or when the front rank visibly fails. | du Picq rear-rank passage [V]; Keegan Waterloo rear-first [S] | Accumulates while idle in sight of combat; releases on relief or on front collapse |
| M2 | **Front-rank physical and moral fatigue.** Each bout of contact reduces effectiveness; the less fatigued side wins at equal morale. | du Picq "least fatigued always won" [V]; Taylor's exhaustion critique [S] | Accumulates per contact; resets on relief |
| M3 | **Relief by rank.** Replacing the front rank restores the fighting front; formations that relieve frequently sustain longer contact. | du Picq [V] | Decay/reset of M2 and of local fatigue |
| M4 | **Flank and rear exposure triggers contagion.** A unit taken in flank or rear loses ground and fear spreads to neighbours. | du Picq flank passage [V] | Trigger; spreads to adjacent units, decays with distance |
| M5 | **Rear-of-column first dissolution.** Rear elements of a deep column break before exposed front elements. | Keegan Waterloo [S] | Trigger that propagates from rear to front |
| M6 | **Visibility and cohesion.** Seeing comrades and the enemy sustains willingness to fire and advance; isolation or smoke lowers it. Firing is conditional on seeing the enemy. | Grossman's Vietnam Glenn critique [V]; du Picq "more men think themselves isolated" [V] | Modifier; decays when visibility is lost, restores when it returns |
| M7 | **Leader presence and communication.** Cohesion recovery is faster under supervision; loss of communication stalls attacks. | du Picq [V]; Keegan Somme [S] | Modifier on recovery rate |
| M8 | **Social-status break (Agincourt-type).** Units of high status may withdraw from low-status killers; not a casualty effect. | Keegan Agincourt [S] | Trigger; scenario-dependent. Use with caution; one case only |
| M9 | **Casualty-rate break.** Losses concentrated in a short window break units faster than the same losses spread out. | Existing `morale_cohesion.md` inference [M]; no primary read here | Accumulates in a window; decays between windows [M] |
| M10 | **Non-firing / non-engagement.** A fraction of men do not fire. Model as a conditional on visibility and cohesion (M6), not a fixed ratio. | Grossman/Glenn [V, conditional]; Marshall percentages rejected [V-Spiller] | Modifier on fire rate |
| M11 | **Confrontational tension and forward panic** (Collins). Tension blocks violence at the face-to-face stage; late breaks push forward into the enemy. | Collins [M, unread] | Trigger at contact; **verify before use** |
| M12 | **Habituation over hours of standoff.** Whether fear accumulates or habituates across a long standoff is unresolved. | No direct source read; du Picq rhetoric only | **[U]**; implement as a switchable option, default to no habituation |

**Emergent duration:** The sim should not encode battle-specific durations. Contact duration should fall out of M2 (fatigue), M3 (relief), and the break triggers M4, M5 and M9. Pharsalus-scale "several hours" is a calibration target only [S].

## Parameter table (numbers where they exist)

| Parameter | Value | Source | Tag |
|---|---|---|---|
| Contact (front-rank) duration | "a short time"; no number | du Picq [V] | Qualitative |
| Pharsalus melee duration | "some four hours" | du Picq inference, see `dupicq_battle_studies.md` | [V-src, inferred] |
| Marshall fire ratio (WWII) | ≤25%, ~15% | Spiller/Marshall, see `morale.md` | **Do not use** (critiqued [S]) |
| Marshall exaggeration of numbers/distances | 20-50% | Williams 1990 via Wikipedia | [S] |
| Glenn Vietnam firing rate | 95%, conditional on seeing the enemy | Grossman [V-src] | Use only as conditional |
| Rowland degradation under fire | ~1/7 to 1/10 | Existing `morale_cohesion.md` (secondhand) | [S] |
| American division losses still fighting | up to 200% of strength | Taylor on Keegan [S] | [S], unverified |
| Casualty-rate break threshold | none in any read text | [U] | Assumption only |
| Fear budget | "one hour in Turenne's day" vs "five minutes" | du Picq rhetoric [V-src] | Not a rate; do not use |

## Open items

1. Read Collins 2008 (or a review quoting his terms) and replace all [M] tags in §1 and M11.
2. Read Keegan 1976 primary (library copy) for crushes and rear-rank passages; the archive copies are restricted.
3. Read Spiller 1988 pp. 66-71 for the specific critique, and Jordan 2002 p. 137.
4. Find a primary account on habituation/fear across long standoffs (e.g., Napoleonic or Civil War regimental records) to resolve M12.
5. Check Grossman's conditioning claims against a primary study before any coefficient; they stay out of parameters.

## Sources

- du Picq, *Battle Studies*: local copy `/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/dupicq2/dupicq.txt`
- Grossman, *On Killing* (2014): archive.org identifier `on-killing-the-psychological-cost-of-learning-to-kill-in-war-and-society-2014`
- Keegan, *The Face of Battle*: archive.org `faceofbattle1976keeg` and `faceofbattle0000keeg` are access-restricted (not read).
- Taylor, "Michael Taylor on John Keegan's The Face of Battle: A Retrospective" (acoup.blog, 2023-03-31): https://acoup.blog/2023/03/31/michael-taylor-on-john-keegans-the-face-of-battle-a-retrospective/
- Wikipedia, "S. L. A. Marshall" and "Randall Collins" (summaries only).
- Spiller 1988: https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf (pp. 63-65 read earlier; later pages not extractable in this run).
