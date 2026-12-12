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

---

## Disposition keyframes (realism review, 2026-11, group rvR)

Source status for this section: Polybius 3.113-117 (Shuckburgh, Perseus TEI text, read in full) and Livy 22.45-49 (Spillan, Perseus TEI text, read in full) are **[V]**. Goldsworthy, *Cannae* (Cassell 2001), chapter "Initial deployment" (erenow.org transcript) is **[S]**. Clock times are design: no ancient source gives one.

Corrections to the notes above from the full texts:
- Polybius 3.115.9-11 [V] confirms the Libyan wheel ("those on the right, facing to the left, charged from the right upon the Roman flank; while those who were on the left wing faced to the right, and, dressing by the left, charged their right flank") and 3.116.6-8 [V] Hasdrubal's ride "from the left to the support of the Numidians" and then his charges on the legions' rear. The [M] tags on these can be dropped.
- Polybius 3.114.4 [V]: the Celtic and Iberian companies stood **alternately**; the scenario had them in four blocks (Iberians at the ends).
- Polybius 3.115.7 [V] and Livy 22.47.5 [V]: the Celtic line was **thin** ("drawn up in a thin line"; "too thin, and therefore deficient in strength"). The scenario had two lines of 24 ranks (48 deep) against Roman maniples of 26.
- Livy 22.47.7 [V]: the centre "projected a little" (the crescent's bulge is modest).
- Livy 22.49.15-18 in this translation gives 40,000 foot and 2,700 horse killed and 3,000 foot and 300 horse captured, not 45,500 / 1,500; the numbers differ between manuscripts and editions. The loss bands are unchanged.
- Polybius 3.114.7 [V] puts Hanno on the Carthaginian right and Livy 22.46.7 [V] Maharbal; the scenario follows Livy.

### Frame

- The Aufidus is the river at x 1590-1640 (bank ~1650). Romans face south, so their right is west, on the river (Polybius 3.113.2-3, 3.114.8; Livy 22.45.6, 22.46.8 [V]).
- Army axis x 2585 (centre of the Roman infantry and of the crescent).
- Roman horse 1665-1980 (Goldsworthy: 2,400 horse on 360 m), legions 1985-3185 (40 maniples a line at 30 m pitch: 20 m maniple, 10 m interval; Goldsworthy's first line 1,050-1,500 m), allied horse 3205-3745 (Goldsworthy: 3,600 horse "needed 540m"). Army front 2.1 km (Goldsworthy "about 2km").
- Carthaginians: Hasdrubal's horse 1660-1935 "close to the river ... opposite the Roman cavalry" (Polybius 3.113.6); Libyans 1940-2070 and 3100-3230 at the crescent's ends (Polybius 3.113.7; Livy 22.46.3, 22.47.7); one crescent line of alternating companies, chord ~1 km, bulge 120 m (design for Livy's "a little"); Numidians 3205-3745 opposite the allied horse.

### Keyframes

| id | command | at | components (sd) | basis |
|---|---|---|---|---|
| d0630_* (10) | every main command | 06:30 | pos (150), facing (10); legion fronts 420 (110), depth 130 (50), spread (10); crescent front 1,000 (250); horse fronts 360 (90) / 540 (135) | order of battle, Polybius 3.113 [V]; frontages Goldsworthy [S] |
| d0700_car_cav_l, d0700_rom_cav_r | both horse on the river flank | 07:00 | pos [1810,1750] (250), facing (25) | Polybius 3.115.2-3, Livy 22.47.1-3 [V]: front to front between river and infantry; where between the two start lines is unsourced |
| d0730_rom_inf_r/c/l | legions | 07:30 | pos at the crescent front less half the command depth (150), facing 180 (20) | Polybius 3.115.4-7, Livy 22.47.4 [V] |
| d0730_car_centre | crescent | 07:30 | pos on its line (150), facing (20) | "for a short time ... stood their ground", Polybius 3.115.5 [V] |
| d0745_car_cav_l | Hasdrubal | 07:45 | pos [2700,1150] (400), facing 90 (45) | Polybius 3.116.6 [V] "came from the left to the support of the Numidians"; the route behind the Roman army is Goldsworthy's/Lazenby's [S] |
| d0730_rom_cav_l, d0730_car_cav_r | allied horse, Numidians | 07:30 | pos on their wing (250/300) | Polybius 3.116.5 [V], Livy 22.48.1 [V] |
| d0815_car_centre | crescent | 08:15 | pos [2585,2170] (150), facing (30) | gave way, made the line level then concave, Polybius 3.115.5, Livy 22.47.7 [V] |
| d0815_rom_inf_c | Roman centre | 08:15 | pos [2585,2060] (150), facing (25) | followed so far that the Libyans got on its flanks, Polybius 3.115.8 [V] |
| d0815_car_lib_w / _e | Libyans | 08:15 | pos at the crescent ends (200), facing 90 / 270 (30) | Polybius 3.115.9 [V] |
| d0830_car_cav_l | Hasdrubal | 08:30 | pos [2585,1750] (300), facing 180 (40) | charges on the legions' rear, Polybius 3.116.7-8 [V] |
| d0930_rom_inf_* | legions | 09:30 | pos [2585,2000] (250) | the ring contracts, Polybius 3.116.9-11 [V] |
| d0930_car_lib_w / _e | Libyans | 09:30 | pos (250), facing 90 / 270 (40) | Polybius 3.115.9-11 [V] |

Timing: Livy 22.47.4 puts the start of the infantry fight "about the conclusion of the contest between the cavalry"; Sabin (JRS 2000 p. 4) gives "at least an hour" for the whole cavalry sequence. 07:30 (contact), 07:45 (the ride), 08:15 (the wheel) and 08:30 (the rear attack) follow that order; they are design times.

Replaced: `car_cav_l_wheel_rear`, `car_lib_w_flank` and `car_cav_r_pursuit` (positions in the old, misaligned frame; the Numidian pursuit came after Hasdrubal's arrival, Polybius 3.116.6-7, not at 07:30).

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when. The scenario uses `engaged` through a window or `first_contact` at a time. The clock times are design estimates with a timing uncertainty `sd` in minutes. A lull of up to three minutes can join two periods of sustained engagement. See [Fidelity](../../../README.md#fidelity) for the scoring rules.

In historical-v3.2 the two Libyan flank attacks and Hasdrubal’s attack on the legions’ rear require a pair of units that both began the tick in the fight. Contact that causes a rout qualifies. Pursuit of already broken or routing troops cannot establish that an organised line was enveloped. The allied cavalry check still allows pursuit because Polybius 3.116.6–7 describes flight at Hasdrubal’s approach. See the [paired recordings](../audit/movement_review.md#cannae) for the effect of this distinction.

Pairings from Polybius 3.115-116 and Livy 22.47-48 [V] (Shuckburgh, Spillan; see the disposition section). Clock times are the design times of the disposition keyframes (cavalry at 07:00, infantry contact 07:30, Hasdrubal's ride 07:45, the Libyan wheel 08:15, the rear attack 08:30), so the sds are 15-20 min.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_light_first` | car_sling | rom_vel | first_contact | first contact 06:45 (15) | any | B |
| `k_cav_river_first` | car_cav_l | rom_cav_r | first_contact | first contact 07:00 (20) | melee | A |
| `k_cav_river_fight` | car_cav_l | rom_cav_r | engaged | 07:00-07:15 (15) | melee | B |
| `k_numid_allied` | car_cav_r | rom_cav_l | engaged | 07:10-07:40 (20) | any | B |
| `k_inf_first` | car_centre | rom_inf_r, rom_inf_c, rom_inf_l | first_contact | first contact 07:30 (20) | melee | A |
| `k_inf_centre` | car_centre | rom_inf_c | engaged | 07:40-08:30 (20) | melee | B |
| `k_hasdrubal_allied` | car_cav_l | rom_cav_l | first_contact | first contact 07:55 (20) | melee | B |
| `k_libyan_w_flank` | car_lib_w | rom_inf_r | first_contact | first contact 08:15 (20) | non_fleeing_melee / flank | B |
| `k_libyan_e_flank` | car_lib_e | rom_inf_l | first_contact | first contact 08:15 (20) | non_fleeing_melee / flank | B |
| `k_hasdrubal_rear` | car_cav_l | rom_inf_r, rom_inf_c, rom_inf_l | first_contact | first contact 08:30 (20) | non_fleeing_melee / rear | A |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_light_first`: The light troops engage first, in front of the armies (Polybius 3.115.1 [V]: 'the light-armed troops on each side were the first to engage'; Livy 22.47.1 [V]). Missile or hand to hand. Time: design, 15 min after deployment.
- `k_cav_river_first`: Hasdrubal's Spanish and Celtic horse meet the Roman horse between the river and the infantry (Polybius 3.115.2-3 [V]; Livy 22.47.1-3 [V]). Time: design (disposition d0700_*).
- `k_cav_river_fight`: The horse fight on the river flank, 'front to front', dismounting and fighting man to man (Polybius 3.115.3-4 [V]; Livy 22.47.2-3 [V]: no room to wheel). Window: from contact to the Roman horse's flight, which Livy has short and Polybius 'brief'; design.
- `k_numid_allied`: The Numidians keep the allied horse busy on the other wing with their skirmishing style, 'neither inflicting nor suffering much' (Polybius 3.116.5 [V]; Livy 22.48.1 [V]). Missile or melee. Window: design, while Hasdrubal is busy at the river.
- `k_inf_first`: The legions meet the Celtic and Iberian crescent, 'about the conclusion of the contest between the cavalry' (Livy 22.47.4 [V]; Polybius 3.115.4-5 [V]). Time: disposition d0730_*.
- `k_inf_centre`: The crescent stands 'for a short time', then gives ground while the Roman centre follows it in (Polybius 3.115.5-8 [V]; Livy 22.47.5-7 [V]). Window: contact to the closing of the Libyan jaws; design.
- `k_hasdrubal_allied`: Hasdrubal rides 'from the left to the support of the Numidians' and the allied horse is put to flight (Polybius 3.116.6-7 [V]). Polybius has them break at his approach, so the contact is with fugitives being cut down (the engine counts that). Time: disposition d0745_car_cav_l plus the ride.
- `k_libyan_w_flank`: The Libyans on the left 'faced to the right and, dressing by the left, charged their right flank' (Polybius 3.115.10-11 [V]; Livy 22.47.8 [V]). Time: disposition d0815_car_lib_w.
- `k_libyan_e_flank`: The Libyans on the right 'facing to the left, charged from the right upon the Roman flank' (Polybius 3.115.9 [V]). Time: disposition d0815_car_lib_e.
- `k_hasdrubal_rear`: Hasdrubal's horse charges the legions in the rear 'in several places at once' (Polybius 3.116.7-8 [V]; Livy 22.47.10 [V] 'closed round them in the rear'). First contact on a rear face. Time: disposition d0830_car_cav_l.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `d0630_rom_cav_r`: deployment (at the start)
- `d0630_rom_inf_r`: deployment (at the start)
- `d0630_rom_inf_c`: deployment (at the start)
- `d0630_rom_inf_l`: deployment (at the start)
- `d0630_rom_cav_l`: deployment (at the start)
- `d0630_car_cav_l`: deployment (at the start)
- `d0630_car_lib_w`: deployment (at the start)
- `d0630_car_centre`: deployment (at the start)
- `d0630_car_lib_e`: deployment (at the start)
- `d0630_car_cav_r`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `car_losses`, `ratio`.
