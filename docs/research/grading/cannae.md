# Grading reference: Cannae (2 August 216 BC)

Companion to `scenarios/cannae.json` and `docs/research/conduct/cannae.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status for this file. Read this session:
- Polybius 3.107-117 via Thayer (`penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/3*.html`), two WebFetch passes (offset 0 and offset 180000). The tool returns a model summary with quotations, not the verbatim page. Cited passages: 3.107.2, 3.107.7, 3.110.2-4, 3.113.1, 3.116.5, 3.117.1.
- Livy 22.44-52 via Wikisource (`From_the_Founding_of_the_City/Book_22`), WebFetch at offset 100000. Also a summary. Cited passages: 22.44-45, 22.47, 22.49, 22.52.
- One web search for casualty cross-checks. It returned only secondary sites and did not confirm the Livy 22.49 prisoner split beyond the Wikisource read.

Not verified this session: Polybius 3.114 (Libyans held in reserve), 3.115 (Libyan wheel wording), 3.116 (Hasdrubal's charge on the rear). These are carried from the conduct doc and marked [M] where used.

---

## 1. Aims of each side

### Carthage (Hannibal)

- **Aim:** force a battle on ground that favoured his cavalry. Polybius 3.107.2: he judged it in his interest "to compel the enemy to fight by every means in his power" [H, WebFetch summary of 3.107.2]. Livy 22.44: Hannibal hoped the consuls would fight on ground suited to his cavalry, the arm in which he had been "invincible" [H, WebFetch summary of 22.44].
- **Design of the aim:** a convex Gallic and Iberian centre that gives way, with Libyan blocks held back to wheel onto the flanks, and cavalry on both wings. Polybius 3.113.1 gives the crescent ("so as to produce a crescent-shaped formation") [H]. The Libyan reserve and wheel are carried from the conduct doc (Polybius 3.114-115) [M, not re-verified].
- **Willing to pay:** the Gallic centre, which bore the brunt of the Roman push. Polybius 3.117.1 puts Carthaginian dead at about 4,000 Celts, 1,500 Iberians and Africans, and 200 horse, about 5,700 in total [H]. Livy 22.52 gives about 8,000 [H]. Hannibal accepted losing most of his centre in exchange for enclosing the Roman army.

### Rome (consuls Aemilius Paullus and Terentius Varro, with the former consuls in the centre)

- **Senate's aim:** give battle. Polybius 3.107.7: the Senate "decided to give the enemy battle," but ordered Servilius to wait [H, WebFetch summary].
- **Paullus's aim:** fight on terms where the infantry decided it. Polybius 3.110.2: he opposed attacking on the flat, treeless ground "as they were superior in cavalry," and preferred to lure the enemy onto ground "where the battle would be decided rather by the infantry" [H]. Livy 22.44 (Paullus blames Varro's rashness) [H, summary].
- **Varro's aim:** attack at once. Polybius 3.110.3-4: he took "the contrary opinion, owing to his inexperience" and advanced "in spite of Aemilius's strong protests" [H, summary]. Livy 22.45: Varro gave the signal without consulting his colleague, and Paullus followed though he disapproved [H, summary].
- **Willing to pay:** Paullus accepted fighting on the ground Hannibal chose, but he was against it. Varro accepted the risk of a battle on open ground against superior cavalry. The consular command was split, and the sources blame the split. Livy's account is hostile to Varro [M, widely noted; not verified here].
- **Roman sizing and deepening:** Polybius 3.113.1: the maniples were placed "closer together than was formerly the usage and making the depth of each many times exceed its front" [H]. Who ordered the deepening is not settled [M], so the grading does not depend on it.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Both sides' aims are stated in both sources (Polybius 3.107.2, 3.110; Livy 22.44). Hannibal's win, the enclosure and the army's destruction are agreed by both Polybius and Livy. This is the most reliable thing to grade. |
| position | **2** | The sources give relative positions (the crescent, Hasdrubal behind the legions, the Libyans on the flanks) but no coordinates. The sim frame is derived (Section 3), so weight below objective. |
| event | **1** | No clock times in any ancient source. Event timing is a design estimate (conduct doc, Section 0 and Section 6.7). Sabin's "at least an hour" for the cavalry sequence is the only timing anchor, and it is [M]. |
| losses | **2** | Numbers conflict badly (Roman dead about 70,000 in Polybius vs 48,200 in Livy; captured about 10,000 vs 4,500). Bands are reliable; point values are not. Weight held at 2, not 3, for that reason. |
| leaders | **2** | Paullus killed (Polybius 3.116.5 "fell in the thick of the fight"; Livy 22.49) and Varro escapes with horse (Polybius 3.117.1: 70 horse; Livy 22.49: about 50) are both attested. Hannibal's survival is implicit rather than stated; the escape count is contested. |

Note: losses and leaders are weighted together against the sim's own strength, not the ancient totals (see Section 4).

**Ready-to-paste:**
```json
{"grading": {"objective": 3, "position": 2, "event": 1, "losses": 2, "leaders": 2, "note": "Both sources agree on Hannibal's enclosure and the destruction of the Roman army; positions are relative and clock times are design estimates, so event weight is lowest."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map is 6000 x 3600 m. Roman army sits around y 1290-1460; Carthaginian line at y 1840-2120 (`scenarios/cannae.json`, `oob`).
- Romans face +y (their `facing` is 180); Carthaginians face -y (`facing` 0). Retreat bearings are 0 for Rome and 180 for Carthage, so Roman rear is small y.
- x is east. The Aufidus is at x approximately 1590-1640 (`map.features`, the river). Roman right wing (`rom_cav_r`, `rom_inf_r`) is at x 1705-2456, the west, by the river. Roman left is at x 2687-3245 in the east.
- Carthaginian left (Hasdrubal, `car_cav_l`) is at x 2139-2379 facing the Roman right horse. Carthaginian right (Numidians, `car_cav_r`) is at x 3351-3711.
- `zones.rom_rear` is centred (2760, 1030), size 1900 x 500, so y 780-1280. This is the space behind the Roman line, and it is the target area for Hasdrubal's strike.

### Checkpoints

```json
{"id": "car_cav_l_wheel_rear", "grade": "B", "kind": "position", "command": "car_cav_l", "at": "07:50", "pos": [2860, 1000], "tol": 350, "desc": "Hasdrubal's horse, having broken the Roman right horse by the Aufidus, wheel behind the legions toward the allied horse. Polybius 3.116 (rear manoeuvre, per conduct doc reading) [M]; Sabin JRS 90 (2000) p. 4, 'at least an hour' from contact at about 06:50. Coordinates: inside zones.rom_rear, its centre-south part, derived from the frame above. Timing is a design window, not a source time."}
```

```json
{"id": "car_cav_l_rear_strike", "grade": "B", "kind": "position", "command": "car_cav_l", "at": "08:15", "pos": [2860, 1180], "tol": 300, "desc": "Hasdrubal's horse strike the Roman legions from the rear. Polybius 3.116 'charging the Roman legions in the rear' (per conduct doc) [M]; Livy 22.47 wings 'closed round them in the rear' [H, summary]. Coordinates come from the script's rear-strike target in cannae.json, so this checkpoint tests whether the sim reaches the stated target; it is not independent of the script. Time is mid-window of Sabin's 60-120 min after contact, design."}
```

```json
{"id": "car_lib_w_flank", "grade": "C", "kind": "position", "command": "car_lib_w", "at": "08:00", "pos": [2330, 1500], "tol": 250, "desc": "Libyan left wing (west, Roman right side) has wheeled to strike the flank of the Roman right-centre legions. Polybius 3.115 as read in conduct doc ('faced to the right ... charged their right flank') [M]; Livy 22.47 [H, summary]. No source gives coordinates; position inferred as the contact point with rom_inf_r and the boundary with rom_inf_c (x 2393), just south of the Roman front (y 1380). Grade C: direction supported, point not."}
```

```json
{"id": "car_cav_r_pursuit", "grade": "C", "kind": "position", "command": "car_cav_r", "at": "07:30", "pos": [3150, 1150], "tol": 400, "desc": "Numidian horse have broken the allied horse on the Roman left and are pursuing the fugitives north-east, behind the Roman left. Polybius 3.116-117 (pursuit of fugitives, per conduct doc) [M]. Position derived from the allied horse's line (x 3000-3245, y 1390) and the rom_rear zone. Only the direction is sourced."}
```

What is not checkpointed, and why: the Gallic crescent giving ground (Polybius 3.115). Sources give the direction ("gave way and fell back in order") but no distance, so no coordinate or tolerance can be defended. It belongs in the event checks, not position.

---

## 4. Prisoner and killed checks

### Starting strength (sum of count x men from `cannae.json`)

Roman and allied (`rom`):
- velites 8 x 750 = 6,000
- rom_cav_r 5 x 480 = 2,400
- rom_inf_r (13 + 13 + 6) x 520 = 16,640
- rom_inf_c (14 + 14 + 8) x 520 = 18,720
- rom_inf_l (13 + 13 + 6) x 520 = 16,640
- rom_cav_l 7 x 530 = 3,710
- **Total 64,110** (foot 58,000, horse 6,110)

Carthaginian (`car`):
- car_sling 8 x 400 = 3,200
- car_cav_l 12 x 500 = 6,000
- car_lib_w 10 x 480 = 4,800
- car_iber_w 10 x 450 = 4,500 and car_iber_e 10 x 450 = 4,500
- car_gaul_w 18 x 500 = 9,000 and car_gaul_e 18 x 500 = 9,000
- car_lib_e 10 x 480 = 4,800
- car_cav_r 7 x 500 = 3,500
- **Total 49,300**

Assumption: `count` is the number of elements and `men` is men per element, so the total is count x men. The result matches the ancient figures (Carthaginian about 50,000; Roman horse about 6,000).

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Roman killed | Livy 22.49 | 45,500 inf + 2,700 cav = 48,200 | 48,200 / 64,110 = **0.752** |
| Roman killed | Polybius 3.117.1 | "about 70,000" | 70,000 / 64,110 = 1.09 (exceeds the sim's total, not checkable) |
| Roman captured | Livy 22.49 | 3,000 inf + 1,500 cav = 4,500 | 4,500 / 64,110 = **0.070** |
| Roman captured | Polybius 3.117.1 | "about ten thousand" | 10,000 / 64,110 = **0.156** |
| Roman killed + captured | Livy | 52,700 | 52,700 / 64,110 = **0.822** (matches `rom_losses` 0.55-0.95) |
| Carthaginian killed | Polybius 3.117.1 | 4,000 + 1,500 + 200 = 5,700 | 5,700 / 49,300 = **0.116** |
| Carthaginian killed | Livy 22.52 | "as many as 8000" | 8,000 / 49,300 = **0.162** |

Scale problem: Polybius's Roman army is about 86,000 (80,000 foot plus 6,000 horse, 3.113), against the sim's 64,110. Polybius's 70,000 dead plus 10,000 captured (80,000) is 125% of the sim's Roman strength. Those figures cannot both be reproduced unless the sim's Roman men counts are raised to Polybius's total. The checks below use Livy's figures and the Polybius prisoner band.

### Checks

```json
{"id": "rom_killed_livy", "grade": "B", "kind": "losses", "side": "rom", "count": "killed", "min": 0.60, "max": 0.85, "desc": "Roman killed about 75% of the sim's starting strength. Livy 22.49: 45,500 infantry + 2,700 cavalry = 48,200 killed, over 64,110 (0.752). Polybius 3.117.1 'about seventy thousand' would exceed the sim's total and is not used; the upper bound 0.85 leaves headroom for it."}
```

```json
{"id": "rom_captured", "grade": "B", "kind": "losses", "side": "rom", "count": "captured", "min": 0.05, "max": 0.16, "desc": "Roman captured 4,500 (Livy 22.49: 3,000 inf + 1,500 cav, 0.070 of 64,110) to about 10,000 (Polybius 3.117.1 'about ten thousand infantry captured', 0.156). Livy 22.49-52 also gives a camp surrender (not confirmed here); it is excluded from this band."}
```

```json
{"id": "car_killed", "grade": "B", "kind": "losses", "side": "car", "count": "killed", "min": 0.11, "max": 0.17, "desc": "Carthaginian killed 11.6% (Polybius 3.117.1: 5,700 of 49,300) to 16.2% (Livy 22.52: 8,000 of 49,300). Upper bound 0.17 covers Livy. The existing scenario checkpoint car_losses (0.08-0.16) excludes Livy's figure (0.162); see note below."}
```

Note on the scenario's `car_losses` band (0.08-0.16): Livy's 8,000 is 16.2% of the sim's 49,300, just outside the 0.16 maximum. The grading check above uses 0.17 to cover both sources. If the scenario is updated, change `car_losses` max to 0.17 as well.

Ratio check (`ratio`, 5-15): Livy 48,200 / 8,000 = 6.0; Polybius 70,000 / 5,700 = 12.3. Both are inside the band.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 1, "losses": 2, "leaders": 2, "note": "Both sources agree on Hannibal's enclosure and the destruction of the Roman army; positions are relative and clock times are design estimates, so event weight is lowest."}}
```

---

## Open items

- Verify Polybius 3.114-116 (Libyan reserve, wheel, rear charge) against the Greek or a Loeb translation. Those passages are carried from the conduct doc and were not in the fetched summaries.
- Verify Livy 22.49 prisoner figures against the Latin. The 4,500 battlefield figure comes from a summary read.
- The Polybius Roman strength (about 86,000) and the sim's 64,110 disagree; decide whether the sim should match Polybius's army or Livy's.
