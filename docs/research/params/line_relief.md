# Line relief: the triplex acies and its analogues

Scope: how armies that fought in successive lines relieved a tired front line with a fresh one; what triggered
it, how long a line fought, how the passage was made, and which other armies did something comparable. It feeds
`Tuning::relief_k`, `Doctrine::relief`, `UnitTypeDef::last_reserve` (crates/sim/src/command.rs `relieve_lines`,
tactics.rs `covering_friend`).

Grades: **[V]** read in the source this session (primary text in translation or original, or the secondary work
itself); **[S]** read in a secondary summary of the work, not the work itself; **[M]** from memory, not
re-checked this session. Quotes are short; section numbers are the Loeb/LacusCurtius ones.

Related files: `melee_tempo_ancient.md` (Sabin JRS 2000, verified by OCR, Addendum), `melee_bouts_lulls.md`,
`combat_exertion.md` 2c (front-rank relief, earlier unsourced), `dupicq_battle_studies.md`, `reinforcement_morale.md` R6.

## 1. Roman: the manipular triplex acies

### 1.1 Primary texts

**Livy 8.8.9-13** [V] (Latin, The Latin Library):
- Hastati first: "Ubi his ordinibus exercitus instructus esset, hastati omnium primi pugnam inibant."
- The trigger is failure, not time: "Si hastati profligare hostem non possent, pede presso eos retro cedentes
  in intervalla ordinum principes recipiebant." If the hastati could not beat the enemy, the principes took them,
  falling back step by step, into the intervals of their ranks.
- "Tum principum pugna erat; hastati sequebantur." The principes fight; the hastati follow (behind).
- Triarii wait: "triarii sub vexillis considebant, sinistro crure porrecto, scuta innixa umeris, hastas suberecta
  cuspide in terra fixas ... tenentes" (kneeling under the standards, spears planted, like a palisade).
- Last reserve: "Si apud principes quoque haud satis prospere esset pugnatum, a prima acie ad triarios se sensim
  referebant; inde rem ad triarios redisse, cum laboratur, proverbio increbruit."
- Triarii close the intervals: "Triarii consurgentes, ubi in intervalla ordinum suorum principes et hastatos
  recepissent, extemplo compressis ordinibus velut claudebant vias unoque continenti agmine ... in hostem
  incidebant."
- Effect on the enemy: "id erat formidolosissimum hosti, cum velut victos insecuti novam repente aciem
  exsurgentem, auctam numero, cernebant."
- Caveat: Livy describes the order of 340 BC; the passage is antiquarian and its details (numbers per
  vexillum, rorarii, accensi) are disputed. The relief principle agrees with Polybius' battle narratives below.

**Polybius 6.21-23** [V] (LacusCurtius, Paton): describes the classes (velites, hastati 1,200, principes 1,200,
triarii 600 "always the same") and arms (triarii with hastae, not pila). It does **not** describe the order of
battle or relief; the brief's citation of 6.21-23 for "the order of the lines" is only for the classes.

**Polybius 14.8.5** [V] (Great Plains, 203 BC): "Scipio simply followed the usual Roman practice of placing the
maniples of hastati in front, behind them the principes, and hindmost of all the triarii." 14.8.11: once the wings
gave way the Celtiberians were "surrounded by the principes and triarii" (the rear lines used to envelop, not to
relieve).

**Polybius 15.9.7** [V] (Zama, 202 BC): "In front he placed the hastati with certain intervals between the maniples
and behind them the principes, not placing their maniples, as is the usual Roman custom, opposite to the intervals
separating those of the first line, but directly behind these latter at a certain distance owing to the large
number of the enemy's elephants." So the usual custom is the quincunx (principes behind the hastati's intervals);
at Zama the maniples were in files with open lanes.

**Polybius 15.13-14** [V] (Zama, the infantry fight):
- 15.13.1: "the mercenaries at first prevailed by their courage and skill, wounding many of the Romans".
- 15.13.7: the Carthaginians "even threw the cohorts of the hastati into confusion, but the officers of the
  principes, seeing what was happening, brought up their ranks to assist" -- the second line closed up in support,
  on the initiative of its own officers; no passage of lines is described.
- 15.13.9-10: "Hannibal did not allow the survivors in their flight to mix with his own men ... ordering the
  foremost ranks to level their spears against them, prevented them from being received into his force. They were
  therefore obliged to retreat towards the wings."
- 15.14.3: Scipio, "after conveying the wounded to the rear and recalling by bugle those of the hastati who were
  still pursuing ... making the principes and triarii close up on both wings ordered them to advance over the dead."
- 15.14.6: "As they were nearly equal in numbers as well as in spirit and bravery ... the contest was for long
  doubtful" until Masinissa and Laelius returned (15.14.7).
- Reading: at Zama the second and third lines were used to support and then to extend the front, not to relieve
  the hastati by passage. A relief model should therefore produce few or no relief passages at Zama.

**Polybius 3.113.3** [V] (Cannae, 216 BC): Varro placed "the maniples closer together than was formerly the usage
and making the depth of each many times exceed its front". 3.115: the legions "crowded up from the wings to the
centre". With intervals closed, passage of lines is physically hampered; no source describes relief at Cannae.

**Polybius 18.30.6-8** [V]: each Roman "occupies a space of three feet in breadth" and "must be at a distance of at
least three feet from the man next him in the same rank and those in front of and behind him" (open order, which
is what lets files pass one another). **18.24.10** [V] (Cynoscephalae): "Flamininus, having received his advanced
force into the gaps between the maniples, fell upon the enemy" -- passage through the intervals, here of light
troops.

### 1.2 Caesar: the cohortal duplex and triplex acies

- **BG 1.25** [V] (against the Helvetii): "The Romans wheeled, and advanced in two divisions, the first and second
  line to oppose the part of the enemy which had been defeated and driven off, the third to check the fresh
  assault." The third line was the reserve that met a new threat.
- **BG 1.52** [V] (Ariovistus): young Crassus, "as he could move more freely than the officers who were occupied in
  and about the line of battle, ... sent the third line in support of our struggling troops." The decision to
  commit a rear line was a commander's, taken by someone who could see the fight -- commander presence matters.
- **BC 1.45** [V] (Ilerda, 49 BC): "cohorts were continually being sent up to them ... so that the unexhausted were
  always taking the place of the exhausted. Caesar was obliged to adopt the same course of withdrawing the exhausted
  and sending up supporting cohorts to the same place." 1.46: "When they had fought in this way continuously for five
  hours". Cohort-by-cohort relief in a confined front, on both sides.
- **BC 3.89** [V] (Pharsalus): Caesar "withdrew individual cohorts from the third line and out of these constructed a
  fourth line"; "he commanded the third line and the whole army not to join battle without orders from himself, ...
  he would give the signal with a flag."
- **BC 3.93** [V]: the first line ran forward, "spontaneously checked their speed and halted in about the middle of
  the space, so that they might not approach the foe with their vigour exhausted"; pila, then swords.
- **BC 3.94** [V]: "Caesar ordered the third line, which had been undisturbed and up to that time had retained its
  position, to advance. So, as they had come up fresh and vigorous in place of the exhausted troops ... the
  Pompeians could not hold their ground". The third line's relief was ordered by the commander-in-chief at the
  decisive moment, not a routine drill. Caesar does not describe a relief by the second line at Pharsalus.

### 1.3 Modern work

- **Sabin, "The Face of Roman Battle", JRS 90 (2000)** [V via OCR, see melee_tempo_ancient.md Addendum]: the
  stand-off at a few yards punctuated by "brief and localized" flurries that end when one side "got the worst of the
  exchange" (p. 14); lulls in which the sides "catch their breath and replace wounded front-rankers" (via
  Goldsworthy; Appian BC 3.68); rear lines held "back outside javelin range at first", the second line moving "up
  smoothly into the intervals in due course, either to fight alongside the first line or to take over the burden of
  the combat", rear lines "insulated from the wearing-out process" (p. 15-16). Breaks from a breach, the general's
  death or "the sheer accumulation of casualties and fatigue" (p. 15). Crowding with no room to step back gives
  one-sided slaughter, as at Cannae (p. 15). No number for bout or lull length.
- **Goldsworthy, The Roman Army at War 100 BC-AD 200 (1996), ch. 5** [M]: fighting in pulses with lulls; the rear
  lines fed in as reinforcement or relief at the general's or the legate's order; relief and reinforcement are often
  indistinguishable in the narratives. Not re-read this session.
- **Zhmodikov, "Roman Republican heavy infantrymen in battle (IV-II c. BC)", Historia 49 (2000) 67-78** [S]: pila used
  throughout the fight, long missile exchanges; summaries say he doubts that melee troops withdrew through the rear
  lines in contact, so the change-overs must have happened during the missile phases / pauses (search summaries,
  acoup.blog citing fn. 31; the article itself not read).
- **Wheeler, "The legion as phalanx", Chiron 9 (1979)** [M]: the legion often fought as a continuous line; Wheeler
  stresses that the triplex acies was a deployment of reserves, and that rotation as drill is poorly evidenced.
- **Koon, Infantry Combat in Livy's Battle Narratives, BAR 2071 (2010)** [S]: lexical study of Livy's combat verbs and a
  refined model of the Roman infantry fight; publisher and JRS review summaries only; its treatment of relief not
  read.
- **Taylor, "Roman infantry tactics in the mid-Republic: a reassessment", Historia 63 (2014)** [S, via ACOUP
  2024-02-09]: from the Ahenobarbus relief and the texts, the intervals between maniples were "never fully closed up",
  about **10-20 m**; the intervals funnel the retiring hastati back to their standards "without disrupting the
  principes". (This is the article the brief calls "Visual evidence for the Roman manipular formation".)
- **The quincunx debate** [S/M]: whether the principes covered the hastati's intervals (Polybius 15.9.7, "the usual
  Roman custom" [V]) and whether the intervals stayed open in contact (Taylor: yes; Sabin: gaps covered by deterrence;
  older views, e.g. Delbrück [M], that the first line closed its intervals before contact and relief was by the front
  line falling back). The model does not take sides on closure: the intervals are whatever the scenario deploys, and
  the passage time grows where they are missing.

### 1.4 Answers to the brief's questions

| Question | Answer | Grade |
|---|---|---|
| What triggered relief? | The front line failing to beat the enemy ("profligare non possent", Livy 8.8.9); exhaustion and losses ("the unexhausted ... taking the place of the exhausted", BC 1.45; "fresh and vigorous in place of the exhausted", BC 3.94); for the triarii, both lines failing (Livy 8.8.11). | [V] |
| Who ordered it? | Officers on the spot (Polybius 15.13.7, the principes' officers) or the commander (BC 3.89, 3.94 the flag signal; BG 1.52 Crassus, who could see). | [V] |
| How long did a line fight before relief? | No source gives a number. Fights lasted hours (Livy several hours, Vegetius 3.9 two or three, BC 1.46 five hours of cohort relief; via Sabin [V]). Pydna was over in about an hour (Plut. Aem. 22 via Sabin). | [V] for durations, none for the interval |
| How was it executed? | The relieved line fell back "pede presso" (step by step, facing the enemy) into the intervals of the next (Livy 8.8.9); the triarii closed their intervals after receiving both lines (8.8.12); the second line moved up "into the intervals" (Sabin p. 15). | [V] |
| In lulls? | Sabin and Goldsworthy put replacement in the lulls ("catch their breath and replace wounded front-rankers") [V via Sabin]; Zhmodikov (as summarised) puts it in the missile phases [S]. No primary text says "in a lull" explicitly. | [V]/[S] |
| Vulnerable moment? | Implied by the need to retire "pede presso" and by Hannibal's refusal (15.13.9) to admit fugitives through his line, which would have disordered it. | [V] (implied) |

## 2. Others: only where documented

| Army | Practice | Evidence | Used in the model |
|---|---|---|---|
| Greek hoplites (general) | No rank or unit relief within the open-field phalanx; depth was for weight and morale, the rear ranks replaced the fallen. The othismos debate (Hanson vs Krentz, van Wees) is unresolved. | van Wees, Greek Warfare (2004) [M]; Schwartz, Reinstating the Hoplite (2009) [M] | No doctrine |
| Greeks at Thermopylae, day 2 | Relief by contingent in a confined front: "The Hellenes, however, stood ordered in ranks by nation, and each of them fought in turn, except the Phocians" (Hdt 7.212.2, Godley). 7.211: Spartan feigned flights turning on disordered pursuers. | [V] | Preset `greek_contingents_in_turn` (relief on). Not applied: scenarios/thermopylae.json is the third day, when all went out together beyond the wall (Hdt 7.223), and it contains no scripted rotation. |
| Macedonian, Gaugamela | A second line behind the phalanx with orders to face about if the army was surrounded (Arrian, Anab. 3.12.1) -- a reserve facing a new threat, not relief. | [M] | No |
| Carthaginian, Zama | Three lines; the third refused to let the fleeing first line through and levelled spears (Polyb. 15.13.9-10). Not a relief system. | [V] | No (fugitives are already blocked by formed friends: movement.rs clear_step) |
| Byzantine | Strategikon (c. 600) book 2: cavalry in a first and second line, the second to receive and rally broken first-line units, with flank guards and reserves. | [M] (Dennis tr. not retrieved) | No battle in the suite |
| Medieval | Successive "battles" (divisions). At Agincourt the French second battle pressed into the first (compression_crush.md) -- the opposite of relief. | [V in compression_crush.md] | No |
| Swiss / Landsknecht | Three squares (Vorhut, Gewalthaufen, Nachhut) in echelon, each a fighting body; not relief by passage. | [M] | No |
| Spanish tercio | Musketeer sleeves relieved rank by rank (countermarch fire), not unit relief. | [M] | No |
| Linear / Napoleonic | Two lines ~200-300 paces apart; the "passage of lines" drill let a second line relieve the first through intervals; Wellington's second line behind the reverse slope. Drill manuals not retrieved this session. | [M] | No |

## 3. Model (relief_k)

1. **Doctrine, not script.** `Doctrine::relief = true` in the presets `roman_manipular` and `roman_triarii`
   (crates/sim/data/ancient.json); `roman_triarius` has `last_reserve = true`. Every scenario that uses these presets
   (cannae, cynoscephalae, pydna, zama, pharsalus) gets the behaviour; no scenario sets it.
2. **Supports.** A formed body of a relief doctrine whose path to its enemy is covered by a formed body of its own
   command keeps station behind it, at the gap it was drawn up at (Sabin p. 15-16; Livy 8.8.10). A body behind an
   interval is covered when the interval is no wider than the covering body's front (quincunx; Polybius 15.9.7).
   The covering body must belong to a line drawn up ahead (a neighbour of the same line that has got ahead does not
   make a body halt), or the body must already have been relieved.
3. **Trigger (a formula, no thresholds).** With the engine's push pressure P (front men, front-band fatigue, morale
   state, cohesion, depth, armour: `melee_power`), F's share against its enemy E is s_F = P_F/(P_F+P_E). F asks for
   relief when s_F <= 1/2 ("profligare non possent": not winning) and a body R wholly behind it would do better,
   s_R > s_F. The half is the balance point of the contest, not a fitted constant. Fatigue, losses (men), being driven
   back (cohesion and morale fall with ground given and bouts lost) and the relievers' freshness are all inside P,
   counted once.
4. **Which bodies.** Relievers come from F's own command, from a line drawn up behind F's (the deployment
   geometry), standing as supports and not yet relieved themselves; a relieved body follows behind ("hastati
   sequebantur") and is not sent in again by the relief. Relief between separate scenario commands (Pharsalus'
   lines) is left to the scripted commander's orders.
5. **Triarii last.** A `last_reserve` body is chosen only when no other body behind F does better (Livy 8.8.11).
6. **Order latency.** The condition must hold for the command's processing time (era, echelon depth, leader skill:
   `base_processing_min`) plus the signal's travel from the nearest living leader up the chain (voice/trumpet at
   30 m/s within 250 m, else courier) -- the same terms as `send_order`. Commander presence enters through the
   distance and skill (BG 1.52).
7. **Execution is physical.** Only in a lull (Sabin; Goldsworthy; Appian BC 3.68), and only if the relievers can march
   up at the quick step (movement.rs: 1.44 x walk) and the front pass back before the lull ends: pass time = gap /
   v_quick + (blocked share of F's front) x (R's formation change time). The blocked share is the larger of the lateral overlap
   of F's front with formed friendly bodies between F and R's line and of R's front with formed friendly bodies
   (other than F) on its way up to F's line: zero for a true quincunx, one for maniples in file (Zama) or closed
   intervals (Cannae). R advances straight forward to F's line; F withdraws to R's line ("pede
   presso", Livy 8.8.9) and then rejoins its command's order. No fixed time, no fixed threshold.
8. **Vulnerable moment.** Not added as a separate term: a passage is only started when it fits in the lull, and
   if the enemy comes on, the bodies are caught moving (Withdraw / moving to contact), which the melee code already
   treats.

## 4. Scenario audit

| Scenario | Doctrine | Deployment vs sources | Scripted fake rotation? |
|---|---|---|---|
| zama | roman_manipular (hastati, principes), roman_triarii | Maniples in files behind one another with open lanes (Polybius 15.9.7) -- as the source. | No. The later principes/triarii orders extend the line to the wings (Polyb. 15.14.3), which is correct. |
| cannae | roman_manipular on each wing/centre command | Deep maniples, intervals nearly closed (Polyb. 3.113.3) -- as the source; principes directly behind hastati (no quincunx offset), consistent with closed intervals. | No. |
| cynoscephalae | side roman_manipular | Quincunx: principes offset by half a spacing; triarii aligned with hastati. Legio I and ala dextra principes are in the tribune's detachment (Polyb. 18.26), correctly. | No. |
| pydna | side roman_manipular | Quincunx as at Cynoscephalae. | No. |
| pharsalus | roman_manipular on every cohort line (both sides) | Three lines of cohorts (BC 3.88-89); first-line cohorts 46 m wide on 52 m spacing, so the intervals are small. | **Yes, partly.** cae_l2/cae_c2/cae_r2 "Second line goes in to support the tiring first line (triplex acies)" fire on `fatigue_above 0.5` or 20% routed: a constant threshold standing in for relief, with no source (Caesar does not describe a second-line relief at Pharsalus). The third line's order (BC 3.89, 3.94) is a documented commander's signal and is legitimately scripted, though its trigger is also a proxy. Each line is its own command, so relief_k (same-command relief) does not replace these orders. Left unchanged; recommendation in the report. |
| thermopylae | spartan_phalanx | Final day only. | No RotateLines order is used (grep: no scenario uses `rotate_lines`); the Persian "second division relieves the first" order (wave2 on wave1 engaged) is a scripted follow-on wave, not a documented relief. |

## 5. Open items

- Goldsworthy ch. 4-5, Wheeler 1979, Koon 2010, Zhmodikov 2000 not read directly.
- No number exists for how long a line fought before relief; the model has none.
- Strategikon book 2 and the 1791 Reglement "passage des lignes" not retrieved.
