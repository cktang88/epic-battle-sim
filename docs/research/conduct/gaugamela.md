# Conduct Research: Gaugamela (1 October 331 BC)

Purpose: per-command conduct, timing, casualty and checkpoint data for the battle simulator's Gaugamela scenario. Companion to `docs/research/battles/thermopylae_gaugamela.md` (Part B), which covers the order of battle at a higher level. This file goes down to contingent, leader and phase.

**Source tags used below**

- **[A3.n]** Arrian, *Anabasis* III, chapter n, E. J. Chinnock translation (1893) as transcribed on Wikisource. Fetched in this session. Wikisource gives chapter numbers, not section numbers, for Book III, so cite by chapter. Footnote numbers are cited where the page provides them.
- **[A-sec]** Arrian figure reported by a secondary summary (not in the fetched text).
- **[D]** Diodorus 17.53–61. Not retrieved. Figures taken from footnotes on the Wikisource Arrian pages, or from secondary summaries.
- **[C]** Curtius 4.9–16. Not retrieved. Figures taken from Wikisource footnotes or secondary summaries.
- **[P]** Plutarch, *Alexander* 31–33. Not retrieved.
- **[L]** Livius.org article on Gaugamela. Fetched in part, not at all in the current session (URL returned 404; secondary only).
- **[W]** Secondary overview (Wikipedia, worldhistory.org, Britannica, Iranica bibliography). Use for orientation only.
- **[E]** Estimate or simulation assumption. Not in any ancient source.

Confidence: primary ordering of phases from Arrian is **[A3]** and is the spine of this document. Numbers are bands. Durations are all **[E]** because no ancient source gives clock times.

---

## 1. Sources and reliability

| Source | Status | Notes |
|---|---|---|
| Arrian *Anabasis* 3.7–15 | Read, chapters IX, X, XI, XII, XIII, XIV, XV (Wikisource) | Based on Ptolemy and Aristobulus. Most reliable. Chapter III.8 (Darius's preparations and the levelled ground, with Arrian's own stadia figures) was not read directly. |
| Curtius 4.9–16 | Not read | Figures from footnotes only: 40,000 Persians slain, under 300 Macedonians [A3.15 fn 6]. |
| Diodorus 17.53–61 | Not read | Figures from footnotes only: over 90,000 Persians and 500 Macedonians [A3.15 fn 6]. |
| Plutarch *Alexander* 31–33 | Not read | Persian total 1,000,000 in the secondary summaries. |
| Bosworth, *Historical Commentary on Arrian's History of Alexander* I (1980), pp. 285–313 (on Arrian 3.7–15) | Cited by Iranica bibliography; not read | Standard commentary. Topography of the battlefield and the flank episodes. |
| Bosworth, *Conquest and Empire* (1988), pp. 76–85 | Cited by Iranica bibliography; not read | Iranica calls it "so far the best" account of the battle. |
| E. W. Marsden, *The Campaign of Gaugamela* (Liverpool, 1964) | Cited by Iranica; not read | Iranica's verdict: "ingenious but arbitrary and unaware of source problems." That is one reviewer's view. |
| Engels, logistics (1978/1980) | Cited in the battles brief; not read | Argues for Persian army of no more than about 100,000. Attribution of the gap view to Engels is **unconfirmed** in this session. |
| Hammond (1980); Green (2013) | Cited in the battles brief; not read | Hammond's and Green's specific claims on the gap are not verified. |

**Scholarly disagreements to carry into the sim**

1. **Was the gap intentional?** Overview literature (secondary, unverified attribution) frames it as either a deliberate Macedonian exploitation of a Persian overextension, or an accident of Persian incompetence that Alexander then exploited. Arrian's text does not decide this. It shows Simmias halting, and the gap opening, without Alexander planning it. Model the gap as an emergent result of orders and friction, not a scripted event.
2. **Order of Alexander's turn-back versus Darius's flight.** The Chinnock text [A3.15] has Alexander turn back to Parmenion's request after the Persian right has started to flee, then resume pursuit of Darius. The brief's sequence (turn to Parmenion first, then charge Darius) is not how Arrian reads. Arrian's text implies the Companion charge and Darius's flight come first. Treat the order as disputed in the checkpoints.
3. **Persian losses: slain or captured.** The Chinnock text reads, in its own words, "Persian losses ... about 300,000 slain," with more taken prisoner. My fetched summary is not reliable on the exact phrase. Other secondary sources give Arrian "over 300,000 captured" [A-sec]. **Check the Greek** (Anabasis 3.15.6) before using any Arrian captured or slain figure as a checkpoint.
4. **Macedonian losses: men or horses.** Chinnock [A3.15] gives "about 100 men and more than 1,000 horses," nearly half of the horses from the Companions. The brief's "about 1,000 cavalry" likely reads horses as cavalry. Do not use 1,000 as a Macedonian cavalry casualty figure without checking the Greek.
5. **Army size.** Arrian (Persian 1,000,000 infantry and 40,000 cavalry [A-sec]; Macedonian 7,000 cavalry and about 40,000 infantry [A3.12]). Diodorus 800,000 infantry and 200,000 cavalry. Curtius 200,000 infantry and 45,000 cavalry. Modern ranges as in the existing battles brief. The sim should use modern figures.

---

## 2. Strength and order of battle

### 2.1 Macedonian army

Arrian [A3.12]: "The whole of Alexander's army numbered 7,000 cavalry and about 40,000 infantry." The figure is for the whole army, not one wing.

| Command (leader) | Strength [A3.12 / E] | Equipment | Deployment [A3.12] |
|---|---|---|---|
| **Right wing: Alexander** (Companion cavalry and royal squadron) | Companions about 2,000 [A-sec]; plus hypaspists/shield-bearing guard [A3.14] | Heavy cavalry with thrusting spear; hypaspists heavy infantry | Companions at the front of the right, with Balacrus' javelin-men and half the Agrianians and archers ranged "opposite the scythe-bearing chariots" |
| **Light infantry on the right** (Attalus, half the Agrianians; Balacrus' javelin-men; Briso's Macedonian archers) | Agrianian half-battalion, javelin-men, archers [E: 1,000–2,000] | Light javelins, bows | Half Agrianians under Attalus "angular-wise" with archers under Briso [A3.12] |
| **Veteran mercenaries** (Cleander) | [E: 1,000–2,000] | Greek heavy infantry | Posted beside the light troops [A3.12] |
| **Phalanx (centre)** (Coenus, Simmias, Craterus battalions) | Pezhetairoi about 16,000–20,000 [E]; double line [A3.12] | Sarissa, shield, light body armour | "Phalanx ... a double one": a second array behind, which could wheel if the first was surrounded [A3.12] |
| **Cavalry screen (front of right)** (Aretes and Aristo's Paeonians; Menidas's Greek mercenary cavalry) | [E: 1,000–1,500] | Light cavalry | Paeonians and light cavalry in front of the Agrianians; Menidas's mercenaries in front of all, to meet any enemy riding round the wing [A3.12] |
| **Left wing: Parmenion** (Thessalian cavalry; Coeranus's Greek allied cavalry; Agatho's Odrysian cavalry; Sitalces' Thracians) | Thessalians [E: 2,000–2,500]; other allied horse [E: 1,000–2,000]; Thracians [E: 1,000] | Thessalian heavy cavalry; Odrysians and Thracians light | Thracians under Sitalces "angular-wise," then Coeranus's allied cavalry and Agatho's Odrysians [A3.12]. Parmenion commands the left [A3.14–15] |
| **Reserves** | Rear battalions [E] | Phalanx | Rear reserve battalion commanders later dispersed the Persian raid on the camp [A3.14] |

Note: the brief gives Macedonian totals of about 47,000 (about 31,000 heavy infantry, 9,000 light, 7,000 cavalry). Arrian's 40,000 infantry is the figure to check the sim against.

### 2.2 Persian army

Arrian [A3.11, fetched]:

| Command (leader) | Strength | Equipment | Deployment |
|---|---|---|---|
| **Left wing: Bessus** (Bactrian cavalry, with Dahae and Arachotians; Scythian cavalry) | Bactrians about 1,000 horse [A3.11 text; "about 1,000 Bactrians"]; Scythians and others [E] | Light cavalry, bows, javelins | Opposite Alexander's right. The Scythian cavalry and "100 scythe-bearing chariots" on the left [A3.11] |
| **Right wing: Mazaeus** (Syrian, Mesopotamian, Median, Parthian and Sacian horse; Armenian and Cappadocian horse) | [E: 10,000–20,000 cavalry, mixed] | Medes and Parthians: horse archers; Armenians and Cappadocians: heavier | Armenian and Cappadocian cavalry with "50 scythe-bearing chariots" in front [A3.11] |
| **Centre: Darius** (Persian kinsmen, royal guard with spears of golden apples; royal squadron; Greek mercenaries; Indian and Persian horse; 15 elephants) | Greek mercenaries [A-sec: about 2,000 hoplites; modern 8,000–10,000 total mercenaries, see battles brief]; royal cavalry [E] | Greek hoplites; Persian guard spear and armour; Indian cavalry | "In front of Darius's royal squadron stood the elephants and 50 chariots" [A3.11]. Greek mercenaries "right opposite their phalanx" [A3.11] |

**Scythed chariots: 200 total** (100 left, 50 right, 50 in front of the royal squadron) [A3.11]. Curtius gives about 100 [C, secondary]. Britannica gives 50 centre and right, 100 left.

**Elephants: 15, placed in front of Darius's royal squadron.** [A-sec, not in the fetched chapter XI; check Arrian 3.8.] The brief's note that they were not used is consistent with the text.

### 2.3 Formation depths and frontage (estimates)

| Element | Depth (ranks) | Frontage per man (m) | Basis |
|---|---|---|---|
| Macedonian phalanx battalion | 16 (**[E]**; Arrian Tactics 29 gives standard depths, not verified here) | 1.0 (**[E]**, close order) | Double phalanx [A3.12] |
| Macedonian second phalanx array | 16 (**[E]**) | 1.0 (**[E]**) | Behind the first line, ready to wheel [A3.12] |
| Companion cavalry | 4 (**[E]**) | 1.5–2.0 (**[E]**) | Standard heavy cavalry |
| Agrianians and archers | 4–8 (**[E]**) | 1.5 (**[E]**) | Light |
| Persian centre infantry and Greek mercenaries | 8–12 (**[E]**) | 1.2–1.5 (**[E]**) | Greek mercenaries drawn up in opposition to the phalanx [A3.11] |
| Persian cavalry masses (Bessus and Mazaeus) | 4–6 (**[E]**) | 2.0 (**[E]**) | Mixed horse and foot on the left [A3.11] |
| Scythed chariots | 1 (**[E]**) | 6–8 per chariot (**[E]**) | Ranks in front of the line |

---

## 3. Deployment geometry (metres)

Conversions: 1 Attic stadion = 185 m (**[E]**; Arrian uses the stadion, and Olympic stadion of 192 m would change lengths by about 4 per cent).

### 3.1 Approach

- **30 September (evening):** the armies are "only sixty stades from each other, yet they were not in sight of each other" [A3.9]. That is about 11,100 m. Arrian's note says about seven miles [A3.9 n.1].
- Alexander "went all round, reconnoitring the whole country" [A3.9]. He fortified his camp "with a ditch and stockade" [A3.9]. Sighting distance: at "thirty stades" Alexander sees the Persian line [A3.9]. That is about 5,550 m.
- **Night of 30 September to 1 October:** Alexander's troops were ordered "to take dinner and to rest" [A3.10]. Parmenion advised a night attack, which Alexander refused [A3.10]. Darius's army "remained drawn up during the night in the same order" [A3.11] and had been "long standing on watch with their arms" [A3.11]. Alexander marched "about the second watch" [A3.9], which is roughly midnight to 02:00.
- Distance from Macedonian camp to the Persian line at the start of the march: about 5,550 m (**[E]**, from the 30-stadium sighting in A3.9).

### 3.2 Battlefield

- Ground: "levelled" by Darius to suit chariots and horse [A3.11; A-sec, JHS citing Arrian 3.8.7]. Width not stated in the fetched text. Estimate 2,000–3,000 m (**[E]**).
- Persian front: the Persian line "far outflanking him upon their left" [A3.13, footnote 1]. Persian front estimated at about 2,000 m against a Macedonian line of about 1,500–1,600 m (**[E]**, consistent with the battles brief).
- Persian front-line spacing: scythed chariots sit forward of the line, with the elephants and royal squadron in front of the centre [A3.11].
- Macedonian line in the oblique advance: Alexander advanced "to the right," past the ground the Persians had cleared [A3.13]. Darius ordered his left-wing front ranks to "ride round the Macedonian right" because "his chariots would become useless if the Macedonians advanced upon the uneven ground" [A3.13].
- Chariot lanes: no lane width is given. Operational estimate: a lane one file wide (1.0 m) per chariot-stopping battalion gap, with the lanes forming at the point of attack (**[E]**).

### 3.3 Geometry the sim needs

1. A front of about 2,000 m for the Persians and about 1,600 m for the Macedonians.
2. Persian overlap of about 400 m on the Macedonian left, rising to about 600 m at the moment of Mazaeus's attack (**[E]**).
3. Alexander's right advanced obliquely to the right (his own right), so the Companions and light troops are the leading edge on the right.
4. A chariot screen 200–300 m in front of the Macedonian front on the right (**[E]**, drawn from the position of Balacrus's javelin-men "ranged opposite the scythe-bearing chariots" [A3.12]).

---

## 4. Conduct and phases

Phase durations are **[E]** unless a source gives them. Ordering is from Arrian Book III.

### Phase 0: Night preparation (30 Sep to 1 Oct)

- **Who:** all. **Conduct:** Macedonians rested and dined [A3.10]. Persians stood under arms all night in order of battle [A3.11].
- **Troop condition:** Macedonians **rested**, with dinner. Persians **stood under arms all night** (their fatigue is a Macedonian advantage in the sim). Set Persian `rest` low and `fatigue` high on every Persian command, and Macedonian `rest` high.
- **Duration:** all night, about 8–10 hours (**[E]**).

### Phase 1: The oblique approach and the cavalry clash on the right (about 06:00–07:00, [E])

- Alexander advances obliquely to the right. The Persians ride parallel [A3.13].
- The Scythian cavalry rides along the line and clashes with the leading Macedonian front men. Alexander "kept advancing to the right, largely past ground the Persians had cleared" [A3.13].
- Darius orders the left-wing front ranks to ride round the Macedonian right [A3.13].
- Alexander sends Menidas's Greek mercenary cavalry against them. The Scythians and Bactrians rout this smaller force. Aretes's and Aristo's Paeonians and Greek auxiliaries push back the Scythians. The Bactrians rally, and a general cavalry battle follows, in which "many Macedonians fell" [A3.13].
- The Macedonians "held their ground, attacked squadron by squadron, and forced the enemy out of formation" [A3.13].
- **Duration:** about 30–60 min (**[E]**).

### Phase 2: The scythed-chariot attack (about 07:00–07:15, [E])

- The Persians send the scythe-bearing chariots "against Alexander's phalanx to break it" [A3.13]. Chinnock's text: "the Barbarians launched the scythed-chariots against Alexander himself ... but in this they were grievously deceived."
- **Light infantry:** Balacrus's javelin-men and the Agrianians, in front of the Companions, "hurled javelins" at the chariots [A3.13].
- **Drivers:** "Others seized the horses' reins, pulled the drivers off, and killed them" [A3.13]. This is the "javelinmen killing drivers" mechanism.
- **Lanes:** the men "stood apart and opened their ranks, as they had been instructed," so chariots passed through without harming the men [A3.13, n.4]. Footnote 4 compares the same tactic at Cunaxa.
- **Mop-up:** "the surviving drivers were later overpowered by Alexander's grooms and the royal shield-bearing guards" [A3.13].
- **Casualties:** not given in the fetched text. Sim target (**[E]**): under 5 per cent of the right wing from chariots.
- **Duration:** about 10–15 min (**[E]**).

### Phase 3: Mazaeus rides round and attacks Parmenion (about 07:15–08:15, [E])

- Mazaeus's Persian right "rode round Alexander's left wing and attacked Parmenio in flank" [A3.14].
- Footnote 5: Arrian "does not say much about this vigorous charge of Mazaeus."
- Parmenion's wing is "hard pressed," and he sends word to Alexander [A3.14, A3.15].
- **Sim conduct:** Parmenion holds his position under the flank attack, does not break, and requests aid. He is the discretionary-judgement leader for this phase: obedience high, initiative low, caution high. He does not counter-attack; the Thessalians hold.
- **Duration:** about 45–60 min (**[E]**).

### Phase 4: Alexander's wheel toward the gap and the Simmias gap (about 08:00–08:30, [E])

- Alexander "wheeled round towards the gap" [A3.14], in the centre, and drives at Darius.
- **Simmias's brigade:** "were not yet able to start with Alexander in pursuit," so Simmias "halted the phalanx and joined the fight because the Macedonian left was reported to be hard pressed" [A3.14].
- The gap opens between Simmias's battalions and Alexander's Companions.
- "Some Indians and Persian cavalry then burst through the gap towards the baggage of the Macedonians" [A3.14].
- **Sim conduct:** the gap must come from a command decision (Simmias halts to help Parmenion) and friction (the Persian cavalry exploit it). It must not be scripted.

### Phase 5: The Companion charge on Darius, and Darius's flight (about 08:30–08:45, [E])

- Alexander "led them with a quick charge and loud battle-cry straight towards Darius himself" [A3.14].
- "Darius ... was the first to turn and flee" [A3.14].
- **Sim conduct:** the centre breaks when the king's squadron is attacked. Model as a commander-loss or courage-triggered flight: Darius courage 0.2, and his command's morale collapses when his guard breaks. The Persian left and right do not yet collapse at this point in Arrian's narrative.

### Phase 6: The camp raid and the rear reserve (about 08:45–09:15, [E])

- The Persian and Indian cavalry who had burst through the gap "fell boldly on the men, who were most of them unarmed" [A3.14], meaning the baggage-train guard and servants.
- **Rear reserve:** "the commanders of the reserve came upon the Persians in the rear and killed many of them there, collected round the baggage" [A3.14].
- **Sisygambis:** Darius's mother "refused to leave with these Persians" [A3.14, n.4].
- **Sim conduct:** the raid is a diversion. Raiders with baggage-plunder doctrine should break off toward loot, not press the phalanx. The rear battalion is the counter-raid.
- **Duration:** about 20–40 min (**[E]**).

### Phase 7: Pursuit, Parmenion's call, the turn-back, and the night march (about 09:15 to midnight, [E])

- Arrian's text: after the Persian right began to flee, Alexander was called back by Parmenion's message that the Macedonian side was "in trouble." He "wheeled round again and started off in pursuit of Darius once more" [A3.15]. This is the disputed sequence in §1.
- Alexander "kept up the chase until dark" and rested at the river Lycus (footnote 2). He resumed at midnight toward Arbela, pursuing "about 600 stades" (about 111,000 m), and reached Arbela the next day [A3.15, n.3]. Darius "went on fleeing without taking any rest" [A3.15, n.4].
- **Parmenion's share:** he seized the Persian camp with its baggage, "elephants, and camels." At Arbela, Alexander took royal property, Darius's chariot, spear and bow. "The elephants and all chariots not destroyed in the battle were also captured" [A3.15].
- **Duration:** pursuit until dark is about 3–4 hours (**[E]**). Arbela march is about 14 hours including the midnight start (**[E]**).

---

## 5. Leaders: personality and behaviour

| Leader | Role | Behaviour in the sources | Sim personality (estimates) |
|---|---|---|---|
| **Alexander** | Right wing, Companion cavalry, overall command | Refused a night attack [A3.10], rested the army before the battle, scouted the ground [A3.9]. Charged in person [A3.14]. Pursued Darius to the Lycus and to Arbela [A3.15]. | skill 0.9, aggression 0.9, initiative 0.9, caution 0.2, charisma 0.95, obedience 0.5, courage 1.0, leads_from_front true |
| **Parmenion** | Left wing, Thessalian and allied cavalry | Advised a night attack [A3.10]. Flanked by Mazaeus [A3.14]. Sends for help [A3.15]. Seizes the camp [A3.15]. | skill 0.7, aggression 0.3, initiative 0.4, caution 0.8, charisma 0.6, obedience 0.9, courage 0.7, leads_from_front false |
| **Simmias** | Phalanx battalion, centre left | Halts the phalanx to help the left, opening the gap [A3.14]. | skill 0.5, aggression 0.4, initiative 0.2, caution 0.7, charisma 0.5, obedience 0.95, courage 0.6 |
| **Coenus, Craterus** | Phalanx battalions (centre) | Not named in the fetched Gaugamela chapters. Assumed to command battalions [E]. | skill 0.7, aggression 0.6, initiative 0.5, caution 0.5, charisma 0.6, obedience 0.9 |
| **Darius III** | Centre, overall Persian command | "The first to turn and flee" [A3.14]. Remained in position overnight [A3.11]. | skill 0.4, aggression 0.3, initiative 0.2, caution 0.6, charisma 0.5, obedience 0.8, courage 0.2, leads_from_front false |
| **Bessus** | Persian left wing (Bactrian and Scythian horse) | Named in secondary sources only (not in fetched Arrian III.11) [A-sec]. Rode round the Macedonian right [A3.13]. | skill 0.5, aggression 0.8, initiative 0.6, caution 0.2, charisma 0.5, obedience 0.5, courage 0.7 |
| **Mazaeus** | Persian right wing (Syrian, Median, Parthian, Sacian horse) | Vigorous flank attack on Parmenion [A3.14]. | skill 0.7, aggression 0.7, initiative 0.6, caution 0.5, charisma 0.6, obedience 0.8, courage 0.6 |
| **Sisygambis** | Darius's mother, in the camp | Refused to leave with the raiders [A3.14, n.4]. Not a commander; model as a civilian scene only. | n/a |

Personality notes for the sim:
- Alexander's personality is the main driver of the battle's shape: he chooses the oblique order, refuses to trade on the night, charges in person, and pursues.
- Darius is the weak point of the Persian centre. The flight is the single most important scripted-free event: courage 0.2 means he flees as soon as the Companions reach his squadron.
- Parmenion is the reactive left. His call for help is what pulls Alexander back, so the sim must allow the call to be issued (condition `StrengthBelow` or `Engaged` on Parmenion's command) and the turn-back to be a discretionary order.

---

## 6. Troop condition

| Force | Condition at dawn | Basis | Sim fields |
|---|---|---|---|
| Macedonians | Rested, fed; marched the night of 30 Sep to 1 Oct from the camp [A3.9, A3.10] | Rested before the battle [A3.10] | `rest` 0.8–0.9, `fatigue` 0.1, `morale` 0.8, `experience` 0.8 (veterans, Companions and phalanx) |
| Persians | Stood under arms all night, in order of battle [A3.11]; fear and fatigue [A3.11] | Arrian's own explanation of Persian weakness | `rest` 0.2, `fatigue` 0.5, `morale` 0.6, `experience` 0.5 (mixed) |
| Greek mercenaries (Persian) | Stood all night with the centre | Same as Persian centre | `rest` 0.2, `fatigue` 0.5, `experience` 0.7 |
| Bactrians and Scythians | Stood all night; light horse, fresher on horse than the centre | [E] | `rest` 0.3, `experience` 0.6 |
| Thessalians (Parmenion) | Night march, no sleep difference from the army | [E] | `rest` 0.6, `fatigue` 0.3 |

---

## 7. Casualties, by phase and cause

Sources give totals only. Phase breakdown is **[E]** from the conduct above.

### 7.1 Totals

| Source | Macedonian | Persian | Note |
|---|---|---|---|
| Arrian (Chinnock, fetched) | About 100 men, more than 1,000 horses (nearly half Companions) [A3.15] | "About 300,000 slain" [A3.15, reading to check] | Persian figure needs Greek check (§1.3) |
| Curtius (footnote in A3.15) | Under 300 foot [C] | 40,000 slain [C] | Not read |
| Diodorus (footnote in A3.15) | 500 foot [D] | Over 90,000 [D] | Not read |
| Brief (modern) | Infobox 1,100–1,500 (secondary) | 40,000–90,000 | Modern; the infobox range is secondary |

Sim bands (chosen for the checkpoints, **[E]**): Persian dead 40,000–90,000; Macedonian losses 100–1,500 men plus horses.

### 7.2 Phase breakdown (estimate)

| Phase | Macedonian losses | Persian losses | Cause |
|---|---|---|---|
| 1 Oblique approach / cavalry clash | 100–300 (cavalry) | 1,000–3,000 (Scythians and Bactrians) | Melee with Menidas and Bactrians |
| 2 Chariot attack | under 50 | 50–150 chariots and crews | Javelins and grooms |
| 3 Mazaeus vs Parmenion | 100–400 (horse) | 500–2,000 | Cavalry melee |
| 4 Gap and wheel | under 100 | 1,000–3,000 | Gap penetration |
| 5 Companion charge, Darius flight | 50–150 (Companions) | 5,000–15,000 (royal squadron, Greek mercenaries) | Shock |
| 6 Camp raid | under 100 | 500–2,000 (raiders) | Rear reserve, baggage guards |
| 7 Pursuit | 0–100 | 20,000–60,000 (fugitives) | Pursuit |

Phase 7 dominates the Persian total. The sim must produce most of the Persian losses in pursuit (fleeing troops), not in the first hour.

### 7.3 Ratio sanity check

Persian to Macedonian: 40,000 to 90,000 over 100 to 1,500 gives a ratio from about 27:1 to 900:1. Modern estimates cluster at 25:1 to 80:1 on the infobox. Use the ratio band as the real checkpoint.

---

## 8. Per-phase checkpoints (sim must reproduce, with tolerance)

Grade A = must, B = should, C = nice.

| ID | Grade | Checkpoint | Target | Tolerance |
|---|---|---|---|---|
| G1 | A | Oblique approach: Macedonian right advances to the right of the initial line before the first cavalry contact | Front shifts right by 200–500 m [E] | ±100 m |
| G2 | A | Scythed chariots neutralised | 200 chariots, all killed, disabled or dispersed within 15 min of first chariot contact | 15–25 min |
| G3 | A | Chariot losses to Macedonians | under 5 per cent of the right-wing strength | under 10 per cent |
| G4 | A | Mazaeus's flank attack on Parmenion occurs before the Companion charge | Yes | ordering must hold |
| G5 | B | Parmenion requests help before Alexander's charge on the centre | Yes [A3.14–15] | ordering |
| G6 | A | Gap opens in the centre (Simmias halts) before the Companion charge | Yes [A3.14] | ordering |
| G7 | A | Companion charge on Darius's squadron; Darius flees before the Persian left and right collapse | Yes (disputed ordering, §1.2) | ordering |
| G8 | B | Persian camp raid by cavalry that broke through the gap; raiders dispersed by rear reserve | Yes [A3.14] | raid must end within 60 min |
| G9 | B | Parmenion seizes the Persian camp, baggage and elephants | Yes [A3.15] | — |
| G10 | A | Persian losses | 40,000–90,000 | band |
| G11 | A | Macedonian losses | 100–1,500 men (plus horses) | band |
| G12 | A | Persian:Macedonian loss ratio | 25:1 to 80:1 | band |
| G13 | B | Pursuit continues until dark; Alexander stops at the Lycus and resumes at midnight | Yes [A3.15] | ±1 h |
| G14 | B | Persian night posture: army stands under arms all night (no sleep) | Yes [A3.11] | — |
| G15 | C | Macedonians rested and dined before dawn | Yes [A3.10] | — |

---

## 9. Simulation parameters (mapping to scenario schema)

Schema references are to `crates/sim/src/scenario.rs`.

### 9.1 Sides

- `SideSpec` Macedonians: `retreat_bearing` about 270 (retreat west toward the Tigris crossing; **[E]**). `army_break` 0.35 (**[E]**; the army is decisive by the time Darius flees). `doctrine.pursuit`: `limited` for the army default; the Companions get `free` at command level (see below).
- `SideSpec` Persians: `retreat_bearing` about 90 (east-south-east toward Arbela [W]). `army_break` 0.45 default, 0.30 for the centre after Darius flees (**[E]**). `reputation` −0.2 (Persian army is not a motivated home force; **[E]**, low confidence).

### 9.2 Command tree (`oob`)

| Command id | Name | Leader (LeaderSpec) | Echelon | Units (UnitGroupSpec, types are placeholders) | Initial order |
|---|---|---|---|---|---|
| `mac_army` | Macedonian army | (none) | army | children below | — |
| `mac_right` | Right wing | Alexander (see below) | wing | companions (`count` 2, `men` 1, `facing` = right of oblique), agrianians, archers, paeonians | `Attack` toward centre-right |
| `mac_phalanx` | Phalanx (double) | Coenus (`leader`) | corps | `macedonian_phalanx` group, `per_line` 16, `line_gap` 1.5, `men` 1 | `Attack` with `deploy` Lines, `lines` 2 |
| `mac_simmias` | Simmias battalions | Simmias | battalion | `macedonian_phalanx` | `Hold`, `discretionary` true |
| `mac_left` | Left wing | Parmenion | wing | thessalians, allied horse, thracians | `Hold` |
| `mac_reserve` | Rear reserve | Craterus (or unnamed) | battalion | `macedonian_phalanx` | `Hold` |
| `per_army` | Persian army | (none) | army | children below | — |
| `per_left` | Left wing | Bessus | wing | `bactrian_cavalry`, `scythian_cavalry`, `persian_scythed_chariot` (100) | `Attack` |
| `per_right` | Right wing | Mazaeus | wing | `syrian_cavalry`, `median_cavalry`, `armenian_cavalry`, `persian_scythed_chariot` (50) | `Attack` |
| `per_centre` | Centre | Darius | corps | `persian_guard`, `greek_mercenary_hoplite`, `indian_elephant` (15), `persian_scythed_chariot` (50), `royal_cavalry` | `Hold` |

Notes:
- Unit type names must be added to a scenario `library` override or to the libraries listed in `libraries`. Check `crates/sim/src/data.rs` for existing names before creating new ones. Chariot types should map to `chariot` kind in the schema; the brief's Table A gives initial `[X]` values for speed, frontage and fear.
- `UnitGroupSpec.men` for phalanx elements: 1 (one man per element), `count` for elements, `per_line` 16 to make the double line.
- `UnitGroupSpec.discipline` for phalanx: high (**[E]**, 0.85).

### 9.3 Leader parameters

Values as in §5. `leads_from_front`: true for Alexander; false for Parmenion and Darius; true for Mazaeus. `radius`: Alexander 300 m (**[E]**). `successor`: Alexander → Coenus; Parmenion → Simmias; Darius → Bessus; Bessus → Mazaeus.

### 9.4 Doctrine and orders

- Persian chariots: `doctrine.attack_style` `shock`; `doctrine.pursuit` none.
- Phalanx: `attack_style` `shock`, `doctrine.pursuit` `never` (keeps ranks, per Arrian's description of the phalanx re-forming).
- Companions: `doctrine.pursuit` `free` for the first pursuit, but Alexander's order to turn back is an `OrderKind::Move` to a point back to Parmenion's position, issued by script on `Condition::StrengthBelow { command: "mac_left", frac: 0.8 }` (**[E]** trigger).
- Darius's flight: `Condition::LeaderLost` does not fit (he is not killed); use `Routed { command: "per_centre", frac: 0.5 }` to trigger the centre `Withdraw` with `retire_to` toward Arbela, or leave flight as an emergent event from courage 0.2 (preferred).
- Simmias gap: `ScriptEntry` at `Condition::Engaged { command: "mac_left" }` with `OrderKind::Hold` and `discretionary` true, from `mac_simmias` to `mac_phalanx`.
- Raid: Persian cavalry broken through the gap get `OrderKind::Attack` with `target` = camp position. Rear reserve `OrderKind::Attack` on that target when `Condition::EnemyNear { command: "mac_reserve", dist: 300 }` (**[E]**).
- Chariot lanes: a chariot does not break a phalanx; use the infantry's `Engaged` and `attack_style` `Shock` with `formation` "lanes_open" (name to be defined) and `OrderKind::Hold` on the phalanx.

### 9.5 Weather, timing and terrain

- `weather.rain`: none. Arrian's chapters IX–XV mention no rain at Gaugamela (absence of evidence, **[E]**).
- `weather.ground_wet`: 0.0 (dry; Arrian mentions no rain at Gaugamela, **[E]** as to absence).
- `weather.fog`: none.
- `weather.temp_c`: 20 (**[E]**, late September near Erbil).
- `start`: "00:00" or any convention; use a relative clock. Sunrise 05:45 (**[E]**, late September near Erbil; **[W]**).
- `duration_h`: 12 (night plus battle, from 00:00 to midday; **[E]**). Battle proper about 3 hours, from about 06:00.
- Terrain: levelled plain (`map` pass-through, width 2,000–3,000 m), two chariot lanes forward of the Macedonian front (**[E]**).

### 9.6 Checkpoints (`checkpoints`)

Use `CheckTest` variants:
- G2: `Losses { side: "persia", command: "per_left", min: 0.0, max: 0.2 }` at `at` "06:30" (chariot losses are inside the left/right commands).
- G7: `Routs { command: "per_centre", from: "06:30", to: "09:00", frac: 0.5 }`.
- G10: `Losses { side: "persia", min: 0.2, max: 0.5, at: "end" }`.
- G11: `Losses { side: "macedonia", max: 0.05, at: "end" }`.
- G12: `LossRatio { a: "persia", b: "macedonia", min: 25, max: 80, at: "end" }`.
- G4/G5/G6: `Contact { command: "per_right", from: "06:20", to: "07:30" }` and `Routs { command: "mac_left", from: "07:15", to: "08:30", frac: 0.3, never: true }` (Parmenion must not rout).
- G8: `Contact { command: "per_left", from: "08:45", to: "09:15" }`.
- G14: no direct check; a `NoBreakInFormation` check is not relevant. Model the night posture via `rest`/`fatigue`.

---

## 10. Open items

1. **Greek text of Arrian 3.15.6 (Persian figure)** and 3.15.5 (Macedonian losses, men vs horses).
2. **Arrian 3.8 (Persian army size, 15 elephants)** and the levelled-ground stadia. Not in the fetched chapters. Need the Greek or a verified translation.
3. **Diodorus 17.53–61 and Curtius 4.9–16** full text: needed for the chariot numbers and the gap and raid details, which differ between sources.
4. **Plutarch, *Alexander* 31–33.** Not read.
5. **Order of Alexander's turn-back relative to Darius's flight** (§1.2). Needs Bosworth 1980 commentary on Arrian 3.14–15.
6. **Bessus's name** on the Persian left and **Mazaeus's name** on the right: not in fetched chapters; secondary only.
7. **Chariot count split**: 100/50/50 from Arrian III.11 (fetched) versus Britannica's 50/50/100 (secondary). Use Arrian.
8. **Phalanx depth and frontage**: Arrian Tactics 29 and the modern debate (Engels; Bosworth) need checking. §2.3 values are estimates.
9. **Gap ordering and intent** (§1.1): Bosworth, Marsden and Engels need reading before choosing a model.

---

## 11. Sources

Primary (Wikisource, E. J. Chinnock translation of Arrian, *Anabasis* Book III, fetched this session):
- Chapter IX: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_IX
- Chapter X: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_X
- Chapter XI: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_XI
- Chapter XII: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_XII
- Chapter XIII: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_XIII
- Chapter XIV: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_XIV
- Chapter XV: https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_III/Chapter_XV

Secondary (orientation only):
- Iranica bibliography for Gaugamela: https://www.iranicaonline.org/articles/gaugamela-
- Britannica: https://www.Britannica.Com/event/Battle-of-Gaugamela
- worldhistory.org: https://www.worldhistory.org/article/108
- JHS, Alexander's generalship at Gaugamela: https://resolve.cambridge.org/core/journals/journal-of-hellenic-studies/article/alexanders-generalship-at-gaugamela/37348B2F58136FB97CA650C1B4F2D3E9
- Livius (secondary; 404 in session, use search cache only): https://www.livius.org/battle/gaugamela/

Not retrieved: Curtius 4.9–16, Diodorus 17.53–61, Plutarch *Alexander* 31–33, Bosworth 1980 and 1988, Marsden 1964, Engels, Hammond, Green.
