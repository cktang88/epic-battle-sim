# Battle Research Brief: Marathon (490 BC), Hydaspes (326 BC), Zama (202 BC)

Purpose: calibration data for the epic battle simulator. Every timing below is an estimate unless marked as sourced. Ancient sources give almost no clock times, so timeline checkpoints are expressed as ordering constraints, relative durations and wide bands. Confidence tags: [H] high, [M] medium, [L] low.

Primary-text references (Herodotus 6.102-117, Arrian Anabasis 5.8-19, Curtius 8.13, Polybius 15.9-15, Livy 30.29-35) were NOT re-read in this session. They are cited from memory and must be checked against Perseus or a translation before being treated as validated.

---

## 1. Marathon (12 September 490 BC, per the standard dating [M])

### 1.1 Sources and reliability
- **Herodotus 6.102-117** is the only near-contemporary narrative (written c. 430s BC, about 60 years after the event). He gives no Persian army size. He gives the fleet as 600 triremes (6.95) and calls the infantry "large" [H]. Casualties: 6,400 Persian bodies counted on the field, 192 Athenian dead (6.117) [H as text, M as fact].
- **Pausanias (1.32) and Plutarch (De Malignitate, Aristides)** give troop numbers of 9,000 Athenians and 1,000 Plataeans, and a Persian total of 300,000 [M]. Justin gives 600,000 Persians and 10,000 Athenians [M]. Simonides' 200,000 and Plato's 500,000 are rhetorical totals, not evidence.
- **Modern scholarship** treats the Persian field army as roughly 20,000-25,000 infantry plus about 1,000 cavalry, with a much larger number of Persian rowers and fleet personnel [M]. Estimates run from about 20,000 (Bengtson, Davis) to 60,000 (common middle view) to 90,000+ (Meier) [M]. The main argument is about whether the fleet capacity constrains army size.
- Source: [Wikipedia, Battle of Marathon](https://en.wikipedia.org/wiki/Battle_of_Marathon) (aggregates the figures above; use only as a pointer to the primary sources).

### 1.2 Order of battle
| Side | Claimed | Modern estimate | Notes |
|---|---|---|---|
| Athens + Plataea | 9,000 + 1,000 (Pausanias/Plutarch) | 9,000-10,000 hoplites + ~1,000 Plataean, light/auxiliary minimal [M] | Ratio about 2:1 to 3:1 against Athens [M] |
| Persia (army) | 200,000-600,000 (ancient, inflated) | ~20,000-25,000 infantry, ~1,000 cavalry, cavalry not engaged [M] | Persian cavalry absent from the field action (terrain) [M] |
| Persia (fleet) | 600 triremes (Herodotus 6.95) | Crew not known; affects army-size argument [M] | Fleet sails for Athens after the battle (6.115) [M] |

Equipment and formation:
- Greeks: hoplites with aspis, spear, bronze cuirass/helmet. Athenian ten tribes, Plataeans on the left. Miltiades' deployment reportedly had the centre (Leontis and Antiochis) four ranks deep and the wings eight deep [M; the exact depth numbers are a textual reading, Herodotus 6.111, and are disputed].
- Persians: wicker shields, bows, short spears, lighter armour. Infantry stood in depth with Sakae in the centre [M].

Commander personalities that matter for the sim:
- **Miltiades**: former Chersonese tyrant, experienced in Persian warfare. Decided to fight rather than wait for Sparta, and to thin the centre and envelop. Herodotus credits the initiative to him and the other strategoi [M].
- **Datis/Artaphernes** (Persian commanders): Datis commanded the expedition; the choice to land on the plain was theirs [M].

### 1.3 Terrain
- The Marathon plain runs roughly north-east from Athens, about 27 km away, and is bounded by hills and a marsh. The Athenian camp sat on a spur of Mount Agrieliki [M].
- Approach distance given by Herodotus: "not less than 8 stadia" (6.112). With the Attic stadion at about 185 m, that is about 1.48 km [M].
- Archer engagement zone (beaten zone) assumed about 200 m [M, modern assumption].
- A marsh (later drained) lay near the Persian lines. Pausanias and Herodotus' accounts of Persians drowning in the marsh are reported but not reliable in detail [L].
- Persian cavalry could not operate effectively on the broken ground [M].

Sim parameters (estimates):
- Plain width along the front: approximately 1.5-2 km [L].
- Approach to contact: 1,480 m covered, the Greek advance at walking pace (~1 m/s) for the first ~200 m then running (~3 m/s), so the run takes roughly 8 minutes [M-derived, not sourced].

### 1.4 Timeline (estimates)
1. **Deployment (T-0 to T+30 min, est.)**: Persians deploy on the plain with cavalry effectively not engaged. Greeks hold the hill side and wait several days before the decision to attack, per Herodotus (6.110).
2. **Advance (T+0 to T+10 min)**: Greeks march the 1.48 km, reach the beaten zone and run the final stretch. Herodotus says they ran, which is disputed as implausible for full hoplite kit over the whole distance [M].
3. **Arrow phase (T+8 to T+10 min)**: Limited arrow fire during the run. Greek armour absorbs most casualties [M].
4. **Contact and centre collapse (T+10 to T+30 min)**: The thin Athenian/Plataean centre gives way; Persian centre (Persians + Sakae) pushes inland [M].
5. **Wing envelopment (T+30 to T+90 min, est.)**: Athenian and Plataean wings rout the Persian flanks and turn in on the centre. This double envelopment is the decisive phase [M].
6. **Rout and flight (T+90 to T+120 min, est.)**: Persians flee to the marsh and to ships. Greek casualties are concentrated in the initial contact and the rout; Persians losses are high in the marsh [M].
7. **Fleet phase (later same day)**: Persian fleet attempts to sail round Cape Sounion toward Athens; the Athenians march back roughly 40 km, arriving in the afternoon, and the fleet turns away (6.115) [M].

Duration of the field battle: estimated 2-3 hours [L, modern inference; no ancient figure].

### 1.5 Key mechanics the sim must reproduce
- Asymmetric line length and depth: the Greeks deliberately thin the centre and deepen the wings [M].
- Run-through-missile-fire: short unit exposure to archery before contact, with armour reducing casualties [M].
- Centre collapse must not end the battle; wing routs must turn inward and encircle the centre [M].
- Cavalry denial: terrain restricts cavalry, so Persian cavalry should contribute little [M].
- Morale cascade: flanks break before the centre, pursuit ends the Persian army as a unit [M].
- Fleet coupling: a parallel objective (Athens) that can pull Persians off the field [M].

### 1.6 Casualties
- Persian dead on field: 6,400 (Herodotus, counted) [H as text]. Modern plausible band: 5,000-6,500 on field, with additional deaths in the marsh and ships [M].
- Athenian and Plataean dead: 192 Athenians (Herodotus) plus unknown Plataeans (Plataean figure not stated; sim should use 10-20 as a placeholder with low confidence) [M].
- Other claims (1,000-2,000 killed, Krentz 2010 per Wikipedia) are of unclear side [L].
- Ratio sanity check: a 20:1 or greater Persian-to-Greek casualty ratio is what the sources imply [M].

### 1.7 Validation checkpoints (Marathon)
- V-M1: Advance distance 1,480 m +/- 100 m [M].
- V-M2: Run phase begins after 1,000 m or less of advance, total run 150-300 m under missile fire [L].
- V-M3: Greek centre contact in the first 10 min after running starts; Persian centre pushes at least 200 m inland before wing turn [L].
- V-M4: Persian flank routs complete within 60-120 min of contact [L].
- V-M5: Persian dead on field 5,000-6,500 at battle end; Athenian dead 150-250 [M].
- V-M6: Persian cavalry engagement fraction below 5% of unit casualties [M].
- V-M7: Fleet departure begins after the infantry rout, and the Athenians return to the city within about 4-6 hours of the battle's end [M].

---

## 2. Hydaspes (326 BC, Porus vs Alexander)

Dating: usually given as late May to early July 326 BC. Exact date disputed [L].

### 2.1 Sources and reliability
- **Arrian, Anabasis 5.8-19** (second century AD, uses Ptolemy and Aristobulus) is the most detailed. Arrian's Porus figures are reported in secondary summaries as 30,000 infantry, 4,000 cavalry, 300 chariots and 200 elephants [L, must verify in text].
- **Curtius Rufus, 8.13** (first century AD, rhetorical) gives a different set of numbers and a more dramatic elephant narrative. Curtius's elephant count is reported as about 85 [L].
- **Diodorus 17.87-88** (first century BC, from Ephorus and others) gives Porus 20,000 infantry, 2,000 cavalry, and about 200 elephants and 300 chariots. Diodorus' casualty figures are 12,000 Indian dead and about 9,000 captured [M, via secondary summaries].
- **Plutarch, Alexander 60** gives an elephant count and general narrative [L].
- **Modern scholarship**: the argument over Coenus' role (Tarn vs later reinterpretation) and over the elephant engagement is ongoing. See [Cambridge, Journal of Hellenic Studies, "Cavalry Battle at the Hydaspes"](https://resolve.cambridge.org/core/journals/journal-of-hellenic-studies/article/abs/cavalry-battle-at-the-hydaspes1/7E0B183B62B93B7F010F2B712B543FE6) [M].

Reliability summary: the sources conflict on numbers (Diodorus is closest to a plausible mid-range). The narrative sequence is consistent across Arrian and Curtius. Elephant behaviour is the most embellished element [M].

### 2.2 Order of battle
| Side | Claimed | Modern estimate | Notes |
|---|---|---|---|
| Porus | 30,000 inf / 4,000 cav / 300 chariots / 200 elephants (Arrian, reported) | 20,000-30,000 inf, ~2,000-4,000 cav, 85-200 elephants [M] | Elephants in front of infantry; chariots on wings [M]. Diodorus 20,000 inf / 2,000 cav [M] |
| Alexander (main battle line) | Arrian: crossing force reported as 6,000 foot and 5,000 horse (upstream detachment) [L] | ~ 11,000-15,000 total on field [L] | Companions and Dahae archers on the right; Coenus' force on the left [M] |
| Craterus | Remained on the far bank, joined the fight later [M] | Infantry and cavalry in the second wave [L] | |

Equipment and formation:
- Macedonian phalanx, sarissa, Companion cavalry with heavy lance, Dahae and Agrianian light troops [M].
- Porus: elephants in front of infantry at intervals (Arrian reportedly describes roughly 100 ft spacing, which is about 30 m [L, check text]). Chariots on wings. Infantry behind elephants. Porus' son led a cavalry and chariot contingent that was lost early [M].

Commander personalities:
- **Alexander**: took the initiative of the upstream crossing and led the cavalry decisively [H].
- **Porus**: stood his ground and used elephants aggressively. Sent his son to meet the crossing, which was an error [M].
- **Coenus**: moved the Macedonian ships to the Jhelum and was key to the flank attack on the Indian right [M].
- **Craterus**: crossed the river and joined the final engagement [M].

### 2.3 Terrain
- River: Hydaspes (Jhelum), in flood during the monsoon onset. The river was reported as very wide, with a long crossing and a hidden valley/wooded area upstream [M].
- Ground: flooded, muddy, soft after heavy rain. Chariots were reported to bog down [M].
- Upstream crossing point: roughly 25-30 km above the main camp (a commonly stated figure, not confirmed in primary text) [L].
- Battle front: along the eastern bank, flat ground, with the Indian line anchored on the river [M].

Sim parameters (estimates):
- Crossing width: 500-800 m [L].
- Mud speed penalty for chariots: 40-60% reduction [L, design estimate].
- Elephant spacing: 25-35 m between adjacent elephants in the line [L].

### 2.4 Timeline (estimates; sources give sequence, not clock times)
1. **Pre-crossing (days, est.)**: Alexander feints at the main camp while preparing the river crossing. Ships brought from the Indus by Coenus [M].
2. **Night crossing (T-6 h to T-0)**: In heavy rain and storm, Alexander moves a detachment (about 6,000 foot and 5,000 horse per Arrian [L]) upstream through a hidden valley, out of Porus' view. Craterus' force remains on the far bank of the main camp [M].
3. **Crossing and landing (T-0 to T+2 h)**: Detachment crosses at dawn, lands on the east bank. Porus does not initially believe the Macedonians have crossed in force [M].
4. **Porus' son's sortie (T+2 h to T+3 h)**: Porus sends his son with cavalry and chariots. The chariots are hampered by mud and rain; the son is killed. This is the first contact [M].
5. **Cavalry battle (T+3 h to T+5 h)**: Alexander's Companions and Dahae archers defeat the Indian left (chariot-supported cavalry). Porus shifts chariots from his right to his left, leaving the right undefended [M].
6. **Coenus' flank move (T+5 h to T+6 h)**: Coenus enters the undefended Indian right, encircles, and attacks from the rear. Craterus crosses and joins [M].
7. **Elephant engagement (concurrent with step 5-6)**: Elephants advance against the phalanx. Arrian and Curtius describe the phalanx opening ranks, and elephants being driven back by missiles and by the phalanx's spears. Elephants reportedly turn and trample Indian units in the panic [M for sequence, L for details].
8. **Encirclement and rout (T+6 h to T+8 h)**: Indian forces are surrounded; nearly all cavalry killed; infantry flees; elephants are captured or killed [M].
9. **Porus' surrender (end of day)**: Porus, wounded, surrenders after his army is destroyed [M].

Duration: entire engagement reportedly one day (dawn-to-dusk), estimate 8-10 hours [L].

### 2.5 Key mechanics the sim must reproduce
- Night river crossing under storm: detection delay, upstream drift, partial landing [M].
- Mud reduces chariot speed and manoeuvre, making chariots near-immobile [M].
- Elephants as a frontal shock unit: effective against cavalry and loose infantry; when frightened they reverse onto their own troops (friendly-fire panic) [M].
- Phalanx spacing defeats elephants if the line can open lanes and deploy spears [M].
- Flank encirclement by a second column (Coenus) that arrives after the enemy has committed its wing [M].
- Coordination failure: Porus' reaction to the crossing (sending the son into a trap) is a decision point that can be modelled as commander quality [M].

### 2.6 Casualties
- Arrian (reported): about 20,000 infantry and 3,000 cavalry killed [L]. Plus 9,000 captured [L].
- Diodorus (reported): 12,000 killed, over 9,000 captured [M].
- Macedonian losses: about 80 dead plus about 200 wounded (Arrian reported figure, low confidence) [L].
- Plausible band for Indian dead: 12,000-23,000 [M].
- Elephants: a large share killed or captured; exact count uncertain [L].

### 2.7 Validation checkpoints (Hydaspes)
- V-H1: Indian dead 12,000-23,000 combined with 9,000 captured [M].
- V-H2: Macedonian dead below 1,000 [M].
- V-H3: Porus' son's contingent destroyed within the first 1-2 hours after crossing [M].
- V-H4: Chariot speed reduced by at least 40% in mud, with chariots unable to close on the Macedonian line [M].
- V-H5: At least one elephant panic event causing friendly casualties inside the Indian line [M].
- V-H6: Macedonian cavalry defeats the Indian cavalry before Coenus' flank attack, which should occur 2-3 hours after first contact [L].

---

## 3. Zama (202 BC, Scipio vs Hannibal)

Dating: October 202 BC is the standard date [M]. Battle lasted a morning to midday [L].

### 3.1 Sources and reliability
- **Polybius Book 15** (about 150 BC; eyewitness-adjacent via Scipio's circle, reliable on tactics) is the primary narrative and the basis of most modern accounts [H for reliability, M for specific figures].
- **Livy Book 30** (c. 20 BC; relies heavily on Polybius but with rhetorical embellishment and some errors) [M]. Hoyos calls Livy's account "bizarrely at odds with Polybius" [M, secondary].
- **Appian, Libyca** (second century AD) gives Hannibal's army as 50,000 and Scipio's as 34,500 [M, secondary]. Modern historians discount this [M].
- **Modern scholarship**: Lazenby (1998), Goldsworthy (2006), Carey (2007), Bagnall (1999), Taylor (2019), Bahmanyar (2016), Hoyos (2015), Miles (2011).
- Source: [Wikipedia, Battle of Zama](https://en.wikipedia.org/wiki/Battle_of_Zama) (collects the infobox figures and the modern debate; use as a pointer).

### 3.2 Order of battle
| Side | Claimed | Modern estimate | Notes |
|---|---|---|---|
| Carthage (Hannibal) | Polybius: 36,000 inf, 4,000 cav, 80 elephants (total ~40,000) [M] | 36,000-40,000 total inf/cav, 80 elephants [M]; Appian 50,000 [M, discounted] | Light infantry first line ~12,000 (Ligurians, Gauls, Balearics, Moors) [M] |
| Rome (Scipio) | Polybius: ~29,000 inf, 6,100 cav (incl. Masinissa's ~4,000 Numidians and Laelius's ~1,500 Roman/allied cav) [M] | 29,000-31,000 total; Bagnall gives 40,000 [L, minority] | Appian's 34,500 rejected by most [M] |
| Carthage (second line) | Citizens and Libyans, ~12,000 (estimate) [M] | | |
| Carthage (third line) | Veterans (mostly Bruttians plus Africans, Iberians, Gauls) 12,000-20,000 (estimates vary) [M] | | Stood ~200 m behind the second line [M] |

Equipment and formation:
- Romans: velites in front; manipular legion in three lines (hastati, principes, triarii) with gaps (lanes) between maniples; allied legions [H].
- Carthaginians: elephant line in front, mercenary light infantry, then Libyan and Carthaginian infantry, then veteran reserve [M].
- Numidian cavalry: Masinissa's cavalry (Numidian) on the Roman left, Laelius' Roman/allied cavalry on the right [M].

Commander personalities:
- **Hannibal**: deployed elephants in front and used veterans as a reserve; he took the field with a sophisticated multi-line plan. He also had poor cavalry (his Numidian horse had been lost to Masinissa's earlier moves) [M].
- **Scipio**: prepared the lanes and the velites response to elephants, deployed open lines to absorb the charge [M]. Recalled his legions when he saw Hannibal's envelopment threat [M].
- **Masinissa**: Numidian cavalry commander who had been Rome's ally after switching sides in 206 BC. Decisive for both the early rout and the late rear attack [M].
- **Laelius**: Roman cavalry commander who swept the Carthaginian right [M].

### 3.3 Terrain
- Open, flat plain. Limited obstacles; the battlefield was chosen for cavalry manoeuvre [M].
- Scipio's line is reported as wider than Hannibal's; both armies deployed roughly in line [L].
- Distance between the first Carthaginian line and the Roman line: roughly 300-500 m at deployment [L, design estimate].
- Third line of Carthaginian veterans: about 200 m behind the second line [M, Wikipedia citing Lazenby/Carey].

### 3.4 Timeline (estimates)
1. **Deployment (T-0 to T+30 min, est.)**: both armies in position. Hannibal's elephants 80 in front of light infantry [M].
2. **Elephant charge (T+0 to T+10 min)**: Hannibal releases elephants. Velites harass them and fall back into lanes. Roman heavy infantry bang shields and blow horns; several elephants on the Carthaginian left turn on their own Numidian cavalry, which Masinissa exploits [M].
3. **Elephants through lanes (T+10 to T+20 min)**: Most elephants charge into the lanes between the Roman maniples. Velites are killed retreating through the lanes. Elephants that emerge behind the Roman army are cut down. Some hit the hastati [M].
4. **Cavalry phase (T+15 to T+40 min)**: Laelius' cavalry sweeps the Carthaginian cavalry on the right. Masinissa routs the Carthaginian Numidians on the left and pursues them off the field [M].
5. **First infantry contact (T+20 to T+60 min)**: Carthaginian light infantry and mercenaries (first line) engage the Roman hastati; the first line is driven back or broken [M].
6. **Second line engagement (T+60 to T+120 min)**: Carthaginian second line (Libyans and Carthaginians) holds and engages the principes; the infantry fight stalls [M].
7. **Cavalry return (T+120 to T+150 min)**: Masinissa's and Laelius' cavalry return from the pursuit and strike the Carthaginian infantry from the rear at about the same time. Hannibal's line fixed to the front cannot respond [M].
8. **Third-line decision (T+130 to T+160 min)**: The Carthaginian third line (veterans, about 200 m behind) is still intact. Goldsworthy and Bahmanyar argue that Hannibal did not commit them against the disorganised hastati because of blocked ground and corpses; Taylor argues Hannibal had prepared an envelopment that Scipio cut short [M, disputed].
9. **Collapse and rout (T+150 to T+180 min)**: Carthaginian front dissolves; survivors flee. Roman pursuit [M].

Duration: 3 hours is a reasonable design estimate, range 2-4 hours [L].

### 3.5 Key mechanics the sim must reproduce
- Elephant behaviour: frightened elephants reverse onto their own cavalry (Numidian left), and elephants that pass through open lanes are then engaged by the rear [M].
- Lane geometry: gaps in the Roman line let elephants through without killing much of the line, but velites and manipular rear units are at risk [M].
- Cavalry dominance: the Roman/Numidian cavalry beat the Carthaginian cavalry early and return to the rear at the decisive moment [M].
- Reserve management: Hannibal's third line exists but is not committed; the sim should allow the reserve to be committed or not, and the outcome is sensitive to the timing [M].
- Infantry lines: three-line Roman legion vs Carthaginian first line (mercenaries) then second line (citizens and Libyans) then veteran reserve [M].
- Rear attack with cavalry as the decisive event: a cavalry unit returning to the field behind an engaged infantry line should be able to collapse morale [M].

### 3.6 Casualties
- **Polybius**: 20,000 Carthaginian dead and about 20,000 captured. Roman losses 1,500 dead [M, as reported by Wikipedia and Goldsworthy].
- **Livy**: reported Carthaginian dead 20,000 and captured about 15,000 (exact figure to verify) [L].
- **Appian**: questionable [L].
- **Elephants**: at least 11 survived and were captured [M, Carey].
- Plausible band: Carthaginian dead 15,000-20,000; captured 10,000-20,000; Roman dead 1,000-2,000 [M].

### 3.7 Validation checkpoints (Zama)
- V-Z1: Carthaginian dead 15,000-20,000 and captured 10,000-20,000 at battle end [M].
- V-Z2: Roman dead 1,000-2,000 [M].
- V-Z3: Elephant charge begins at T+0 to T+10 min and lasts 10-20 min; at least 50% of elephants are killed or leave the field within 30 min [M].
- V-Z4: Carthaginian cavalry (both wings) is removed from the field within 40 min [M].
- V-Z5: Cavalry rear attack occurs 120-150 min after the first contact, and the Carthaginian front collapses within 30 min after the rear attack [L].
- V-Z6: Third line committed or held per the sim option, with outcome flipping at the margin only [M].

---

## 4. Cross-battle calibration notes
- Ancient numbers are systematically inflated for the enemy (Persian at Marathon, Indian at Hydaspes via Arrian/Curtius, Carthaginian at Zama via Appian). Use mid-range modern estimates, not the highest ancient figures, as the sim's ground truth.
- No clock times survive. All timeline values are design-derived. Use ordering constraints and ratios as the primary checkpoints.
- Casualty figures are reported by ancient authors and should be treated as bands, not exact targets.
- Verify the primary-text items marked [L] before any hard assertion in the sim (especially Arrian's and Curtius' Porus numbers and the Zama Livy casualty figure).

## 5. Sources (URLs consulted)
- Marathon: [Wikipedia, Battle of Marathon](https://en.wikipedia.org/wiki/Battle_of_Marathon); [historyofwar.org, Battle of Marathon](https://www.historyofwar.org/articles/battles_marathon.html); [worldhistory.org, Battle of Marathon](https://www.worldhistory.org/marathon/)
- Hydaspes: [Livius.org, Hydaspes (326 BCE)](https://www.livius.org/articles/battle/hydaspes/); [Wikipedia, Battle of the Hydaspes](https://en.wikipedia.org/wiki/Battle_of_the_Hydaspes); [worldhistory.org, Battle of Hydaspes](https://www.worldhistory.org/article/660/battle-of-hydaspes/); [JHS, Cavalry Battle at the Hydaspes](https://resolve.cambridge.org/core/journals/journal-of-hellenic-studies/article/abs/cavalry-battle-at-the-hydaspes1/7E0B183B62B93B7F010F2B712B543FE6)
- Zama: [Wikipedia, Battle of Zama](https://en.wikipedia.org/wiki/Battle_of_Zama); [Britannica, Battle of Zama](https://www.britannica.com/print/article/655514); [johndclare.net, Livy on Zama](https://johndclare.net/AncientHistory/Hannibal_Sources8.html)
- Primary texts to check (not fetched this session): Perseus Digital Library (perseus.tufts.edu), Herodotus 6.102-117; Arrian Anabasis 5.8-19; Curtius 8.13; Polybius 15.9-15; Livy 30.29-35.

Unverified items to resolve before validation: Hydaspes numeric figures (Arrian, Curtius, Diodorus), elephant spacing (30 m), crossing distance (25-30 km), Hydaspes date; Zama Livy casualties; Marathon Plataean casualties; Marathon marsh geometry.
