# Overhead shield cover and pike canopy under fire_geo (cover.diff)

Patch: `/tmp/claude-0/cover.diff`, against ae69751 (main). Nothing is committed and the worktree has been removed.
All new switches default to 0, so the default build behaves exactly as before. They only act when `fire_geo` is on, and only on direct `Missile`-class fire (arrows, javelins, sling stones). Musketry is untouched, except by `fire_sil`.

| switch | what it does | verdict |
|---|---|---|
| `fire_cover` | Overhead shield cover for the ranks behind the front | Micro tests pass. Suite neutral within noise. |
| `fire_canopy` | Raised-pike deflection over a pike block (Polybius 18.30.3) | Lands near the old sarissa missile_def 1.2. Suite neutral. |
| `fire_sil` | Silhouette fill: a horse is a smaller share of its bounding box than a man | Least certain. -7.6 alone at 4 seeds (Austerlitz, Waterloo, Cannae). Optional. |
| `fire_mdef` (existing) | Drops missile_def, now safe to use with the two terms above | Flip together with cover and canopy. |

**Recommendation.** Adopt `fire_cover`, `fire_canopy` and `fire_mdef` together with `fire_geo`. Keep `fire_sil` as a candidate.
- The 24-seed result of all four against fire_geo is -8.2 summed over the real battles. The threshold at 24 seeds is ±10, so this is neutral.
- The three new micro tests go from failing to passing.

## 1. Overhead shield cover (`fire_cover`; `firegeo::shield_cover`)

### How the hits are split
`firegeo::geo_split` splits fire_geo's G into two parts:
- **Front-layer hits.** These are hits within one rank of the face (one file in enfilade). The existing frontal `protection.shield` term still handles them.
- **Deep hits.** These fall past the front rank into the ranks behind: the beaten zone. Raised shields intercept a share of them:

```
cover = raise × min(1, sw/fw) × min(1, sh/(rd·sinθ)) × fill_eff
fill_eff = 1 - (1 - fill)·min(1, fw/sw)·min(1, rd·sinθ/sh)
```

### What each term means
- **Lateral cover.** A shield of width `sw` across a file interval `fw`.
- **Along-ray cover.** A shield of height `sh`, turned to face a missile descending at θ, against the tube rd·sinθ of missiles that fall into one rank's cell.
- **Face fill.** This comes from plane geometry: π/4 for a round or oval shield, half-disc plus triangle for a kite. Overlapping shields (sw > fw) close the gaps "like a roof". The sources are Plutarch, *Antony* 45 ("the surest protection against arrows") and Dio 49.30 ("by the density of the formation under shelter from missiles").
- **Descent angle.** It enters twice: through θ in this formula, and through the deep share, which grows with range.

### `raise`: whether the shields are up
- **Halted:** 1.
- **Walking:** drill (capped at 1) × (1 − v / the unit's `run`). The `run` field is unit data, about 3 m/s for foot (drill_paces.md 2). This form is an assumption [U].
- **Charging, pursuing, fleeing, or in melee:** 0. These men have their shields out for the fight or pressed into the back of the man in front.

### No double counting
A rear-rank hit that a raised shield misses gets only (1 − raise) of the frontal-shield credit. The shield is in one place at a time.

### Shield data
New unit fields `protection.shield_w`, `shield_h` and `shield_shape`. Sources are listed in the data.rs doc comment.

| shield | units | size | source |
|---|---|---|---|
| aspis | all hoplites, hypaspists | 0.9 m round | 0.8–1.0 m, melee_mechanics_ancient.md |
| scutum | legionary, triarius, Libyans | 0.64 × 1.2 m oval | Polybius 6.23.2 (2.5 × 4 ft); Kasr el-Harit/Fayum 0.635 × 1.28 m; Libyans re-armed with Roman arms, Polybius 3.87.3 and 3.114.1 |
| parma | velites | 0.89 m | Polybius 6.22.2 |
| phalangite shield | phalangites | 0.6 m | Asclepiodotus 5.1. Never raised, because both hands hold the pike. |
| Saxon round shield | fyrd | 0.88 m | Gokstad 0.90–0.94 m, Trelleborg about 0.85 m |
| kite | huscarls, Norman foot | 0.55 × 1.09 m | Arnold of Brienz 109 cm; width ≈ half the height on the Bayeux Tapestry [D] |

Units with no sourced shield size keep 0 and get no cover: Persian gerrha, Gallic, Iberian, Indian.

### Typical values
Composite bow against 8 ranks, halted. The multiplier is on the fire_geo hits; it is printed by `cargo test -p battlesim firegeo::cover -- --nocapture`.

| target | cover at 50 m | cover at 190 m | hit multiplier |
|---|---|---|---|
| Hoplites (0.9 m files) | 0.97 | 0.86 | x0.50 to x0.33 |
| Manipular order (1.0 m files, 1.2 m ranks) | 0.62 | 0.56 | x0.66 to x0.55 |
| Shield wall | – | – | x0.54 to x0.32 |
| Testudo (0.65 m files) | – | – | x0.57 to x0.32 |

At Marathon the hoplites advance fast:
- raise is about 0.3 at r = 190 m and 0 at the run.
- The cover multiplier on hits is about 0.96, so cover barely changes their losses.
- A Plataean defeat probability of about 0.03 (missile 0.75 + shield 0.25) already makes arrows weak against them.

This is honest: Herodotus 6.112 has them cross the arrow zone at a run.

## 2. Pike canopy (`fire_canopy`; `firegeo::pike_canopy`)

**Which ranks raise their pikes.** Rank k's point projects beyond the front while (k−1)·rd < reach. Polybius 18.29.5-7: 10 cubits beyond the hands and ranks 2 cubits apart, so five ranks. The remaining ranks hold their pikes raised (Polybius 18.30.3). For the sarissa phalanx that is 10 of 16 ranks.

**Deflection.** A missile descending at slope t travels a ground distance of min(reach/t, chord/2) among upright shafts. The shaft density is raised/(ranks·fw·rd) per m². This is Beer–Lambert:

```
n = (PIKE_D + ARROW_D) · path · raised/(ranks·fw·rd)
deflected = 1 − e^(−n)
```

- **PIKE_D = 3.1 cm.** Derived from Connolly's 5.8 m, 4.05 kg cherry-wood reconstruction (Connolly 2000, pp. 109-112): about 3 kg of wood at 700 kg/m³ [D].
- **ARROW_D = 1 cm.** War-arrow shaft [M].
- **Contact counts as deflection** [assumption: Polybius says the pikes "ward off" the missiles].

**Result.** Composite bow at 50–190 m: about 19% of deep hits are deflected, so phalanx hits fall to x0.84–0.89. This is close to the old missile_def 1.2, which gave x0.83. The constant and the mechanism agree, so `fire_mdef` can now drop all missile_def:
- The shield duplicates (hoplite 1.3, shield_wall 1.6, manipular 1.2) are replaced by `protection.shield` plus cover.
- The sarissa 1.2 is replaced by the canopy.
- The 0.9 values of deep_mass and mounted_wedge are density terms, which the geometry now covers.

## 3. Horses as targets (`fire_sil`)

**The 2.8× is mostly the bounding box.** The box for a horse is 1 × 2.5 m from the front. The silhouette fills about 0.54 of it:
- horse frontal area of about 1 m², the modelling value in arXiv 2310.01748 (horse-race drag);
- plus about 0.35 m² for a seated rider (upright cyclist 0.30-0.36 m²).

A standing man fills about 0.71 of his 0.45 × 1.7 m box (Fanger and Underwood projected-area factor about 0.3 × 1.8 m² DuBois area).

**Result against a 2-rank cav_line at 150 m:**

| aspect | box | silhouette |
|---|---|---|
| frontal | 1.40 | 1.09 |
| oblique (45°) | 2.42 | 2.15 |

So a horse is truly a larger target, but only about 1.1–2.2× a line of men, not 2.8×. Applying the frontal fill to the side view is low confidence.

**Barding.** It does not matter at Pharsalus. Caesar's Gallic and German horse was unarmoured, and Pompeian bow fire on cav_line was only about 2 casualties in seed 1. It would matter for armoured horses: Arrian 3.13.4 (Scythians at Gaugamela) and Xenophon *Anabasis* 1.8.7 (Cyrus' horse, frontlets and breastplates).

**Not implemented.** A horse/rider hit split, with barding for horse hits and a separate disabling probability for a hit horse. I found no source for how often an arrow-struck horse puts its rider out of the fight. Hits on horse and rider still use the rider's protection. This is an open item.

## Micro tests (new, scenarios/tests/)
Test-local libraries hold the testudo formation and the control units, so `common.json` is unchanged. Pod results, 24 seeds, fire_geo vs all switches:

| test | what it compares | fire_geo | +cover/canopy/sil/mdef |
|---|---|---|---|
| archers_vs_hoplites_halt_advance | Same unarmoured-corslet hoplites. One is halted at 100 m; the other walks from 190 m to 100 m, so range alone favours the walker. Checkpoint: walker loses ≥1.2× the halted body. Expected fire casualties, seed 2: 27.7 halted vs 43.5 advancing. | 78.3 | 98.7 |
| archers_vs_testudo | Testudo vs manipular order, halted. Manipular loses ≥1.25×. Median ratio 1.02 with fire_geo, 3.6 with the switches. | 74.9 | 100 |
| archers_vs_pike_phalanx | Phalangites vs a control without the pike tag. Control loses ≥1.1×. Median ratio 1.04 with fire_geo, 1.22 with the switches. | 91.2 | 97.9 |
| arrows_deep_vs_shallow (existing) | Ratio 5.1 with fire_geo, 4.7 with the switches. | 100 | 100 |
| archers_behind_foot | – | 49.1 | 53.4 |
| horse_archers_camel_resupply | – | 71.3 | 67.8 |

## Whole suite: `{"fire_geo":1}` vs `{"fire_geo":1,"fire_cover":1,"fire_canopy":1,"fire_sil":1,"fire_mdef":1}`

### How the seeds were extended
1. At 4 seeds, podab returned WORSE: -29.9 against a threshold of ±24.
2. At 4 seeds the single switches were all within noise and do not add up (summed real-battle delta vs geo):

   | variant | summed delta |
   |---|---|
   | cover | -16.2 |
   | canopy | +7.9 |
   | sil | -7.6 |
   | mdef | 0.0 |
   | canopy+mdef | -18.9 |

   For example, Pydna is +7.8 with canopy, +9.8 with mdef, and +1.6 with both. That points to seed chaos.
3. So I extended: seeds 5-8 gave +12.0, bringing 8 seeds to -9.0 (UNCLEAR).
4. Seeds 9-16 gave -11.2, bringing 16 seeds to -10.1 (UNCLEAR, threshold ±12).
5. Seeds 17-24 brought the **24-seed total to -8.2 (threshold ±10): neutral.**

### Per battle

| battle | geo, 4 seeds | var, 4 seeds | Δ4 | geo, 24 seeds | var, 24 seeds | Δ24 |
|---|---|---|---|---|---|---|
| Agincourt | 76.4 | 79.8 | +3.4 | 78.2 | 81.0 | +2.8 |
| Austerlitz | 77.1 | 72.9 | -4.2 | 79.1 | 79.1 | +0.0 |
| Cannae | 75.6 | 74.6 | -1.0 | 78.2 | 75.1 | -3.1 |
| Cowpens | 82.6 | 82.0 | -0.6 | 79.0 | 78.9 | -0.1 |
| Cynoscephalae | 74.3 | 68.5 | -5.8 | 73.3 | 76.4 | +3.1 |
| Gaugamela | 71.7 | 64.7 | -7.0 | 74.5 | 73.8 | -0.7 |
| Hastings | 71.1 | 70.5 | -0.6 | 69.0 | 66.5 | -2.6 |
| Hydaspes | 72.1 | 72.1 | +0.0 | 74.2 | 71.4 | -2.8 |
| Leuctra | 56.0 | 59.0 | +3.0 | 56.8 | 57.4 | +0.6 |
| Marathon | 67.0 | 66.9 | -0.1 | 71.6 | 71.4 | -0.2 |
| Pharsalus | 94.4 | 85.8 | -8.6 | 96.0 | 92.8 | -3.2 |
| Pydna | 72.6 | 73.1 | +0.5 | 73.2 | 74.1 | +0.9 |
| Thermopylae | 77.3 | 73.0 | -4.3 | 74.3 | 73.0 | -1.3 |
| Waterloo | 74.0 | 70.9 | -3.1 | 71.1 | 70.2 | -1.0 |
| Zama | 85.6 | 84.1 | -1.5 | 84.0 | 83.2 | -0.8 |
| **sum (real)** | | | **-29.9** | | | **-8.2** |

### Without `fire_sil`, 8 seeds
The summed delta is -11.4. Austerlitz and Waterloo are 0.0, as expected, because sil is the only switch that touches musketry: cavalry under musket fire. Hydaspes is -8.7 without sil and +3.5 with it, which is noise of the same size as the effects.

### Notes on the two battles named in the brief

**Marathon.** The variant is neutral (-0.2 at 24 seeds). The -5.2 that fire_geo caused (earlier report) is not undone. The reason is that the Greek wings advance and then run through the arrow zone, so `raise` is about 0.3 and then 0, as section 1 explains. The cost of running through the arrows is now explicit, not hidden in a constant.

**Pharsalus.** -3.2 at 24 seeds. In a local 4-seed eval, cae_wins fails in 1 of 4 seeds (bimodal flip).
- The manipular cohorts have only about 0.6 cover, because 1.0 m files are wider than a 0.64 m scutum.
- The old manipular missile_def of 1.2 had acted as about the same cover.
- Cohorts that closed files under arrows, as in the testudo, would get about 0.93. Formation tightening under fire is a separate mechanism and is not modelled.

Caesar's cavalry is hit only lightly by bows in the sim, so the horse question does not drive Pharsalus.

## Open items
- `raise` while walking, drill × (1 − v/run), is an assumption [U].
- Contact as deflection for the pike canopy [assumption].
- The kite-shield width [D].
- The horse side silhouette.
- Horse/rider hit split with barding needs a sourced disabling probability for a hit horse.
- No automatic close-up (synaspismos or testudo) under missile fire. The testudo exists only as a test formation.

## Files
- `crates/sim/src/firegeo.rs`: shield_cover, pike_canopy, geo_split, MAN_FILL/HORSE_FILL, a print test.
- `crates/sim/src/combat.rs`: raise, layer, the deep-hit split.
- `crates/sim/src/tuning.rs`: the three switches.
- `crates/sim/src/data.rs`: shield fields and `shield_fill`.
- `crates/sim/src/lib.rs`: the `BSIM_DEBUG_COVER=<element name>` debug line.
- `crates/sim/data/ancient.json` and `crates/sim/data/medieval.json`: shield sizes.
- Three new scenarios in `scenarios/tests/`.
