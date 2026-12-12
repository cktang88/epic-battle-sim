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

The original counter `flee_into` used for §4 counts a moving fugitive (more than 5 m in 60 s) whose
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
original `onto2.py` was a scratch probe. Section 7 describes the maintained version in the audit.

## 4. Results (15 battles, seeds 1/2)

| Battle | flee_into % s1/s2 before | after | onto % s1/s2 before | after | offmap s1/s2 before | after | score before | after |
|---|---|---|---|---|---|---|---|---|
| agincourt | 0.57/0.16 | 1.36/0.91 | 0.39/0.17 | 0.40/0.39 | 0.0/0 | 0/0 | 78.2 | 76.3 |
| austerlitz | 2.77/1.97 | 2.11/2.09 | 1.96/2.21 | 1.15/0.97 | 0/0 | 0/0 | 69.8 | 73.3 |
| cannae | 4.66/7.85 | 6.91/5.17 | 3.17/3.23 | 5.32/5.36 | 0/0.0 | 0/0 | 76.8 | 76.5 |
| cowpens | 0.0/0.91 | 0.0/0.0 | 0.00/0.00 | 0.00/0.00 | 0/0 | 0/0 | 78.4 | 75.8 |
| cynoscephalae | 1.91/1.33 | 2.91/2.98 | 2.51/2.28 | 1.86/0.78 | 0/0.27 | 0/0 | 77.5 | 79.9 |
| gaugamela | 1.49/0.17 | 0.83/0.72 | 1.55/0.35 | 0.49/0.59 | 0.0/0.23 | 0/0 | 83.4 | 82.0 |
| hastings | 1.69/2.9 | 3.22/2.26 | 0.00/1.42 | 1.91/1.40 | 0.04/0 | 0/0 | 71.5 | 69.8 |
| hydaspes | 1.85/1.31 | 2.18/1.18 | 1.44/1.35 | 1.00/0.55 | 0.48/0.47 | 0/0 | 69.7 | 67.7 |
| leuctra | 0.0/2.94 | 1.92/0.0 | 0.00/0.00 | 0.00/0.00 | 0/0 | 0/0 | 68.6 | 66.6 |
| marathon | 0.86/0.15 | 1.19/5.19 | 1.21/0.00 | 0.35/0.86 | 0.01/0 | 0/0 | 84.6 | 82.6 |
| pharsalus | 7.45/9.23 | 3.51/1.64 | 5.32/6.42 | 1.96/0.75 | 4.9/5.72 | 0.0/0 | 83.0 | 84.5 |
| pydna | 2.56/1.91 | 1.21/2.77 | 1.30/2.78 | 0.86/0.54 | 0/0.02 | 0/0 | 81.1 | 81.8 |
| thermopylae | 9.4/2.13 | 8.88/3.95 | 0.88/4.05 | 1.60/0.65 | 0/0 | 0/0 | 86.5 | 84.1 |
| waterloo | 1.7/1.6 | 1.3/2.89 | -/- | -/- | 0/0 | 0/0 | 77.4 | 77.5 |
| zama | 2.02/4.88 | 4.61/3.82 | 1.82/2.44 | 1.92/2.58 | 0/0 | 0/0 | 69.2 | 72.3 |
| mean | | | | | | | 77.06 | 76.71 |

`flee_into` is the audit's cone, as a share of moving fugitive snapshots. `onto` is the share of runs of at least
15 m a minute that head onto a formed enemy more than 50 m away (section 3). `offmap` is formed bodies past the
edge per snapshot. Score comes from `eval --runs 2`: before is the same binary at the old defaults, after is
both switches on. Waterloo's `onto` was not computed (the 270 MB records).

- **offmap:** 0 in all 30 runs (was Pharsalus 4.9/5.7, Hydaspes 0.5/0.5, and traces in 5 others).
- **onto:** down in 9 of 14 battles. Pharsalus 5.3/6.4 -> 2.0/0.8, Pydna 1.3/2.8 -> 0.9/0.5, Austerlitz
  2.0/2.2 -> 1.2/1.0, Hydaspes, Gaugamela, Cynoscephalae and Thermopylae s2 also fall.
- **Up at Cannae (3.2 -> 5.3 both seeds):** all 72 such runs at s1 are Roman. 62 of them have formed enemies
  in 3 or 4 quadrants within 350 m: the encirclement, where pressing into the enemy and being cut down is the
  attested end (Polybius 3.116). Before, they stood frozen in the cancelled heading.
- **Up elsewhere:** Hastings s1 (0 -> 1.9, 6 runs) and Marathon s2 (0 -> 0.9) are a handful of runs. Zama is
  level.
- **The cone counter (`flee_into`)** is mixed (up at Marathon s2, Cannae s1, Zama s1, Cynoscephalae, Hastings).
  It counts runs past an enemy's flank and jitter in a crowd (section 3). The new heading sends fugitives
  round enemies, i.e. past their flanks, which the cone counts.

Invariants: `BSIM_EVAL_INV=1`, 30 runs, 0 violations. `cargo test --release`: all pass, including
`flee_clear.rs` and `map_edge.rs`.

Score (2 seeds, information): mean 77.06 -> 76.71. Moves of 2-3.5 points are within the 2-seed noise.
- Zama +3.1: `car_breaks` passes in one seed (the Carthaginian army breaks at 10:14, where before it never did,
  +3.7 points lost recovered). The fugitives no longer stand frozen between the lines.
- Austerlitz +3.5 and Cowpens -2.6: small position and facing differences spread over many checkpoints, with no
  fugitive or map edge involved. This is divergence of the runs, not a mechanism.

## 5. Not covered here

- The coordinator's addendum (W4, army_break_report.md "Still open" 1): the Numidian horse at Zama is cut
  down while still in contact. It flees in the right direction (1,700 m south). It is caught because blown
  horse is held to a walk x 1.6 (about 3 m/s) while its pursuers keep contact. That is speed and fatigue
  in flight (`gallop_blow_s`, the blown cap in movement.rs), not the flight heading, so it is left to W4.
- One Shaken body at Pharsalus s1 still reaches y = -14 at 09:34 (one snapshot). It moved by some path other
  than `displace` (the lattice frame fit or a reshape). Not traced.
- The audit now filters jitter and reports `onto` beside the cone (§7).

## 6. Mounted flight and wind at Zama (2026-12-11)

[W4](army_break_report.md) recorded one Numidian body falling from 330 to 34 men in ten minutes.
Polybius 15.6.2 describes hardship for Hannibal's army, which the scenario represents with rest 0.3.
Polybius 15.12.2–6 and 15.14.7 describe the pursuit and return. They give no speed or loss curve.
[Horse gait notes](../params/horses.md) §§1, 2 and 7 give secondary evidence for the gait ranges.
The thresholds, wind rates and recovery times below are existing model estimates.

Two decisions in `movement_phase` disagreed with the pace the horses actually took.

- Beyond 450 m after 120 s the flight logic can select a walk, but the speed override still made
  mounted fugitives run. They now walk when that pace is selected, at both switch settings.
- At `flight_wind_k=0` (default), a mount trying to run pays gallop wind even at the blown speed
  cap. At 1, mounted flight uses the actual march displacement divided by the tick duration
  (`mv_speed`). Below 4 m/s it adds no wind, at 4–6 m/s it adds the pursuit canter rate (¼),
  and above 6 m/s it adds full wind. Recovery in `morale_phase` still reads the previous velocity.

The [two-body tests](../../../crates/sim/tests/mounted_wind.rs) use flat grass and 2 s ticks.
At rest 0.3 a fresh Numidian at 4.92 m/s gains 0.01333 wind at level 0 and 0.00333 at level 1.
At 0.85 wind, after a previous step at a trot, the 3.04 m/s cap gives a net +0.01250 at level 0
and −0.00083 at level 1. At 500 m after 130 s the corrected walk is 1.83 m/s, down from 4.92.
The charge, horse archer evasion and foot flight controls keep their rates.

### Matched partial replay

Zama seed 1, fastrel working tree 2026-12-11 23:50 UTC, 06:30–07:35. Start a fresh world for
each level, enable invariants and record all eight `car_cav_l` elements after each of 1,950 steps.
Both runs include the walk fix. Count 2 s per body ending a tick in Routing or Broken with the
indicated flag. Both runs had zero invariant violations.

| Measure | Level 0 | Level 1 |
|---|---:|---:|
| Summed seconds with `blown > 0.8` in flight | 3,288 | 0 |
| Summed seconds with `melee_any` in flight | 476 | 402 |
| Men at last sample before leaving south, bodies 1, 2, 3, 5, 6 and 7 | 1,277 | 1,501 |

Body 2 first fled at 4.89 m/s with 327 men in both runs. Its peak wind in flight fell from 1.00
to 0.212. Body 1 went from 104 to 2 s in contact while fleeing and reached the edge with 111
versus 277 men. Body 6 went the other way, from 56 to 110 s and 188 to 150 men. Both first
flights ended with 262 men and 52 s in contact. It rallied at 07:21:44 in both runs, 74 m
farther south at level 1. The second flight accounts for the extra contact (4 versus 58 s).
Body 4 was destroyed and 8 surrendered in both. Off-map pursuit can still change losses. Check
the second pursuit of body 6, the returning cavalry (`k_cav_rear`) and additional seeds before
adopting the wind change.

## 7. Flight diagnostics in the snapshot audit

[realism_audit.py](../../../scripts/analysis/realism_audit.py) reports `flee_into_pct` and
`onto_pct` over the same moving fugitives. Match by body ID, require positive strength and
Routing or Broken at both ends, and keep displacement of at least 0.25 m/s. Use consecutive
snapshot times `t` in seconds. Skip duplicate or decreasing times and use `--every` only when
times are absent. A 60 s interval needs 15 m of movement, a 30 s interval 7.5 m.

- `flee_into` still tests the 60° cone to the nearest formed enemy within 300 m.
- `onto` projects the displacement direction 300 m forward from the current position. Test
  every formed enemy except those Charging or Pursuing or within 50 m by the audit's
  unpadded separating-axis gap. Expand each edge of the oriented enemy box by 10 m plus
  half the fugitive frontage capped at 30 m, as in `flight_foes`. Count the first intersection
  once per fugitive. The enemy centre can be beyond 300 m. A flag predicts a possible
  encounter if the heading continues and the obstacle stays put.

Run from the repository root with a CLI snapshot file. In `--detail`, the final number is
metres to the enemy centre for the cone or to entry into the padded box for `onto`.

```sh
python3 scripts/analysis/realism_audit.py pharsalus.jsonl --every=60 --detail
python3 scripts/analysis/test_flight_audit.py
```

Saved 60 s snapshots from `492e49d` have one final 58 s interval each. Applying the flight
diagnostics to those records gives the following counts. The old cone percentages in §4
used a different movement threshold.

| Saved replay | Eligible intervals across bodies | Cone hits | Box hits | Both |
|---|---:|---:|---:|---:|
| [Pharsalus seed 1](detached_rally_report.md) through 12:00 | 742 | 16 (2.16%) | 7 (0.94%) | 0 |
| [Cannae seed 2](thin_bodies_report.md) through 10:16 | 1,898 | 37 (1.95%) | 42 (2.21%) | 20 |

At Pharsalus 07:40 the flight of Pompeian horse 10 projects onto Six cohorts (4th line) 4
after 90 m, outside the cone test. At Cannae 07:15 both tests flag Velites 2 heading toward
Spanish & Gallic horse 7, with the centre 273 m away and the projected entry at 217 m.

## 8. Routed horse sharing ground at Cannae

Checking the next three available snapshots after each of the 49 projections in §7 found
only one distinct pair in contact. At Pharsalus, a Caesarian cohort moved across the exit
of Slingers 3. These minute samples can miss brief contacts and turns between snapshots.

The repeated Cannae flags revealed a different problem. Allied horse 4, 6 and 7 account for
19 of 42 projections. At 08:12 their three centres were within 0.23 m of each other, with
414, 405 and 406 riders in boxes 22.5–23 m wide and 54 m deep. Groups 6 and 7 shared over
80% of the smaller box at all 12 samples from 08:04 to 08:15. At 08:15 all three groups
recorded contact with the same enemy. The simulation permits fugitives to mix. Their
continued occupation of a single squadron's ground prevents rallying (`on_ground_of`)
and falls outside both the formed-friend and fugitive-enemy overlap checks.

`flee_clear_k=2` lets overlapping close-order horse in flight draw apart outside melee.
Each attempts half the missing lateral separation, using positions at the start of the tick.
Check `formed_order()` for both groups before the movement loop. Open order is excluded
even with narrow files. Groups changing formation wait through the tick that completes
the change, so reversing their processing order cannot change eligibility.
They can take an oblique of up to 45° at their usual pace or walk sideways inside a refuge.
They keep their existing route if ground is blocked, the clear run shortens or the new
heading closes faster on an enemy. This is a geometric estimate. Polybius 3.116 describes
the surrounding pressure at Cannae and supplies no measurements of this manoeuvre.

The [controlled checks](../../../crates/sim/tests/flee_crowding.rs) send two or three
groups of 414 horse between two enemy blocks in both starting orders. The table counts
2 s steps where any pair shared over 80% of the smaller footprint during 150 s of flight.
The threshold distinguishes sustained crowding in this fixture and has no role in steering.

| Groups | Steps at level 1 | Steps at level 2 | Largest final overlap, 1 → 2 | Closest enemy gap at both levels |
|---|---:|---:|---:|---:|
| Two | 63 | 12 | 87.3% → 0% | 19.13 m |
| Three | 50 | 2 | 81.3% → 0% | 18.79 m |

Open ground preserved the original spacing. At a refuge one blocked flank left the other
free to move. With cliffs on both sides the groups stayed put. The default remains 1.
Check the full Cannae approaches, pursuit and rally timing before considering adoption.
