# Melee lethality unblocked and adopted (melee_mult 1.95, steel_k 0.05, standoff_k 1, fat_target 2)

Follows melee_rate_report.md (b55b002), which found the root cause of formed melee killing ~20x
below its sources (melee_mult 0.1 read a per-army dead band as casualties per engaged man) but could
not adopt the sourced conversion for two blockers. Both are fixed here.

## 1. Loose-body turn and halt onto friends' ranks (occ_k)
- Root cause: a loose body of men (skirmishers) could turn in place so that its far end wheeled onto
  a formed friend's files: `loose_room` checked turns only against enemies (fug_solid_k). And a loose
  body that halted to shoot inside a friend's line was still counted as "in transit" for one tick
  (its march of the previous tick), so it was standing there before it began to step out.
  Cannae seed 3 with the sourced melee rate: the 145 m `Velites 5` turned 15 m into four hastati
  maniples (friend_ovl 4).
- Fix: a loose body may not turn to a facing that leaves its men less room off its formed friends'
  ranks than they need (`loose_crowded`), or less than they have now (`loose_room_fp`), as
  `friend_turn_clear` already does for close order; after the march steps, a body that did not march
  this tick is no longer in transit, and steps to room the same tick.
- Defaults alone: A/B -0.6 at 4 seeds (neutral).

## 2. Flat fatigue drain under the additive recovery (fat_target 2)
- Root cause: `m_fatigue` drained morale at a flat rate in contact, where recovery is quartered, so
  the level it pushed morale towards was four times lower there than the sourced equilibrium
  (morale_cohesion.md 9.1: fatigue lowers where tired men's spirit settles; it does not leak away).
  Under the sourced melee rate two equal legion lines broke at 29 min on fatigue alone
  (melee_fatigue test horizon 31 min).
- Fix: fat_target 2 applies the target form under the additive recovery: the fatigue term is
  scaled by the recovery's own factor (1 quiet / 0.25 under fire or in contact, x officers). At
  rest with a full cadre it equals the old drain exactly.

## 3. Sourced melee conversion (from melee_rate_report.md)
melee_mult 1.95 (Krentz GRBS 1985 p. 18, Sabin JRS 2000 p. 4, Vegetius 3.9, Caesar BC 1.46),
steel_k 0.05 (du Picq, Muir; Medical and Surgical History: 922 of ~246,000 wounds), standoff_k 1
(Livy 44.42.8, Plutarch Aem. 20).

## Gate (local; the pod is down)
- A/B against main 67c0685, 15 battles: +18.1 at 4 seeds, **+9.9 at 8 seeds** (threshold 28, neutral).
  Cowpens +3.3, Hastings +2.7, Zama +2.6, Waterloo +2.5, Marathon +2.2, Gaugamela +2.0;
  Thermopylae -4.8, Pharsalus -2.4, Cynoscephalae -1.7.
- inv: 0 in every count on 15 battles x seeds 1-4 with these values.
- cargo test --workspace: passes (melee_fatigue included).
- Realism audit, 15 x seeds 1-4: face3 265.1 -> 259.1, holes 20.0 -> 18.9, rout_thru 0.20 -> 0.09,
  edge 2.43 -> 1.88, spread 237 -> 232, overlap 0.00 -> 0.02 (rounding of touching pairs);
  **drift_idle 0.01 -> 0.15** and idle_off 6.6 -> 7.2.
  The drift_idle rise is Waterloo 0.08, Pharsalus 0.04, Austerlitz 0.03. Traced at Waterloo seed 1:
  the 3/95th Rifles square holds a station a friend also stands on; it walks onto it, is pushed off
  at ~0.3 m/s over ~10 min while Idle, and walks back (pos (3161,1594) <-> (3164,1607), period
  ~600 s). This is a latent station-hunting bug in hold/dressing that the new course exposes, not a
  property of the melee rate; it is the next fix. Pharsalus: Pompeian horse 2 labelled Idle at 2.4
  m/s at 07:45 (to trace with it).

## Adopted
All four values. What remains: the station-hunting bug above; a sourced hand-to-hand kill share
(0.11 is Ilerda's missile ratio); cav_cav_k and elephant blow re-derived at the new scale.
