# Why Virginia left was ahead of Howard at Cowpens

In the seed 2 recording `cowpens2-restored.snap`, Virginia left (i8) was
already **returning from pursuit** at 07:18. It was still 379 m ahead of
its starting line at y = 850. Howard’s [withdrawal order](cowpens_source_check.md)
arrived two minutes later.

## What the recording shows

- At 07:07:22 i8 first fought Light infantry 1 (i21) hand to hand. The
  British company routed at 07:10:12.
- At 07:10:28 the event says i8 “breaks ranks to pursue!” Its target was
  i21. It remained steady under Howard’s `Hold` order.
- From y = 835 the company chased i21 to y = 1375 by 07:15:04. At
  07:15:06 it turned back toward its station. It reached y = 1229 by
  07:18 and y = 1129 when the order changed to `Withdraw` at 07:20.

## What the code explains

[`decide`](../../../crates/sim/src/tactics.rs) emits that event only for
disobedience. Under [limited pursuit](../../../crates/sim/data/napoleonic.json),
Howard’s `Hold` order permits a follow-up only during contact or melee.
Once contact ends, each eligible tick still gives the company a chance
to disobey if its nearest enemy is fleeing within 120 m. A fresh enemy
within 90 m blocks or ends an infantry pursuit.

The reconstructed [gap](../../../crates/sim/src/geom.rs) to British gun
3-pdr 2 (i24) fell from 93 to 89 m just before the turn. This fits the
stop rule. The recording omits the stop reason and random draws.

## Next test

Give one company on `Hold` a fleeing opponent 30 m away after contact ends. Log
permission, eligible ticks and draws. Repeat with a fresh enemy 89 m
away instead of 93 m and check that the pursuit cannot start or continue.
One chase cannot establish how often disobedience should occur.
