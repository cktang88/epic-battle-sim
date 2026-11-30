# Fire hit probability from target geometry (constants audit Top-10 #3, F-8/F-9/F-15/F-16/F-18)

Patch: `/tmp/claude-0/firegeo.diff`, against a5476e1 (= origin/main when the work started; it is later than 70ef9cb). Nothing is committed and the worktree has been removed.
Switches: all are new, all default to 0, and the default build is byte-identical in behaviour.

| switch | what it does | verdict |
|---|---|---|
| `fire_geo` | Geometric hit model (new `crates/sim/src/firegeo.rs`). Replaces `target_mult` on direct fire and canister. Removes the direct-fire elevation bonus 1+dz/r (dz goes into the descent angle instead). Replaces the prone 1/(1+3k) (a prone man is 0.5 m high). On roundshot it replaces the x1.4 mounted factor and sqrt(target_mult): lane = presented width + 0.25 m (this equals the old 0.7 m for a man seen from the front). | **Candidate.** Micro tests improve; suite is flat within noise (-9.4 at 8 seeds). |
| `fire_sigma` | Shooter state acts on the dispersion sigma, not linearly on p. This covers quality, suppression (moved out of the rate of fire), smoke, controlled volley, and the first volley. The first volley is cut to load care only, x1.2 (musket_fire.md: "modest, 1.1-1.3x"); its clean-air part is already the smoke term (F-15). | **Keep off.** -21.7 vs geo at 4 seeds (Hydaspes -12.7, Pydna -12.5). Unresolved. |
| `fire_mdef` | Drops the formation `missile_def` (F-9: it duplicates `protection.shield`). | **Keep off.** -8.3 on top of geo+sigma (Gaugamela -8.6, Cynoscephalae -7.5, Hastings -5.8). See below. |

## Model (firegeo.rs)
Per-shot hit probability against a target:

```
p = p_hit(r) x G(target, sigma) / G(line3 reference, sigma)
```

- **Anchor.** The existing p_hit tables stay the battle anchor against the 2-3 rank line (missile_and_firearms.md section 5: "Line 1.0 reference"). The geometry only redistributes p by target.
- **What G is.** G is the probability that the shot reaches a body.
  - **Height at the front face.** y0 ~ N(h/2, sigma_v), where sigma_v = sigma0 + alpha·r.
  - **Descent slope.** t = tan(theta), from sin 2a = g·r/v^2, plus atan(dz/r) for height difference.
  - **Time in the man-height band.** The shot stays below head height for a ground length h/t. That length is the beaten zone; for a flat ball it covers the whole chord of the body.
  - **Chord.** The chord of the body is area / presented width. In enfilade the chord is the length of the line.
  - **Crowd term.** Along the length l that the shot spends in the band, P = 1 - exp(-rho·a·(l+b)). Here rho is bodies/m², and a and b are the body's width across the ray and its thickness along it.
  - **Aimed-man term.** It adds the lateral band of the man aimed at, 2Phi(a/2sigma_h) - 1. This term only matters for open order at short range.
- **Bodies.**
  - Man: 0.45 m across, 0.3 m thick, 1.7 m high.
  - Prone man: 0.45 m across, 1.7 m long, 0.5 m high.
  - Horse: 1.0 m across, 2.4 m long, 2.5 m high (audit F-8).
  - Elephant and chariot: bodies = men/crew.

Dispersion anchors (unit conversions, each cited in the code):

| weapon | sigma | source and fit |
|---|---|---|
| Smoothbore musket | 0.4 + 0.0127 r | Thierbach 1886 via Krenn et al. 1995 (musket_fire.md 1a): 60/40/25/20% on a 2.13 m panel at 75/150/225/300 m. Fits within 7% at every range. Isotropic. |
| Rifle | 0.1 + 0.005 r | Stanage 2002 (musket_fire.md 1a): rifle 46-58% at 300 yd and 24-42% at 500 yd. |
| Canister | sigma_h = 0.033 r, sigma_v = 2.4 + 0.0016 r | Plümicke's Prussian trials, via G. van Uythoven, "The English 6-pdr" part 5, losthistory.net: 98 ft spread at 300 paces; 26% of balls on a 6 ft wall at 300 paces and 23% at 600 paces. |
| Bows, slings, javelins | musket soldier dispersion + range-error term | No war-bow trial was reached (Strickland & Hardy not read; Ford's 1.5 mrad expert group at 100 yd is a floor). The release error is the musket soldier's. Arcing flight adds a range-estimation error of 10% x r x t. The 10% lies between the ~3% relative error (Purdy & Gibson) and the 20-26% unaided absolute error (AMRL 1945). **Low confidence, open item.** |

Launch speed:
- Firearms use `mv`, or 420 m/s if it is missing.
- Missiles use v² = g·range. This gives longbow 52 m/s, sling 37 m/s, javelin 18.5 m/s.

### Resulting G / G_ref
Values are for 600 men seen frontally. Columns are the weapon at the ranges in brackets; the first column is the old `target_mult`. Printed by `cargo test -p battlesim firegeo::table -- --nocapture`.

| target (old target_mult) | musket (30/100/200 m) | longbow (50/150/250 m) | canister (100/250/400 m) |
|---|---|---|---|
| line2 (1.0) | .92 .91 .90 | .90 .83 .77 | .90 .90 .90 |
| column (1.0) | 1.07 1.09 1.10 | 1.23 1.77 2.27 | 1.09 1.10 1.01 |
| deep_mass (1.0) | 1.07 1.10 1.13 | 1.34 2.60 3.86 | 1.11 .98 .75 |
| square (1.25) | 1.08 1.12 1.16 | 1.29 2.62 3.81 | 1.13 1.11 .93 |
| skirmish (0.3) | .37 .26 .22 | .30 .20 .15 | .21 .18 .17 |
| open_order (0.65) | .65 .59 .57 | .60 .50 .44 | .56 .55 .54 |
| shield_wall (0.85) | 1.07 1.08 1.09 | 1.17 1.53 1.86 | 1.09 1.09 1.07 |
| cav_line (1.0) | 1.27 1.45 1.49 | 1.40 1.76 2.01 | 1.48 1.49 1.50 |
| cav_loose (0.5) | 1.07 1.11 1.09 | 1.10 1.20 1.26 | 1.08 1.04 1.04 |

Notes on the table:
- The skirmish row lands near the old 0.3 and the [E] 0.4.
- For musketry a column is only about 1.1x a line. A flat ball enters few extra ranks, so the [E] 1.3 is not physical for musketry.
- Plunging arrows into deep blocks come out at 2-4x.
- Horses are about 1.3-1.5x a man's line because they are bigger targets.

## Duplicates checked (one term per cause)
- **missile_def.** Its shield part duplicates `protection.shield`. Its sarissa value (1.2) is a separate cause that the shield term does not model: raised pikes fend off arrows that pass over the front ranks (Polybius 18.30.3-4). This is exactly the case geometry now makes more important. Dropping it (fire_mdef) doubled the fire casualties of sarissa_phalanx at Gaugamela (284 → 562, seed 1) and hurt Cynoscephalae.
  - Recommendation: before adopting fire_mdef, model a pike-canopy deflection of plunging missiles for pike formations, and drop only the shield duplicates (hoplite, shield_wall, manipular). The deep_mass and mounted_wedge values of 0.9 are density terms, and the geometry now covers them.
- **first_volley.** Handled under fire_sigma (above).
- **Density.** Roundshot `target_mult.sqrt()` on top of path × density was a duplicate and is removed under fire_geo. Shell density cap (F-19) is untouched.

## Micro tests (pod, 4 seeds: base / geo / geo+sigma / geo+sigma+mdef)

| test | base | geo | geo+sigma | geo+sigma+mdef |
|---|---|---|---|---|
| gun_vs_line | 97.0 | 96.3 | 97.8 | 97.8 |
| battery_vs_column | 100 | 100 | 100 | 100 |
| line_vs_column | 100 | 100 | 100 | 100 |
| canister_ranges | 100 | 100 | 100 | 100 |
| rifles_vs_muskets | 53.1 | 53.1 | 53.1 | 53.1 |
| mollwitz_firefight | 100 | 100 | 100 | 100 |
| **NEW arrows_deep_vs_shallow** | 90.7 | 100 | 100 | 100 |
| **NEW enfilade_vs_frontal** | 98.4 | 100 | 100 | 100 |

Details from local single-seed runs:
- **arrows_deep_vs_shallow.** Loss ratio deep/shallow is 1.35 in base and 4.6 with fire_geo (threshold ≥ 1.5).
- **enfilade_vs_frontal.** Ratio is 0.96 in base and 1.045 with fire_geo, which passes a threshold of ≥ 1.0. The physical result is small. A flat ball only gains the overs that drop into the further files. Enfilade's large historical effect for musketry comes from bearing and from the target being unable to reply, which other terms model. I set the checkpoint to "at least as much per shot", not "much more".
- **rifles_vs_muskets** fails `rifles_hurt` in base too, because the rifles hold fire at 200 m. It passes with `eff_range_k=1` in all variants (0.122).
- **battery_vs_column, mollwitz_firefight.** Identical by construction: the lane for a frontal man is 0.7 m, and line3 is the reference target.
- **canister_ranges.** near_heavy rises from 0.155 to 0.175 with fire_geo (seed 1), and still passes.

Other test changes:
- `sim.rs`: a `loss_ratio` checkpoint now also accepts a command id when no side has that id. This only affects how checkpoints are scored. Existing scenarios use side ids and are unchanged.
- horse_archers_camel_resupply: -6.2 at 8 seeds.

## Whole suite, fire_geo vs base
podab, 8 seeds; the coordinator stopped the 16-seed stage.

**Summed real-battle delta: -9.4.** The noise threshold at 8 seeds is ±17, so this is UNCLEAR. At 4 seeds it was -9.9.

| battle | base | geo | Δ |
|---|---|---|---|
| Agincourt | 81.9 | 79.3 | -2.6 |
| Austerlitz | 84.0 | 80.3 | -3.7 |
| Cannae | 70.5 | 81.9 | +11.4 |
| Cowpens | 77.8 | 78.1 | +0.2 |
| Cynoscephalae | 74.6 | 82.0 | +7.5 |
| Gaugamela | 79.2 | 77.2 | -2.0 |
| Hastings | 70.3 | 70.2 | -0.1 |
| Hydaspes | 80.1 | 76.2 | -3.9 |
| Leuctra | 54.0 | 50.6 | -3.4 |
| Marathon | 73.0 | 67.8 | -5.2 |
| Pharsalus | 96.8 | 90.0 | -6.8 |
| Pydna | 80.5 | 80.7 | +0.2 |
| Thermopylae | 79.1 | 74.4 | -4.7 |
| Waterloo | 70.4 | 72.2 | +1.7 |
| Zama | 83.1 | 85.0 | +1.9 |

The 4-seed numbers for geo+sigma (-31.6 vs base) and geo+sigma+mdef (-39.9) are in the table at the top of this report.

## Battles dropping more than 5 (fire_geo)

### Marathon (-5.2)
- **Observed.** Persian composite bows on hoplite_phalanx now get G/G_ref ≈ 1.30, because arrows plunge into an 8-rank block. Before, this was target_mult 1.
- **Which runs moved.** Marathon is bimodal. In 3 of 4 local seeds Greek losses are unchanged (74-122 lost). In seed 3 the battle flips to a Persian win.
- **What the old constant compensated for.** Nothing in the engine models cover from above. Rear ranks raised their shields against plunging arrows: the aspis carried at the shoulder, and the testudo (Dio 49.30; Plutarch, Crassus 24-25). `protection.shield` acts only by aspect, as a frontal-hit term, not on the plan-view area a plunging arrow sees. The beaten zone therefore needs an overhead shield-cover term: cover from above is about min(1, shield area / file_w·rank_d) for ranks that raise their shields. Before adopting fire_geo, add this term rather than restore the constant.

### Pharsalus (-6.8)
- **Observed.** Pompeian Cretan bows hit:
  - manipular cohorts at G ≈ 1.5 (8 ranks at 1.2 m: plunging arrows);
  - Caesar's cavalry at G ≈ 2.8 (horse 2.5 m high and 2.4 m long when struck obliquely).
- **Effect.** fourth_line_holds fails in 2 of 4 local seeds. In 1 of 4 the battle flips: cae_wins fails.
- **What the old constant compensated for.**
  - The same missing overhead scutum cover for the cohorts.
  - For horses, a target_mult of 1 had stood in for the horse's real size, which the geometry now gives correctly.
  - The remaining gap is that Pompey's archers kept shooting as Caesar's charge came on. Caesar BC 3.93 says they were cut down. This is a pursuit and close-fire question, not a geometry one.

## Not done / open
- **Bow dispersion** rests on the musket-trial proxy plus a 10% range error. A war-bow trial (Strickland & Hardy) is the priority source.
- **No ricochet for small arms.** Low balls are lost, so musketry enfilade comes out conservative.
- **Debug line.** BSIM_DEBUG_FIRE now also prints the target formation and the geometry factor (`form=`, `tm=`).
