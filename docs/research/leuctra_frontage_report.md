# leuc: Leuctra frontage / stacking deep dive

All switches default off; with defaults the build is bit-identical to HEAD (checked on Leuctra, 16 runs).
Patch: /tmp/claude-0/leuc.diff

## Root causes (trace evidence, seed 1, BSIM_DEBUG_MELEE on the column)
1. **Share starvation plus summed push.** `melee_pair` gives each pair the full overlap `w` (≈60 m), and the column's
   `engaged_share` runs out after the first pair. Later pairs show `sh 0.00`, so the column puts 0 pressure on them while
   each one puts its full pressure on the column. `push_sum_k` then compares the column's received total (3 bodies,
   on_a 800-1600) with one mora's received value (0-500), giving s = -1.00 on pairs the column wins one-to-one.
   The same overlap also counts the killing about three times on both sides.
2. **Convergence.** A charging body steers on the enemy *centre*. Separation is skipped against a friend in melee, and
   `clear_step` ignores friends. By 13:10 the column, the three morai, the Sacred Band and allied blocks 6-7 all had
   their centres within 40 m of one another.
3. **No decision once the frontage is shared correctly.** Per-file pressure (BSIM_DEBUG_PRESS) is column 9.3/m
   (depth 2.30, q 1.26) against Spartiates 7.7/m (depth 1.69, q 1.43, coh 0.88). That is a ratio of 1.2, so s ≈ 0.09:
   about 30 m/h of ground given and a push drain of about 0.006/min against recovery of 0.04. The battle stalls at about
   1.5% losses for each side. The baseline's Boeotian wins came from artefact 1.
4. **Why x_contact_cap=2 hurts Pydna.** It caps first come, first served (a later pair with w<1 does not fight at all)
   and gives the stacked second line no credit. Proportional sharing without depth credit gives Pydna 76.2. Adding the
   stacked bodies' ranks as depth gives 84.4, against 85.0 at baseline. Pydna's result rests on the maniples' weight
   through depth.

## Switches added (tuning.rs)
- `front_share` 1: each face is shared in proportion to demand, and the push is decided pair by pair on equal frontage.
  2: as 1, plus the depth of the stacked layers counts in the shove. 3: as 2, but the face is shared out point by point
  using projected intervals, so bodies side by side keep their whole width and only overlapping ones split it (order
  independent).
- `no_stack`: a body cannot march into an engaged friend's footprint.
- `charge_lane`: a charging body aims at the part of the enemy face across its own path.
- Debug: BSIM_DEBUG_PRESS="<name>" prints the per-factor breakdown of the pressure.

## Fidelity (16 runs; Leuctra variants also checked at 32 runs)
| | leuc | pydna | cyno | cannae | zama | phars | hast | therm |
|---|---|---|---|---|---|---|---|---|
| base | 60.5 | 85.0 | 81.7 | 70.7 | 86.9 | 59.4 | 64.9 | 67.7 |
| fs1 | 53.9 | 76.2 | 75.9 | 68.9 | 85.7 | 53.6 | - | - |
| fs2 | 51.2 | 84.4 | 75.9 | 64.3 | 86.5 | 54.1 | - | - |
| fs3 | 51.9 | 81.4 | 77.7 | 58.5 | 85.4 | 55.5 | 68.7 | 71.3 |
Leuctra at 32 runs (base 58.6): charge_lane 54.4, no_stack 45.6, fs3+charge_lane 54.2, fs3+give_ground_disorder 54.1.

## Recommendation
Turn nothing on. The frontage model is correct, but the current calibration depends on the overcount: Cannae's centre
giving ground (push_sum) and much of the frontal decisiveness. Next steps: (a) the depth/push law (1+0.5 ln(1+r/4) makes
50 ranks against 12 only ×1.36; Xen. 6.4.14 and Diod. 15.55.4 credit the mass), (b) the push-to-morale coupling,
(c) recalibration of Cannae and Pydna under fs3. Checkpoint `right_pushed_back` (1670,2000) is centred 100 m behind
the 1906 deployment line, while the scripted advance makes the fronts meet at y≈1560-1600, so it needs about 400 m of
retreat. Re-centre it about 100 m behind the contact line (≈1700). Not applied.
