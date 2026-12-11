# Hastings and the timing of disorder from fugitives

The [four-seed log](fidelity_log.md) fell from 69.6 at `89a99a5` to 61.7 at
`08b5798`. On seeds 1 and 2, the first material change came at `router_geo_k`
level 2. Its relative movement calculation depended on which body moved first
in the code. Correcting this fixes the ordering error. The English line still
breaks too early on the checked seed.

## Switch comparison

I used the unmodified `492e49d` release CLI and the following command with
`N=0` and `N=1`. The means use unrounded `fidelity` values.

```sh
BSIM_DEBUG_ROUTPASS=1 BSIM_EVAL_RUNS=1 BSIM_TUNE="$overrides" \
  battlesim eval scenarios/hastings.json --runs 1 --seed0 "$N" --json
```

Start with the following overrides, then remove each group in turn.

```json
{"strike_room_k":0,"router_geo_k":1,"sup_pass_k":0,"turn_commit_k":0,"obj_next_k":0,"skirm_retire_k":0,"wedge_depth_k":0,"flee_clear_k":0,"map_edge_k":0}
```

| Overrides removed cumulatively | Seed 1 | Seed 2 | Mean | English break, seeds 1 / 2 |
|---|---:|---:|---:|---|
| None | 80.23 | 63.80 | 72.01 | 17:31 / 11:17 |
| `strike_room_k`, `router_geo_k` through `3a8ca84` | 64.68 | 64.23 | 64.46 | never / 11:54 |
| Add `sup_pass_k`, `turn_commit_k` through `0a98d03` | 63.10 | 59.53 | 61.31 | 11:12 / 12:27 |
| All remaining through `f02097f` | 57.97 | 66.90 | 62.44 | 10:45 / 14:20 |

The executable retains the direct fixes for rally rejoin, defile state and weather.
Hastings has no interpolated weather table. Its scenario edit added citations.
No Hastings type has `strike_w`, so `strike_room_k` level 1 leaves all file widths
unchanged.

In seed 1 at t = 5016 (10:08:36), Norman infantry 5 runs across Norman infantry 6.
The occupied fraction weighted by crowd density is 0.016, below the existing
disorder. The swept fraction is 0.041. With level 2 the next tick starts at
cohesion 0.77 instead of 0.81. The English hold the crest to the end. The break,
winner and crest checks cost 5.39, 3.59 and 2.39 points in that seed. Seed 2
moves only +0.43. The [earlier eight-seed comparison](agincourt_geo_report.md)
gave 68.2 to 68.5 on its own base.

With the later defaults the Normans again win seed 1. The English now break
early. Comparing the first and last rows, the biggest two-seed losses are the
English break (3.23 points), Breton rout (2.39), late stand at the standard
(1.25) and duration of the assault (0.80).

## One-tick regression

Fugitives disorder the files they cross (Xenophon, *Hellenica* 6.4.13). Before
the fix, `World::separate` read the previous position and velocity of a friend
later in the movement loop. It could also miss a step from `apply_pending`.
Level 2 now records eligible passages in element order and uses both bodies'
displacements from the start of this tick after both have moved. A new arrival
has no shared starting position, so only its occupied area counts. The existing
exclusions for feigned flight, no destination and leaving the field still apply.

In [the two-body test](../../../crates/sim/tests/router_sweep.rs), a screen
covers the full width of an 8 m deep line and runs 3.09 m into it. The line
moved south at 1 m/s last tick. Standing still now, it should retain
0.70 − 3.09 / 8 ≈ 0.314 cohesion. With the screen listed first it retained
0.439. Reversing the bodies gave 0.314. After the fix both orders give 0.314.
Both also give 0.189 when the line steps 1 m north, as 0.70 − 4.09 / 8 predicts.
Six checks at level 1 preserved the previous results.

## Paired check on the local fixes

I repeated the command at defaults with `BSIM_EVAL_INV=1`, seed 1, on the
`fastrel` builds immediately before and after the correction in `e29be75`
(parent `62f8523`, binary SHA-256 prefixes `2849c8dd` and `38f1c9fc` respectively).
Both include the other local changes. Both ran 17,100 ticks with zero invariant
violations.

The first changed passage was at t = 4498. Housecarls 4 crossed eastern Fyrd 1.
The occupied fraction went from 0.157 to 0.167 and the swept fraction from
0.032 to 0.034. Next-tick cohesion went from 0.84 to 0.83.

The Normans won both times. The English break moved 27 minutes later, from
t = 7770 to 9390, still before the 16:00–18:30 window. Fidelity fell from
63.862 to 58.868. The Breton rout check accounts for 4.787 points of the
4.994 lost. Both runs have Breton contact with Gyrth for all 31 samples from
10:00 to 10:30. Before the correction, `bre_inf` reached the 50% lost-or-fleeing
threshold at 10:34. Afterwards it never reached it. William of Poitiers records
the flight in *Gesta Guillelmi* II.17. The exact hour is reconstructed
([conduct review §4.3](../conduct/hastings.md)).

The size of the correction's effect across the four logged seeds remains open.
Trace the Breton infantry after 10:30 and the early English break next. The
corrected run also recorded 216.6 body-minutes idle after a target disappeared,
up from zero. The English share killed, wounded or captured rose from 44% to 99%.
