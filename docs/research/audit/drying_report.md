# Ground drying by evaporation: `dry_et_k` (cw_, 2026-12-02)

Code: crates/sim/src/env.rs (`Env::evap_per_hour`, called from `Env::update`), crates/sim/src/tuning.rs
(`dry_et_k`), crates/sim/src/world.rs (wiring). Unit test: `env::dry_tests::fao56_drying_orders`.

## What was wrong

The ground dried at a flat 1/24 of full wetness per hour, by day and by night, in frost and in heat, in calm and in
wind (env.rs:66, no source). Napoleon put off the attack on 18 June 1815 for the ground to dry (conduct/waterloo.md
section 6). So how fast the ground dries matters for ricochet (`ricochet_wet_k`), dud shells, horses' and guns'
mud cost, and dust.

## The model (dry_et_k = 1)

Source: Allen, Pereira, Raes & Smith 1998, *Crop evapotranspiration*, FAO Irrigation and Drainage Paper 56
(FAO-56).

1. **Reference evapotranspiration.** Hourly Penman-Monteith ET0 (eq. 53, mm/h):

   ET0 = [0.408 Δ (Rn − G) + γ (37/(T+273)) u2 (es − ea)] / [Δ + γ (1 + 0.34 u2)]

   | term | value | from |
   |---|---|---|
   | es | e°(T) | eq. 11; T is `temp_c` |
   | ea | `humidity` × es | eq. 54 |
   | Δ | slope of e°(T) | eq. 13 |
   | γ | 0.0674 kPa/°C | eq. 8, at 101.3 kPa |
   | u2 | the wind now | `wind_speed` or `wind_t` |

2. **Radiation.** The sun is the one physio.rs already uses: a sine arc between sunrise and sunset, scaled by
   `sun_peak`, with `cloud` (rain counts as overcast) cutting it by up to 75%. The incoming radiation is
   Rs = 900 W/m² × elevation × (1 − 0.75 cloud).

   | term | value | from |
   |---|---|---|
   | Rns | 0.77 Rs | eq. 38 |
   | Rnl | hourly σ = 2.043e-10 MJ m⁻² h⁻¹ K⁻⁴, Rs/Rso = 1 − 0.75 cloud | eq. 39 |
   | G | 0.1 Rn by day, 0.5 Rn at night | eqs. 45-46 |

3. **Evaporation from the wet soil surface.** Ke = Kr × Kc_max, with Kc_max = 1.2 (eq. 72).

   - Stage 1: Kr = 1 while the depletion De is no more than the readily evaporable water REW.
   - Stage 2: Kr = (TEW − De)/(TEW − REW) (eq. 74).
   - Silt loam, the loess and loam of the fields: REW 9.5 mm and TEW 24 mm, the middles of Table 19's 8-11 and
     22-26 mm for a 0.10 m surface layer.

4. **Wetness** is the evaporable water left: wet = 1 − De/TEW. So the drying rate is
   d(wet)/dt = −Kr × 1.2 × ET0 / TEW per hour.

Rain still wets the ground at the old 0.5 per hour of full rain. That rate is unchanged and is not addressed here.

Orders of magnitude (unit test; 16 °C, wind 3 m/s, RH 0.5, June day 04:00-20:30):

| case | rate per hour | in mm/h |
|---|---|---|
| noon | 0.016 | 0.38 |
| night | 0.004 | |
| -3 °C at noon | 0.007 | |
| old flat rate, at every hour | 0.042 | |

So a wet morning field now dries much more slowly. At Waterloo the ground goes from 0.80 at 11:00 to about 0.70 by
20:00, against 0.42 under the old rate.

## Gate

Pod A/B, full suite (`podab.sh cw_dry '{"dry_et_k":1}'`), real-battle sum delta:
- seeds 1-4: +3.6 (threshold ±40);
- seeds 5-8: +2.3 (8-seed threshold ±28).

Neutral, not WORSE. The five battles on dry ground (Cannae, Gaugamela, Leuctra, Pharsalus, Thermopylae) are
byte-identical.

| battle | seeds 1-4 | seeds 5-8 |
|---|---|---|
| Waterloo | +2.5 | +1.7 |
| Pydna | +1.9 | +2.8 |
| Agincourt | -2.1 | +2.6 |
| Cowpens | +0.7 | +1.3 |
| Hastings | +0.8 | -2.4 |
| Zama | -0.8 | -1.6 |
| Cynoscephalae | +0.5 | -1.7 |

- `battlesim inv` with drying on, seeds 1-4, on the ten battles that can change: 0 on every count (40 runs). The
  other five are byte-identical.
- Realism audit (snapshots every 300 s), seeds 1-2, drying off -> on:

  | battle | drift_idle | face3 | holes |
  |---|---|---|---|
  | Waterloo | 0 -> 0 | 11.3 -> 12.7 | 3.75 -> 3.29 |
  | Agincourt | 0 -> 0 | 0.82 -> 0.48 | 0.29 -> 0.20 |

  drift_idle is the judged metric and does not move; face3 moves both ways.

## Adopted

Default `dry_et_k` = 1. 0 = old.

## Still open

- **Wetness is one value for the whole field.** Siborne's "comparatively dry and firm" Lasne plateau against the
  "miry" valley bottoms at Waterloo cannot be expressed.
- **No humidity source per battle.** Every battle uses the schema default `humidity` 0.5 unless set. Waterloo's
  morning after the storm was surely more humid, which would dry it more slowly still [U].
- **Soil type is fixed** (silt loam). Sand (Hydaspes' firm sand) and clay would need TEW and REW per terrain type.
