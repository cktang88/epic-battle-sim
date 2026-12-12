# Pharsalus reserve signals

In [Civil War 3.89](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Caesar/Civil_Wars/3D*.html#89),
Caesar tells the third line to wait for his order and promises a flag signal. In
[3.93–94](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Caesar/Civil_Wars/3D*.html#93)
he signals the six cohorts as Pompey's squadrons begin to envelop his flank. The
cohorts drive off the horse and turn Pompey's left. Caesar orders the third line
forward “at the same time” as that turn.
[Plutarch, Pompey 71.4–6](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Plutarch/Lives/Pompey*.html#71.4)
also describes the signal to the cohorts, placing it just before Caesar's horse
retire. Caesar puts their initial retreat first.

In [Pharsalus](../../../scenarios/pharsalus.json), Caesar now signals the six
cohorts and later all three parts of the third line. Previously the cohorts
issued themselves an order, incurring about 94 seconds of processing delay.
The third line received separate messages subject to travel time and loss.
With `immediate`, [`dispatch_order`](../../../crates/sim/src/command.rs) makes
the order ready when its conditions hold. This assumes the signal is seen.
Movement still takes time. The subsequent wheel keeps ordinary processing.

By default, `sourced_when` takes precedence over `when`. The cohorts respond
if Caesar's mixed cavalry command reaches 20% beaten or enemy horse come
within 180 m. Both trigger variants now exclude foot from the proximity test.
Pompey's cavalry reaching 50% beaten orders the fourth line to wheel. The
third line requires that event, a first-line command still in melee and
evidence of the fourth line's progress. Only the third line waits for this
contact. Neither the six cohorts nor their opponents depend on its release.
The percentages, distances and [checkpoint times](../grading/pharsalus.md)
are estimates. Checkpoints and weights are unchanged.

## Signal delivery alone, original scoring

Across seeds 1–4, fidelity averaged 85.46 originally and 81.00 with the
signals. Caesar won all four in both versions, with zero hard violations.
The checks for keeping the third line back and then bringing it into contact
each passed twice originally and never with the signals. The fourth line
held in four runs originally and two with the signals. Its timed flank or
rear contact passed in one revised run and no original runs.

On seed 2 (`--runs 1 --seed0 1`), the same executable scored the original
86.65 and the revision 81.42. Three checks on the earlier third-line
advance account for 4.49 points of the 5.23-point drop.

| Selected observations | Original | Revised | Score change |
|---|---:|---:|---:|
| Third line in contact through 07:55 | 0 min | 23 min | −1.83 |
| Third line first meets Pompey's front | 08:04 | 07:33 | −1.76 |
| Third line's north–south position at 07:30 | 2,460 m | 2,218 m | −0.89 |
| Fourth line crosses its 50% rout checkpoint | Never | 07:51 | −0.94 |
| Fourth line first meets the light troops | 07:38 | 08:09 | −0.41 |
| Fourth line first reaches a flank or rear of Pompey's left | 09:24 | 08:35 | +0.45 |

Pompey's cavalry reached its rout checkpoint at 07:55 originally and 07:28
after the change. These times cannot date the signal exactly. The checkpoint
samples `cmd_routing_frac` once a minute, counting casualties too. The script
uses the peak [`cmd_beaten_frac`](../../../crates/sim/src/world.rs) every ten
seconds. Neither reserve condition holds at deployment. The nearest enemy
horse start over 518 m north of the six cohorts. [`World::step`](../../../crates/sim/src/sim.rs) records
the opening positions at 07:00 and first polls the script at 07:00:10, even
for a condition already true at the start.

In both seed 2 runs the flank or rear contact came **after** the Pompeian army
broke (08:35 and 08:27 respectively). The gap from third-line frontal contact
to that attack narrowed from 80 to 62 minutes. The original trigger checks
whether the cavalry broke, regardless of how far the cohorts have advanced.
The paired runs changed both signals together, so they cannot isolate each
signal's effect.

## Observing the cohorts' progress

The `fought_with` condition records melee between a named pair of commands,
including their subordinates. The optional `on` field selects the enemy's
front, flank, rear or either flank or rear. [The observer](../../../crates/sim/src/command.rs)
reads the contact lists after perception every tick, so a brief encounter
survives until the next script poll. It uses no checkpoints or scores.

The adopted condition requires the fourth line to have met the light troops
or struck the flank or rear of Pompey's left. Contact with the lights stands
for the start of the continuous advance in 3.93. A prior brush may count
early. If the lights escape, waiting for flank or rear contact may delay
the signal. If neither occurs the scripted signal stays pending.

An **interim** `historical-v2` build, before the final contact scoring changes,
gave 86.31 originally, 80.81 with signals alone and 88.50 with the added
condition on seed 2. The fourth line reached the flank or rear at 07:55,
the third met the front at 08:01 and Pompey's army broke at 08:44. Two
discrepancies remain. The fourth line crossed its rout threshold at 07:38
and first met the light troops only at 09:42.

## Matched historical-v3.1 controls

The recorded phases on seed 2 under the same final checkpoints give the
following times. All three runs give Caesar the victory and pass the
every-tick invariants.

| Orders | Fidelity | Fourth reaches flank or rear | Third meets front | Pompeian army breaks |
|---|---:|---:|---:|---:|
| Original | 86.37 | 09:24:30 | 08:04:40 | 08:35:30 |
| Signals alone | 80.88 | 08:35:24 | 07:33:14 | 08:27:30 |
| Signals after contact evidence | 88.53 | 07:55:34 | 08:01:34 | 08:44:30 |

In the revised run the fourth line reaches the opposing flank while the
army is still fighting. The third line meets the front six minutes later.
That is stronger evidence for the intended sequence than the reconstructed
08:05 clock alone. The lights remain a poor match at 09:42:54. A single
seed cannot establish how often either branch releases the reserve.
