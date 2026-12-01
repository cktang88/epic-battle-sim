# The Idle label of a waypoint march, and the physical aspect counted by occupied ground

Round 2, tag `il_`. Two measurement and labelling items:
1. An attack march to a waypoint was labelled Idle, which put legitimate marches into the audit's `drift_idle`
   (pursuit_return_report.md, "What remains").
2. The eval's physical aspect (fidelity.rs `fid_sample`) counted overlaps by its own definition: close-order
   bodies only, with boxes shrunk to 0.9. `battlesim inv` and the realism audit count by occupied ground
   (open_order_report.md, "What remains").

The pod was down. Every measurement here is local: 4 shared cores, one eval at a time, 15 battles x seeds 1-4.
The base is main 3d509ef.

## Summary

| Item | Result | Adopted |
|---|---|---|
| 1. A body with a waypoint ahead is Moving, not Idle (tactics.rs, 3 places) | Audit: drift_idle samples 38 -> 29 over 60 runs, idle_off 10,149 -> 10,139, face3 unchanged. Every change is a body that was mislabelled. A/B **0.0** (no battle's score moves at 4 seeds). inv 0 | yes (label fix) |
| 2. One shared overlap definition for `inv`, the eval and the audit (phys.rs `ground_pair`, `ground_viol`) | Score **+1.7 summed, all of it Thermopylae** (physical +14.2 closeness: overlap 9 -> 0 pair-minutes a run, a relief the checker exempts). The other 14 battles are identical. inv 0 (60 runs, and the 45 micro tests x 4 seeds) | yes (measurement) |

## 1. The Idle label

### Root cause

`movement.rs` steps a body that is not fighting toward `via.front()` (its next waypoint) while it has one, and
only then toward `goal`. This is the default arm of the destination match, and it covers `Act::Idle` too. Three
places in tactics.rs set `act` without looking at `via`:
- **Wavering** (`decide_attack`). "Wavering troops won't close" sets `goal = pos` and `act = Idle`. But a
  Wavering body with a waypoint ahead goes on marching to it, labelled Idle.
- **Relief station** (`relief_k`, `covering_friend`). This sets `goal` to the support station and labels the
  body Idle when it is within 3 m of the station. But the body is marching to its waypoint.
- **"Nobody within reach"**, and the hold march (`hold_march_k`). Both take `act` from the distance to `goal`
  alone. The report suspected this branch. Instrumenting every Idle assignment showed that in practice the first
  two branches produce the label, but this one has the same flaw.

**Repro.** Pharsalus, seed 2, `BSIM_DEBUG_MV="Pompeian horse 1"`, 30:00-35:00 (07:30-07:35 clock):
`mode=Attack act=Idle ... dest=(3000,2450) via=1 speed=2.43 step=4.86`. The body rode 140 m a minute toward
its waypoint while labelled Idle. The instrumented build showed that 176 of the Idle assignments for this body
with a waypoint ahead came from the Wavering branch. The audit counted 7 drift_idle samples (2.1-2.4 m/s) and 6
idle_off samples for it. The Zama case in pursuit_return_report.md does not reproduce on main 3d509ef. No Idle
body with a waypoint was found in Zama seeds 1-3, with `recall_rear_k`/`wing_pursuit_k` on or off.

### Fix

In all three places, a body with a waypoint still ahead is `Moving`:
- Wavering: `Firing` if it has a target, else `Moving` if it has a waypoint, else `Idle`. It still does not
  close.
- Relief station: `Moving` if it has a waypoint or is more than 3 m from the station.
- Nobody within reach and the hold march: `Moving` if it has a waypoint or is beyond the arrival tolerance.

The label now follows what movement.rs does. A waypoint is passed only once the body reaches it (`via_reach_k`),
so a body with a waypoint ahead is on the march. There is no new number.

Side effect: a `Moving` body may get a route over the ground (`path_k` routes only `Moving` bodies). That is a
behaviour change, and it is measured in the A/B below.

### Audit (15 battles x seeds 1-4, 60 s snapshots, base 3d509ef against the fix)

Per battle, means over 4 seeds. Only these runs differ:

| Run | drift_idle samples | idle_off samples | Other |
|---|---|---|---|
| Pharsalus s2 | 7 -> 0 (Pompeian horse 1, 07:30-07:36) | 18 -> 12 | drift 0.15 -> 0.13 a snapshot |
| Austerlitz s3 | 4 -> 2 (Staroskol Musketeers 2/2, a column, 12:44-12:46) | 537 -> 536 | |
| Austerlitz s2 | | 829 -> 828 | |
| Austerlitz s4 | | 512 -> 510 | |
| Thermopylae s1 | | | holes 66 -> 67 samples (the trajectory moved slightly) |

- **All 60 runs:** drift_idle 38 -> 29 samples, idle_off 10,149 -> 10,139, face3 66,924 -> 66,924. The summary
  means are level to two decimals: drift_idle 0.00, face3_pct 17.48, idle_off 0.43, holes 1.28.
- **Per-battle means** move only at Pharsalus: drift_idle 0.01 -> 0.00, idle_off 0.19 -> 0.18. Every other
  battle is identical to two decimals.
- **What is left** in drift_idle (29 samples) is 0.21-0.39 m/s for one or two minutes: squares, chasseurs,
  peltasts. These are bodies pushed or giving way while they stand. None has a waypoint, so none is this label.

## 2. The physical aspect by occupied ground

### Root cause

Three definitions of "friends on each other's ground" coexisted:
- **`inv`** (`check_invariants`): close order by exact rectangles deeper than 0.25 m; beasts by element; loose men
  by crowding. A relief passing a line is an exempt case, as are a loose body in transit and a loose body
  standing on free ground.
- **The audit:** the same as `inv`, but with no relief exemption.
- **The eval** (`fid_sample`): close order only, boxes shrunk to 0.9, and xcross by the facing direction rather
  than by the line. Beasts and loose men were never counted, and a passage of lines was counted as a violation.

### Fix

**One shared definition** (phys.rs), taken out of `check_invariants`:
- `World::ground_pair(a, b)` returns one of:
  - `Clear`: not both ground-holders, not held apart (`occ_pair`), or clear of each other;
  - `Exempt("loose_room" | "loose_transit")`;
  - `Ovl { g, both_formed }`: overlapping, by `occ_gap_axis` for open order and by the rectangles for close
    order.
- `World::ground_viol(a, b, g, both_formed)` returns one of:
  - `None`: within 0.25 m, or enemies in melee;
  - `Relief { xcross }`: either body is `relief_passing`;
  - `Friend { cls, xcross, ovl90 }`;
  - `Enemy`: formed, out of melee, and the 0.9 boxes intersect.
- `World::relief_passing(i)`: `passing_lines` at the tick's end, or `ph.passing0` at its start.

**Who uses it:**
- `check_invariants` calls both functions. Its own bookkeeping is unchanged: the stuck timer at -0.02 m, and the
  onset causes `initial` and `relief_end`.
- `fid_sample` calls both functions for every pair of ground-holding bodies. `Friend` counts as overlap, and as
  xcross when the lines cross (`crossing`, as `inv`). `Enemy` counts as enemy_in. The checker's onset
  bookkeeping (the initial layout, a relief's tail) needs a history of the pair, which a once-a-minute sample
  does not keep. In the 60 runs both are 0 (initial_ovl 0, no relief_tail).
- The audit already counted ground as `inv` does. Two changes make it agree on the rest:
  - Snapshots now carry `pl` (`relief_passing`), and the audit counts such pairs as `relief`, not overlap.
  - xcross is now by the line (a body faced about is parallel to its line, not across it).

The eval's rout_thru (0.7 boxes) was already the same test as `inv`'s fug_in, and it is unchanged.

### Check that the new count bites

With `occ_k` 0 (beasts not held off their friends), Hydaspes over 2 runs:
- old measure: overlap 0;
- new measure: overlap 88.5 and xcross 32 pair-minutes a run, fidelity 71.8 -> 68.3.

The old score never saw the 73,577 beast pair-ticks that open_order_report.md found.

## 3. A/B (local, one eval at a time, `eval <15 battles> --runs 4`)

| Battle | base 3d509ef | item 1 | items 1+2 | Delta |
|---|---|---|---|---|
| Thermopylae | 78.15 | 78.15 | 79.87 | **+1.72** (physical 81.4 -> 95.6% closeness; overlap 9.0 -> 0 pair-minutes a run) |
| the other 14 | identical | identical | identical | 0.0 |
| **sum** | | **0.0** | | **+1.7** (threshold ±40 at 4 seeds) |

- **Item 1** changes no score at 4 seeds. Its effect is confined to the few bodies above, and none of them moves a
  checkpoint.
- **Item 2 is a measurement change, not a mechanism.** Thermopylae's 9 pair-minutes were "06:11 Tegeans /
  Mantineans; 06:12 Corinthians / Phliasians & Mycenaeans". This is the Peloponnesian contingents relieving one
  another in the pass, and `inv` exempts it as a relief: `exempt.relief` 312 ticks a run, friend_ovl 0. The audit
  counted the same pairs (overlap 0.03 a snapshot), and it now reports them as `relief` 0.03, overlap 0.
- **The beast and loose classes** add nothing at the defaults, because `occ_k` 1 keeps them at 0, as `inv`
  shows.
- **The 0.9 shrink against the 0.25 m allowance** changed no count at the defaults.

## 4. Gate

- **inv**, 15 battles x seeds 1-4, landing binary: cap, disp, leader, friend_ovl, friend_stuck, enemy_in, fug_in
  and initial are all **0**. The exempt counts are as on main: relief 1,248, loose_transit 2,320.
- **Micro tests:** 45 x seeds 1-4 under `inv`: all 0.
- **`cargo test --release`:** passes.
- **Audit:** no measure is worse. drift_idle and idle_off fall only where bodies were mislabelled. In Thermopylae,
  overlap 0.03 moves to relief 0.03.

## 5. What remains

- **The `friendly_overlap` checkpoint** of four micro tests (sim.rs `friendly_overlaps`, every tick) keeps its own
  0.9-shrink close-order test. It is a scenario check with its own `max`, and on the passage-of-lines test it
  must not exempt the relief it is testing. It was left alone, and it is the one remaining separate definition.
- **The eval's overlap sample** has no onset history, so it cannot exempt a pair laid inside each other at t = 0
  or a relief's tail. Both are 0 on the 60 runs. If a scenario ever has them, the eval counts them and `inv`
  does not.
- **The remaining drift_idle** (29 samples, 0.2-0.4 m/s) is bodies pushed or giving way while Idle. That is a
  movement question, not this label.
