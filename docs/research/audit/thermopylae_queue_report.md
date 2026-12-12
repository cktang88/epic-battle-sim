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

## Synthetic check

Unit 7 was alongside at (1317, 1529), facing 89°. The 16 m separation
matches the initial `deep_mass` frontage of 1,000 men in 50 ranks at
0.8 m per file. The pair alone reproduced a failure to fire. A standing
friend ahead also reproduced a stall while the action remained Moving.

Use the `ancient` library and era, seed 0, start 06:00, duration 0.3 h,
and a flat 900 × 820 m forest with 10 m cells. Run 300 two-second ticks.
The two sides retreat at 270° and 90°. Give commands in this order.

* `line` attacks `foe` immediately at quick pace, facing 129°, with
  `pursue: false`. Place units 6 and 7 at (317, 313) and (317, 329),
  both facing 89°. Use individual `immortal` units of 1,000 men, 50
  ranks, `deep_mass`, fatigue 0.35. Leader skill 0.75, experience 0.9,
  motivation 0.65, rest 0.25, `persian_archer_line`, fire range 150 m,
  pursuit free.
* Optional `post` has the same unit and command settings but holds
  immediately. Place 8 at (335, 372) facing 116°, 9 at (346, 351)
  facing 109°, and 10 at (363, 332) facing 124°, or use 10 alone.
* `foe` holds immediately with one 500-man `greek_hoplite` in six
  ranks of `hoplite_phalanx` at (505, 467), facing 270°, leader skill 0.4.

| Unit 6 after 600 s | Reduction in distance to initial enemy centre | Current volley sequence (`fire_seq`) | Longest Moving spell under 1 cm per tick |
|---|---:|---:|---:|
| Alone | 47.03 m | 40 | 0 s |
| Pair with unit 7 at (317, 337) | 47.01 m | 40 | 0 s |
| Pair at original spacing | 16.04 m | 0 | 0 s |
| Pair with 10 holding | 10.57 m | 0 | 286 s |
| Pair with 8–10 holding | 4.25 m | 0 | 474 s |

At original spacing unit 6 spent 542 s labelled Firing with no ammunition
spent. It faced 89° with the target at 129.41°. The gap was 149.74 m but
the target missed the firing cone by 14.75 m. With 8–10 holding, the
last tick proposed 0.31 m, recorded 0.172 m of march before the lattice
adjustment, and ended less than 0.001 m from its start.

In a scratch comparison, the oblique search also ran when the previous
march made less than 10% of a full step toward the goal (`phs.last_net`).
Approach with 8–10 holding rose from 4.25 to 5.10 m. Comparing alternatives
against that net progress instead of the proposed step yielded 21.12 m
of travel for 4.62 m of approach. Neither change restored firing. All
these cases had zero invariant violations. The extra travel gives little
reason to widen the retry rule.

## A shorter diagnostic

The first saved minute sample under 1 cm in the fixture with 8–10 holding
was at 180 s. At 120 s the march moved 0.161 m and the full tick moved
0.012 m. At 180 s the proposed step was 0.31 m, the march moved 0.167 m
and the full tick moved 0.004 m. Both ticks recorded `March | Lattice`
and `sup_hold=false`. Start with 90 two-second ticks per case. The solo
and wider pair controls first fired at 90 s.

The earliest joint check in [`World::step`](../../../crates/sim/src/sim.rs)
is just after `lattice_step` fits the formation to its cells. A small test
can read the same fields after each `step()` returns. Compare
`e.vel.len() * w.dt` with `e.pos.dist(e.ph.p0)` and retain
[`e.ph.causes`](../../../crates/sim/src/phys.rs). The former records the
march in this fixture. The latter includes the final adjustment.
`phs.last_net` still describes the previous tick.

For each tick, `e.idle_fire_s == 0.0` records whether `fire_phase` set
`FireOut.fired`. Count these ticks separately from the Firing action.
`fire_seq` advances on a completed volley and resets after more than 90 s
without fire. To explain a missed shot, capture the target gap and cone
overlap in `compute_fire` before either formation moves.

## Remaining historical question

Firing in the saved battle remains unresolved. [Fire resolution](../../../crates/sim/src/combat.rs)
precedes movement and checks the target's footprint gap against the
command's 150 m fire range. The 243 m distance to the movement goal
does not establish that gap. Record `eng_tgt`, `target`, ammunition and
`idle_fire_s` each tick to distinguish shooting from a blocked advance.
