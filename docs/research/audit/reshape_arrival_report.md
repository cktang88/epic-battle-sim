# Re-form hunting and beast arrivals (reshape_edge_k; occ_k arrival_clear)

## 1. A body wedged between two friends edged to and fro every tick (reshape_edge_k, new, default 1)
- Symptom: drift_idle 0.01 -> 0.13 after the melee adoption (0b90160): Waterloo 0.08, Pharsalus
  0.04, Austerlitz 0.03. Traced at Waterloo seed 1: the 3/95th Rifles square, Idle, moved 0.83 m
  north then 0.83 m south every tick (dt 2 s) for half an hour, cause `reshape_step`, its width and
  depth unchanged.
- Root cause: `reshape_to` edges a body away from what blocks its new footprint (as a battalion
  deploying beside another dresses away from it), then tries again; when the second try is still
  blocked it returned false but kept the edge. Wedged between two friends, each tick's edge off one
  friend was the next tick's edge off the other, and the footprint was never taken.
- Fix: the edge is kept only when it leaves the new footprint less deep in what blocks it (summed
  penetration); otherwise the body stands where it was. No new number.
- Result: the square's idle drift 1,345 ticks -> 1; drift_idle 0.13 -> 0.01 over 15 x 4.

## 2. Beasts and cars riding back onto the field onto a friend's beasts (occ_k, arrival_clear)
- Symptom: with fix 1, Hydaspes seed 4 friend_ovl 26 / xcross 23 at t=12336, onset "arrive":
  Chariots (right wing) 2 coming back from a pursuit off the map came on onto Chariots of Porus'
  son 2, Indian cavalry (right) 2 and Cavalry of Porus' son 3.
- Root cause: `arrival_clear` checked only bodies in close order, and asked `beast_body`, which is
  false for a body not yet on the field; so a returning chariot or elephant body was never checked,
  and a friend's beasts never blocked an arrival.
- Fix: under occ_k an arriving beast body is checked by its occupied ground (`occ_gap_axis`), and a
  friend's beast body blocks an arrival the same way. Sources as open_order_report.md.

## Gate (local; pod down), against main 0b90160
- inv: 0 in every count on 15 battles x seeds 1-4.
- A/B, 4 seeds: +5.4 (thr 40, neutral). Pharsalus +8.2, Hastings +2.8, Austerlitz +2.5; Hydaspes
  -4.8, Waterloo -2.5.
- Audit: drift_idle 0.13 -> 0.01, overlap 0.00, xcross 0.00; face3 259.1 -> 274.4, spread 232 ->
  247, holes 18.9 -> 19.8, idle_off 7.4 -> 8.1. The face3 rise is Hastings +6.7, Hydaspes +4.8,
  Marathon +3.8. At Hastings seed 4 the samples are identical to 10:30; the English line then holds
  to ~14:00 instead of ~12:00 (sourced 16:00-18:30), and the extra samples are Norman knights Moving
  back to re-form between charges (Breton 171, Boulogne 152, Duke's first echelon 115) and the
  Housecarls/fyrd standing Idle while horse rides across their front: more of the fight, not a
  changed behaviour. Reported as a measurement masked by a longer battle.

## Adopted
Both.
