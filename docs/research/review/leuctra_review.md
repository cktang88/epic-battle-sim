# Leuctra (371 BC): realism review

Reviewer group rvG, 2026-11-30. Scenario: `scenarios/leuctra.json`. Derivation of the keyframes: `docs/research/grading/leuctra.md`, section "Disposition keyframes".

Sources:
- **[V]**: Xenophon *Hell.* 6.4.8-15 (Brownson, Loeb) and Diodorus 15.55-56 (Oldfather, Loeb), read for this review.
- **[S]**: Plutarch *Pel.* 23. Only a summary and one short quotation could be fetched.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Deployment | A plain lay between the armies; each side's horse stood in front of its phalanx (Xen 6.4.10 [V]). The Lacedaemonians were no more than 12 deep, the Thebans at least 50 shields deep, aimed at the king's part of the line (6.4.12 [V]). The best troops were on one wing; the weak wing was told to avoid battle and fall back gradually, in "oblique formation" (Diod 15.55.2 [V]). The Lacedaemonians came on "in crescent" (15.55.3 [V]). | Boeotians y 1130-1340, Spartans y 1906, column opposite the Spartiates (x 1614) |
| 2 | Oblique approach | The phalanx was drawn obliquely to the left, the massed left leading (Plut 23.1 [S]) | Column ahead, right wing set back to the west |
| 3 | Cavalry action in front | The horse met before the hoplites saw the advance. The Spartan horse was quickly beaten and fell back onto its own hoplites (Xen 6.4.13 [V]). | Between the lines |
| 4 | Fronts lock | The Spartans began to extend their right to envelop the column. Pelopidas ran out with the 300 before they could finish (Plut 23.2 [S]). Cleombrotus' men were winning at first (Xen 6.4.13 [V]). | ~y 1550-1600 |
| 5 | Spartan right pushed back | Deinon, Sphodrias and Cleonymus fell, and the king was carried off. The wing gave way "under the pressure of the Theban mass" (Xen 6.4.14 [V]), in order at first (Diod 15.56.2 [V]). | South toward y 1906 |
| 6 | Left gives way; the camp | The left gave way when it saw the right pushed back. The army crossed the trench in front of the camp and grounded arms where it had set out, on a hill slope (Xen 6.4.14 [V]). | Trench y 2230, camp ridge ~y 2450 |

Decisive action: the column against the king's wing, with the Sacred Band on its shoulder. The allied left hardly fought (Xen 6.4.15 [V]; Paus 9.13.11 [S]).

## 2. Before (f71344b)

![13:05 before](../../img/review/leuctra_1305_before.png)
![13:15 before](../../img/review/leuctra_1315_before.png)
![13:40 before](../../img/review/leuctra_1340_before.png)
![14:30 before](../../img/review/leuctra_1430_before.png)

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 1 | Allied line of 7,000 at 8 deep | 7 × 113 m bodies on a 675 m line, overlapping by 16 m each at deployment | (a) | Line 700-1500 (800 m) |
| 1 | Boeotian right, 2,500 at 8 deep | 5 × 56 m bodies on a 225 m line, overlapping | (a) | Line 1250-1537 (287 m) |
| 4-5 | The allied left hardly engaged and gave way when the right was pushed back (Xen 6.4.14-15 [V]) | The allies marched 650 m to the empty ground the refused Boeotian wing had left, at (1130,1250). They wheeled 40° onto the column's west flank and rear (seed 1, 13:20-13:45: centroid (1260,1270), facing 43°, depth 640 m) and helped break the column in 2 of 3 seeds. | (a) The order aimed at ground, not at the enemy wing, and the left had no order to give way | Attack aimed at `boeotian_right`. New order: withdraw in line behind the trench to the camp once the Lacedaemonian wing is 30% routed or the king is down (Xen 6.4.14). The allies now reach the camp (`lc_d4_allies` 0.88). Some allied bodies still turn onto the column's flank on the way (engine target selection, see 6.2). |
| 4-5 | The column pushes the Spartiates back (Xen 6.4.14 [V]) | The column often stalls face to face, or routs (Boeotian win 37-62% of seeds) | (b) Push and depth law, documented in `leuctra_deepdive2_report.md` and `leuctra_frontage_report.md` | Not fixed (engine) |
| 5 | About 400 of 700 Spartiates dead; Cleombrotus killed (Xen 6.4.13-15 [V]) | Spartiate losses 5-20%; Cleombrotus never killed | (b) A losing stand costs almost nothing | Not fixed |
| 6 | The Lacedaemonians reform at the camp | `lc_d4_spartans` 0.14: the Lacedaemonian survivors are still in the field, or the Spartans have won | (b), following from the row above | - |
| 3 | The Spartan horse falls back on its own hoplites (Xen 6.4.13 [V]) | It does: routs at 13:06-13:08 and flees south through the phalanx. The old position check measured a routed command's centroid, which the engine excludes. | research | Check removed; `spartan_cav_first` (routs) covers it |
| 1-2 | Oblique, column leading; cavalry in front | Correct in every seed: at 13:05 the column is 200 m ahead of the refused right, and the horse clash between the lines | - | Keyframes `lc_d1_*` and `lc_d0_*` pass 8/8 |

## 4. Fixes made
- Allied attack aimed at the Boeotian wing opposite (Diod 15.55.3).
- New order: the allied left gives way and withdraws in line behind the trench to the camp (Xen 6.4.14).
- Allied and Boeotian-right frontages corrected to the files their numbers make.
- 12 disposition keyframes: deployment depths and frontages, the oblique approach, the fronts locking, the push, the camp. They replace 3 position checks.

After:
![13:05 after](../../img/review/leuctra_1305_after.png)
![13:15 after](../../img/review/leuctra_1315_after.png)
![13:40 after](../../img/review/leuctra_1340_after.png)
![14:30 after](../../img/review/leuctra_1430_after.png)

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario (old checkpoints) | 54.2 | - |
| old orders and lines, new checkpoints | 66.1 | 76.0 |
| **new** | **67.4** | **85.8** |

Keyframes, 8 seeds:
- Deployment, oblique approach and contact: 0.92-1.00.
- `lc_d3_spartans` 0.72 and `lc_d3_column` 0.63 (the push happens in only some seeds).
- `lc_d4_allies` 0.88.
- `lc_d4_spartans` 0.14.

Realism audit, mean per snapshot over seeds 1-12:

| | overlap | xcross | face_pct | rout_thru | drift |
|---|---|---|---|---|---|
| before | 0.098 | 0.016 | 29.7 | 0.057 | 0.011 |
| after | 0.022 | 0.007 | 21.9 | 0.043 | 0.014 |

Drift is within noise. Seeds 7-12 are 0.022 before and 0.007 after.

Pod A/B: `rvG_base` against `rvG_fin` (4 seeds, my three scenarios). The shared queue had not reached these jobs when I wrote this. Read with `scripts/runpod/podget.sh rvG_base rvG_fin`.

## 6. Engine findings
1. **The column cannot beat the Spartiates face to face.** This is already documented in `leuctra_deepdive2_report.md`: the push law and lethality give no decision in a losing stand. Repro: seeds 1 and 3 of `battlesim run scenarios/leuctra.json`. The Theban column routs at 13:28 in seed 1.
2. **Foot under a named attack order still take the nearest enemy.** In a viewer run at 13:40, allied bodies 5-7, ordered against `boeotian_right`, are in melee with the Theban column's flank. This is the `order_stick` behaviour, which is built but switched off.
3. **Withdrawn bodies keep stale facings.** The allies reach the camp after a `withdraw` with `facing: 0`, but stand at facings of 250-307° with a spread of 60-95°. This is the engine-realism agent's "stale facing" item.
