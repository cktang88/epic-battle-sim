# Hydaspes (326 BC): realism review

Reviewer group rvH, 2026-11-30. Scenario `scenarios/hydaspes.json`. The derivation of every keyframe is in the "Disposition keyframes" section of `docs/research/grading/hydaspes.md`.

Sources:
- **[V]** Arrian *Anabasis* 5.14-17, read in Chinnock's translation (Wikisource).
- **[D]** Arrian 5.16 beyond its first sentence and 5.18, from the conduct doc.
- **[S]** Curtius 8.13-14 and Diodorus 17.87-89, from the existing notes.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Approach | Alexander leads the 5,000 horse ahead at speed; the foot, "not much under 6,000", follows slowly in order (5.14.1 [V]). Porus' son, with 2,000 horse and 120 chariots, is routed and 400 of his men are killed (5.14.6-5.15.2 [V]). | Macedonians from the north (y 700-1450) |
| 2 | Porus' array | Porus has 4,000 horse, 300 chariots, 200 elephants and 30,000 foot on sandy, firm ground (5.15.4 [V]).<br>**Elephants:** in front of the whole infantry, "not less than a plethrum apart" (5.15.5 [V]).<br>**Infantry:** "in a second line behind them, only so far distant that the companies of foot might be pushed forward a short distance into the spaces between them". More infantry stands beyond the elephants on the wings, cavalry outside it, and chariots in front of the cavalry (5.15.6-7 [V]).<br>**Elephant count:** 85 (Curtius) or 130 (Diodorus) [S]. | Elephant line y 2650, x 2050-4600 (85 at 30.8 m) |
| 3 | Halt | Alexander halts his cavalry and waits for the foot; the phalanx rests (5.16.1 [V]). He decides not to attack the elephant centre (5.16.2 [V]). | Phalanx about 400-700 m short of the elephants |
| 4 | Attack on the Indian left | The horse archers go first, then Alexander with the Companions against the Indian left. Coenus is sent to keep behind the Indian horse when it rides out (5.16.3-4 [D]). | Indian left, x 900-1550 |
| 5 | Coenus in the rear | The Indians collect their cavalry "from all parts" against Alexander. Coenus appears in their rear, and their cavalry has to face both ways (5.17.1 [V]). | behind the Indian horse |
| 6 | The crowding | The Indian horse is driven to the elephants "as to a friendly wall". The phalanx advances on the elephants. The beasts are "cooped up into a narrow space" and trample their own side. Alexander surrounds the whole line; the phalanx locks shields and presses; the Indians flee through gaps in the cavalry ring (5.17.2-7 [V]). | Indian line, y 2650-2750 |
| 7 | Pursuit | Craterus crosses and takes over the pursuit (5.18.1 [D]). | |

Decisive action: the cavalry victory on the Indian left, then the crowding of the Indian centre between the phalanx and the encircling horse.

## 2. What the sim showed before (seeds 1-3, f71344b)

![07:00 before](../../img/review/hydaspes_0700_before.png)
![08:30 before](../../img/review/hydaspes_0830_before.png)
![09:00 before](../../img/review/hydaspes_0900_before.png)

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 2 | The infantry stands just behind the elephants, close enough to push companies into the intervals (Arrian 5.15.6 [V]; the conduct doc estimates 20-50 m) | The infantry stood 160 m behind the elephant line, so the elephants stood alone in front | (a) positions | The infantry and wing infantry move to y 2690 (40 m behind). |
| 5 | Coenus behind the Indian cavalry, which has gathered against Alexander on the Indian left (5.17.1 [V]) | Coenus engages the Indian right-wing horse at its own ground (x ~5,000-5,600) and stays there. At 09:15 he is 2.7-3.0 km east of where Arrian puts the Indian horse (z ≈ 4 at sd 700). | (a)/(b): the scripted ride round the Indian right meets that wing before it leaves. The "follow the Indian right horse" order engages instead of shadowing it. | Not fixed. The keyframe records it. Which way Coenus rode is disputed, so its sd is 700. |
| 6 | The Indian line is crowded where it stood and surrounded (5.17 [V]) | In 2 of 3 seeds the Indian infantry advanced 300-900 m north after the phalanx, and at 10:00-11:00 it was chasing a routed phalanx (before the fix, phalanx_holds held in 3 of 8 seeds) | (b) the phalanx breaks: elephants and 26,000 foot against 4,500 phalangites; (c) outcome variance | After the infantry fix, phalanx_holds holds in 6 of 8 seeds (was 3) and the Indian line stays at y 2650-2750 more often. `hyd_d0900_ind_inf` passes in 6 of 8. |
| 2-6 | One Indian line | Indian infantry bodies are at random angles after contact (screenshots at 09:00) | (b) front fragmentation (engine-realism agent) | Reported. |
| 1 | A keyframe at the start | The first history record is after the first minute; Alexander's horse has already wheeled toward Porus' son (facing 131) | (b) no record at t = 0 (also reported for Marathon) | The 07:00 Macedonian keyframe tests position only. |
| all | 12,000-23,000 Indian dead; about 300 Macedonian dead | Macedonian losses are often high when the phalanx breaks | (b)/(c) | Not fixed. |

## 4. Fixes made
- Indian infantry (centre and wings) moved to y 2690, 40 m behind the elephants (Arrian 5.15.6). The source is cited in the unit `note`.
- 8 disposition keyframes:
  - the elephant line (frontage 2,600 m ± 1,000 m, from the counts in Curtius, Diodorus and Arrian at 30.8 m);
  - the elephant-and-infantry array depth (70 ± 35 m);
  - Alexander's horse at the start and at the attack on the Indian left;
  - the phalanx halted and later pressing;
  - Coenus in the rear;
  - the Indian infantry crowded in place.
- `hyd_coenus_rear` replaced, as described above.

After:
![07:00 after](../../img/review/hydaspes_0700_after.png)
![08:30 after](../../img/review/hydaspes_0830_after.png)
![09:00 after](../../img/review/hydaspes_0900_after.png)

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario, old checkpoints | 82.9 | - |
| f71344b scenario data with the new keyframes | 79.3 | 71.9 |
| fixed scenario with the new keyframes | **81.8** | **83.6** |

Non-disposition checks, old data → fixed data (8 seeds):
- phalanx_holds: 37.5 → 75%
- mac_losses: 37.5 → 75%
- ratio: 50 → 75%
- ind_losses: 50 → 12.5% (fewer Indian dead: median 0.35 of strength, against a band of 0.5-0.98)

Realism audit, mean of seeds 1-6, before → after:

| metric | before | after |
|---|---|---|
| overlap | 0.345 | 0.293 |
| xcross | 0.253 | 0.198 |
| face_pct | 19.9 | 17.2 |
| rout_thru | 0.255 | 0.198 |
| drift | 0.158 | 0.103 |

Pod A/B, 4 seeds, the f71344b scenario data with the new keyframes (`rvH_base`) against the fixed scenarios (`rvH_fix`): gaugamela 83.6 → 93.0, hydaspes 78.9 → 86.0, cynoscephalae 72.0 → 72.4. The summed delta is +17.4, inside podab's 4-seed threshold of ±24 for one group, but every battle moves up.

## 6. Remaining issues
- **Coenus:** he does not shadow the Indian horse to the Indian left. This is (a) or (b): an order that "follows" a command, rather than attacking it, is missing.
- **Phalanx:** it still breaks in 2 of 8 seeds. The sources have it hard pressed by the elephants but not broken (5.17.3).
- **Fragmentation:** the Indian line fragments after contact (engine-realism agent).
- **Indian losses:** below the source band since the fix. The pursuit after the ring is not modelled: the Indians "turned to flight through the spaces" in the cavalry ring (5.17.7), and Craterus' fresh troops took over the pursuit (5.18.1).
