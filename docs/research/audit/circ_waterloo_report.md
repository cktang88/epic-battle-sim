
## Seventh landing: P4, the foot opens lanes for its own horse (engine, `horse_lane_k`)

**Trace (seed 1, after horse_doctrine_k).**
- The Union Brigade charges at 14:05. From 14:09 the 1st Royals stand `Charging` at (4713,1934) with their step
  blocked by a friend (`byfr=true`): the 200 m front is against Bylandt's 8th Militia line and Kempt's battalions.
- The 6th Inniskillings are held the same way at (4825,1952). They never reach d'Erlon's columns.

**Source.** Siborne 1848 [V]:
- p. 414: "Upon Ponsonby's Brigade coming up with the Infantry, it passed through the latter as well, and as quickly
  as it could: in some instances intervals were made for the Dragoons by the wheeling of companies; in others, by
  that of subdivisions or of sections: but generally the passage was effected in rather an irregular manner".
- p. 414: "As the Scots Greys passed through, and mingled with, the Highlanders ... 'Scotland for ever!' was their
  war shout."
- p. 494: the Prussian hussars "moved through the intervals of the Infantry, and formed up in front".

**Engine: `horse_lane_k`** (movement.rs `horse_lanes`, `passing_base`; tactics.rs charge screen; world.rs
`lane_pass`).
- At 1, a formed body of horse in an attack with shock style, moving or charging and not in hand contact, passes
  through formed friendly foot (a passage of lines, `passing_base`) when it is in the foot's ground and moving, or
  within 2 m of it with the foot ahead of its front.
- The foot must not itself be in hand contact: men in a melee cannot wheel out by sections.
- A horse body brought to a stand inside the foot's ground (speed 0.5 m/s or less) is not passing. It walks out by
  the tail of the passage (`phs.tail`).
- The charge screen (`charge_screen_k`) no longer holds horse behind its own foot; it still holds it behind horse.
- At 0, the old behaviour: friendly formed foot is solid to its horse.

**Results.**

| Waterloo, 16 seeds | fidelity | k_heavies | union_destroyed | k_cav_squares | dp_union_charge |
|---|---|---|---|---|---|
| k = 0 | 78.5 | 0.41 | 0.84 | 0.66 | 0.19 |
| k = 1 | 78.5 | **0.61** | **0.93** | 0.41 | 0.11 |

- Pod A/B, whole suite: -11.0, -8.2, -4.7 and -3.7 at 4, 8, 16 and 24 seeds (threshold 16 at 24). Neutral.
- Per battle at 24 seeds: Austerlitz -1.4, Hydaspes -1.1, Cannae +0.7, Waterloo -0.1, the rest within ±0.6.
- inv 0 on all 15 battles x seeds 1-4 with the switch on.
- Realism audit (Waterloo seeds 1-2): drift_idle 0 -> 0, face3 13.5/14.9 -> 10.9/12.6.
- The audit's `relief` count (friends on each other's ground in a passage, counted apart from overlap) rises from
  0.01 to 0.32/0.09 a snapshot, which is the passage itself.

**Still open.**
- k_cav_squares falls. After the lanes, Kempt's brigade follows the beaten columns down into the valley and is
  there, at y ~2860, when Milhaud's cuirassiers come at 16:10 (seed 3). So Ney's first charge meets Kempt, not the
  squares on the ridge.
- Siborne has Kempt and Pack back in their places; that return belongs to the pursuit and return owner.
