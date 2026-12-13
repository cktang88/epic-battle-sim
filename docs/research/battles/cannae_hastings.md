# Battle Research: Cannae (216 BC) and Hastings (1066)

> **Cannae update.** The [current grading reference](../grading/cannae.md#field-losses-and-the-camps) supersedes this early reconstruction's loss targets and escape routes. Polybius places the roughly 10,000 prisoners outside the field battle. A map exit gives no evidence of arrival at a camp or town.

Purpose: calibration and validation input for the battle simulator. Figures are given as ranges where sources disagree. Confidence tags: [H] high, [M] medium, [L] low or contested. Where a number comes from a secondary summary rather than a primary text, that is noted.

---

## Part 1: Battle of Cannae (2 August 216 BC, per the traditional Roman calendar)

### 1.1 Sources and reliability

| Source | Date relative to battle | Notes |
|---|---|---|
| Polybius, *Histories* Bk 3.107-118 | ~50 years after (writes c. 150 BC) | Most reliable narrative. Had access to Scipionic-circle informants. Gives the Roman army at 86,000 and Hannibal's at ~50,000 (40,000 infantry, 10,000 cavalry). Roman dead 70,000. Hannibal's dead ~5,700-6,000. Text: https://sourcebooks.web.fordham.edu/ancient/polybius-cannae.asp |
| Livy, *Ab Urbe Condita* Bk 22.44-51 | ~180 years after (writes under Augustus) | Relies on Fabius/Valerius Antias; inflates some Roman figures. Roman dead commonly cited as 70,000 (infantry) and roughly 3,000 cavalry, with ~10,000 captured in the camp. Summary sources give varying Livy numbers (43,000 and 55,000 appear in secondary literature), so treat any single "Livy figure" as unverified. |
| Appian, *Hannibalic War* | ~250 years after | Mostly derivative; cites a Roman total near 70,000 dead, with cavalry numbers differing from Polybius. |
| Modern: Goldsworthy, *The Punic Wars* (2000); Daly, *Cannae: The Experience of Battle in the Second Punic War* (2002); Lazenby, *Hannibal's War* (1978) | — | Goldsworthy accepts Polybius's casualty order of magnitude but considers the Roman cavalry strengths doubtful. Daly reconstructs unit-level combat and the Roman depth problem. |

**Conflicts to flag:**
- Roman strength: Polybius ~86,000 (80,000 infantry, 6,000 cavalry); other summaries cite ~80,000 total. Historians often take ~50,000-60,000 Roman/allied infantry as more plausible for the ground.
- Roman dead: 70,000 (Polybius, widely repeated) vs 43,000-55,000 in some Livy summaries. Modern estimates of Roman dead often sit in the 50,000-70,000 band, with a large share of the Roman army destroyed in the encirclement.
- Hannibal dead: ~5,700-6,000 is consistent across sources [H].

Sources consulted: https://www.britannica.com/print/article/92664 ; https://www.worldhistory.org/battle_of_cannae/ ; https://www.historytoday.com/node/56101 ; https://historynet.com/mhq-reader-comments-casualty-figures-from-ancient-historians/

### 1.2 Order of battle

**Roman army (consul Lucius Aemilius Paullus and consul Gaius Terentius Varro)**
- Strength: 8 legions-equivalent plus allied (socii) infantry. Stated total 80,000-86,000 across infantry and cavalry; contested [L].
- Roman legionary infantry: heavy (hastati, principes, triarii), with velites skirmishers. Equipment: scutum, gladius, pila, mail/bronze helmet.
- Formation: Roman maniples deepened, the central block being pushed forward and thickened so that the centre was denser than the wings. Polybius's description implies very deep ranks (the figure of 16 ranks is cited for the centre); modern reconstructions propose 8-12 [M]. The sim should treat depth as a tunable parameter.
- Roman cavalry: ~6,000 total per Polybius (2,400 Roman + 4,000 allied). Split between flanks; the right wing (Roman cavalry, Aufidus side) and left.
- Commanders: Paullus (killed), Varro (escaped with ~70 cavalry per Livy), with praetor-level and senatorial officers killed (~80 senators per tradition [L]).

**Carthaginian army (Hannibal Barca)**
- Strength: ~40,000 infantry, ~10,000 cavalry (Polybius) [M]; the total is repeatedly given as <50,000.
- Centre: Gallic (Celtic) and Iberian infantry, deployed in a convex salient (the centre bulged toward the Romans), intended to give way.
- Flanks of the infantry line: African (Libyan) heavy infantry, equipped in captured Roman gear, positioned on the wings of the infantry line, beside the cavalry. Their role was to hold and then turn inward.
- Cavalry: Hasdrubal commanded the heavy Gallic/Iberian cavalry on the left (opposite the Roman cavalry near the river). Numidian light horse was on the other flank [M].
- Hannibal reportedly placed himself with the centre/Iberian line [M].
- Commander: Hannibal Barca; Maharbal commanded cavalry in the later phase (Polybius and Livy attest to Maharbal's involvement in the pursuit; not fully reliable for role detail) [M].

### 1.3 Terrain

- Battlefield on the south (left) bank of the Aufidus (Ofanto) river, near the village of Cannae in Apulia, southeast Italy [H].
- The Aufidus runs roughly east-west across the field; the Romans were positioned with the river on their right flank [M]. This was a deliberate, widely noted feature: the river prevented both the Roman right and the Carthaginian left from being flanked, funnelling the fighting onto the open plain.
- Plain width between the river and the dry ground to the south and east: estimated ~2-3 km in the central sector [L].
- Ground: flat, firm, with little elevation; wind and sun direction (Polybius notes the dusty wind blowing into Roman faces) matter; the sim should include a dust/wind penalty for the Roman side in the first phase [M].
- No significant high ground. Terrain factor: flat, favours cavalry and encirclement.

### 1.4 Timeline (approximate clock times; sources do not give hours; times are reconstructions)

- **~0600-0700:** Romans advance from the camp and form line. Hannibal's army is already drawn up, with the Libyans and cavalry in position.
- **~0700-0800:** Light skirmishing (Balearic slingers, velites). Carthaginian light troops engage the Roman velites; dust and sun/wind favour the Carthaginians.
- **~0800-0830:** Hasdrubal's heavy cavalry (left) charges the Roman right-wing cavalry against the river. Roman cavalry breaks and flees. Hasdrubal then wheels around to join the infantry fight from behind (Polybius). This is the earliest decisive event; 30-60 minutes from start of cavalry clash [M].
- **~0830-1000:** Roman legionary centre (deepened, pushed forward) advances into the Gallic/Iberian salient. The salient gives way in a controlled retreat, bending into a concave shape. The Roman centre is drawn into the crescent.
- **~1000-1100:** The Libyan heavy infantry on the flanks wheels inward to hit the Roman flanks and rear of the advanced centre. The Roman block is compressed; its front and sides are attacked. Numidian light cavalry blocks escape routes.
- **~1100-1200:** Roman cavalry on the left (allied, Numidian contest) is fighting the Numidian horse; Roman left cavalry loses to superior numbers/quality. The Roman infantry mass is now surrounded on three sides.
- **~1200-1400:** Encirclement phase. Roman troops are packed into a shrinking mass; compression causes heavy casualties (suffocation, trampling). Some Roman units try to break out in column; some Roman forces escape north toward Canusium.
- **~1400-1600:** Mop-up and slaughter. Many Roman units surrender or die; Varro escapes with a small cavalry escort. Paullus is killed.
- **~1600-1800:** Carthaginian pursuit of fugitives; Roman camp is taken the following day [M].

Note: The timings above are model-driven reconstructions. Hours are not given in any ancient source; the sim should use relative phases and flag any absolute time as an assumption.

### 1.5 Key mechanics a sim must reproduce

1. **Crowding/compression:** a deep Roman block in a confined space loses effective fighting frontage; casualties rise sharply as rear ranks cannot participate and are pushed into front ranks.
2. **Cavalry dominance on wings:** the first decisive action is the cavalry clash; cavalry superiority on the Carthaginian left ends the Roman right-wing cavalry in ~30-60 min.
3. **Controlled fighting withdrawal:** the Carthaginian centre must give ground without breaking. A sim without this will overstate Roman successes in the centre.
4. **Wheeling flank infantry:** the Libyan heavy infantry must be able to change facing (pivot) against an advancing block.
5. **Cavalry in the rear:** cavalry that rejoins from the flank strikes into the rear of an engaged infantry mass.
6. **Fatigue:** a multi-hour fight. The Roman army's front ranks are relieved poorly; the Carthaginian Libyans fight with better rotation.
7. **Dust/wind:** a sustained penalty on visibility and missile/formation coherence for the side facing the wind.

### 1.6 Casualties and outcome bands

- Roman dead: 50,000-70,000 [M]; the sim's target band can be taken as 55,000-70,000 with a Roman captured figure of ~10,000 in the camp and retreat.
- Carthaginian dead: ~5,000-6,000 [H].
- Outcome: decisive Carthaginian victory with Roman loss exceeding 50% of the engaged force.

### 1.7 Validation checkpoints (Cannae)

- CP-C1: Carthaginian cavalry (left, Hasdrubal) routes the Roman right-wing cavalry within **30-60 min** of first contact.
- CP-C2: Roman centre advances into the Carthaginian salient and the salient retreats in order (no rout) through the **~0900-1100** window.
- CP-C3: Libyan heavy infantry flank turn begins **~1000-1100** and creates three-sided pressure on the Roman mass.
- CP-C4: Roman losses **> 50% of engaged force** by end of simulation.
- CP-C5: Hannibal's losses **< 10%** of his engaged force.
- CP-C6: Varro escapes; Paullus is killed (leader-death event fires for the Roman commander).

---

## Part 2: Battle of Hastings (14 October 1066)

### 2.1 Sources and reliability

| Source | Date | Notes |
|---|---|---|
| William of Poitiers, *Gesta Guillelmi* | c. 1071-1077 | Written by William's chaplain; partisan for Duke William; gives Norman view and the feigned-flight narrative. Text usually cited in translation (Davis & Chibnall, OMT 1998). |
| Bayeux Tapestry | c. 1070s-1080s | Visual source, not a text. Shows the Norman army in sections, archers, Harold's death. Pictorial conventions limit its use for numbers. |
| Anglo-Saxon Chronicle (E, D, C versions) | Written up to ~1100 | Very brief for Hastings. Gives 1066 events and Harold's death; shows fewer details than the Norman accounts. |
| Wace, *Roman de Rou* | c. 1160-1174 | Later Norman poet; a source for many details (Harold's death by arrow in the eye, the Breton retreat) that others don't give. |
| William of Jumièges, Orderic Vitalis | 1070s-1140s | Secondary; some detail. |
| Modern: Lawson, *The Battle of Hastings 1066* (2002); Morillo, *The Battle of Hastings: Sources and Interpretations* (1996); Marren, *1066: The Battles of York, Stamford Bridge and Hastings* (2003) | — | Lawson and Marren offer tactical reconstructions; Morillo is a source-critical edition. |

**Conflicts to flag:**
- Harold's army: estimates run from ~5,000 to ~13,000 [L]; a common midpoint is ~7,000-8,000.
- Norman army: ~7,000-8,000, with ~2,000 cavalry in some estimates [L].
- Norman dead: ~2,000 (a common secondary figure) [L]; English dead ~4,000 is a common claim [L].
- Battle of Hastings is dated to 14 October; battle began the day before (13 October) with the Norman march; disputed.
- Harold's death: arrow to the eye (Wace, Bayeux), or a knight's attack, or both [L].

Sources consulted: https://www.english-heritage.org.uk/visit/places/1066-battle-of-hastings-abbey-and-battlefield/history-and-stories/what-happened-battle-hastings/ ; https://historicengland.org.uk/content/docs/listing/battlefields/hastings ; https://www.spartacus-educational.com/NORhastings.htm ; https://www.history.com/this-day-in-history/the-battle-of-hastings

### 2.2 Order of battle

**English (King Harold Godwinson)**
- Strength: ~7,000-8,000 [L].
- Core: huscarls (royal household troops), elite, mail or heavy; armed with two-handed Danish axes (and some spears and swords). Huscarls were the Stamford Bridge veterans.
- Fyrd: local militia levy, lighter armour (leather, shields, spears, javelins, bows in some accounts), lower quality. Arrived in stages; Harold's force had only partly reassembled after Stamford Bridge (25 Sept).
- Formation: shield wall on Senlac ridge; dense, three-deep or more at the front [M]. Wall on the crest, with the ground sloping toward the Normans.
- Missiles: javelins and throwing spears; English archery is not described as significant at Hastings [M].
- Commander: Harold Godwinson. Brothers Gyrth and Leofwine killed in the battle [H]. No English leader took over after Harold's death.

**Norman / Franco-Allied army (Duke William)**
- Strength: ~7,000-8,000 including ~2,000 cavalry [L].
- Three divisions (standard reconstruction [M]):
  - Left: Bretons (and Poitevins/Aquitanians per William of Poitiers) [M].
  - Centre: Normans under William himself, with the duke's household knights [M].
  - Right: Franco-Flemish / Boulogne contingent (Eustace of Boulogne) [L].
- Composition: archers (Norman and some Flemish/Breton), infantry (spearmen and crossbowmen per later sources), knights (mail hauberk, kite shield, lance, sword).
- Archers in front, infantry behind, cavalry at the back, per William of Poitiers and the Tapestry [H in text, M on exact deployment].
- Commander: Duke William (William I, later "the Conqueror"); his half-brother Odo of Bayeux attested with the army (mail, mace; Tapestry depicts him).

### 2.3 Terrain

- Senlac Hill (Battle Hill), ~9 km north-west of Hastings town centre; the ridge is the principal feature [H].
- Ridge length ~700-800 m along the crest [M] (English Heritage and Historic England sources give comparable figures).
- Slope: the ascent from the Norman side is roughly 30-40 m of relative height over ~400-500 m of approach; overall gradient ~5-10% on the main approach, steeper in places [L].
- Flanks: marshy/wet ground on the flanks and toward the valley of the Asten/Brede (streams); the Norman cavalry had difficulty on the wet ground at the bottom of the slope [M].
- The English wall occupied the crest; the Normans approached uphill across open ground.
- Battle Abbey was built on the battlefield from c. 1070 (church high altar at the spot of Harold's death, per tradition) [H].

### 2.4 Timeline (approximate clock times; the sim should follow phases)

- **13 October:** Norman army near Hastings; Harold's army reaches Senlac Hill area in the evening (accounts vary) [M].
- **14 October, ~0600-0800:** Norman army forms up; English form shield wall on the crest.
- **~0900:** Battle begins. Norman archers advance up the slope and fire first volleys; English stand firm behind shields. Archery has limited effect against the wall.
- **~0900-1000:** Norman infantry and cavalry attack; the English wall holds. Norman cavalry charges repeatedly fail on the wall and suffer losses.
- **~1000-1030:** The Breton division on the Norman left wavers and breaks, and retreats down the slope. English units pursue, leaving the wall (Breton flight).
- **~1030-1100:** Norman cavalry counterattack in the centre and right, destroying the English pursuers at the bottom of the slope (reported as a critical loss of cohesion). Rumour that William is dead (duke's head-raising episode per William of Poitiers) [M].
- **~1100-1200:** Duke William raises his helmet to show he is alive; the Norman line re-forms [M].
- **~1200-1400:** Repeated Norman attacks; feigned flights by Norman cavalry draw English units off the crest. English units that pursue are caught and destroyed; the shield wall thins.
- **~1400-1500:** Norman high-angle archery now fires over the wall into the English mass [M].
- **~1500-1700:** Continuous attrition. English brothers Gyrth and Leofwine killed (earlier or later; contested) [M]. Wall gradually reduced.
- **~1700-1800 (late afternoon, dusk approaching):** Harold killed (arrow to eye or knight's attack; traditional accounts) [L on mechanism, H on timing as "late afternoon"]. English leadership collapses; the remaining wall breaks; survivors flee.
- **After dusk:** Norman pursuit; Norman control of the battlefield.

Note: Timings above combine the 9am start (widely cited in popular secondary literature) with phase order from William of Poitiers and the Tapestry. Absolute times are reconstructions [M].

### 2.5 Key mechanics a sim must reproduce

1. **Shield wall cohesion:** English line holds under sustained attack; cohesion erodes only under leader death, feigned flight draw-outs, or ranged attrition.
2. **Uphill advantage:** attacking uphill reduces Norman cavalry charge effectiveness; the English crest gains defensive bonus.
3. **Feigned flights:** Norman cavalry feigned retreats draw undisciplined English troops off the crest; sim needs a discipline check per unit.
4. **Leader death collapse:** death of Harold (and the brothers) triggers a cohesion/morale drop with an English collapse threshold.
5. **Breton flight and pursuit:** a single flank unit's rout can pull the wall apart; cavalry counterattack destroys disordered pursuers.
6. **Archery:** Norman archers are weak against the shield wall early; high-angle fire later is more effective; sim should model arcing fire with a rising effectiveness over time.
7. **Fatigue over the day:** both sides fatigue over ~8-10 hours; English fatigue is higher in the afternoon because of continuous standing.
8. **Terrain:** marshy flanks restrict cavalry mobility.

### 2.6 Casualties and outcome bands

- English dead: ~4,000 (commonly cited, [L]); sim band 3,000-5,000.
- Norman dead: ~2,000 (commonly cited, [L]); sim band 1,500-3,000.
- Outcome: decisive Norman victory; Harold killed; English collapse.

### 2.7 Validation checkpoints (Hastings)

- CP-H1: Norman archers begin fire at **~0900 +/- 30 min**; English shield wall holds with minimal losses through the **first 2 hours**.
- CP-H2: Breton flight occurs at **~1000-1100**; English pursuit leaves the crest in that window.
- CP-H3: Norman cavalry counterattack destroys the English pursuit within **~30-60 min** of the Breton flight.
- CP-H4: Norman feigned flights in the **1200-1500** window draw English units off the crest; shield wall density measurably decreases over time.
- CP-H5: English losses exceed **30%** by the late afternoon.
- CP-H6: Harold killed in **late afternoon (~1500-1800)**; leader-death event triggers cohesion collapse within **15-30 min**.
- CP-H7: Norman dead **< 30%** of the Norman force.

---

## Open questions and uncertainties (for the sim team)

1. Cannae: exact Roman depth and the orientation of the Aufidus relative to the Roman right are contested; the sim should expose both as parameters.
2. Cannae: absolute clock times are not in any source; treat all clock times as relative phases.
3. Hastings: the Norman division order (Franco-Flemish on the right vs other arrangements) is contested; the sim should accept an alternate config.
4. Hastings: Harold's death mechanism is contested (arrow vs knights); the sim outcome (Harold dead, collapse) is robust to mechanism.
5. Both: casualty figures in secondary literature are often repeated without source; prefer the bands above over single numbers.

Note on research limits: web search summaries were used for source metadata and casualty figures. Some primary-text claims (e.g. exact Livy numbers, the Anglo-Saxon Chronicle wording, William of Poitiers' phrasing) were not directly verified in this pass and are flagged accordingly. A follow-up pass should fetch Polybius Bk 3 and Livy Bk 22 directly, and the Davis & Chibnall translation of the Gesta.
