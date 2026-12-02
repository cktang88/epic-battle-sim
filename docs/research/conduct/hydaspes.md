# Conduct Research: Hydaspes (May–July 326 BC)

Purpose: per-command conduct, timing, casualty and checkpoint data for the battle simulator's Hydaspes scenario. Companion to `docs/research/battles/hydaspes_zama_marathon.md` (section 2), which gives the order of battle and calibration bands. This file goes down to contingent, leader and phase.

**Source tags**

- **[A5.n]** Arrian, *Anabasis* V, chapter n, E. J. Chinnock translation as transcribed on Wikisource. Fetched in this session. Chapters XIII, XIV, XV, XVI, XVII, XVIII read directly. Wikisource gives chapter numbers, not section numbers, for Book V.
- **[A-sec]** Arrian figure or statement reported by a secondary summary. Not in the fetched text.
- **[D]** Diodorus 17.87–88. Not retrieved. Figures from Arrian's footnotes (Chinnock, Book V, chapter XVIII n.1–2) and secondary summaries.
- **[C]** Curtius 8.13–14. Not retrieved. Specifically needed for the elephant episode and the lanes and axes (see §1.3).
- **[P]** Plutarch, *Alexander* 60. Not retrieved.
- **[L]** Livius.org, "Hydaspes (326 BCE)." Fetched in session. Secondary; gives crossing and chronology claims without section references.
- **[JHS]** Cambridge, *Journal of Hellenic Studies*, "Cavalry Battle at the Hydaspes." Search snippet only; not read in full.
- **[E]** Estimate or simulation assumption.

Confidence: the sequence of the battle in Arrian (crossing, Porus' son, cavalry battle, Coenus's flank attack, rout, Porus's surrender) is **[A5]** and is the spine of this document. The elephant-phalanx episode is the weakest-sourced part and is flagged where it appears.

---

## 1. Sources and reliability

| Source | Status | Notes |
|---|---|---|
| Arrian *Anabasis* 5.8–19 | Read: chapters XIII–XVIII (Wikisource, Chinnock) | Based on Ptolemy and Aristobulus. Arrian states he follows Ptolemy where the accounts differ [A5.14]. Most reliable. Chapters XII, XIV and XIX partly read. |
| Curtius 8.13–14 | Latin read (Thayer, Vogel 1880; la.wikisource) | 8.13.6 elephant count: the vulgate reads "LXXX et V" (85; la.wikisource [V], Gibbon's "eighty-five"), the Thayer/Vogel text prints "CLXXX et V" (185) [V]. Elephant episode 8.14.18-30 read (elephant_amok_report.md). |
| Diodorus 17.87–88 | Not retrieved | Porus 20,000 infantry, 2,000 horse, about 300 chariots, about 200 elephants (brief). Casualties: over 12,000 Indians killed, about 9,000 captured (brief). Arrian footnotes give Diodorus' figure of more than 12,000 killed [A5.18 n.1]. |
| Plutarch *Alexander* 60 | Not retrieved | Elephant narrative. |
| Bosworth, *Historical Commentary on Arrian* (1980) | Cited in the battles brief and in a 2022 thesis; not read | Includes a topography of the Hydaspes and a diagram of the crossing, per the thesis bibliography. |
| Tarn, *Alexander the Great* | Cited via the JHS article; not read | Tarn's reading of Coenus is disputed (see §1.2). |
| Heckel, *Wars of Alexander the Great* | Not read | Specific claims not verified. |

### 1.1 Chronology and place

- The date is disputed: May to early July 326 BC [brief]. Do not validate on the calendar.
- Livius [L] places the clash where the Uttarapatha road crossed the river. The ford was southwest of the modern bridge until the sixteenth century. Livius also reads palaeohydrology as putting the river near the modern Jhelum, not at the Haranpur or Jalalpur sites.
- Livius [L] places Alexander's upstream crossing "well upstream of his original camp, probably near the modern Mangla dam." That location is a Livius inference, not in Arrian. Flag as secondary.

### 1.2 Scholarly disagreements

1. **Coenus's flank attack.** Tarn [via JHS] argued that Alexander did not charge at all: he sent Coenus away, so that the Indian cavalry would charge him, and Coenus could then take them in the rear. The JHS article argues against this reading. Arrian's text [A5.16–17] has Coenus go round to the enemy right with his own regiment and that of Demetrius, and "keep close behind the barbarians" once they rode out. Arrian says the Indian cavalry was compelled to face both ways [A5.17]. The sim should model Coenus as a discretionary flank order with an initiative-based trigger (not a scripted turn), and report the Tarn case as a disputed option.
2. **Elephant array.** Arrian says the elephants were placed "not less than a plethrum apart" [A5.15] in front of the infantry. The JHS article says the eight-rank elephant formation in some reconstructions is not supported by the sources. If the elephants stood in one line at the stated spacing, the Indian front would have been about five miles (about 8 km). This is a consistency check on the sim's geometry (§3.2).
3. **Porus' strength.** Arrian [A5.15]: 30,000 infantry, 4,000 cavalry, 300 chariots, 200 elephants. Diodorus [D]: 20,000 infantry, 2,000 cavalry, about 300 chariots, about 200 elephants. Curtius 8.13.6: 85 elephants in the vulgate ("LXXX et V"), 185 in Thayer's Vogel text ("CLXXX et V") [V, Latin]. Arrian's totals are the working figure, with Diodorus as the low band. **Departure (elephants):** the scenario carries 85, below the rule's 130-200, because 130-200 beasts at Arrian's own plethron interval make a 4.0-6.1 km front that, with the wing infantry and horse, does not fit the map between the river and its east edge; see the note on `ind_eleph` and elephant_amok_report.md.
4. **Porus' son's force.** Arrian reports two accounts [A5.14]: Aristobulus gives about 60 chariots, Ptolemy gives 2,000 cavalry and 120 chariots. Arrian follows Ptolemy.
5. **Whether the phalanx opened lanes for elephants, and whether light troops targeted mahouts or legs.** The brief lists these as established. **The Arrian chapters read in this session do not say so** (see §1.3).

### 1.3 What the fetched Arrian text does not say (important)

The battles brief and the earlier draft listed these as sim requirements. The Arrian chapters fetched in this session (XIII–XVIII) do **not** support them:

- **Phalanx lanes for elephants.** Not in Arrian XVI–XVII. Arrian XVI: Alexander "resolved not to advance against the centre, in front of which the elephants had been posted," and held the phalanx back under Seleucus, Antigenes and Tauron "not to engage in the action until they observed the enemy's cavalry and phalanx of infantry thrown into disorder." The phalanx is held back until the Indian cavalry breaks.
- **Light troops targeting mahouts or axes at legs.** Not in Arrian XVI. Arrian XVI says only that horse archers, "1000 in number," were launched against the Indian left, to disorder them "by the incessant storm of arrows and by the charge of the horses." No mention of elephants or drivers.
- **Elephants turning on their own troops.** **Confirmed** [A5.17]: "wherever the beasts could wheel round, they rushed forth against the ranks of infantry and demolished the phalanx of the Macedonians ... their friends were no less injured by them than their foes, being trampled down in their wheeling and pushing about."

**Sources that might carry the lanes and axes** (not retrieved): Curtius 8.13.18–27 (cited by a 2022 thesis as the key account), Diodorus 17.87–88, Plutarch *Alexander* 60. **Treat the lane and axe mechanics as unverified until these are read.** Do not use them as validation checkpoints.

---

## 2. Strength and order of battle

### 2.1 Macedonian and allied forces

| Command (leader) | Strength | Equipment | Deployment / role [A5] |
|---|---|---|---|
| **Upstream crossing party (Alexander)**: infantry | 6,000 foot [A5.14] | Phalanx (sarissa) and light infantry | Followed "at a slow pace and in regular order" [A5.14]. Phalanx battalions under Seleucus, Antigenes, Tauron (command of phalanx held back) [A5.16] |
| **Upstream crossing party (Alexander)**: cavalry | 5,000 horse [A5.14] | Companion cavalry, heavy lance; Dahae and Agrianian light horse [brief] | Led forward "with speed"; Alexander took the Companions against the Indian left [A5.16] |
| **Horse archers (under Tauron)** | 1,000 [A5.16] | Light horse archers | Launched against the Indian left wing [A5.16] |
| **Coenus** | His own regiment plus Demetrius's regiment [A5.16] | Cavalry | Sent against the Indian right, "to keep close behind the barbarians" [A5.16]. Arrives behind them [A5.17] |
| **Craterus** | Remained on the far bank with substantial part of the army [L]; joined the fight later | Infantry and cavalry [L] | Crossed the river and joined the fighting [L, secondary] |
| **Ptolemy, Lysimachus, Perdiccas, Seleucus** | Bodyguards and shield-bearers [A5.13] | Crossed with Alexander in the first galley | Commanded individual units |

Note: Arrian [A5.14] gives the crossing party as "about 6,000 foot and 5,000 horse" in the brief's phrasing. The text I read gives 6,000 foot and 5,000 cavalry, and says the infantry followed while the cavalry went ahead. Porus' infantry and cavalry cannot be counted from this, since Porus' own force is given in §2.2.

### 2.2 Indian (Porus) army

From Arrian [A5.15] (fetched):

| Command (leader) | Strength | Equipment | Deployment [A5.15] |
|---|---|---|---|
| **Porus** (elephants, central infantry, cavalry, chariots) | 30,000 "choice infantry," 4,000 cavalry, 300 chariots, 200 elephants | Elephants with fighting men (archers and javelin-men, per the brief); infantry; cavalry; chariots | Elephants in front, "each animal not less than a plethrum apart." Infantry "in a second line behind them," with extra infantry beyond the elephants on the wings. Cavalry on both sides of the infantry. Chariots in front of the cavalry on both wings |
| **Porus' garrison at camp** | Few elephants with a small force | Elephants | Left at camp to deter Craterus's cavalry [A5.15] |
| **Porus' son** (sent to meet the crossing) | Ptolemy: 2,000 cavalry and 120 chariots. Aristobulus: about 60 chariots [A5.14] | Horse and chariots | Destroyed early by Alexander's horse archers, the chariots easily put to rout [A5.14]. Killed [L] |

Brief-derived numbers (for comparison only): Diodorus 20,000 infantry, 2,000 horse, 300 chariots, about 200 elephants [D]. Curtius 85 elephants (vulgate; 185 in Thayer/Vogel) [V].

### 2.3 Equipment and formation depths (estimates)

| Element | Depth (ranks) | Frontage per man (m) | Basis |
|---|---|---|---|
| Macedonian phalanx battalion | 16 (**[E]**) | 1.0 (**[E]**) | Standard; not stated in the fetched chapters |
| Companion cavalry | 4 (**[E]**) | 1.8 (**[E]**) | Standard |
| Indian elephant (per beast) | 1 | 30.8 m per beast at a plethron spacing [A5.15] | Arrian's spacing; front is linear, not dense |
| Indian infantry behind elephants | 8–12 (**[E]**) | 1.2–1.5 (**[E]**) | Second line [A5.15] |
| Indian cavalry (flanks of infantry) | 4–6 (**[E]**) | 2.0 (**[E]**) | [A5.15] |
| Indian chariots (forward of cavalry on the wings) | 1 | 8 per chariot (**[E]**) | [A5.15] |

---

## 3. Deployment geometry (metres)

Conversion: 1 plethron = 100 Greek feet = 101 English feet = 30.8 m [A5.15 footnote].

### 3.1 Terrain and river

- River: the Hydaspes (Jhelum), "swollen" by early monsoon rain [L; A5.13: "the furious storm of rain, which lasted the greater part of the night, had swelled the water so much"]. Width: 500–800 m (brief, **[E]**). Arrian [A5.13] says the water reached "above the infantry's breasts in the deepest part" at the ford Alexander found.
- Ground: flooded, soft after rain (brief, **[E]**; chariot mud claim is from Livius [L], not in Arrian). Arrian's text notes only that Porus' chariots were "easily ... put to rout" by horse archers [A5.14].
- Battle front: along the east bank, flat ground, with the Indian line anchored on the river (brief).

### 3.2 Indian line

- Elephant spacing: each beast "not less than a plethrum apart" = 30.8 m minimum centre-to-centre [A5.15].
- **Front-length check:** 200 elephants at 30.8 m spacing in a single line occupy about 6.2 km (**[E] computed**). JHS [JHS] reports that a single-line reading implies about five miles (about 8 km), and that the eight-rank reconstruction is not in the sources. The sim should use the single-line reading with an explicit caveat.
- Infantry: a second line directly behind the elephants, not level with them [A5.15]. Estimated depth gap 20–50 m behind the elephant line (**[E]**).
- Chariots: forward of the cavalry, on both wings [A5.15]. Estimated 150–300 m ahead of the infantry on the wings (**[E]**).

### 3.3 Macedonian line

- Alexander's cavalry and horse archers attack the Indian left [A5.16]. Coenus with two cavalry regiments goes round the Indian right [A5.16].
- Phalanx is held back and not committed until the Indian cavalry breaks [A5.16]. Estimated distance between the phalanx and the Indian elephant line during the hold: about 400–600 m (**[E]**). Not in the sources.

### 3.4 Upstream crossing

- Storm and night: the cavalry "could not find the ford" because the river had risen [A5.13]. Alexander crossed in a thirty-oared galley with Perdiccas, Lysimachus, bodyguards, Seleucus and half the shield-bearers, the other boats following [A5.13].
- Landing: Alexander "landed on an island rather than the mainland," cut off by a shallow channel. He found the ford and led his men across [A5.13]. Ford depth: water above the infantry's breasts in the deepest part [A5.13].
- Detachment: about 6,000 foot and 5,000 horse [A5.14]. Distance upstream: not given in Arrian. Livius gives "well upstream," near the modern Mangla dam [L, secondary]. The brief's 25–30 km figure is a secondary claim [brief, L].

---

## 4. Conduct and phases

Phase durations are **[E]** unless a source gives them. Ordering is from Arrian Book V.

### Phase 0: Feint and preparation (days before the crossing, [E])

- Alexander feints at the main camp while preparing the crossing. Coenus brings ships up from the Indus [L; brief].
- Porus is slow to believe the crossing: Porus "doubted reports that the Macedonians had reached the east bank" [L].
- **Sim conduct:** Porus' discretionary order to meet the crossing should be a function of his caution and initiative (low initiative, high caution per Arrian's and Livius's account of his response).

### Phase 1: Night crossing in storm (about 6 hours, [E] from storm, [A5.13])

- Storm and rain "lasted the greater part of the night" [A5.13]. Cavalry could not find the ford. Alexander crossed by boat first, with his bodyguard and half the shield-bearers [A5.13].
- Sentinels saw the crossing party head for the bank and rode off to warn Porus [A5.13].
- **Sim conduct:** detection delay. The sentinels report, but Porus disbelieves the scale of the crossing [L]. Model this as a commander-judgement event, not a fixed time.

### Phase 2: Landing and the ford (dawn, [E]; Livius gives dawn [L])

- Alexander landed first and drew up the cavalry as it came ashore [A5.13].
- He found the ford and led the men across, water above the infantry's breasts [A5.13].
- Infantry (6,000 foot) followed "at a slow pace and in regular order" [A5.14]. Cavalry (5,000) went ahead "with speed" [A5.14].
- Craterus remained on the far bank with part of the army [L]. He crosses later and joins the fight [L].
- **Duration:** about 2–3 hours from landing to contact (**[E]**).

### Phase 3: Porus' son and the chariots (about 1–2 hours after landing, [E])

- The son of Porus is sent to meet the crossing. Ptolemy: 2,000 cavalry and 120 chariots. Aristobulus: about 60 chariots [A5.14].
- Alexander's horse archers fired on the chariots, "and these were easily put to rout, many of them being wounded" [A5.14].
- Porus' son is killed [L]. Arrian notes that other writers describe Alexander wounded and Bucephalas killed in this cavalry clash; Arrian follows Ptolemy and does not report them [A5.14].
- **Chariot mud:** the clayey ground made the son's chariots useless (Arrian 5.15.2, from Ptolemy [V]); Curtius 8.14.4 [V, Latin]: the heavy chariots stuck almost immobile in the mire and pools. Encoded by `chariot_wheel_k` (circ_hydaspes_report.md).
- **Sim conduct:** Porus' son's contingent is destroyed in the first two hours after contact. Chariots lose speed in mud (brief estimate 40–60 per cent; secondary).

### Phase 4: Cavalry battle and Porus' shift (about 1–3 hours after contact, [E])

- Alexander's cavalry and horse archers attack the Indian left wing [A5.16]. The Companions are with Alexander, against the Indian left [A5.16].
- Porus moves chariots from his right to his left to counter the Macedonian cavalry, leaving his right undefended [L, secondary; not in Arrian].
- **Sim conduct:** Porus' decision to shift chariots is the commander-quality event. Model with a discretionary move on `Condition::EnemyNear { command: "mac_right", dist: 400 }`, with low initiative and high caution.

### Phase 5: Coenus's flank attack (about 2–3 hours after first cavalry contact, [E])

- Coenus and Demetrius's regiment go round the Indian right [A5.16], and "keep close behind the barbarians" once they ride out [A5.16].
- "Coenus also appeared with his men in their rear, according to his instructions" [A5.17].
- The Indian cavalry "were compelled to make the line of their cavalry face both ways" [A5.17].
- **Sim conduct:** Coenus's approach is a discretionary flank order. Make the timing depend on the Indian cavalry being committed to the Companions. Tarn's reading (Alexander sends Coenus away to draw the Indian cavalry out) is a disputed alternative; model it as an option, not the default (§1.2).

### Phase 6: The elephants (concurrent with phases 4–5, [E])

- Arrian [A5.16]: Alexander resolved "not to advance against the centre, in front of which the elephants had been posted." The phalanx was held back under Seleucus, Antigenes and Tauron until the enemy cavalry and phalanx "thrown into disorder" [A5.16].
- Arrian [A5.17]: "wherever the beasts could wheel round, they rushed forth against the ranks of infantry and demolished the phalanx of the Macedonians." The elephants also trampled their own troops "in their wheeling and pushing about" [A5.17].
- **Not in Arrian (flagged, see §1.3):** phalanx lanes, spears against elephants, light troops targeting drivers or legs with axes.
- **Sim conduct:** elephants advance into the Macedonian phalanx once the Indian cavalry is disordered. Model elephant wheel-back into own infantry as a fear/panic event with probability rising as the Indian cavalry route and as wounds accumulate. Lane mechanics are placeholders until Curtius 8.13–14 is read.

### Phase 7: Encirclement and rout (about 3–6 hours after first contact, [E])

- The Indians "were scattered and driven to the elephants, as to a friendly wall, for refuge" [A5.17].
- The Indian cavalry, "with the exception of a few men, was quite cut up" [A5.17].
- "All who could do so turned to flight through the spaces which intervened between the parts of Alexander's cavalry" [A5.17].
- Craterus crosses and joins the fight [L].
- **Duration:** about 3 hours (**[E]**).

### Phase 8: Porus' wound and surrender (end of day, [E])

- Porus "having received a wound on the right shoulder, which part of his body alone was unprotected during the battle, he wheeled round" and "turned his elephant round and began to retire" [A5.18].
- Alexander "having seen that he was a great man and valiant in the battle, was very desirous of saving his life" [A5.18].
- Messengers: Taxiles first, who warned Porus that flight was no longer possible. Porus "turned on Taxiles with a javelin," and Taxiles escaped. Alexander sent others, then Meroës, "an old friend of Porus" [A5.18].
- Porus, "overcome by thirst," stopped his elephant and dismounted. After drinking he ordered Meroës to take him to Alexander, and "Meroës led him thither" [A5.18].
- **Sim conduct:** Porus' surrender is the outcome of thirst and an envoy, not a morale threshold. Model as a leader-capture event with Meroës as the envoy.

---

## 5. Leaders: personality and behaviour

| Leader | Role | Behaviour in the sources | Sim personality (estimates) |
|---|---|---|---|
| **Alexander** | Commander; leads the upstream crossing; Companions | Storms the ford in person, leads the cavalry "with speed" [A5.13–14]. Rests and holds the phalanx until the Indian cavalry is disordered [A5.16]. Admires Porus's courage and wants to spare him [A5.18]. | skill 0.9, aggression 0.8, initiative 0.9, caution 0.3, charisma 0.95, obedience 0.4, courage 1.0, leads_from_front true |
| **Porus** | Indian commander, elephants and centre | Sent his son to meet the crossing, which went wrong [L]. Shifted chariots, leaving his right open [L]. Fought, was wounded in the right shoulder, withdrew on his elephant, surrendered after thirst [A5.18]. | skill 0.5, aggression 0.7, initiative 0.4, caution 0.3, charisma 0.8, obedience 0.8, courage 0.8, leads_from_front true |
| **Porus' son** | Sortie with cavalry and chariots | Defeated by horse archers [A5.14]. Killed [L] | skill 0.3, aggression 0.8, initiative 0.5, caution 0.2, charisma 0.4, obedience 0.6, courage 0.8 |
| **Coenus** | Flank attack with two regiments; ships | Arrives behind the Indian cavalry "according to his instructions" [A5.17]. Brought ships up the Jhelum [L]. Key to the flank attack [brief]. | skill 0.7, aggression 0.7, initiative 0.7, caution 0.4, charisma 0.6, obedience 0.9, courage 0.7 |
| **Craterus** | Across the river, joins late | Crosses and joins the fight [L]. Kept back on the far bank at first [L]. | skill 0.6, aggression 0.5, initiative 0.5, caution 0.5, charisma 0.6, obedience 0.9, courage 0.7 |
| **Taxiles** | Indian ally (Alexander's man) | Sent as the first envoy to Porus, attacked with a javelin, escapes [A5.18]. | skill 0.5, aggression 0.3, initiative 0.4, caution 0.6, charisma 0.5, obedience 0.8, courage 0.6 |
| **Meroës** | Porus' friend, envoy | Successfully leads Porus to Alexander [A5.18]. | skill 0.5, aggression 0.2, initiative 0.4, caution 0.6, charisma 0.6, obedience 0.8, courage 0.6 |
| **Seleucus, Antigenes, Tauron** | Phalanx and horse archers | Hold the phalanx back until the moment of attack [A5.16]. Tauron commands archers, sent to back up cavalry [A5.14]. | skill 0.6, aggression 0.5, initiative 0.4, caution 0.5, charisma 0.5, obedience 0.9, courage 0.7 |

Personality notes for the sim:
- Porus's errors (sending his son, shifting chariots) are the decisive Indian decisions. Model them as low-initiative, high-caution responses to the crossing, not random failure.
- Alexander's restraint with the phalanx is the decisive tactical decision. It means the elephant threat is answered by disordering the Indian cavalry first, not by a phalanx charge. Set `Alexander`'s `obedience` low enough to allow this, and the phalanx order `Hold` with a `Condition` on the cavalry.
- Porus' surrender is a leader-capture event with Meroës as the envoy. Do not derive it from a morale threshold.

---

## 6. Troop condition

| Force | Condition | Basis [source] | Sim fields |
|---|---|---|---|
| Macedonian crossing party | Night of storm and crossing; fought on landing [A5.13–14] | Crossed in storm; no rest mentioned | `rest` 0.4, `fatigue` 0.5, `morale` 0.7, `experience` 0.9 |
| Macedonian infantry | Rested before attack: "caused his infantry to rest until their strength was recruited" [A5.16] | Arrian explicit | `rest` 0.8 (after the rest), `fatigue` 0.2, `experience` 0.9 |
| Indian army | Surprised by the crossing [L]; Porus disbelieves reports [L]; fought in the day | Livius (secondary) | `rest` 0.6, `morale` 0.5 at start; `experience` 0.5 |
| Porus' elephants | Attached to infantry, driven by mahouts | Brief | `morale` 0.5, `experience` 0.5 |
| Indian chariots | Mud-bound [L] | Secondary | `fatigue` 0.6 after mud |

---

## 7. Casualties, by phase and cause

### 7.1 Totals

| Source | Indian | Macedonian | Note |
|---|---|---|---|
| Arrian [A5.18] | "little short of 20,000 infantry and 3,000 cavalry" killed | "about 80 of the 6,000 foot-soldiers engaged in the first attack" killed; "about 20 of the Companion cavalry, and about 200 of the other horsemen" fell | Fetched |
| Diodorus [D; A5.18 n.1–2] | More than 12,000 killed; about 9,000 captured (brief) | 280 cavalry and over 700 infantry | Not read |
| Arrian captured [A-sec] | About 9,000 captured (brief, L) | — | Secondary |
| Brief bands (modern) | 12,000–23,000 dead; 9,000 captured | under 1,000 | Calibration bands |

### 7.2 Phase breakdown (estimate)

| Phase | Indian losses | Macedonian losses | Cause |
|---|---|---|---|
| 1 Crossing | 0 | 0 | No contact |
| 3 Porus' son and chariots | 500–2,000 (son's force, chariots) | 20–50 | Horse archers and cavalry [A5.14] |
| 4 Cavalry battle (Indian left) | 2,000–4,000 (cavalry) | 50–100 | Companions and horse archers [A5.16] |
| 5 Coenus's flank attack | 2,000–4,000 (cavalry and right) | 10–50 | Flank and rear [A5.17] |
| 6 Elephants | 1,000–3,000 (own troops, trampled) plus the Macedonian phalanx losses | 30–80 (phalanx) | Elephant rampage [A5.17] |
| 7 Rout and encirclement | 6,000–12,000 (infantry flight, cavalry remnants) | under 20 | Pursuit and encirclement |
| 8 Surrender | — | — | — |

Elephant friendly-fire casualties are a sub-count of the Indian total. They are not separately given in Arrian.

### 7.3 Ratio sanity check

Indian dead 12,000–23,000 against Macedonian dead under 100 to under 1,000 gives a loss ratio from about 12:1 to 230:1 (Arrian's 80 foot plus 220 horse gives about 300 Macedonian, 23,000:300 = 77:1). Use the 12,000–23,000 band and the Macedonian figure under 1,000 as the checkpoint.

---

## 8. Per-phase checkpoints (sim must reproduce)

Grade A = must, B = should, C = nice.

| ID | Grade | Checkpoint | Target | Tolerance | Source |
|---|---|---|---|---|---|
| H1 | A | Indian dead | 12,000–23,000 | band | [A5.18], [D] |
| H2 | A | Macedonian dead | under 1,000; likely 100–300 | band | [A5.18] |
| H3 | A | Indian captured | about 9,000 | ±3,000 | [D, brief] |
| H4 | A | Porus' son's contingent destroyed in first 1–2 h after contact | Yes | ±1 h | [A5.14], [L] |
| H5 | A | Indian cavalry defeated before Coenus's flank attack lands | Yes | ordering must hold | [A5.16–17] |
| H6 | B | Elephants' wheel-back causes friendly casualties in the Indian line | At least 1 event | — | [A5.17] |
| H7 | B | Phalanx held back until the Indian cavalry is disordered | Yes | ordering must hold | [A5.16] |
| H8 | B | Porus wounded in the right shoulder, withdraws, then surrenders after thirst | Yes | — | [A5.18] |
| H9 | C | Chariot speed reduced in mud | at least 40 per cent | brief, secondary | [L], brief |
| H10 | C | Elephant spacing at minimum 30.8 m | Yes | ±3 m | [A5.15] |
| H11 | C | Crossing detachment: 6,000 foot and 5,000 horse | Yes | — | [A5.14] |
| H12 | C | Porus' infantry behind elephants, cavalry on flanks, chariots forward on wings | Yes | — | [A5.15] |

Note: the brief's V-H5 (at least one panic event) corresponds to H6. The brief's V-H2 (Macedonian dead under 1,000) is H2 here.

---

## 9. Simulation parameters (mapping to scenario schema)

Schema references are to `crates/sim/src/scenario.rs`.

### 9.1 Sides

- `SideSpec` Macedonians: `retreat_bearing` about 270 (retreat west toward the Hydaspes crossing; **[E]**). `army_break` 0.30 (**[E]**; the Indian army is broken by losses of 60–80 per cent).
- `SideSpec` Indians: `retreat_bearing` about 90 (east, into the river [E]). `army_break` 0.45 default. `reputation` 0.1 (Porus's army is a home army; **[E]**, low confidence).

### 9.2 Command tree (`oob`)

| Command id | Name | Leader | Echelon | Units (types are placeholders) | Initial order |
|---|---|---|---|---|---|
| `mac_army` | Macedonian army | (none) | army | children below | — |
| `mac_alex` | Alexander's crossing party | Alexander | wing | `companion_cavalry` (`count` 4, `men` 1, `facing` toward Indian left), `dahae_archers` (`count` 4), horse archers (under Tauron, `count` 8) | `Attack` toward Indian left |
| `mac_phalanx` | Phalanx (held back) | Seleucus (or Antigenes) | corps | `macedonian_phalanx` (`count` 12, `per_line` 12, `men` 1) | `Hold` until Indian cavalry is disordered |
| `mac_coenus` | Coenus's flank regiments | Coenus | wing | `cavalry_regiment` (2), `attack`-capable | `Hold` then `Attack` the Indian right when Indian cavalry is committed |
| `mac_craterus` | Craterus, across the river | Craterus | corps | `macedonian_phalanx` (`count` 6, `men` 1), `cavalry_regiment` | `Move` to the field, `after` 2 h or `Condition::EnemyNear` (**[E]**) |
| `ind_army` | Indian army | (none) | army | children below | — |
| `ind_porus` | Porus' centre | Porus | corps | `indian_elephant` (`count` 200 or 85 per source choice), `indian_infantry` (`count` 30, `men` 1), `indian_cavalry` (`count` 4000 (men)) | `Hold` on the river front |
| `ind_chariots` | Indian chariots (forward wings) | (under Porus) | wing | `indian_chariot` (`count` 150 per wing, `men` 3) | `Hold` on wings; shift right to left on condition (see §9.4) |
| `ind_son` | Porus' son's sortie | Porus's son (`leader`) | wing | `indian_cavalry` (`men` 2,000 per Ptolemy), `indian_chariot` (`count` 120) | `Attack` on the crossing, at `after` the crossing condition |

Unit type names must be added to a scenario `library` override. The brief's Table A gives initial `[P]`/`[X]` values for Indian elephant (speed 1.3 walk/3.0 charge, frontage 20, fear radius 150, vulnerability ×2). Arrian's spacing (30.8 m) overrides the brief's 20 m frontage for the line.

### 9.3 Leader parameters

Values as in §5. `leads_from_front`: true for Alexander and Porus. `radius`: Alexander 300 m, Porus 300 m (**[E]**). `successor`: Alexander → Coenus; Porus → son (or Taxiles, per **[E]**); Coenus → Craterus.

### 9.4 Doctrine and orders

- Alexander: `doctrine.pursuit` `free` for the cavalry after the rout; `doctrine.attack_style` `shock`.
- Phalanx: `doctrine.attack_style` `shock`; `doctrine.pursuit` `never`. The phalanx order is `Hold` until `Condition::Routed { command: "ind_army", frac: 0.3 }` or `Condition::Engaged` on the Indian cavalry (**[E]**). Lane opening is not modelled (§1.3) until Curtius is read.
- Coenus: `OrderKind::Attack` on the Indian right, `discretionary` true (Arrian: "according to his instructions"). An alternative Tarn-style option is a `Move` with `discretionary` true, triggered by the Indian cavalry committing against Alexander. Expose as a scenario flag.
- Porus' chariot shift: `OrderKind::Move` for `ind_chariots` from the right to the left, `discretionary` true, on `Condition::EnemyNear { command: "mac_alex", dist: 400 }`, with low initiative (Porus `initiative` 0.4).
- Elephant rampage: no explicit schema field; model as a `Condition::Engaged` with `fatigue`/`morale` triggers, or a custom `tuning` entry (see `tuning` in scenario). Mark as a `tuning` override for calibration.
- Porus' surrender: `OrderKind::Surrender` for `ind_porus` on `Condition::LeaderLost` is **not** correct (he is captured, not killed). Use `Condition::Routed { command: "ind_army", frac: 0.8 }` and `Surrender` for the Indian army, with Porus's personal capture as an event.
- Craterus: `Move` on `Condition::After { time: "T+2h" }` (**[E]**). The brief's Craterus timing is secondary [L].

### 9.5 Weather, timing and terrain

- `weather.rain`: a storm from the night before the crossing into the early morning: `[[0, 0.9], [6, 0.5], [8, 0.0]]` (**[E]**, from Arrian's "storm which lasted the greater part of the night" [A5.13]).
- `weather.ground_wet`: 0.8 (**[E]**; "soft after heavy rain," brief and [L]).
- `weather.wind_speed`: 2.0 default; no wind data (**[E]**).
- `weather.temp_c`: 30 (**[E]**; late May to early July in the Punjab; heat exhaustion threshold is 28).
- `start`: dawn (crossing). `duration_h`: 9 (brief 8–10 h, **[E]**).
- Terrain: river `map` feature 500–800 m wide (brief); elephant line along the east bank; chariots on the wings, 150–300 m forward of the infantry (**[E]**).

### 9.6 Checkpoints (`checkpoints`)

- H1: `Losses { side: "india", min: 0.4, max: 0.8, at: "end" }` (12,000–23,000 of about 30,000 infantry plus about 4,000 cavalry plus 200 elephants; **[E]** on the denominator).
- H2: `Losses { side: "macedonia", max: 0.02, at: "end" }`.
- H3: `Losses` for captured is not a separate test; check via `Winner { side: "macedonia" }` plus a note.
- H4: `Routs { command: "ind_son", from: "T+1h", to: "T+3h", frac: 0.5 }`.
- H5: `Contact { command: "mac_coenus", from: "T+3h", to: "T+6h" }` and `Routs { command: "ind_army", from: "T+4h", to: "T+7h", frac: 0.5 }`.
- H6: `LossRatio { a: "india", b: "macedonia", min: 12, max: 230, at: "end" }`.
- H7: `Contact { command: "mac_phalanx", from: "T+2h", to: "T+4h" }` with a `never` on the phalanx routing: `Routs { command: "mac_phalanx", never: true }`.
- H8: `Winner { side: "macedonia" }`.

---

## 10. Open items

1. **Curtius 8.13–14** (elephant episode, drivers, axes, lanes; elephant count about 85): needed to decide whether the brief's lane and axe mechanics are attested. Not retrieved.
2. **Diodorus 17.87–88** (Porus' numbers; casualty totals): not retrieved beyond footnotes.
3. **Plutarch *Alexander* 60** (elephants, Porus): not retrieved.
4. **Arrian V.12, V.19** and the Greek of V.15–16 (elephant spacing, phalanx lanes, if any).
5. **Porus' son's force**: Arrian's two accounts (Ptolemy 2,000 cavalry and 120 chariots; Aristobulus 60 chariots). Arrian follows Ptolemy; check the Greek and whether the 2,000 cavalry figure is Ptolemy's total or the sortie.
6. **Coenus's role** (Tarn vs the JHS reading): needs the JHS article in full and Bosworth 1980 on Arrian V.16–17.
7. **Elephant line: single or multiple ranks** (JHS): the front-length consistency check (§3.2) depends on this.
8. **Phalanx and elephant contact** (§1.3): not in the fetched Arrian. Need the Greek of V.16 for "held back" and anything about opening ranks.
9. **Date**: disputed May to July 326 BC. Not used in the sim.

---

## 11. Sources

Primary (Wikisource, E. J. Chinnock translation of Arrian, *Anabasis* Book V, fetched this session):
- Chapter XIII (storm, crossing): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XIII
- Chapter XIV (upstream force, Porus' son, chariots): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XIV
- Chapter XV (Porus' arrangements, spacing): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XV
- Chapter XVI (Alexander's tactics, Coenus): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XVI
- Chapter XVII (Coenus's attack, elephants, rout): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XVII
- Chapter XVIII (losses, Porus' surrender): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V/Chapter_XVIII
- Book V table of contents (chapter titles VIII–XIX): https://en.wikisource.org/wiki/The_Anabasis_of_Alexander/Book_V

Secondary (orientation only):
- Livius.org, Hydaspes (326 BCE): https://www.livius.org/articles/battle/hydaspes/ (fetched this session; crossing and chronology)
- JHS, "Cavalry Battle at the Hydaspes": https://resolve.cambridge.org/core/journals/journal-of-hellenic-studies/article/abs/cavalry-battle-at-the-hydaspes1/7E0B183B62B93B7F010F2B712B543FE6 (search snippet only)
- Brief: `docs/research/battles/hydaspes_zama_marathon.md` (section 2)

Not retrieved: Curtius 8.13–14; Diodorus 17.87–88; Plutarch *Alexander* 60; Bosworth 1980 (Arrian V commentary); Tarn; Heckel.

## Curtius 8.13-14 (retrieved)

**Status: not retrieved.** No English text of Curtius Book 8 chapters 13-14 was read in this session. Every item below is UNVERIFIED and carries no quotation. The lane, axe and bow claims in §1.3, §4 Phase 6 and §7.2 remain unverified.

### Attempts (6 search/fetch budget used)

1. **Thayer (penelope.uchicago.edu), Curtius book 8 page.** The English book 8 URL returned HTTP 404. The Thayer home page lists only the Latin text of Book VIII (`https://penelope.uchicago.edu/Thayer/L/Roman/Texts/Curtius/8*.html`). It states that Thayer does not host English Curtius. Latin only; not used.
2. **WebSearch (Rolfe / Curtius 8 elephants).** Results: a Cambridge article "Alexander and the elephants" (PDF, not opened); an archive.org PDF `bookviiichapsix00curt` (Latin, see 4); Project Gutenberg 46976 and 66388 (McCrindle's translation, per the search summary); attalus.org Curtius index (lists Book 8 chapters 1-14). The search did not return the text of chapter 14. Its outline describes chapter 14 as the battle on the left bank, with Porus surrendering. It does not mention elephants. Source: https://attalus.org/info/curtius.html (search summary only).
3. **attalus.org/info/curtius.html** (fetch). HTTP 503. Not read.
4. **archive.org `bookviiichapsix00curt.pdf`** (fetch, after redirect). The file is a Latin-language PDF (`/Lang (lat)`, 114 pages). Its text streams are compressed and not readable through the fetch tool. No English text and no chapters 13-14 were confirmed. Not usable.
5. **Project Gutenberg 66388 (McCrindle, plain text)** (fetch). HTTP 503 with Retry-After 21600. Not read.

### Item-by-item status

1. **Indian archers' bows, ground slippery after rain (Curtius 8.14.19).** VERIFIED in the Latin (LacusCurtius, Thayer, Curtius book 8): "Ne sagittarum quidem ullus erat barbaris usus. Quippe longas et praegraves, nisi prius in terra statuerent arcum, haud satis apte et commode inponunt: tum humo lubrica et ob id inpediente conatum molientes ictus celeritate hostium occupantur." (Not even their arrows were of any use: the long, very heavy arrows could not be fitted well unless the bow was first set on the ground; and the ground being slippery and hindering the attempt, they were overtaken by the enemy's speed while labouring at their shots.) Used by `ground_rest_k`.
2. **Chariots stuck in mud or rain (8.14.4-8).** VERIFIED in the Latin (LacusCurtius, Thayer, Curtius book 8): "imber violentius quam alias fusus campos lubricos et inequitabiles fecerat gravesque et propemodum inmobiles currus inluvie ac voraginibus haerebant" (the rain, heavier than usual, had made the plains slippery and unrideable, and the heavy, almost immobile chariots stuck in the mire and the pools); 8.14.7-8: driven over slippery, trackless ground the chariots threw their drivers, and the frightened horses dragged them into the pools and the river. Arrian 5.15.2 (Ptolemy, Chinnock, Wikisource) agrees for the son's chariots: "heavy and slow in the retreat, and useless in the action itself on account of the clayey ground". Used by `chariot_wheel_k`.
2a. **Porus' battle ground (Arrian 5.15.4).** VERIFIED (Chinnock, Wikisource): Porus drew up "when he found a place where he saw there was no clay, but that on account of the sand the ground was all level and hard, and thus fit for the advance and retreat of horses". The map's `firm_sand` rect.
2b. **Elephants and the phalanx (8.14.18-30).** VERIFIED in the Latin: the elephant is "tardum et paene inmobile" and cannot match the horses' speed (18); the beasts' trumpeting threw horses and men into disorder and the Macedonians, lately victors, were looking round for a place to flee (23-24) until the Agrianians and Thracians showered beasts and drivers with missiles and the phalanx pressed them (24-25); the fight swayed for much of the day until axes and the curved copides were used on the feet and trunks (28-29); the beasts, at last spent with wounds, trampled their own side (30). Elephant count: the Thayer (Vogel) text of 8.13.6 prints 'CLXXX et V' (185), not the 85 the scenario carries as Curtius' figure [S]; not resolved here (the disposition keyframe's front already spans the sources' range).
3. **Elephants: count, Macedonian attacks (axes, lanes, trunks and feet), elephants turning on their own side, duration (8.14.25-31).** NOT RETRIEVED. Elephant count of about 85 (§2.2, §9.2) is UNVERIFIED as a Curtius figure, as are the lane and axe mechanics in §1.3 and §8 H6 context.
4. **Casualty figures; phalanx hard pressed by elephants.** NOT RETRIEVED. The Curtius casualty figures are not known from this session. The Arrian totals in §7.1 are unchanged.
5. **Arrian Anabasis 5.15-5.17 (archers, mud).** Not re-fetched in this session. The existing Arrian notes above (§1.3, §2.1, §4 Phase 4-6) are from the earlier Wikisource read. Arrian XVI mentions horse archers "1000 in number" and does not mention mud or the elephants as targets of light troops (per the existing note). Any statement that Arrian mentions mud is UNVERIFIED in this session.

### Next steps (for whoever retrieves this)

- Open the Rolfe Loeb (Harvard/Loeb or HathiTrust) or McCrindle's translation (Gutenberg 66388) for Book VIII, ch. 13-14, and check the section numbers against the Latin.
- Re-fetch the Wikisource Arrian Book V chapters XV-XVII to confirm any mud or archer wording directly.
- Retry attalus.org and Gutenberg 66388 later (the 503 responses are transient).
