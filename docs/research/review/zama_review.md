# Zama (202 BC): realism review

Reviewer group rvR, 2026-11-30. Scenario `scenarios/zama.json`. Keyframe derivations: "Disposition keyframes" in `docs/research/grading/zama.md`.

Sources: **[V]** Polybius 15.9-16 (Shuckburgh) and Livy 30.33-35 (Spillan), read in full from the Perseus TEI texts. No source gives distances other than the stade between Hannibal's second and third lines, and no clock times.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Deployment | Hastati with intervals; the principes "immediately behind them at some distance", not covering the intervals, because of the elephants; triarii behind; velites in the intervals; Laelius left, Masinissa right (Polybius 15.9.6-9; Livy 30.33.1-3 [V]). Hannibal: 80+ elephants in front, 12,000 mercenaries, then the Libyans and Carthaginians, then the army of Italy "somewhat more than a stade" behind; Numidian allies left, Carthaginian horse right (Polybius 15.11.1-3; Livy 30.33.4-7 [V]). | Roman centre x 2800; lines y 1310-1470 / 1720-2200 |
| 2 | Elephants and horse | Some elephants turn on their own Numidians and Masinissa strips the Carthaginian left of its horse; the rest go down the lanes or off to the right; Laelius routs the Carthaginian horse and pursues with Masinissa (Polybius 15.12.1-6; Livy 30.33.12-16 [V]). | |
| 3 | First infantry clash | The heavy lines advance, "except Hannibal's army of Italy, which remained in its original position" (Polybius 15.12.7 [V]). The mercenaries give way; the Carthaginians do not support them; the two fight each other and the hastati; the principes come up (15.13 [V]; Livy 30.34.1-8). | |
| 4 | The refusal | Survivors are kept off the veterans' line with levelled spears and go to the wings (Polybius 15.13.9-10; Livy 30.34.9 [V]). | |
| 5 | Scipio re-forms | Wounded carried back, hastati recalled and drawn up opposite the enemy centre; principes and triarii in close order deploy on either flank (Polybius 15.14.1-4; Livy 30.34.11 [V]). | in front of the veterans |
| 6 | Second clash | "for a long time undecided, the men ... falling dead without giving way a step" (Polybius 15.14.5-6 [V]). | veterans' line y 2200 |
| 7 | Cavalry return | Masinissa and Laelius return and charge the rear; most are cut down in their ranks (Polybius 15.14.7-9; Livy 30.35.1-2 [V]). | behind the veterans |

## 2. What the sim showed before (seed 1, f71344b)

| 07:15 | 07:45 | 08:15 | 08:45 |
|---|---|---|---|
| ![](../../img/review/zama_0715_before.png) | ![](../../img/review/zama_0745_before.png) | ![](../../img/review/zama_0815_before.png) | ![](../../img/review/zama_0845_before.png) |

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 3 | The veterans remained in their original position (Polybius 15.12.7) | Ordered at 07:30 to advance on the hastati when the second line engaged; they left their ground (y 2200 → 1965 by 07:45) | (a) orders: no source | The order is now an explicit hold, citing Polybius 15.12.7 and 15.13.9-10 |
| 5 | Principes and triarii come up on the flanks of the hastati for the clash with the veterans, after the first two lines are beaten (Polybius 15.13.9-15.14.4) | At the mercenaries' rout (07:30) the principes and triarii were sent round the wings against the second line | (a) orders: wrong target and moment | They now attack `car_vets` via the same flank points once the second line is half routed; the hastati are re-sent against the veterans at the same trigger |
| 5 | One Roman line (hastati centre, principes and triarii on the wings) | The flank commands converge on the veterans' centroid instead of extending the line; principes stand at 40-70 degree angles | (b) "attack <command>" with deploy keep sends each command's centre to the target's centroid (same root as the Cannae convergence); front fragmentation (engine-realism agent) | Not fixed |
| 6 | The veterans fight "for a long time" and give no ground | The veterans (11,997 men, untouched) rout en masse at 08:05-08:13 before any Roman line reaches them; car morale drained "army 51%" | (b) army-wide demoralisation drain on fresh, uncommitted reserves; Polybius 15.16.4 says Hannibal kept them back so that they "might not see what was happening". Repro: f71344b + this diff, `battlesim run scenarios/zama.json --seed 1`, routs of "Veterans of Italy" 08:05-08:13; with `BSIM_TUNE='{"army_news":1}'` they stand to 09:15 | Not fixed (engine switch `army_news`, default 0). The zd0830/zd0900 veteran keyframes fail and record it |
| 2/7 | Masinissa drives off the Numidian allies at once (elephants turned on them); both wings pursue and return on the rear | `car_cav_l_routed` fails in 3/3 seeds; Masinissa is pushed back behind the Roman line (y 1080-1190 at 07:45-08:00); Laelius stands near his start after the Carthaginian horse breaks; neither returns | (b) javelin horse against javelin horse; no elephant panic into its own side; the return on the rear is the "Zama returning cavalry" mechanism listed as in progress in the README | Not fixed; zd0930 cavalry keyframes fail |
| 1 | 80 elephants (Polybius 15.11.1; Livy 30.33.4) | 20 elephant elements of 12 men | (a) scale, noted in the grading file | Not changed (elephant elements are a modelling unit; not a position issue) |

## 4. Fixes made
- `car_vets`: hold (Polybius 15.12.7, 15.13.9-10); was an unsourced advance.
- The re-forming: principes and triarii attack the veterans round the wings when the second line is half routed; the hastati go against the veterans at the same moment (Polybius 15.14.2-4; Livy 30.34.11).
- 25 disposition keyframes at 06:30, 07:30, 08:30, 09:00 and 09:30. The four old position checks are replaced.

After (seed 1):

| 07:15 | 07:45 | 08:15 | 08:45 |
|---|---|---|---|
| ![](../../img/review/zama_0715_after.png) | ![](../../img/review/zama_0745_after.png) | ![](../../img/review/zama_0815_after.png) | ![](../../img/review/zama_0845_after.png) |

The veterans now stand on their line until the army-wide drain breaks them (08:05-08:15 in seed 1), which no source supports.

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario, old checkpoints | 83.3 | - |
| f71344b scenario data with the new keyframes | 84.1 | 72.2 |
| fixed scenario with the new keyframes | 80.8 | 65.2 |

The fix costs 3.3 points at 8 seeds (inside the ±5 noise, but a consistent sign at 4 seeds too). The mechanism: with the veterans' unsourced advance removed they no longer meet the hastati at y 1965, and they then break from the army-wide drain without contact, so the Roman lines end up chasing them and miss the 08:30-09:00 keyframes. With the engine's `army_news` switch on (veterans not demoralised by what they cannot see), the fixed orders score above the old ones on the same keyframes (4 seeds: 70.9 against 66.3). The fix is adopted on the sources (realism over score) and the drop is reported for the central engine work.

Other checks (old → fixed data, 8 seeds): rom_losses 75 → 62%, car_cav_r_routed 88 → 50%, rom_hast_holds 88 → 75%, zm_rom_killed 12 → 0%.

Realism audit, mean of seeds 1-4: overlap 1.20 → 1.19, xcross 0.02 → 0.17, face_pct 13.05 → **7.95**, rout_thru 0.26 → 0.26, drift 0.75 → 1.05. The drift and xcross rises are small; the veterans now stand idle longer, and the flank commands' wheel crosses the hastati's rear.
