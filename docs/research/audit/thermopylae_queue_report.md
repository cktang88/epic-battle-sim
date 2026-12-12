# Thermopylae, the Immortals before the descent

The saved seed 1 movement trace at `492e49d` shows almost no net progress
during the [Phocian attack](../../../scenarios/thermopylae.json). At all 100
minute samples from 07:20 through 08:59, Immortals 1, 2, 6 and 7 each kept
the same rounded position. Unit 6 reported the following values every time.

| Order and action | Position | Facing | Destination | Step direction | Speed | Proposed step | Blocked by friend |
|---|---|---|---|---|---|---|---|
| Attack, Moving | (1317, 1513) | 89° | (1505, 1667) | 129° | 0.33 m/s | 0.32 m | yes |

Rounding to whole metres bounds the net displacement over 5,940 s to less
than 1.42 m. The samples cannot exclude motion between readings. At 09:00
the descent order changed unit 6 to Move toward (1445, 1485). By 09:01 it
was at (1390, 1496), about 75 m from its earlier position.

Separate units 1 and 2 from this test. Their destinations (1434, 1754)
and (1453, 1731) lay beyond the map's 1,700 m southern edge. Both
unit 6's destination and unit 7's (1497, 1676) were inside the map.

[`BSIM_DEBUG_MV`](../../../crates/sim/src/movement.rs) prints before
`displace` and the final overlap resolution. At each sample the proposed
step exceeded the oblique retry threshold of 0.3 × 0.33 m/s × 2 s ≈ 0.20 m.
Check whether the cells actually made that step before changing spacing.

## Next check

Unit 7 was alongside at (1317, 1529), facing 89°. The 16 m separation
matches the initial `deep_mass` frontage of 1,000 men in 50 ranks at
0.8 m per file. Start a fixture with this pair, the oblique attack and
an open lane ahead. Compare against unit 6 alone. Record the position
before and after each full tick, the blocking friend and `sup_hold`.

Firing remains unresolved. [Fire resolution](../../../crates/sim/src/combat.rs)
precedes movement and checks the target's footprint gap against the
command's 150 m fire range. The 243 m distance to the movement goal
does not establish that gap. Record `eng_tgt`, `target`, ammunition and
`idle_fire_s` each tick to distinguish shooting from a blocked advance.
