# Line against line: square facing, frontage against frontage, no pile-ups

Patch: `/tmp/claude-0/lines.diff` (against main f9d2957; not committed; worktree removed). It adds three switches, all default 0. With `{}` and with BASE, the output is byte-identical to f9d2957 apart from the wall-clock line, checked on Marathon, Cannae, Zama, Pydna and Leuctra at seed 1.
Measurement tools: `/tmp/claude-0/lines_tools/{lgeo,bout,stack,tab}.py`, which read `--snap` files with `kw`.

BASE = `{"contact_face_k":3,"flank_once_k":1,"melee_mult":6,"melee_kill_k":1,"standoff_k":1,"steel_k":0.05,"cav_cav_k":0.4,"melee_class_k":1,"flight_physio_k":1,"pursuit_enc_k":1,"impact_once_k":1,"push_once_k":1}`

## Recommendation
- **Turn on `line_face_k: 1` and `line_charge_k: 1` (on top of BASE).**
  - Pod A/B against BASE, real-battle sum: +10.2 at seeds 1-4 and +26.4 at seeds 5-8.
  - That is **+18.3 at 8 seeds, which is BETTER** (the threshold at 8 seeds is 17).
  - Bodies now face square: the median off-square angle falls from 16-58° to 0-13°.
  - Contact width per bout roughly doubles to quadruples (table B).
- **Keep `line_room_k` off for now, although it is the physically correct rule.**
  - It ends the stacking: 52-93% of engaged body-minutes overlapping an engaged friend falls to 0-12%, and contact width per bout reaches 0.9-1.0 of the pair overlap.
  - It costs −45.1 against fc at 4 seeds (Agincourt −16.6, Hydaspes −10.9, Thermopylae −6.8).
  - Those battles were relying on stacked bodies. The mechanism they need (compression killing) is missing; see below. Adopt it together with that mechanism.

## Root causes found (trace evidence, `--snap` seed 1 under BASE)
1. **F9: bodies pivot onto the centre of the target.**
   - The stationary turn in `movement.rs` faced `bearing(target.pos − pos)` for any Firing or Hold body with a target.
   - Charging bodies run at `tp = target.pos` and wheel to their direction of travel.
   - Marathon 07:25: the Persian blocks of the line turn from 180° to 105-164°, firing at the taxeis' centres up to 50 m to one side. They meet a 101 m taxis corner-on with 2-5 m of contact (kw).
   - Median off-square angle of front contacts: Marathon 58°, Zama 30°, Cannae 24°, Gaugamela 42°, Waterloo 41°.
2. **Pile-ups: formed friends are no obstacle.**
   - `clear_step` let a formed body walk through formed friends (only fugitives were blocked).
   - `separate()` exempted any friend in melee ("passage of lines").
   - Bout step-backs, the push and the Sabin lull pulse moved bodies by `pos +=` straight into their supports.
   - Bodies in a line with 1 m intervals pivoted into their neighbours. For example, the Cannae hastati turn 15-20° at the halt.
   - Result: 52-93% of engaged body-minutes overlap an engaged friend (Cannae 0.91, Zama 0.70, Cynoscephalae 0.78, Pydna 0.67). At Cannae 8-15 maniples stand on one spot, and 10 Libyan bodies do the same.
   - The "15 Roman contacts on one Gallic block" were bodies standing inside each other.

## Mechanisms (switches, `tuning.rs`, each with sources in the code comment)
### `line_face_k`
- New helper `World::square_to(i, j)` (tactics.rs) picks the face of enemy body j that body i stands before: the face whose line i's centre lies furthest beyond.
- If that face overlaps i's frontage, it returns the bearing square to it, the lateral offset, and the face half-length.
- It returns None for loose targets (no face) and for targets wholly off i's frontage. In that case the old behaviour applies, so an overlapping wing still wheels in.
- It is used for the Firing/Hold turn (movement.rs) and for the Firing `goal_facing` (tactics.rs).
- Sources: Polybius 18.29; Asclepiodotus xii.11; Vegetius 3.14-15; Hdt 6.111-112.

### `line_charge_k`
- A formed body charging an enemy whose face lies across its own frontage runs straight at that face, square to it.
- It inclines laterally only as far as it must to cover the face, at most 1:3 (the oblique step), and never toward a neighbour in line (`dressing`).
- A formed attacker closing at a walk within 2 × inf_charge_dist turns square to the face before it.
- Facing is set by the line and the enemy front (`sq_want`), not by the direction of march.
- Sources: Polybius 15.13-14; Hdt 6.111; line_dressing.md.

### `line_room_k`
- A formed foot or horse body is stopped behind a formed friend in its path, unless one of the two is withdrawing (relief through the intervals, Polyb. 15.13-14, Livy 8.8).
- A friend in the press no longer exempts the pair from keeping apart.
- A block in line cannot pivot into its neighbour (`friend_turn_clear`).
- Displacements stop at the supports (`room_step`): the push, the bout step and the lull pulse. A push cut short marks the loser as `cramped`, which is the existing compression-disorder term (compression_crush.md).
- In `room_behind`, a friend that would advance but is held up by the body in front now counts as pressing ("pressed forward by eager soldiers behind", compression_crush.md).
- No new constants. The only numbers are geometric tolerances: 0.5 m contact clearance as in `clear_step`, 0.1 m and 0.05 m deepening thresholds, and the existing 2 × inf_charge_dist.

## Measurements (local, `--snap` with kw, mean of seeds 1-2; V2 = BASE+face+charge, V3 = V2+room)
Definitions:
- **off-square:** |180° − angle between facings| of front contacts.
- **per-bout width:** each fighting pair's kw ÷ the lateral overlap of the two boxes along the striker's front. Pairs in a lull are excluded. This is the contact width per bout, as asked.
- **eng ÷ overlap:** kw summed over pairs ÷ the overlap of the two sides' fronts, counting bodies within 60 m of an enemy.
- **duty:** share of near-front formed body-minutes (front enemy within 15 m) in each state: fighting (kw > 0, not in a lull), lull, or off (stand-off or closing).
- **episode:** run length in minutes of continuous contact per body.
- **stacked:** share of engaged body-minutes overlapping an engaged formed friend by more than 2 m.
- **melee/pursuit:** casualties by cause, seed 1.

| battle | var | off-square ° | per-bout width ÷ pair overlap | eng ÷ near-front overlap | duty fight / lull / off | contact episode min p50/p90 | stacked share | pile p90 | engaged k man-min | melee/pursuit cas (seed 1) | pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| marathon | BASE | 58 | 0.08 | 0.04 | 0.49 / 0.06 / 0.45 | nan / nan | 0.28 | 3.0 | 14.1 | greek 38/0 / persi 1556/3177 | 10.0 |
| marathon | V2 | 8 | 0.32 | 0.21 | 0.45 / 0.08 / 0.47 | nan / nan | 0.42 | 3.0 | 44.8 | greek 152/0 / persi 2323/6385 | 11.0 |
| marathon | V3 | 4 | 0.83 | 0.24 | 0.40 / 0.14 / 0.46 | nan / nan | 0.08 | 3.0 | 43.0 | greek 119/1 / persi 2147/6150 | 11.0 |
| zama | BASE | 30 | 0.14 | 0.43 | 0.59 / 0.04 / 0.37 | 1.5 / 6.5 | 0.70 | 8.0 | 43.3 | rom 617/459 / car 1299/4523 | 11.5 |
| zama | V2 | 8 | 0.54 | 0.57 | 0.59 / 0.06 / 0.35 | 2.0 / 6.0 | 0.74 | 5.5 | 46.7 | rom 975/582 / car 1621/8274 | 13.0 |
| zama | V3 | 6 | 0.97 | 0.35 | 0.56 / 0.04 / 0.41 | 2.0 / 8.0 | 0.01 | 2.5 | 40.2 | rom 827/1423 / car 1626/3431 | 12.5 |
| cannae | BASE | 24 | 0.15 | 0.34 | 0.56 / 0.04 / 0.39 | 2.0 / 7.5 | 0.91 | 18.0 | 60.0 | rom 933/1450 / car 2079/12886 | 8.5 |
| cannae | V2 | 10 | 0.22 | 0.33 | 0.54 / 0.04 / 0.41 | 2.0 / 9.0 | 0.91 | 17.5 | 65.7 | rom 1314/12338 / car 1858/8170 | 8.5 |
| cannae | V3 | 6 | 0.91 | 0.14 | 0.62 / 0.02 / 0.36 | 3.0 / 20.0 | 0.01 | 2.5 | 66.3 | rom 1468/12170 / car 2035/5807 | 9.5 |
| pydna | BASE | 16 | 0.38 | 0.57 | 0.69 / 0.07 / 0.25 | 2.0 / 8.5 | 0.67 | 6.0 | 71.2 | mac 1491/5532 / rom 1039/439 | 7.0 |
| pydna | V2 | 3 | 0.69 | 0.66 | 0.69 / 0.07 / 0.23 | 2.0 / 9.5 | 0.71 | 5.5 | 75.5 | mac 1804/2393 / rom 1110/101 | 7.5 |
| pydna | V3 | 0 | 0.96 | 0.35 | 0.59 / 0.04 / 0.38 | 3.0 / 17.0 | 0.02 | 3.0 | 64.0 | mac 1675/5059 / rom 878/612 | 7.5 |
| cynoscephalae | BASE | 37 | 0.27 | 0.24 | 0.49 / 0.06 / 0.45 | 1.0 / 4.5 | 0.78 | 6.5 | 21.1 | mac 705/7168 / rom 641/3012 | 9.5 |
| cynoscephalae | V2 | 26 | 0.39 | 0.26 | 0.36 / 0.07 / 0.56 | 1.0 / 4.0 | 0.81 | 8.0 | 35.2 | mac 661/7485 / rom 788/3483 | 10.0 |
| cynoscephalae | V3 | 39 | 0.71 | 0.23 | 0.47 / 0.05 / 0.48 | 2.5 / 7.5 | 0.03 | 3.5 | 27.2 | mac 327/3092 / rom 752/9343 | 8.5 |
| pharsalus | BASE | 36 | 0.14 | 0.47 | 0.69 / 0.03 / 0.29 | 3.5 / 15.0 | 0.52 | 8.0 | 82.6 | cae 1811/3090 / pom 1850/2890 | 14.0 |
| pharsalus | V2 | 13 | 0.66 | 1.04 | 0.63 / 0.01 / 0.35 | 3.0 / 10.5 | 0.43 | 6.0 | 73.9 | cae 1263/293 / pom 1319/5322 | 18.0 |
| pharsalus | V3 | 3 | 0.97 | 0.38 | 0.56 / 0.03 / 0.41 | 3.0 / 11.5 | 0.04 | 3.0 | 82.7 | cae 1679/2408 / pom 1544/3959 | 16.0 |
| leuctra | BASE | 32 | 0.10 | 0.19 | 0.68 / 0.04 / 0.28 | 2.5 / 8.0 | 0.79 | 4.0 | 13.6 | boeot 299/1225 / spart 90/427 | 5.5 |
| leuctra | V2 | 37 | 0.10 | 0.42 | 0.70 / 0.05 / 0.25 | 3.5 / 9.5 | 0.71 | 3.5 | 20.7 | boeot 881/668 / spart 413/419 | 6.0 |
| leuctra | V3 | 18 | 0.55 | 0.39 | 0.56 / 0.06 / 0.39 | 2.5 / 9.5 | 0.01 | 2.0 | 11.3 | boeot 178/2093 / spart 104/289 | 7.5 |
| thermopylae | BASE | 32 | 0.12 | 0.15 | 0.49 / 0.10 / 0.41 | 2.0 / 4.5 | 0.71 | 3.5 | 11.6 | greek 71/455 / persi 740/416 | 10.5 |
| thermopylae | V2 | 14 | 0.34 | 0.31 | 0.51 / 0.10 / 0.39 | 2.0 / 4.5 | 0.78 | 4.0 | 17.0 | greek 107/804 / persi 784/0 | 10.5 |
| thermopylae | V3 | 4 | 0.86 | 0.32 | 0.58 / 0.07 / 0.35 | 2.0 / 9.0 | 0.00 | 2.0 | 8.0 | greek 29/136 / persi 473/2253 | 10.0 |
| hastings | BASE | 30 | 0.12 | 0.17 | 0.71 / 0.04 / 0.26 | 2.0 / 13.5 | 0.43 | 3.0 | 22.0 | en 424/2202 / nm 388/3 | 13.5 |
| hastings | V2 | 19 | 0.36 | 0.33 | 0.62 / 0.04 / 0.34 | 2.0 / 9.0 | 0.45 | 3.5 | 22.7 | en 557/1475 / nm 401/2 | 13.0 |
| hastings | V3 | 14 | 0.42 | 0.17 | 0.48 / 0.01 / 0.50 | 2.0 / 9.5 | 0.01 | 1.5 | 15.2 | en 427/590 / nm 540/87 | 10.0 |
| agincourt | BASE | 31 | 0.20 | 0.33 | 0.66 / 0.04 / 0.30 | 2.0 / 12.5 | 0.67 | 5.5 | 20.9 | en 678/465 / fr 352/867 | 11.0 |
| agincourt | V2 | 0 | 0.92 | 0.51 | 0.66 / 0.04 / 0.30 | 2.0 / 14.0 | 0.52 | 6.0 | 19.8 | en 633/104 / fr 215/2740 | 11.0 |
| agincourt | V3 | 0 | 0.97 | 0.43 | 0.65 / 0.03 / 0.33 | 4.0 / 22.0 | 0.03 | 2.0 | 28.1 | en 1086/726 / fr 303/306 | 10.5 |
| gaugamela | BASE | 42 | 0.06 | 0.29 | 0.92 / 0.00 / 0.08 | 3.0 / 40.0 | 0.79 | 9.0 | 22.5 | mac 737/1042 / per 860/14897 | 15.0 |
| gaugamela | V2 | 23 | 0.18 | 0.51 | 0.85 / 0.01 / 0.14 | 3.0 / 27.0 | 0.78 | 8.0 | 34.5 | mac 842/2192 / per 1397/16759 | 14.0 |
| gaugamela | V3 | 10 | 0.46 | 0.28 | 0.76 / 0.03 / 0.21 | 2.0 / 14.0 | 0.04 | 2.0 | 23.5 | mac 341/881 / per 1074/12381 | 14.0 |
| hydaspes | BASE | 28 | 0.14 | 0.36 | 0.80 / 0.03 / 0.18 | 3.0 / 9.0 | 0.65 | 7.0 | 13.1 | mac 233/324 / ind 881/11699 | 16.0 |
| hydaspes | V2 | 28 | 0.38 | 0.39 | 0.87 / 0.01 / 0.12 | 3.0 / 9.5 | 0.65 | 4.0 | 9.4 | mac 116/0 / ind 490/8984 | 13.0 |
| hydaspes | V3 | 10 | 0.99 | 0.48 | 0.76 / 0.03 / 0.21 | 2.5 / 6.5 | 0.12 | 2.0 | 13.8 | mac 173/2581 / ind 855/9851 | 11.5 |
| cowpens | BASE | 10 | 0.27 | 0.61 | 0.74 / 0.01 / 0.24 | 3.0 / 7.5 | 0.29 | 3.0 | 5.8 | us 17/59 / br 62/245 | 8.0 |
| cowpens | V2 | 0 | 0.78 | 1.02 | 0.73 / 0.06 / 0.22 | 3.0 / 7.0 | 0.25 | 2.5 | 8.3 | us 21/0 / br 27/271 | 9.5 |
| cowpens | V3 | 0 | 0.98 | 0.92 | 0.69 / 0.07 / 0.24 | 2.0 / 5.0 | 0.07 | 2.0 | 6.7 | us 17/2 / br 41/284 | 8.5 |
| waterloo | BASE | 41 | 0.17 | 0.24 | 0.56 / 0.03 / 0.41 | 2.0 / 8.0 | 0.55 | 5.0 | 72.2 | fr 815/1627 / al 537/3296 | 19.0 |
| waterloo | V2 | 47 | 0.34 | 0.32 | 0.43 / 0.05 / 0.52 | 1.0 / 6.0 | 0.61 | 8.0 | 113.7 | fr 557/7903 / al 471/2038 | 18.0 |

(Austerlitz was not measured, and Waterloo only for BASE and V2: both were stopped for time.)

What this shows:
- **Geometry.**
  - Under V2 bodies face square: 0-14° at Marathon, Zama, Cannae, Pydna, Pharsalus, Thermopylae, Agincourt and Cowpens.
  - Exceptions: Cynoscephalae 26° (bodies come up out of column in the mist, and pile-ups remain), Leuctra 37°, Hydaspes 28°, Waterloo 47°.
  - Contact width per bout rises from 0.06-0.38 to 0.18-0.92, and with room to 0.42-0.99.
  - With room, a pair in contact fights across essentially its whole overlap: frontage against frontage.
  - Stacking falls from 0.28-0.91 to 0.00-0.12, and the p90 pile (enemy bodies on one body) from 3-18 to 1.5-3.5.
- **Duty cycle is unchanged.** Fight 0.4-0.7, lull 0.01-0.14, off 0.25-0.5 under all variants. I did not force continuous contact.
- **Engaged man-minutes** rise only where width was the limit: Marathon 14k → 43-45k, Cynoscephalae 21k → 35k (V2), Leuctra 14k → 21k (V2). Elsewhere they stay about the same, because width per bout rose while stacked double-counting fell. The old "13-30× short" premise assumed continuous contact; this is not a duty-cycle fix.

### Stand-off and bout behaviour after the change (Sabin, JRS 2000)
- Lines stand square at a stand-off and surge locally. The median contact episode is 2-3 min and the p90 is 4-22 min. Contact never stays continuous across a whole line.
  - The longest single episodes are 20-73 min. They are encircled or crammed bodies: Cannae's centre, and Agincourt V3, where the French van is pinned by its own pressing rear battles.
- **Stand-off distance** for bodies not in contact with a front enemy within 30 m, median / p75:
  - BASE and V2: 1-6 m / 2-15 m, i.e. "a few yards".
  - V3: 7-19 m. This includes the second-line bodies now held behind their own front line (their nearest front enemy is 10-20 m beyond the friend), so it is not a larger stand-off of the front rank.
- **Bouts** (step back by bout_step_m 8 m plus a 90 s lull) are per pair and local. Marathon has 118-188 bouts, Cannae 350-452, Pydna about 420.
  - The lull share is small (2-14%). Most non-contact time is "off": the 8 m gap after a bout is re-closed only when the attacker re-charges.
  - So the surge-and-step-back rhythm already exists. Its tempo (bout_end_k, bout_step_m, bout_lull_s) should be recalibrated against melee_tempo_*.md. I did not change it.
- **Residual non-contact on a square front:** rigid boxes. After a bout, a 101 m taxis touching one 53 m Persian block at a few metres cannot also reach the neighbouring block standing 3-6 m further back. Its Melee act holds it stationary.
  - This is consistent with Sabin's local surges, so I left it.
  - A deformable front (segments that can bulge forward up to a step, the counterpart of `seg`'s push-back) would be the physical refinement if wider simultaneous contact were wanted.

## Pod A/B (4 seeds per label, whole suite; labels `lines_*`)
| battle | defaults `{}` | BASE | +face (f) | +face+charge (fc) | fc−BASE s1-4 | fc−BASE s5-8 | fc−BASE 8 seeds | +room (fcr3) | fcr3−fc |
|---|---|---|---|---|---|---|---|---|---|
| agincourt | 75.9 | 75.3 | 67.7 | 77.8 | +2.5 | -17.8 | -7.7 | 61.2 | -16.6 |
| austerlitz | 84.7 | 79.7 | 75.4 | 74.2 | -5.5 | -1.7 | -3.6 | 83.8 | +9.6 |
| cannae | 78.2 | 59.0 | 74.8 | 62.6 | +3.6 | +5.5 | +4.6 | 64.6 | +2.0 |
| cowpens | 82.5 | 77.9 | 80.6 | 81.4 | +3.5 | +2.8 | +3.1 | 82.0 | +0.6 |
| cynoscephalae | 81.7 | 70.3 | 84.3 | 70.7 | +0.4 | +6.2 | +3.3 | 67.1 | -3.6 |
| gaugamela | 75.2 | 76.0 | 73.8 | 79.7 | +3.7 | -2.3 | +0.7 | 78.8 | -0.9 |
| hastings | 70.6 | 67.6 | 66.0 | 66.9 | -0.7 | -2.0 | -1.3 | 63.2 | -3.7 |
| hydaspes | 82.6 | 89.6 | 71.3 | 88.3 | -1.3 | +11.5 | +5.1 | 77.4 | -10.9 |
| leuctra | 54.7 | 48.2 | 49.8 | 52.3 | +4.1 | +3.4 | +3.8 | 47.0 | -5.3 |
| marathon | 70.3 | 74.0 | 69.5 | 75.1 | +1.1 | +9.2 | +5.1 | 74.9 | -0.2 |
| pharsalus | 97.3 | 89.6 | 96.2 | 94.5 | +4.9 | +23.3 | +14.1 | 92.8 | -1.7 |
| pydna | 80.3 | 83.3 | 83.5 | 82.4 | -0.9 | +1.5 | +0.3 | 83.2 | +0.8 |
| thermopylae | 76.6 | 81.9 | 72.1 | 74.4 | -7.5 | -9.0 | -8.2 | 67.6 | -6.8 |
| waterloo | 75.4 | 70.3 | 68.8 | 70.8 | +0.5 | -1.2 | -0.3 | 66.0 | -4.8 |
| zama | 87.0 | 84.0 | 83.1 | 85.8 | +1.8 | -3.0 | -0.6 | 82.2 | -3.6 |

Summed real-battle deltas:

| comparison | 4 seeds (1-4) | 8 seeds |
|---|---|---|
| f vs BASE | −9.8 | |
| fc vs BASE | +10.2 | +18.3 (seeds 5-8: +26.4) → BETTER |
| fcr3 vs BASE | −34.9 | |
| fcr3 vs fc | −45.1 (clear) | |

Other runs:
- fcr2 (room without the pressing rule): −34.6.
- fcr3 + `crush_k`: 1 is −3.2 against fcr3 (mixed: Cynoscephalae +13, Leuctra +11, Hydaspes +9, Pharsalus −21). It does not restore Agincourt (+3.7).
- Against the current defaults `{}`: BASE −46.3, fc −36.1, fcr3 −81.2. Most of that is BASE, i.e. F1 and the contact fix, notably Cannae −19 and Cynoscephalae −11.

Tests:
- `pike_vs_horse` swings ±17 between seed sets in both directions (−16.9 at seeds 1-4, +16.2 at seeds 5-8).
  - Mechanism: with square charges, the three regiments of horse arrive together. Two simultaneous break-before-contact rolls at p ≈ 0.034 each, and in 2 of 4 seeds the battalia breaks.
  - This is a real consequence of a co-ordinated charge, not a bug.
- `second_front_legion`: flank_contact timing 75% at seeds 1-4 and 100% at seeds 5-8.

## Battles that drop, and what they were leaning on
- **Agincourt** (fc −7.7 at 8 seeds; room −16.6 more). The French now meet the English men-at-arms square and full-width; under BASE the contact was corner-on, 31° off. Seeds 5-8 under fc: the French win 3 of 4.
  - With room, the French van can neither give ground (its rear battles press, so it is `cramped`) nor stack. It holds at M 0.8 while cohesion falls to 0.5, and nothing kills it.
  - It was leaning on: the corner-on contact (width understated) and, with room, crowding that does not kill.
  - Missing mechanism: compression killing the crammed and exhausted (Wavrin, "could not lift their arms"; compression_crush.md §4). The F1 report also lists fatigue → blows and a single field-killing path (F10). `crush_k` alone does not fix it.
- **Thermopylae** (fc −8.2; room −6.8 more). leonidas_killed fails in 3 of 3 seeds under V3 and persian_win in 1 of 3. Persian losses rise from 2-5% to 9-10%, toward Herodotus' heavy losses.
  - It was leaning on: several Persian bodies stacked on the Greek block's single face, which gave the Persians frontage the narrows did not have.
  - Missing mechanism: the third-day end came from encirclement and missiles (Hdt 7.225, "overwhelmed with missiles") and the Persians driven on from behind (7.223). That is compression again, plus fire at close range on a block that cannot reply.
- **Hydaspes** (room −10.9). Indians and elephants trapped by Coenus are no longer stacked on.
  - The F1 report already names the missing mechanism: the encirclement crush, with elephants trampling their own side (Arrian 5.17).
- **Austerlitz** (fc −3.6): within noise. Waterloo, Hastings and Zama (room −3 to −5): within noise.
- **Gains under fc:** Pharsalus +14.1, Marathon +5.1, Hydaspes +5.1, Cannae +4.6, Leuctra +3.8, Cynoscephalae +3.3, Cowpens +3.1.

## Historical checks
- **Marathon (Hdt 6.111: the Athenian line lengthened to equal the Median front).**
  - The Greek front (x 700-2065) and the Persian front (715-2067) overlap end to end.
  - Under V2 and V3 the Persian blocks stay square at 3-8° (58° under BASE). Contact forms along the overlap at 0.83 of the pair overlap per bout (0.08 under BASE). Greek melee casualties are 119-152 (38 under BASE).
- **Zama (Polyb. 15.13-14).**
  - The scenario's orders already script the closing: principes follow, then extend the front to the wings, then the triarii extend beyond them.
  - Under V3 the principes no longer walk into the hastati's ground (stacked 0.70 → 0.01; p90 pile 8 → 2.5). Each body's contact covers its overlap (0.97).
- **Cannae (the crescent and the compression).**
  - Under V3 the 8-15-deep stacks of maniples on one Gallic block are gone (0.91 → 0.01), and contact per bout is 0.91 of the overlap.
  - Compression now shows as `cramped` and held ground, not as overlapping bodies. The longest locked episodes (p90 20 min) are the encircled centre. Romans' pursuit dead (seed 1) are about 12k.
  - Square facing works with the radially deployed crescent, because each Roman body squares to the face of the Celtic block before it, not to a common axis. That is why it does not hurt Cannae the way hold_line_k did (fc +4.6).
- **Pydna (phalanx against maniples).** Square at 0-3°, width per bout 0.69-0.96. The standoff mechanism still gives Roman melee dead of about 900-1100 casualties.
- **Cynoscephalae.** The armies come up in column in the mist, and the Roman left is deployed obliquely. Off-square stays 26-39° here. Stacking is 0.03 under V3.

## Open items
- Compression killing (Agincourt, Thermopylae, Hydaspes) must come before `line_room_k` can be adopted.
- Bout tempo recalibration against melee_tempo_*.md (coordinator).
- A deformable front, only if the tempo research wants wider simultaneous contact.
- The stand-off metric under V3 should exclude supports standing behind a friend.
