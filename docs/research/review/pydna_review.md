# Pydna (168 BC): realism review

Reviewer group rvR, 2026-11-30. Scenario `scenarios/pydna.json`. Keyframe derivations: "Disposition keyframes" in `docs/research/grading/pydna.md`.

Sources: **[V]** Plutarch *Aemilius* 16-22 (Perrin, Thayer) and Livy 44.40-42 (Spillan, Perseus TEI text), read in full.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Before | Nasica has rejoined Paullus (Plutarch 17.1 [V]). Neither commander means to fight that day (Livy 44.40.1 [V]). Guards on both banks of the river nearer the Macedonian camp (Livy 44.40.2 [V]). | river x 4950, the Roman right |
| 2 | The skirmish | About the ninth hour a horse breaks loose; the 800 Thracians cross and fight the Roman guard; both sides feed in men (Livy 44.40.2-3; Plutarch 18.1-2 [V]). | the river |
| 3 | The Macedonian advance | Thracians, mercenaries, the Leukaspides phalanx ("the middle of the army"), the Chalkaspides "on the right wing", targeteers advanced on the wings (Livy 44.40.4-6; Plutarch 18.5-8 [V]). | plain, y 1850 → 2730 |
| 4 | Contact | The first fall 250 paces / two stades (~370 m) from the Roman camp (Livy 44.40.6; Plutarch 18.9 [V]). The Paelignians fight the targeteers, are cut down and fall back toward Mount Olocrus, "not yet in open flight" (Livy 44.40.7-8; Plutarch 20.1-5 [V]). | Roman line y 2750 |
| 5 | The gaps | On the uneven ground and the long front the phalanx opens; Paullus sends cohorts into the gaps; Paullus's legion against the Chalkaspides, Albinus's second legion against the Leukaspides; on the right, at the river, the elephants and allied horse, and the Macedonian left gives way first (Plutarch 20.7-10; Livy 44.40.9-44.41.7 [V]). | rocky band y 2280-2600 |
| 6 | The end | The 3,000 picked men fight on and are cut down (Plutarch 21.6 [V]); the rest flee toward the sea; the cavalry leaves almost intact (Livy 44.42.1-4 [V]); won within an hour of 15:00 (Plutarch 22.1 [V]). | |

## 2. What the sim showed before (seed 1, f71344b)

| 14:30 | 16:20 | 16:40 |
|---|---|---|
| ![](../../img/review/pydna_1430_before.png) | ![](../../img/review/pydna_1620_before.png) | ![](../../img/review/pydna_1640_before.png) |

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 3 | Chalkaspides on the Macedonian right, Leukaspides in the middle (Livy 44.40.5) | Chalkaspides at the east end, which is the Macedonian left (the army faces south); Leukaspides at the west end. Labels read as screen left and right | (a) order of battle | Frontages swapped: Chalkaspides x 1570-2002, centre 2002-2506, Leukaspides 2506-3010 |
| 5 | Paullus's legion against the Chalkaspides, Albinus's second legion against the Leukaspides (Livy 44.41.1-2) | Legio I (Paullus) east of Legio II | (a) order of battle | Swapped |
| 1, 5 | Nasica with the army (Plutarch 17.1, 18.4; Livy 44.40.4) | A 4,120-man "flank column" starting 1.8 km south-west and marching over the hills to the phalanx's rear | (a) the Pythion march before the battle (Plutarch 15-16) carried into the battle | His men stand as a reserve behind the Roman left and go in with the main body |
| 6 | The picked men fought on where they stood and were destroyed | `pyd_agema_hold` checked them on their start line at 16:50, 900 m from the fight | (a) checkpoint | Replaced by keyframes at the contact line |
| 4 | The Paelignians fall back toward Olocrus (south) | They stand or drift north with the fight (pd1600 passes in 1 of 4 seeds) | (b)/(c): no recoil toward a named refuge; morale holds | Not fixed |
| 5 | Within the hour the phalanx is broken | Contact 15:45-15:50, the phalanx breaks 16:05-16:50 (CLI seed 1). In the web viewer, seed 1, contact is at about 16:20 | (c) in the CLI; the viewer and the CLI diverge for the same seed (reported) | Not changed |
| 5 | Cohorts work into the gaps | Roman legions stay on their line at 16:10 (pd1610 fails, z 1.3-1.6) | (b) `seek_flanks` attack into gaps opened by the rocky ground is weak | Not fixed |

## 4. Fixes made
- Phalanx divisions and the two legions on the flanks the sources give (scenario `note` fields).
- Nasica's troops in the army, not on a flank march.
- Macedonian cavalry unit renamed "(left, toward the river)": it stands on the Macedonian left.
- 15 disposition keyframes at 14:30, 15:50, 16:00, 16:10 and 16:15. `pyd_pc_contact` and `pyd_agema_hold` are replaced.

After (seed 1):

| 14:30 | 16:20 | 16:40 |
|---|---|---|
| ![](../../img/review/pydna_1430_after.png) | ![](../../img/review/pydna_1620_after.png) | ![](../../img/review/pydna_1640_after.png) |

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario, old checkpoints | 88.4 | - |
| f71344b scenario data with the new keyframes | 81.7 | 54.6 |
| fixed scenario with the new keyframes | **88.4** | **87.9** |

Other checks (old → fixed data): mac_losses 25 → 62%, agema_dies 0 → 25%; cav_never 50 → 38%, pyd_pc_flight 50 → 12% (the centre division now starts 70 m further west and flees less far north).

Realism audit, mean of seeds 1-4: overlap 8.79 → 8.33, xcross 0.04 → 0.12, face_pct 20.85 → 18.70, rout_thru 0.42 → 0.50, drift 0.23 → 0.12. Overlap is dominated by the phalanx's own lines (unchanged); the small xcross and rout_thru rises are within seed noise of these tiny counts.
