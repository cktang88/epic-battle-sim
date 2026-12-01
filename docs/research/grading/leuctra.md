# Grading reference: Leuctra (6 July 371 BC)

Companion to `scenarios/leuctra.json` and `docs/research/conduct/leuctra.md`. Format follows `docs/research/grading/cannae.md`. The scenario JSON has not been edited.

Source status. The primary texts are taken from the conduct doc's record of its fetched translations: Xenophon *Hellenica* 6.4.2-17, Plutarch *Pelopidas* 17-23, Diodorus 15.51-56, Pausanias 9.13. I re-checked none of them here and ran no web searches, since the conduct doc already covers the gaps. Its note applies: the Xenophon sub-section numbers may be off by one. Tags: [S] = in a fetched primary text (as recorded in the conduct doc); [D] = design assumption; [M] = modern reconstruction.

Starting strength, from the JSON (count x men):
- Boeotian side (`boeotian`): `theban_column` 1 x 3,700 = 3,700; `sacred_band` 1 x 300 = 300; `boeotian_right` 5 x 500 = 2,500; `boeotian_cav` 2 x 400 = 800. **Total 7,300** (matches the JSON description).
- Spartan side (`spartan`): `spartan_army` = `lac_left` 800 + `spartiates` 700 + `lac_right` 800 = **2,300** (the Lacedaemonian wing); `spartan_allies` 7 x 1,000 = 7,000; `spartan_cav` 2 x 500 = 1,000. **Total 10,300.**

---

## 1. Aims of each side

### Boeotians (Epaminondas, with the Theban column)

- **Decision to fight.** The seven boeotarchs divide; the vote to fight carries, Epaminondas pressing it. Diod. 15.53.3 [S] (4:3); Paus. 9.13.6-7 [S] (3:3, then Brachyllides' vote).
- **Shape of the attack.** The best troops go on one wing, with Epaminondas in person; the weaker wing is told to avoid battle and withdraw gradually. Diod. 15.55.2 [S] ("intending to give to the finish with them himself"; oblique formation).
- **Direction.** Plutarch has the phalanx drawn "obliquely towards the left", i.e. away from the Spartan centre towards the Spartan right. Plut. *Pel.* 23.1 [S].
- **Target.** The column is aimed at "that part of the army which was around the king". Xen. 6.4.12 [S, per conduct doc].
- **Pace.** The column runs at the last stretch. Diod. 15.55.3 [S] ("double-quick").
- **Sacred Band.** Pelopidas moves out at the run, before the Spartan wing has extended or closed. Plut. *Pel.* 23.2 [S].
- **Cavalry.** The Boeotian horse is posted in front of the phalanx and rides at the Spartan horse. Xen. 6.4.10 [S].

### Lacedaemonians (King Cleombrotus)

- **Decision to fight.** The king is pushed to fight by opinion at home, and his army fights. Xen. 6.4.5 [S]; the vote is recorded at Diod. 15.53.3 and Paus. 9.13.6-7 [S].
- **Aim.** To hold the field and fight the enemy from the front. The king leads the army against the Boeotians. Xen. 6.4.13 [S].
- **Manoeuvre.** Open out the right to outflank and envelop the Boeotian column. Plut. *Pel.* 23.1-2 [S] ("to surround Epaminondas and envelop him"). Diodorus has both wings in a crescent. Diod. 15.55.3 [S]. The two descriptions may be one manoeuvre [M] (conduct doc section 9.5).
- **Hold the line.** The Spartan dead sell their ground without breaking formation. Diod. 15.56.2 [S] ("at first, as they gave ground they would not break their formation").
- **Allies.** Unwilling; the left is not committed. Xen. 6.4.15 [S] ("without heart for fighting"); Paus. 9.13.9 [S] (allies "giving way wherever the enemy attacked").

### Where the sources disagree on aims

Xenophon never names Epaminondas or Pelopidas in the fight; the Boeotian aim is drawn from Diodorus and Plutarch alone. Diodorus has no cavalry action (conduct doc section 1). The sim therefore treats the Boeotian aim as attested in outline (weak right held back, strong left strikes) and the Spartan aim as attested in outline (king's wing to envelop, left unwilling).

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | All four sources agree on a Boeotian victory and on the Spartan right/king's wing being broken (Xen. 6.4.14; Diod. 15.56.2; Plut. *Pel.* 23.2; Paus. 9.13.10). This is the most reliable thing in the set. |
| position | **2** | Relative positions are well sourced: the Boeotian left (east) strikes the Spartan right (east), the Boeotian right is refused (Diod. 15.55.2; Plut. 23.1), and the Spartan right is pushed back to the camp across the trench (Xen. 6.4.14). But no source gives metres, and the frame (650 m between lines, tolerances, the x of each unit) is [D]. Weighting 3 would give the design frame more force than the sources do. |
| event | **1** | The order cavalry, then column, then Spartan right, then left is sourced (Xen. 6.4.13-14; Plut. 23.2), but only Xenophon has the cavalry action and Diodorus omits it. No ancient source gives a clock time for the battle; the sim starts at 13:00 [D], and all checkpoint times are [D]. |
| losses | **2** | The bands are reliable (Spartan dead about 1,000, the Spartiates about 400 of 700, Boeotians 47 to about 300), but point values conflict. Xenophon, Pausanias and Diodorus differ by a factor of four on Spartan dead (Xen. 6.4.15 "almost a thousand"; Paus. 9.13.12 "more than a thousand"; Diod. 15.56.4 "more than four thousand"). Weight held at 2 for that reason. |
| leaders | **2** | Cleombrotus's mortal wounding is attested (Xen. 6.4.13; Diod. 15.55.5; Paus. 9.13.10), and Epaminondas survives (Paus. 9.13.11, post-battle burial order). But Xenophon says Cleombrotus was carried off alive, which conflicts with Diodorus' death on the field. Deinon, Sphodrias and Cleonymus fall only in Xenophon (6.4.14). Leader effects in the sim are not well tested by the sources. |

**Ready-to-paste:** see Section 6.

---

## 3. Position checkpoints

### Coordinate frame

- x is east, y is south, and facing 0 is north (conduct doc section 3). Boeotians sit north (y ~1130-1340) and face south (`facing` 180). The Spartan line is south (y ~1810-1906) and faces north (`facing` 0). For both sides, the right is east: the Spartan right (`spartiates` x 1614, `lac_right` x 1670) is opposite the Boeotian left (`theban_column` x 1614).
- Lines: Boeotian refused right at y 1130 (`boeotian_right`); column start y 1225; Boeotian horse y 1340. Spartan horse y 1810; Spartan phalanx front y 1906 (`lac_left`, `spartiates`, `lac_right`); Peloponnesian allies y 1900 (x 793-1468).
- Trench: `map.features` line at y 2230, x 600-2300. Camp zone: `spartan_camp`, centre (1300, 2450), 1,600 x 400, so y 2250-2650 and x 500-2100.
- The sim anchor for a unit is assumed to be its centre. This is a [D] assumption to confirm against the engine. For a column 50 ranks deep (50 m), the centre sits about 25 m behind the front.

### Checkpoints

```json
{"id": "column_meets_spartan_front", "grade": "B", "kind": "position", "command": "theban_column", "at": "13:10", "pos": [1613.8, 1850], "tol": 120, "desc": "The Theban column's centre is at the Spartan front at the east end, where its front has met the Spartan horse-screen and the Spartiates. Xen. 6.4.13 (the Theban companies charge once the horse has gone); Diod. 15.55.3 (double-quick); Plut. 23.2. Derivation: Spartan phalanx front y 1906, horse screen y 1810; column front reaches the line near y 1880, centre about 25 m behind it, so about 1850-1880. x is the column's own oob x (1613.8), which is straight ahead and matches the Spartan king's position. Time 13:10 is [D] (no source gives a clock time). The tolerance covers a few minutes of walk versus run pace."}
```

```json
{"id": "spartan_horse_falls_on_phalanx", "grade": "B", "kind": "position", "command": "spartan_cav", "at": "13:15", "pos": [1613.8, 1885], "tol": 90, "desc": "The beaten Lacedaemonian horse falls back into its own hoplites before the phalanxes meet. Xen. 6.4.13 ('they had fallen foul of their own hoplites'). Derivation: horse line at y 1810 and phalanx front at y 1906 (oob), 96 m apart; the retreat closes that gap, so the horse ends just in front of the phalanx at about 1885. x is the centre of the horse line (1543.8 to 1683.8). The source gives the direction, not the distance; tol 90 covers the horse's depth. Time sits inside spartan_cav_first (13:00-13:25)."}
```

```json
{"id": "refused_wing_holds_back", "grade": "C", "kind": "position", "command": "boeotian_right", "at": "13:30", "pos": [1424.8, 1080], "tol": 120, "desc": "The refused Boeotian centre and right stays out of the fight and ends north of its start line (y 1130). Diod. 15.55.2-3 ('avoid battle', 'withdraw gradually as the enemy attacks'). No source gives a distance withdrawn, so the point 1080 and tol 120 (960-1200, which includes the start line) are [D]; grade C for that reason. x is the centre of its line (1312.3 to 1537.3)."}
```

```json
{"id": "allies_cross_trench", "grade": "B", "kind": "position", "command": "spartan_allies", "at": "14:00", "pos": [1300, 2300], "tol": 250, "desc": "The Spartan left (Peloponnesian allies) gives way and crosses the trench in front of the camp. Xen. 6.4.14 ('crossed the trench which chanced to be in front of their camp'); Paus. 9.13.9 (allies giving way). Derivation: trench at y 2230; camp zone y 2250-2650 and centred at x 1300 (`spartan_camp`). The point is just south of the trench at the camp's centre x. Time is inside spartan_army_breaks (13:15-15:00) and is [D]."}
```

```json
{"id": "right_pushed_back", "grade": "C", "kind": "position", "command": "lac_right", "at": "13:45", "pos": [1670, 2000], "tol": 150, "desc": "The outer Lacedaemonian mora, beside the Spartiates, is pushed back south from its 1906 line toward the camp. Xen. 6.4.14 ('the right wing was being pushed back'); Diod. 15.56.2 (gave ground, not breaking formation). The direction is sourced; the distance is not, so the centre of 100 m back and tol 150 are [D]. x is its oob centre (1670). Time is inside spartan_right_routs (13:05-14:30)."}
```

---

## 4. Killed checks

Each fraction is killed / starting strength from Section 0 of this file (the JSON `count` x `men`).

```json
{"id": "spartan_side_dead", "grade": "B", "kind": "losses", "side": "spartan", "count": "killed", "min": 0.08, "max": 0.12, "desc": "Spartan side dead about 1,000 Lacedaemonians (Xen. 6.4.15 'almost a thousand'; Paus. 9.13.12 'more than a thousand') plus few allies (Paus. 9.13.11). Arithmetic: 900 / 10,300 = 0.087; 1,200 / 10,300 = 0.117. Diodorus' 'more than four thousand' (15.56.4) would be 0.39 and is excluded (Loeb note, conduct doc section 1)."}
```

```json
{"id": "lacedaemonian_wing_dead", "grade": "B", "kind": "losses", "command": "spartan_army", "count": "killed", "min": 0.36, "max": 0.50, "desc": "The Lacedaemonian wing (lac_left + spartiates + lac_right = 2,300). Xen. 6.4.15 'almost a thousand', all Lacedaemonian, so allies are excluded. Arithmetic: 900 / 2,300 = 0.39; 1,000 / 2,300 = 0.43; 1,150 / 2,300 = 0.50. Upper bound allows Paus. 9.13.12 'more than a thousand'."}
```

```json
{"id": "spartiates_dead", "grade": "B", "kind": "losses", "command": "spartiates", "count": "killed", "min": 0.50, "max": 0.65, "desc": "About 400 of some 700 Spartiates fall (Xen. 6.4.15). Arithmetic: 400 / 700 = 0.571; band 0.50-0.65 is 350-455 men, which allows Xenophon's 'about'."}
```

```json
{"id": "boeotian_side_dead", "grade": "B", "kind": "losses", "side": "boeotian", "count": "killed", "min": 0.005, "max": 0.05, "desc": "Boeotian dead 47 (Paus. 9.13.12) to about 300 (Diod. 15.56.4) of 7,300. Arithmetic: 47 / 7,300 = 0.006; 300 / 7,300 = 0.041. Xenophon gives no Boeotian figure. Covers the same range as the existing boeotian_losses (grade A, max 0.06)."}
```

```json
{"id": "spartan_allies_dead", "grade": "B", "kind": "losses", "command": "spartan_allies", "count": "killed", "min": 0.0, "max": 0.04, "desc": "Allies took up few dead, and some took up none (Paus. 9.13.11); Xen. 6.4.15 says they fought without heart. Arithmetic: 0.04 x 7,000 = 280 at most. Matches the existing allies_light (max 0.04)."}
```

Not graded: no source gives a dead count for `theban_column`, `sacred_band` or `boeotian_right` alone. The refused wing is said to avoid battle (Diod. 15.55.2), which suggests few losses, but that is not a number.

---

## 5. Leaders

- Cleombrotus: keep `cleombrotus_falls` (grade A, `leader_killed`, 13:05-15:00). Xenophon says he was carried off alive (6.4.13), and Diodorus has him dying of many wounds on the field (15.55.5). Both fit a `leader_killed` check that counts death, which the conduct doc also uses.
- Epaminondas: keep `epaminondas_lives` (grade B, `never`). Pausanias 9.13.11 has him supervising the burial order after the battle.
- Deinon, Sphodrias and Cleonymus (Xen. 6.4.14): sourced in Xenophon only. Not graded as separate checks.

---

## 6. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 1, "losses": 2, "leaders": 2, "note": "All four sources agree on a Boeotian victory and on the Spartan king's wing being broken, so objective carries the most weight. Relative positions are sourced (the left-wing column strikes the Spartan right, the Boeotian right is refused, the Spartan right is pushed back over the trench), but the metres and clock times are design, so position and event sit below objective. Losses are graded as bands, not point values: Xenophon's about 1,000 Lacedaemonian dead and about 400 of 700 Spartiates against Pausanias and Diodorus; Boeotians 47 to about 300. Cleombrotus's death is attested by two sources, though Xenophon says he was carried off alive."}}
```

---

## Disposition keyframes (realism review, 2026-11-30)

Read for this review:
- Xenophon *Hell.* 6.4.8-15, in Brownson's Loeb (Perseus TEI). Tagged **[V]**.
- Diodorus 15.55-56, in Oldfather's Loeb (LacusCurtius). Tagged **[V]**.

Plutarch *Pel.* 23 could only be fetched as a summary with one short quotation, so it stays **[S]**.

### Verified points
- **Xen. 6.4.10 [V]:** the space between the armies was a plain. The Lacedaemonians posted their horsemen in front of their phalanx, and the Thebans did the same opposite them. The Theban horse was well trained; the Spartan horse was "exceedingly poor".
- **6.4.12 [V]:** the Lacedaemonians were "not more than twelve men deep". The Thebans were massed "not less than fifty shields deep", aimed at "that part of the army which was around the king".
- **6.4.13 [V]:** before the troops even saw Cleombrotus advancing, the horse had met. The Spartan horse was quickly worsted, and in its flight it fell foul of its own hoplites while the Theban companies charged. Cleombrotus's men were at first winning.
- **6.4.14 [V]:**
  - after Deinon, Sphodrias and Cleonymus fell, the king's people gave way "under the pressure of the Theban mass";
  - the left, seeing the right pushed back, gave way;
  - they crossed "the trench which chanced to be in front of their camp" and grounded arms "at the spot from which they had set forth", on the slope of a hill.
- **6.4.15 [V]:** almost 1,000 Lacedaemonians and about 400 of 700 Spartiates died. The allies were without heart.
- **Diod. 15.55.2 [V]:** the bravest troops on one wing, the weakest on the other, ordered to avoid battle and fall back gradually; "oblique formation".
- **15.55.3 [V]:** the Lacedaemonians attacked "in crescent formation"; Diodorus mentions no cavalry.
- **15.56 [V]:** Cleombrotus died of many wounds, a heap of corpses round him; the line gave ground in order, then broke. Diodorus gives over 4,000 Lacedaemonian and about 300 Boeotian dead.
- **Plut. *Pel.* 23.1-2 [S]:** the phalanx was drawn obliquely to the left. The Spartans began extending their right to envelop it, and Pelopidas ran out with the 300 before they could finish.

### Map frame
- Boeotians in the north, on a line about y 1130-1340, facing south. The Spartans' line is at y 1906, facing north.
- Trench at y 2230. Spartan camp on the southern ridge, zone centred on (1300,2450).
- The Theban column (x 1614) is opposite the Spartiates (x 1614).

### Keyframes
| id | command | at | components (value ± sd) | basis |
|---|---|---|---|---|
| lc_d0_column | theban_column | 13:00 | facing 180±10, front 67±20, depth 50±10 | Xen 6.4.12 [V]; 3,700 / 50 files |
| lc_d0_spartans | spartan_army | 13:00 | facing 0±10, front 170±40, depth 12±3 | Xen 6.4.12 [V]; 2,300 / 12 files |
| lc_d1_column | theban_column | 13:05 | pos (1600,1480)±120, facing 180±15 | Plut 23.1 [S], Diod 15.55.2 [V]: oblique, the left leading |
| lc_d1_right | boeotian_right | 13:05 | pos (1393,1280)±150, facing 180±20 | Diod 15.55.2 [V]: weak wing held back |
| lc_d2_column | theban_column | 13:15 | pos (1614,1570)±150, facing 180±15, depth 50±12 | Xen 6.4.13 [V] |
| lc_d2_spartiates | spartiates | 13:15 | pos (1614,1600)±150, facing 0±15 | Xen 6.4.13 [V] |
| lc_d2_band | sacred_band | 13:15 | pos (1690,1600)±120 | Plut 23.2 [S] |
| lc_d2_lacright | lac_right | 13:15 | pos (1720,1640)±120 | Plut 23.2 [S] extending right |
| lc_d3_spartans | spartan_army | 13:40 | pos (1614,1780)±200, facing 0±20 | Xen 6.4.14 [V] pushed back; Diod 15.56.2 [V] in order at first |
| lc_d3_column | theban_column | 13:40 | pos (1614,1740)±200, facing 180±20 | Xen 6.4.14 [V] |
| lc_d4_allies | spartan_allies | 14:30 | pos (1150,2400)±200 | Xen 6.4.14 [V] behind the trench, at the camp |
| lc_d4_spartans | spartan_army | 14:30 | pos (1614,2400)±200 | same |

Clock times are the sim's (start 13:00: "after the morning meal ... at the middle of the day", Xen 6.4.8 [V]). They follow the order timings, which are themselves [D].

The position checks `spartan_horse_falls_on_phalanx`, `allies_cross_trench` and `right_pushed_back` were removed. The first measured the centroid of a routed command, which the engine excludes. The other two are now keyframes.

### Scenario corrections
- **Allied left target.** It now attacks the Boeotian wing opposite (named target `boeotian_right`), not the ground at (1130,1250). The old point took the allies 650 m forward, past the refused wing and onto the column's flank and rear. No source puts them there.
- **Allied withdrawal.** The allies withdraw behind the trench to the camp, in line, once the Lacedaemonian wing is breaking or the king is down (Xen 6.4.14 [V]).
- **Frontages.** The allied line is now 800 m for 7 × 113 m bodies (it was 675 m, with the bodies overlapping). The Boeotian right is now 287 m for 5 × 56 m (it was 225 m).

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Xenophon Hell. 6.4.10-15 and Diodorus 15.55-56 [V], Plutarch Pel. 23 [S]. The horse met first; the Theban column and the Sacred Band struck the Spartan right about the king; the refused Boeotian wing avoided battle; the Spartans fell back to their camp, where the fighting ended. Clock times are the scenario's (start 13:00) as in the disposition section.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_cav_first` | boeotian_cav | spartan_cav | first_contact | first contact 13:05 (8) | melee | A |
| `k_column_spartiates` | theban_column | spartiates | first_contact | first contact 13:15 (10) | melee | A |
| `k_column_fight` | theban_column | spartan_army | engaged | 13:20-13:40 (10) | melee | B |
| `k_band_right` | sacred_band | lac_right, spartiates | first_contact | first contact 13:15 (10) | melee | B |
| `k_refused_wing` | boeotian_right | spartan_allies | not_engaged | start-end (10) | melee | A |
| `k_refused_column` | boeotian_right | spartan_army | not_engaged | 13:00-14:00 (10) | melee | B |
| `k_no_camp_fight` | theban_column, sacred_band | spartan_army | not_engaged | 14:30-16:00 (15) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_cav_first`: The horse met in front of the phalanxes before the hoplites even saw Cleombrotus advancing (Xen. 6.4.10, 6.4.13 [V]).
- `k_column_spartiates`: The Theban column, 50 shields deep, strikes 'that part of the army which was around the king' (Xen. 6.4.12-13 [V]). Time: disposition lc_d2_* (13:15).
- `k_column_fight`: Cleombrotus' men are at first winning; then, after Deinon, Sphodrias and Cleonymus fell, the king's people give way 'under the pressure of the Theban mass' (Xen. 6.4.13-14 [V]; Diod. 15.56.1-2 [V]). Window: contact to the push-back (lc_d3 at 13:40).
- `k_band_right`: Pelopidas runs out with the 300 and catches the Spartan right while it is extending to envelop the column (Plut. Pel. 23.2 [S]). Time: disposition lc_d2_band.
- `k_refused_wing`: The weak Boeotian wing was ordered to avoid battle and fall back gradually (Diod. 15.55.2 [V]); the allies on the Spartan left gave way when they saw their right pushed back (Xen. 6.4.14 [V]). The two never meet.
- `k_refused_column`: The refused wing never reaches the Lacedaemonian right either: the decision is the column's (Diod. 15.55.2 [V]; Xen. 6.4.12 [V]).
- `k_no_camp_fight`: The Lacedaemonians cross the trench and ground arms at the spot they set out from; the fight is over (Xen. 6.4.14-15 [V]). No contact at the camp. Window: design, after the withdrawal (lc_d4 at 14:30).

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `lc_d0_column`: deployment (at the start)
- `lc_d0_spartans`: deployment (at the start)
- `lc_d1_column`: deployment (at the start)
- `lc_d1_right`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `spartan_losses`, `lacedaemonian_losses`, `spartiate_losses`, `boeotian_losses`, `boeotian_losses_floor`, `ratio`, `allies_light`.
