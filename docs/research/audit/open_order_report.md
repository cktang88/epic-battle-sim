# Open-order bodies: occupied ground, intervals and the invariants

Round 2, tag `el_`. Two related problems are covered here. Elephant and chariot bodies stood on their friends for
hours after a fight (Hydaspes, Zama, Cynoscephalae), and neither `battlesim inv` nor the physical-invariants test
counted it. This blocked the Hydaspes one-body-per-beast data (adoption_sweep_report.md 5). The second problem is
false positives in the realism audit: it flagged close-order bodies that only touch (Hastings, Norman infantry 7/8).

## Summary

| Item | Result | Adopted |
|---|---|---|
| Occupied-ground count in `inv`, physical_invariants.rs and the audit | Base on main 1ae33f3: 73,577 friend-overlap pair-ticks over 15 battles x seeds 1-4 that were not counted before (beasts 73,381, loose men 196) | yes (measurement) |
| `occ_k` 1: beasts hold only their own ground against friends; the interval is free ground; crowded loose men step to room | A/B **-10.3 at 8 seeds** (neutral, thr ±28); audit overlap 1.17 -> 0.03 a snapshot, drift_idle level; inv 0 on 60 runs and on the 45 micro tests x 4 seeds | **yes, default 1** |
| Hydaspes one body per beast (85 bodies of 4 men) | +2.3 at 8 seeds over `occ_k` alone (neutral); inv 0; but Hydaspes face3_pct +7 to +29 points in every seed | **no** (masked by face3) |
| Audit rounding (x, y, w, d to 1 m, facing to 1 degree) | False positives confirmed: the same Hastings s4 run had overlap 1.11 a snapshot at 1 m rounding and 0 at 0.1 m. Snapshots now carry 0.1 m and 0.1 degree, and the audit counts overlap as `inv` does | yes |

## 1. Root cause

- **Footprint.** `elephant_line` has file_w 30 m (a plethron a beast, Arrian 5.15.5), and `chariot_line` has
  file_w 6. The engine drew such a body as one solid rectangle: 17 beasts made a 510 m by 8 m box. That box was:
  - not a formed body (`formed_order`: file_w < 2), so `World::displace`/`collide_len`, `resolve_friend_overlaps`,
    `turn_room` and the invariant checker all ignored it;
  - a solid box to a friend's march step only (movement.rs `clear_step`, the `big` kinds rule added for
    `eleph_horse_k`). A friend could not walk through the intervals, which is historically wrong (Zama: Polybius
    15.9.7-10, 15.12.4; Gaugamela: Arrian 3.13.6). A beast that got onto a friend in a push, a turn or a re-dress
    was never separated from it.
- **Turning and re-dressing.** A wide beast line pivots about one end (`loose_turn`). Its check
  (`turn_clear_at`) looked only at enemies. When a beast fell, the line was re-laid on its new width with no
  check at all. Either could put beasts on friends.
- **Loose men.** Skirmish, cav_loose and open_order bodies were not counted, and nothing kept them off their
  friends' ranks.
- **Audit.** Snapshots rounded x, y, w and d to 1 m and facing to 1 degree. Two 4 m deep blocks standing back
  to back could gain 1 m of overlap from rounding. The audit's 0.9 shrink allows 0.4 m. `inv` works on exact
  rectangles with a 0.25 m tolerance.

## 2. The fix and its sources

**Occupied ground** (phys.rs `World::occ`, geom.rs `Occ`). A formation may give `elem_w` x `elem_d`, the ground
one element stands on, one element at the centre of each file_w x rank_d cell. The rest of the cell is interval.
The values and their sources are in docs/research/params/open_order_footprint.md:

| Formation | Element | Cell | Basis |
|---|---|---|---|
| elephant_line | 3 x 6 m | 30 x 8 | beast 5.5-6.4 m long, with tower, crew and the men at its flanks 3 m broad; a plethron apart (Arrian 5.15.5) |
| chariot_line | 3 x 5 m | 6 x 8 | four horses abreast (Curtius 8.14.3-4; Xen. Cyr. 6.1.29-30) at 0.75 m, horse and car 5 m |
| skirmish, open_order | 0.9 x 1.0 m | 3 x 4, 1.5 x 1.2 | three feet a man (Polybius 18.29.2), the close-order rank |
| cav_loose | 1.0 x 3.0 m | 2.5 x 4 | a ridden horse knee to knee (cav_line) |

The separation of two occupied grounds is the gap between their nearest elements. For the "no deeper" tests
of a move or a turn, an overlap counts as minus the summed depth of every element pair (`occ_sep`), so a move that
puts a second beast on a friend counts as deeper. It does not count as level just because the first beast
stands deeper still.

**`occ_k` 1** (tuning.rs), each a mechanism, not a constant:
- **Movement.** An elephant or chariot body is a ground-holder against friends.
  - `solid_for` and `collide_len`: a beast stops at contact with a formed friend or another beast. A formed friend
    stops at a beast, not at the interval.
  - `clear_step`: the march step measures the gap to the beasts.
  - `turn_room` and `beast_turn_block` (`loose_turn`): beasts wheel only where they stand no deeper on friends.
  - `reshape_to`: a line re-dressed after a beast falls takes its new places only where these keep off friends.
  - `on_ground_of`: nothing re-forms on a beast's ground.
- **Separation.** `resolve_friend_overlaps` takes beast pairs too. A beast pair walks out by the shortest way,
  among the two bodies' fronts, depths and the overlap axis, that leads out without going deeper into any other
  friend along the whole way. If it is still wedged, its formed partner closes its files.
- **Interval.** Beasts were driven through the intervals of a line (Polybius 15.12.4; Livy 30.33.1-3), and a
  line opened to let chariots through (Arrian 3.13.6). The interval is free ground both ways.
- **Loose men are not a lattice** (`loose_crowded`). A skirmisher stands on 0.9 x 1.0 m of a 3 x 4 m cell. A loose
  body stands on a close-order friend only when the ground its friends leave it cannot hold its men at their own
  breadth. When that happens it steps to room (`uncrowd`): the shortest way to room that crowds it no more on the
  way, else the step that frees the most ground. It moves at the run, as men getting out of their own ranks' way.
  A loose body is not counted against another open-order body: its men close into intervals three times their
  breadth (Polybius 15.12.4).

**Counting** (`inv`, physical_invariants.rs; independent of `occ_k`). `check_invariants` sweeps every
ground-holding body: formed, beasts, and loose men. It counts friends standing on each other's ground at zero
tolerance beyond the existing 0.25 m:
- close order: as before;
- beasts: element by element;
- loose men: by the crowding rule, with the same 0.25 m allowance as a strip round the footprint.

`friend_cls` splits the count into formed, beast and loose. One documented exception is added,
`loose_transit`. It applies to a crowded loose body that is marching through a close-order friend's line, or that
a close-order friend is moving onto this tick. This is a passage of lines (Polybius 15.9.9, 15.13.1), which the
engine does not draw man by man, so it is counted apart like the relief. In the final sweep it covers about 2,400
pair-ticks over 60 runs. Pairs that are not crowded are `loose_room`: men standing on free ground,
not a violation.

**Audit** (realism_audit.py). The overlap section now counts as `inv` does:
- exact rectangles deeper than 0.25 m;
- beasts by element (sizes read from crates/sim/data);
- loose men by the crowding rule, exempt when either body moved (snapshot key `mv`).

`ovl_beast` and `ovl_loose` split the count. `enemy_in` is counted between close-order bodies (0.9 shrink, as
`inv`). Snapshots carry x, y, w and d to 0.1 m and facing to 0.1 degree.

**Hastings rounding check.** For seed 4 on the same engine, the old audit on 1 m snapshots gave overlap
1.11 a snapshot (128 pair-snapshots, Norman infantry 6/7, Breton archers on Breton infantry). On 0.1 m snapshots
of the same run, both the old 0.9-shrink test and the new count gave 0. The flagged pairs were bodies standing
touching, as the adoption sweep suspected. The audit was wrong, and it now agrees with `inv`.

## 3. A/B (local, 4 shared cores; seeds 1-4 with threshold ±40, extended to 1-8 with ±28)

Each (battle, seed) is one `eval --runs 1`; the measure is the summed real-battle `fidelity` delta. The landing
tree is main 1ae33f3 plus this change. Both arms use the same binary, with `occ_k` 0 for the base.

- **`occ_k` 1, 8 seeds: -10.3** (sd 26.6 a seed, se 9.4), neutral.
  - At 4 seeds it was -19.2, so it was extended.
  - Per seed: -35.7, -51.9, +0.8, +9.9, +8.7, +27.9, -18.3, -23.5.
  - By battle: Hydaspes -6.6, Gaugamela -2.5, Waterloo -1.2, Cynoscephalae -0.5, Cannae -0.2, Zama +0.7.
  - The other nine battles are identical in every seed. The mechanism acts only where beasts are, or where a
    loose body is crowded onto its friends' ranks.
  - Hydaspes is bimodal (it turns on who wins the elephant fight), and most of the sd is there.
- **Hydaspes one-beast data on top of `occ_k` 1, 8 seeds: +2.3** (sd 15.2), neutral, Hydaspes only. Per seed
  +18.7, +27.5, -6.2, +5.5, 0.0, -21.0, -6.3, 0.0.
- **Earlier, on main fd71802 (4 seeds):**
  - `occ_k` 1: -7.3.
  - `occ_k` 1 with the data: -3.0.
  - The data on top of `occ_k` 1: +4.2.

## 4. Audit and invariants

**Audit, paired, 15 battles x seeds 1-4, 300 s snapshots, landing tree, `occ_k` 1 against 0:**
- overlap 1.17 -> 0.03 (-1.14 ± 0.89; ovl_beast 1.14 -> 0.02, xcross 1.06 -> 0.02)
  - The 0.02 left was the audit's own error. Python's round() rounds half to even, so a 267 m chariot line (44.5
    files) got 44 cars, not the engine's 45. Fixed: on those runs the audit now gives 0, as `inv` does.
- drift_idle 0.01 -> 0.01 (level)
- face3_pct 17.33 -> 17.99 (+0.66 ± 0.71)
- idle_off 6.08 -> 6.71 (+0.63 ± 0.37)
- holes 19.80 -> 21.21 (+1.41 ± 1.82)
- rout_thru and drift level

None is worse beyond 2 se.

**With the Hydaspes data:**
- face3_pct +1.06 ± 0.37 and idle_off +0.88 ± 0.35, both beyond 2 se.
- All of it is Hydaspes: face3 +9.2, +8.1, +29.0, +7.0 points over seeds 1-4.
- In seed 3, 140 of the flagged samples are single "Elephant" bodies, mostly Moving. A lone beast faces the way
  it walks, not the nearest free enemy, and 85 bodies now weigh 17 times what 5 did.
- This is the audit gate, so the data is **not adopted**. The change was count 5 men 68 -> count 85 men 4, name
  "Elephant", with the same 2,550 m line.
- It can be adopted once the facing measure treats a single beast as a beast (it is not a formed line) or the
  beasts face the enemy as they come on.

**Invariants, new count (15 battles x seeds 1-4):**
- Base (`occ_k` 0): friend_ovl 73,577 pair-ticks (Hydaspes 71,636, Zama 1,009, Gaugamela 653, Cynoscephalae 169,
  Cannae 110), friend_stuck 69,230. Before this change the checker counted none of these.
- `occ_k` 1: **0 in every category** over 60 runs (cap, disp, leader, friend_ovl, friend_stuck, enemy_in, fug_in,
  initial).
  - Also 0 on the 45 micro tests x seeds 1-4, and 0 with the Hydaspes data.
  - Exempt, counted apart: `loose_transit` about 2,400 pair-ticks; `relief` 1,248, as on main.
  - `loose_room` (men on free ground, not a violation) is reported for information.

## 5. What remains

- **Hydaspes one-beast data**: masked by the face3 measure (section 4).
- **The eval's physical aspect** (fidelity.rs `fid_sample`) still counts only close-order bodies, with the 0.9
  shrink. It was left alone so that the score did not change underneath this A/B. The next step is to count by
  `occ` as `inv` does.
- **Multi-beast bodies are still rigid lines.** Zama's 4-beast and Gaugamela's 15-beast bodies keep one facing
  and re-dress as a whole when a beast falls (now only where there is room). One body per beast, as at
  Cynoscephalae, is the faithful form. Hydaspes, Zama (80 beasts, Polybius 15.11.1) and Gaugamela (15, Arrian
  3.11.6) should follow as scenario data, once the facing measure allows it (section 4).
- **Loose men are counted by area, not by man.** A loose body passing through a line is exempt while it marches
  (`loose_transit`). Its men are not routed through the intervals one by one.
- **Element sizes are partly estimated.** The elephant's 3 m breadth with crew and escort and the chariot's 3 x 5 m
  are Low-Medium confidence (open_order_footprint.md, Unresolved).
- **Noise.** The A/B moves only the elephant, chariot and crowded-skirmisher battles, and Hydaspes is bimodal.
  At 8 seeds the A/B bounds the effect to ±28; sd 26.6 a seed.
