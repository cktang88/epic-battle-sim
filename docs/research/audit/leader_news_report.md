# The news of a leader's fall: by sight and by word (`leader_news_k`)

Tag pl_. This follows repulse_report.md and the drain-table fixes (e6da88e, 1d362f6).

## What the engine does

Under the default (`army_news` 0), `leader_lost_shock` takes `shock x (1.3 - 0.6q)` of morale and `0.4 x shock` of
cohesion off every body of the leader's command, at any distance, in the tick he falls. The callers' sizes are:

| event | shock |
|---|---|
| a commander-in-chief killed, or a leader killed outright | 0.3 |
| a subordinate killed | 0.15 |
| fled | 0.25 |
| wounded | 0.05 |

The commander-in-chief's loss also adds `1.5 x shock` to the side's demoralization. None of these sizes has a source.

At Hastings, Gyrth's death at 10:11 took 0.15 off each fyrd block of the west wing in one tick (Fyrd (western
shires) 1: 0.90 -> 0.75).

## What the sources say

**How the news spreads: by sight, then by word.**
- Xenophon, Anabasis 1.9.31 [V, Dakyns translation, iranchamber.com]: Ariaeus, beside Cyrus, "no sooner perceived the
  fall of Cyrus than he betook himself to flight, with the whole body of troops under his lead".
- Anabasis 1.10 and 2.1.2-3 [V]: the Greeks on the other wing "were in complete ignorance of his death". At daybreak
  the generals "wondered that Cyrus neither sent anyone else to tell them what to do nor appeared himself" (2.1.2,
  Brownson via Perseus), until messengers came with the news.
- Hastings, William of Poitiers II.17-18 [V, extract]: the rumour of William's death set the Norman line running, and
  it was reversed when he showed himself.
- collapse_triggers.md, implication 2: "a morale shock to units near and within sight of the leader, weighted by
  proximity".

**How big the effect is: no number anywhere.**
- At Cunaxa the troops who saw Cyrus fall fled outright, while the Greeks who did not see it fought on and won their
  wing.
- At Hastings Gyrth and Leofwine fell, and the English wings did not break until after the king fell. William of
  Poitiers has the English flee "after the king and his brothers fell".
- At Leuctra the Spartans around the mortally wounded Cleombrotus fought on to carry him off (Xen. Hell. 6.4.13 [S]).
- morale_cohesion.md 9.1 suggests 0.05 morale and 0.10 cohesion for a leader killed or wounded. That doc rates its
  own coefficients low confidence. With `army_news` on, that size was WORSE (-53.4, combat_realism_report.md).
- I found no quantitative source on battlefield rumour.

So the structure (sight, then word with distance and delay) is sourced. The size is not.

## The change (`leader_news_k`)

The same shock goes to the same bodies, through the existing news machinery (`news_shock` with the sight test on):
- a body that sees where he fell (line of sight, within visibility) takes it in full within his aura radius
  (`radius`, else the era's sight radius), and r/d beyond;
- a body that cannot see it takes it, at r/d, only when the word reaches it: distance / courier speed (the side's
  courier, `courier_mps`) later.

The sizes are left as they are: no source gives others.

## Gate

| seeds | real-battle sum delta | threshold | verdict |
|---|---|---|---|
| 4 | -3.7 | 40 | unclear |
| 8 | -2.2 | 28 | unclear |
| 16 | -1.7 | 20 | unclear (not worse): adopted |

- **Per battle at 16 seeds:** Waterloo +0.2, Gaugamela -0.1, Hydaspes -0.1, Pharsalus -0.2, Pydna -0.3, Cannae -0.3,
  Zama -0.3, Cynoscephalae -0.3, Hastings -0.4. The rest are +0.0.
- **Invariants:** inv 0 on 15 battles x seeds 1-4 (pod, 60 runs).
- **Realism audit** (15 x 4, snapshots every 300 s): drift_idle 0.00 -> 0.00, drift 0.20 -> 0.20, idle_off
  0.48 -> 0.50, face3_pct 19.80 -> 19.82, holes 1.30 -> 1.22.
- **Hastings, seed 1:** little changes (English break at 11:41 -> 11:52). The wings stand within sight of where Gyrth
  and Leofwine fall, so they take the shock in full, as before.

**Adopted:** `leader_news_k` 1.

## What remains

1. **The sizes are unsourced:** 0.3, 0.15, 0.25 and 0.05, the factor (1.3 - 0.6q), the 0.4 cohesion and the chief's
   1.5 x shock of demoralization. The sources speak against the 0.15 for a subordinate: at Hastings the brothers'
   wings fought on, and at Leuctra the men around the fallen king fought to carry him off. But no source gives a number
   to replace it with.
2. **The courier speed and the r/d dilution are the engine's own,** shared with the reserve-shock news (`news_vis`).
