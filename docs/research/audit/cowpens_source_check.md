# Howard’s line at Cowpens, 17 January 1781

## What the officers describe

- [Daniel Morgan to Nathanael Greene, 19 January 1781](https://www.battlefields.org/learn/primary-sources/obtain-compleat-victory-daniel-morgans-letter-after-battle-cowpens),
  paragraph beginning “The Enemy drew up”, *The Papers of General Nathanael
  Greene*, vol. 7, p. 154. Morgan describes Pickens retiring separately.
  After the enemy reached “our Line” and gained its flanks, “We retired in
  good Order about 50 Paces, formed, advanced”. He credits Howard with the
  order to charge after the volley. The earlier [conduct review](../conduct/cowpens.md)
  §4.6 assigns those 50 paces to the militia, which the letter does not support.
- John Eager Howard, two recollections transcribed in John Moncure,
  [*The Cowpens Staff Ride and Battlefield Tour*](https://npshistory.com/publications/cowp/moncure.pdf#page=132)
  (Combat Studies Institute, 1996), item 3A, p. 127, and 3B, pp. 128–29.
  In A, “In a minute we had a perfect line.” In B, after confusion on the
  right and an orderly withdrawal by the rest, Morgan told him to retire to
  Washington’s horse “about 100 yards, and there form”. Howard puts the
  British within 30 yards when his men fired. Both accounts credit Howard
  with ordering the charge. A mentions “a few rounds”, so the exact count
  is uncertain. [Runyan and Harris, notes 19, 22–23](https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/)
  also quote Morgan and Howard from *Papers*, vol. 7, pp. 154 and 159–60 n. 10.
- [Banastre Tarleton, *A History of the Campaigns of 1780 and 1781*](https://archive.org/details/historyofcampaig00tarl/page/216/mode/2up)
  (London, 1787), pp. 216–17. Fire between the lines precedes the 71st’s
  advance. He describes the Americans turning during the withdrawal and
  surprising the pursuers.

## Original deployment trial

In [Cowpens](../../../scenarios/cowpens.json), Howard now has an explicit
`line` deployment at the withdrawal destination. The default `keep` could
preserve the depth of a scattered command and send the main rank forward
when a company was far behind it ([example](cowpens_retirement_report.md)).
The new order assigns positions. Movement, contact and morale still determine
who gets there. Howard now issues the immediate countercharge. Changing the
issuer adds no courier delay.

The original line at y = 850 faced increasing y, toward the British. At
180° in map coordinates, [the facing vector](../../../crates/sim/src/geom.rs)
is (0, 1) and the rightward vector is (−1, 0). [Order distribution](../../../crates/sim/src/command.rs)
therefore lays out one rank of company centres across x at y = 740, facing
the original enemy front on arrival. This is 110 m behind the initial line.
The exact ground, spacing and bearing are estimates. The destination
remains a reconstruction given the difference between Morgan’s 50 paces
and Howard’s 100 yards (91 m).

The officers establish sequence without giving a minute for the turn.
07:20 and 07:23 remain earliest order times. The 07:45 estimate in the
[grading notes](../grading/cowpens.md) comes from a secondary account.
Tarleton still sends the 71st’s order at 07:08. Gating it on `engaged` or
`fought` would require melee even if the lines exchanged fire, and a
proximity check alone cannot confirm which units fired. The original
deployment trial left conditions, checkpoints and weights unchanged.

## Seed 2 draws the countercharge from two different parts of the line

One historical-v2 build ran the scenarios immediately before and after
`b78eec3` at defaults with `BSIM_ORDLOG=1 BSIM_DEBUG_NEAR=1` and
`--seed 2 --until 07:35 --inv --snap FILE --snap-every 2`. Both passed
invariants. Snapshots match through 2098 s. At 2100 s the withdrawal
gave the four companies on the crest goals at y = 603–653 with `keep`
and y = 740 with `line`.

| Deployment | Attack order | Closest enemy to the four reformed companies | Virginia left to British Legion infantry 2 | Howard’s 07:35 position error |
|---|---:|---:|---:|---:|
| Keep | 2370 s | 289 m | 0.8 m | 173 m |
| Line | 2280 s | 189 m | 2.6 m | 399 m |

Gaps use rounded rectangles one tick before each order. In both runs
the four companies supplied about 391 of 591 men for the half-strength
arrival test. Only Virginia left met the 27 m proximity test.
It was still 198 m from its new goal with `line`. Its charge broke Legion
infantry 2 at 2330 s. At 2370 s Howard’s order tracked the sole remaining
fighting company of `brline`, Light infantry 1 at y = 2019.

This seed establishes how the order fired. It cannot establish a volley
by the reformed line or isolate the later effects of retargeting.

## Restricting proximity to the reformed line

Howard’s `sourced_when` now sets `reached_only` on `enemy_near`. At default
settings at least half the command’s initial strength must reach its
assigned positions, and an enemy must be less than 27 m from a company
that has arrived. Both conditions use
[`at_order_slot`](../../../crates/sim/src/command.rs) for the current
distributed order. The [regression test](../../../crates/sim/tests/reached_proximity.rs)
puts one of two equal companies in place. The enemy beside the other
company cannot release the attack until that company reaches its slot
and clears its last waypoint. Setting `reached_k` to zero restores the
earlier withdrawal trigger.

## What the completed recordings show

- In seed 2 (`cowpens2-restored.log` and `cowpens2-restored.snap`), Howard
  received the withdrawal order at 07:20. At 07:23 the minimum enemy gap
  was about 3 m across the whole command and 189 m among the reformed
  companies. Howard received no subsequent attack order. All six companies
  were idle at every two-second sample from 07:50 through 08:00. The
  British broke at 08:00:30. Both `dp_howard_charges` and `k_bayonet` failed.
- Seed 1 (`cowpens-final.snap`) shows a false positive. Howard remained on
  Hold. The British broke at 07:44:30. At 07:55 all six companies were
  idle with the command centre near (1181, 844), about 36 m from the
  target (1185, 880). `dp_howard_charges` passed and `k_bayonet` failed.
  The 80 m position tolerance includes the original crest. Position and
  facing alone cannot establish a withdrawal followed by a charge.

## Matched historical-v3.1 controls

Each row uses the same final checkpoints and seeds 1–4. All twelve runs
give the Americans the win and pass every-tick invariants. The mean gaps
below are measured against the original plotted points in metres. The
British position now scores distance relative to Howard.

| Orders | Fidelity | Howard at 07:55 | British line at 07:35 | Bayonet window passes |
|---|---:|---:|---:|---:|
| Original | 70.72 | 445.7 | 596.4 | 1/4 |
| Re-form in line | 71.42 | 380.2 | 694.4 | 2/4 |
| Also require proximity to an arrived company | 73.48 | 156.6 | 703.0 | 2/4 |

The 2.76-point gain over the original shrinks to 0.92 when retaining only
grade A historical checks. The British line fails its relative position
in every run. The militia and pursuing dragoons have no recorded melee
in any of the four revised runs. The [paired video](cowpens_video.md)
explains the distinction between nearby enemies, movement and a charge.
