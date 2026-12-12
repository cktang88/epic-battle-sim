# When a winning army still gets the battle wrong

At Thermopylae two parts of a Persian formation stood on exactly the same
ground for four minutes while the unit reported full cohesion. At Cannae
Carthage won even when the eastern Libyans never received the order to
turn in. These are separate failures of geometry and battle sequence.
Both survive an outcome check. See the [follow-up](#what-changed-after-the-first-films)
for the new passage film, the route fix and the full-battle tradeoffs.

This review follows seed 1 at Thermopylae and Cannae and revisits the two
Cowpens comparisons at seed 2. The films use the simulation's recorded
cell positions and headings. Each cell represents a block of people.
Overlapping unit envelopes alone are weak evidence. Pink in the close-ups
shows the actual shared ground of two cells in **one** unit.

## Where to pause

The combined film `formation-overlaps.mp4` shows the original runs. The
percentage is the intersection divided by the area of the smaller cell
in the worst pair. Several pairs can overlap at once.

| Video | Battle and unit | What the recording shows |
|---|---|---|
| 00:03.0 | Thermopylae, Median hazarabam 4 (#16) | Cells 9 and 13 coincide to recording precision for 21 samples from 09:14:48 through 09:18:48. Cohesion is 100% and there is no melee. |
| 00:14.0 | Thermopylae, Immortals 5 (#33) | A second pair coincides at 10:34:36 just before the unit reverses. |
| 00:23.8 | Cannae, Hastati R 13 (#25) | All four cells, each about 29.3 by 14.4 m, occupy just two positions at 08:17:12. |
| 00:38.6 | Cannae, Triarii R 2 (#40) | A quarter turn leaves two cells sharing 75.7% of their area at 08:59:12. The engine recorded the deepest penetration two seconds earlier. |

The two overview films use the same original runs. Purple marks the
tracked formation, white its front, and outlines loose or fleeing units.
The camera jumps between investigations. A held frame gives time to read
the figures. Every displayed position is an observation. Samples are
12 seconds apart, with one frame per minute during the long wait on the
mountain path. The path length sums all 12-second steps and can miss
movement between them. The evasion comparison uses every two-second tick.

## How often ranks fold

The **original** is the reference engine at `3792731`. **Revised** is
the recorded comparison at `9428319`. **Spacing** runs the same movement rules plus
`lattice_k=4`. The ordinary setting remains 3. Each row covers the entire
scenario after deployment, through six hours at Thermopylae and seven at
Cannae. Changes in survival and formation alter the denominators.

| Battle | Run | Affected / eligible | Over 0.25 m | Over 2 m | Winner |
|---|---|---:|---:|---:|---|
| Thermopylae | Original | 14,783 / 53,668 | 27.55% | 15.70% | Persian |
| Thermopylae | Revised | 17,268 / 55,009 | **31.39%** | 17.16% | Persian |
| Thermopylae | Spacing | 13,364 / 55,171 | 24.22% | 11.29% | Greek |
| Cannae | Original | 73,466 / 233,423 | 31.47% | 8.13% | Carthaginian |
| Cannae | Revised | 52,895 / 229,647 | **23.03%** | 6.03% | Carthaginian |
| Cannae | Spacing | 34,529 / 233,050 | 14.82% | 5.58% | Carthaginian |

Count a formed unit once per 12-second observation if any two of its own
cells penetrate deeper than the threshold along the minimum separating
axis. Only fighting, non-square formations with at least two live cells
qualify. This excludes dispersed screens, artillery and routs. Geometry is
rounded to 0.1 m and 0.1°. The table estimates the share of eligible
**unit observations** affected. It cannot give a percentage of individual
soldiers or independent incidents.

The engine's unrounded two-second `--inv` count, `self_overlap_ticks`,
was 87,962 → 100,200 → 77,548 at Thermopylae and
438,700 → 301,705 → 206,324 at Cannae. New logs also report
`self_overlap_eligible_ticks` for the exact denominator. These diagnostics
carry no points. Replaying the revised default with historical-v3.2 gives
100,200 / 330,099 (**30.35%**) at Thermopylae and 301,705 / 1,378,256
(**21.89%**) at Cannae. Use these exact rates when comparing new engine
logs and the sampled rates when comparing the archived films.

The older check for overlap between *different*
formations cannot detect a unit collapsing into itself. In the spacing
trial that separate check also caught two friendly pair-ticks at
Thermopylae and one at Cannae. The minute samples missed all three.

At Thermopylae 1,848 of the net 2,485 extra affected observations came
from the same unit at the same sampled time in both runs. The rest came
from changes in eligibility. Immortals 3 (#31) went from 311 to 882
affected samples out of 1,800 in each run. Allied 4 (#24) spent 287
consecutive samples over 2 m from 10:25:00 to 11:22:12. Both pursuit
and idle states occur in that interval.

### What went wrong in the formation solver

A distance constraint can be satisfied when a rank slides sideways
instead of opening space behind the rank in front of it. More distant
ranks can then fold across each other. The pass that restores clearance
from other units did not check the unit's own cells.

The experimental solver checks those pairs again after the distance
constraints, enforces depth along the formation axes for compressed
neighbours, preserves marching priority through the final clearance
pass and bounds changes at the four corners. In a controlled four-by-four
formation between two stationary supports, 3.600 m of overlap fell to
0.355 m with the default solver and 0.040 m with the trial after one
step. Neither support moved a millimetre. See
`crates/sim/tests/folded_ranks.rs` and `internal_spacing.rs`.

Across 61 small scenarios on the earlier comparison build the trial
cut affected unit-ticks from 23,404 to 4,628. In `horse_return_rear`
they rose from 98 to 951. Four Cowpens seeds fell from 2,353 to 39.
The individual failures and the change of winner at Thermopylae are
reasons to keep this setting experimental.

## Thermopylae

**An attack refresh interrupted an escape.** Between 09:11 and 09:16
the Helots (#4) covered 410.1 m at the 12-second cadence for 20.2 m of
displacement. The two-second recordings give 465.7 m before and 376.6 m
after the change. Substantial backtracking remains.
The order tracked its moving objective every 90 seconds and overwrote
the temporary escape point. The revised engine updates the destination
to resume after evasion and keeps the escape goal through expiry.
A new order can still redirect the unit. The side-by-side film
`thermopylae-evasion.mp4` shows five reversals over 165° while evading
on consecutive ticks fall to zero. Three changes across action boundaries
are excluded from the revised count. The return to the advance matters.
The mounted regression test checks that riders actually close on the
updated target after evading.

**The head of a queue still matters.** On the mountain path Immortals 7
(#35) remained at one rounded position in all 500 samples from 07:20:00 to
08:59:48. The original trace shows 2,777 consecutive two-second ticks
marked Moving without achieved movement. A friendly unit blocked the
approach. The descent order at 09:00 released the column. This stall
persists in the revised run. A separate unit (#34) detected an enemy
across an obstructing crest without acquiring a valid target. The new
decision rule lets a screened unit wait. Across the whole battle,
observations marked Firing with no target fell from 4,947 to zero.
Those were action labels. Viewer effects now use actual fire on the last
completed tick, which can omit earlier discharges in a batch.

**The spacing trial delayed the rear attack.** The original and revised
runs took the rear zone at 09:28:30 and received the attack order at
09:36:40. The trial took the zone at 09:29:00 but received the order only
at 11:05:20, 88 minutes 40 seconds later. The order required half the
strength to arrive at assigned positions. From 09:50 to 10:45, #31–35
and #37 stayed within 1.4 m of their initial centres, at least 196 m
short of their goals. #29 held at a bend and three other units went
in pursuit. Their separate contributions to the delay are unknown.
The Spartiates were destroyed at 10:13:38. At noon 282 Thespians still
held Kolonos and the Greeks won. Test through traffic at the bend before
changing the arrival condition.

## Cannae

**The eastern Libyans never wheeled against the Roman left infantry in the revised run.** In `cannae-wing.mp4`, both
panels show the same 620 m-wide area from 07:47 to 09:42. Purple marks the
eastern Libyans. The original wing received the order at 07:52:38 and
first touched Roman left infantry in the 07:54:36 sample. In the revised
run its one scripted order was still pending at all 2,101 observations.
The order never triggered. Earlier contact with allied cavalry at
06:55:18 shows why a generic first contact would be misleading.

At 08:45:24 Principes L 13 (#106) came within an estimated 53.4 m of the edge of Libyans E 1 (#206),
inside the 200 m distance test. Its leading corner was still about 4.3 m
short of drawing level. The same shortfall appears in 44 consecutive
samples through 08:54:00. At 08:45:24 Rome had about 36% of fighting
strength in the pocket, below the alternative 75% threshold. Script polls
are ten seconds apart, so these snapshots cannot reconstruct every poll.
The exact threshold is a scenario estimate. There is no independent
reason to relax it by the amount that rescues this seed.

**A contact can be a pursuit.** The original first eastern flank
observation at 09:04:48 involves Hastati L 13 (#93), already routing at
09:04:40. All 99 qualifying pair observations during the 08:42–09:30
infantry cut involve fleeing Romans. The first sampled eastern flank
with both units still fighting is at 09:39:36. A frontal attack on one
unit and pursuit on a neighbour's flank cannot jointly prove an attack
on a standing flank.

Historical-v3.2 therefore tests both bodies' **tick-start** state on
the very pair that struck the specified face for both Libyan flank checks
and Hasdrubal's attack on the infantry rear. A contact that causes a rout
still counts. The allied cavalry check explicitly permits flight at
Hasdrubal's approach, consistent with Polybius 3.116.6–7. The film shows
the state **after** each sampled tick. Exact scoring can differ by a tick
or detect short contacts between samples. See
`docs/research/grading/cannae.md` and `crates/sim/tests/contact_state.rs`.

| Earlier v3.1 diagnostic | Original | Revised | Spacing |
|---|---:|---:|---:|
| Post-deployment dispositions passed | 10 / 19 | 9 / 19 | 3 / 19 |
| Engagements passed | 7 / 10 | 7 / 10 | 7 / 10 |
| Roman army broke | 10:45:00 | 08:54:00 | 08:36:30 |
| First eastern flank sample including flight | 09:04:48 | Absent | 08:36:36 |

These are raw check counts, excluding deployment. The first two runs passed the same
seven checks. The spacing run replaced a western flank pass with an
infantry first-contact pass. In the spacing trial the first
eastern flank sample came six seconds **after** the army broke.
Check the order of events, the surviving participants and the side
attacked before interpreting the overall score. The simulation times
are useful for locating evidence. The sources do not give those times
to the second.

**Other movement failures in the overview film**

- From 07:19:48 to 07:44:36, cavalry #135 displaced 22.4 m despite
  125 Moving samples. The revised run displaced 168.3 m. At 08:39:48
  two loose Numidian screens interleaved. Their centres were only about
  9.4 m apart. Loose cells include open space.
- Hastati L 4 (#84) reversed over 165° on 19 of 31 transitions between
  09:34:24 and 09:40:36. Cohesion fell from 100% to 43% for 14.1 m of
  displacement. Two fixes keep an oblique advance goal outside friendly
  ranks and refund cohesion when an about-face is vetoed. #84 had already
  fled in the revised window. This cannot establish that the oscillation
  was fixed. #129 still reversed on 14 of 31 transitions from 10:08:36
  to 10:14:48 despite a fixed goal.
- At 10:56:12 six broken or routing units representing 1,744 men had
  centres within 10 m of #24, including #24 itself. An opt-in
  `flee_clear_k=3` trial spreads routed infantry on open ground while
  checking the whole oblique path for obstructions. In the five-unit
  fixture the count of steps with over 80% overlap fell from 75 of 75
  at level 2 to one at level 3. The default remains 1.

## Losses

The old Cannae check labelled the Roman losses as killed and captured
but included wounded men. In the original, revised and spacing runs that
gave 43.64%, 52.84% and 67.93%. Adding just the recorded dead and
captured gives **33.85%, 33.00% and 41.83%** of the 64,110 men. The
spacing result drops below the documented 55–95% band.

Historical-v3.2 gives six existing totals the explicit `killed_captured`
selector. They are the French at Agincourt, Romans at Cannae, Macedonians
at Cynoscephalae and Pydna, Indians at Hydaspes and Carthaginians at Zama.
Other casualty totals retain their prior definition. No bounds, weights
or initial positions changed. Disputed historical losses still require
source review. Recompute matched baselines before comparing versions.

## Cowpens

In the earlier films a minimum display thickness of eight pixels and broad
skirmisher outlines made neighbouring formations appear to occupy the same
ground. The revised films draw the actual cell polygons and moving loose
troops. The viewer reduces padding as the camera zooms in.

Across the two panels in each film, 391 and 938 two-second samples per
panel give 2,658 panel observations. The windows overlap. Comparing
separate formed units over the field produced 1,966 pair observations
over 0.25 m using parent rectangles and **zero** using their cells
(maximum 0.118 m). This excludes screens, flight and internal overlaps.
Within Virginia right 2 (#13), two cells still shared 24.86 m², 68.3% of
the smaller cell, at 07:55 in the pursuit trial.

An about-face could also collapse the display of a loose company into a
narrow strip. Rifle Company 1 turned about at 06:56:48. Eight seconds later, keeping
surviving figures on their wing preserved 151.9 m of a 153 m frontage,
up from 51.8 m in the old display.
The comparison retained all 6,783 snapshot records apart from dot
coordinates, 262 events and three end records. These films reproduce
the archived experiment. The gameplay fixes change the trajectory before
the comparison begins. See `docs/research/audit/cowpens_video.md`.

## What changed after the first films

The films of Thermopylae and Cannae document earlier versions. The follow-up
at `7b6d4ac` separates movement, collision, order delivery and grading. The
subsequent column fix at `7db2db2` changes the ranking of units ordered to
march in column via waypoints. Of the 76 scenario files only Thermopylae
has that combination. The route comparison below uses both builds.

### The same 100 points hid two very different marches

Play `closed-lines.mp4` at **00:08** and **00:30**. The two friendly lines
exchange places over 400 m. Deployment fits four 33 m fronts into 132 m,
so there is no open interval. The prior description claimed a 24 m gap.
A separate control now measures actual 24 m gaps, sends 18 m bodies down
them and checks every tick that each stays within a metre of its lane.

In the film each coloured polygon is a recorded cell. Pink flags the
entire unit if an internal pair penetrates by more than 25 cm. The older
overlap close-ups instead colour just the shared area. The first eight
minutes on the simulation clock play at half the speed of the remainder.
Both panels use the same four-second samples and the same physical scale.

| Seed 1, closed lines | Default march | Ordered march and dressing |
|---|---:|---:|
| First sample with all cell corners beyond the midline | 29 min 00 s | 5 min 28 s |
| Farthest centre from its original station at 30 minutes | 124.5 m | 14.6 m |
| Idle within half a diagonal of station | 6 of 8 | 8 of 8 |
| Actual cell covers its assigned station point | 6 of 8 | 5 of 8 |
| Unit-ticks with internal penetration over 25 cm | 1,228 | 0 |
| Maximum same-unit penetration in the engine | 40.7 cm | 3.9 cm |
| Inter-unit overlap violations | 0 | 0 |

The original micro grade gave both runs 100. With the revised rubric the
default scores 58.52 and the trial scores 64.61. The updated test checks
separation along the direction of march and the final depth of each
line independently. Each line has 3 m of arrival tolerance at each
edge. The default lines end 345.2 m apart and the trial lines 388.2 m
apart, against 400 m ordered with one half-diagonal allowed per line.
Only the trial meets that separation. **Both fail to dress back into one
line.** Three units still stand a rank short in the trial. Each would
overlap its neighbour if it advanced another half metre straight ahead.
The Rust regression also checks all eight original stations so translating
both lines together cannot masquerade as a successful arrival.

Three separate mechanisms contributed to the queue.

1. The front cells stopped while later ranks continued into them. The
   new march sweeps all cells against neighbouring cells and clips their
   common displacement at the first obstacle. It preserves free movement
   along that face and rechecks the resulting path and terrain. Movement
   and the parent frame now use the same achieved vector. Dressing and
   contact pressure still act separately. A signed depth constraint keeps
   a sideways displacement from substituting for space between ranks.
2. An oncoming or abreast neighbour looked stationary because its velocity
   along the march was small or negative. A temporary halt then made it
   disappear from the opposing traffic check. The trial uses active orders
   and the actual limiting body. A queue behind a standing line remains
   possible.
3. A halted body could keep reading last tick's zero displacement after
   a gap opened. A fresh half-metre probe now checks whether a return to
   station can resume. The blocked body retains its original slot.

### A smaller overlap rate is only one check

Each row below pools exact affected and eligible unit-ticks for 61 short
scenarios with seed 1 at `7b6d4ac`. All four passed the hard physical
invariants. The last column uses only the 48 scenarios with identical
positive exposure counts in all four runs. It controls for different
denominators at the scenario level. Individual participants can still
differ. The checks added later to the passage scenario do not change
the movement or the invariant counts.

| Lattice | March spacing | All affected / eligible | Rate | Affected / 183,189 |
|---:|---:|---:|---:|---:|
| 3 | 0, default | 23,581 / 389,379 | 6.06% | 6,029 |
| 3 | 1, swept march | 16,099 / 383,857 | 4.19% | 3,222 |
| 3 | 2, also dress by axis | 7,051 / 391,962 | 1.80% | 2,046 |
| 4 | 2, also separate internal contacts | 2,499 / 356,995 | 0.70% | 869 |

The last setting loses the whole British force in `cav_vs_square` versus
1.5% at default. That scenario's check for a break in square still passes.
It does not establish that the unit formed square. At lattice 3, the
second spacing level raises affected ticks in `horse_return_rear` from 98
to 749. Scoring by one pooled rate would miss both failures. Both march
levels remain experimental.

### Cannae after the cavalry and movement changes

A support halt on a delivered intermediate leg used to turn toward the
final destination. The unit now retains its travelling front through that
halt. A local detour, a change of front or an arriving order has its own
semantics. A second error let cavalry enter a pursuit whose first stride
would immediately trigger recall at a formed enemy. Both voluntary and
army pursuit starts now check a projected stride using the same speed,
ground, fatigue and about-face cost as movement. The search also covers the
rider's own footprint across grid boundaries. It cannot predict an
intervening collision or an enemy moving later in the tick.

In the earlier film comparison, horse #129 made 14 reversals in 31
sample intervals during 10:08:36–10:14:48. In the new default run it
made zero, **but it was under Hold and travelled zero metres**. The
situation had already changed. At 07:54:48 one squadron pursued the
assigned enemy, and four of seven opposing squadrons were fleeing or
broken. The command recalled the wing at 07:55. That interrupted #129's
eastward leg. The end-to-end replay cannot isolate either fix. See
`pursuit_restart.rs` and `waypoint_facing.rs` for controlled cases.

| Seed 1 at Cannae | Affected / eligible | Rate | Both Libyan flanks and Hasdrubal rear checks passed | Roman dead + captured |
|---|---:|---:|---:|---:|
| Default | 252,137 / 1,374,712 | 18.34% | 0 of 3 | 14.3% |
| March spacing 2 | 19,927 / 1,440,223 | 1.38% | 0 of 3 | 28.1% |
| March spacing 2 and lattice 4 | 13,596 / 1,384,233 | 0.98% | 3 of 3 | 29.8% |

Carthage won all three. None reproduced the loss band. The default also
lost the earlier western flank pass and Hasdrubal's allied-horse pass.
Even the run with three envelopment checks missed the allied-horse
check. In the default run the eastern order now arrives at 07:27 and the
western at 08:09. Delivery alone does not establish the attack on the
correct face of a fighting opponent. At 08:14:48 two cells of Hastati
R 13 (#25) still shared 97.3% of one cell's area. With march spacing 2
and lattice 3 the worst pair shared 1.8% across the whole 08:13:48–08:21
window, but the unit made only 6.3 m of net progress versus 13.3 m.

Even the three passes need interpretation. Using the Roman geometric contact records (`k`) at 12-second cadence,
the first contacts on the specified faces with both units standing in
the last run are 08:18:12 in the west,
08:31:00 in the east and 08:43:48 in the rear, before the Roman break at
08:45. At 08:43:48 Roman #28 had #158 to its front and cavalry #136 at its
rear. The squadron was locally withdrawing. No pre-break sample shows all three contacts together. Seven later
samples do, starting at 09:06:00. At 09:06:00 and 09:06:12, all three hits
also appear in the melee records (`kw`). All three Roman units were then
under withdrawal orders. The evidence supports local pressure on two faces
and leaves the scale and coordination of the envelopment unresolved.

### Turning in place

The accompanying `quarter-turns.html` uses an earlier paired replay at
`7f28a62`. After a stationary quarter turn a deep unit could be rebuilt
with different cell dimensions and new neighbours. `klisis_k=2` transposes
the existing ranks and files. Look for adjacent samples with the same
unit centre, reversed width and depth and exactly 90° of rotation. Of 13
default observations none preserved every cell footprint. All 10 observations
in the trial did. The two runs followed different paths. The trial also
changed the winner to Rome and increased the whole-battle overlap rate
from 22.73% to 26.18%. It stays optional.

### Thermopylae and the bend in the mountain path

A body could be ranked by the shortest path to any later route segment,
even the final approach across the mountain. Its actual orders still sent
it via earlier bends. The unit that arrived first could receive the last
slot and stop across everyone else's path. The sort and the order now
share the route entry rule. A later update follows the body's remaining
waypoints. The test in `column_order.rs` reverses straight-line and routed
distance, includes a body that has already passed the first waypoint,
and checks order of arrival, physical clearance and eventual arrival of
the whole column.

| Seed 1 at Thermopylae | Overlap before → after route change | Rear order before → after | Winner after |
|---|---:|---|---|
| Default | 29.32% → 31.94% | 09:36:40 → 09:43:10 | Persian |
| March spacing 2 | 2.34% → 2.34% | 09:33:40 → 09:33:40 | Persian |
| March spacing 2 and lattice 4 | 0.90% → 0.90% | Absent → absent | Greek |

At default, Hydarnes’ 11:00 position near Kolonos (`th_d4_hydarnes`)
changed from a failure to a pass. The overlap count rose to 104,943 / 328,572. The two trials recorded
7,728 / 329,834 and 2,810 / 312,483. All three still miss the historical
rear engagement check. In the last setting #34 advanced about 155 m
farther. Four units reached their places, up from two. The trigger required
5,000 men, equivalent to five intact units. #30 now occupied the road ahead of #31 and #29, who stopped 76 and
65 m short. A correct initial ordering does not guarantee the same order
of arrival if units pursue or take different routes. The half-strength
trigger is unchanged.

A second issue survives the low aggregate rate. In both lattice 4
runs Median #14 rallied at 11:35:14. In the last sample before the rally,
at 11:35:12, its parent rectangle appeared 4.14 m
clear of #18 while its displaced cells already penetrated #18 by 2.44 m.
Five nominal cell centres lay on cliff tiles. #14 was already folded.
At 11:35:12 #18 had no internal overlap. At 11:35:36 two of its cells
shared 99.18% of one cell’s area. Both units remained folded through
noon. In the recording before the route change, the 124 consecutive
samples from 11:35:24 through noon for each of these two units alone
account for 248 of the battle's 303 unit observations with penetration
over 2 m. A rally must have room to
re-form. A veto alone could leave the fugitives waiting indefinitely.
The clearance and the search for a place to re-form need the same geometry.

### Repeating the follow-up

Use the same toolchain as the films below. These commands run one
historical scenario at a time. Numeric labels in the evidence bundle give
the levels of `lattice_k`, `march_spacing_k` and `klisis_k` in that order.
The `-final` files refer to the default before the route change.
The original micro logs precede the new separation and depth checks.
The latest logs include those checks. Both sets are reproduced below.

```bash
set -e
export RAYON_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 BSIM_SNAP_OUTLINE=1
work=$(mktemp -d)
before=$(bash scripts/analysis/replay_cli.sh 7b6d4ac)
route=$(bash scripts/analysis/replay_cli.sh 7db2db2)
after=$(bash scripts/analysis/replay_cli.sh 25da8ba)
turns=$(bash scripts/analysis/replay_cli.sh 7f28a62)
for spacing in 0 2
do
  BSIM_TUNE="{\"march_spacing_k\":$spacing}" "$after" run \
    scenarios/tests/interp_lines_pass.json --seed 1 --inv --snap-every 4 \
    --snap "$work/lines$spacing.snap" > "$work/lines$spacing.log"
done
python3 -B scripts/analysis/compare_passage.py "$work/lines0.snap" \
  "$work/lines2.snap" "$work/closed-lines.mp4"
for level in 1 2
do
  BSIM_TUNE="{\"klisis_k\":$level}" "$turns" run scenarios/cannae.json \
    --seed 1 --inv --snap-every 12 --snap "$work/turn$level.snap" > "$work/turn$level.log"
done
python3 -B scripts/analysis/quarter_turns.py "$work/turn1.snap" "$work/turn2.snap" \
  --step 12 --start-clock 06:30:00 > "$work/quarter-turns.json"
git archive 7b6d4ac scenarios/tests | tar -x -C "$work"
for id in 301 311 321 421
do
  export BSIM_TUNE="{\"lattice_k\":${id:0:1},\"march_spacing_k\":${id:1:1},\"klisis_k\":1}"
  (cd "$work" && BSIM_EVAL_INV=1 "$before" eval scenarios/tests/*.json --runs 1 --json > "old-$id.json" 2> "old-$id.inv")
  BSIM_EVAL_INV=1 "$after" eval scenarios/tests/*.json --runs 1 --json \
    > "$work/$id.json" 2> "$work/$id.inv"
  if [ "$id" = 311 ]; then continue; fi
  for scene in thermopylae cannae
  do
    "$before" run "scenarios/$scene.json" --seed 1 --inv --snap-every 12 \
      --snap "$work/$scene-$id.snap" > "$work/$scene-$id.log"
  done
  "$route" run scenarios/thermopylae.json --seed 1 --inv --snap-every 12 \
    --snap "$work/route-$id.snap" > "$work/route-$id.log"
done
unset BSIM_TUNE
```

## Reproducing the recordings

Use Bash, Git with history, Rust, Python 3 with Pillow and NumPy, DejaVu
fonts and FFmpeg with libx264. The table and geometry checks can run
without a browser or video encoder. Use a shell in the repository root.
The pinned CLI requires the matching archived Cannae scenario because
it predates the two new grading selectors.

```bash
set -e
unset BSIM_TUNE
export RAYON_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 BSIM_SNAP_OUTLINE=1
work=$(mktemp -d)
echo "$work"
ref=$(bash scripts/analysis/replay_cli.sh)
now=$(bash scripts/analysis/replay_cli.sh 9428319)
git archive 3792731 scenarios/cannae.json scenarios/thermopylae.json \
  scenarios/terrain/cannae.u16 | tar -x -C "$work"
for scene in thermopylae cannae
do
  "$ref" run "$work/scenarios/$scene.json" --seed 1 --inv --snap-every 12 \
    --snap "$work/$scene.snap" > "$work/$scene.log"
  python3 -B scripts/analysis/movement_review.py "$scene" "$work/$scene.snap" \
    "$work/$scene-movement.mp4" --table
  python3 -B scripts/analysis/movement_review.py "$scene" "$work/$scene.snap" \
    "$work/$scene-folds.mp4" --table --folds
  end=21600
  if [ "$scene" = cannae ]
  then
    end=25200
  fi
  python3 -B scripts/analysis/formation_overlap.py --internal --start 12 \
    --step 12 --end "$end" --snap "$work/$scene.snap"
  "$now" run "scenarios/$scene.json" --seed 1 --inv --snap-every 12 \
    --snap "$work/$scene-new.snap" > "$work/$scene-new.log"
done
printf "file 'thermopylae-folds.mp4'\nfile 'cannae-folds.mp4'\n" > "$work/clips.txt"
ffmpeg -v error -f concat -i "$work/clips.txt" -c copy "$work/formation-overlaps.mp4"
python3 -B scripts/analysis/compare_wing.py "$work/cannae.snap" \
  "$work/cannae-new.snap" "$work/cannae-wing.mp4"
"$ref" run "$work/scenarios/thermopylae.json" --seed 1 --until 09:17 \
  --snap-every 2 --snap "$work/before.snap" > "$work/before.log"
"$now" run scenarios/thermopylae.json --seed 1 --until 09:17 \
  --snap-every 2 --snap "$work/after.snap" > "$work/after.log"
python3 -B scripts/analysis/compare_evasion.py "$work/before.snap" \
  "$work/after.snap" "$work/thermopylae-evasion.mp4"
BSIM="$ref" bash scripts/analysis/record_cowpens.sh
```

For the experimental run prefix the revised command with
`BSIM_TUNE='{"lattice_k":4}'` and use separate output files. Run
`formation_overlap.py --internal` with the same time window on each
output. Omit the video path from `movement_review.py` and keep
`--table` for a quick numerical check. The paired video captions assume
the specified battles and seed. For a fresh comparison of score changes,
use matching v3.2 checkpoints on both builds. The archived v3.1 rows
above describe the films and do not serve as a v3.2 baseline.
