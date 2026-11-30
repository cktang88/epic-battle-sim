# Battle of Marathon (490 BC): Conduct, Forces and Simulation Parameters

Purpose: per-contingent conduct data and checkpoints for the epic battle simulator, mapped onto `crates/sim/src/scenario.rs`.

Research status: partial. Herodotus 6.102-117 was read only through secondary excerpts (Wikipedia, Livius and Perseus-derived summaries); the Greek text of 6.111-117 was **not** retrieved verbatim in this session. Krentz (2010), Lazenby (1993) and Hignett (1963) were **not** retrieved; their claims below come from secondary summaries or memory and are tagged. Tags: **[S]** sourced in a fetched text or summary, **[M]** modern scholarly reconstruction, **[D]** design assumption for the sim (no source gives this), **[UV]** unverified.


**Verification, 2026-11-30 (realism review).** Herodotus 6.109-117 has now been read in Godley's Loeb text. Verified **[V]**: the order of battle (6.111), the equal line lengths and the centre "a few ranks deep" (6.111, no number), the 8 stades and the run (6.112), the Persians receiving the charge in place (6.112), the long fight (6.113), the centre *broken* and pursued inland by the Persians and Sacae (6.113; section 4, phase 3 below understated this as a push), the wings letting the routed flee and drawing together on the centre (6.113), the pursuit to the sea and the ships (6.113-115), Callimachus and Stesilaus killed (6.114), seven ships taken (6.115), 6,400 / 192 dead (6.117). See `docs/research/grading/marathon.md` section 8 and `docs/research/review/marathon_review.md`.

---

## 1. Sources and reliability

| Source | Date | Use | Reliability |
|---|---|---|---|
| Herodotus 6.102-117 | c. 430s BC | Only contemporary-ish narrative. Deployment (6.111), distance "not less than 8 stadia" (6.112), run (6.112), centre defeat and wing envelopment (6.113-114), 6,400 Persian dead and 192 Athenian dead (6.117), fleet round Sounion (6.115), march back (6.120) | High for sequence, low for numbers; Persian army size not given |
| Pausanias 1.32; Plutarch *Aristides* 5 and *De Malignitate* | 2nd c. AD and later | 9,000 Athenians and 1,000 Plataeans [S] | Medium |
| Cornelius Nepos *Miltiades* 4 | 1st c. BC | 200,000 Persian infantry, 10,000 cavalry, 100,000 at Marathon [S] | Low |
| Justin 2.9 | 2nd c. AD | 600,000 Persians, 10,000 Athenians [S] | Low |
| Krentz, *The Battle of Marathon* (Yale 2010) | 2010 | Modern reconstruction; argues against heavy hoplite equipment weights and for a looser Athenian order than the standard phalanx model; discusses the trophy site and where the Persian line turned [M, via review summaries] | High (current standard monograph) |
| Lazenby, *The Defence of Greece 490-479 BC* (1993) | 1993 | Equipment-and-discipline argument for the Greek win [M, cited via summaries; not read] | High |
| Hignett, *Xerxes' Invasion of Greece* (1963) | 1963 | Persian numbers and fleet logistics [M, not retrieved] | Medium |
| Hanson, *The Other Greeks* / *Carnage and Culture* | 1989 / 2001 | Hoplite shock and othismos model; Krentz and van Wees dispute the strong form [M] | Medium (contested) |
| van Wees, *Greek Warfare: Myths and Realities* (2004) | 2004 | Equipment weights and the armour-run question [M, not retrieved] | High |
| Wikipedia "Battle of Marathon" (fetched) | current | Aggregates the above; the article itself is inconsistent on the fleet losses and on the march-back distance (see section 9) | Pointer only |

**Known conflicts to flag**
- Persian army: 20,000-25,000 infantry (modern consensus per the fetched article) versus 200,000-600,000 (ancient). Sim uses the modern band.
- Greek total: 9,000 Athenians plus 1,000 Plataeans (Pausanias, Plutarch, Nepos); Justin gives 10,000 Athenians.
- Running: Herodotus says the Greeks ran the approach; most moderns say only the last stretch, after the archers' beaten zone, was run (see section 4).
- Persian cavalry: Herodotus does not describe its presence in the action. The Suda gloss "without cavalry" (cited in the fetched article) supports the theory that cavalry had already left for the fleet; other readings say it was absent from terrain or was re-embarking. **[UV]**
- Thinned centre: Herodotus 6.111 says the Athenian line was extended to match the Persian front and the centre was thin. The four-rank centre and eight-rank wings is a reading of the 6.111 text in a scholarly note, not an explicit statement. Whether it was deliberate envelopment or a response to front length is disputed (Krentz and others). **[UV]**
- Date: 12 September 490 BC is the conventional date in the fetched article; other proposals (August) exist. The sim should not depend on the calendar date.

---

## 2. Order of battle

### 2.1 Greek side (Athens and Plataea)

Herodotus does not give an Athenian number. Pausanias, Plutarch and Nepos give 9,000 Athenian hoplites and 1,000 Plataeans [S]. Athenian army at about 3% of population (about 315,000 for Attica, fetched article) [S via article].

| Contingent | Leader | Strength | Equipment | Depth | Frontage | Position |
|---|---|---|---|---|---|---|
| Athenian tribes, central pair: **Leontis** (under Themistocles per tradition) and **Antiochis** (under Aristides per tradition) | Themistocles, Aristides (tribal taxeis; Herodotus does not name every tribal commander) [S for the tradition; M for the attribution] | ~1,800 (2 x ~900) [D from 9,000/10 tribes] | Hoplite: aspis, dory (about 2.4 m), bronze cuirass, bronze or Corinthian-style helmet, greaves in some | **4 ranks** (6.111 reading, [M]) | ~450 files x ~1 m = ~450 m | Centre of the Greek line |
| Athenian tribes, 8 wing tribes (Aiantis, Akamantis, Erechtheis, Kekropis, Oineis, Hippothontis, Aigeis, Pandionis, as per the usual list [M]) | Callimachus (polemarch) on the right; other tribal taxeis [S: Callimachus on right] | ~7,200 (8 x ~900) [D] | As above | **8 ranks** [M] | ~512 files each side, two wings total ~1,000 m [D] | Right wing under Callimachus; left wing of Athenians adjoining Plataeans |
| **Plataeans** | Commander not named in the 6.111 excerpt used here [UV] | ~1,000 [S: Pausanias/Plutarch] | Hoplite | Assumed 8 [D] | ~100-150 m (about 100-150 files) [D] | **Far left wing**, last in line [S: 6.111 excerpt, Plataeans on the left] |

Note on frontage: the sum (450 m centre + two wings) gives roughly 1.4-1.5 km, consistent with "the Greeks extended their line to match the Persians" (6.111, [S]) and with the 1.48 km approach distance (section 3). Treat the total as the design constraint, not the per-tribe split.

Greek cavalry and archers: none at Marathon (Herodotus 6.112 says the Persians were astonished that the Greeks ran "without cavalry or archers"). [S]

### 2.2 Persian side

| Contingent | Leader | Strength | Equipment | Depth | Frontage | Position |
|---|---|---|---|---|---|---|
| Persian infantry (main line) | Datis and Artaphernes (joint command, per Herodotus 6.94 [S]) | 20,000-25,000 infantry [M consensus] | Wicker shields (gerron), short spears, bows, little or no metal armour in the front rank, lighter than hoplites [M] | Unknown; sim default **8 ranks** [D] | Matches Greek front, ~1.5 km [D] | Centre and most of the line |
| **Sakae** (Scythian-type horse-and-foot allied contingent named in 6.113 as in the centre with the Persians) | Unknown [UV] | Share of the centre; not separately sized [UV] | Light, bow and axe-type weapons (general Sakae description) [M] | Unknown [UV] | Within the centre | **Centre** with Persians (6.113 [S]) |
| Persian cavalry | Unknown | ~1,000 (modern estimate) [M] | Light horse and archers | - | Not engaged on the field [M] | Not on the field at the time of the charge (see section 1) |
| Persian fleet (600 triremes, 6.95 [S]) | Datis/Artaphernes [S] | Rowers and marines, unknown, separate from the army [M] | - | - | - | Beach and ships at Marathon bay; sails for Athens after the battle (6.115 [S]) |

Persian allied contingents (Ionians and Aeolians) sailed with the fleet and are not described as fighting at Marathon (fetched article) [S].

---

## 3. Terrain

| Feature | Value | Tag |
|---|---|---|
| Plain width along the battle front | ~1.5 km | [M] |
| Distance between the two lines at the start of the advance | "not less than 8 stadia" = ~1.48 km (Attic stadion ~185 m) | [S 6.112] |
| Beaten zone (archer effective range, assumed) | ~200 m before the Persian line | [M] (fetched article: "about 200 metres") |
| Marsh | Near the Persian rear and the shore; Pausanias reports men drowning in it while fleeing (no size given) | [S Pausanias] |
| Hills | Athenian camp on the spur of Mt Agrieliki; hills between the plain and Athens | [M] |
| Marathon bay | Persian fleet anchored at the bay; Athens about 27 km to the south-west | [S: fetched article gives ~27 km] |
| Shore side | Persian fleet is on the east, Athenian side on the west/south-west | [M] |

**Coordinates (sim convention, metres).** Origin at the Greek centre on the start line. x east, y north. Greeks at y = 0 facing north; Persians at y = +1480 facing south.
- Greek start line: y = 0, x from -740 (left end, Plataeans) to +740 (right end, Callimachus) [D from 1.48 km frontage].
- Persian line: y = +1480, x from -740 to +740, centre at x = 0.
- Persian marsh and shore: x > 400, y > 1000 (north-east) [D].
- Athens: bearing 225 from the Greek centre, about 27 km [D].

---

## 4. Timeline and conduct

Herodotus gives no clock times. All times are sim assumptions unless marked [S].

### Phase 0: Deployment and waiting (before the advance)
- Greeks hold their position in the hills and the Persians deploy on the plain.
- The Athenian line is extended to match the Persian front (6.111 [S]); centre thinned, wings thickened (section 2) [M].
- Herodotus states the Athenian strategoi were divided in opinion; Miltiades persuaded the polemarch Callimachus (vote) to fight [S 6.109-110, recalled from text, check]. Herodotus also says the Greek generals took the command on alternate days, which the fetched article calls "undoubtedly problematic" [M].
- **Duration:** several days of waiting in the hills (Herodotus, per the fetched article) [S]; the **battle day** itself is sim-start.

### Phase 1: Advance to the beaten zone (T+0 to ~T+8 min)
- Greeks march at walk pace over the first ~1,280 m.
- Pace [D]: walk ~1.2 m/s, so 1,280 m takes about 18 min. Herodotus does not give this split. "Ran" in 6.112 [S] is read by most moderns as applying only to the final stretch [M].

### Phase 2: The run (~200 m, T+18 to ~T+20 min)
- Run over the last ~200 m (beaten zone) at ~2.5-3 m/s, about 70-80 s of exposure at pace [D].
- Herodotus 6.112: Persians thought it was madness to run "without cavalry or archers" [S]. Charge is the first Greek run in recorded battle [S via fetched article].
- Persian archers engage at range; arrows penetrate lightly (shields and armour) [M].
- **Archery exchange duration:** about 1-2 min under fire [D], with a few casualties per file [D]; no source gives volumes.

### Phase 3: Contact and centre collapse (T+20 to ~T+35 min)
- Contact in the centre first. The thin Athenian/Plataean-centre (4 ranks) is pushed back by the Persian centre and Sakae (6.113 [S]).
- Centre broken and pursued inland: "the foreigners prevailed and broke the Greeks, pursuing them inland" (6.113 [V], Godley). It was a rout of the centre, not a fighting withdrawal.
- **Checkpoint:** centre loses ground ~200-400 m before the wing turn (sim design target; no source gives the figure) [D].

### Phase 4: Wing envelopment (T+35 to ~T+90 min)
- Athenian right (Callimachus, 8 deep) and left wing (Athenian and Plataean) defeat the Persian flanks (6.113 [S]: "on each wing the Athenians and Plataeans prevailed").
- Both wings turn inward and attack the Persian centre from the flanks [S per summary: "the wings surrounded the Persians"].
- Callimachus killed (polemarch, fetched Wikipedia citation) [S].
- Duration estimate: 60-90 min [D].

### Phase 5: Rout and pursuit (T+90 to ~T+120 min)
- Persians break in the centre and on the flanks. Herodotus 6.114-116 [S]: they fled to the ships; the Athenians pursued to the shore and fought at the ships.
- Pursuit to the marsh and the shore; Pausanias records drowning [S].
- Seven ships captured or damaged (sources disagree; fetched article says both "captured" and "sunk") [UV].

### Phase 6: Fleet and march back (afternoon)
- Persian fleet sails round Cape Sounion toward Athens (6.115 [S]).
- Athenians march back to Athens ~40 km (fetched Wikipedia) [S], arriving before the fleet and in time to make the fleet turn away (6.115-120) [S]. Note the article's discrepancy: 27 km (approach) versus 40 km (march back) [S].
- Aristides' two central tribes stay to guard the battlefield [S].
- The Spartans arrive the next day (6.120) [S].

Total field battle: about 2-3 h [D] (no source gives this; the sim should treat it as a design estimate).

---

## 5. Casualties and phases

| Item | Value | Tag |
|---|---|---|
| Persian dead on field | 6,400 (counted) | [S 6.117] |
| Persian dead in marsh and at ships | Unknown; not quantified | [UV] |
| Athenian dead | 192 | [S 6.117] |
| Plataean dead | Not stated in Herodotus; sim placeholder 10-20 | [UV] |
| Other modern claims | 1,000-2,000 killed (Krentz, per fetched Wikipedia; side unclear) | [UV] |
| Persian : Athenian dead ratio | About 33:1 (6,400 : 192) [S-derived] | |

Casualties by phase (sim targets, design estimate):
- Phase 2 (run, archery): under 2% of Greek strength, mostly unit-edge casualties [D].
- Phase 3 (centre contact): Persian centre casualties 15-25% of the centre [D].
- Phase 4 (wings): most Persian dead [D: 60-70% of the total].
- Phase 5 (rout): remaining Persian dead [D: 20-30%].
- Greek dead: concentrated in phases 2-3 and the centre; wing casualties light [D].

**Cause:** Greek losses mostly from missile fire during the run and from melee at the centre; Persian losses from melee in the wings and from pursuit in the rout (marsh and shore) [M].

---

## 6. Leaders and how they mattered

- **Miltiades** (Athenian strategos): Herodotus credits him with the decision to fight and with the deployment; former Chersonese tyrant with Persian experience [S 6.103-104]. He is described as the key advocate for battle over waiting for Sparta [S]. Sim: high skill, high initiative, high aggression, moderate caution (persuaded the vote).
- **Callimachus** (polemarch, casting vote): commands the right wing and dies in the battle [S 6.109-111, 6.117]. Sim: leads from front (died), high charisma.
- **Aristides and Themistocles** (tribal commanders of the centre, tradition [M]): command the thinned centre. Sim: centre commander should have low aggression and high obedience (they were ordered to hold the thin centre).
- **Datis and Artaphernes** (Persian joint commanders): Datis commanded the expedition [S]. They chose to land on the plain and to fight with the army not in fortified camp. Sim: moderate skill, moderate caution, no personal courage requirement.
- **Persian leader of the centre / Sakae**: unknown [UV]. Sim should use a nominal leader with the Persian centre aggression 0.6.

---

## 7. Troop condition

| Item | Greek | Persian | Tag |
|---|---|---|---|
| Sleep / rest | Rested in hills, several days of waiting (fresh) [M] | Fresh, sailed then landed [M] | [M] |
| March | Approach from the camp ~1.5 km [S-derived] | Landed and deployed (no long march) [M] | [M] |
| Motivation | High: defending the homeland, Athenian citizens and Plataean allies [D] | Lower: expeditionary army, Eretrian and Ionian context [M] | [D] |
| Experience | Veterans of Athenian campaigns (Marathon is among the first hoplite-style charges); Miltiades had Persian experience [M] | Mixed levies; some experienced cavalry absent [M] | [M] |
| Equipment | Full hoplite kit (aspis, dory, cuirass, helmet) | Wicker shield, short spear, bow, lighter armour | [M] |

---

## 8. Validation checkpoints (per phase, with tolerance)

| ID | Checkpoint | Tolerance | Tag |
|---|---|---|---|
| M1 | Greek front width at start ~1,400-1,600 m; matches Persian front | +/-10% | [M, D] |
| M2 | Advance distance to Persian line 1,480 m | +/-100 m | [S 6.112 "8 stadia"] |
| M3 | Run phase starts within 150-250 m of the Persian line | +/-50 m | [D from beaten zone] |
| M4 | Greek centre frontage 4 ranks; wings 8 ranks | exact (design) | [M] |
| M5 | No Persian cavalry contact in the centre or wings | fraction of cavalry engaged < 5% | [M] |
| M6 | Centre gives ground 200-400 m before wings turn | +/-100 m | [D] |
| M7 | Wing envelopment complete 60-90 min after contact | +/-30 min | [D] |
| M8 | Persian rout starts at the centre, then flanks, within 30 min of wing turn | +/-15 min | [D] |
| M9 | Persian dead on field 5,000-6,500 | band | [S 6.117 6,400] |
| M10 | Athenian dead 150-250 | band | [S 6.117 192] |
| M11 | Persian : Athenian dead ratio 20:1 to 40:1 | band | [S-derived] |
| M12 | Fleet departs after rout; Greeks reach Athens before the fleet | ordering | [S 6.115] |
| M13 | Greek wing routs do not extend past the centre's rear (wings do not overrun) | ordering | [D] |

---

## 9. Scholarly disagreements (summary)

1. **Running distance**: whole 1.48 km (Herodotus wording) versus only the last ~200 m (most moderns, including the fetched article's reading). Sim should use the split as an assumption and vary it.
2. **Centre thinning**: deliberate double envelopment (Lazenby-style reading, [M]) versus response to front length (Krentz-style reading, [M]). Sim parameter: centre depth and deliberate envelopment flag.
3. **Persian cavalry**: absent because on ships (Suda gloss, [UV]) versus absent because of terrain (marsh, hills, [M]).
4. **Greek equipment weight**: Krentz argues the standard view overestimates hoplite armour burden (fetched review summaries); this matters for whether the run was feasible.
5. **Army size**: 20-25k (modern consensus) versus 60k (middle) versus 90k+ (Meier) [M]. Fleet capacity is the constraint argument.
6. **Fleet timing**: attempted Athenian capture before the battle (some historians) versus after (Herodotus) [UV].
7. **Athenian march-back distance**: 27 km (approach) versus 40 km (march back) in the same fetched article [UV].

---

## 10. Simulation parameters (schema mapping)

Scenario header (proposed):
- `name`: "Marathon 490 BC"; `era`: "ancient"; `start`: "08:00" (clock assumption; no source) [D]; `duration_h`: 3.0; `dt`: 2.0; `seed`: fixed.
- `libraries`: ["ancient"] (unit types used: athenian_hoplite, greek_hoplite, persian_levy, persian_sparabara, greek_light, horse_archer as the Sakae stand-in [D]).
- `weather`: `ground_wet`: 0.1-0.2 (dry plain assumed) [D]; `wind_speed`: 2.0; `temp_c`: 22 [D]; `sunrise`: "05:00" (use default unless set).

Sides:
- `athens` (id "greek"): `retreat_bearing`: 225 (Athens); `army_break`: 0.45 (default); `doctrine.attack_style`: "shock"; `doctrine.pursuit`: "limited" (Athenian wings) [D]. `reputation`: 0.2 (defending homeland) [D].
- `persia` (id "persian"): `retreat_bearing`: 60 (shore and fleet); `army_break`: 0.40 (fleet offers an exit) [D]; `doctrine.attack_style`: "fire" with `fire_range`: 180 (arrow fire) and `volleys_before_charge`: 1 [D].

Leaders (0-1 values; design):
| Command | Leader | skill | aggression | initiative | caution | charisma | obedience | courage | leads_from_front |
|---|---|---|---|---|---|---|---|---|---|
| Athenian army | Miltiades | 0.85 | 0.80 | 0.85 | 0.30 | 0.70 | 0.75 | 0.80 | false |
| Right wing (8 tribes) | Callimachus | 0.60 | 0.75 | 0.50 | 0.35 | 0.70 | 0.80 | 0.90 | true (died) |
| Centre (2 tribes) | Themistocles/Aristides (tradition) | 0.70 | 0.45 | 0.50 | 0.50 | 0.60 | 0.90 | 0.75 | false |
| Plataeans | (unnamed) | 0.50 | 0.70 | 0.40 | 0.40 | 0.60 | 0.85 | 0.90 | false |
| Persian army | Datis | 0.55 | 0.50 | 0.30 | 0.60 | 0.50 | 0.60 | 0.60 | false |
| Persian centre (Persians + Sakae) | nominal | 0.40 | 0.60 | 0.40 | 0.40 | 0.40 | 0.70 | 0.50 | false |

Note: `leader.successor` for Callimachus: "Miltiades" [D].

Command tree (sketch):
- `greek_army` (echelon "army", side greek, leader Miltiades)
  - `athens_centre` (echelon "centre", leader Themistocles/Aristides): units `athenian_hoplite`, count 18 elements (2 tribes x ~900 men at 100 men per element), men 100, `ranks`: 4, `line`: [[-230, 0], [230, 0]]
  - `athens_right` (echelon "wing", leader Callimachus): units `athenian_hoplite`, count 36 elements (4 tribes x 900), men 100, facing 0, `ranks`: 8, `line`: [[230, 0], [740, 0]]
  - `athens_left` (echelon "wing", leader unnamed tribal taxeis): units `athenian_hoplite`, count 36 elements (4 tribes x 900), men 100, `ranks`: 8, `line`: [[-615, 0], [-230, 0]]
  - `plataeans` (echelon "wing", far left): units `greek_hoplite` (Plataeans are not a separate library type), count 10, men 100, `ranks`: 8, `line`: [[-740, 0], [-615, 0]]
  - Frontage check: 8 ranks x 100 men = 12.5 m per element, so 36 elements = 450 m against a 385 m line (compressed; use `frontage` or `gap` to fit). The 4-rank centre gives 25 m per element, so 18 elements = 450 m against a 460 m line. Adjust counts or the lines when the library element size is confirmed.
- `persian_army` (side persian, leader Datis)
  - `persian_centre` (leader nominal): units `persian_sparabara` count 10, men 100, `ranks`: 8, `line`: [[-200, 1480], [200, 1480]], `facing`: 180; plus `persian_levy` count 6 for Sakae stand-in [D]
  - `persian_left` (leader nominal): `persian_levy` count 10, men 100, `ranks`: 8, `line`: [[-740, 1480], [-200, 1480]]
  - `persian_right`: `persian_levy` count 10, men 100, `ranks`: 8, `line`: [[200, 1480], [740, 1480]]

Element granularity: one element per 100 men is a design assumption. Check the library before finalising counts.

Unit groups (experience, motivation, rest):
- Athenian hoplites: `experience` 0.6 (campaign veterans, not all), `motivation` 0.7 (defending homeland), `rest` 0.8 (rested in hills, but up before dawn) [D].
- Plataean hoplites: `experience` 0.5, `motivation` 0.8, `rest` 0.8 [D].
- Persian sparabara and levies: `experience` 0.3, `motivation` 0.3 (expeditionary), `rest` 0.8 [D].
- Command defaults: `experience` 0.5, `motivation` 0.5, `rest` 0.8.

Orders (`script`), with `at` times relative to the `start` clock (design):
1. Initial (t=0, `initial` immediate): `greek_army` order `hold`, deploy `lines` no (2 lines: centre and wings), formation `hoplite_phalanx`.
2. `at` "08:00" (+0): `greek_army` `attack` target [0, 1480] (`pace`: "walk" for first 1,280 m), via [[0, 1280]]. This is the march; not a run.
3. `when`: `EnemyNear` `athens_centre` dist 200 -> `athens_centre` `attack` `pace` "run" (dromos for the last 200 m). The whole Athenian line runs at the same trigger; the wings run too.
4. `when`: `Engaged` `athens_centre` -> `athens_right` and `plataeans` `attack` with `pursue`: false (keep line to flank the centre); `style` "shock" [D].
5. `when`: `Routed` `persian_centre` frac 0.3 -> `athens_right` and `plataeans` `attack` target `persian_centre` "discretionary" wheel inward [D].
6. `when`: `Routed` `persian_right` frac 0.5 -> `athens_right` `pursue`: true (limited pursuit), then `Hold` after 20 min [D].

Doctrine notes:
- Greek shock: `attack_style` "shock", `pursuit` "limited" for wings, "never" for centre [D].
- Persian `fire` with `fire_range` 180 m: Persian archers halt at 180 m and fire before the Greek run [D].

Checkpoints (`checkpoints`), with grade:
- `losses_persian_side` `Losses` side "persian" min 0.10 max 0.25 at end (grade A) [D]
- `losses_athens` `Losses` side "greek" max 0.02 at end, absolute 192 +/- 50 (grade A) [S]
- `loss_ratio` `LossRatio` a "persian" b "greek" min 20 max 40 (grade B) [S-derived]
- `winner_athens` `Winner` side "greek" (grade A) [S]
- `centre_contact` `Contact` command "athens_centre" to 20 min (grade B) [D]
- `persian_army_breaks` `ArmyBreaks` side "persian" from 0:30 to 2:30 (grade A) [D]
- `callimachus_killed` `LeaderKilled` command "athens_right" window (grade C; Herodotus-consistent) [S]
- `cavalry_absent` `Contact` command "persian_cavalry" never (grade B) [M]

Zones (suggested): `marsh` (key) at x 400-800, y 1000-1500 [D]; `shore` at x > 700, y > 1300 [D].

Open questions for the team: confirm the library element granularity (men per element), decide the centre-thinning option (deliberate versus response), and whether the Persian cavalry is present or absent.
