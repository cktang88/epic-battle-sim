# Battle of Leuctra (371 BC): Conduct, Forces and Simulation Parameters

Purpose: per-contingent conduct data and checkpoints for the epic battle simulator, mapped onto `crates/sim/src/scenario.rs`.

Research status: partial. In this session I read the four ancient accounts in full English translation: Xenophon *Hellenica* 6.4.2-17 (Brownson, Loeb, Perseus TEI text), Plutarch *Pelopidas* 17-23 (Perrin, Loeb, Perseus TEI text), Diodorus 15.51-56 (Oldfather, Loeb, LacusCurtius), and Pausanias 9.13 (Jones, Loeb, Perseus TEI text). Section numbers inside a chapter come from the standard divisions; the fetched text did not always keep the section markers, so the sub-section numbers marked **[~]** may be off by one. I did **not** retrieve Hanson (1988, *Classical Antiquity* 7), Buckler (*The Theban Hegemony*, 1980), Buckler and Beck (2009), Lazenby (*The Spartan Army*, 1985/2012), Delbrück (*History of the Art of War* I, 1920) or Dahm (*Leuctra 371 BC*, Osprey 2021). Their positions below come from the Wikipedia article that cites them (fetched) and from memory, and are tagged.

Tags: **[S]** in a fetched primary text; **[SEC]** in a fetched secondary summary; **[M]** modern reconstruction, not read directly; **[D]** design assumption for the sim; **[UV]** unverified.


**Verification, 2026-11-30 (realism review).** Re-read for this review: Xenophon *Hell.* 6.4.8-15 (Brownson) and Diodorus 15.55-56 (Oldfather). The deployment and the 12 / 50 depths (Xen 6.4.10-12), the cavalry action in front and the beaten Spartan horse falling on its own hoplites (6.4.13), the push, the left giving way, and the trench and camp (6.4.14), and the casualties (6.4.15) all stand as recorded here. Diodorus' crescent and oblique order also stand. See `docs/research/grading/leuctra.md` ("Disposition keyframes") and `docs/research/review/leuctra_review.md`.

---

## 1. Sources and reliability

| Source | Date | Use | Reliability |
|---|---|---|---|
| Xenophon, *Hellenica* 6.4.2-15 | c. 360s-350s BC | The only contemporary account. Covers the Spartan route via Thisbae and Creusis and the camp at Leuctra (6.4.3-4); the Theban hill camp opposite (6.4.4); the council after the morning meal and wine at midday (6.4.8); Spartan mercenaries and horse driving the departing Boeotian camp followers back (6.4.9); cavalry in front of both phalanxes and the poor Spartan horse (6.4.10-11); Spartans 12 deep, Thebans "not less than fifty shields" (6.4.12); cavalry beaten and falling on its own hoplites, the Theban companies charging, Cleombrotus carried off alive (6.4.13); deaths of Deinon, Sphodrias and Cleonymus, the Spartan right pushed back, the left giving way, the retreat over the trench to the camp (6.4.14); "almost a thousand" Lacedaemonians and about 400 of some 700 Spartiates dead, and the truce (6.4.15) [S] | High for sequence and Spartan losses. Pro-Spartan, and never names Epaminondas or Pelopidas in the battle |
| Plutarch, *Pelopidas* 17-23 | c. AD 100 | Sacred Band of 300, formed by Gorgidas and kept as one unit by Pelopidas (18-19); Cleombrotus' force "ten thousand men-at-arms and a thousand horse" (20.1); Pelopidas, not a boeotarch, commanding the Band (20.2); the oblique advance, the Spartan extension and Pelopidas' charge at the run (23.1-4) [S] | Medium. The only source for the extension (hyperkerasis) and the Band's charge |
| Diodorus 15.51-56 (from Ephorus) | 1st c. BC | "Not more than six thousand" Boeotians (15.52.2); seven boeotarchs, vote 4:3 (15.53.3); Jason's 1,500 foot and 500 horse and Archidamus' second army (15.54.5-7, which Xenophon contradicts); best men on one wing, the weakest told to avoid battle and withdraw gradually, "oblique formation" (15.55.2); Spartans "in crescent formation" on both wings, the Theban elite wing at double-quick (15.55.3); Cleombrotus dying of many wounds and the mound of dead round him (15.55.5); the fight for the body and the eventual rout (15.56.1-2); more than 4,000 Lacedaemonian dead against about 300 Boeotian (15.56.4) [S] | Low-medium. Jason and Archidamus are misplaced (Loeb notes 46-47); the 4,000 dead is an exaggeration (Loeb note 50); no cavalry action at all |
| Pausanias 9.13.2-12 | 2nd c. AD | Chaereas massacred at the pass, march over the hills to Leuctra (9.13.3); seven boeotarchs, 3:3 split then Brachyllides' vote (9.13.6-7); Thespians and other unwilling Boeotians allowed to leave before the battle (9.13.8); allies "giving way wherever the enemy attacked" (9.13.9); the fight round Cleombrotus' body (9.13.10); Epaminondas makes the allies take up their dead first, "some ... took up no dead at all, as not a man of them had fallen" (9.13.11); 47 Theban/Boeotian dead, "more than a thousand" Lacedaemonians (9.13.12) [S] | Medium. Late, but the burial story is a precise and checkable detail |
| Frontinus, Polyaenus | 1st-2nd c. AD | Rhetorical ratios (24,000 foot + 1,600 horse vs 3,600 + 400; 40,000 vs 6,000) [SEC, via Wikipedia] | Low |
| Hanson, "Epaminondas, the Battle of Leuctra, and the 'revolution' in Greek battle tactics" (*Cl. Ant.* 7, 1988) | 1988 | Depth, the Sacred Band and the left-wing attack each had precedents; "none can be seen as either revolutionary or even especially novel" (p. 209) [SEC] | High (argument); not read |
| Buckler (1980); Buckler and Beck (2009, p. 115) | 1980/2009 | The Sacred Band fought as a unit at the head of the Theban column; no separate flank manoeuvre [SEC] | High; not read |
| Delbrück (1920, pp. 167-168) | 1920 | Rejects Köchly and Rüstow's flank attack by the Band out of the column: "nothing whatever is to be found in Plutarch about a breaking-out from the column" [SEC] | High; not read |
| Lazenby, *The Spartan Army* | 1985 | Mora organisation, the enomotia of three files of twelve at Leuctra, four of the six morai present (from Xen. 6.4.12, 6.4.17) [M, from memory] | High; not read |
| Wikipedia "Battle of Leuctra" (fetched) | current | Modern consensus figures (about 10,000 infantry incl. 700 Spartiates and 1,000 cavalry against 7,000 infantry and 700 cavalry), date 6 July 371 BC (Dahm 2021; Plut. *Ages.* 28.5) [SEC] | Pointer only |
| HistoryNet, "Battle of Leuctra" (fetched) | popular | 9,000 hoplites, 1,000 peltasts and 1,000 horse (2,300 Lacedaemonians incl. 700 peers) against 6,000 hoplites (4,000 Theban), 1,000 peltasts and 1,500 horse; camps on the southern and northern foothills [SEC] | Low; unreferenced |

**Known conflicts to flag**
- **Spartan strength.** Plutarch gives 10,000 hoplites and 1,000 horse (*Pel.* 20.1) [S]. Xenophon gives no total but implies four morai (6.4.17: the ephors call out "the two remaining regiments") and some 700 Spartiates (6.4.15) [S]. Diodorus has a "huge army" and adds Archidamus' second army before the battle, which Xenophon places after it [S]. The sim uses about 10,300 men: 9,300 hoplites and 1,000 horse.
- **Boeotian strength.** Diodorus gives "not more than six thousand" (15.52.2) [S]. Modern estimates run 6,000-7,000 hoplites plus 700-1,500 horse [SEC]. The Thespians left before the battle (Paus. 9.13.8) [S]. The sim uses 6,500 hoplites and 800 horse.
- **Where the Sacred Band stood.** Plutarch says Pelopidas "darted forth from his position ... with his band of three hundred on the run" (23.2) [S]. Köchly and Rüstow read this as a flank attack out of the column. Delbrück, Buckler and most moderns put the Band at the head of the column [SEC]. The sim cannot place a separate 300-man command as the front ranks of the column (section 10), so the Band is set on the column's outer (left) shoulder, where Plutarch's charge meets the extending Spartan right. This is a **[D]** compromise.
- **Oblique order.** Diodorus calls it "oblique" (15.55.2) and Plutarch "drawing his phalanx obliquely towards the left" (23.1) [S]. Hanson argues the echelon followed from the depth of the left, not from a planned novelty [SEC]. Either way, the orders are the same: the left leads and the rest is held back.
- **Spartan losses.** "Almost a thousand" Lacedaemonians (Xen. 6.4.15), "more than a thousand" (Paus. 9.13.12) and "more than four thousand" (Diod. 15.56.4) [S]. Checkpoints use Xenophon's figure.
- **Boeotian losses.** 47 (Paus. 9.13.12) or about 300 (Diod. 15.56.4) [S].
- **Date.** 6 July 371 BC: Plutarch *Ages.* 28.5 puts the battle twenty days after the peace, and Xenophon 6.4.16 says the news reached Sparta on the last day of the Gymnopaediae [S/SEC].

---

## 2. Order of battle

### 2.1 Boeotian side (Epaminondas, boeotarch)

| Contingent | Leader | Strength | Equipment | Depth | Frontage | Position / role |
|---|---|---|---|---|---|---|
| **Theban column** | Epaminondas in person (Diod. 15.55.2 "intending to give to the finish with them himself") [S] | ~3,700 in the sim, plus the Band, to make ~4,000 Thebans [SEC/D] | Hoplite: aspis, dory (~2.4 m), bronze helmet, cuirass for some [M] | "Not less than fifty shields" (Xen. 6.4.12) [S] | ~74 files x 0.9 m = ~67 m [D] | Left wing, opposite the king; aimed at "that part of the army which was around the king" (Xen. 6.4.12) [S] |
| **Sacred Band** (*hieros lochos*) | Pelopidas (not boeotarch; Plut. *Pel.* 20.2) [S] | 300 (Plut. *Pel.* 18.1) [S] | Hoplite; a permanent unit lodged and trained at state expense in the Cadmeia (18.1) [S] | Unknown; the sim uses 12 [D] | ~25 files = ~23 m [D] | At the head of the column (Buckler, Delbrück) [SEC]; on its left shoulder in the sim [D] |
| **Other Boeotians** (centre and right) | The other boeotarchs (seven in all: Diod. 15.53.3; Paus. 9.13.6-7) [S] | ~2,500 [D, from 6,000-7,000 total minus 4,000 Thebans] | Hoplite | Not given; the sim uses 8 [D] | ~280 m [D] | Refused: told "to avoid battle and withdraw gradually during the enemy's attack" (Diod. 15.55.2) [S] |
| **Boeotian cavalry** | Unnamed [UV] | 700-1,500 [SEC]; 800 in the sim [D] | Javelins, no stirrups | - | - | Posted in front of the phalanx (Xen. 6.4.10). "In good training as a result of the war with the Orchomenians and the war with the Thespians" (6.4.10) [S] |
| Light troops / peltasts | - | ~1,000 (HistoryNet) [SEC, UV] | - | - | - | Not described in the primary accounts of the action. **Omitted** [D] |
| Camp followers and unwilling Boeotians | - | Unknown | - | - | - | Leaving the camp. Spartan mercenaries and horse drove them back into the Boeotian camp, "thereby they made the Boeotian army much larger" (Xen. 6.4.9) [S]. Pausanias says the Thespians left (9.13.8). Pre-battle; **not modelled** |

### 2.2 Lacedaemonian side (King Cleombrotus)

| Contingent | Leader | Strength | Equipment | Depth | Frontage | Position / role |
|---|---|---|---|---|---|---|
| **Spartiates about the king**: the 300 hippeis (royal guard) and other Spartiates | Cleombrotus; polemarch **Deinon**; **Sphodrias** (tent-companion) and his son **Cleonymus** (Xen. 6.4.14) [S] | ~700 Spartiates present (Xen. 6.4.15) [S] | Full hoplite panoply, red cloak [M] | 12: "each half-company three files abreast ... not more than twelve men deep" (Xen. 6.4.12) [S] | ~58 files = ~52 m [D] | Right wing. The king fought with the first mora (Lazenby [M]) |
| **Perioikoi and other Lacedaemonians in the morai** | Polemarchs [S: "the polemarchs" took command after the battle, 6.4.15] | ~1,600 [D: 4 morai of ~576 = ~2,300 Lacedaemonians, Lazenby [M], minus 700 Spartiates] | Hoplite, Spartan-drilled | 12 [S] | ~120 m in two blocks [D] | Either side of the Spartiates. In the sim, one inner mora and one outer (the outer one carries out the extension) |
| **Peloponnesian allies** | Unnamed allied commanders; Diodorus' Archidamus is a doublet (Loeb n. 47-48) [S] | ~7,000 [D: Plutarch's 10,000 minus ~2,300 Lacedaemonians, rounded down for the mercenaries and peltasts] | Hoplite | Not given; the sim uses 8 [D] | ~790 m [D] | Left wing. "Without heart for fighting, while some of them were not even displeased" (Xen. 6.4.15); "giving way wherever the enemy attacked them" (Paus. 9.13.9) [S] |
| **Lacedaemonian cavalry** | Unnamed [UV] | 1,000 (Plut. *Pel.* 20.1) [S] | Javelins | - | - | In front of the phalanx (Xen. 6.4.10). "Exceedingly poor": the rich kept the horses, and riders "least strong of body and least ambitious" were mounted at a moment's notice (6.4.11) [S] |
| Mercenaries under **Hieron**, Phocian peltasts, Heracleot and Phliasian horse | Hieron [S] | Unknown | - | - | - | Raided the departing Boeotian camp followers before the battle (6.4.9) [S]. **Omitted** [D] |

---

## 3. Terrain

| Feature | Value | Tag |
|---|---|---|
| Field | "The space between the armies was a plain" (Xen. 6.4.10) | [S] |
| Camps | Spartans camped at Leuctra in Thespian territory; "the Thebans encamped on the opposite hill not very far away" (Xen. 6.4.4). The Spartan camp was "not on ground which was altogether level, but rather on the slope of a hill", with a trench in front (6.4.14) | [S] |
| Approach | The Boeotians "after surmounting some ridges, suddenly caught sight of the Lacedaemonians covering the entire plain of Leuctra" (Diod. 15.53.2) | [S] |
| Orientation | Spartans on the southern foothills, Boeotians on the northern (HistoryNet; Myke Cole's Osprey blog, not fetched: 403) | [SEC/UV] |
| Plain width, ridge-to-ridge distance | Not found in any fetched source | [UV] |
| Monument | Tombs of the daughters of Scedasus "in the plain of Leuctra" (Plut. *Pel.* 20.3); the modern tropaion is a reconstruction | [S]/[SEC] |
| Leuctra (modern Lefktra, formerly Parapoungia) to Thebes | ~11-16 km | [SEC] |

**Sim coordinates (metres).** x east, y south (bearing 0 = up/north, the repo convention). The Boeotian ridge (h 30 m) runs along y ~ 600-650 and the Spartan ridge along y ~ 2500-2550. The Spartan camp trench is at y = 2230. The Boeotian column front is at y = 1250 facing 180, and the Spartan line at y = 1900 facing 0: 650 m apart **[D]**, with cavalry 90 m in front of each phalanx. Both the Spartan right and the Theban left are at the **east** end. The Spartan right ends at x = 1700, and the Theban column (x ~ 1580-1647) is centred on the Spartiates (x ~ 1614).

---

## 4. Timeline and conduct

No source gives clock times except Xenophon's "after the morning meal ... at the middle of the day" (6.4.8) [S]. The sim starts at 13:00 **[D]**.

### Phase 0: Before the battle
- Cleombrotus' friends and enemies push him to fight (Xen. 6.4.5) [S]. The boeotarchs vote to fight 4:3 (Diod. 15.53.3; Paus. 9.13.6-7) [S].
- Omens are staged or exploited: the Leuctrides' tomb is garlanded, the arms vanish from the Heracleium, and the Trophonius oracle is invoked (Xen. 6.4.7; Diod. 15.53.4-54.4; Plut. *Pel.* 20-22) [S]. These affect morale: Boeotian `motivation` is high [D].
- Spartan mercenaries and horse drive the departing Boeotian camp followers back (Xen. 6.4.9) [S]. Not modelled.

### Phase 1: Cavalry screens (T+0 to ~T+5 min)
- Both sides post their horse in front of the phalanx (Xen. 6.4.10) [S].
- "Before the troops under him so much as perceived that he was advancing, the horsemen had already joined battle and those of the Lacedaemonians had speedily been worsted; then in their flight they had fallen foul of their own hoplites" (6.4.13) [S].
- **Checkpoint:** the Spartan horse is routed first, before the phalanxes meet.

### Phase 2: Oblique advance and the Spartan extension (~T+0 to ~T+8)
- Epaminondas draws his phalanx "obliquely towards the left" (Plut. 23.1). The weak wing is told to avoid battle and give ground (Diod. 15.55.2) [S].
- The Spartans "understood what he was doing and began to change their formation; they were opening up their right wing and making an encircling movement" (Plut. 23.1-2) [S]. Diodorus' "crescent formation" (15.55.3) may describe the same thing [M].
- The Lacedaemonians advance in step to the pipes [M; Thuc. 5.70 for Mantinea, not specific to Leuctra].

### Phase 3: The Sacred Band and the column strike (~T+5 to ~T+15)
- Pelopidas comes up "with his band of three hundred on the run ... before Cleombrotus had either extended his wing or brought it back again into its old position", so that "the Lacedaemonians were not standing in array, but moving confusedly about among each other when his onset reached them" (Plut. 23.2) [S].
- The Theban column engages "in double-quick time" (Diod. 15.55.3) [S]. "The companies of the Thebans were now charging upon them" (Xen. 6.4.13) [S].

### Phase 4: The fight round the king (~T+10 to ~T+40)
- At first Cleombrotus' men had the better of it: "they would not have been able to take him up and carry him off still living, had not those who were fighting in front of him been holding the advantage at that time" (Xen. 6.4.13) [S].
- Cleombrotus "perished in an heroic resistance after sustaining many wounds"; "a great mound of corpses" piled up round his body (Diod. 15.55.5). The Spartans recover the body (Diod. 15.56.1). To lose a king's body was "the greatest disgrace" (Paus. 9.13.10) [S].
- Deinon, Sphodrias and Cleonymus fall. "Then the royal bodyguard, the so-called aides of the polemarch, and the others fell back under the pressure of the Theban mass" (Xen. 6.4.14) [S]. "At first, as they gave ground they would not break their formation" (Diod. 15.56.2) [S].
- **Duration:** no source. A short fight is implied ("short, sharp", HistoryNet [SEC]). The sim allows 10-60 min of infantry contact **[D]**.

### Phase 5: The left gives way and the army retires to camp
- "Those who were on the left wing of the Lacedaemonians, when they saw that the right wing was being pushed back, gave way" (Xen. 6.4.14) [S].
- They "crossed the trench which chanced to be in front of their camp" and "grounded their arms at the spot from which they had set forth" (6.4.14) [S]. This was an orderly retirement, not a dissolution. Diodorus does have "utter rout" (15.56.2) [S].
- Pursuit: "Epameinondas' corps pursued the fugitives" (Diod. 15.56.3). There is no long pursuit to the camp, and the Spartans kept their camp [S]. The Boeotians did not storm it.

### Phase 6: After the battle
- Some Spartans want to fight for the bodies. The polemarchs, seeing the losses and the allies' mood, ask for a truce (Xen. 6.4.15) [S].
- Thebans set up a trophy (Xen. 6.4.15) [S]. Epaminondas makes the allies take up their dead first (Paus. 9.13.11) [S].
- The Spartans are allowed to depart under truce, after Jason's mediation (Xen. 6.4.20-26; Paus. 9.13.12) [S].

---

## 5. Casualties

| Item | Value | Tag |
|---|---|---|
| Lacedaemonians killed | "Almost a thousand" (Xen. 6.4.15); "more than a thousand" (Paus. 9.13.12); "more than four thousand" (Diod. 15.56.4) | [S] |
| Spartiates killed | ~400 of ~700 (Xen. 6.4.15) = ~57% | [S] |
| Spartan allies killed | Very few: "some of the allies took up no dead at all, as not a man of them had fallen" (Paus. 9.13.11) | [S] |
| Boeotians killed | 47 (Paus. 9.13.12); ~300 (Diod. 15.56.4) | [S] |
| Leaders | Cleombrotus mortally wounded and carried off alive (Xen. 6.4.13), dead (Diod. 15.55.5; Paus. 9.13.10). Deinon (polemarch), Sphodrias and Cleonymus killed (Xen. 6.4.14) | [S] |
| Spartan-side fraction | ~1,000-1,200 of ~10,300 = 10-12% (Xenophon/Pausanias); ~40% (Diodorus) | [S-derived] |
| Lacedaemonian-wing fraction | ~1,000 of ~2,300 = ~43% | [S/M-derived] |
| Boeotian fraction | 0.6-4% | [S-derived] |

The Lacedaemonian dead were concentrated in the king's wing and fell in the frontal fight round Cleombrotus (Diod. 15.55.4: "taking all the blows in front") rather than in a long pursuit [S].

---

## 6. Leaders and how they mattered

- **Epaminondas** (boeotarch): carried the vote to fight, chose the deployment, and fought with the elite wing (Diod. 15.53.3, 15.55.2) [S]. Sim: skill 0.95, aggression 0.75, `leads_from_front`.
- **Pelopidas** (Sacred Band): acted on his own initiative at the decisive moment (Plut. 23.2) [S]. Sim: initiative 0.9, aggression 0.9, obedience 0.6, `leads_from_front`. The Band charge is issued by Pelopidas himself (`from: sacred_band`).
- **Cleombrotus** (king): pressed into battle by political opinion at home (Xen. 6.4.5) [S]. Fought in the front at the king's post and was mortally wounded [S]. Sim: skill 0.55, courage 0.9, `leads_from_front`.
- **Deinon** (polemarch), **Sphodrias**, **Cleonymus**: fell round the king (Xen. 6.4.14) [S]. Sim: Deinon leads the Spartiate command, `leads_from_front`.
- **Allied commanders**: unwilling (Xen. 6.4.15; Paus. 9.13.9) [S]. Sim: caution 0.65, aggression 0.3; allied `motivation` -0.5 (the hostage Thebans' value at Thermopylae; `sourced` block, docs/research/audit/circ_leuctra_report.md).

---

## 7. Military conduct (hoplite warfare)

| Topic | Evidence | Sim mapping |
|---|---|---|
| **Pace** | Spartans advance slowly in step to the aulos (Thuc. 5.70, Mantinea 418 BC) [M]. Thebans at the double over the last stretch (Diod. 15.55.3) [S]. Marathon's run is the precedent (Hdt. 6.112) [S] | Spartans `walk`; column `walk`, then `run` inside 150 m; Band `run` |
| **Othismos** (shove) | Diodorus credits the "denseness of their lines" (15.55.4) and Xenophon "the pressure of the Theban mass" (6.4.14) [S]. Whether hoplite battle was a literal mass shove is disputed: Hanson and Luginbill for, Krentz and van Wees for a looser fight [M] | `hoplite_phalanx.push_depth`: the depth factor 1 + 0.5 ln(1 + ranks/4) gives 2.3 for 50 ranks against 1.69 for 12 |
| **Rank spacing** | ~0.9 m per file in close order (the repo's `hoplite_phalanx`, `close_order_infantry.md`) [M] | file_w 0.9, rank_d 1.0 |
| **How many ranks fight** | The front two or three ranks use their spears; the rear ranks add weight and replace casualties [M] | melee_ranks 2.5 |
| **Spartan drill** | Spartans "trained and accustomed themselves to nothing so much as not to straggle or get into confusion upon a change of formation" (Plut. 23.3) [S]. Enomotia-based drill (Xen. *Lac. Pol.* 11) [M] | `drill` 1.6 for Spartiates and 1.4 for perioikoi in the morai |
| **Morale tiers** | Spartiates would not yield ground; after the king fell they were "bound by necessity not to give way" (Paus. 9.13.10) [S]. Perioikoi were trained with them in mixed morai [M]. Allies were unwilling (Xen. 6.4.15) [S] | Spartiates quality 0.97, motivation 0.8; perioikoi 0.8; allies 0.65 with motivation -0.5; the Theban column quality 0.852, the Lacedaemonian wing's mean, for Diod. 15.55.2 ('the bravest men') and Paus. 9.13.9 ('not badly matched') (circ_leuctra_report.md) |
| **Cavalry** | Weak on both sides by later standards. The beaten Spartan horse disordered its own phalanx (Xen. 6.4.13) [S] | `greek_cav`; Spartan horse quality and discipline 0.4, experience 0 (riders given horse and arms on the day, Xen. 6.4.11; circ_leuctra_report.md) |
| **Quarter and pursuit** | Greek hoplite pursuit was usually short, and a beaten phalanx that kept order was seldom destroyed [M]. The Spartans retired to their camp, and the victors did not attack it [S] | Boeotian side `pursuit: limited`, orders `pursue: false`; Spartan side `pursuit: never` |
| **Truce for the dead** | Asking for the bodies under truce was an admission of defeat. Here the polemarchs asked; Epaminondas used the burial order to expose Spartan losses (Xen. 6.4.15; Paus. 9.13.11) [S] | Not modelled (post-battle) |
| **Heat** | Early July in Boeotia; midday battle [S-derived]. No source mentions heat effects | `temp_c` 32 [D] |

---

## 8. Validation checkpoints

| ID | Checkpoint | Grade | Source |
|---|---|---|---|
| boeotian_win | Boeotian victory | A | All sources |
| spartan_right_routs | Spartan right (the king's command) broken 13:05-14:30 | A | Xen. 6.4.14; Diod. 15.56.2 |
| spartiates_break_window | Spartiates give way 13:10-14:00 | B | Short fight [D] |
| spartan_losses | Spartan-side losses 7-20% | A | Xen. 6.4.15; Paus. 9.13.12 |
| lacedaemonian_losses | Lacedaemonian wing losses 30-60% | B | Xen. 6.4.15 |
| spartiate_losses | Spartiate losses 40-75% (~57%) | B | Xen. 6.4.15 |
| boeotian_losses | Boeotian losses at most 6% | A | Paus. 9.13.12; Diod. 15.56.4 |
| boeotian_losses_floor | Boeotian losses at least 0.5% | C | Diod. 15.56.4 |
| ratio | Spartan:Boeotian dead 3-25 | B | Derived |
| cleombrotus_falls | Cleombrotus killed 13:05-15:00 | A | Xen. 6.4.13; Diod. 15.55.5 |
| epaminondas_lives | Epaminondas survives | B | All sources |
| allies_light | Allied losses at most 4% | B | Paus. 9.13.11 |
| boeotian_right_unbroken | Refused wing never broken | B | Diod. 15.55.2-3 |
| spartan_cav_first | Spartan horse routs 13:00-13:25 | B | Xen. 6.4.13 |
| column_contact | Column contact 13:05-13:35 | B | Xen. 6.4.13 |
| band_contact | Band contact 13:05-13:35 | C | Plut. 23.2 |
| spartan_army_breaks | Spartan army retires 13:15-15:00 | B | Xen. 6.4.14 |
| boeotian_army_holds | Boeotian army never breaks | A | All sources |

`leader_killed` counts only a death, not a wound. Cleombrotus was carried off alive and died of his wounds, which the checkpoint treats as killed.

---

## 9. Scholarly disagreements (summary)

1. **Innovation or not**: Adcock and Cawkwell, for a revolution, against Hanson (1988), Buckler and Beck (2009) [SEC].
2. **Sacred Band position**: Köchly and Rüstow, and Anderson (1970), for a separate flank charge; Delbrück, Buckler, Tuplin and Dahm for the head of the column [SEC].
3. **Cavalry's role**: Xenophon makes the cavalry rout an important cause; Diodorus omits it. Cary (*CAH* VI) stresses cavalry-infantry co-ordination (Loeb n. 49); a *JHS* article ("Hoplites and heresies") treats cavalry as a supplement and depth as decisive [SEC].
4. **Numbers**: Plutarch's 10,000 + 1,000 against Frontinus and Polyaenus; Boeotians 6,000 (Diodorus) to 7,000+ (moderns) [S/SEC].
5. **Spartan "crescent"** (Diodorus) and **extension** (Plutarch): one manoeuvre or two? [M]

---

## 10. Simulation parameters (schema mapping) and engine compromises

Scenario: `scenarios/leuctra.json`, `era` ancient, `start` 13:00, `duration_h` 3, `temp_c` 32, dry ground.

New unit types (`crates/sim/data/ancient.json`), modelled on the existing hoplite entries:
- `theban_hoplite`: as `athenian_hoplite` (melee 0.014, the same protection and load), with quality 0.75, discipline 0.75 and drill 1.1. The Thebans had seven years of continuous campaigning since 378 (Orchomenus, Tegyra, Thespiae: Xen. 6.4.10; Plut. *Pel.* 16-17) [S], so they sit above citizen-militia levels and below the Spartiates [D].
- `sacred_band`: melee 0.016 and protection 0.8/0.6, as `spartan_hoplite`; quality and discipline 0.95; drill 1.5. A permanent, state-maintained corps "never beaten until Chaeronea" (Plut. *Pel.* 18.1, 18.5) [S]. The values are pitched between the hypaspists (0.93) and the Spartiates (0.97) [D].
- `perioikoi_hoplite`: melee 0.014; protection as the Spartiates; quality 0.8, discipline 0.85, drill 1.4. They served in the same morai under Spartan officers and drill [M, Lazenby]. Their quality is lower because they did not have the agoge [D].

Command tree. The Spartan horse and the allies are separate top-level commands, so that Cleombrotus (`leads_from_front`) is placed with the Lacedaemonian element nearest the enemy, not with the cavalry screen. The engine puts a front-leading leader at the element of his command tree that is nearest an enemy. The Boeotian horse is separate for the same reason (Epaminondas).

Orders scripted, and nothing else:
1. Horse attacks horse at 13:00 (Xen. 6.4.10). The Boeotian horse does not pursue. Once the Spartan horse has routed, it re-forms on the column's outer flank [D].
2. The column attacks the king's position at the walk, and runs inside 150 m (Diod. 15.55.3). The run is not triggered before 13:04, so the enemy cavalry screen does not set it off.
3. The Band advances on the column's shoulder against the outer mora. When the Spartan right begins to extend, Pelopidas orders the charge at the run against it (Plut. 23.2).
4. The Boeotian right moves up 150 m in echelon and withdraws 150 m behind its start line when the enemy comes within 200 m (Diod. 15.55.2-3).
5. Cleombrotus advances at 13:02 at the walk, straight ahead (Xen. 6.4.13). The allies advance at the walk (Diod. 15.55.3).
6. When the column is within 300 m of the outer mora (not before 13:05), the outer mora moves out to the right and forward (hyperkerasis). Once the Spartiates are engaged, it wheels in on the column (Plut. 23.1-2).

Engine compromises **[D]**:
- The Band cannot be both its own command and the front ranks of the column. The engine has no rear-rank push support between separate elements, so it is placed on the column's left shoulder.
- Light troops, Hieron's mercenaries and the pre-battle raid on the camp followers are omitted.
- The cavalry-into-own-phalanx disorder relies on the engine's "routers barge through friends" spacing.

Open questions: plain width and ridge distance; Boeotian cavalry numbers; whether the allies actually advanced to contact (Diodorus' crescent) or only made a show.
