# Battle of Thermopylae (480 BC): Conduct, Forces and Simulation Parameters

Purpose: per-contingent conduct data and checkpoints for the epic battle simulator, mapped onto `crates/sim/src/scenario.rs`.

Research status: partial. Herodotus 7.201-239 was read through secondary summaries that quote or paraphrase it (Fordham sourcebook summary, Livius summary, Perseids-derived excerpts); the Greek text was not read directly. Cartledge (2006), Lazenby (1993), Hignett (1963), Pritchett and Matthew (*A Storm of Spears*, 2012) were **not** retrieved in this session; their points below are from memory or from secondary citations and are tagged. Cole and Livingston (*The Killing Ground*, 2023) appear only through a review summary. Tags: **[S]** sourced in a fetched text or summary, **[SEC]** sourced only via a secondary summary, **[M]** modern scholarly reconstruction, **[D]** design assumption for the sim, **[UV]** unverified.


**Verification, 2026-11-30 (realism review).** Herodotus 7.175-7.233 has now been read in Godley's Loeb text and Diodorus 11.4-10 in Oldfather's Loeb. Verified **[V]**:
- the pass: half a plethron through Trachis, a cart-way at Alpeni and at the Phoenix; the Phocian wall across the entry (7.176);
- the Anopaia path ends at Alpenus, east of the pass (7.216), and the Immortals were at the summit at dawn (7.217);
- the Phocians fled to the peak (7.218);
- the dismissal, with the Thespians staying willingly and the Thebans as hostages (7.219-222);
- the market-hour attack and the sortie "much farther than before into the wider part of the strait" (7.223);
- Leonidas' death and the fight over his body (7.224-225), and the withdrawal within the wall to the hillock, all save the Thebans (7.225);
- the Thebans going over (7.233).

Diodorus' third day is a night attack on Xerxes' camp (11.9-10), which the scenario does not follow. See `docs/research/grading/thermopylae.md` section 7 and `docs/research/review/thermopylae_review.md`.

---

## 1. Sources and reliability

| Source | Date | Use | Reliability |
|---|---|---|---|
| Herodotus 7.201-239 | c. 430s BC | Main narrative: contingents (7.202-203), four-day wait (7.210), Medes then Immortals attacks (7.210-211), feigned flight of the Spartans (7.211), rotation by companies and nations (7.212), Ephialtes (7.213-214), night march of Hydarnes (7.215-216), Phocians on the path (7.217-218), Megistias and dismissal of allies (7.219-222), final sortie and Leonidas's death (7.223-225), Dienekes and the arrows (7.226 [from memory, check]), Thebans (7.222, 7.233 [from memory]) | High for sequence, low for numbers. Contemporary-ish; Persian numbers not credible |
| Simonides epigram (quoted 7.228) | Early 5th c. | "4,000 Peloponnesians against three million" [S] | Rhetorical |
| Diodorus 11.4-11 (via Ephorus) | 1st c. BC | Greek contingents differ (Malians, Locrians 1,000 each), Hydarnes' flank force 20,000 [SEC] | Low-medium |
| Ctesias (via Photius) | 4th c. BC | Persian losses "cut to ribbons" on day 1 [SEC] | Low |
| Cartledge, *Thermopylae: The Battle That Changed the World* (2006) | 2006 | Standard popular-scholarly treatment; the pass topography and Herodotus's reliability [M, not retrieved; cited by the fetched Wikipedia summary] | High |
| Lazenby, *The Defence of Greece 490-479 BC* (1993) | 1993 | Military reconstruction; Greek and Persian logistics [M, cited by summary] | High |
| Hignett, *Xerxes' Invasion of Greece* (1963) | 1963 | Persian numbers and route [M, not retrieved] | Medium |
| Pritchett, *The Greek State at War* (vols 1-5, 1971-1991) | 1971-1991 | Topography and the Anopaea path [M, not retrieved] | High |
| Cole and Livingston, *The Killing Ground* (2023) | 2023 | Greek losses about 4,500 of 7,000 (including Phocians); Persian losses about 1,000 [SEC] | Medium |
| Marinatos (1939 excavation) | 1939 | Persian bronze arrowheads on Kolonos hill, supporting the final-stand location [SEC] | Medium |
| Rop, *Historia* (2019) | 2019 | Argues the Anopaea path did not depend on Ephialtes and that Persians knew it on arrival; the Phocian defence of the path is decisive [SEC, via search summary] | Medium (contested) |
| Matthew, *A Storm of Spears* (2012) | 2012 | Persian and Greek tactics, Spartan rotation as a reconstructed system [M, not retrieved; **check** the book before any claim] | High (unverified here) |
| Wikipedia "Battle of Thermopylae" (fetched) | current | Summary and numbers (see below); cites the above | Pointer only |

**Known conflicts to flag**
- Persian army size: Herodotus 2,641,610 fighting men plus equal support staff (7.60, 7.186 [S]); Simonides 4 million; Ctesias 800,000; modern 40,000 (von Fischer), 65,000 (Hans), 120,000-300,000 (scholarly range). Sim uses 100,000-150,000 as the field army at the pass, with the Immortals at 10,000 [D].
- Greek total: Herodotus about 5,200 plus helots, Locrians unnumbered (fetched Wikipedia summary); Diodorus 7,400-7,700 [SEC]; Pausanias implies about 6,000 Locrians [SEC]. Modern working figure about 7,000 (including 900-1,000 helots and Locrians) [M].
- Persian dead: Herodotus up to 20,000 [SEC]; Ctesias "cut to ribbons" [SEC]; Cole and Livingston about 1,000 [SEC]. Sim band: 1,000-5,000 [D].
- Date: 21-23 July, 20 August, or 8-10 September (fetched Wikipedia summary). Calendar date not used by the sim.
- Pass width: core sampling about 100 m at the widest point (fetched Wikipedia summary; not independently checked). Narrowest gate figure (15 m in an earlier brief) is **[UV]**.
- Phocian wall: about 100 m zigzag (2026 report, earlier doc) versus about 150 m "parallel to the road" (Livius, Lendering) and a breakwater reading (review of Cole and Livingston). Whether the wall blocked the pass or ran along it is disputed **[UV]**.
- Anopaea path length: about 20 km (popular source) [UV]; no scholarly figure retrieved.
- Herodotus 7.211 rotation (7.212 "by companies and nations"): taken as a real Spartan and Greek rotation system by many scholars; Lazenby and Cartledge treat the detail cautiously **[M]**. Matthew's reading (not retrieved) is the main alternative to check.

---

## 2. Order of battle

### 2.1 Greek side (Hellenic League at the Hot Gates)

Numbers from Herodotus 7.202-203 as summarised by the fetched Livius and Fordham excerpts [S/SEC]. Leader names are from Herodotus unless tagged.

| Contingent | Leader | Strength | Equipment | Depth (sim) | Frontage | Position / role |
|---|---|---|---|---|---|---|
| **Spartiates** (Spartan hoplites) | Leonidas (king, 7.204-205 [S]) | 300 [S] | Bronze cuirass, bronze helmet, greaves, hoplon, dory (about 2.4 m) [M] | 8 ranks (rotation, 7.212 [S]) | ~8 m of front per 8 men (1 m per file) [D] | Front centre in the pass; Leonidas fights from the front [S: 7.224] |
| **Helots** (attendants of the Spartans) | Under the Spartans [S] | Unknown; Herodotus gives no exact figure. Sim placeholder 900-1,000 (fetched summary); Diodorus 700-1,000 [SEC] | Light; mixed armour [M] | 1-2 [D] | Behind the Spartans | Support; some fight in the final stand [S 7.224-225 implied] |
| **Tegeans** | Unnamed | 500 [S] | Hoplite | 8 [D] | ~10 m | Peloponnesian block; in companies (7.212 [S]) |
| **Mantineans** | Unnamed | 500 [S] | Hoplite | 8 [D] | ~10 m | Peloponnesian block |
| **Orchomenos (Arcadians)** | Unnamed | 120 [S] | Hoplite | 8 [D] | ~2 m | Peloponnesian block |
| **Other Arcadians** | Unnamed | 1,000 [S] | Hoplite | 8 [D] | ~10 m | Peloponnesian block |
| **Corinthians** | Unnamed | 400 [S] | Hoplite | 8 [D] | ~4 m | Peloponnesian block |
| **Phliasians** | Unnamed | 200 [S] | Hoplite | 8 [D] | ~2 m | Peloponnesian block |
| **Mycenaeans** | Unnamed | 80 [S] | Hoplite | 8 [D] | ~1 m | Peloponnesian block |
| **Thespians** | **Demophilos** (7.222 [S]) | 700 [S] | Hoplite | 8 [D] | ~7 m | Stayed by choice; died with Leonidas (7.222 [S]) |
| **Thebans** | **Leontiades** (7.205 [S]) | 400 [S] | Hoplite | 8 [D] | ~4 m | Held against their will as hostages (7.222 [S]); surrendered on day 3 (7.233 [from memory]) |
| **Phocians** | Unnamed | 1,000 [S] | Hoplite (presumed; equipment **[UV]**) | 4-6 [D] | Path guard; not on the main line [S] | Guarded the Anopaea path and the heights (7.212, 7.217-218 [S]). Surprised and bypassed at dawn day 3 |
| **Opuntian Locrians** | Unnamed | "All they had" (Herodotus, no number); Diodorus 1,000; Pausanias 6,000 [SEC] | Light or mixed [UV] | 4-6 [D] | Rear of the pass | Present; numbers disputed |
| **Malians** | Unnamed | 1,000 (Diodorus only) [SEC] | [UV] | [D] | [D] | **[UV]**: Herodotus does not list them |
| **Seer Megistias** | - | - | - | - | - | Non-combatant; stays and dies (7.221 [S]) |

Greek total on day 1 (sim design): about 6,000-7,000 men, of whom about 3,000 are at the Middle Gate and the rest in reserve or on the path [D].

### 2.2 Persian side

| Contingent | Leader | Strength | Equipment | Depth (sim) | Frontage | Position / role |
|---|---|---|---|---|---|---|
| **Medes and Cissians** (Kissians) | Unnamed Persian commander [UV] | About 10,000 on day 1 [SEC, Wikipedia-summary] | Light and medium infantry, shield, spear, bow [M] | 8-12 [D] | 60-100 m, limited by the pass [D] | Day 1 frontal attack (7.210 [S]); failed |
| **Immortals** (10,000) | **Hydarnes** (commander of the Immortals, 7.211 and 7.215 [S]) | 10,000 [S-derived, Herodotus 7.83]; 20,000 for the flank column per Diodorus [SEC] | Wicker shield, spear, short sword, bow [M] | 8-10 [D] | 60-100 m [D] | Day 2 frontal attack (7.211 [S]); failed; Hydarnes leads the night flank march (7.215 [S]) |
| **Persian archers** | Unnamed [UV] | About 5,000 in the initial barrage [SEC, Wikipedia summary] | Composite bow, light armour | Loose order, 3-4 [D] | Behind the infantry [D] | Initial barrage (day 1); later fire on the final hill (7.226 [from memory]) |
| **Flank column (Hydarnes' detachment)** | Hydarnes with Ephialtes as guide (7.213-216 [S]) | About 20,000 (Diodorus [SEC]); Herodotus names the Immortals, not a number | Mixed | Column of 10 | Path width 2-3 m [D] | Night of day 2 to dawn of day 3; reaches the ridge at dawn (7.217 [S]) |
| **Ephialtes** (guide, Malian) | - | - | - | - | - | Not a command; a discretionary route guide (7.213-214 [S]) |
| **Xerxes** | King; watches from throne (7.210 [S]) | - | - | - | - | Overall command |

Persian cavalry: not used in the pass (terrain). [M]

Persian total on the field (sim design): 100,000-150,000 men, of whom perhaps 20,000-25,000 engaged at the Middle Gate across days 1-2 [D].

---

## 3. Terrain

| Feature | Value | Tag |
|---|---|---|
| Pass width (Middle Gate, widest point) | About 100 m (core sampling, fetched Wikipedia) | [SEC] |
| Narrowest gate | Disputed; 15 m in an earlier brief [UV] | [UV] |
| Middle Gate | Site of days 1-2 fighting; Greek wall across it (Herodotus 7.176 [S-summary]) | [S] |
| Phocian wall | About 100 m zigzag (2026 report); about 150 m parallel to road (Livius); breakwater reading (review). Height unknown | [SEC], [UV] |
| Coast | Sea on the north side of the road; coast now several km inland (Wikipedia) | [SEC] |
| Marsh (causeway) | Hot-spring marsh; Herodotus describes a causeway wide enough for one chariot (fetched Wikipedia) | [SEC] |
| Mt Anopaea / Kallidromon ridge | Path runs along the ridge behind the flanking cliffs, from the Asopos ravine to the Locrian city Alpenus (Herodotus 7.216 [S]) | [S] |
| Anopaea path length | Popular source: about 20 km [UV]; no scholarly figure retrieved | [UV] |
| Kolonos hill | Final stand; Marinatos 1939 Persian arrowheads [SEC] | [SEC] |
| Coordinates | About 38.80 N, 22.54 E (earlier doc) | [UV] |

**Sim coordinates (metres).** Origin at the Middle Gate wall. x east along the road (Greek rear to the east, Persians to the west). y north (sea at +y, cliffs at -y).
- Cliffs (south): y = -40 at x in [-300, +300]. Sea (north): y = +60 at x in [-300, +300]. Pass width at the wall is about 100 m [SEC].
- Greek wall: x = 0, from y = -40 to y = +60 [D; the wall crosses the pass].
- Greek main position: x in [0, +60], y in [-40, +60]. Persian front: x in [-80, -10] [D].
- Anopaea path: enters the ridge at (-300, -150), crosses the ridge at (0, -330), descends to (+400, -200) toward Alpenus [D from Herodotus 7.216; the Phocian guard post on the ridge is at about (0, -330) [D]].
- Kolonos hill (final stand): (+120, +20), height 20 m [D].

---

## 4. Timeline and conduct

Herodotus gives almost no clock times. The only times are "dawn" (7.219, day 3), "lamp-lighting" (7.215 [S]), "sunrise" (libation before the final attack, 7.223 [S-summary]) and "market hour" (7.223, the attack after the sacrifice [SEC]). All durations below are sim assumptions.

### Pre-battle: arrival and waiting
- Xerxes waits four days, expecting the Greeks to flee (7.209-210 [S]). The Spartans are seen exercising and combing their hair; Demaratus explains (7.208-209 [S]).
- Greeks hold the Middle Gate with the wall repaired [S-summary]; allies arrive and are arrayed by nation [S].

### Day 1 (fifth day of the wait)
- **Phase 1A (dawn to ~mid-morning):** Medes and Cissians attack the Middle Gate in waves [S 7.210]. Persian archers' barrage precedes the attack [SEC].
- **Phase 1B (mid-morning to afternoon):** The Greeks hold; Greek casualties low; Persian losses heavy [S-summary]. The Greeks fight by companies and nations and the Spartans hold the front [S 7.211-212].
- **Duration:** about 6-8 h of intermittent combat [D].

### Day 2
- **Phase 2A (morning):** The Immortals (10,000, Hydarnes) attack [S 7.211]. The Spartans feign flight; the Persians pursue; the Spartans turn and kill many [S 7.211].
- **Phase 2B (midday to afternoon):** Rotation by companies and nations [S 7.212]. Fresh men relieve the tired (rotation as sim order `rotate_lines`) [S-derived; disputed in detail, see section 1].
- **Phase 2C (evening):** Xerxes withdraws to the camp for the day [SEC]. Ephialtes is hired by Xerxes; the flank plan is made [S 7.213-214].
- **Duration:** about 6-8 h day, plus the evening [D].

### Night 2 to dawn day 3: the flank march
- **Phase 3A (lamp-lighting, evening of day 2):** Hydarnes leaves the camp with the Immortals and the flank column; Ephialtes guides them [S 7.215 "lamp-lighting"].
- **Phase 3B (night):** The column ascends the Anopaea path from the Asopos ravine [S 7.216].
- **Phase 3C (dawn day 3):** The Phocians, on the ridge (about 1,000 men), are alerted by the noise in the leaves, arm, and are shot at; they retreat to a high peak [S 7.217-218].
- **Duration:** about 8-10 h of march (sim: 6-8 h of marching, arrival at dawn) [D].

### Day 3, dawn to midday
- **Phase 4A (dawn, about 05:00-06:00):** Megistias reads the sacrifice and foresees death at dawn [S 7.219]. Leonidas sends away most allies (7.220-222 [S]). Herodotus gives the reasons (honour, oracle: "Sparta or its king must fall", 7.220 [S]). Megistias sends away his son and stays (7.221 [S]). Thespians refuse to leave (7.222 [S]); Thebans held as hostages (7.222 [S]).
- **Phase 4B (sunrise, sacrifice):** Xerxes makes a libation at sunrise and waits for the flank to be in position [S-summary 7.223].
- **Phase 4C ("market hour", about 09:00-10:00):** Persians attack the Middle Gate. The Greeks sortie beyond the narrows into the wider part of the pass, inflicting heavy Persian losses [S 7.223].
- **Phase 4D (midday):** Leonidas is killed; a struggle for his body; Greeks retreat to a hillock [S 7.224-225].
- **Duration of final stand:** about 2-3 h [D].

### Final stand (Kolonos hill, afternoon of day 3)
- Spartans, Thespians, Thebans (until surrender, 7.233 [from memory]) and helots fight with whatever weapons they have [S 7.225]. Persian missiles (arrows) finish the survivors [S 7.225; Marinatos 1939 SEC].
- The Thebans surrender early in the final phase [S 7.222 and 7.233 from memory].

### Summary of phase durations (sim, design)
| Phase | Time (sim) | Tag |
|---|---|---|
| Day 1 frontal (Medes) | 6-8 h | [D] |
| Day 2 frontal (Immortals, rotation) | 6-8 h | [D] |
| Night 2 flank march | 6-8 h, arrive at dawn | [D] |
| Day 3 pre-attack (allies sent away, sacrifice) | 2-3 h | [D] |
| Day 3 final attack and stand | 2-3 h | [D] |

Total combat: three days, but the sim should model each day separately (see section 10). A single 3-day run is not recommended.

---

## 5. Casualties and phases

| Item | Value | Tag |
|---|---|---|
| Persian dead (Herodotus) | Up to 20,000 | [SEC] (inflated, scholarly consensus) |
| Persian dead (modern) | About 1,000 (Cole and Livingston) | [SEC] |
| Persian dead (sim band) | 1,000-5,000 days 1-3 | [D] |
| Greek dead (Herodotus) | 4,000 | [SEC] |
| Greek dead (modern rearguard, day 3) | About 2,000 | [SEC] |
| Greek dead (modern total incl. Phocians) | About 4,500 of 7,000 | [SEC] |
| Spartans dead | 300 (all) | [S 7.224-225] |
| Thespians dead | 700 (all) | [S 7.222] |
| Thebans | 400, surrendered (survivors) | [S 7.222, 7.233] |
| Phocians | Bypassed and retreated to the peak; heavy losses | [S 7.218 retreat] |

Casualties by phase (sim design, tolerance in section 8):
- Day 1: Persian losses 1,000-2,000; Greek losses 50-200 [D].
- Day 2: Persian losses 1,000-2,000 (the Immortals); Greek losses 100-300 [D].
- Night 2: Phocian losses on the path 300-700 (lightly armed guard, bypassed) [D].
- Day 3 sortie: Persian losses 500-1,500 [D, Herodotus implies heavy losses].
- Day 3 final stand: Greek losses about 2,000 killed or taken [SEC]; Persian losses 500-1,000 [D].

**Cause:** Persian losses are mostly melee at the Middle Gate and from the Greek sortie. Greek final losses are mostly missile fire on the hill and melee around Leonidas [M].

---

## 6. Leaders and how they mattered

- **Leonidas** (Spartan king): chosen for the command (7.204-205 [S]); fights from the front (7.224 [S]); dismisses allies (7.220 [S]); killed at the final sortie (7.224 [S]). Sim: highest courage (0.95), high skill (0.85), high charisma (0.9), leads from front. His decision to send the allies away is the main decision event of day 3.
- **Demophilos** (Thespian commander): stays with Leonidas by choice (7.222 [S]). Sim: high courage, high obedience to the commander.
- **Leontiades** (Theban commander, pro-Persian): held as hostage by Leonidas (7.205, 7.222 [S]); surrenders on day 3 (7.233 [from memory]). Sim: low courage (0.4), low obedience to the league (0.4), high caution. Surrender order is scripted (`Surrender`).
- **Dieneces** (Spartan, 7.226 [from memory]): the "shade of arrows" remark. Sim: optional, grade C.
- **Megistias** (seer): foretells death (7.219 [S]); stays (7.221 [S]). Non-combatant; use as a morale flavour (grade C).
- **Xerxes**: watches from a throne; waits four days (7.210 [S]); sacrifices at sunrise and waits for the flank (7.223 [SEC]). Sim: low initiative (0.05), high caution, low courage (0.3), high charisma (0.9, court aura), leads_from_front false.
- **Hydarnes** (commander of the Immortals): leads the night march (7.215 [S]); reads the Phocians' alarm (7.217 [S]). Sim: high skill (0.75), high obedience (0.9), high initiative (0.7).
- **Ephialtes** (Malian guide): reveals the path for reward (7.213-214 [S]); fled to Thessaly and was killed (7.214 [S]). Not a command; modelled as the route guide in the `via` waypoints of Hydarnes' order.
- **Phocian commander** (unnamed): defends the path; retreats to the peak when surprised (7.217-218 [S]). Sim: obedience 0.6, courage 0.6, initiative 0.3 (did not contest the path well).

---

## 7. Troop condition

| Item | Greek | Persian | Tag |
|---|---|---|---|
| Sleep and rest | Greeks rested in the pass during the wait; night 2 normal for the Greeks [D] | Persians rested in the camp during the wait; the flank column marched all night (night 2 to day 3) [S 7.215-217 implied] | [D] |
| March | Greeks held position; no march [S] | Hydarnes' column: a full night of mountain marching on a narrow path [S] | [S/D] |
| Motivation | Spartans: high (honour, oracle; 7.220 [S]); Thespians: high (choice, 7.222 [S]); Thebans: low (hostages, 7.222 [S]); Phocians: high (homeland defence) [D] | Medes and Immortals: mixed; Persians sent under the king's command [M] | [D] |
| Experience | Spartans: highest (veteran hoplite force; drill); allies: mixed [M] | Immortals: experienced; Medes and Cissians: levies [M] | [M] |
| Fatigue and hunger | Greeks: days of combat by day 3 (sim `fatigue` raised) [D] | Persian flank: exhausted by the night march [D] | [D] |
| Equipment | Hoplite full kit (Spartans and allies) | Wicker shield, spear, bow (Immortals); light shield and spear (Medes) | [M] |

---

## 8. Validation checkpoints (per phase, with tolerance)

| ID | Checkpoint | Tolerance | Tag |
|---|---|---|---|
| T1 | Day 1: Greek line holds the Middle Gate; no break at the front | 0 breaks | [S 7.210] |
| T2 | Day 1: Persian losses greater than Greek losses by at least 5:1 | +/- 2:1 | [SEC] (Herodotus implies large Persian losses) |
| T3 | Day 1: Persian archer barrage causes under 10% of Greek casualties | +/- 5% | [SEC] |
| T4 | Day 2: Immortals attack the Middle Gate and fail; Spartan feigned flight is ordered and works (Persians pursue into the Spartan turn) | ordering | [S 7.211] |
| T5 | Day 2: Rotation of companies occurs every 2-4 h of contact | +/- 1 h | [S 7.212] (interval [D]) |
| T6 | Night 2: Hydarnes' column leaves at lamp-lighting and reaches the ridge at dawn | +/- 1 h | [S 7.215, 7.217] |
| T7 | Day 3 dawn: Phocian guard overwhelmed or retreated before dawn | ordering | [S 7.217-218] |
| T8 | Day 3: Allies dismissed before the final attack (before the sacrifice) | ordering | [S 7.220-222] |
| T9 | Day 3: Thebans surrender before the Spartans' last stand | ordering | [S 7.222, 7.233] |
| T10 | Day 3 sortie beyond the narrows kills Persians (Persian losses 500-1,500) | band | [S 7.223] |
| T11 | Leonidas killed in the sortie phase | must | [S 7.224] |
| T12 | Final stand on the hillock: Greeks killed by missile fire | must | [S 7.225; SEC Marinatos] |
| T13 | Greek survivors at the end of day 3: 0 (all killed or taken) | exact | [S 7.225] |
| T14 | Greek total dead about 2,000 in the final stand (plus earlier losses) | +/- 300 | [SEC] |
| T15 | Persian total dead 1,000-5,000 across the three days | band | [D; SEC] |
| T16 | Persian : Greek dead ratio 1:1 to 5:1 | band | [SEC] |

---

## 9. Scholarly disagreements (summary)

1. **Rotation**: whether Herodotus 7.212 describes a regular, systematic rotation (Matthew, not retrieved; most popular accounts) versus an ad hoc relief by company and nation (sceptical readings). Sim: use the `RotateLines` order with a flag, and test both.
2. **Dismissal of allies**: Leonidas's motive (honour and oracle, 7.220) versus military decision (Persian flank known). Sim: decision event triggered by a `when` condition (flank detected) versus an `at` time.
3. **Anopaea path**: discovered by Ephialtes (Herodotus) versus known to Persians independently (Rop 2019 [SEC]). Sim: flank trigger time as an input (`when` on flank arrival), not a scripted discovery.
4. **Phocian wall**: barrier across the pass (earlier doc, Herodotus-compatible) versus breakwater parallel to the road (review of Cole and Livingston [SEC]). Sim: wall as a `wall` terrain element at x = 0; alternative is no wall.
5. **Persian numbers**: 2.6 million (Herodotus) versus 100,000-300,000 (modern, [M]). Sim uses field army 100,000-150,000 (design).
6. **Final stand location**: Kolonos hill (Marinatos arrowheads [SEC]) versus other proposed sites [UV].
7. **Thebans**: surrender versus deliberate hostage status (Herodotus 7.222-233 [S/from memory]).

---

## 10. Simulation parameters (schema mapping)

The battle has three days of combat, plus a night march. The schema uses `start` (HH:MM) and `duration_h`, so the sim should run **three scenarios** (or one scenario with a day switch), not one 72-hour run.

Proposed scenario files:
- `thermopylae_d1` (day 1 frontal): `start` "06:00", `duration_h` 8, `era` "ancient", `libraries` ["ancient"].
- `thermopylae_d2` (day 2 frontal and rotation): `start` "06:00", `duration_h` 8, with the Phocian guard still present.
- `thermopylae_d3` (night march and final stand): `start` "19:00" on day 2 (lamp-lighting, 7.215), `duration_h` about 16, so it runs through the night to the late morning of day 3. This needs the schema's `HH:MM` clock to wrap past midnight, which is not confirmed in `scenario.rs`; if it does not, split into a night scenario and a day 3 scenario starting at "05:00" with the Phocian guard already in place.

Weather (all days): `ground_wet`: 0.1 (dry summer) [D]; `temp_c`: 28 (heat exhaustion matters on day 3) [D]; `sunrise` "05:30", `sunset` "20:00" (July dating; [D]); `wind_speed`: 1.5.

Sides:
- `greeks` (id "greek"): `retreat_bearing`: 90 (east, toward Alpenus and Locris); `army_break`: 0.55 (high; Greeks fight to the end) [D]; `doctrine.attack_style`: "shock"; `doctrine.pursuit`: "never"; `reputation`: 0.4 [D].
- `persians` (id "persian"): `retreat_bearing`: 270 (west); `army_break`: 0.45 [D]; `doctrine.attack_style`: "fire" for archers with `fire_range`: 200, `volleys_before_charge`: 2 [D]; `doctrine.pursuit`: "free" (Immortals) [D].

Zones:
- `middle_gate` (key) at the wall (x in [-10, +10], y in [-40, +60]) [D].
- `anopaea_ridge` (key) (around (0, -330), radius 80) [D].
- `kolonos_hill` (key) at (+120, +20), radius 30 [D].

Leaders (0-1 values):
| Command | Leader | skill | aggression | initiative | caution | charisma | obedience | courage | leads_from_front |
|---|---|---|---|---|---|---|---|---|---|
| League army | Leonidas | 0.85 | 0.70 | 0.75 | 0.30 | 0.90 | 0.80 | 0.95 | true |
| Spartans | Leonidas (direct) | 0.85 | 0.70 | 0.60 | 0.30 | 0.90 | 0.80 | 0.95 | true |
| Thespians | Demophilos | 0.55 | 0.50 | 0.40 | 0.40 | 0.60 | 0.85 | 0.90 | false |
| Thebans | Leontiades | 0.40 | 0.30 | 0.30 | 0.70 | 0.40 | 0.40 | 0.40 | false |
| Phocians | unnamed | 0.40 | 0.40 | 0.30 | 0.60 | 0.40 | 0.60 | 0.60 | false |
| Peloponnesian allies | unnamed | 0.45 | 0.40 | 0.30 | 0.50 | 0.40 | 0.75 | 0.70 | false |
| Persian army | Xerxes (nominal) | 0.20 | 0.40 | 0.05 | 0.70 | 0.90 | 0.50 | 0.30 | false |
| Immortals | Hydarnes | 0.75 | 0.70 | 0.70 | 0.35 | 0.60 | 0.90 | 0.80 | true |
| Medes and Cissians | unnamed | 0.40 | 0.50 | 0.30 | 0.50 | 0.40 | 0.70 | 0.40 | false |
| Flank column | Hydarnes (direct) | 0.75 | 0.70 | 0.70 | 0.35 | 0.60 | 0.90 | 0.80 | true |

Successors: Leonidas -> next Spartan (no named successor in the sources; `successor` unspecified) [D]. Hydarnes -> unnamed subordinate [D].

Command tree (sketch):
- `greek_league` (echelon army, side greek, leader Leonidas)
  - `spartans` (echelon regiment, leader Leonidas): units `spartan_hoplite` count 3 (100 men each, Spartans 300), `ranks`: 8, `line`: [[-5, 0], [5, 0]]; helots as `greek_light` count 10 (100 men each, placeholder 1,000 [D]), `ranks`: 2, `line`: [[-8, -3], [8, -3]]
  - `peloponnesians` (echelon division, leader unnamed): units `greek_hoplite`, count 26 elements (2,600 men at 100 men per element across Tegea, Mantinea, Arcadians, Corinth, Phlius, Mycenae), `ranks`: 8, `line`: [[-40, 0], [40, 0]] (frontage check: 8 ranks x 100 = 12.5 m per element; 26 elements = 325 m; the Middle Gate is about 100 m, so the rest stand in depth behind; use `per_line` and `line_gap` to stack lines behind) [D]
  - `thespians` (echelon regiment, leader Demophilos): units `greek_hoplite`, count 7, men 100, `ranks`: 8, `line`: [[-30, 10], [30, 10]] [D]
  - `thebans` (echelon regiment, leader Leontiades): units `greek_hoplite`, count 4, men 100, `ranks`: 8, `line`: [[-20, 20], [20, 20]]; `doctrine` unchanged; `initial` order `hold`; a scripted `surrender` order (Thebans, see Orders) [D]
  - `phocians` (echelon regiment, leader unnamed): units `greek_hoplite`, count 10, men 100, `ranks`: 4, placed on the ridge at `at` [0, -330] (path guard) [S location; D sizes]
  - `locrians` (echelon regiment, unnamed): units `greek_light`, count 10, men 100, `ranks`: 4, `line`: [[-20, 40], [20, 40]] [D]
- `persian_army` (side persian, leader Xerxes nominal)
  - `medes` (leader unnamed): `persian_levy`, count 40 (4,000 men shown; scale to 10,000 by 100-man elements), `ranks`: 8-12, `line`: [[-80, 0], [-10, 0]] (facing 90 toward the wall) [D]
  - `immortals` (leader Hydarnes): `immortal`, count 100 (10,000 men), `ranks`: 8, `line`: [[-80, 0], [-10, 0]] (on the day 2 front), later detached [S 10,000; D element count]
  - `persian_archers` (no leader): `persian_levy` with weapon `composite_bow`, count 50, `ranks`: 4, `line`: [[-120, 0], [-60, 0]] [D]
  - `flank_column` (leader Hydarnes, detached at night): `immortal` count 100 (10,000 men; Diodorus's 20,000 not used [D]), placed at the Anopaea start point (-300, -150) with a `move` order via the waypoints [[-300, -150], [0, -330], [400, -200]] [S route, D coordinates]. Its march starts at the lamp-lighting order in the night scenario, not at `arrive`, since it is not a reinforcement.

Units (experience, motivation, rest):
- Spartans: `experience` 0.95, `motivation` 0.9 (honour, oracle), `rest` 0.8 on day 1 and 0.6 on day 3 (`fatigue` raised by days of combat) [S-derived, D values]
- Peloponnesian allies: `experience` 0.6, `motivation` 0.6, `rest` 0.7 [D]
- Thespians: `experience` 0.5, `motivation` 0.9 (stayed by choice, 7.222 [S]) [D]
- Thebans: `experience` 0.5, `motivation` -0.5 (held against their will, 7.222 [S]) [D]
- Phocians: `experience` 0.4, `motivation` 0.7 (homeland defence) [D]; `rest` 0.3 on day 3 (surprised at dawn) [D]
- Immortals: `experience` 0.9, `motivation` 0.6, `rest` 0.9 on day 1-2, 0.3 on flank column (night march) [D]
- Medes and Cissians: `experience` 0.4, `motivation` 0.3, `rest` 0.8 [D]

Orders (`script`), by day (design; sim clock):

Day 1 scenario:
1. `initial` (t=0, immediate): `greek_league` `hold`, `deploy` `lines`, `lines` 2, `formation` "hoplite_phalanx" [S-derived].
2. `at` "06:00": `medes` `attack` target [-10, 0], `style` "shock", `pace` "quick" [S 7.210].
3. `at` "06:00": `persian_archers` `bombard` target [0, 0], `distance` 200 [SEC].
4. `when` `Routed` `medes` frac 0.5: `immortals` `attack`, `discretionary` true (Persian reserve) [S 7.211 succession; D].

Day 2 scenario:
5. `at` "06:00": `immortals` `attack` target [-10, 0], `style` "shock" [S 7.211].
6. `when` `Engaged` `immortals` and `EnemyNear` `spartans` dist 20: `spartans` `feint` `distance` 30, `order` retreat; `when` `Routed` `immortals` frac 0.2 or the Spartans' turn: `spartans` `attack` (feigned flight turns to counter-attack) [S 7.211].
7. `when` `FatigueAbove` `spartans` value 0.7: `rotate_lines` `spartans` with `allies` in the first line (companies and nations) [S 7.212].
8. `at` "19:00" (lamp-lighting, evening): `flank_column` `move` with via waypoints (Ephialtes path), order `kind` "move", pace "walk", `immediate` false [S 7.215].

Day 3 scenario:
9. `at` "05:00": `phocians` `hold` (on the ridge) [S 7.217]; `flank_column` continues the march (arrives at the ridge at dawn) [S 7.217].
10. `when` `EnemyNear` `phocians` dist 50 (flank arrival): `phocians` `withdraw` to the peak; `phocians` `rally` [S 7.217-218].
11. `at` "05:30" (dawn): `greek_league` `leave_field` for `peloponnesians` (allies dismissed), `thespians` stay, `thebans` `surrender` on a `when` condition: `StrengthBelow` `greek_league` frac 0.5 [S 7.220-222].
12. `at` "09:00" ("market hour"): `persian_army` `attack` target [-10, 0] with `immortals` `attack` and `medes` `attack` [S 7.223].
13. `when` `Engaged` `spartans` and `StrengthBelow` `spartans` frac 0.6: `spartans` `attack` target [-40, 0] (sortie beyond the narrows), `style` "shock" [S 7.223].
14. `when` `LeaderLost` `spartans` (Leonidas killed): `spartans` `hold` on `kolonos_hill` (final stand) [S 7.224-225].

Doctrine notes:
- Greeks: `attack_style` "shock" (phalanx; no fire), `pursuit` "never" [D].
- Persian archers: `attack_style` "fire", `fire_range` 200 m, `volleys_before_charge` 2 [D].

Checkpoints (`checkpoints`):
- `greek_hold_d1` `ZoneHeld` zone `middle_gate` side greek `to` "08:00" (grade A) [S T1]
- `persian_losses_d1` `Losses` side persian min 0.02 max 0.05 at end of d1 (grade B) [D from T15]
- `greek_losses_d1` `Losses` side greek max 0.02 at end of d1 (grade B) [D]
- `phocians_bypassed` `Routs` command phocians `from` "05:00" `to` "06:30" frac 0.5 (grade A) [S T7]
- `allies_dismissed` `Contact` command peloponnesians `to` "07:00" `never` false (grade A) [S T8; implemented as leave-field order; checkpoint for the departure]
- `leonidas_killed` `LeaderKilled` command spartans `from` "09:00" `to` "12:00" (grade A) [S T11]
- `thebans_surrender` `Contact` command thebans `never` false; use `Routs` as proxy (grade B) [S T9]
- `final_stand_no_survivors` `Losses` side greek min 0.95 at end of d3 (grade A) [S T13]
- `greek_losses_total` `Losses` side greek absolute 2,000 +/- 300 at end of d3 (grade B) [SEC T14]
- `persian_to_greek_ratio` `LossRatio` a "persian" b "greek" min 1.0 max 5.0 (grade B) [SEC T16]
- `winner_persians` `Winner` side persian (grade A) [S]

Open questions for the team:
- Element granularity (men per element) and the library's Immortal count (10,000 vs 1,000-element).
- Whether to model the Greek wall as a `wall` terrain feature, and how wide the Middle Gate is in the sim.
- Whether Hydarnes is one command with two forces (Immortals and the flank column) or two commands.
- Whether to model the Persian mass as one `persian_army` or split by day.
