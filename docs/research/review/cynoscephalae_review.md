# Cynoscephalae (197 BC): realism review

Reviewer group rvH, 2026-11-30. Scenario `scenarios/cynoscephalae.json`. The derivation of every keyframe is in the "Disposition keyframes" section of `docs/research/grading/cynoscephalae.md`.

Sources:
- **[V]** read in full: Polybius 18.19-27 (Shuckburgh) and Livy 33.7-10 (Spillan).
- **[S]** Hammond (JHS 1988), from the existing notes.
- **[C]** reconstruction.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 0 | Fog and the ridge | **Fog:** after rain the fog lies so thick that "neither the standard-bearers could see the road" (Livy 33.7.2 [V]; Polybius 18.20.7-9 [V]).<br>**Philip's camp** lies beyond the Cynoscephalae hills. He posts a guard on the summit (Livy 33.7.3 [V]; Polybius 18.20.9 [V]).<br>**The fight for the heights:** the advance guards meet on the summit, the fight swings back and forth, and the Aetolian horse saves the Romans (Polybius 18.21-22 [V]). | Ridge crest y 2050; Philip's camp north of it |
| 1 | Deployment | **Romans:** Flamininus draws up his whole army "close to the hills" (Polybius 18.22.4 [V]), "in the bottom of the valley" (Livy 33.8.6 [V]). The right stays put with the elephants in front; the left advances (Polybius 18.23.8 [V]; Livy 33.8.6 [V]).<br>**Philip** climbs with the peltasts and the right of the phalanx and occupies the summit. Nicanor is to bring the rest "at once" (Polybius 18.24.1-4 [V]) and "with all speed" (Livy 33.8.9 [V]). Philip doubles the depth and closes up to the right (Polybius 18.24.9 [V]); he "lessened the extent of the front one half, and doubled the files" (Livy 33.8.13-14 [V]). | Philip's right on the crest at x 1680-2190; Romans at y 2800-3000 |
| 2 | Macedonian right wins | The right charges downhill "superior in weight" and drives the Roman left back (Polybius 18.25.2-3 [V]; Livy 33.9.1 [V]). | south slope below the right |
| 3 | The left caught forming | **The left:** "had but just made the ascent, was only beginning to show on the ridge" (Polybius 18.25.3); "part just in the act of mounting the ridge, and part halting on it and not yet beginning to descend" (18.25.6); "still in column of march" (18.25.7 [V]); "a column rather than a line of battle ... had scarcely mounted the top of the hill" (Livy 33.9.3 [V]).<br>**The centre:** stood watching "as on a spectacle" (Livy 33.9.2 [V]).<br>**Flamininus** leads the right, elephants first, up at the left, which breaks at the elephants' charge (Polybius 18.25.4-7 [V]; Livy 33.9.4-5 [V]). | crest, east of Philip's right |
| 4 | The tribune | One tribune with about 20 maniples leaves the victorious right. Philip's division is "much farther forward than the rest"; the tribune "making a small circuit" falls on its rear. The Roman left faces round again (Polybius 18.26.1-5 [V]; Livy 33.9.8-10 [V]). | behind (upslope of) Philip's phalanx |
| 5 | End | Philip withdraws. The Romans pursuing the left are "already approaching the tops of the hills". The surrender gesture is cut down; about 8,000 Macedonians are killed and 5,000 captured, against 700 Romans (Polybius 18.26.6-27.6 [V]; Livy 33.10 [V]). | ridge tops |

Decisive action: the elephants and the Roman right against the unformed left, then the tribune's rear attack on the victorious right.

## 2. What the sim showed before (seeds 1-4, f71344b)

![08:30 before](../../img/review/cynoscephalae_0830_before.png)
![09:00 before](../../img/review/cynoscephalae_0900_before.png)
![09:30 before](../../img/review/cynoscephalae_0930_before.png)
![10:45 before](../../img/review/cynoscephalae_1045_before.png)

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 1, 3 | Nicanor's left comes *up* the hill from the camp to the north, in column, and is just topping the crest when struck | 38 syntagmata stand as one 3 km column *along* the crest, x 3100-6160, facing west; the tail is 2.5 km east of any Roman. Keyframes: 08:30 z ≈ 3.0 (position) and 2.1 (facing); 09:30 z ≈ 7 (depth: 1.8 km of column lying along the crest) | (a) positions | **Built, not adopted.** Columns climbing the north slope, heads below the crest (`cyn_blocked_column_from_north.patch`). Battle fidelity is 73.0 against 70.6 and disposition closeness 72.8 against 42.1, but two things go wrong. First, the left reaches the crest, converts to phalanx in about 10 minutes and holds the Roman right frontally: `left_routs` falls from 100% to 37.5%, and the Romans lose 1 run in 8. Second, the realism audit worsens (12 seeds: overlap 0.318 → 0.204, but rout_thru 0.466 → 0.516 and drift 0.655 → 0.748). This exposes engine mechanisms: (b1) and (b2) below. |
| 1 | Philip's right halves its front, doubles its files and closes up to the right (Polybius 18.24.9; Livy 33.8.13-14) | Bodies spread over 512 m, with 14 m gaps between peltast bodies and a 78 m hole between peltasts and phalanx; about 300 m of men | (a) positions | **Built, not adopted** (`cyn_blocked_closed_right.patch`: bodies 2 m apart, about 350 m). Audit, 12 seeds: overlap 0.318 → 0.152 and xcross 0.077 → 0.026, but drift 0.655 → 0.803 and rout_thru 0.466 → 0.525. Bodies placed shoulder to shoulder slide while idle: (b3). The keyframe `cyn_d0830_mac_right` records the miss (front z ≈ 1.6). |
| 4 | Tribune takes 20 maniples by "a small circuit" onto the rear of the phalanx, which is far down the slope (Livy 33.9.8; Polybius 18.26.2-4) | Route via (2150, 1850): back up to the crest the phalanx started from, about 700 m behind where it now fights. The tribune reached it in 3 of 8 runs. | (a) orders | Single waypoint (2550, 2450) just upslope of the phalanx's fighting position. `tribune_rear` 37.5% → 50%; audit not worse. |
| 2 | Phalanx faces downhill at the Romans | At 09:00 the right's mean facing is 60-105° (east). The Roman ala sinistra overlaps its east end, and bodies turn to face it (z 3-4.7). | (b) front fragmentation and change of front (engine-realism agent) | Reported. |
| 3 | Elephants break the column "by the mere charge" (Polybius 18.25.7) | The 8 elephants rout at 09:23-09:24, before contact, in every seed checked | (b) elephant morale or missiles before contact. Repro: `battlesim run scenarios/cynoscephalae.json --seed 1`, event "Elephants (8 beasts) routs!" at 09:24 | Reported. |
| 3 | The column stays unformed on rough ground (Polybius 18.25.7) | A move order with `formation: sarissa_phalanx` turns the march column into phalanx formation in under 15 minutes, uphill over the `rocky` crest | (b1) formation change not slowed by slope or rough ground or done on the move | Reported. |
| all | 700 Roman dead | 3,400-5,000 Roman losses | (b) | Not fixed. |

Engine items (b) for central handling:
- **(b1)** A march column ordered `formation: sarissa_phalanx` converts in minutes while climbing over rough ground.
- **(b2)** A column caught by a frontal attack on the crest does not collapse. Historically the left broke at the elephants' charge alone.
- **(b3)** Formed bodies placed 2 m apart in one line drift and slide while idle. Drift rises from 0.66 to 0.80 when Philip's right is closed up as the sources say.

## 4. Fixes made
- The tribune's route is a "small circuit" onto the phalanx's rear (Livy 33.9.8).
- 12 disposition keyframes:
  - 08:30: Philip's right on the crest (position, facing, front, depth, spread); Nicanor's left still coming up the north slope; the Roman left and right at the foot of the slope.
  - 09:00: the right driving downhill; the Roman left giving way; the Roman right still in place.
  - 09:30: the Roman right up the slope; the left on the crest in column (depth 400 ± 200).
  - 10:15: the phalanx far forward; the tribune behind it; the Roman right on the ridge tops.
- Research notes corrected:
  - Livy 33.8 has Philip, not Nicanor, halve the front.
  - Livy 33.7-10 is now verified, which closes the geometry doc's open items.
- Two sourced position fixes are built but held back by the audit rule and the engine items above, as patches. They are listed in the hand-off report.

After (`cynoscephalae.json` with the tribune fix):
![08:30 after](../../img/review/cynoscephalae_0830_after.png)
![09:00 after](../../img/review/cynoscephalae_0900_after.png)
![09:30 after](../../img/review/cynoscephalae_0930_after.png)
![10:45 after](../../img/review/cynoscephalae_1045_after.png)

## 5. Numbers

Fidelity, 8 local seeds (all variants carry the 12 new keyframes):

| variant | battle fidelity | disposition closeness | left_routs | tribune_rear | rom_win |
|---|---|---|---|---|---|
| f71344b scenario data | 69.6 | 42.2 | 100% | 37.5% | 100% |
| adopted: tribune route | **70.6** | 42.1 | 100% | 50% | 100% |
| + closed-up right (held back) | 68.1 | 43.0 | 87.5% | 62.5% | 100% |
| + column from the north (held back) | 73.0 | 72.8 | 37.5% | 12.5% | 87.5% |

Realism audit, mean of seeds 1-12:

| variant | overlap | xcross | face_pct | rout_thru | drift |
|---|---|---|---|---|---|
| before | 0.318 | 0.077 | 50.0 | 0.466 | 0.655 |
| adopted | 0.305 | 0.061 | 50.0 | 0.482 | 0.591 |
| closed-up right | 0.152 | 0.026 | 50.9 | 0.525 | 0.803 |
| column from the north | 0.204 | 0.031 | 42.6 | 0.516 | 0.748 |

Pod A/B, 4 seeds, the f71344b scenario data with the new keyframes (`rvH_base`) against the fixed scenarios (`rvH_fix`): gaugamela 83.6 → 93.0, hydaspes 78.9 → 86.0, cynoscephalae 72.0 → 72.4. The summed delta is +17.4, inside podab's 4-seed threshold of ±24 for one group, but every battle moves up.

## 6. Remaining issues
- The Macedonian left's geometry: a 3 km column along the crest. The sourced fix is ready but held back until (b1) and (b2) are fixed.
- Philip's right is not closed up. The sourced fix is ready but held back by (b3).
- Elephants rout before contact.
- The Mac right turns east to face the overlapping ala.
- Roman losses are 5-7 times the sources'.
- Minor and unsourced for this battle: the Roman legions and alae alternate (legio II, ala sinistra, gap, legio I, ala dextra), not alae on the flanks. There is a 530 m gap in the Roman centre. Left as they are.
