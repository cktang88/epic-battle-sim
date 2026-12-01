# Grading reference: Pharsalus (9 August 48 BC)

Companion to `scenarios/pharsalus.json`, `docs/research/conduct/pharsalus.md` and `docs/research/pharsalus_deepdive_report.md`. Written in the realism review of 2026-11 (group rvR); the scenario had no position or disposition checks.

Source status: Caesar *Bellum Civile* 3.84-99 (McDevitte and Bohn translation, classics.mit.edu text, read in full) is **[V]**. Frontinus 2.3.22 (Pompey's lines ten deep) and Plutarch *Pompey* 69 (the six cohorts hidden behind the horse) are carried from the conduct doc **[S]**. Clock times are design except "the battle had continued till mid-day" (BC 3.95.1 [V]).

## Documented facts used

- **Pompey's line** (BC 3.88 [V]): legions I and III on the left with Pompey; Scipio with the Syrian legions in the centre; the Cilician legion and the Spanish cohorts on the right; 110 cohorts, 45,000 men. "His right wing was secured by a river with steep banks; for which reason he placed all his cavalry, archers, and slingers, on his left wing."
- **Caesar's line** (BC 3.89 [V]): X on the right, IX on the left with VIII close to it; 80 cohorts, 22,000 men; Antony on the left, P. Sulla on the right, Cn. Domitius in the centre; Caesar opposite Pompey. Six cohorts drawn from the third line formed a fourth line "opposed ... to Pompey's cavalry". The third line was not to charge without his command.
- **The interval** (BC 3.92 [V]): "so much space left between the two lines, as sufficed for the onset"; Pompey ordered his men to stand and await the charge.
- **The charge** (BC 3.93.1-2 [V]): Caesar's men ran, halted "almost midway", then ran in, threw and drew swords; Pompey's men "received our javelins, stood our charge, and maintained their ranks".
- **The cavalry** (BC 3.93.3-5 [V]): Pompey's horse charged from his left with the archers after them; Caesar's horse gave ground; the horse began "to file off in troops, and flank our army". The fourth line charged; the horse fled "to seek a refuge in the highest mountains"; the archers and slingers were cut to pieces.
- **The turn** (BC 3.93.6, 3.94.1-3 [V]): the cohorts "wheeled about upon Pompey's left wing ... and attacked them in the rear"; Caesar then advanced his third line; Pompey's left was the first to flee, then all fled.
- **Duration** (BC 3.95.1 [V]): "the battle had continued till mid-day" when Caesar turned on the camp.

## Frame
The Enipeus is the river at x ~430, on Pompey's right and Caesar's left. Pompey faces south (first line y 1900, second 1830, third 1760, ten ranks), Caesar north (lines at y 2300, 2380, 2460). Both fronts run from the river to x ~2440; Pompey's horse is massed at x 2560-3100 with the archers and slingers behind it; Caesar's 1,000 horse and the antesignani at x 2510-2810; the fourth line obliquely behind Caesar's right (x 2440-2700, y 2420-2680, facing north-east). No source gives distances: positions are the scenario's, sd 150 m.

## Disposition keyframes

| id | command | at | components (sd) | basis |
|---|---|---|---|---|
| ph0700_pom_r1/c1/l1, cae_l1/c1/r1 | first lines | 07:00 | pos (150), facing (10) | BC 3.88-89 [V] |
| ph0700_pom_cav | Pompey's horse | 07:00 | pos (150), facing (10) | BC 3.88.6 [V] |
| ph0700_cae_fourth | fourth line | 07:00 | pos (150), facing 45 (30) | BC 3.89.3-4 [V] |
| ph0700_cae_third | third line | 07:00 | pos (150), facing (10) | BC 3.89.4 [V] |
| ph0720_pom_r1/c1/l1 | Pompey's first line | 07:20 | pos on its line (100), facing (15), spread (15) | stood and kept its ranks, BC 3.92.1, 3.93.2 [V] |
| ph0720_cae_l1/c1/r1 | Caesar's first line | 07:20 | pos at the Pompeian line y 1930 (120), facing (15) | BC 3.93.1-2 [V] |
| ph0730_pom_cav | Pompey's horse | 07:30 | pos [2650,2250] (250) | filing off round Caesar's right, BC 3.93.3 [V] |
| ph0730_cae_third | third line | 07:30 | pos in place (150), facing (15) | "had kept their post", BC 3.94.1 [V] |
| ph0800_cae_fourth | fourth line | 08:00 | pos [2350,1700] (250), facing 210 (50) | wheeled on Pompey's left and attacked its rear, BC 3.93.6 [V] |
| ph0805_cae_third | third line | 08:05 | pos at the fighting line y 1990 (200), facing (20) | BC 3.94.1 [V] |
| ph0930_pom_c2 | Pompey's centre, rear lines | 09:30 | pos on its line (200), facing (25) | inferred from "till mid-day" (BC 3.95.1) and the left fleeing first (3.94.3): wide sd |

The aspect weights in the scenario's `grading` block are unchanged (position 1; disposition takes the default 3).

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Caesar BC 3.88-95 [V] with Plutarch Pomp. 69-72 and Appian BC 2.76-82: Caesar's first lines charged Pompey's, which stood; Pompey's horse charged Caesar's horse and drove it back; the fourth line of six cohorts charged the horse, cut down the archers and slingers and wheeled on Pompey's left from the rear; the third line, 'which till then had not been engaged', was then committed. Clock times are the disposition keyframes'.

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_lines_first` | cae_l1, cae_c1, cae_r1 | pom_r1, pom_c1, pom_l1 | first_contact | first contact 07:20 (15) | melee | A |
| `k_lines_fight` | cae_l1, cae_c1, cae_r1 | pom_r1, pom_c1, pom_l1 | engaged | 07:25-08:00 (15) | melee | B |
| `k_horse_horse` | pom_cav | cae_cav | first_contact | first contact 07:25 (15) | melee | B |
| `k_fourth_horse` | cae_fourth | pom_cav | first_contact | first contact 07:40 (15) | melee | A |
| `k_fourth_light` | cae_fourth | pom_light | first_contact | first contact 07:50 (20) | melee | B |
| `k_fourth_left_rear` | cae_fourth | pom_l1, pom_l2 | first_contact | first contact 08:00 (20) | flank_or_rear | A |
| `k_third_held` | cae_third | pom_army | not_engaged | 07:00-07:55 (10) | melee | B |
| `k_third_in` | cae_third | pom_r1, pom_c1, pom_l1 | first_contact | first contact 08:05 (15) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_lines_first`: Caesar's first lines run, halt midway, then charge; Pompey's stand and receive them (BC 3.92-93.2 [V]). Time: disposition ph0720_* at the Pompeian line.
- `k_lines_fight`: The first lines fight; Pompey's men 'kept their ranks' and stood the shock (BC 3.93.2 [V]). Window: contact to the fourth line's intervention, design.
- `k_horse_horse`: Pompey's horse charges on his left and Caesar's horse 'did not withstand their charge, but gave ground a little' (BC 3.93.3 [V]; Plut. Pomp. 71.4).
- `k_fourth_horse`: The six cohorts of the fourth line 'rushed forward and charged Pompey's horse', which fled to the hills (BC 3.93.5 [V]; Plut. Pomp. 71.4; Appian BC 2.78).
- `k_fourth_light`: With the horse gone, 'the archers and slingers, left defenceless, were all cut to pieces' (BC 3.93.7 [V]).
- `k_fourth_left_rear`: The fourth line 'wheeled about upon Pompey's left wing ... and attacked them in the rear' (BC 3.93.8 [V]). First contact on a flank or rear face. Time: disposition ph0800_cae_fourth.
- `k_third_held`: The third line 'had not been engaged' until Caesar committed it (BC 3.94.1 [V]).
- `k_third_in`: Caesar orders the third line forward; fresh troops relieve the tired, and Pompey's men give way (BC 3.94.1-2 [V]). Time: disposition ph0805_cae_third.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `ph0700_pom_r1`: deployment (at the start)
- `ph0700_pom_c1`: deployment (at the start)
- `ph0700_pom_l1`: deployment (at the start)
- `ph0700_cae_l1`: deployment (at the start)
- `ph0700_cae_c1`: deployment (at the start)
- `ph0700_cae_r1`: deployment (at the start)
- `ph0700_pom_cav`: deployment (at the start)
- `ph0700_cae_fourth`: deployment (at the start)
- `ph0700_cae_third`: deployment (at the start)
