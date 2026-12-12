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

## What the order changes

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
proximity check alone cannot confirm which units fired. All conditions,
checkpoints and weights remain unchanged.
