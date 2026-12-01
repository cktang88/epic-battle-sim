# Holes and drift after movement batch 2; the Zama supports; dead fatigue fields

Movement batch 2 (9b097ed) took the friend deadlocks out (invariants 0, overlap and xcross down), but two
realism-audit measures rose: holes 14.5 -> 17.7 and drift 1.91 -> 2.33. The Zama supports also stood "Moving" at
0 m/s. This report traces each one to its cause in crates/sim/src and fixes it there.

All local, because the pod was down. The audit and A/B were run on main 474cc8b (the command set adopted), and the
invariants again after rebasing onto 9593471 (eleph_horse_k).

## Method

- **Audit:** `realism_audit.py` over the 15 battles, 300 s snapshots, sums over battles of the per-battle seed
  mean. I used seeds 1-8, because at 4 seeds the sums move by about ±1.2 (holes), ±0.7 (overlap) and ±0.3 (drift)
  between seed sets (adoption_sweep_report.md; here bm seeds 1-4 against 5-8: holes 18.06 / 16.12, xcross 0.77 /
  1.40).
- **Attribution:** I split unjam_k's three parts with a temporary bitmask (seize, side-step, held_at) over the six
  battles where holes rose. I diffed audit examples pair by pair, traced with temporary debug prints, and took
  20 s snapshots to see what a body did between two 300 s snapshots.
- **Separation:** every `displace` call was logged with its cause and the body's act.

## 1. Holes

**What rose and why.** Without unjam_k, holes are 14.10 and drift 1.82 (seeds 1-4). With it, they are 16.83 and
2.66. The side-step to the right (unjam_k (b)) accounts for most of the holes rise: without it the six battles
went 9.52 -> 6.76. The seize and held_at parts make little difference to holes.

Pair by pair, though, the new holes are not bodies standing apart from a friend. They come from a changed course
of battle that leaves a gap nobody closes:
- Hastings s1-4: Fyrd (western shires) 5 routs off the map at 10:05-10:10. Fyrd 4 then stands 48 m from Fyrd 6
  for the rest of the day: 51/16/65/12 hole-snapshots in seeds 1-4, none without the side-step.
- Gaugamela: the Allied Greek ile 2 / Odrysian horse 1 pair stands at exactly the threshold from the deployment
  on (77 m against 76 m). A 1 m rounding difference flips it into or out of the count for 60 snapshots.
- Pharsalus: lines re-formed after the pursuit at different places.

**Root cause (fixed):** `close_interval` (close_k) closes a gap only when "a body drawn up in it has gone". It
looked for that body in the spatial grid, and the grid holds only bodies on the field (`rebuild_grid`:
`e.active()`). A body that routed off the map, was destroyed, surrendered or marched off was never found, so its
gap stayed open all day. Debug at Hastings s1, Fyrd 4 from t = 5760 s: gap 47.8 m, excess 47.3 m against its 0.5 m
interval, `left = false`.

**Fix, close_fix_k bit 1 (default 1).** The bodies of the side that have left the field (`state.out()` or `left`)
are tested as well as those in the grid. The line still closes on its standard (the median body) to the interval
of its order's slots, at the walk. Sources are those of close_k: Asclepiodotus xii.8, the 1791 Règlement
battalion interval of 8 toises = 15.6 m (drill_manuals_1791_1792.md 2.2), and Dundas 1795, 6-12 paces between
battalions (formations_spacing.md).

**A second close_k fault (close_fix_k bit 2, not adopted).** A body closing its interval had its closing called
off on the next tick, because it was not yet at its goal (the `ok` test requires `pos.dist(goal) < 3`). It
therefore closed in one-tick hops, Idle every other tick: Zama s1, Libyans & Carthaginians W 1, 07:52-07:57, Idle
in every 20 s snapshot while moving 0.3-0.6 m/s. The fix keeps it closing, and Moving, until it is up. At 8 seeds
it leaves holes and overlap no better (below), so it stays off.

**"Drew apart from a friend / halted short of its slot":**
- **Separation:** checked, not the cause; see 2.
- **Held short of its place (held_at):** such a body re-checks every tick and marches on once the friend has
  gone. In 474cc8b it is the side-step, not held_at, that moves holes.

## 2. Drift

**Is `resolve_friend_overlaps` nudging Idle bodies every tick?** No. Separation displacements (cause GiveWay) of
Idle bodies over a whole battle at seed 1:

| | Zama | Waterloo | Hastings | Gaugamela |
|---|---|---|---|---|
| metres | 4.9 | 4.6 | 0.5 | 0 |
| calls | 258 | 78 | 4 | 0 |
| bodies | 7 | 18 | 3 | 0 |

For comparison, Waterloo's Moving bodies make 4,600 m of separation. Separation settles and stops, so drift is not
a side effect of it.

**Does the drift measure count separation steps?** No: 5 m in a battle cannot make 60 m in 5 min. It does count
legitimate *marches*, though. Drift flags a body Idle at two 300 s snapshots that is more than 60 m from where it
was. At 20 s snapshots, the share of base drift events in which the body was Moving (marching, evading, closing)
between the two idle spells is:

| | Zama | Pharsalus | Pydna | Leuctra |
|---|---|---|---|---|
| moved between idle spells | 29 of 38 | 44 of 46 | 12 of 12 | 7 of 8 |

The real idle sliding I found had two engine causes:
- **Idle while still marching:** an Attack-mode body with no enemy in reach was set Idle within 15 m of its goal
  while the march still walked it there. Seed 1: Pydna 1,803 m by Ala dextra principes while Idle; Zama 692 m.
- **Closing in hops:** the close_k fault above.

**Measure, per the brief:** I left `drift` unchanged because it does not count separation steps. I added a second
measure, `drift_idle`, that measures sliding directly:
- the engine adds up each body's metres moved in the ticks it ends Idle (`Element::idle_m`, snapshot key `im`);
- `drift_idle` flags a body that moved more than 0.2 m/s while Idle between two snapshots.

It needs snap files with `im`.

## 3. The Zama supports (sup_hold_k, default 1)

**Root cause.** Principes E 10 at Zama s1, from 09:10 for over two hours: mode Attack, no enemy within its
engagement reach, so the "nobody within reach: resume the advance" branch of `decide_attack` applies. The body is
21 m from its goal with a waypoint 66 m on, through its own hastati. It is set Moving (more than 15 m from its
goal), and the march is stopped at contact (step 0, `blocked_by_friend`). The relief-doctrine station-keeping
(`covering_friend`) applies only when there is a target, so it never stood "in support".

**Fix.** In that branch, a formed body with a formed friend of its side standing across its way (`friend_across_way`:
ahead along the way, footprints overlapping across it; bodies passing lines excepted):
- closes up to its support gap (`sup_gap`, else touching) within the 3 m dressing tolerance (line_dressing.md);
- then stands Idle and does not march (`sup_hold`; the movement phase gives it no destination);
- follows, Moving, as soon as the friend ahead goes on (the friend's speed along the way is 0.1 m/s or more, under
  a tenth of a walk);
- resumes once the way is clear.

Away from friends, the branch now calls the body Moving beyond the march's own 3 m arrival tolerance, not 15 m:
the body is not Idle while it still walks. Sources: Livy 8.8.9-10; Polybius 15.13.7, where the principes "brought
up their ranks to assist" (line_relief.md).

**Result.** Zama, seeds 1-4, 60 s snapshots: the share of non-fleeing body-minutes "Moving" below 0.2 m/s fell
from 15.4% to 1.0% (Principes and Triarii from about 1,500-1,800 each at s1 to under 50).

## 4. Cleanup

I removed `f_walk`, `f_quick` and `f_run` (tuning.rs) and their discarded use in movement.rs
(`let _ = (rate, load, heat, td)`), with the heat factor and `load` that fed only that tuple. constants_audit.md
P-1 is marked done. `f_recover` was already gone.

## Results

**Audit**, 15 battles x seeds 1-8 (120 runs each), main 474cc8b with the `im` key only (bm) against variants:

| variant | overlap | xcross | holes | drift | drift_idle |
|---|---|---|---|---|---|
| main (bm) | 3.27 | 1.08 | 17.09 | 2.44 | 0.58 |
| sup_hold_k only | 3.18 | 0.81 | 16.42 | 3.25 | 0.02 |
| **sup_hold_k + close_fix_k 1 (landed)** | **3.02** | **0.90** | **16.68** | 3.17 | **0.01** |
| sup_hold_k + close_fix_k 2 | 3.50 | 0.94 | 17.36 | 3.02 | 0.01 |
| sup_hold_k + close_fix_k 3 | 3.28 | 0.94 | 17.26 | 3.06 | 0.01 |
| close_fix_k 3, no sup_hold_k | 3.91 | 1.26 | 17.97 | 2.80 | 0.65 |

The landed set against main:
- overlap 3.27 -> 3.02 and xcross 1.08 -> 0.90;
- holes 17.09 -> 16.68: better, but inside seed noise;
- idle sliding (drift_idle) 0.58 -> 0.01;
- the old `drift` measure is **worse**, 2.44 -> 3.17 (seeds 1-4: 2.54 -> 3.06; 5-8: 2.33 -> 3.06).

The old drift rises because supports that stood "Moving" at 0 m/s, which that measure never counts, are now Idle
at their station. When their front line moves on, they follow it (Moving) and halt again (Idle), so a 300 s window
sees Idle -> Idle 60+ m apart. At 20 s these are "moved between idle spells": Pydna s3 8 -> 24, all of them
Nasica's column following its head. That is the relabelling item 3 asks for, not sliding. Measured directly, idle
sliding is gone.

Per battle (8 seeds, holes): Cannae 1.61 -> 0.87, Thermopylae 0.46 -> 0.26, Zama 0.90 -> 0.67, Hydaspes 0.46 ->
0.31; Pharsalus 1.98 -> 2.90 and Cynoscephalae 1.44 -> 1.82, both from different re-formations after the pursuit.

**Invariants:** `battlesim inv`, 15 battles x seeds 1-4, rebased on 9593471: cap 0, leader 0, disp 0, friend_ovl 0,
friend_ovl90 0, friend_stuck 0, friend_xcross 0, enemy_in 0.

**A/B (local, 4 seeds, `battlesim eval --runs 4`, main 474cc8b against the landed set):** real-battle sum **+8.0**
(threshold ±40): neutral, not WORSE. By battle: Leuctra +4.3, Thermopylae +4.2, Cannae +2.4, Austerlitz +2.0;
Zama -4.9, Hydaspes -1.6, Cynoscephalae -1.5.

## Adoption

- **sup_hold_k = 1 and close_fix_k = 1: adopted.** Overlap, xcross, holes and idle sliding are better,
  invariants are 0 and the A/B is neutral. **The gate's "drift" is worse on the old measure.** The evidence above
  is that this measure counts marches between idle spells, and that the rise is the requested relabelling of
  supports at their station. If the old measure is to stay the gate, set `sup_hold_k` to 0. That gives back the
  Zama "Moving" at 0 m/s, 15% of body-minutes.
- **close_fix_k bit 2** (closing not cut into hops): a correct fix, but not adopted. At 8 seeds, holes and overlap
  are worse with it (17.36 / 3.50 against 16.68 / 3.02), so it may be masking something, possibly closing outward
  gaps faster than the outer bodies follow.

## What remains

- **Holes are dominated by outcome and threshold effects.** The Gaugamela pair sits on the 1 m threshold, and some
  lines re-form after a pursuit (Pharsalus). Attack-mode lines do not close their intervals at all (close_k is for
  bodies standing on their order), so a line that loses a body while advancing keeps the gap.
- **The side-step to the right (unjam_k (b)) moves holes** through the course of the battle, not through bodies
  standing apart. Not changed here (movement.rs is the movement agent's area).
- **close_k's standard is the median of the bodies abreast within 600 m.** It shifts as bodies come and go, and a
  command split across that radius does not close as one (Gaugamela, mercenaries against the rear taxis).
- **The `drift` measure:** I propose replacing it with `drift_idle` in the gate. I have not done that here.
