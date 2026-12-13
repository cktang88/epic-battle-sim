# Scoring risks in historical-v3.7

52 of 60 runs hit an outcome limit. In 50, the weighted score could drop five points with no change to final fidelity if the limiting measurements stayed fixed.

## Repeated observations

These checks read the same loss ledger at the same time or the same army break timestamp. Absolute counts and fractions of fixed starting strength use the same reading. Different thresholds may express different claims. Review whether they deserve independent weight. The points below are allocations before limits, not the score change from deleting a check.

| Battle | Checks | Available | Earned |
|---|---|---:|---:|
| cannae | `car_losses`, `car_killed` | 4.44 | 0.58 |
| cynoscephalae | `rom_losses`, `cyn_rom_killed` | 3.64 | 3.64 |
| gaugamela | `mac_losses`, `mac_losses_abs` | 1.90 | 1.83 |
| hydaspes | `hyd_mac_killed`, `mac_losses` | 5.92 | 5.26 |
| leuctra | `spartan_losses`, `spartan_side_dead` | 2.64 | 0.14 |
| leuctra | `lacedaemonian_wing_dead`, `lacedaemonian_losses` | 2.11 | 0.11 |
| leuctra | `spartiates_dead`, `spartiate_losses` | 2.11 | 0.18 |
| leuctra | `boeotian_losses`, `boeotian_losses_floor`, `boeotian_side_dead` | 3.16 | 3.16 |
| leuctra | `allies_light`, `spartan_allies_dead` | 2.11 | 2.11 |
| marathon | `mar_greek_killed`, `greek_losses`, `greek_losses_floor` | 9.13 | 8.62 |
| pharsalus | `pom_army_breaks`, `pom_breaks_by_noon` | 13.33 | 13.33 |
| pydna | `pyd_rom_killed`, `rom_losses` | 3.33 | 2.85 |
| waterloo | `blucher_casualties`, `loss_prussians` | 2.23 | 1.78 |
| waterloo | `wellington_casualties`, `loss_wellington` | 2.78 | 2.63 |
| waterloo | `loss_french`, `fr_casualties` | 2.78 | 2.78 |
| zama | `car_dead`, `zm_car_killed` | 4.02 | 0.75 |
| zama | `rom_losses`, `zm_rom_killed` | 4.02 | 2.20 |

## Loss checks outside the limits

A proposed extra limit can only lower the mean to at most the mean credit for that check. The table shows cases where that would cost at least five points. This is a sensitivity test. Check scope, timing and source quality before adopting a limit.

| Battle | Check | Grade | Current | At most | Minimum drop |
|---|---|---|---:|---:|---:|
| gaugamela | `gau_per_killed` | C | 60.61 | 7.73 | 52.88 |
| waterloo | `fr_captured` | B | 69.22 | 21.80 | 47.42 |
| marathon | `mar_pers_killed` | A | 76.35 | 29.99 | 46.37 |
| pydna | `pyd_pael_killed` | C | 25.68 | 3.43 | 22.25 |
| austerlitz | `austerlitz_fr_killed` | B | 48.80 | 28.23 | 20.58 |
| pharsalus | `pom_captured` | C | 24.91 | 9.84 | 15.07 |
| cannae | `car_killed` | B | 25.10 | 10.68 | 14.41 |
| cannae | `car_losses` | A | 25.10 | 14.69 | 10.41 |
| austerlitz | `austerlitz_rguard_cav_captured` | C | 48.80 | 38.92 | 9.89 |
| pydna | `pyd_agema_killed` | B | 25.68 | 18.96 | 6.71 |

## Sensitivity to improvements

Counts assume the selected outcomes stay fixed. In a limited run, raising the weighted score alone cannot raise fidelity. Read the weighted changes and the individual outcomes together.

| Battle | Limited runs | Can hide a five-point decline | Runs |
|---|---:|---:|---:|
| agincourt | 4 | 4 | 4 |
| austerlitz | 4 | 4 | 4 |
| cannae | 4 | 4 | 4 |
| cowpens | 4 | 4 | 4 |
| cynoscephalae | 4 | 4 | 4 |
| gaugamela | 3 | 2 | 4 |
| hastings | 4 | 4 | 4 |
| hydaspes | 3 | 3 | 4 |
| leuctra | 4 | 4 | 4 |
| marathon | 2 | 1 | 4 |
| pharsalus | 4 | 4 | 4 |
| pydna | 4 | 4 | 4 |
| thermopylae | 4 | 4 | 4 |
| waterloo | 0 | 0 | 4 |
| zama | 4 | 4 | 4 |

## Within-battle rankings

Of 90 pairs of seeds in the same battle, 31 reverse order between weighted and final scores. A tie on either score does not count as a reversal. These are comparisons of different battle trajectories, not estimates of a code change.
