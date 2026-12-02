# Conduct Research: Zama (October 202 BC)

Purpose: a per-contingent, per-phase conduct reference for reproducing Zama in the battle simulator, with tolerance bands for validation. Companion to `docs/research/battles/hydaspes_zama_marathon.md` (Section 3, timeline overview). Where this file and that file disagree, this file records what the primary text supports and flags the change.

Confidence tags: [H] stated in a primary text read this session; [M] secondary or inference from a primary text; [L] contested or design estimate. "Design" marks a number chosen for the sim, not found in a source.

---

## 0. Source status and what was actually read

| Source | Read this session? | Notes |
|---|---|---|
| Polybius 15.9-15 (Thayer/LacusCurtius, `penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html`) | Yes, two fetches | Translation not identified. The page's section numbering is used. Army totals in 15.9-11 were NOT found on the page; they were not confirmed. |
| Livy 30.29-35 (Canon Roberts 1905, Wikisource `From_the_Founding_of_the_City/Book_30`) | Yes, 30.33 (arrangement and lanes) and 30.33-35 (elephants, rear attack, casualties) | Fetched as a summary by the tool; quotes marked as such. |
| Sabin, "The Face of Roman Battle", *JRS* 90 (2000), pp. 4-5 | Yes, cited only for Polybius 15.14 casualties | Sabin does not discuss Zama's mechanics in the pages read. |
| Lazenby (1998), Goldsworthy (2006), Carey (2007), Bagnall (1999), Taylor (2019), Bahmanyar (2016), Hoyos (2015), Miles (2011) | No | Named by the overview doc. Only secondary web summaries were read (History Hit, Britannica, Wikipedia mirror). Scholarly positions below are cited from the overview doc and marked [M] or [L]. |
| Appian, *Libyca* | No | Overview doc says 50,000 Carthaginians and 34,500 Romans; not used. |

Attempts that failed: a Perseus Livy 30 path returned 404. Gutenberg and Livius.org were not usable for Livy 30 in this session.

---

## 1. Sources: where they agree and where they conflict

| Quantity | Polybius 15 | Livy 30 | Other / modern | Sim band |
|---|---|---|---|---|
| Elephants | "over eighty" [H, 15.11.1] | "eighty altogether" [H, 30.33] | Carey: 80 [M] | 80 |
| Carthaginian mercenaries (first line) | "about twelve thousand" (Ligurians, Celts, Balearics, Moors) [H, 15.11.1-2] | — | — | ~12,000 |
| Carthaginian native Libyans and Carthaginians (second line) | Count not on the page read [—] | — | Overview doc: ~12,000 [M, unverified] | ~10,000-12,000 (design) |
| Carthaginian veterans from Italy (third line) | Count not on the page read; placed "more than a stade" behind [H, 15.11.2] | — | Overview doc: 12,000-20,000 [M, unverified] | 12,000-20,000 (design) |
| Carthaginian cavalry | Numidians on the left, Carthaginian horse on the right; count not on the page read [H, 15.11.3] | — | Overview doc: ~4,000 [M, unverified] | ~4,000 |
| Roman infantry | Count not on the page read | — | Overview doc: ~29,000 [M, unverified] | ~25,000-30,000 (design) |
| Roman cavalry | Laelius: Italian horse on the left; Masinissa: Numidians on the right [H, 15.9.8] | Same [H, 30.33] | Overview doc: ~6,100 including Masinissa's ~4,000 [M] | ~6,000 |
| Masinissa's numbers | "six thousand foot" and "four thousand horse" (Polybius 5.12-13, cited in the fetch summary of 15, not checked directly) [L] | — | — | ~4,000 horse |
| Carthaginian dead | 20,000 killed [H, 15.14.9] | "above 20,000... of the Carthaginians and their allies perished" [H, 30.35] | Carey/Goldsworthy 15,000-20,000 [M] | 15,000-20,000 |
| Carthaginian captured | "nearly the same number of prisoners" [H, 15.14.9] | "almost as many... prisoners" [H, 30.35] | Overview doc: 10,000-20,000 [M] | 15,000-20,000 |
| Roman dead | "more than fifteen hundred" [H, 15.14.9] | "The victors lost 1500 men" [H, 30.35] | Overview doc: 1,000-2,000 [M] | 1,000-2,000 |
| Captured standards | — | 132 standards [H, 30.35] | — | — |
| Elephants captured | No count; some escaped through the Roman gaps and others fled [H, 15.12.4] | 11 elephants captured [H, 30.35] | Carey: at least 11 survived and were captured [M] | 11 captured |

Conflicts to flag:
- **Laelius and Masinissa sides.** The overview doc puts Masinissa on the Roman left and Laelius on the right. Polybius 15.9.8 and Livy 30.33 both put Laelius on the left (Italian horse) and Masinissa on the right (Numidians). The overview is wrong on this point.
- **Principes behind the hastati.** Secondary sources describe an offset pattern in which the principes stand behind the gaps, so that lanes run through all three lines (romanarmytalk, historyrise, weaponsandwarfare summaries). The Polybius 15.9.7 text read here says the principes stood behind the hastati, not aligned with the gaps, "owing to the large number of the enemy's elephants". Livy 30.33 says the cohorts were spaced to let elephants through, with the triarii closing the rear. The offset-lane reading is therefore [L] until 15.9.7 is checked in the Greek.
- **Did the third line fight?** The overview doc says Hannibal did not commit the veterans. Polybius 15.12.7 says the veterans "remained in their original position" while the others advanced, but 15.14.5-6 says the contest was "for long doubtful" until the cavalry struck. The Polybius text implies the veterans did close with the Romans. Livy 30.34 says the auxiliaries fell back onto the second line, which did not support them. Whether the veterans were committed is therefore [M, disputed]. The sim should make it an option (V-Z6).
- **Casualty totals.** Polybius and Livy both give about 20,000 Carthaginian dead and about 20,000 prisoners. If the force was ~40,000, this would leave almost none of the army alive, which conflicts with the veterans' survival in the Polybius narrative. Either the army was larger than the overview's 36,000-40,000, or the "prisoners" count includes units that surrendered from the third line. Flag as [L]. Do not hard-code both numbers as a single fraction.
- **Army totals.** The Polybius 15.9-11 text read here gives no Carthaginian or Roman totals. The overview doc's 36,000 infantry plus 4,000 cavalry for Carthage and 29,000 plus 6,100 for Rome are therefore unverified here.
- **Stade and third-line distance.** Polybius 15.11.2 says "more than a stade". The Attic-type stade used here is about 185 m, so the third line is roughly 185 m or more behind. The overview's ~200 m is consistent.

---

## 2. Order of battle (per contingent, with leader)

Clock times are absent from every ancient source. All times below are sim phases relative to first contact, or design estimates labelled as such.

### 2.1 Roman army (Scipio)

Deployment in line, from the front (Polybius 15.9; Livy 30.33 [H]):
1. **Velites**, filling the intervals of the first maniples. Their task is to open the action and, if pressed by the elephants, retire through straight passages to the rear or along the intervals to the flanks (Polybius 15.9.9-10 [H]; Livy 30.33 [H]: velites "stationed at the head of the lanes").
2. **Hastati** (first legionary line), with intervals between maniples wide enough for elephants to pass (Polybius 15.9.7 [H]; Livy 30.33: "a considerable interval between the maniples" [H]).
3. **Principes** (second legionary line) behind the hastati. Position relative to the gaps: [L] (see Section 1).
4. **Triarii** (third line) at the rear, closing the order (Livy 30.33 [H]; Polybius 15.9.8 [H]).
5. **Left wing**: Laelius with the Italian horse (Polybius 15.9.8; Livy 30.33) [H].
6. **Right wing**: Masinissa with the Numidians (Polybius 15.9.8; Livy 30.33) [H].

| Contingent | Leader | Strength (design) | Equipment | Formation | Notes |
|---|---|---|---|---|---|
| Velites | none specific | ~1,500-3,000 (design) | Javelins, light shield, light helmet | Loose, in the intervals of the first line | First to engage; fall back through the lanes (Polybius 15.9.9-10; Livy 30.33) |
| Hastati | legates, anonymous (design skill 0.5) | ~5,000-6,000 (design) | Scutum, gladius, pila, mail or bronze helmet | Manipular, with intervals | Front line; engage the mercenaries (Polybius 15.13 [H]) |
| Principes | legates, anonymous | ~5,000-6,000 (design) | As hastati | Manipular, behind the hastati | Second legionary line; fight after the first is pushed back (Polybius 15.14 [M]) |
| Triarii | anonymous | ~3,000 (design) | As hastati, with the heavier spear (hasta) | Manipular, at the rear | Held as third line (Polybius 15.9.8) |
| Italian horse (left) | Laelius | ~1,500 (design; Polybius and Livy give no count in the text read [M]) | Mail, lance, sword | Mounted line | Charges the Carthaginian horse on the right; forces headlong flight (Polybius 15.12.5-6 [H]); returns to the rear (15.14.7-8 [H]) |
| Numidians (right) | Masinissa | ~4,000 horse (Polybius 5.12-13 cited in the fetch summary [L]) | Javelins, light gear | Loose, mounted | Routs the Numidian allies on the Carthaginian left; the elephants turn on his own side (Polybius 15.12.1-2 [H]); pursues, then returns to the rear (15.14.7-8 [H]) |

Roman formation as a sim target:
- A three-line manipular legion with intervals between maniples, and velites in the intervals (Polybius 15.9; Livy 30.33 [H]).
- The intervals are the lanes. Their width is not given in any source read. Design: 8-15 m, enough for an elephant to pass without touching the maniples.
- The Roman line is slow: "both phalanxes slowly and in imposing array advanced on each other" (Polybius 15.12.7 [H]).

### 2.2 Carthaginian army (Hannibal)

Deployment from the front (Polybius 15.11 [H]; Livy 30.33 [H]):
1. **Elephants**, over 80, in front of the whole army (Polybius 15.11.1; Livy 30.33 "eighty altogether") [H].
2. **Mercenaries**, about 12,000: Ligurians, Celts, Balearic slingers and Moorish light troops (Polybius 15.11.1-2 [H]).
3. **Native Libyans and Carthaginians** (second line) (Polybius 15.11.2 [H]).
4. **Veterans from Italy** (third line), placed more than a stade behind the second line (Polybius 15.11.2 [H]).
5. **Left wing**: Numidian allied horse (Polybius 15.11.3 [H]).
6. **Right wing**: Carthaginian horse (Polybius 15.11.3 [H]).

| Contingent | Leader | Strength (design) | Equipment | Formation | Notes |
|---|---|---|---|---|---|
| Elephants | mahouts, no named leader | 80 (Polybius, Livy) | Mahouts with goads; no armour or tusk weapons in the sources | Single line in front of the army | Driven at the Roman line on Hannibal's order (Polybius 15.12.1 [H]) |
| Balearic slingers and light troops (within the mercenaries) | none specific | part of ~12,000 (design: 2,000-3,000) | Slings, javelins | Loose | Skirmish against the velites (design; not stated) |
| Gauls and Ligurians (mercenaries) | mercenary commander, anonymous | ~6,000 (design) | Long sword, shield, little armour | Dense foot | First line against the hastati (Polybius 15.13 [H]) |
| Native Libyans and Carthaginians (second line) | anonymous | ~10,000-12,000 (design) | Shield, spear, sword | Dense foot | Refuse to let the mercenary survivors through; forced onto the wings (Polybius 13.3-4 and 13.9-10 as summarised [H]) |
| Veterans from Italy (third line) | Hannibal's subordinate, unnamed | 12,000-20,000 (overview doc; unverified) | Mixed, mostly Bruttians and Africans; Iberians and Gauls per the overview [M] | Dense foot | Held at the rear; Polybius 15.12.7 and 15.14.5-6 describe the phalanxes closing [H] |
| Numidian allies (left) | anonymous | ~4,000 (design) | Javelins, light | Loose | Routed by Masinissa after the elephants turn onto them (Polybius 15.12.1-2 [H]) |
| Carthaginian horse (right) | anonymous | ~3,000 (design) | Lance, sword | Mounted line | Broken by Laelius (Polybius 15.12.5-6 [H]) |

Carthaginian formation as a sim target:
- Elephants in front, mercenaries behind them, then the second line, then the veterans, with the veterans about 185 m or more behind the second line (Polybius 15.11 [H]).
- Cavalry on the wings, Numidians on the Carthaginian left, Carthaginian horse on the right (Polybius 15.11.3 [H]).

### 2.3 Troop condition (both sides)
- **Romans:** Experienced, well drilled under Scipio, with a recent victory in Spain (Ilipa). The army is fresh at the start (design rest 0.8). The legions are the best-trained part of either army (design experience 0.8). Allies and velites are design experience 0.6.
- **Carthaginians:** Mixed. The mercenaries are low quality (design experience 0.3, motivation -0.2). *Superseded for motivation (docs/research/audit/motivation_sources_report.md): no source makes the mercenaries unwilling at the start (Polybius 15.13.1 'courage and skill'; Livy 30.33.8-9 pay, booty, the Gauls' hatred of Rome, the Ligurians' hope of Italy; Appian Pun. 44 'a doubtful battle'); Ligurians and Celts 0.05 and Balearic slingers 0.1, the values of the same peoples in Hannibal's line at Cannae.* The second line is mixed citizens and Libyans (design experience 0.5, motivation 0.2). The veterans from Italy are high experience (design 0.9) and high motivation for defence of home soil (design 0.4). The Numidian horse on the left had earlier been lost to Masinissa's switch to Rome in 206 BC (overview doc [M]); design experience 0.6.
- ~~Neither army is tired at the start. Design rest 0.7 (Carthage) and 0.8 (Rome).~~ Superseded (circ_zama_report.md): the Carthaginians came to the field short of water, food and sleep. Polybius 15.6.2 [V] (Paton, LacusCurtius): Hannibal camped on a hill "rather too far away from water, and indeed his men suffered considerable hardship owing to this", while Scipio's camp had "water within the throw of a javelin" (15.5.14 [V]). Appian Pun. 40 [V] (livius.org): cut off "in the midst of a plain without water", the army "was engaged all night digging wells ... and so they passed the night without food, without care for their bodies, and some of them without removing their arms"; Scipio attacked at daylight "while they were exhausted with marching, with want of sleep, and want of water". Carthaginian rest 0.3 (the value for the hungry, sleepless English at Agincourt and British at Cowpens); Roman rest 0.8 unchanged.
- Elephants: Hannibal "had hastily collected that large number of elephants" (Polybius 15.16.2 [V]); eighty, "a larger number than he had ever brought into action before" (Livy 30.33.4 [V]). Experience 0 (was design 0.4).
- Veterans of Italy: Polybius 15.14.6 [V] "nearly equal in numbers as well as in spirit and bravery" to the Romans; Appian Pun. 40 [V] the Italians "in whom he placed the greatest confidence, since they had the most to apprehend from defeat"; Livy 30.33.6 [V] against them: "mainly Bruttians who had followed him from Italy more from the compulsion of necessity than of their own free will". Sources conflict; motivation 0.4 unchanged.

### 2.4 Leaders (personality as a sim input)
- **Hannibal** (centre, Carthaginian army): skill very high (0.9); initiative moderate (0.5), because he holds the third line rather than committing it (Polybius 15.12-14; Livy 30.34 [H]); caution moderate-high (0.6); charisma high (0.8); courage high (0.8). `leads_from_front`: not stated in the text read; leave false. [M]
- **Scipio** (Roman army): skill very high (0.9); initiative moderate (0.6); caution moderate (0.5); obedience high (0.7). He opens the lanes and sets the velites to work (Polybius 15.9; Livy 30.33 [H]); he recalls the legions to re-form, if the overview's reading holds [M]. `leads_from_front`: not stated [M]. Design `leads_from_front` false.
- **Laelius** (left, Italian horse): skill high (0.7); aggression high (0.8); obedience high (0.8). Breaks the Carthaginian horse and pursues (Polybius 15.12.5-6 [H]), then returns to the rear (Polybius 15.14.7-8; Livy 30.35 [H]).
- **Masinissa** (right, Numidians): aggression very high (0.95); initiative very high (0.9); obedience moderate (0.5); courage high (0.9); `leads_from_front` true [M]. Attacks the Carthaginian left as the elephants turn (Polybius 15.12.1-2 [H]); routs them and pursues, then returns to attack the rear (Polybius 15.14.7-8; Livy 30.33-35 [H]).
- **Mercenary commander, Veterans' commander, Numidian allied commander:** unnamed in the text read. Design as anonymous, skill 0.5.

---

## 3. Phase-by-phase conduct

Phase boundaries are the sim's checkpoints. Durations are design estimates unless marked. The overview doc gives Zama as "a morning to midday" [L]; no ancient source gives a clock time.

### Phase 0. Deployment (design: 30 min before contact)
- Both armies in line. Hannibal's elephants 80 in front of the mercenaries (Polybius 15.11.1; Livy 30.33 [H]).
- The Roman velites are in the intervals of the first line (Polybius 15.9.9-10 [H]).
- Scipio's line is wider than Hannibal's, per the overview doc (not verified here [L]).

### Phase 1. Elephant charge (design: 10-20 min)
- Hannibal orders the drivers forward. Trumpets and bugles sound (Polybius 15.12.1 [H]).
- Most elephants, mainly on the Carthaginian left, turn back on their own Numidian and Moorish cavalry (Polybius 15.12.1-2 [H]; Livy 30.33 [H]). Masinissa attacks at the same moment, and "the Carthaginian left wing was soon left exposed" (Polybius 15.12.2 [H]).
- Some elephants charge the velites in the intervals; the velites are killed or driven back (Polybius 15.12.3 [H]). Livy 30.33 says the velites "sprang back to the maniples", which opened a path for elephants [H].
- Elephants that pass through the open lanes emerge behind the Roman army. Polybius says some "escaped through gaps in the Roman line that Scipio had provided", so the Romans took no injury there (15.12.4 [H]). Others fled to the right, where cavalry javelins drove them off the field (15.12.4 [H]).
- Livy 30.33: the elephants that passed through the Roman lines were driven out to the Carthaginian side, where they disrupted the cavalry covering the right flank [H].
- Sim consequence: elephant fear reverses onto their own cavalry (left) and elephants that pass the lines do damage to the rear of the Carthaginian right. Velites are the principal friendly loss in this phase.

### Phase 2. Cavalry phase (design: 15-40 min after first contact)
- Laelius charges the Carthaginian horse on the Roman left and forces "headlong flight" (Polybius 15.12.5-6 [H]).
- Masinissa presses the pursuit on the right, routing the Numidian allies on the Carthaginian left (Polybius 15.12.5-6; Livy 30.34 [H]).
- Both cavalry are off the field by about 40 min (overview doc V-Z4, design [M]).
- The Roman cavalry does not return yet. Pursuit takes them away from the infantry fight (Polybius 15.12.6; 15.14 [M]).

### Phase 3. First infantry contact: hastati against mercenaries (design: 20-60 min)
- The mercenaries (Gauls, Ligurians, Balearics, Moors) are the first Carthaginian line (Polybius 15.11.1-2 [H]).
- The hastati engage and the mercenaries are pushed back (Polybius 15.13 [H]; overview doc [M]).
- When mercenary survivors retreat toward the second line, the Libyans and Carthaginians do not let them through: "the front ranks levelled spears to keep them out" and they were forced toward the wings (Polybius 13.3-4 and 13.9-10, as summarised [H]).
- Livy 30.34: the auxiliaries fell back onto the second line, which did not support them, and they broke and fled [H, as summarised].

### Phase 4. Second line and the long contest (design: 60-120 min)
- The principes meet the second line (Polybius 15.14 [M]). The contest is "for long doubtful" (Polybius 15.14.5-6 as read [H]).
- The phalanxes "slowly and in imposing array" advance on each other (Polybius 15.12.7 [H]).
- The veterans from Italy "remained in their original position" while the others advanced (Polybius 15.12.7 [H]). Whether they engage: see Section 1.
- Sim consequence: the infantry fight stalls. The sim should hold the third line in reserve until the cavalry return (or until the second line is weakened), with an option to commit it (V-Z6).

### Phase 5. Cavalry return and rear attack (design: 120-150 min after first contact)
- Masinissa and Laelius return from the pursuit and attack Hannibal's army from the rear. "Most of its men were cut down in their ranks, and few escaped across the level ground" (Polybius 15.14.7-8 as read [H]).
- Livy 30.35: Laelius and Masinissa "returned from the pursuit at the right moment and attacked the enemy in the rear" [H].
- The Carthaginian second line and veterans, fixed to the front, cannot respond (overview doc [M]).

### Phase 6. Collapse and rout (design: 150-180 min)
- Carthaginian front dissolves; survivors flee. Roman pursuit (Polybius 15.14 [H]; Livy 30.35 [H]).
- 11 elephants captured (Livy 30.35 [H]); 132 standards captured (Livy 30.35 [H]).

---

## 4. Casualties by phase and cause

Polybius and Livy give totals only. The distribution across phases is a design estimate, tied to the narrative order.

| Phase | Roman dead (design) | Carthaginian dead (design) | Carthaginian captured (design) | Cause |
|---|---|---|---|---|
| 1 Elephant charge | 100-300 (velites, a few hastati) | small | 0 | Elephants, velites in the lanes (Polybius 15.12.3 [H]) |
| 2 Cavalry | ~50 | ~1,000-2,000 (horse, Numidian allies) | ~1,000 | Melee, pursuit (design) |
| 3 Hastati vs mercenaries | ~400-600 | ~4,000-6,000 (mercenaries) | ~2,000 (surrender) | Melee (design) |
| 4 Long contest | ~400-700 | ~2,000-4,000 (second line) | few thousand | Melee (design) |
| 5-6 Rear attack and rout | ~100-300 | ~10,000+ | ~10,000+ | Melee and rout, cavalry from the rear (Polybius 15.14.7-9 [H]) |
| Total | 1,500 [H] | 20,000 [H] | ~20,000 [H] | — |

Key ratio: Carthaginian dead to Roman dead is about 13:1 (20,000 to 1,500 [H]). Overview doc V-Z1 and V-Z2 bands cover this.

Killing-rate implication (derived, design): 20,000 Carthaginian dead in roughly 1-2 hours after the rear attack gives 10,000-20,000 per hour. The rear attack must be sudden (cavalry returns from the flank) and the Carthaginian front must not be able to face about.

---

## 5. Per-phase checkpoints for the simulation

Grade A (must) items are the outcome. Grade B (should) items are phase timing. Tolerances are ranges.

| ID | Phase | Checkpoint | Tolerance | Grade | Source |
|---|---|---|---|---|---|
| ZM-1 | 1 | Elephant charge begins and is over within 20 min | Charge starts 0-10 min after first contact; elephants out of the front within 20 min | B | Overview doc V-Z3 (design) |
| ZM-2 | 1 | At least 50% of elephants killed, captured or off the field within 30 min | 40 or more of 80 | B | Overview doc V-Z3; Polybius 15.12 |
| ZM-3 | 1 | Some elephants turn onto Carthaginian Numidians (left) | At least one elephant panic event with Carthaginian casualties from their own side | B | Polybius 15.12.1-2; Livy 30.33 |
| ZM-4 | 1 | Velites are the main friendly casualty of the elephant phase | Velites losses above hastati losses in the first 30 min | C | Polybius 15.12.3 |
| ZM-5 | 2 | Carthaginian cavalry (both wings) removed from the field | Removed within 40 min of first contact | B | Overview doc V-Z4; Polybius 15.12.5-6 |
| ZM-6 | 3 | Hastati push the mercenaries back | Mercenaries break or retreat within 20-60 min of hastati contact | B | Polybius 15.13 |
| ZM-7 | 3 | Second line refuses to let mercenaries through | Mercenary survivors forced to the wings, not through the second line | B | Polybius 13.3-4, 13.9-10 |
| ZM-8 | 4 | Infantry contest stalls before the cavalry return | Front stalls 60-120 min after first contact | B | Polybius 15.14.5-6; overview doc |
| ZM-9 | 5 | Cavalry rear attack | 120-150 min after first contact | B | Overview doc V-Z5 (design); Polybius 15.14.7-8 |
| ZM-10 | 5-6 | Carthaginian front collapses after the rear attack | Within 30 min of the rear attack | B | Overview doc V-Z5; Polybius 15.14.8-9 |
| ZM-11 | 4 | Third line committed or held per sim option | Outcome flips at the margin only, i.e. committing the veterans does not reverse the battle | B | Overview doc V-Z6 (design) |
| ZM-12 | outcome | Carthaginian dead | 15,000-20,000 (absolute) | A | Polybius 15.14.9; Livy 30.35 |
| ZM-13 | outcome | Carthaginian captured | 15,000-20,000 | A | Polybius 15.14.9; Livy 30.35 |
| ZM-14 | outcome | Roman dead | 1,000-2,000 | A | Polybius 15.14.9; Livy 30.35 |
| ZM-15 | outcome | Carthaginian to Roman dead ratio | 8-20 | A | Derived from ZM-12 and ZM-14 |
| ZM-16 | outcome | Carthaginian army breaks | Army-break event within the final phase | A | Polybius 15.14 |
| ZM-17 | outcome | Elephants captured | 11 | C | Livy 30.35 |

---

## 6. Simulation parameters (mapped to `crates/sim/src/scenario.rs`)

Unit type ids from `crates/sim/data/ancient.json` and `common.json`: `velites`, `roman_legionary`, `roman_triarius`, `roman_cav`, `numidian_cav`, `carthaginian_heavy_cav`, `african_elephant`, `gallic_warrior`, `iberian_scutarius`, `libyan_heavy`, `balearic_slinger`. Formations from `common.json`: `manipular`, `elephant_line`, `open_order`, `skirmish`, `cav_line`, `cav_loose`, `line3`.

Note: there is no `hastati` or `principes` unit type. Use `roman_legionary` for both lines, with separate command ids (`rom_hastati`, `rom_principes`) so the script can address each. Use `roman_triarius` for the triarii. The Italian veterans have no dedicated type; use `gallic_warrior` or `libyan_heavy` for the mixed veterans [M]; flag this as a library gap.

### 6.1 Sides
- `side` Romans: `retreat_bearing` roughly east of Zama toward the coast (design; verify against the map). `army_break`: 0.45 default. The Carthaginian army should be allowed to break after the rear attack (ZM-16).
- `side` Carthaginians: `retreat_bearing` opposite. `army_break` 0.45.
- Doctrine: Romans `attack_style: "shock"` for legions, `skirmish` for velites (see `OrderSpec.style`). Masinissa: `pursuit: "free"`; Laelius: `pursuit: "limited"` then return (script handles the return). Carthaginian horse: `pursuit: "limited"`; Numidian allies: `pursuit: "free"`.

### 6.2 Commands and leaders
`CommandSpec` tree (echelon: `army` root; `wing` for cavalry; `corps` for each infantry line; `brigade` for mercenaries, second line, veterans):

| Command id | Name | Leader (LeaderSpec) | Key fields |
|---|---|---|---|
| `rom_army` | Roman army | Scipio | skill 0.9, initiative 0.6, caution 0.5, charisma 0.8, obedience 0.7, courage 0.8 |
| `rom_velites` | Velites | none | `experience` 0.6, `doctrine.fire_range` 60-100 m (design) |
| `rom_hastati` | Hastati | anonymous legate | skill 0.5, courage 0.7; `experience` 0.8, `motivation` 0.2 |
| `rom_principes` | Principes | anonymous legate | as hastati |
| `rom_triarii` | Triarii | anonymous | `experience` 0.8, `rest` 0.8 |
| `rom_left_cav` | Italian horse | Laelius | skill 0.7, aggression 0.8, obedience 0.8, courage 0.7; `doctrine.pursuit: "free"` |
| `rom_right_cav` | Numidians | Masinissa | aggression 0.95, initiative 0.9, obedience 0.5, courage 0.9, `leads_from_front` true; `doctrine.pursuit: "free"` |
| `car_army` | Carthaginian army | Hannibal | skill 0.9, initiative 0.5, caution 0.6, charisma 0.8, courage 0.8 |
| `car_elephants` | Elephants | none | `experience` 0.5; no leader |
| `car_mercs` | Mercenaries | anonymous commander | skill 0.5, courage 0.6; `experience` 0.3, `motivation` -0.2 |
| `car_second` | Libyans and Carthaginians | anonymous | `experience` 0.5, `motivation` 0.2 |
| `car_veterans` | Veterans from Italy | Hannibal's subordinate (anonymous) | `experience` 0.9, `motivation` 0.4, `rest` 0.7 |
| `car_left_cav` | Numidian allies | anonymous | `experience` 0.6, `motivation` 0.0; `doctrine.pursuit: "free"` |
| `car_right_cav` | Carthaginian horse | anonymous | `experience` 0.6; `doctrine.pursuit: "limited"` |

### 6.3 Units (UnitGroupSpec)
- `african_elephant`, formation `elephant_line`, count 80 in a single line or two groups. `men` per element 1 (design). `facing` toward the Romans.
- `velites`, formation `open_order`, placed in the intervals of the hastati; `experience` 0.6.
- `roman_legionary`, formation `manipular`, `per_line` and `line_gap` for hastati and principes, one group per line; `experience` 0.8; `rest` 0.8.
- `roman_triarius`, formation `manipular`, `experience` 0.8.
- `roman_cav` (Laelius), `experience` 0.7.
- `numidian_cav` (Masinissa and the Carthaginian left allies), `experience` 0.9 (Romans) and 0.6 (Carthaginian allies).
- `carthaginian_heavy_cav`, `experience` 0.6.
- `balearic_slinger`, within the mercenary group, `experience` 0.5.
- `gallic_warrior`, mercenary group, `experience` 0.3, `motivation` -0.2; `libyan_heavy` for the second line, `experience` 0.5, `motivation` 0.2; veterans as `gallic_warrior` with `experience` 0.9 and `motivation` 0.4 [M; library gap noted above].

### 6.4 Orders and script (ScriptEntry / OrderSpec / Condition)
- `rom_velites` at t=0: `OrderKind::Skirmish` forward. `OrderKind::Withdraw` when `EnemyNear { command: "car_elephants", dist: 60 }`, retiring through the lanes (`retire_to` the rear of the hastati). Use `gap` for the lane width (design 8-15 m) in the hastati's `OrderSpec`.
- `rom_hastati` at t=0: `OrderKind::Attack`, `deploy: "lines"`, `lines: 3`, with `gap` and `line_gap` set to open the lanes. Engage `car_mercs`.
- `rom_principes` at t=0: `OrderKind::Hold` until `Engaged { command: "rom_hastati" }`, then `OrderKind::Attack`. Position directly behind the hastati for the default case; offset is an option (Section 1).
- `rom_triarii` at t=0: `OrderKind::Hold` as the reserve.
- `car_elephants` at t=0 (or `After { time: "06:10" }`): `OrderKind::Attack`, `style: "shock"`. Elephants do not pursue. Use `immediate: false` so the order arrives by courier from Hannibal (design lag 2-5 min).
- `rom_right_cav` (Masinissa) when the elephants are engaged, `OrderKind::Attack` on `car_left_cav`; `pursue: true`.
- `rom_left_cav` (Laelius) at t=0: `OrderKind::Attack` on `car_right_cav`; `pursue: true`. After `Routed { command: "car_right_cav", frac: 0.5 }`, `OrderKind::Attack` on the rear of `car_second` and `car_veterans`, with `via` routing around the Roman line (Polybius 15.14.7-8). Condition: `All[Routed{car_right_cav,0.5}, Engaged{car_second}]` or `After { time: "08:00" }`.
- `rom_right_cav` after the same condition: `OrderKind::Attack` on the rear of `car_second` (Polybius 15.14.7-8; Livy 30.35).
- `car_veterans`: `OrderKind::Hold` until `Engaged { command: "car_second" }` or `StrengthBelow { command: "car_second", frac: 0.5 }`, then `OrderKind::Attack`. The alternate scenario variant (V-Z6) uses `Hold` throughout to test non-commitment.
- `car_second`: `OrderKind::Hold`; refuses mercenary survivors. Implement with `Withdraw` for mercenary survivors only as a sim-side rule [M]; the Polybius text says the front ranks levelled spears to keep them out.

### 6.5 Zones and terrain
- Open plain: `terrain: "open"` over the whole field. The overview doc calls it open and flat; not confirmed in the text read.
- No obstacles. The lanes are the only structure, and they are formation gaps, not terrain.
- Weather: no rain; `ground_wet` 0.1; `wind_speed` 2 m/s (default). No significant wind effect in the sources.

### 6.6 Checkpoints (Checkpoint / CheckTest)
Translate Section 5:
- `Losses { side: "carthage", absolute: true, min: 15000, max: 20000 }` (ZM-12).
- `Losses { side: "carthage", min: 0.6, max: 1.0 }` (killed plus captured; ZM-13 combined) [L, see Section 1].
- `Losses { side: "romans", absolute: true, min: 1000, max: 2000 }` (ZM-14).
- `LossRatio { a: "carthage", b: "romans", min: 8.0, max: 20.0 }` (ZM-15).
- `Routs { command: "car_right_cav", to: "0:40" }` and `Routs { command: "car_left_cav", to: "0:40" }` (ZM-5).
- `Contact { command: "car_veterans", from: "1:00", to: "2:30" }` (ZM-8 and V-Z6; grade B; expect contact only in the commit variant).
- `ArmyBreaks { side: "carthage", from: "2:00", to: "3:30" }` (ZM-16).
- `LeaderKilled { command: "car_army", never: true }` (Hannibal survives; Polybius and Livy do not record his death) [H].
- `Winner { side: "romans" }`.

### 6.7 Assumptions to flag
- Sim `start` `"06:00"` with `duration_h` about 3 (overview doc estimate; Zama is "a morning to midday" [L]).
- Phase times above are sim-relative. No ancient source gives clock times.
- The lane width (8-15 m), the velites' fire range, and the Roman and Carthaginian unit counts are design estimates. The Polybius totals were not confirmed for this session.

---

## 7. Scholarly disagreements (for the sim team)

1. **Did Hannibal commit the veterans?** Overview doc: not committed; Goldsworthy and Bahmanyar argue blocked ground and corpses prevented it; Taylor argues Scipio cut short a prepared envelopment [M, cited from the overview doc; not read]. Polybius 15.12.7 and 15.14.5-6 imply the veterans closed with the Romans [H as text, M as interpretation]. The sim must offer both.
2. **Were the Roman lanes offset?** Secondary sources describe an offset pattern; Polybius 15.9.7 (as read) says the principes stood behind the hastati, not aligned with the gaps, because of the elephants [L].
3. **Laelius and Masinissa sides:** Polybius 15.9.8 and Livy 30.33 agree (Laelius left, Masinissa right) [H]. The overview doc disagrees [H as text].
4. **Army sizes:** Overview doc gives 36,000 plus 4,000 (Carthage) and 29,000 plus 6,100 (Rome). Appian gives 50,000 and 34,500. The Polybius totals were not confirmed in the text read [L].
5. **Casualty totals:** Polybius and Livy give ~20,000 Carthaginian dead and ~20,000 prisoners. If the army was ~40,000, this implies almost complete destruction, which conflicts with the veterans' survival [L]. Modern estimates (Lazenby, Carey, Goldsworthy as cited in the overview) are 15,000-20,000 dead [M].
6. **Elephant behaviour:** Polybius (some elephants through the gaps, some turned onto the Carthaginian left) and Livy (most turned onto their own left) agree on the reversal and differ on where the elephants went after they passed the lines [M].
7. **Livy's reliability:** The overview doc quotes Hoyos calling Livy's account "bizarrely at odds with Polybius" [M, secondary]. The sim should use Polybius as primary and Livy as corroboration.

---

## 8. Changes this file makes to `docs/research/battles/hydaspes_zama_marathon.md`

- Section 3.2: Laelius is on the Roman left and Masinissa on the right (Polybius 15.9.8; Livy 30.33). The overview currently reverses this.
- Section 3.4 item 8 and V-Z5: the third line was not clearly uncommitted. Polybius 15.14.5-6 implies the contest was "for long doubtful" and the veterans were engaged. Rephrase as disputed (see 7.1).
- Section 3.6: Polybius and Livy give ~20,000 Carthaginian dead and nearly as many prisoners, and 1,500 Roman dead. The overview's "Livy 15,000 captured" is not supported by Livy 30.35 as read. Livy's figure is "almost as many" as the dead.
- Section 3.6: Elephants captured: Livy 30.35 gives 11, which matches the overview. Polybius gives no count.
- Section 3.2: the 36,000 and 4,000 and 29,000 and 6,100 totals remain unverified.
- Section 3.5 and the elephant rear-panic entry: supported by Polybius 15.12.1-2 and Livy 30.33.
