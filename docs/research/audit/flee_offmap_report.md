# Fugitives onto the enemy and formed bodies off the map (W14, 2026-12-11)

Question: visual_defects.md #2 (`flee_into`: fugitives run onto a formed enemy) and #3 (`offmap`: formed
bodies past the map edge). Find the mechanism of each, fix it generally, prove each fix with a micro test.

Setup: base `391adea` (main), 15 battles x seeds 1-2, 60 s snapshots with `BSIM_SNAP_OUTLINE=1`, counters
from `scripts/analysis/realism_audit.py --every=60 --cells --scen=S.json`. Score and invariants from
`BSIM_EVAL_INV=1 battlesim eval scenarios/*.json --runs 2 --json`. Old defaults are run with
`BSIM_TUNE='{"flee_clear_k":0,"map_edge_k":0}'`.

## 1. offmap: the general retreat could not leave the field

Trace (Pharsalus s1, `Right wing (Cilician legion, Spanish cohorts) 2nd line 1`):
- 08:34: the Pompeian army breaks. `general_retreat` (morale.rs) orders every command to Withdraw to its
  centroid + 3 km along the side's retreat bearing, i.e. (627, -1253), 1.25 km past the north edge.
- 08:34-08:51: the cohort marches 1.75 km north in good order.
- 08:51-08:59: at y = 17 it stops. The march probe beyond the edge costs 999 (terrain.rs `move_cost` off
  the map), so the body slides sideways along the edge (x 624 -> 680). `retreat_off_k` (a broken army's
  body that reaches the edge leaves the field, Clausewitz On War IV.10-11) only fires once the centre is
  out of bounds, which the probe never allows: the adopted switch was dead.
- 09:00-09:08: the pursuing Caesarians catch it at the edge. Melee push and recoil (`phys.rs displace`,
  causes other than March) are not stopped at the edge, so it is shoved to y = -18, with its pursuer
  (`VII/X 1st line 4`) following to y = -12.

This is the whole of Pharsalus' 4.9-5.7 bodies per snapshot: the beaten army stood against the north edge.

Fix, `map_edge_k` (tuning.rs, default 1):
- (a) a broken army's body on the general retreat (`retreat_off_k`) may step past the edge, as a Leave
  order may (movement.rs, the `exiting` probe), and so leaves the field;
- (b) any other formed body is not displaced past the edge by any cause (`phys.rs edge_len`, applied in
  `displace` and in the lattice frame fit `fit_frame`, after `ground_len`). The march already stopped there
  (movement.rs, `move_undo` out of bounds). The frame fit was found by the smoke: at Pharsalus s1 Caesarian
  cohorts following the retreat onto an Attack goal past the edge reached y = -8 with every `displace` step
  clipped, because the cells packed against their friends at the edge and the frame followed them out.
  A body already outside may only move back in.

  The last clause came from the smoke. Agincourt s1 had French crossbowmen sent behind the English onto an
  attack goal on the south edge (y = 2400). With the centre exactly on the edge the body counted as
  outside, and it crept out to y = 2411. It now holds at the edge.

Micro test `crates/sim/tests/map_edge.rs`:
- a hoplite block of a broken army ordered to Withdraw 3 km past the north edge leaves the field
  (`left = true`). At 0 it stands at y = 3.
- a formed block pushed 3 m a tick toward the edge for 120 s stops at y = 0.5. At 0 it reaches y = -47.

## 2. flee_into: the flight heading cancelled to nothing

The heading of a fugitive (movement.rs, the Routing/Broken branch) was `norm(retreat + away)`:
- `retreat` is the line to the refuge, else the side's rear;
- `away` is the unit vector away from the nearest enemy within 300 m.

Two defects:
- With a formed enemy across the rear, as soon as that enemy is the nearest the two vectors cancel.
  `V2::norm` of a near-zero vector is zero, so the destination is the fugitive's own position: it stands
  frozen between the two enemies, or jitters on the spot.
- With the nearest enemy off to one side, the mean heads straight for whatever stands further along the rear
  line. Nothing looked at the enemies on the way.

Fix, `flee_clear_k` (tuning.rs, default 1; `World::clear_flight`, tactics.rs). The fugitive picks one of 16
bearings round its line of safety. Each is scored as:

    h.safe + 0.5 h.away_from_nearest + 3 x (clear run along h within 300 m) / 300

The clear run is measured against the boxes of formed enemy bodies within 300 m, each widened by the
fugitives' half-frontage (at most 30 m) + 10 m. A box the fugitive already stands within shuts only the
headings toward its centre. With no formed enemy near, the heading is the line of safety itself. Where every
way is shut, the least shut is taken: the fugitives press into the enemy and are cut down there. The
`fug_interval_k` step round formed friends follows as before.

Sources:
- Polybius 15.13.9-10 [V] (Zama): the beaten first line, refused by its own second, fell back to the
  wings and the open ground.
- Hdt 6.113 [V] (Marathon): the Persians fled to the sea and the ships, the Athenians following.
- Polybius 3.116 [V] (Cannae): ringed in, they were cut down where they stood.

Micro test `crates/sim/tests/flee_clear.rs`:
- a routed block with a formed enemy 100 m to its front and another 200 m across its rear. At 1 it goes
  round the rear block (closest gap 32 m) and gets 274 m to the rear, past it. At 0 it freezes after 56 m
  (the cancellation).
- ringed in by eight formed blocks at 130 m, it does not get out (moves 47 m).

## 3. What the flee_into counter counts

The counter `flee_into` (realism_audit.py) counts a moving fugitive (more than 5 m in 60 s) whose
displacement lies within 60 deg of the bearing to the nearest formed enemy within 300 m. Two things inflate
it:
- **Jitter.** Fugitives wedged between their own second line and the enemy move 5-15 m a minute in random
  directions. At base this is a third to a half of the counter at Pharsalus (27 of 55 at s1, 19 of 60 at
  s2), Cannae (31 of 84 at s1, 35 of 120 at s2) and Thermopylae (10 of 14 at s1). At Zama it is most of
  it (52 of 83 after the fix at s1, 60 of 86 at base s2).
- **Running past.** A fugitive running for safety past an enemy's flank, 100-150 m clear of it, is within
  the cone. Example: Marathon s2 after the fix, the Persian west-wing hazarabam run east for the ships north
  of the Athenian right taxeis (Hdt 6.113: the right historical picture).

So each run is also measured as `onto`: a run of at least 15 m a minute whose 300 m line of flight meets the
box of a formed enemy body. The box is widened as in clear_flight. The enemy must stand more than 50 m off,
edge to edge, and must not be Pursuing or Charging (a pursuer at the fugitives' heels moves with them). The
script `onto2.py` is a scratch probe and is not committed. Its logic is this paragraph.

## 4. Results (15 battles, seeds 1/2)

FINAL_TABLE

## 5. Not covered here

- The coordinator's addendum (W4, army_break_report.md "Still open" 1): the Numidian horse at Zama is cut
  down while still in contact. It flees in the right direction (1,700 m south). It is caught because blown
  horse is held to a walk x 1.6 (about 3 m/s) while its pursuers keep contact. That is speed and fatigue
  in flight (`gallop_blow_s`, the blown cap in movement.rs), not the flight heading, so it is left to W4.
- One Shaken body at Pharsalus s1 still reaches y = -14 at 09:34 (one snapshot). It moved by some path other
  than `displace` (the lattice frame fit or a reshape). Not traced.
- The audit's `flee_into` should drop the sub-15 m moves (jitter) and report `onto` beside the cone, so
  that it targets the defect itself.
