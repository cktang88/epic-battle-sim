# Pursuers returning on the same tick

## Cynoscephalae, seed 1

At 9,284 s in the original [Cynoscephalae](../../../scenarios/cynoscephalae.json)
run, the `BSIM_DEBUG_OCC` trace shows **Ala sinistra hastati 8** (manipular)
returning at (2064.1, 23.1) m, followed in the same movement phase by
**Legio I velites 1** (skirmish) at (2064.5, 40.8) m. Their bounding boxes
already overlapped by 10.90 m at the second entry. At tick end the occupied
cells overlapped by 8.18 m. This was the only `friend_ovl` in 7,200 ticks.
The checker classified it as `loose` with onset `arrive`.

## Why the pair was missed

The [neighbour grid](../../../crates/sim/src/sim.rs) includes reinforcements
but is built before pursuers return. A screen can filter through a friendly
line, so the ordinary arrival check admitted both. With neither unit in the
grid, the [lattice](../../../crates/sim/src/lattice.rs) could find the pair
from neither side to move the screen's men clear of the ranks.

[Movement](../../../crates/sim/src/movement.rs) now tracks which arrivals
occurred after the grid was built. With `return_fix_k > 0` and `lattice_k >= 3`,
[`return_clear`](../../../crates/sim/src/phys.rs) keeps the ordinary checks
and defers the second of two such friendly pursuers if one is a screen,
the other a formed line, and their boxes overlap. On the next tick the first
unit is in the grid and the second retries. The invariant checks are unchanged.

## Regression and limits

The [focused fixture](../../../crates/sim/tests/pursuit_reentry.rs) reproduced
a 4.9 m overlap at 2 s before the fix. All three tests now pass with zero
friendly overlaps. In either order the pair enters one tick apart. Pursuers
200 m apart still enter together, as do a returning screen and a reinforcement
already in the grid.

Bounding boxes can overlap even when the men have room, so the guard can
delay a safe entry by a tick (2 s here). Unit order determines who waits.
Further arrivals or blocked ground can extend the wait. The tests cover
pairs and do not bound delays in a crowded entry.

In the corrected seed 1 replay, Ala sinistra hastati 8 returned at 9,284 s
and Legio I velites 1 at 9,286 s. All 7,200 ticks passed the invariant
checks. Both runs passed the once-a-minute physical checks, which is why
the two-second overlap had been invisible in the score.
