# Repeated-charge loop and missiles through friends: deep-dive report

Patch: /tmp/claude-0/charge.diff (against 9371813, uncommitted; every change is behind a new Tuning field, default off; with the defaults the patched binary gives byte-identical results to HEAD (Hastings and Pydna seed 3 checked)).
No heldout/ files were read. Evals: pod, `scripts/runpod/podab.sh`, whole training suite, 4 seeds first, extended by podab only when unclear.

## 1. Repeated-charge loop (heavy horse vs a steady hedge of points)

### Micro test
`scenarios/tests/knights_vs_schiltron.json`: 2 x 250 Norman knights (leader aggression 0.85) attack 1,500 Scottish spearmen (scenario-local unit with a 12-ft spear, reach 3.6 m) in a scenario-local `schiltron` formation (all-round, cav_resist 0.95), 1 h. Checkpoints: the schiltron never routs [A]; spearmen's losses below 8% [B]; the horse loses 1-35% [B] (the sources give no figure, so this only asks for some loss).

### Root cause (trace evidence)
- The cycle is: `resolve_charges` refusal (combat.rs), then Withdraw 300 m and `recoil = true`. After 300 s in Hold, `rejoin_order` (movement.rs) puts the body back under its attack order. `decide_attack` then charges again at `cav_charge_dist`. The cav-vs-foot melee recoil (combat.rs, "cavalry does not stay in a static melee") feeds the same cycle.
- A refusal costs only 0.12 cohesion and 0.04 morale. Both recover during the 5-minute re-form. It costs no men, no fatigue and no blown horses, and nothing is remembered. Seed 1 timeline: refusals at 15:03, 15:12, 15:22, 15:31 and 15:41, roughly every 9-10 min, for the whole hour.
- Each new charge that is not refused rolls break-before-contact again. With BSIM_DEBUG_CHARGE (the patch adds a mounted-branch print), seed 8 gives `s=0.81 resist=0.95 p_break=0.006` per attempt. After about 5 refusals one roll succeeds at 15:43: the schiltron "breaks before Norman knights 0's charge" with 0 men lost and routs (45% lost in the pursuit). This happens in 2 of 17 seeds (seeds 8 and 16). The English horse lose 0 men in every seed. So the battle is decided by an endless free lottery, not by the hedge.
- The same loop appears in the training suite: Hastings seed 1 has 280 `charge_refused` events (164 with the fix), and Waterloo has 136 (104 with the fix).

### Fix (3 switches; data and sources in the tuning.rs doc comments)
All three apply only to a "hedge": a target formation with cav_resist >= 0.75 (`HEDGE_RESIST`: square, pike, sarissa, schiltron, shield wall, hoplite phalanx, battalia, or stakes). They do not apply to a line, a deep mass or manipular order. Refusals at elephants are excluded; the riders are not demoralised there (cav_shun_eleph note).
- `refuse_mem` (0.3): horse reluctance grows with each refusal. `P(refuse) = 1-(1-p)(1-refuse_mem)^n`, where n is the number of failed charges at that body; one failure is forgiven per 30 min.
- `refuse_cost` (1): each failed charge costs the horse.
  - Men: poisson(0.02 x front files x resist x steadiness).
  - Horses: blown +0.25 and fatigue +0.1. cavalry_charges.md section 6 gives 10-20% of stamina per gallop charge [E].
  - Morale: -0.03 x the number of earlier failures.
  - Barbour, The Bruce XI and the Vita Edwardi Secundi describe horses killed on the spears at Bannockburn and Deyncourt slain.
- `refuse_max` (2): the commander stops throwing the horse at the hedge.
  - The limit is round(refuse_max x (0.5 + leader aggression)) failures at the same body.
  - The horse then waits beyond the body's missile reach (at least 1.5 x charge distance) and does not charge.
  - It charges again once the hedge is shaken (not Steady, steadiness more than 0.15 below its value at the last failure, or changing formation), is engaged in melee by other troops, or one failure has been forgiven after 30 min.
  - Sources: Falkirk 1298 (the schiltrons were broken by archers, then the horse rode in; Guisborough); Waterloo, 6-15 charges in about 2 h (melee_dynamics.md 7); "recoil after 1-3 failed contacts" and 2-4 gallop charges a day (cavalry_charges.md) [E].
- A failed melee recoil from formed foot also counts as a failed charge (Courtrai, Waterloo).

### Results
Micro tests, 24 seeds (pod):

| Test | Base | With fix | Delta |
|---|---|---|---|
| knights_vs_schiltron | 73.9 | 99.2 | +25.2 |
| cav_vs_square | 98.3 | 97.8 | -0.5 |
| pike_vs_horse | 98.0 | 98.0 | 0 |
| order_rejoin | 64.0 | 64.0 | 0 |

Locally at 24 seeds, sch_holds goes from 91.7% to 100% and horse loss from 0% to a median of 1.4%.

Training suite, `{"refuse_mem":0.3,"refuse_cost":1,"refuse_max":2}`, label charge_rh. The summed real-battle delta was -1.3 at 4 seeds, -1.7 at 8, -3.7 at 16 and **-7.7 at 24**, all UNCLEAR (threshold ±10). Per battle at 24 seeds:

| Battle | Base | With fix | Delta |
|---|---|---|---|
| Agincourt | 78.8 | 77.7 | -1.1 |
| Austerlitz | 83.9 | 80.7 | -3.1 |
| Cannae | 67.8 | 67.8 | 0 |
| Cowpens | 79.6 | 79.6 | 0 |
| Cynoscephalae | 77.8 | 78.4 | +0.6 |
| Gaugamela | 79.0 | 77.4 | -1.6 |
| Hastings | 72.2 | 71.6 | -0.6 |
| Hydaspes | 81.6 | 78.8 | -2.8 |
| Leuctra | 54.3 | 54.8 | +0.5 |
| Marathon | 72.0 | 72.0 | 0 |
| Pharsalus | 96.2 | 96.2 | 0 |
| Pydna | 78.3 | 78.8 | +0.5 |
| Thermopylae | 76.7 | 76.7 | 0 |
| Waterloo | 70.7 | 70.8 | +0.0 |
| Zama | 84.2 | 84.2 | 0 |

Waterloo checkpoints, local, 4 seeds:
- squares_hold [A] improves from 75% to 100%.
- ney_cav_cost and ney_cav_contact are unchanged.
- milhaud_front_squares [C, position] gets worse, from a median of 592 m to 765 m. The waiting horse stands off at max(1.5 x 250 m, musket reach + 40 m), farther back than Ney's horse, which milled on the plateau. A shorter stand-off is a possible refinement.

Recommendation: turn the set on only if the held-out validator confirms it. On training it is neutral to slightly negative (unclear at 24 seeds), and it removes the free-lottery break of a steady hedge.

An earlier version also charged refusals at non-hedge bodies (deep_mass) for costs. It gave -23.2 at 4 seeds, with Gaugamela -6.2 and Hydaspes -9.8, and was replaced by the hedge-only version above.

## 2. Bows and other missiles firing through friendly bodies

### Root cause
- In `combat.rs` compute_fire, the line-of-fire factor `clear_w` (traj_k / mask_exact) is computed only for `DamageClass::Ballistic | Roundshot`. For `Missile` it is fixed at 1.0.
- In `tactics.rs` targeting, `flat` likewise covers only firearms and guns.
- So bows, crossbows, slings, javelins and pila shoot through any friendly body at full effect.
- Example: at Agincourt the French crossbows stand behind their vanguard (y=820 vs 900) and shoot through it.

### Fix: `mask_missile` (with weapon flag `lob`)
- Missile fire is masked by friends on the line. Flat-trajectory missiles are blocked: crossbow, javelin, pilum, thrown axe and scorpion.
- Weapons flagged `lob` (longbow, shortbow, composite, Cretan, horse and Indian bows, sling) shoot the masked share at a high arc, at `mask_missile` times the aimed effect.
  - Strategikon II.6 (Dennis p. 27): archers behind four ranks "are forced to shoot up high ... their arrows are ineffectual". Arrian, Ektaxis: archers in the 9th rank shoot over 8 ranks.
  - Bannockburn: the English archers were stopped from shooting over their own horse (Black 2005, via fire_masking.md).
  - No source gives the size of the loss. 0.3 is [E].
- Rays run from each of the shooter's files to the part of the target directly in front of it. Only a friend nearer the target than the shooter masks: `tactics::fire_clear_rays`, `facing` mode. This is needed because the matched-fraction rays used for muskets slant across neighbouring maniples, and in Pydna they masked hastati in contact (r = 3 m).
- Debug: `BSIM_DEBUG_FIRE=MASK` prints each masked missile shot.

### Micro test
`scenarios/tests/archers_behind_foot.json`: three identical fyrd targets about 100 m off. One is shot by 600 longbowmen on a clear wing, one by 600 longbowmen behind 1,600 dismounted men-at-arms, and one by 600 crossbowmen behind such a line.
- Base: 21.1% / 19.5% / 16.0% target losses. The masked bodies fire almost freely.
- mask_missile=0.3: 21.1% / 11.2% / 0.0%. Fidelity goes from 56.9 to 100.
- mask_missile=0.6: masked_bow is 15.7%.

### Training suite (all UNCLEAR-to-WORSE)

| Variant (label) | Summed real-battle delta | Per-battle |
|---|---|---|
| 0.3, original rays (charge_mm) | +0.6 at 4 seeds, -10.5 at 8, **-13.8 at 16: WORSE** | at 16: Pydna -9.2, Thermopylae -7.2, Hydaspes -6.5, Cannae -5.8, Pharsalus -1.2, Cynoscephalae +5.2, Gaugamela +5.7, Agincourt +0.7, Hastings +1.1 |
| 0.6, original rays (charge_m6) | **-9.9 at 24: WORSE** (threshold ±10) | Pydna -11.4, Hydaspes -4.1, Cannae -3.4, Cynoscephalae +2.6, Hastings +1.9, Gaugamela +1.6, Marathon +1.5, Zama +1.3 |
| 0.3, facing rays (charge_mf) | **-30.9 at 4: WORSE** | Hydaspes -19.3, Cannae -10.2, Gaugamela -8.7, Marathon -5.5, Thermopylae -3.0, Agincourt -1.9, Cynoscephalae +6.9, Zama +4.9, Leuctra +3.5, Hastings +2.1, Pydna -0.1 (the Pydna loss is fixed) |
| 1.0, flat missiles only, facing rays (charge_m1) | +5.1 at 4 seeds, **-10.7 at 8: UNCLEAR** (threshold ±17); stopped at 8 by the coordinator, because the base is being superseded | at 8: Cannae -9.4, Hydaspes -5.9, Pydna -3.8, Gaugamela -1.4, Pharsalus -1.0, Cynoscephalae +6.3, Hastings +3.4, Zama +2.3; archers_behind_foot test +32.8 |

What the masking hits in training (BSIM_DEBUG_FIRE=MASK, seed 1):
- Hydaspes: Dahae horse archers behind the Macedonian horse; Indian longbowmen behind the elephants and infantry.
- Gaugamela: Parthian and Sacian horse archers and Persian line archers behind their own horse and foot; the flip to a Persian win in seed 1 is mostly pursuit.
- Thermopylae: the "Archer hazarabam" placed behind the waves. Greek fire losses change little (22 to 7); the outcome flips through pursuit, which is bimodal.
- Cannae: Balearic slingers behind the lines, and Gallic javelins.

Many training scenarios place their archers and horse archers behind their own bodies and were calibrated with that free fire. So the switch is historically right in mechanism (Agincourt crossbows; the micro test) but costs training fidelity until those deployments are reviewed. For example, sparabara-style mixed bodies are one element at Thermopylae, Marathon and Gaugamela.

Recommendation: keep mask_missile off for training. Judge it on correctness and re-measure it on the new base (contact, melee and morale reworks), as the coordinator asked; 1.0 (flat missiles blocked, bows and slings unpenalised) is the least disruptive variant. Cannae (Balearic slingers and Gallic javelins behind the lines) is the most consistent loser in every variant; review that deployment before blaming the mechanism.

## Files
- crates/sim/src/tuning.rs: refuse_mem, refuse_cost, refuse_max, mask_missile (docs and sources).
- crates/sim/src/world.rs: element fields fails, fail_tgt, fail_s and fail_t.
- crates/sim/src/combat.rs:
  - HEDGE_RESIST, charge_fails, note_failed_charge, hedge_holds.
  - Refusal memory in resolve_charges.
  - Melee-recoil hook.
  - Missile clear_w.
  - Debug prints.
- crates/sim/src/tactics.rs: stand-off in decide_attack; fire_clear_rays / target_clear_rays (facing mode); fire_arc and targeting for missiles.
- crates/sim/src/data.rs and data/{ancient,medieval}.json: weapon `lob` flag.
- scenarios/tests/knights_vs_schiltron.json and scenarios/tests/archers_behind_foot.json: new tests.
