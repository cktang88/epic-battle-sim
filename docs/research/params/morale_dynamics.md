# Morale over the course of a battle: dynamics for the sim

Scope: how formed troops' morale moves during a battle (hours), ancient to Napoleonic. Focus is on time-dependence: success, failure, habituation, standoff wear, recovery, and leadership. Existing notes (`morale.md`, `combat_psychology.md`, `../morale_cohesion.md`) are not repeated except where a point is new or corrected here.

Grades: **[V]** = primary text read in this run (local du Picq copy, or archive.org/Marbot memoir). **[S]** = secondary (Wikipedia wikitext, or a source quoted in an existing repo note). **[M]** = my inference. **[U]** = unresolved.

## 0. Source status (read first)

| Source | Status | Use |
|---|---|---|
| du Picq, *Battle Studies*, local copy `scratchpad/dupicq2/dupicq.txt` | [V] | Lines ~1125-1146, ~1555-1560, ~1618-1626, ~1960-1972, ~3620-3628, ~3768-3780, ~3960-3982 |
| Marbot, *Memoirs* (English trans.), vol. II, archive.org `TheMemoirsOfBaronDeMarbotVolII` | [V] memoir | Wagram (July 1809) narrative; Spain narrative. Memoir, self-serving, not a dataset. Vol. I read for context only (no battle material). |
| Wikipedia, Battle of Eylau (wikitext) | [S] | Night fight, food, standoff |
| Wikipedia, Battle of Pharsalus (wikitext) | [S] | Cavalry collapse, Pompey's loss of will, casualty claims. Several statements carry "citation needed" tags. |
| Clausewitz, *On War* (Graham/Howard) | **NOT read.** archive.org `onwar0000clau`, `onwar0003carl`, `onwartrbyjjgrah00claugoog_202603` return 401/404 (restricted). | Book 3 Ch. 3 "Moral Forces" still unchecked. |
| Marshall, Keegan, Grossman | Covered in `combat_psychology.md`; not re-read. | Not used for numbers here. |
| Dupuy (1979) exhaustion/reinforcement rules; Rowland (1986/2006) degradation | Not fetched in this run. Repo summaries in `morale.md` only. | Quoted as [S] below. |

No primary source here gives a rate of morale change per hour. Every number in this file is either a [S] figure from an existing repo note, or is absent.

---

## Q1. Does success raise morale? Does failure lower it beyond losses?

**Yes, with an asymmetry: success is mostly measured as the enemy's loss of morale, and it is two-way.**

- **Moral ascendancy is mutual and tied to close contact.** du Picq [V]: "Even by advancing you affect the morale of the enemy. But your object is to dominate him and make him retreat before your ascendancy, and it is certain that everything that diminishes the enemy's morale adds to your resolution in advancing." The same passage: "If he closes with you in spite of your superiority in means of destruction, the morale of the enemy mounts with the loss of your confidence. His morale dominates yours. You flee. Entrenched troops give way in this manner."
  - Model implication: advancing into close range is itself a morale event (for both sides). Superior firepower does not protect against an enemy that closes.

- **Failure of a decisive element lowers the whole army's will, beyond losses.** du Picq [V] on Pharsalus: Pompey's army "counted on a cavalry corps turning and taking Caesar in the rear... his enemy, who saw the failure of the means of action he counted on, was demoralized, beaten, lost fifteen thousand men put to the sword (while Caesar lost only two hundred)."
  - **Check the number.** Wikipedia [S] gives Caesar's own claim of about 200 losses, and Appian's figures of up to 1,200 Caesarean and 6,000 Pompeian dead. du Picq's "fifteen thousand" is **not** matched by Appian. Do not use du Picq's figure as a calibration target. [V for the quote; S for the disagreement]
  - Wikipedia [S] on the collapse sequence: Pompey's cavalry was beaten after a hidden fourth line hit it, the fleeing cavalry left the left legion wing exposed, the third line of veterans attacked and broke that wing, then "Pompey lost the will to fight as he watched both cavalry and legions under his command break formation and flee." The sequence is cavalry-first, then infantry, then command. Several steps carry "citation needed" tags.

- **Success raises morale of the winning side, most visibly in a counter-attack.** Marbot [V, memoir] on Wagram (July 1809): Viennese onlookers celebrated the Austrian right "rolling back our left" and the crowd's joy was described as kindling "the courage of their troops, who were winning at that point, but there only." The Prince de Ligne's comment reverses that: "Do not rejoice just yet; in less than a quarter of an hour the Archduke will be beaten. He has no reserves." Model implication: a local win is not a durable morale gain if the reserve is gone. [V-memoir, one case]

- **Failure beyond losses: evidence is qualitative.** Marbot [V] on his own unit at Wagram: "to speak to our demoralised soldiers" after a cavalry break of Boudet's division, and the Archduke's reply when the Austrian centre was shaken: "to restore the shaken courage of his men." These describe morale failure after a local reverse without a loss count. No rate is given.

- **Quantitative:** none in any read source. The repo's "Dupuy exhaustion" and "reserves +0.1/day" rules concern exhaustion, not morale (see `morale.md` §0, [S]).

**Model:** morale transfer on success/failure should be a one-time shock on the losing side tied to the moment a decisive element fails (cavalry flank, reserve, command), plus a decay to the winner once the local advantage is exhausted. Do not make it a function of casualty counts alone.

---

## Q2. Habituation vs accumulation over hours

**Unresolved in the read sources. The only qualitative evidence favours experience as a quality difference, not as a time-dependent process.**

- **Experience as a quality difference** [V, memoir]. Marbot on the Spanish campaign: "The officer and men of the Young Guard had shown much courage; if I had had only recruits we might well have suffered a disaster." The difference is in the troop class, not in exposure over the day.

- **Accumulation during waiting, before contact** [V]. du Picq: "oblige them to march for days and weeks to arrive at the battle ground, and on the day of battle oblige them to wait minutes, hours, to deliver it... physical fatigue and the mental anguish that precede action have lowered their morale, how much less eager to fight they are than a month before." This is the strongest time-dependence statement in the read texts. It is about waiting and approach, not about the fight itself.

- **Rhetorical "fear budget"** [V-src, not re-checked here]. The repo's `combat_psychology.md` cites du Picq's "one must swallow in five minutes the dose that one took in an hour in Turenne's day." It is a rhetorical contrast, not a rate. Do not use as a parameter.

- **Habituation over hours of fire: no primary evidence.** Marbot describes soldiers' own rule of thumb at Wagram: "straw-fire had killed nearly as many as gun-fire" [V, memoir]. That is about a hazard (burning fields), not about getting used to it.

- **Secondary (repo):** Holmes (1985), per `../morale_cohesion.md`, describes a gradual "battle sickness" accumulating over days. No figure or primary check [S/U].

**Model:** the defensible position is **accumulation during waiting and approach** (du Picq) and **a quality-class effect of experience** (Marbot). Habituation during contact is unresolved; keep it as an option, defaulting to no habituation, as `combat_psychology.md` (M12) already recommends.

---

## Q3. Stand-offs: do both sides wear down equally, or the less disciplined faster?

**du Picq [V] on a melee that stopped by mutual exhaustion** (his Breton/English account, the Combat of the Thirty, reconstructed in the local text around lines 1960-1972):

> "With like morale, the least fatigued always won." ... "The battle had lasted up to exhaustion without loss by the English! Without Montauban the battle would have been terminated by complete and mutual exhaustion and without further losses. For the greater the fatigue, the less strength remained for piercing the armor."

- Reading: at equal morale, relief and fatigue differential decides. Mutual exhaustion can end a contact with few further losses. This is a **fatigue-differential** model, not a morale-differential one.
- du Picq's claim of lower discipline failing faster is in the *Pharsalus* and *Cannae* contagion passages and the rear-rank passage (`combat_psychology.md` M1, M4), not here. No read source gives a "less disciplined breaks faster in a stand-off" rate.

**Eylau (7-8 February 1807) [S, Wikipedia]:** a stand-off that ended with both sides "exhausted but evenly matched" and no decisive break. Both armies spent the night in the open and fought a day-long artillery duel. Night fighting in the town "resulting in about 4,000 casualties to each side." The article describes the Russians' food shortage as the product of "habitual disorganization," and the French shortage as due to roads, weather and crowding. [S]

- Reading: an equal-loss stand-off came out of different causes of exhaustion. The less organised side (Russians, by this account) was not visibly weaker in the morale sense; the logistics were different. This points to **supply and organisation as separate inputs to fatigue**, not to morale alone.

**Model:** stand-off wear should be driven by fatigue per side (fatigue differential and supply state), with morale changing only when fatigue crosses a threshold or when a discrete shock happens (flank, night attack, command loss). Equal time does not imply equal morale loss.

---

## Q4. Recovery: lulls, food, water, rest, night

- **Night and recovery** [S, Eylau]: "most of the French spent the night in the open, as did all of the Russians. Both sides did without food." No recovery rate is given. The night's effect on morale is not described.
- **Rest and relief** [V du Picq]: relief by rank, with the rear rank taking the front, "to make easiest a succession of efforts by assuring the relief by ranks." Relief is the recovery mechanism du Picq describes within a contact. [V]
- **Dupuy exhaustion and reserve recovery** [S, via `morale.md` §0; Dupuy 1979 pp. 223-224 not read]: exhaustion drops 0.05 per day of combat, floor 0.5; reserves recover 0.1 per day. These are daily (campaign-level), not hourly, and are about exhaustion, not morale. Do not apply to morale per hour.
- **Rally after a lull, leader-driven** [V, Marbot]: the Archduke's address to dragoons at Wagram, which led them to "stop Oudinot's grenadiers" and then charge, recapturing 2,000 prisoners and five colours. The recovery came from a successful counter-attack after a leader's address, not from rest. [V-memoir, one case]
- **Rally time:** no primary evidence in this run. `morale.md` and `morale_cohesion.md` give design values (10-30 min to Wavering, 30-90 min to Steady). These are not sourced and should stay marked as design choices.

**Model:** recovery should come from (a) relief/rank rotation, (b) a successful local counter-attack, (c) leader presence; not from elapsed time alone. Night and food are an **exhaustion** input and should slow fatigue recovery; their morale effect is unquantified. [U for rates]

---

## Q5. Leaders: presence, example, speeches, death, absence

- **Leader address restores a shaken unit** [V, Marbot]: at Wagram, the Archduke's address "kindled the dragoons" and produced a counter-charge (see Q4).
- **Leader presence as example** [V, du Picq, from the local text around line ~1555]: a colonel "had arms taken at once and disposed the regiment... He himself, stood in the road to put heart into his troops by his attitude, they having been a little startled by this surprise and the baptism of fire which they received under such disadvantageous circumstances." He was then wounded by a shell, and the same shell killed a battalion commander. The excerpt does not report the morale effect of the wounding; the battle is not named in the excerpt. [V, anecdote]
- **Leader loss of will as a trigger** [S, Pharsalus]: Pompey's loss of the will to fight on seeing his army break is described as the moment he withdrew. Wikipedia marks parts of this "citation needed." [S, unverified]
- **Leader absence/loss of contact** [S, Eylau]: "For several crucial hours, Bennigsen could not be found." Barclay was wounded and left the field; Lochet was killed. Absence of the commander delayed a decision. [S]
- **Leader death: no primary timeline.** The repo's `morale.md` placeholders (commander death = -15 cohesion in command radius) are design values, not sourced. [U]

**Model:** leader presence as an additive recovery term while present (conditioned on the leader being alive and in radius); a leader's address as a one-off shock-recovery event for shaken troops within a short radius; leader absence as a delay in command rather than a morale drop. The morale effect of leader death remains an assumption.

---

## Q6. Quantitative evidence and operations research

- **Dupuy exhaustion / reinforcement** [S, `morale.md`; Dupuy 1979 not read]: exhaustion -0.05/day (floor 0.5); reserves +0.1/day; reinforcement effect 1.0 (≥ half size), 0.5 (1/2-1/4), 0.25 (1/4-1/10). These are daily and campaign-level.
- **Rowland degradation** [S, Dupuy Institute summary via `morale.md`]: small-arms effectiveness "one-seventh to one-tenth of their theoretical effectiveness." Not read directly. Treat as advocacy-leaning.
- **Clark (1954) casualty thresholds** [S, Dupuy Institute]: mean battalion casualties about 40%; 15 of 43 exceeded 40% before breaking. Clark's own caveat: a fixed percentage is "a gross oversimplification". Not read directly.
- **Lanchester** (square/linear laws): no morale term; a morale model must sit on top of the attrition term (`morale.md`).
- **Helmbold**: not retrieved in this run.
- **Pharsalus casualty figures** [S, Wikipedia]: Caesar's own claim (≈200 losses) against Appian (≈1,200 / ≈6,000). The spread is itself the main quantitative lesson: contemporary casualty claims differ by a factor of 5 or more. [S]

**No primary source gives a morale-per-hour rate, a stand-off decay rate, or a rally rate.** Any such number in the sim is a design choice and should be labelled so.

---

## Mechanisms a sim should model

Each row: what it depends on, whether it accumulates, decays, or is a trigger, and any number with its source. "No number" means no source gives one.

| # | Mechanism | Depends on | Type | Number and source |
|---|---|---|---|---|
| D1 | **Mutual ascendancy at close range.** Advancing to close range raises morale for the side that closes and lowers it for the side that is closed on. | Range to enemy, firepower mismatch, nerve of the attacker | Trigger at contact; continuous while in close range | None. Qualitative, du Picq [V]. |
| D2 | **Decisive-element collapse.** Failure of a flank, cavalry wing, or reserve drops the morale of the army that relied on it, beyond losses. | Which element was counted on; whether it is visible to the rest | Trigger | None. Pharsalus [S]; sequence has "citation needed" tags. |
| D3 | **Command loss of will.** Commander who watches his army break may withdraw. | Commander's presence and the visibility of collapse | Trigger, one-time | None. Pharsalus [S, unverified]. |
| D4 | **Local-win fragility.** A local success raises the winner's morale only while reserves are present; loss of reserves reverses it. | Reserve availability; enemy reserve (Prince de Ligne at Wagram) | Decays when reserves are committed | None. Marbot [V-memoir] |
| D5 | **Waiting and approach erosion.** Hours in sight of the enemy before contact lower eagerness to fight. | Time in sight, prior march fatigue | Accumulates while waiting; resets on contact | None. du Picq [V] (qualitative only). |
| D6 | **Quality-class experience.** Trained and experienced units hold better than recruits under the same stress. | Unit class (guard, veteran, recruit) | Static modifier | None. Marbot's Young Guard vs recruits [V-memoir]. Factor design only. |
| D7 | **Fatigue differential decides stand-offs.** At equal morale, the less fatigued side wins; mutual exhaustion can end a contact with few losses. | Per-side fatigue, relief by rank | Accumulates per contact bout; resets on relief | Qualitative du Picq [V]. Dupuy exhaustion -0.05/day, floor 0.5 [S, daily, not per-hour]. |
| D8 | **Night and supply as fatigue inputs.** Night in the open without food slows recovery of fatigue on both sides; the less organised side is not automatically worse off. | Shelter, food, organisation | Accumulates overnight; decays with food and rest | None for morale. Eylau [S] qualitative. |
| D9 | **Relief by rank and reserve.** Replacing the front rank restores its fighting condition; committed reserves are no longer available for D4. | Rank structure, reserve position | Reset on relief | Qualitative du Picq [V]. |
| D10 | **Leader address and presence.** A leader's address to a shaken unit, followed by a successful counter-attack, can restore it. Presence in radius restores morale gradually. | Leader alive, in radius, unit's cohesion | One-off shock recovery (address); continuous while present (presence) | None. Wagram [V-memoir]. Presence rate: none. |
| D11 | **Command absence.** Loss of contact with the commander delays decisions (e.g., Bennigsen at Eylau); no direct morale loss is documented. | Comms, command radius | Delay, not morale | Eylau [S]. |
| D12 | **Leader death.** Effect on morale over time. | Leader's role, unit's cohesion | Trigger | **No primary source. Design value only.** |
| D13 | **Waiting for rallies after rout.** Rally after rout takes time; no primary timeline. | Officers, colours, distance | Decays with time under pressure | **No primary source.** Design values in `morale.md` [U]. |

**Open calibration:** none of D1-D13 has a per-hour rate in a read source. The only numeric anchors in the repo are casualty-based (Clark 40%, Albuera/Waterloo unit holds) and daily exhaustion (Dupuy). Keep any per-hour rates as labelled design values.

---

## Unresolved / to check primarily

1. Clausewitz, *On War* Book 3 Ch. 3 (Moral Forces) and Ch. 8 (on moral effects of defence): restricted on archive.org in this run. Try a library copy or a different translation.
2. Dupuy 1979 pp. 223-224: confirm the exhaustion and reinforcement numbers against the book.
3. Rowland (1986) RUSI article and *The Stress of Battle* (2006): primary text for the degradation factor and any time dependence.
4. Marbot Wagram chapters (July 1809): confirm the Archduke's address and the dragoon charge against a second memoir or a history of Wagram.
5. Pharsalus: verify the cavalry-collapse sequence and Pompey's "will" against Caesar BC III 93-99 and Appian (both primary, free). Cut the "citation needed" steps unless confirmed.
6. Eylau: verify the night fight and the Bennigsen absence against Wikipedia's cited Petre 1976 or Chandler 1966 (not fetched).
7. du Picq local text around line ~1555: identify the battle of the colonel anecdote.
8. Any source with a time-series of morale in a multi-hour battle (e.g., Napoleonic regimental returns, Civil War unit reports). None retrieved.

---

## Sources (this run)

- du Picq, *Battle Studies*: local copy `/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/dupicq2/dupicq.txt` [V]
- Marbot, *The Memoirs of Baron de Marbot*, vol. II (English translation): https://archive.org/download/TheMemoirsOfBaronDeMarbotVolII/TheMemoirsOfBaronDeMarbotVolII_djvu.txt [V-memoir]. Local copy `/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/moraletime/marbot2_djvu.txt`
- Wikipedia, Battle of Eylau (raw wikitext): https://en.wikipedia.org/w/index.php?title=Battle_of_Eylau&action=raw [S]. Local copy `.../moraletime/eylau.wiki`
- Wikipedia, Battle of Pharsalus (raw wikitext): https://en.wikipedia.org/w/index.php?title=Battle_of_Pharsalus&action=raw [S]. Local copy `.../moraletime/pharsalus.wiki`
- Clausewitz, *On War*, archive.org `onwar0000clau`, `onwar0003carl`, `onwartrbyjjgrah00claugoog_202603`: restricted or not found; not read.
