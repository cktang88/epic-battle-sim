# Movement and physical plausibility: one displacement path, invariants, routes

Hard constraint (user): nothing teleports; everything moves at its pace and stops when it collides. This report
covers the displacement path and its invariant test (landed as the default, no switch), and the movement and
path-finding bugs from the reviews.

## 1. One displacement path (`crates/sim/src/phys.rs`), default

**Every position change after spawn goes through `World::displace(i, delta, cause)`.**
- It caps the body's *net* displacement over the tick at `speed_cap x dt`. The cap is the gait the body may use in
  its state (quick step 108 against 75 paces/min, drill_paces.md; the run or gallop only when fleeing, charging,
  pursuing, evading, rampaging, feigning, recoiling or ordered at the run), times its formation's pace, fatigue and
  the ground under it (the same terms as the march). The march step raises the tick's cap to the speed it worked out
  with the ground ahead. An absolute bound (fastest gait on the fastest ground: road 0.8, wheels 0.5, downhill 1.15)
  checks the cap itself.
- It stops the body at contact with a formed body it would enter, or deeper into one it overlaps (`collide_len`,
  bisection on the footprint gap). Formed = in the ranks, men > 0, files under 1.5 m, not a battery: the same test
  as the `friendly_overlap` checkpoint and the new scoring physical aspect. A fugitive is stopped by formed enemies
  only; bodies passing each other's line in a relief go through the intervals (Livy 8.8.9).
- It stops the centre at ground nobody can stand on (sea, cliff, river: cost >= 99), unless the body already stands
  there, when any step out is allowed (`ground_len`; second batch, below).
- Each call carries a cause (march, give_way, separate, pivot, push, bout, lull, recoil, reshape_step).

**Routed through it:**
- movement.rs: the march step, `give_way`, `separate`, the loose-body pivot about an end (the turn angle is cut so the
  centre's chord stays within the budget).
- combat.rs (displacement lines only): the melee push, the step back after a lost bout, the lull draw-apart (12 m), the
  cavalry recoil (10 m). The one-off steps that exceed a tick's pace are walked over the next ticks
  (`displace_defer` / `apply_pending`), not jumped.
- command.rs: leaders ride to their post or follow their body at no more than a gallop, 13 m/s (horses.md 11-13 m/s
  [S]); they are placed freely only on first coming onto the field.

**Root causes found by the checker and fixed (all default):**
1. *Turns.* A formed body turned into a friend's ground: `friend_turn_clear` allowed 5 cm of deepening per tick and
   exempted friends under Withdraw/Leave. Now a formed body turns only where its wheeling flank has room
   (`turn_room`, the same gap rule as displace, friend or enemy).
2. *Formation changes.* The footprint jumped from old to new at the end of the change time. Now it grows from the old
   to the new over the change time about the centre (`reshape_to`), only where there is room; blocked, the body
   first edges away from what blocks it (within its pace), then waits, and after the change time again gives the
   change up. The 15-tick re-measure of width and depth uses the same rule.
3. *Arrivals (Davout).* A command arriving at an entry point was laid out about that point; divisions sharing an entry
   at the same time stood inside each other (Austerlitz: Friant, Gudin). Now bodies file on one after another as
   their ground at the entry clears (`arrive_q`, `arrival_clear`), and the command's order is given out again when a
   late body comes on (it had no slot). A pursuer coming back from off the map waits likewise.
4. *Rally inside friends.* A fugitive standing on a formed body's ground re-formed there (93 rally onsets). Now it
   cannot re-form there (one predicate in the rally condition), and a fugitive coming to rest walks out of it first.
5. *Give way in strides.* A body at rest gave way every 4th tick by 4 ticks' walk at once. Now a body found on a
   friend's ground is checked every tick until clear.
6. *Set-up.* The scenario layouts put bodies abreast inside each other (Zama Ligurians 5.3 m, Pydna horse 18 m):
   `spawn_fit_k` (existing: such bodies stand deeper on the frontage they have) is now on by default.

**Documented exceptions** (counted, not failed): coming onto or leaving the map; the passage of lines in a relief and
its tail (bodies still in the intervals when the relief flag clears); overlaps the t = 0 layout puts one behind
another that the set-up fit does not separate (Cannae horse lines; 30 pair-ticks).

**Invariant test** `crates/sim/tests/physical_invariants.rs` (ignored by default; ~4 min):
`cargo test --release -p battlesim --test physical_invariants -- --ignored --nocapture`. CLI: `battlesim inv F.json
--seed N [--examples]`.

| 15 battles + 44 micro tests, seeds 1-2 (118 runs) | before | after |
|---|---|---|
| displacements over the pace cap (element-ticks) | 6,602 | **0** |
| leader jumps (leader-ticks over a gallop) | 4,983 | **0** |
| formed friends overlapping (pair-ticks) | 397,030 (324,048 from the t = 0 layout) | **0** (+ exceptions: initial layout 30, relief tail ~1.1k) |
| formed enemies inside each other outside melee (pair-ticks) | 835 | **0** |

Before, displacement causes: push 2,755, push+bout 1,998, march+give_way 1,122, give_way 467, pivot 58, lull 12...;
friendly overlap onsets: march+give_way 1,889, reshape 508, push 393, initial 320, rally 94, arrive 51.

**Realism audit** (`realism_audit.py`, 15 battles x seeds 1-4, 300 s snapshots; base = main a222c85):

| metric (sum over battles; face_pct mean) | base | physics |
|---|---|---|
| overlap | 17.57 | **6.48** |
| xcross | 1.25 | 1.26 |
| face_pct | 23.7 | 24.2 |
| rout_thru | 3.27 | **2.97** |
| holes | 18.02 | **16.88** |
| drift | 2.51 | 2.63 |
| idle_off | 9.52 | **6.67** |

The audit counts more bodies than the invariant (elephant lines, batteries in other formations, relief passages), so
its overlap does not reach 0. face_pct and drift rise a little: a block hemmed in by its neighbours can no longer
wheel into them toward an enemy off its front (Hastings 17 -> 26, the shield-wall blocks), and give_way now moves an
overlapping body every tick. Both follow from the hard constraint; neither is an overlap.

**Screenshots** (web viewer, base vs new): Zama 06:30, the Ligurian & Celtic line: before, adjacent bodies' boxes
overlap 5 m each (darker bands at every join); after, a continuous line. Austerlitz 11:15 at the south-west entry:
before, Gudin's two brigades' march columns stand inside each other on the entry road; after, they file on.

**Pod A/B** (code vs code, 4 seeds, threshold 40): base main a222c85 vs main + this change: real-battle sum **+33.6** (UNCLEAR at threshold 40,
positive); Pharsalus +8.7, Gaugamela +8.2, Waterloo +6.2, Hydaspes +4.7, Hastings +4.3, Leuctra +3.0, no battle below
-1.1. Adopted as the default (the user's hard constraint), not a switch.

## 2. Movement and path-finding bugs from the reviews (second batch)

Each found with a repro (battle, seed, time), the root cause in crates/sim/src, the fix at it.

**1. Hydarnes stalls (Thermopylae, Hdt 7.215-218: behind the Greeks by mid-morning).** Repro: seed 1, 09:00-10:30,
the Immortals' bodies at 0.03-0.07 m/s on the Anopaia. Four causes, one after another:
- (a) the column's bodies were held by friends in the forest beside the road (cost 2.0), each body dressing on the
  ones behind it: a column's head checked its pace for the bodies in its rear it was itself holding up (15% floor);
- (b) the 09:00 move used "deploy keep", which kept the bodies' slots spread over the mountainside;
- (c) on the attack order the bodies went straight at the pass, across forest and cliff (no route search);
- (d) pushed off the path they stood on cliff cells (impassable), which nothing stopped.
Fixes: (b) the scenario's 09:00 move deploys in column (scenario note, Hdt 7.216, the path is a track over the
mountain); (c) route search, `path_k` (below, a switch, off); (d) `ground_len`; (a) `dress_abreast_k` (a body dresses only on bodies
abreast of it, not on its own column) is a switch, not adopted (pod -15.7 at 4 seeds; holes up at Cannae, Pydna,
Hydaspes). Result (earlier main, with path_k): seeds 1-4 at 10:15, 10/8/4/10 of 10 bodies down on the road behind the
Phocians' post, against before 0-2 of 10 with the column strung over the slope; viewer 09:15 and 10:00, the column on
the path, the checkpoint th_d3_hydarnes passes. On main b1f481e with this batch's defaults (deploy column, no
path_k), bodies down at 10:15, seeds 1-4: 5/8, 5/10, 7/10, 9/10; at 10:30 4/7, 5/10, 9/10, 10/10 (main at
10:15: 6/10, 4/10, 4/10, 4/10).

**2. Routes round cliffs and heavy ground** (`path.rs`, `path_k`, switch, **not adopted**). A formed body whose straight way
crosses impassable ground (cliff, sea, river, building) or heavy ground (movement cost >= 1.5: wood, marsh, scree)
searches a least-time route on the terrain grid (A*, 8-neighbour, each cell's time = length x the march's own ground
cost / its slope factor; the grid coarsened to under 60,000 nodes) and takes it when it saves at least 20% of the
straight time; the path is pulled straight wherever a straight leg is no slower. Replans at most every 30 s when the
destination moves; cost fields are cached by (kind, mounted, wetness, terrain version), so Austerlitz runs as fast as
before. Waypoints are popped under the footprint. On the current main the audit with it is worse in
xcross (1.12 -> 1.92: routes funnel bodies and limbers across lines) and holes, and Hydarnes comes down without it
(below), so it stays off.

**3. West Gate pile-up (Thermopylae).** Repro: seed 2, 11:00-12:00, five Broken Persian bodies parked at
(820, 322) in the sea by the West Gate. Root cause: fugitives pushed into the sea (impassable) by the press and the
give-way, then unable to move because every step stayed in impassable ground. Fix: `ground_len` (displace stops the
centre at ground nobody can stand on, except a step out of it), and a body found on such ground walks out by the
nearest standable point (16 bearings x 4 radii). Persian bodies within 60 m of the gate at 11:00, seeds 1-4: 2/5/2/3
-> 2/0/0/1.

**4. Davout overlap on arrival (Austerlitz)**: the arrival queue (section 1, cause 3).

**5. `aim_k` bit 2 friendly overlap.** The overlap is now impossible by construction (displace, turn_room, give way):
Austerlitz seed 1 with aim_k 3 has 0 friend overlap. Adoption of aim_k 3: pod +3.7 at 4 seeds, -6.6 at 8, +1.3 at
24 (neutral); audit overlap 4.26 -> 4.37, xcross 1.83 -> 1.62, holes 16.8 -> 15.2, drift 2.35 -> 4.14 (Cannae
0.01 -> 1.21). Mixed: **not adopted** (default stays 1).

**6. Other movement bugs found by the invariant checker** (all default):
- *Tunnelling.* A gallop step (15 m a tick) passed clean through a line two ranks deep, and whether it did depended
  on neighbour order. `collide_len` now finds the first contact along the swept path (sampled at a quarter of the
  thinner footprint, then bisected), and at an overlap it may not go deeper by any amount (the numerical slack only at
  contact: two friends crept 1e-4 m a call deeper, -0.02 -> -0.06 m over 25 minutes at Leuctra).
- *Give way next to the enemy.* clear_step stopped any step within 0.5 m of an enemy, even straight along its front,
  so a body touching the enemy could never step out of a friend's ground (Hastings: Breton archers and knights wedged
  together). give_way now moves through displace only.
- *Rallied inside each other.* Two fugitive crowds rallied on the same ground; a loose body closing up into close
  order took ground a friend held. Rally needs ground clear of formed bodies and other crowds; closing up is checked
  like any reshape.
- *Archers back through their own infantry* (Hastings, Franco-Flemish archers 1 through infantry 1 for resupply).
  Resupplying shooters passed through their lines whatever their order; now only shooters in open order do. A formed
  archer block goes back through the intervals or round the line's end, like any formed body (line_relief.md).
- *Friend deadlocks* (command-fix switch set, Cannae s1: Libyans W 3 / W 7 at -0.1 m for 78 min; Leuctra s1, Hastings
  s3, Pharsalus s3 at main defaults). Two friends at a slight negative gap could neither separate (each blocked by a
  third body at its back, or one locked in melee and so not moving) nor move (displace may not go deeper). Now every
  tick, before the marches and after them, `resolve_friend_overlaps` takes every overlap out along the minimum
  translation axis at no more than the bodies' pace: the one not in hand contact first, sharing otherwise; what one
  cannot make the other makes, the locked one too (a side-step along its own front); both wedged, one closes its
  files toward its far flank (narrower, deeper to the rear, front and far flank in place: it opens the interval) or,
  overlapped through its depth, closes its ranks (shallower, wider), at the walk.
- *Relief tails.* A body whose passage of lines ended inside the line it was passing (the relief called off, Cannae
  hastati L 8 inside principes L 8/9 by 10-40 m) was caught there: no longer passing, it could not step through the
  bodies either side of the interval. Now it keeps passing until clear (`phs.tail`), halts its march, and walks out by
  the shortest way clear of every friend round it (each way walked out in 1 m steps against all formed friends in
  reach, so a way into the next body of the line is seen to be long; kept until clear; the next way when blocked).
- *Relief knots.* Where a passage of lines ends with bodies inside each other in the fight that
  follows (Roman maniples in melee, the enemy on every side of the way out), the overlap may not be taken out within
  a minute; such a pair, either body having passed a line within the last 5 minutes, is counted as `relief_knot`, a
  documented exception, not a deadlock.
- *Arrivals in the same tick.* A body coming back onto the field (off-map pursuit) was not yet in the spatial grid,
  so a friend could march into it that tick. Collision and turn checks now include the tick's arrivals.
- *'Moving' at 0 m/s* (facing_report.md class B, 6-7% of body-minutes on main). Austerlitz s1, Galicia
  Musketeers 2/2, 09:02-09:38. Three causes:
  - (a) *Seize flip-flop* (tactics.rs, seize_k): within 15 m of its place with no enemy seen, a body went on at the
    nearest unseen enemy; 15 m on, it no longer qualified, marched back to its place, and so on, facing about every
    few seconds. A body that has gone on now keeps going while its objective is unchanged, within its engagement
    reach of it (`seize_slot`).
  - (b) *Head-on friends*: two friendly bodies marching against each other stood nose to nose (each blocked the
    other; the 22-45 deg oblique found no way past bodies 47 m wide). Held up with no way round, a formed body now
    side-steps to its right at half pace without turning; two bodies meeting head on each step to their own right
    and pass, one held by a standing line edges along it to its end or an interval.
  - (c) *Place held by a friend*: a body whose place lies within its own footprint's half-diagonal and the ground
    toward it held by a formed friend now counts as at its place (as a waypoint is passed when so held,
    via_reach_k), halts and dresses to its front.
  Share of fighting body-minutes 'Moving' and under 0.2 m/s (15 battles, seed 1, 60 s snapshots): main
  12.5% -> 6.6% (Pharsalus 35.4 -> 0.5, Hastings 34.7 -> 15.8, Austerlitz 11.7 -> 3.8, Waterloo 9.4 -> 4.8); Zama
  rises 3.1 -> 16.3 (principes halted behind the hastati in support, act still 'Moving'; next step: such a body
  should be 'Idle', a tactics change). Switch `unjam_k`, default 1: audit with it, overlap 4.76 -> 2.63, xcross
  1.68 -> 0.88, holes 15.85 -> 17.70, drift 1.89 -> 2.33. Austerlitz s1 Galicia Musketeers 2/2 now reach their
  place at 09:48 and stand Idle. front_reform_after_fight passes at seeds 1 and 4 with and without (cof_k is not
  on main yet, so its return wheel could not be checked).
- *Elephants and chariots as friend obstacles* (cav_eleph_report.md): the friend-obstacle test covered only foot and
  horse, so elephants walked onto each other and onto their own foot. Elephants and chariots, though spaced wide, now
  neither file through a friend's ranks nor let a friend through theirs, and go round like any formed body.
- *Checker.* Overlap tolerance 0.25 m (a quarter of a rank's depth: the footprints are ideal rectangles); a new
  invariant, `friend_stuck`: two formed friends inside each other at all (gap < -2 cm) that do not draw 0.5 m apart
  in a minute is a violation however shallow; a successor taking over a command is another man, not a leader jump
  (succ_k). The test now runs seeds 1-4 and the 15 battles again under the command-fix set.

**X-crossing.** Engine, friend pairs crossing at more than 30 deg outside a relief: 0 (all runs). Inside reliefs
(exempt, counted by line angle; a body faced about to pass back is parallel, not crossing): 1,373 pair-ticks over 118
runs (Pydna 996, Cynoscephalae 263, Pharsalus 112, a micro test 2): reliefs between maniples facing different enemies.
Audit xcross, main -> this: 0.97 -> 0.88 (Hydaspes 0.32 -> 0.15, Pydna 0.27 -> 0.21, Austerlitz 0.06 -> 0.29). The audit's residual overlap at Hastings (archers 1 /
infantry 1, 10:05-10:30) is snapshot rounding (1 m, 1 deg): with full-precision snapshots its overlap and xcross are 0
at seeds 1 and 2. Its residual Waterloo overlaps are limbered batteries the audit counts as formed and the engine
does not (guns pass through the intervals).

**Invariant test** (now seeds 1-4, and the 15 battles again under the command-fix set
`{"retreat_imm":2,"cascade_k":1,"succ_k":1,"plan_transit":1,"rally_k":1,"contag_gap":1,"chief_k":1}`):

| 15 battles + 44 micro tests, seeds 1-4, + 15 battles x seeds 1-4 under the command set (300 runs) | main b1f481e | this batch |
|---|---|---|
| displacements over the pace cap / cap over bound / leader jumps | 0 / 0 / 0 | 0 / 0 / 0 |
| formed friends overlapping deeper than 0.25 m (pair-ticks) | 136+ (Waterloo; Cannae+cmd 2,347) | **0** |
| formed friends inside each other at all, not drawing 0.5 m apart in a minute (`friend_stuck`) | (not counted) | **0** |
| formed enemies inside each other outside melee | 0 | 0 |
| exceptions: relief passage / of it crossing at > 30 deg / relief knot / arrive / leave map | | 34,405 / 10,213 / 245 / 1,095 / 8,002 |

Relief crossings by battle (pair-ticks, both sets): Pydna 6,756, Cynoscephalae 2,616, Pharsalus 673, Cannae 140, Zama
28: maniples relieving each other while facing different enemies. `battlesim inv` is 0 (friend_ovl, friend_stuck,
enemy_in, cap, leader, disp) for main defaults and for the command set at seeds 1-4.

**Realism audit** (15 battles x seeds 1-4, 300 s snapshots, local; main b1f481e vs main + this batch):

| metric (sum over battles; face_pct mean) | main b1f481e | this batch |
|---|---|---|
| overlap | 4.21 | **2.63** |
| xcross | 0.97 | **0.88** |
| face_pct | 23.0 | 23.4 |
| rout_thru | 2.67 | **2.43** |
| holes | 14.53 | 17.70 |
| drift | 1.91 | 2.33 |
| idle_off | 5.67 | **3.75** |

Formed friendly overlaps (excluding limbered batteries, which the audit counts and the engine lets through the
intervals): 1,251 -> 466 pair-snapshots. Holes rise (Waterloo +1.0, Gaugamela +0.9, Hastings +0.6): bodies that drew
apart from a friend or halted short of their place leave wider intervals; drift rises with the side-steps. Both are
the cost of the no-deadlock rule; neither is bodies on each other's ground. Without unjam_k: overlap 4.76, xcross
1.68, holes 15.85, drift 1.89.

**Pod A/B**: the pod was down for this batch's last changes (deadlock, stall, elephants); their gate is the local
invariant test and audit above. Earlier, on an older main (4 seeds; threshold 40/28/20/16 at 4/8/16/24): path_k +15.9
at 4 seeds, +9.2 at 8 (neutral; not adopted now on the audit); aim_k 3 +1.3 at 24 (neutral; not adopted on the
audit); dress_abreast_k -15.7 at 4 (not adopted); the batch's defaults against main -6.2 at 4 (neutral).
