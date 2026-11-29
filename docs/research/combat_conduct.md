# How units actually fought at small-unit level: research notes for the battle simulator

Scope: fire control, firefight duration, men leaving the line, contact and melee, cavalry conduct, skirmishers, surrender and quarter, and the effects of exhaustion and weather, by era. This note does not repeat the casualty-rate, morale-state and formation-geometry numbers already in `missile_and_firearms.md`, `morale_cohesion.md`, `close_order_infantry.md` and `melee_armor.md`. Where it conflicts with them, the conflict is flagged.

Confidence legend:
- **[S]** a source found in this pass's search or fetch results (usually secondary: publisher blurbs, reviews, blog syntheses).
- **[K]** background knowledge from standard secondary histories, not checked this pass.
- **[E]** my estimate, meant as a tunable default.

**Research caveat, read first.** The search tool returned mostly publisher pages, museum blurbs, forum posts and reviews. Several requested primary works (Nosworthy ch. 11, Hughes *Firepower* tables, Duffy on Minden and Quebec, Haythornthwaite's firing chapter, Hess 2015 on file closers, Krentz and Hanson on pursuit, Sabin 2000 full text) were not reached. Their content is therefore either marked [K] or left as a gap in section 10. Nothing below should be hard-coded from a [K] or [E] item without a primary check. Sabin's 2000 article was not read directly; the acoup fetch (Dec 2025) did not find the "5% victor" figure in the article's text.

---

## 1. Fire systems

### 1.1 Definitions the sim should use

- **Volley by battalion (general / battalion volley):** the whole line fires on one command. Used for the decisive shock and for the "one volley then charge" pattern.
- **Platoon firing:** each platoon fires in turn, giving continuous fire down the line. Prussian and Frederickian ideal; the Warfare History Network piece on platoon fire describes it as "a carefully prearranged order" [S].
- **Fire by ranks:** the front rank fires, then the second, then the third, in turn. Common in pike-and-shot and in some Napoleonic and AWI drill; it keeps fire continuous but slow to reconstitute.
- **Fire at will (feu de billebaude / feu à volonté):** each man loads and fires at his own discretion. The term is used in French drill sources; the Duffy and Haythornthwaite primary passages were not reached.
- **File firing:** an ACW and late-Napoleonic-era idea of individual shooting by files. Not seen in a checked source this pass; treat as [K].

### 1.2 Who decides

- The officer gives the order. The sergeant or file closer enforces it. In most periods the order was given by the battalion commander, or by the company commander for company-level firing. [K, general]
- Morgan at Cowpens ordered militia to fire in unison when the British came close, and set the sequence by regiment [S, NPS and HistoryNet summaries].

### 1.3 Ranges

- **Musket volleys, Napoleonic and AWI:** officers were taught to hold fire to about 50 yards (about 45 m). Spring's review summary says British lines commonly waited until about 40 yards before a volley and a charge [S, Amrevmuseum / review of Spring]. The "whites of their eyes" saying has no period source checked this pass; it should be treated as legend [K].
- **Civil War:** long-range fire was common in practice. Hess and Griffith disagree on how much (see missile_and_firearms.md, section 3) [S via existing note].
- **Ancient missile volleys:** pila at 15-20 m; javelin reach roughly 20-25 m for the heaviest [S, Sabin-based summary by acoup].

### 1.4 Controlled volleys and degeneration

- **British AWI:** Spring argues the British abandoned slow volleys early in the war and adapted to American riflemen and woods [S, Amrevmuseum; Spring's book not read]. A secondary review says British battalions on the attack commonly delivered one general volley immediately before the bayonet charge, partly because of broken ground and extended frontage [S, secondary AWI site].
- **Napoleonic:** the claim that British lines kept up continuous, well-ordered volleys is contested; memoir evidence suggests single volleys followed by a charge were common [S, weak secondary]. A secondary source says officers' volley commands were mostly followed only in the first minutes, after which each man fired on his own judgment, "after one or two volleys" [S, weak secondary; not a primary account].
- **Prussian / Frederickian:** a secondary source says that by the end of the Seven Years' War even Prussians relied on a full-battalion volley followed by fire at will [S, weak]. Prussian rate claims range from 4-6 shots/min (fast) to a claimed 6/min ceiling [S, weak].
- **Civil War:** Hess reports the average infantryman did not fire two volleys in a minute; the average unit rate was about one volley every 1-2 minutes, and the fastest confirmed rate in an engagement about one round per 30 s [S, reviews of Hess, secondhand].

**Degeneration pattern (to model):** a controlled volley lasts 1-3 volleys in the opening minutes of contact, then fire becomes individual. This matches the secondary AWI, Napoleonic and Civil War claims above, but no primary count was checked. Mark as [S, secondary] with a wide band.

### 1.5 Volleys before charge

- **British AWI:** one general volley, then bayonet [S, secondary AWI].
- **British Napoleonic:** typically one volley at close range, then the charge; "two" is also reported [K]; the Spring review summary also describes a "quick volley and charge at a run" at about 40 yards [S].
- **French column (Napoleonic):** columns generally did not stop to fire; the attack moved in column with a light screen firing. Fire was used against the defenders' line, then the column advanced to close. [K]
- **Prussian (Frederickian):** full-battalion volley, then attack, with platoon fire during the advance. [K, partly S]
- **Cowpens (militia):** two volleys at about 50 yards before falling back 150 yards behind the Continentals [S, NPS summary], though some sources give two or three volleys [S, HistoryNet].
- **Ancient (Roman):** one pilum volley at 15-20 m, then sword [S, Sabin-based summaries; K for detail].

### 1.6 Rear rank and kneeling front rank

- British Napoleonic line was three ranks before about 1800 and two ranks after (Wellington reduced to two to extend the line) [S, secondary, Waterloo summary].
- Kneeling front-rank fire is documented in older drill (front rank kneels, second moves slightly right, third moves half a pace so muskets fire through the file intervals) [S, weaponsandwarfare; earlier period]. The Haythornthwaite chapter on "three ranks or two?" was not reached, so the effectiveness of rear-rank fire is unresolved [gap].
- Working default: rear rank contributes **0.5 of its men's fire** in a 3-rank line, and **0** when the front rank is kneeling and the rear is blocked [E].

### 1.7 Fire rates (battle, not drill)

| Era | Drill rate | Battle rate | Source |
|---|---|---|---|
| Brown Bess (1790s) | 4-5/min | 2-3/min | [S, see missile_and_firearms.md] |
| Prussian (7YW) | 4-6/min claimed | 2-3/min [E] | [S weak] |
| Springfield 1861 | 2-3/min | ~0.5-1/min per unit average in Hess's data | [S Hess via reviews; K for exact] |

Gap: Hughes's table of battle rate by period was not reached.

---

## 2. Firefight dynamics

### 2.1 How long

- Firefights between lines are described in narrative as lasting **tens of minutes to hours** (Gettysburg units, Napoleonic fire duels) [K]. No checked primary duration table.
- Working default for a line-vs-line firefight: **10-40 min** before one side withdraws or charges [E].

### 2.2 Casualty rates

- Civil War: a forum summary attributes to an unnamed early-war analysis about **1.65 casualties per minute** for a firefight [S, weak; unverified source, do not hard-code].
- Ammunition per casualty: **145 rounds** per casualty (Rosecrans estimate, Murfreesboro), **200-300 rounds** per casualty (Gettysburg, secondary summaries of Guelzo) [S, weak; secondhand]. These are order-of-magnitude anchors for hit rate, not battle averages.
- Napoleonic: no checked per-minute casualty figure. The "90 casualties per minute" popular claim is unsourced and inconsistent with whole-day totals; do not use [S, reject].

### 2.3 Why firefights ended

- One side gave way (morale), usually after a flank threat or a charge [K, consistent with morale_cohesion.md].
- Charge: the most common ending in the sources above; line infantry often charged after a volley when the enemy wavered [S].
- Ammunition: Civil War regiments ran short and charged (20th Maine, per the existing melee_armor.md note) [S via existing note]. Napoleonic units usually had enough cartridges, so ammunition ended fights less often than morale did [K].
- Withdrawal to reorganize, especially where a fresh unit relieved them [K].

### 2.4 Ammunition and resupply

- Napoleonic: 60 rounds carried, per missile_and_firearms.md; resupply by cartridge-box replenishment behind the line, rarely at the front [K].
- Civil War: 40-60 rounds carried; ammunition trains and wagon resupply were slow; running low was common [K, S partial].
- Ancient: pila carried 1-2 per man; javelins in skirmish and missile troops 3-6 [K].

### 2.5 Fouling

- Fouling after about 10 rounds slowed loading (British Quebec-era source, popular history) [S, weak]. Treat as: rate decays from full to about 60% of initial over 20-30 rounds without cleaning [E]. Use with the misfire term in missile_and_firearms.md.

### 2.6 Smoke

- Smoke limited vision and aimed fire; firing at the smoke of the enemy was common [K]. The missile_and_firearms.md note recommends a visibility factor beyond 50 m. No checked quantitative data.

---

## 3. Men leaving ranks

### 3.1 Stragglers and helpers

- The sources checked gave **no percentage** for men helping wounded to the rear, nor for file-closer control. This is the single largest gap. Hess 2015 was the identified source and was not reached [gap].
- Civil War: provost guards were placed 200-300 yards behind the front to catch skulkers [S, Civil War Talk; anecdotal].
- Civil War: straggling was common enough that armies created provost guards and regiments tracked "stragglers" in returns [S, weak].
- Napoleonic and AWI: officers and sergeants at the rear kept men in place; desertion and "marauding" were common on the march, less common in battle [K].

### 3.2 Working estimates (flagged as estimates, not sourced)

- Each wounded man removed from the line takes **0.5-1.0 helpers** in the Civil War and **0.2-0.3** in the Napoleonic and AWI eras (because wounded were often left to themselves) [E].
- Sustained "drift rearward" (skulkers, men going to the rear to shelter or to fetch water): **0.5-2% of effective strength per hour** in a stalemate, **5-10%** during a bad rout or bombardment [E].
- Officers and file closers: where they are present and visible, reduce drift by about half (**x0.5**) [E].

### 3.3 Effect on effective strength

Strength lost beyond casualties is the sum of helpers, skulkers and ineffectives. Ineffective fraction in a fight of 60 minutes: **8-15%** of nominal fighting strength in Civil War regiments, **4-8%** in Napoleonic battalions [E]. Mark the ineffective figure as the parameter that matters most for effective strength, and calibrate it before trusting any tally.

---

## 4. Closing: contact and melee

### 4.1 How often bayonet charges contacted

- Most bayonet or sword charges did not reach contact; one side gave way at distance [S, reviews of Nosworthy's argument, secondhand; K].
- ACW bayonet and sabre wounds: under 1% of wounds treated (Medical and Surgical History summary) [S, existing melee_armor.md]. Napoleonic bayonet share: conflicting (2.4% vs 15-20%) and unresolved [S, existing note].

### 4.2 Ancient

- **Pila then charge:** one volley at 15-20 m, then close with the sword [S, Sabin summary]; contact measure is about 1-2 m, and "just outside measure" is 2-3 m [S, acoup].
- **Hoplite othismos:** the orthodox "shove" of eight-deep lines is contested. Krentz questions the mass-push picture; Hanson defends it. No duration figure for the push was found [S, reviews, gap]. The existing close_order_infantry.md treats it as seconds to minutes followed by a pressure contest.
- **Melee duration:** Sabin argues the sources describe battles of 1-3 hours, but continuous close contact of 30 minutes or more is implausible. Sabin et al. are attributed with the "thirty-or-so minutes" limit; the acoup author says they "may very well be right" and suggests micro-pulse contact could last "many minutes even to an hour or more" [S, acoup fetch].
- **Line replacement:** the Roman triplex acies rotated by interval passage [S, Polybius, via existing close_order_infantry.md].
- **Casualties:** the "victors rarely above ~5% dead" figure is attributed to Sabin in secondary summaries [S, weak], but the acoup text fetched did not contain it. Treat the 5% as a ceiling to test, not a fact [flag].
- **Pursuit:** Hanson argues real pursuit was limited by Hellenic convention and rough terrain [S, Hanson essay description]. Casualties in ancient battles are heavily concentrated in rout [S, existing morale_cohesion.md; K].

### 4.3 Medieval

- Hastings: the shield wall held much of the day, then broke after feigned retreats drew English units forward [S, existing melee_armor.md].
- Plate-armoured men fought dismounted at Agincourt and Towton in mud and sleet; fatigue and mud reduced effectiveness [S, existing melee_armor.md].
- Mounted charges against unbroken spear or pike lines usually stalled; horses refused to impale themselves [K].

### 4.4 18th c. / AWI

- British battalions attacked with one volley then the bayonet, partly because they could not sustain fire on broken ground [S, secondary].
- Bayonet contact against an intact line was rare; the defender usually broke at the charge or the volley [K].

### 4.5 Napoleonic

- French columns sometimes met British lines in close contact. Column attacks commonly failed in the firefight before contact [K, consistent with Nosworthy per reviews].
- Melee in the sense of sustained sword-and-bayonet combat within a battalion was short [K].

### 4.6 ACW

- The 20th Maine at Little Round Top: about 386 men, 125 casualties in roughly 90 minutes, bayonet charge when ammunition ran low [S, existing melee_armor.md].
- Most ACW melee was short, brief and sudden; the Civil War "bayonet charge" usually ended by the defender leaving [K].

### 4.7 Lulls and pulses

- Ancient and Napoleonic battles show standoff phases interspersed with brief contacts; the sim should model short contact bursts (minutes) separated by standoff (fire, reorganization) [S, Sabin; K for Napoleonic].
- Civil War lulls were common, especially in the evening after heavy fire [K].

### 4.8 Where casualties concentrate

- Losses concentrate in rout and pursuit, not in the first contact [S, existing morale_cohesion.md and melee_armor.md; K]. The ancient "5-10% for winners" figure is not verified; the Cowpens British losses (below) are heavily weighted to surrender and dragoon pursuit.

---

## 5. Cavalry conduct

- **Pace progression:** walk, trot, then gallop for the last 100-200 m; charges were not normally full gallop from far off [K].
- **Charge distance:** the classic reconstruction is charge from about 300-400 m (trot to canter, then gallop) [K].
- **Rallying:** cavalry regiments rallied after the charge by reforming behind, often 200-500 m back [K].
- **Pursuit discipline:** British cavalry is commonly described as uncontrollable in pursuit; the French and German cavalry usually rallied sooner. Specific source not checked [K, weak].
- **Cowpens:** Tarleton's dragoons pursued the militia after the volleys; Washington's cavalry pursued Tarleton, who escaped with about 54 cavalry [S, NPS/worldhistory summaries, varying counts].
- **Horse refusal against squares:** horses would not charge a formed square's bayonets; cavalry succeeded against broken or shaken infantry [K].

---

## 6. Skirmishers

- Skirmishers fought in loose order (1-2 m spacing), firing at will, with cover; they retreated in front of formed troops, usually by sections [K].
- Loss ratio: skirmishers generally lost fewer men per unit of fire than the line, because targets were small; in the Civil War, skirmish fights often produced more casualties per man than per volley [K].
- Ancient: javelin and light troops (peltasts, velites) threw from 15-25 m and retreated behind the heavy troops [S, Sabin/acoup; K].

---

## 7. Pursuit and surrender

- **When troops surrendered en masse:** when cut off, outnumbered, or out of ammunition with no path of retreat [K, consistent with morale_cohesion.md].
- **Cowpens:** British losses, 110 killed and 712 prisoners of whom 200 wounded (NPS figure) [S]; other sources give 500-800 captured, so the count is contested. American losses: 25 killed, 124 wounded [S].
- **Quarter:** given to officers and to men who stopped fighting in the AWI and Napoleonic periods, with occasional massacres; medieval and ancient quarter was inconsistent (Agincourt prisoner killings are documented in sources, but the sources are contested) [K].
- **Ancient:** Pharsalus-style slaughter in pursuit (Plutarch's 15,000 dead) is unverified [K]; Roman practice favoured selling captives as slaves and killing leaders [K].

---

## 8. Rest, hunger, cold, heat, and sleep loss

- **Night march before battle:** Tarleton's men marched at about 2-3 a.m. at Cowpens; accounts differ on exact times [S, NPS and Wikipedia summaries]. Their pursuit of Morgan's militia came after a long march and an early start, which fits a model of fatigue reducing performance. The sim should record "hours awake" and apply a fatigue penalty [E].
- **Heat and cold:** no checked figures. Use modifiers from melee_armor.md (plate energy cost) and morale_cohesion.md (weather) [E].
- **Exhaustion:** armour energy cost and the exponential output decay in melee_armor.md section 7.5 are the sim's current fatigue model; no battle-level validation was found [S, Askew et al. via existing note].

---

## 9. Simulation rules

1. **Fire control, battle mode:** each formation has a control state. Volleys are delivered in order; after **1-3 volleys** in the first **2-5 min** of contact, fire degenerates to individual fire at the battle rate (**1 round / 30-60 s per man** for Civil War units, **2-3/min** for Napoleonic and AWI). [S secondary, E for exact counts]
2. **Volley count before a charge:** British AWI and Napoleonic line: **1 general volley** at **40-50 yd (37-46 m)**, then charge. French column: **0 volleys**, advance under a skirmish screen. Prussian: **1 battalion volley** then platoon fire during the advance. Militia (Cowpens): **2 volleys** at **50 yd**, then withdraw **150 yd** behind regulars. [S secondary / K]
3. **Kneeling and rear rank:** rear rank of a 3-rank line fires at **0.5 weight**; a kneeling front rank in the same line adds **0.2 weight** and removes the rear's fire when blocked. [E]
4. **Firefight duration:** a line-vs-line fire exchange lasts **10-40 min** before a charge, withdrawal or morale break, with a hazard rate **0.03-0.06 per min** for the attacker to withdraw once losses exceed **5%** of the unit in 10 min. [E]
5. **Ammunition:** Civil War: **40-60 rounds** per man; running out forces a charge or withdrawal after **0-3 min** of empty fire. Napoleonic: **60 rounds** per man; resupply only from the rear, **1 cartridge box refill per 20 min**. [K / E]
6. **Fouling:** rate decays to **0.6x** over **20-30 rounds** without cleaning, with misfire multiplier from missile_and_firearms.md. [E]
7. **Men leaving the ranks:** per 60 min of engagement, **8-15%** of nominal fighting strength is lost to helping wounded, skulking and drift in the Civil War, **4-8%** in Napoleonic battalions. Officers present and visible halve this rate. [E; no primary]
8. **Charge contact:** a charge reaches contact in **<20%** of cases where the defender is intact and has fired a volley at 40-50 m; the defender breaks first in the rest. [E, consistent with melee_armor.md section 7.6]
9. **Contact pulse length:** melee contact is a pulse of **2-10 min** for line infantry, **5-30 min** for pike and hoplite blocks, with a standoff of at least **5 min** before a new contact. [S for Sabin's pulse model; E for exact numbers]
10. **Ancient pilum volley:** **1 volley** per man at **15-20 m** before contact, shield-disable on hit. [S, missile_and_firearms.md]
11. **Line replacement:** triplex-acies relief through intervals takes **10-20 s** per line change; relief counts as a fresh-unit morale boost. [E, close_order_infantry.md]
12. **Cavalry charge:** trot-to-gallop over **150-300 m**; **rally** after charge within **200-500 m**; British cavalry pursuit has **no** halt-on-command for the first **5 min** (pursuit overrun probability 0.5). [K / E]
13. **Horse refusal:** cavalry charge against an intact infantry **square** has success probability **0.05**; against a **line** with **no** volley fired at the charge, **0.3**. [E]
14. **Skirmishers:** loose order, **0.4x** casualty weight per volley against them compared to line; they retreat in sections when formed infantry closes within **100 m**. [E]
15. **Pursuit:** winner's casualties **0.05-0.10** of the unit's strength in a battle; loser's in pursuit **0.20-0.40** when cavalry pursues, **0.10-0.20** when infantry pursues (ancient and Napoleonic), with a surrender fraction **0.10-0.30** of routing troops when enclosed. [K / E; the 5% winner figure is unverified]
16. **Quarter:** surrender accepted at **0.8** probability by AWI and Napoleonic units; **0.5** for ancient and medieval units, dropping to **0.2** against an enemy known for massacres. [K / E]
17. **Fatigue from night march:** each hour awake beyond **18 h** reduces fire and melee output by **5%**, to a floor of **0.7x**. [E]
18. **Morale recovery after a firefight:** units that withdraw out of fire recover **+0.02 M/min** for 10 min before re-engaging. [E, morale_cohesion.md]

---

## 10. Gaps and what to check next

1. Hess, *Civil War Infantry Tactics* (2015): file-closer control and the share of men leaving the line. Highest priority for section 3.
2. Nosworthy, *With Musket, Cannon and Sword* ch. 11: assault sequences, firefight length, column failure in the firefight.
3. Hughes, *Firepower* (1997): battle-level fire rates and hit tables.
4. Haythornthwaite, *British Napoleonic Infantry Tactics* ("three ranks or two?" and "Firing" chapters): kneeling front rank and rear-rank effect.
5. Duffy, *Military Experience in the Age of Reason* (Minden, Quebec, Prussian rates).
6. Spring, *With Zeal and With Bayonets Only*: AWI volley counts.
7. Sabin 2000 full text: whether the 5% victor figure and the 30-minute contact claim appear there.
8. Krentz and Hanson: hoplite push duration and pursuit casualties.
9. Morgan's own Cowpens report: the precise volley count, against the two-or-three discrepancy.
10. Goldsworthy, *The Complete Roman Army*: pila sequence and pulse.

---

## Sources checked this pass

- Matthew Spring summary, Museum of the American Revolution: https://amrevmuseum.org/read-the-revolution/history/zeal-and-bayonets-only
- Acoup "Intermission: Battle Pulses" (fetched, Dec 2025): https://acoup.blog/2025/12/18/intermission-battle-pulses/
- Sabin 2000 PDF (linked, not read): https://www.Gwern.net/doc/history/2000-sabin.pdf
- Cowpens, NPS: https://www.nps.gov/articles/000/battle-of-cowpens.htm
- Cowpens, NPS Tarleton profile: https://home.nps.gov/people/banastre-tarleton.htm
- Cowpens, HistoryNet: https://historynet.com/morgans-tactical-magic-smashes-british-charge-at-cowpens/
- Cowpens casualty summary, Carolana: https://www.carolana.com/SC/Revolution/revolution_battle_of_cowpens.html
- Hess reviews, Journal of Military History: https://muse.jhu.edu/journals/journal_of_military_history/v073/73.1.hess.pdf
- Civil War ranges and fire rates, CFS Press (from existing note): https://www.cfspress.com/sharpshooters/battle-ranges.html
- Napoleonic volley practice, Weapons and Warfare: https://weaponsandwarfare.com/?p=13734
- Platoon firing, Warfare History Network: https://warfarehistorynetwork.com/?p=18254
- Krentz / hoplite review excerpts: https://faculty.uml.edu/ethan_spanier/Teaching/documents/CP8.2KrentzFightingbyRules.pdf
- Haythornthwaite, Osprey listing: https://ospreypublishing.com/british-napoleonic-infantry-tactics-1792-1815
- Duffy, Routledge listing: https://www.routledge.com/products/9780203976852
- Prussian rate claims (secondary): https://weaponsandwarfare.com/?p=18362
- Provost guards and skulkers, Civil War Talk: https://civilwartalk.com/threads/support-services-provost-guard.112968/
