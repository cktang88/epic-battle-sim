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

## 2. Movement and path-finding bugs from the reviews

In progress (dressing on a column, route search round cliffs and heavy ground, ground nobody can stand on, aim_k bit 2): next commit.
