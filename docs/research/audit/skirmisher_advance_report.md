# Skirmishers advancing through a friendly line

## Cannae, seed 2

The [thin-body replay](thin_bodies_report.md#cannae-seed-2-replay-on-492e49d) on
`492e49d` also captured the return of Velites 5 from behind the legions. At
07:21 its centre was at (2884, 1549), evading. At 07:22 it was advancing toward
Gauls W front 2, 324 m away. By 07:25 it was at (2782, 1772). Its box overlapped
Triarii L 6, Principes L 3 and 4, then Hastati L 3. Its command still held a
Skirmish order against the Balearic slingers.

Across 227 snapshots through 10:16, 469 active light-foot samples overlapped a
formed friend's box by more than 0.25 m. Of those, 81 were Moving and had advanced
over 10 m along their army's starting axis in the preceding minute. Another 193
were Idle and 84 Firing. These are counts from rounded snapshot boxes, once per
body per sample. The invariant checker found zero violations on occupied ground.
The snapshots lack cell positions, so they cannot establish where the velites
themselves stood. The [withdrawal report](skirmisher_withdraw_report.md) covers
the separate retirement rule.

## Reproduction with three bodies

Use the ancient library, a flat 2,000 × 2,000 m map with 20 m cells, seed 2,
08:00 start, 1 s tick and 540 s duration. Use one command per body, leader skill
0.6, experience 0.6, motivation 0.3 and rest 0.9. Give all orders immediately.
A faces north and retreats south. B faces south and retreats north.

| Side | Type | Men | Formation | Ranks | Centre | Order |
|---|---|---:|---|---:|---|---|
| A | `balearic_slinger` | 120 | `skirmish` | 10 | 1000, 1450 | Skirmish against B |
| A | `greek_hoplite` | 800 | `hoplite_phalanx` | 8 | 1000, 1325 | Hold |
| B | `velites` | 400 | `skirmish` | 10 | 1000, 1000 | Hold |

```sh
BSIM_SNAP_OUTLINE=1 battlesim run screen.json --seed 2 --snap screen.jsonl --snap-every 1 --inv
```

Compare the screen's `y` with each `cl` cell's y-coordinate. At 117 s the box
was clear of the hoplites. At 270 s the screen began firing from y 1106.7 while
all three cell centres stood behind the hoplites at y 1330.8. The cells remained
over 300 m from the target's near edge, beyond the sling's 140 m range. The
target suffered one recorded fire casualty. Move only the hoplites to x 1200
and all three cells pass their line at 112 s. Both runs have zero invariant
violations and the same first firing time.

`advance_goal` sends loose foot directly toward the target. `clear_step_in` lets
the box pass a standing friend outside melee. `lattice_loose_walk` holds the
men off that friend's occupied cells. By default only formed bodies have their
frame corrected by `fit_frame`. `compute_fire` then measures range from the box.

## Isolated movement trial

A scratch trial checked the same formed cells on an outward skirmish march and
used the existing `line_round` detour at a closed line. The turning screen needs
its half-diagonal clear at the corners. The detour was separate from ordered
waypoints. Livy 30.33.3 and Polybius 15.9.9 attest passage through intervals.
The geometry and the outward test are design inferences.

Blocking alone stranded four of eight test layouts. With the detour, all eight
screens passed before firing and the maximum difference in y between the frame
and mean cell position was 2.77 m. In the centred case cells cleared at 134 s
and fire began at 294 s. The unobstructed control retained 112 s and 270 s.
Additional checks passed for open and closed intervals, a moving friend, explicit
waypoints, replacement retreat orders, relief and evasion.

That trial could also leave a stationary box behind marching cells. A second
trial kept the detour and used the existing `fit_frame` after the loose cells
moved. It applied only to loose missile foot moving outward under Skirmish
orders. Explicit waypoints take precedence over the detour. With a waypoint
straight through the closed line at (1000, 1150),
the slingers now stay with their cells behind the line and do not fire during
the 300 s test. All eight layouts without that waypoint reached firing position.
The tests also cover two moving friendly blocks and a moving target.

```sh
cargo test -p battlesim --test skirm_advance
```

## Experimental switch, off by default

With `skirm_advance_k=1` and `lattice_k=3`, the frame follows the occupied cells
of loose missile foot through evasion, re-forming and firing as well as on
the outward march. The fit respects pace, terrain and collision limits.
Fleeing, relief and explicit Withdraw, LeaveField or Feint orders are exempt.
Only the outward march uses the new detour. For an automatic retirement,
the nearest line still sets the distance to fall back. The choice of opening
also considers formed friends between that line and the rear of the space
needed to re-form. This assumes a straight final leg and the positions of
friends when the route is chosen.

For the reserve test move the slingers to (1000, 1275), replace the enemy
with 800 held hoplites at (1000, 1215), and put a second friendly line of
2,400 hoplites at (1000, 1350). The original opening at x 1071 clears only
the first line. At 60 s the slingers went Idle beyond the reserve while all
their cells remained in front of it. Fitting the frame alone left them
Evading at 150 s. Checking both lines moved the gate to x 1161. The slingers
re-formed at 92 s and the mean cell position stayed within 0.02 m of the
frame centre. The test covers reserve offsets of 25, 32, 40 and 60 m.
No reserve and a reserve 90 m back both retain the shorter route.

## Cannae with cell positions

The three runs used `b5f8e42`, first alone, then with only the outward
change from `ab0ab2a`, then with the broader experimental fit and reserve
check from `46fc18f`. Each used seed 2 and stopped at 07:40. These runs
predate the moving reserve retry below. For each trial use the command
below on the corresponding revision. For the baseline omit `BSIM_TUNE`
and save a separate snapshot file.

```sh
BSIM_SNAP_OUTLINE=1 BSIM_TUNE='{"skirm_advance_k":1}' battlesim run scenarios/cannae.json \
  --seed 2 --until 07:40 --snap trial.jsonl --snap-every 30 --inv
```

Count each active, non-fleeing `skirmish` body once per snapshot. Overlap means
more than 0.25 m penetration of any active friendly sword order, manipular, deep
mass or cavalry line box. Outside means the mean of the body's `cl` positions
lies outside its box. Distance is from that mean to the reported centre.
Positions are rounded in the snapshots.

| Action | Run | Samples | Overlap | Outside | Mean distance (m) | Peak distance (m) |
|---|---|---:|---:|---:|---:|---:|
| All | Baseline | 2,087 | 459 | 325 | 18.60 | 317.7 |
| All | Outward only | 2,072 | 402 | 261 | 15.86 | 417.0 |
| All | Experiment | 1,885 | 182 | 93 | 3.82 | 51.6 |
| Moving | Baseline | 205 | 86 | 83 | 63.41 | 317.7 |
| Moving | Outward only | 276 | 102 | 63 | 39.76 | 375.5 |
| Moving | Experiment | 179 | 4 | 0 | 0.51 | 11.6 |
| Firing | Baseline | 893 | 22 | 32 | 3.30 | 116.0 |
| Firing | Outward only | 896 | 106 | 46 | 3.55 | 69.1 |
| Firing | Experiment | 838 | 7 | 1 | 0.23 | 20.7 |
| Evading | Baseline | 216 | 102 | 72 | 45.08 | 308.5 |
| Evading | Outward only | 173 | 82 | 80 | 78.48 | 417.0 |
| Evading | Experiment | 271 | 112 | 54 | 12.65 | 51.6 |

All three runs completed 2,100 ticks with zero invariant violations. Relief
exemptions were 9, 158 and 70. Only cavalry had sampled passage flags. The
box counts alone do not establish collisions or shots fired.

The outward change alone left a screen starting its advance far from its
cells. At 07:17 Velites 3 was evading 371 m from its cells. Thirty seconds
later it was moving 375 m from them. Velites 2 reached 417 m while evading.

**Unresolved stalls.** Count a 30 s interval when both samples show Evading,
the centre moves less than 3 m and the current goal is over 10 m away. Counts
rose from 34 in the baseline and 11 in the outward trial to 110 in the
experiment. Of those 110, 80 ended in enemy contact, including 72 with
formed enemies. Velites 4 was pinned by Gauls for nine minutes. The other
30 ended with a friendly box overlap and no enemy contact. Balearic
slingers 4 accounted for 26 of them among the rear Iberians and Gauls.

## A reserve closes the route during the retreat

Put the same 2,400 reserve hoplites in their own command at (1000, 1405).
Order them to move north to (1000, 1350) immediately. They begin beyond
the re-forming space, so the screen picks the first gate at (1071, 1275)
and a destination at (1071, 1374). By 60 s it has passed the gate. The
reserve has closed the route at y 1352.5. With the experiment at `46fc18f`,
the screen is still Evading at (1071, 1343) at 240 s, its cells stopped in
front of the reserve and no enemy in contact.

The experimental switch now lets the screen try another file on that final
leg. An attempted march must have moved less than 0.05 m in total, and a
formed friend must be across the route within 0.25 m. The screen tries a
side step and shifts the re-forming point by the same amount. Both legs
are checked for enemy and friendly lines and for impassable ground. The
side step can brush the blocking friend's ranks. The same cell constraints
still apply. No formed unit is ordered to move aside.

The screen re-formed at 106 s in this test. Reserves starting 90 and 105 m
behind the first line also blocked the original route, and the retry let
the screen re-form at 100 and 102 s. At 130 m the reserve arrived late.
The unmodified route still took 60 s. A pin, an enemy across the new flank,
relief, waiting, sideways progress and a replacement withdrawal order all
prevented the retry in the decision tests.

## Which ranks obstructed the retirement?

In the infantry experiment before the retry, all **30** stationary intervals
without enemy contact ended with a formed friend in the path of at least
one occupied cell. Balearic slingers 4 accounted for 26 and slingers 6 for
four. Both kept the same sampled goal from their first such interval until
they went Idle, at 3,602 s and 3,092 s respectively. That suggests the final
leg. The snapshots record the current goal, without the separate gate and
re-forming point. They cannot establish whether the retry would have fired.

At 2,942 and 2,972 s slingers 4 was Evading toward (2193, 1970). Its centre
moved 0.1 m and still had 60.6 m to go. Five friendly boxes overlapped it.
At both samples a 1 m step toward the goal would have put three of its nine
occupied cells into Gauls W rear 6 and 7 by about 0.8–0.9 m.

To repeat the check, scale each loose `cl` width and depth by
`sqrt(m × elem_w × elem_d / (cell count × cell width × cell depth))`
as in `lattice.rs` (`loose_core`). Use the formation dimensions from
`crates/sim/data/common.json`. Compare with unscaled formed friendly cells
using `sgap`, first in place and then translating the screen's cells 1 m
along the vector from its centre to `(gx, gy)`. At all 30 endpoints the
smallest gap was within 0.1 m of zero and fell below −0.8 m after the step.
This tests straight-line clearance at rounded positions. The ranks can
move and the screen can turn between samples.

## Mounted screens at Cannae

At 07:16 (2,762 s) in the baseline, Numidian horse 1 was Firing at Velites 8.
Its reported centre was 250.9 m from the mean of its 12 cells. The two
formation boxes were 21.8 m apart, but the closest pair of cells was 287.7 m
apart. Neither the infantry fit nor its detour covers these riders.

The separation was already growing at 2,462–2,492 s. Numidian horse 1
was Moving under Attack orders at both samples, with no enemy contact
or relief passage recorded. The formation centre advanced 65.7 m while
the mean cell position shifted 0.7 m. At each end, ten of the twelve
occupied cells were within 0.25 m of the idle Gauls E rear 5–7, using
the same `loose_core` check as for the slingers. The distance from the
formation centre to its cells' mean rose from 103.0 to 168.9 m.

Use the same seed 2 snapshots through 07:40. For each active, non-fleeing
`cav_loose` body marked Firing, match `tg` to the target's `i`. Compare
`sgap` from `scripts/analysis/realism_audit.py` on the two formation boxes
with the minimum over all pairs of `cl` boxes (x, y, facing in degrees,
width, depth). Count a formation gap within the model's 35 m range and a
cell gap over 70 m. This occurred in **8 of 29** targeted baseline samples,
0 of 50 with the outward change and 8 of 37 in the infantry experiment.
Five other baseline Firing samples lacked a matching target.

In the infantry experiment at 07:01 (1,892 s), Numidian horse 5 had gaps
of 15.9 m and 299.3 m against Velites 8. Its rounded ammunition fell from
1.0 to 0.9 since the preceding sample. The 30 s snapshots cannot establish
the range on the tick of a cast or whether it hit.

### Mounted regression with three bodies

On `b5f8e42`, repeat the three-body test above with `--until 08:05`. Replace
the slingers with 500 `numidian_cav` in `cav_loose` ordered to Attack and
the velites with 530 `roman_cav` in `cav_line` on Hold. Give both 18 ranks.
Keep the same centres and repeat with the hoplites shifted to x 1200.

With the hoplites centred, all 12 Numidian cell centres stayed behind
them. The smallest gap to any Roman cell across 300 ticks was 295.4 m.
The Roman horse lost one man each at 177, 178 and 181 s. The three
preceding snapshots put the formation boxes 25.8, 23.8 and 28.9 m apart,
with the nearest cells 297.85 m apart each time. The unobstructed control
lost men at the same times, with prior cell gaps of 25.75, 23.75 and 28.85 m.
Both runs recorded three casualties from fire and zero invariant violations.

Neither run sampled the Numidians as Firing. Javelin horse can throw while
Moving or Evading. The regression `mounted_screen_throws_only_from_reachable_ground`
checks ammunition use against the cell gap before movement, when the
engine resolves fire. It also checks the frame contains the cell mean,
the blocked target takes no fire losses and the open route permits fire.

Experimental `skirm_advance_k=2` extends the frame fit to loose javelin
cavalry. The infantry detour and retirement rules still apply only to foot.
The mounted test checks range and movement with an open route. It leaves
finding a way round the closed line as a separate question.

### Speed after the position correction

At `9c7bca9` the blocked riders still appeared to be approaching after
their cells stopped. At 200 s the body reported 2.05 m/s toward the
opposition, while its centre moved only 0.00385 m sideways in one second.
That difference was enough to trigger a cavalry warning at a 284 m gap.

When the lattice corrects a loose screen's position, its velocity now
comes from the displacement over that tick. The change applies to the
infantry trial and to javelin horse at level 2. The [test](../../../crates/sim/tests/skirm_advance.rs)
checks detection during the approach, no warning while pinned and renewed
detection for a 1 m/s approach from exactly the same position. It sets
`screen_k=0` and `perceive_every=1` to isolate movement from visibility.

The stationary reserve timings above date from `46fc18f` and the moving
reserve timings from `f5ece83`. Both predate the velocity correction.

## Cannae after the velocity correction

Repeat the [cell-position replay](#cannae-with-cell-positions) at `da8426a`,
seed 2 through 07:40, with the default settings and then `skirm_advance_k=1`.
Both runs passed the invariant check for 2,100 ticks. The counts below use
the same 30 s samples and definition of stationary evasion as above.

| Measure | Default | Infantry trial |
|---|---:|---:|
| Active screen samples | 2,049 | 1,832 |
| Mean distance from frame centre to mean cell position | 18.63 m | 4.45 m |
| Peak distance | 410.04 m | 58.01 m |
| Samples with a friendly box overlap | 292 | 316 |
| Stationary evasion intervals | 22 | 184 |
| Ending in enemy contact | 21 | 184 |
| Ending in contact with a formed enemy | 7 | 180 |

All 51 stationary intervals for Velites 5 ended in enemy contact. In the
50 with a formed enemy listed, the smallest cell gap to a listed formed
enemy never exceeded 1 m. Across all screens, only 99 of 180 endpoints
had a gap of at most 2.5 m and 65 exceeded 5 m. To reproduce, use the
[occupied-cell calculation](#which-ranks-obstructed-the-retirement)
without the 1 m translation, restricting the other cells to non-fleeing
formed enemies in the snapshot contact list (`k`).

The widest gap, 36.24 m, was at 2,522 s between Balearic slingers 6
and the nearer of Hastati C 13 and 14. Perception precedes movement and
cell correction in each tick, so compare the gap at perception with the
end-of-tick gap before changing contact rules. Keep the trial off. It
brings the frame closer to its cells, but does not demonstrate more
reliable retirement. Several changes separate these runs from the earlier
revisions. Only the two columns here isolate the switch on this build.
