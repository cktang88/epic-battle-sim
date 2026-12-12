# Thermopylae (480 BC, day 3): grading notes for the fidelity score

Scope: grading inputs for `scenarios/thermopylae.json`. Read with `docs/research/conduct/thermopylae.md`, which holds the OOB, timeline and tolerances. This file does not edit the scenario.

Source tags: **[H]** Herodotus, checked this session in an English translation (Livius excerpts and the Perseids/Lexundria pages), **[H-mem]** Herodotus passage recalled from memory and not re-read here, **[SEC]** secondary summary only, **[M]** modern reconstruction, not retrieved here.

Herodotus is the only near-contemporary narrative. The Perseus page for 7.219-225 did not load (redirect to an invalid query), so the wording of 7.224-225 is from memory and flagged.

---

## 1. Aims of each side

### Persians (Xerxes, Mardonius; Hydarnes' Immortals on the flank)
- **Aim: force the pass and open the road into central Greece.** Xerxes waited four days for the Greeks to disperse (7.210 [H-mem]). He then wanted the Greeks taken alive and sent to him (7.209 [H-mem], via Demaratus).
- **Willingness to pay:** Herodotus says the Persian divisions were driven forward under the whips of their officers and "fell in heaps" at the gate (7.223 [H-mem]). Xerxes sent the Medes and the subject levies first, while the Immortals were held back for the flank. Herodotus's casualty framing ("very many of the barbarians fell", 7.223 [H]) suggests the king treated subject-levy losses as cheap, but this is an interpretation, not a stated number.
- **Flank plan:** Ephialtes is hired to show a path around the pass (7.213-214 [H-mem]). Hydarnes leads the Immortals up the Anopaea path at lamp-lighting (7.215 [H-mem]). The aim is to take the Greeks in rear, not to win a frontal fight at the gate.
- **Modern view:** [M] the Persian aim was pass control with minimal delay. Herodotus's 2.6 million figure is not credible, and modern field-army estimates run far lower (see conduct doc section 1).

### Greeks (Leonidas; Hellenic League rearguard)
- **Aim: hold the gate, or at least delay the army and keep the road closed.** Herodotus gives the motive as honour and an oracle: "Sparta or its king must fall" (7.220 [H-mem]). Leonidas sent away most allies, keeping Thespians (who stayed "very willingly", 7.222 [H]) and Thebans (held as hostages, 7.222 [H]). Megistias's sacrifice foretold death at dawn (7.219 [H-mem]).
- **Willingness to pay:** total. Herodotus says Leonidas and the Spartans "advanced out much further" to die, selling their lives dearly (7.223 [H]). The Thespians refused to leave (7.222 [H]).
- **Modern view:** [M] the dismissal of allies is a mix of honour and a military judgement, because the flank was known or suspected (see conduct doc section 9).

### Phocians (guard of the Anopaea path)
- **Aim: hold the path.** They were surprised at dawn and "fled and got away at once to the topmost peak of the mountain" (7.218 [H]). They did not hold the path.

### Thebans
- **Aim: none of their own.** They were hostages under Leontiades, and Herodotus says they stayed against their will (7.222 [H]). They later "changed sides" and surrendered when the Persians were winning (7.233 [H-mem], Lexundria/Macaulay summary).

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Both aims are stated plainly by the narrative: Xerxes forces the pass; Leonidas holds, then dies. Herodotus is clear on the outcome (the pass is forced, the rearguard destroyed). Confidence high on the outcome, medium on the motives. |
| position | **2** | Where units stood is sourced only loosely (gate, wide part, hillock, rear, peak). There are few coordinates in Herodotus, so the checkpoints in section 3 are mostly qualitative. Weight is held back until the sim's zones are tied to the sources. |
| event | **3** | Herodotus gives a clear ordering of events: the Phocian retreat, the dismissal, the sortie at market hour, the rear attack, Leonidas's death, the hillock. Ordering is the strongest part of the source; clock times are weak. |
| losses | **1** | Ancient casualty figures are unreliable. Greek 4,000 and Persian 20,000 are rhetorical or inflated (conduct doc section 1). The only firm numbers are that the 300 Spartans and 700 Thespians died. Totals should carry little weight; use the Spartan and Thespian checks instead. |
| leaders | **3** | Leonidas's death and the Thebans' surrender are the most secure facts in the narrative, and Herodotus names them. Xerxes' absence from the front is also firm. |

Weights are for the battle's overall fidelity score and are not claims about a single outcome.

---

## 3. Position checkpoints

All coordinates are in sim space from the scenario JSON. Zones: `wide_part` c=(1330,355.75); `middle_gate` c=(1700,355.75); `kolonos` c=(1950,355.75), r=50; `greek_rear` c=(2650,355.75); Phocian peak `(1500,1640)` (the sim's withdraw target).

```json
{"id": "spartans_sortie_wide_part", "grade": "B", "kind": "position", "command": "spartans", "at": "08:50", "pos": [1320, 355.75], "tol": 120, "desc": "Leonidas leads the Spartans out beyond the narrows into the wider part of the pass to sell their lives dear (Hdt 7.223 [H]; sim zone wide_part). The time is the market-hour attack in the conduct doc (Hdt 7.223 [H]), and the 08:50 start is a sim assumption."}
{"id": "phocians_peak", "grade": "B", "kind": "position", "command": "phocians", "at": "06:30", "pos": [1500, 1640], "tol": 100, "desc": "Phocians, shot at by the Immortals, flee to the topmost peak of the mountain (Hdt 7.218 [H]). Peak position matches the sim's withdraw target; the 06:30 time is a sim assumption after the 06:00 dawn alarm (Hdt 7.217-218)."}
{"id": "wave1_middle_gate", "grade": "B", "kind": "position", "command": "wave1", "at": "09:00", "pos": [1700, 355.75], "tol": 80, "desc": "Median division attacks the Middle Gate at market hour and falls in heaps at the gate (Hdt 7.223 [H-mem]; conduct doc section 4 phase 4C). Position is the gate zone itself."}
{"id": "hydarnes_greek_rear", "grade": "C", "kind": "position", "command": "hydarnes", "at": "10:30", "pos": [2650, 355.75], "tol": 200, "desc": "Immortals appear in the Greek rear, after the sortie and the fight over Leonidas' body (Hdt 7.225 [H-mem]). Location is sourced; the 10:30 time is only the sim's hydarnes_rear checkpoint and is weakly sourced, so the grade is C."}
{"id": "spartans_hillock", "grade": "B", "kind": "position", "command": "spartans", "at": "11:00", "pos": [1950, 355.75], "tol": 60, "desc": "Survivors retreat to a hillock within the wall and are shot down with missiles (Hdt 7.225 [H-mem]); Kolonos hill location supported by Marinatos 1939 arrowheads [SEC]. Time is an assumption after Leonidas falls around midday (conduct doc phase 4D)."}
```

Not used: Thebans' position at surrender. Herodotus does not place it (7.233 [H-mem]), so a checkpoint would be invented.

---

## 4. Prisoner and killed checks

Arithmetic uses the JSON starting strengths: Spartiates 300 (one unit, 300 men); Thespians 700 (two units of 350); Thebans 400 (one unit).

```json
{"id": "spartans_killed", "grade": "A", "kind": "losses", "side": "greek", "count": "killed", "min": 0.9, "max": 1.0, "desc": "Spartiates all dead. Min 0.9 x 300 = 270; max 1.0 x 300 = 300. Herodotus gives no survivor among the 300 at the pass (7.224-225 [H-mem]); Eurytus and Aristodemus were at Alpeni, not at the pass (7.229-231 [H-mem])."}
{"id": "thespians_killed", "grade": "A", "kind": "losses", "side": "greek", "count": "killed", "min": 0.85, "max": 1.0, "desc": "Thespians die with Leonidas. Min 0.85 x 700 = 595; max 1.0 x 700 = 700. Herodotus names 700 Thespian dead (7.222, 7.227 [H-mem])."}
{"id": "thebans_captured", "grade": "B", "kind": "losses", "side": "greek", "count": "captured", "min": 0.5, "max": 1.0, "desc": "Thebans surrender to the Persians rather than fight (Hdt 7.233 [H-mem], Lexundria/Macaulay summary). Min 0.5 x 400 = 200; max 1.0 x 400 = 400. Herodotus does not split the surrendered from the killed, so the band is wide. Note: the JSON's current thebans_yield uses min 0.9; that is tighter than the source supports."}
```

---

## 5. Ready-to-paste grading block

```json
{"grading": {"objective": 3, "position": 2, "event": 3, "losses": 1, "leaders": 3, "note": "Aims and outcome are stated plainly in Herodotus (Xerxes forces the pass; Leonidas holds and dies) and event ordering is strong, but position coordinates are sparse and ancient casualty figures are inflated, so losses weigh least."}}
```

---

## 6. Open items and cautions

- Herodotus 7.224-225 (Leonidas's death, the body fight, the hillock) and 7.233 (Thebans) are cited from memory. Re-check against a fetched translation before these checks are graded A or B.
- The existing JSON `thebans_yield` (min 0.9 captured) is stronger than the source. Consider lowering to the 0.5-1.0 band above.
- The existing JSON `persian_total` and `greek_total` are absolute counts with weak sourcing. They are not used in this grading.

---

## 7. Disposition keyframes (realism review, 2026-11-30)

Herodotus 7.175-7.233 was read this time in Godley's Loeb text (vol. III) **[V]**. Diodorus 11.4-10 was read in Oldfather's Loeb (LacusCurtius) **[V]**. Most of the [H-mem] items above are now verified: 7.223 (the sortie "much farther than before into the wider part of the strait"; on the former days they had guarded the wall and fought in the narrow way), 7.224-225 (Leonidas falls; four times they drove the enemy off his body; Hydarnes' men come up; the survivors withdraw into the narrow part, pass within the wall and take post on the hillock at the mouth of the pass, all save the Thebans; "some attacking them in front and throwing down the wall, and others standing around") and 7.233 (the Thebans separate from the Greeks as these hurry to the hillock, and go over with hands held out).

Diodorus differs on the third day. He has a night attack on Xerxes' pavilion (11.9.4-10.3) and the Greeks shot down at dawn from flank and rear (11.10.4). His flank column is 20,000 men led by a Trachinian (11.8.5). The scenario follows Herodotus, the earlier and fuller source; the Loeb editor also notes that Herodotus knows nothing of the night attack.

### Map frame
- The road runs west-east (x). The sea is north (low y). The cliff band (y ~400-520) and the forested mountain lie to the south.
- West Gate narrows at x ~800 (65 m between sea and cliff); the wide part runs from x 800 to x 1600 (up to 210 m wide). The Phocian wall (Middle Gate) is at x 1700, where the pass is 120 m wide. The hillock (Kolonos) is at x 1950. The East Gate is about x 2600-2900, where the Anopaia path comes down (mountain road (2650,1050) → (2860,420)).
- Pass width at the wall: map 120 m. That matches the ~100 m from coring (Wikipedia [S]). Herodotus 7.176 [V] gives half a plethron (~15 m) for the way through Trachis, and a single cart-way at the West and East Gates.

### Keyframes
| id | command | at | components (value ± sd) | basis |
|---|---|---|---|---|
| th_d0_spartans / _thespians | spartans / thespians | 06:00 | pos (1762,356)±60, facing 270±15 | 7.223 [V]: until now they guarded the wall |
| th_d0_hydarnes | hydarnes | 06:00 | pos (1100,1500)±300 | 7.217 [V]: at the summit at dawn |
| th_d1_phocians | phocians | 07:00 | pos (1500,1640)±150 | 7.218 [V]: fled to the topmost peak and prepared to die there |
| th_d2_spartans / _thespians / _thebans | (three) | 09:20 | pos (1200,356)±250, facing 270±20 (Thebans ±25) | 7.223 [V] wider part; 7.233 [V] Thebans "constrained to fight" |
| th_d2_persians | wave2 | 09:20 | pos (1050,350)±250, facing 90±20 | 7.223 [V] driven on with whips |
| th_d3_hydarnes | hydarnes | 10:15 | pos (2300,380)±350, facing 270±30 | 7.225 [V] come up behind; 7.216 [V] path ends at Alpenus (east) |
| th_d4_spartans / _thespians | (two) | 10:30 | pos (1950,356)±100 / ±80 | 7.225 [V] hillock within the wall; Kolonos (Marinatos [S]) |
| th_d4_hydarnes | hydarnes | 11:00 | pos (2100,360)±200 | 7.225 [V] "others standing around" |
| th_d4_archers | archers | 11:00 | pos (1650,356)±250, facing 90±30 | 7.225 [V] attack in front, wall thrown down, missiles |

Clock times are not in the sources. The scenario's 09:00 attack stands for "about the hour of the filling of the market" (7.223 [V]). The other times follow from the march and fight durations in the sim's own orders.

Removed position checks: `spartans_sortie_wide_part` and `phocians_peak` are now keyframes. `wave1_middle_gate` (Medes at the wall at 09:00) contradicts 7.223, where the Greeks went out to meet the attack in the wide part, so it was dropped. `hydarnes_greek_rear` and `spartans_hillock` are now keyframes.

### Scenario corrections
- Hydarnes' attack comes along the coast road from the East Gate (`via` 2600,385). Before, it cut across the cliff and forest above the pass and came down at x ~1500, west of the wall. The order now names Kolonos and discourages pursuit. This keeps the column arriving from the east when only part of the rearguard is still fighting. Herodotus 7.216 and 7.225 support the approach and the encirclement. The chosen terrain objective, half-column trigger and restraint on pursuit are model assumptions. The [four-seed review](../audit/battle_sweep.md) distinguishes a rear contact from taking the hill. Neither proves the whole force surrounded the defenders.
- The Thebans surrender when Hydarnes appears (7.233 [V]). Before, they withdrew with the others, which contradicts "all save the Thebans" (7.225 [V]).
- The withdrawal to the hillock goes to the Spartans, Thespians and helots by name. An order to the parent command overrode the Thebans' surrender.
- The Phocian line now spans 150 m for 2 × 75 m bodies. It was 50 m, with the bodies stacked.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Herodotus 7.215-233 [V] (Godley's Loeb): Hydarnes' column shot at the Phocians on the path, who fled to the peak, and then ignored them; the dismissed Peloponnesians left before the fight; Leonidas' men went out into the wider part and fought the Persian waves; Hydarnes came up behind; the survivors withdrew to the hillock, where they were shot down; the Thebans went over to the Persians. Diodorus 11.9-10 differs (night attack) and is not followed. Clock times are the disposition section's (the attack at 09:00 stands for 'about the filling of the market', 7.223).

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_phocians_shot` | hydarnes | phocians | first_contact | first contact 06:15 (20) | missile | B |
| `k_phocians_ignored` | hydarnes | phocians | not_engaged | 06:00-09:00 (20) | melee | B |
| `k_allies_gone` | peloponnesians | persians | not_engaged | start-end (15) | melee | A |
| `k_sortie_first` | spartans, thespians | wave1, wave2, wave3 | first_contact | first contact 09:10 (20) | melee | A |
| `k_sortie_fight` | spartans, thespians | wave1, wave2, wave3 | engaged | 09:20-10:00 (20) | melee | B |
| `k_hydarnes_rear` | hydarnes | spartans, thespians | first_contact | first contact 10:30 (30) | melee | A |
| `k_hill_shot` | archers | spartans, thespians | engaged | 10:50-11:30 (30) | missile | B |
| `k_thebans_yield` | thebans | persians | not_engaged | 10:40-12:00 (20) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_phocians_shot`: At dawn the Immortals come on the Phocians on the path and shoot 'many arrows' at them; the Phocians flee to the topmost peak (Hdt 7.218 [V]). Missile.
- `k_phocians_ignored`: Hydarnes 'took no more account of the Phocians' and went on down the mountain (Hdt 7.218 [V]): no hand-to-hand fight on the path.
- `k_allies_gone`: The dismissed allies leave before the fighting and never engage (Hdt 7.219-222 [V]).
- `k_sortie_first`: Leonidas' men go out 'much farther than before into the wider part' to meet the attack (Hdt 7.223 [V]). Time: existing window 08:50-09:40.
- `k_sortie_fight`: The Persians, driven on with whips, fall in great numbers; Leonidas falls and four times they drive the enemy off his body (Hdt 7.223-225 [V]). Window: disposition th_d2 (09:20) onwards, design.
- `k_hydarnes_rear`: Hydarnes' men come up behind the Greeks (Hdt 7.225 [V]); the path ends at Alpenus, east of the wall (7.216 [V]). Time: disposition th_d3/th_d4, design.
- `k_hill_shot`: On the hillock they are attacked in front, the wall thrown down, and by 'others standing around', and shot down (Hdt 7.225 [V]). Missile. Window: disposition th_d4 (11:00).
- `k_thebans_yield`: The Thebans separate from the Greeks as these hurry to the hillock and go over 'with hands held out' (Hdt 7.233 [V]): no fighting after that.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `th_d0_spartans`: deployment (at the start)
- `th_d0_thespians`: deployment (at the start)
- `th_d0_hydarnes`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `greek_total`, `persian_total`, `ratio`.
