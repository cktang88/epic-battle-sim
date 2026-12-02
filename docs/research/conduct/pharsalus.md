# Conduct Research: Pharsalus (9 August 48 BC, Republican calendar)

Purpose: a per-contingent, per-phase reference for the Pharsalus scenario (`scenarios/pharsalus.json`). The scenario tests four things: (a) the Roman *triplex acies* with the third line held back and committed later; (b) Caesar's improvised fourth line of six cohorts, placed obliquely behind his right to meet Pompey's cavalry; (c) Pompey's order for his infantry to stand and receive the charge; (d) pre-battle plans written as conditional orders.

Confidence tags: [H] stated in a primary text read this session; [M] secondary source or an inference from a primary text; [L] contested, or a design estimate. "Design" marks a number chosen for the sim that is not found in a source.

---

## 0. Source status and what was read

| Source | Read this session? | Notes |
|---|---|---|
| Caesar, *Bellum Civile* 3.4, 3.84-99 (W. A. McDevitte & W. S. Bohn translation, `classics.mit.edu/Caesar/civil.mb.txt`) | Yes, in full for 3.84-99, and 3.4 for Pompey's auxiliaries | Chapter numbers as the MIT text gives them. Caesar is a participant and is partisan, both on his own losses and on Pompey's. |
| Plutarch, *Caesar* 42-46 (Loeb, Perrin; LacusCurtius `Plutarch/Lives/Caesar*.html`) | Yes | Gives Asinius Pollio's figure of 6,000 Pompeian soldiers dead (46.3). |
| Plutarch, *Pompey* 67-72 (Loeb, Perrin; LacusCurtius `Plutarch/Lives/Pompey*.html`) | Yes | Gives 3,000 men for the fourth line (71.4). Puts Pompey on the *right* wing (69.1), against Caesar 3.88. |
| Appian, *Civil Wars* 2.70-82 (Loeb, White; LacusCurtius `Appian/Civil_Wars/2*.html`) | Yes | Puts the field between Pharsalus and the Enipeus (2.75). Gives 3,000 men for the ambush force (2.76) and the alternative Caesarian loss of 1,200 (2.82). |
| Wikipedia, "Battle of Pharsalus" (raw wikitext, fetched today) | Yes | Used for modern estimates (Goldsworthy 2006, Greenhalgh 1981, Sheppard 2006, Delbrück, Holmes 1908, Morgan 1983, Brunt 1971). These modern works were NOT read directly; figures cited through Wikipedia are tagged [M]. |
| Frontinus 2.3.22, Orosius 6.15, Lucan, Eutropius | No | Mentioned by Wikipedia only. |

All downloads were kept in the session scratchpad and treated as data.

---

## 1. Numbers: where the sources agree and where they conflict

| Quantity | Caesar BC | Plutarch | Appian | Modern (via Wikipedia) | Sim value |
|---|---|---|---|---|---|
| Caesar's legionaries on the field | 80 cohorts, 22,000 (3.89) [H] | 22,000 (Caes. 42.4; Pomp. 69.5) [H] | ~22,000 incl. ~1,000 horse (2.70) [H] | 22,000 legionaries [M] | 80 cohorts x 275 = 22,000 |
| Caesar's camp guard | 2 cohorts (3.89) [H] | — | 2,000 oldest men (2.75) [H] | — | not on the map (does not fight) |
| Caesar's cavalry | 1,000 (3.84) [H] | 1,000 (Caes. 42.3) [H] | ~1,000 (2.70) [H] | 1,000 Gallic and German horse [M] | 1,000 |
| Caesar's light foot | picked *antesignani* trained to fight among the horse (3.84) [H]; no count | — | Dolopian, Acarnanian, Aetolian light troops (2.70) [H]; no count | "no more than a few thousand" [M] | 400 antesignani with the horse (design) |
| Fourth line | one cohort from each of six legions of the third line (3.89, 3.93) [H] | 6 cohorts (Caes. 44.3); 3,000 men (Pomp. 71.4) [H] | 3,000 picked foot (2.76) [H] | — | 6 cohorts x 275 = 1,650. Caesar's own cohort average (22,000/80 = 275) is used; the 3,000 of Plutarch and Appian would need 500-man cohorts, which conflicts with Caesar's total. [M] |
| Pompey's legionaries | 110 cohorts, 45,000 (3.88) [H] | 45,000 (Caes. 42.4); "a little more than twice" Caesar's (Pomp. 69.5) [H] | more than double Caesar's (2.70) [H] | 36,000-47,000 [M] | 110 cohorts x 409 = 45,000 |
| Pompey's re-enlisted veterans | 2,000 volunteers dispersed through the line (3.88) [H] | — | — | ~2,000 *evocati* [M] | counted inside the cohorts (raises experience slightly) |
| Pompey's camp and forts | 7 cohorts (3.88) [H] | — | 4,000 Italians (2.75) [H] | — | not on the map |
| Pompey's cavalry | 7,000 (3.84; list in 3.4) [H] | 7,000 (Caes. 42.3) [H] | ~7,000 (2.70) [H] | 5,000-7,000 [M] | 7,000 |
| Pompey's archers and slingers | 3,000 archers and 6 cohorts of slingers raised (3.4); all on the left (3.88) [H] | — | archers and slingers mixed among all (2.75) [H] | "thousands" [M] | 3,000 archers + 2,400 slingers (6 x 400, design) behind the cavalry |
| Pompeian horse on the right, by the river | none: "all his cavalry" on the left (3.88) [H] | — | — | 500-600 Pontic horse and some Cappadocian light foot (Greenhalgh, Holmes, Delbrück) [M]; Frontinus *Strat.* 2.3.22 "six hundred horsemen, along the Enipeus River" [H, read 2026-12, circ_pharsalus_report.md] | 600 horse (Frontinus) |
| Pompey's auxiliaries outside the line | — | — | stationed by tribes outside the line to surround, pursue and plunder; they did nothing (2.75, 2.79) [H] | — | not modelled (took no part) |
| Depth of the lines | — | — | three lines each side (2.75) [H] | Pompey 10 deep, Caesar 6 deep (Goldsworthy, Greenhalgh, Delbrück) [M] | Pompey 10 ranks, Caesar 6 ranks |
| Caesar's losses | ~200 men and 30 centurions (3.99) [H] | — | 30 centurions and 200 legionaries, "or, as some authorities have it, 1,200" (2.82) [H] | 200-1,200 killed [M] | killed band 200-1,200 |
| Pompeian dead | ~15,000 (3.99) [H] | Pollio: no more than 6,000 soldiers; most of the slain were servants killed in the camp (Caes. 46.3; Pomp. 72.3) [H] | Pollio's 6,000; "exaggerating writers" 25,000 (2.82) [H] | 6,000-15,000 killed [M] | killed band 6,000-15,000 |
| Pompeian prisoners | upwards of 24,000, including the cohorts in the forts that surrendered to Sulla and the men who capitulated on the hill the next morning (3.97-99) [H] | most prisoners taken into Caesar's legions (Caes. 46.4) [H] | — | 24,000 captured [M] | band 20,000-26,000, grade C; see 6.6 |
| Standards | 180 standards, 9 eagles (3.99) [H] | — | — | — | — |
| Leaders killed | L. Domitius Ahenobarbus, killed by horsemen while fleeing from the camp to the hills (3.99) [H] | — | 10 senators incl. Domitius, ~40 knights (2.82) [H] | — | Domitius (grade C, post-battle) |

Conflicts to flag:
- **Which wing Pompey stood on.** Caesar (3.88) puts Pompey in person on his left, with legions I and III, opposite Caesar. Plutarch *Pompey* 69.1 puts Pompey on his right opposite Antony and Domitius Ahenobarbus on the left; Plutarch *Caesar* 44.4 has "Pompey one of his wings, Domitius the left". Appian 2.76 gives Domitius the left, Scipio the centre, Lentulus the right, with Pompey and Afranius guarding the camp. The scenario follows Caesar for the troops (I and III on the left) and Appian for the wing commanders; Pompey is the army commander and is not tied to a wing.
- **Who started the battle.** Caesar 3.92-93 has his men charge while Pompey's stand. Appian 2.78 says Pompey sounded first because his allies were growing restless. Plutarch *Pompey* 69.4 says Pompey ordered his front ranks to stand because his own array was unsteady. All three agree that the Pompeian infantry was ordered to stand.
- **The order of events on the right.** Caesar 3.93 and Plutarch *Caesar* 45 put the infantry clash first and the cavalry attack "at the same time". Appian 2.78 has the cavalry clash first. Appian 2.79 then places Pompey's "stand and receive" order *after* the flank was turned. The scenario follows Caesar: the standing order is pre-battle (3.92, attributed to Triarius' advice).
- **Size of the fourth line.** 6 cohorts (Caesar, Plutarch *Caesar*) versus 3,000 men (Plutarch *Pompey*, Appian). See the table.
- **Pompeian losses.** Caesar's 15,000 dead and 24,000 prisoners against Pollio's 6,000 soldiers dead. Pollio served with Caesar but is the lower figure; modern accounts lean to it. Caesar's prisoner total includes men captured the next day and garrison troops.
- **Location.** South of the Enipeus near Pharsalus (Appian 2.75; Kromayer, Gwatkin) or north of the river near Palaepharsalus/Krini (Holmes, Lucas, Pelling, Morgan) [M]. Every reconstruction has one army's flank on the river: Pompey's right and Caesar's left (Caesar 3.88: "His right wing was secured by a river with steep banks").

---

## 2. Order of battle

### 2.1 Caesar's army (C. Julius Caesar)

Caesar placed the Tenth on the right and the Ninth (weakened at Dyrrachium) on the left, with the Eighth so close to the Ninth that they almost formed one legion (3.89) [H]. Antony had the left, Cn. Domitius Calvinus the centre, P. Sulla the right; Caesar posted himself opposite Pompey, that is on his right (3.89) [H]. Plutarch says Caesar himself took the right (Caes. 44.2) [H].

The legion list (VI, VII, VIII, IX, X, XI, XII, XIII) and the order of the centre legions (VI, XII, XI, XIII from left to right, then VII, then X) come from Wikipedia's modern reconstruction [M/L].

| Body | Cohorts | Men | Placing |
|---|---|---|---|
| First line (4 cohorts per legion) | 32 | 8,800 | left: IX, VIII (Antony); centre: VI, XII, XI, XIII (Calvinus); right: VII, X (Sulla) |
| Second line (3 per legion) | 24 | 6,600 | behind the first line, same split |
| Third line, reserve (3 per legion, less the 6 taken for the fourth line) | 18 | 4,950 | split left 5 / centre 9 / right 4 (design). Ordered not to charge without Caesar's command (3.89) [H] |
| Fourth line | 6 | 1,650 | behind the right, obliquely, facing the cavalry's approach; out of sight (Plutarch *Pomp.* 69.3) [H] |
| Cavalry | — | 1,000 | right of the infantry (3.93 implies it stood in front of the fourth line; Plutarch *Pomp.* 71.4 "the horsemen whom he had stationed in front") [H] |
| Antesignani with the horse | — | 400 (design) | intermixed with the horse (3.84) [H] |

### 2.2 Pompey's army (Cn. Pompeius Magnus)

Caesar 3.88 [H]: legions I and III on the left with Pompey; Scipio with the Syrian legions in the centre; the Cilician legion and the Spanish cohorts of Afranius on the right; the rest between. 110 cohorts, 45,000 men; the right wing protected by a river with steep banks, so all the cavalry, archers and slingers were on the left.

| Body | Cohorts | Men | Placing |
|---|---|---|---|
| Right wing (Cilician legion, Spanish cohorts; L. Lentulus per Appian) | 30 | 12,270 | by the river |
| Centre (Syrian legions and others; Metellus Scipio) | 50 | 20,450 | centre |
| Left wing (legions I and III, and others; L. Domitius Ahenobarbus per Appian) | 30 | 12,270 | left |
| Each wing in three lines, 4-3-3 cohorts | — | — | lines about 70 m apart (design) |
| Cavalry (T. Labienus) | — | 7,000 | beyond the left wing, in depth |
| Archers and slingers | — | 5,400 | with and behind the cavalry (3.88, 3.93) |
| Pontic horse | — | 600 | between the right wing and the river (modern; flagged) |
| Pompey's escort | — | 200 (design) | behind the left; used only to express Pompey quitting the field |

The 30/50/30 split of the 110 cohorts is a design estimate: the sources name the legions on the wings but give no cohort counts per wing.

### 2.3 Condition of the troops

- Caesar's legions: veterans of the Gallic war [H, Caesar 3.87 Labienus' speech claims the opposite, as a boast]; short of food before Gomphi, then "corn being provided, and his soldiers refreshed" (3.84) [H]. Experience high, rest good-but-not-full.
- Pompey's legions: I and III were Caesar's former Gallic legions (3.88) [H]; the rest included new levies from Italy and Asia and Greek recruits (3.4) [H]. Appian 2.74 (Caesar's speech) and Plutarch *Pomp.* 69.4 describe much of Pompey's army as inexperienced and unsteady [H, partisan]. Well fed (the luxury of the camp, 3.96) [H].
- Pompey's cavalry: a mixed force of Gauls, Germans, Galatians, Thracians, Cappadocians, Macedonians, Syrians, and slaves raised by Pompey's son (3.4) [H]. Plutarch (*Caes.* 45.3; *Pomp.* 69.3) presents the horse as young men "little conversant with wars or wounds" [H, colouring]. Plutarch *Pomp.* 71.5 "without experience in every kind of fighting" and Appian 2.76 "fresh and inexperienced and still in the bloom of youth" say the same of the horse that met the six cohorts [H]; the scenario's experience 0.06 is derived from these and the 3.4 roster in circ_pharsalus_report.md. Confident: "seven thousand to Caesar's one thousand" (Caes. 42.3) [H].
- Weather: "the intense heat, for the battle had continued till mid-day" (3.95) [H]. The Republican date 9 August 48 BC corresponds to early June in the Julian calendar (the Republican calendar ran about two months ahead; Rambaud 1955 argues for a June date from the sun's position) [M]. Sunrise about 04:45 and sunset about 19:15 local solar time at 39 N in June (design, from latitude). Dry ground.

### 2.4 Leaders (personality as a sim input)

| Leader | Role | Evidence | Sim reading |
|---|---|---|---|
| C. Julius Caesar | army; on his right | foresaw the cavalry attack and improvised the fourth line (3.89); held the third line back (3.89, 3.94); exhorted the army (3.90) | skill 0.95, aggression 0.7, initiative 0.85, caution 0.3, charisma 0.95, courage 0.95 |
| M. Antonius | Caesar's left | — | aggressive, obedient |
| Cn. Domitius Calvinus | Caesar's centre | — | solid, obedient |
| P. Cornelius Sulla | Caesar's right | took the surrender of the forts (3.99) | solid, obedient |
| Cn. Pompeius Magnus | army | a cautious plan of attrition before the battle (Plut. *Pomp.* 67); forced to fight by his council (Plut. *Pomp.* 67-68); built the battle on the cavalry (3.86); quit the field in despair when the cavalry broke (3.94; Plut. *Caes.* 45.7; *Pomp.* 72.1) | skill 0.8, aggression 0.3, caution 0.7. Courage is kept at 0.7: his departure was despair at the ruin of his plan, not fear of physical danger, so it is written as a conditional order (see 4), not left to the engine's coward-flight rule |
| T. Labienus | cavalry | swore not to return unless victorious (3.87; Plut. *Pomp.* 68.1) | aggression 0.85, courage 0.85 |
| Q. Metellus Scipio | Pompey's centre | — | skill 0.5 |
| L. Domitius Ahenobarbus | Pompey's left (Appian) | killed in the flight (3.99) | skill 0.5 |
| L. Cornelius Lentulus Crus | Pompey's right (Appian) | — | skill 0.45, cautious |

---

## 3. Terrain

- An open plain: Caesar 3.85 says the Pompeians had come down far enough "that it appeared possible to come to an action on equal ground" [H]. Pompey's camp was on a hill behind his line (3.85, 3.95) [H]; the Pompeian cavalry fled to "the highest mountains" (3.93) [H].
- The Enipeus: "His right wing was secured by a river with steep banks" (3.88) [H]; Appian 2.75 puts the line "between the city of Pharsalus and the river Enipeus" [H]. In the sim the river is impassable (steep banks) and closes Pompey's right and Caesar's left.
- The gap between the lines: "There was so much space left between the two lines, as sufficed for the onset" (3.92), and Pompey hoped Caesar's men would have to run "double the usual ground" (3.92) [H]. No distance is given. Design: 400 m front to front.
- Frontage: no source. Design: about 2 km for both infantry lines (Caesar thinned his ranks to match Pompey's frontage [M]).

---

## 4. The plans of both commanders (as conditional orders)

### 4.1 Pompey (3.86, 3.92; Plutarch *Caes.* 44.5-7, *Pomp.* 69.4; Appian 2.75)

1. **Infantry stands.** "Pompey had ordered his soldiers to await Caesar's attack, and not to advance from their position, or suffer their line to be put into disorder" (3.92), on the advice of C. Triarius, so that Caesar's men, running twice the usual distance, would arrive tired and disordered, and their javelins would do less harm (3.92) [H]. Plutarch: "stand with arms at the ready and await in close array... until they were within javelin cast" (Caes. 44.7) [H]. Sim: all three Pompeian lines `hold` from t=0. The support lines step forward to relieve their own front line only when it tires or begins to give way (standard *triplex acies* practice; [L], not attested for Pharsalus).
2. **Cavalry turns Caesar's right.** "As soon as the two armies have met, to attack Caesar's right wing on the flank, and inclosing their army on the rear, throw them into disorder" (3.86) [H]. Sim: Labienus attacks Caesar's horse when the infantry lines meet (any Pompeian front command `engaged`) or when Caesar's horse comes close; when Caesar's horse gives way, he rides for the flank and rear of Caesar's right wing.
3. **Archers and slingers follow the cavalry** ("his whole host of archers poured after them", 3.93) [H]. Sim: they skirmish forward on the same trigger.
4. **Pompey quits the field when the cavalry breaks** (3.94) [H]. Sim: Pompey's escort `leave_field` when the cavalry has routed. Engine gap: the army commander's own token cannot be ordered off the field (see 7).

### 4.2 Caesar (3.89, 3.92-94; Plutarch *Caes.* 44.3, *Pomp.* 69.2-3; Appian 2.76)

1. **First and second lines charge on the signal** (3.90) [H]. On the way they halted "almost midway" of their own accord when they saw the Pompeians were not coming to meet them, rested, then ran in, threw their pila and drew swords (3.93) [H]. Sim: the first line runs to the midpoint; when it is about halfway (enemy within 260 m of its centre) it is ordered on to the attack. The halt and the short rest emerge from the order delay. The second line follows to its own halfway point and goes in when the first line tires or begins to give way.
2. **Third line held back.** "He ordered the third line, and the entire army not to charge without his command" (3.89) [H]. It advanced at the same time as the fourth line fell on Pompey's left, "new and fresh troops having come to the assistance of the fatigued" (3.94) [H]. Sim: `hold`; one signal to all three third-line commands when, with the first line engaged, either Pompey's cavalry has routed or any first-line command is fatigued above 0.6.
3. **Fourth line against the cavalry.** Six cohorts placed behind the right, told "that the success of that day depended on their courage" (3.89) [H]; to keep out of sight and, when the cavalry charged, to run out and thrust their pila upward at the riders' faces instead of throwing them (Plut. *Pomp.* 69.3; *Caes.* 45.2; Appian 2.76) [H]. Caesar gave the signal when his horse "gave ground a little" and Pompey's squadrons began to work round his flank (3.93) [H]; Plutarch *Pomp.* 71.4: "Caesar gave a signal, his cavalry retired, and the cohorts... ran out" [H]. Sim: `hold` facing north-east; attack Pompey's cavalry when Caesar's horse begins to give way (30% routing) or enemy comes within 300 m of the cohorts.
4. **Fourth line wheels on Pompey's left.** "The cohorts, pursuing their success, wheeled about upon Pompey's left wing, while his infantry still continued to make battle, and attacked them in the rear" (3.93) [H]; Plutarch *Pomp.* 71.5-6: "advanced upon the enemy's infantry, attacking at just that point where the wing, left unprotected by the flight of the cavalry, could be surrounded" [H]. Sim: when Pompey's cavalry has routed, the fourth line attacks Pompey's left front line by way of its open flank (`seek_flanks`).

---

## 5. Timeline (sources give only one clock time)

| Phase | Source | Sim |
|---|---|---|
| Dawn: Caesar strikes camp to march to Scotussa; scouts report the Pompeians deploying (Plut. *Caes.* 43.7-44.1; *Pomp.* 68.3-4) | [H] | before t=0 |
| Deployment; long silent wait (Appian 2.77-78) | [H] | t=0 is the moment both arrays are formed. Start 07:00 is design. |
| Signal; Caesar's lines advance, halt midway, charge (3.90-93) | [H] | emerges from orders at t=0 |
| Pompeian horse and archers attack Caesar's right "at the same time" (3.93) | [H] | conditional |
| Fourth line routs the horse; archers and slingers cut down (3.93) | [H] | conditional |
| Fourth line takes Pompey's left in the rear; third line committed (3.93-94) | [H] | conditional |
| Pompeian left flees first, then the whole line (3.94; Appian 2.80) | [H] | emergent |
| Pompey rides to camp (3.94) | [H] | conditional |
| "The battle had continued till mid-day"; Caesar storms the camp (3.95) | [H] | camp not modelled; army break expected before about 12:00-12:30 |
| Pursuit to the hill; surrender at dawn next day (3.97-98) | [H] | outside the scenario |

---

## 6. Checkpoint bands (with derivations)

| Checkpoint | Band | Derivation |
|---|---|---|
| Winner | Caesar | all sources |
| Pompeian army breaks | yes, before 12:30 | 3.95 "till mid-day", with a 07:00 design start; grade C on the time |
| Pompey's cavalry routs | >= 50% routing | 3.93 "not a man of them stood" |
| Fourth line comes to blows and does not break | contact; never 50% routing | 3.93-94 |
| Caesar's horse gives ground | >= 30% routing | 3.93 "gave ground a little"; Plut. *Pomp.* 71.4 |
| Pompey's archers and slingers cut down | >= 25% killed+wounded+captured | 3.93 "were all cut to pieces"; Caesar's "all" is a boast, so the band is low and grade C |
| Pompey's left turned and first to flee | left front routs; Caesarians hold the ground behind Pompey's left at the end | 3.94 "the left wing... was surrounded, and obliged to be the first to flee"; Appian 2.79 |
| Pompeian infantry breaks | centre and right front lines rout | 3.94 "all fled"; Appian 2.80 |
| Third line engaged | contact | 3.94 |
| Pompey leaves the field | escort gone | 3.94 (proxy, see 7) |
| Caesar's killed | 200-1,200 | 3.99 (230 incl. centurions); Appian 2.82 (1,200) |
| Pompeian killed | 6,000-15,000 | Pollio in Plut. *Caes.* 46.3, Appian 2.82; Caesar 3.99 |
| Pompeian captured | 20,000-26,000 | 3.99 "upwards of 24,000"; grade C because most surrendered the next morning (3.98) or in the forts, which the sim does not include |
| Domitius Ahenobarbus killed | yes | 3.99; grade C (killed in the flight from the camp, after the field battle) |
| Caesar, Pompey, Labienus survive | yes | all sources |

---

## 7. What the engine cannot express (noted for the sim team)

1. **No concealment for formed infantry.** The fourth line was posted out of sight (Plut. *Pomp.* 69.3; Appian 2.76 "in ambush"). The engine's `conceal` is a formation property (skirmish order), so the cohorts are visible and the surprise is not modelled; only their stance is.
2. **No upward pilum thrust against horse.** Caesar's instruction to thrust at the riders' faces (Plutarch, Appian) is a special technique with no engine equivalent. The fourth line uses the library `roman_manipular` doctrine (throw once, then close).
3. **No command to the army commander himself.** Pompey's departure to the camp cannot be ordered; the root leader's token follows the army's median. A small escort command with a `leave_field` order stands in for it, so the checkpoint measures the trigger, and Pompey's departure has no morale effect on his army in the sim.
4. **No "has halted at the waypoint" condition.** The midway halt (3.93) is written as a move to the midpoint, then an attack triggered by distance to the enemy. The length of the rest comes from order processing time, not from the soldiers' judgement.
5. **No camp or next-day surrender.** The storming of Pompey's camp (3.95), the pursuit to the hill and the capitulation next morning (3.97-98) are not modelled; the captured band is expected to fail for this reason.
6. **No unit type for Gallic/German horse or for Pompey's mixed eastern horse.** `roman_cav` (raised experience) is used for Caesar's horse, `greek_cav` (lowered experience) for Pompey's; `cretan_archer` and `balearic_slinger` are the closest library types for Pompey's archers (Cretan, Lacedaemonian, Pontic, Syrian, 3.4) and slingers (origin not stated).
7. **Leader location.** Caesar stood on his right (3.89), but the engine puts the army commander behind the army's median, so his signals to the fourth line travel further than they did. The fourth line's trigger is therefore issued from its own command (the cohorts had been told in advance what to do, 3.89), which removes the courier distance but keeps the processing delay.
8. **Routed horse rallies on the field.** Pompey's horse "galloped forward to seek a refuge in the highest mountains" (3.93). In the sim routed squadrons rally within minutes near the field and return, and they, with the Pompeian left's rear lines, are what later break up the fourth line.
9. **Formed troops still break ranks to pursue under a `never` pursuit doctrine** (temptation is reduced, not removed), so the six cohorts scatter after the horse instead of wheeling as a body.

---

## 8. First results (16 runs, `battlesim eval scenarios/pharsalus.json --runs 16`)

Caesar wins 10/16. Fidelity score 69.9%; aspect-weighted fidelity 82.6% (re-run on the engine at commit aa47ccb).

- Passing in all or most runs: Pompey's horse routs (16/16), the fourth line comes to blows (16/16), Caesar's horse gives ground (16/16), archers and slingers cut down (11/16), Pompey's left front routs (12/16), ground behind Pompey's left held at the end (11/16), centre and right fronts rout (15/16, but in losing runs this is a partial rout, not the end of the battle), third line committed (16/16, about 40 minutes after the first clash), Pompey's escort leaves (16/16), leaders survive.
- Failing: Caesarian killed (median ~2,500 against 200-1,200; 2/16), Pompeian killed (median ~14,100, inside the band in only 5/16 because the losing runs and the bloodiest winning runs fall outside), Pompeian captured (no next-day surrender), fourth line not broken (5/16), Domitius killed (post-battle).
- Diagnostics (8 runs each, scratch copies, not committed): with the fourth line's orders removed Pompey wins 8/8 and his horse routs in only 2/8, so in the sim, as in Caesar's account (3.94), the victory begins with the six cohorts. Walking instead of running in the advance does not help Caesar (3/8 wins), so the loss of Caesar's lines in the losing runs is not mainly fatigue from the run.
- Third line diagnostics: with no third-line orders Caesar wins 3/8; with the third line sent in at the start, 5/8; with it held as the sources say (main scenario), 10/16. At these sample sizes, when the reserve goes in hardly changes the result in the sim. The fourth line, not the reserve, decides the battle.
- Events (one run, `--events`): the first line runs to the midpoint and is ordered on 1-2 minutes later (the only "rest" is the order delay, gap 4); the Pompeian infantry stays on `hold` and receives the charge; Labienus charges at about 07:06 as the lines meet; the six cohorts are triggered at about 07:13 when the squadrons come within 250 m, and Pompeian squadrons "refuse to close" with them or "break before their charge"; the wheel order fires at about 07:41 when the horse is 50% routed; the third line is signalled at about 07:43 and engages about 07:50; Pompey's escort leaves at about 07:44.
