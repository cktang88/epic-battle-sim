# Forward selection of the off switches (2026-12-09): partial screen, stopped

**Question:** which of the README's group 2 and group 4 off switches, added one at a time on top of the new
defaults (group 1 + `footing_k`, flipped on in 70fa4d7), raise the 15-battle score? The plan was to screen
each at 15 battles x seeds 1-4, confirm those above about +8 at 24 seeds, then add them greedily and gate the
final set.

**Status: stopped after 9 of 38 variants.** The coordinator re-aimed this session to the disposition audit,
because `where_points_go.md` puts two thirds of the lost points in disposition and contact, not combat, and
these switches mostly touch combat. No switch reached the +8 screen threshold, so nothing went to the
24-seed confirmation step.

## Setup

- Binary: main at d10f1a1 (before the flip), run with `BSIM_TUNE` = `scripts/gate/candidate_g1ft.json`
  plus the one switch. 70fa4d7 changes only the value lines in `tuning.rs` to that same set, so this base
  is the same engine as the current defaults.
- Screen: `battlesim eval scenarios/*.json --runs 4 --seed0 0` (15 battles x seeds 1-4). Each variant is
  paired with one base run on the same seeds; the base mean is 80.6.
- Run locally on 4 cores, about 7.5 min per variant. No RunPod terminal URL was available.
- Noise: at 4 seeds a single battle moves 3-9 points, and the 15-battle sum moves about ±15-20
  (WORKFLOW.md). Sums inside ±15 are undecided at this depth.

## Screen: change against the base, seeds 1-4

| Battle | Base | `near_level_k` | `klisis_k` | `cav_overlap_k` | `sq_rect_k` | `lat_lean_k` | `router_geo_k` | `lead_size_k` | `reserve_foe_k` | `hold_station_k` |
|---|---|---|---|---|---|---|---|---|---|---|
| Agincourt | 86.2 | +0.0 | +0.0 | +0.0 | +0.0 | -6.0 | -3.5 | +0.1 | +0.0 | +0.0 |
| Austerlitz | 74.4 | +0.0 | +0.0 | +0.9 | +2.0 | +0.2 | +2.4 | -0.7 | +0.0 | +0.0 |
| Cannae | 75.0 | +2.4 | +3.0 | +0.7 | +0.0 | +2.0 | +2.9 | +2.1 | +0.0 | +1.3 |
| Cowpens | 71.6 | +0.0 | +0.0 | +0.8 | +0.0 | +0.0 | +2.8 | +0.0 | +0.0 | +0.0 |
| Cynoscephalae | 79.2 | +0.0 | -9.5 | +0.0 | +0.0 | +0.5 | -3.9 | +0.0 | +0.0 | -1.5 |
| Gaugamela | 81.6 | +0.0 | +0.0 | +0.8 | +0.0 | +1.1 | +1.7 | +0.0 | +0.0 | +0.0 |
| Hastings | 68.5 | +0.0 | +0.0 | +0.0 | +0.0 | -1.5 | -2.7 | -2.3 | +0.0 | -3.1 |
| Hydaspes | 76.9 | +0.0 | +0.0 | -0.1 | +0.0 | -1.1 | +0.4 | -0.1 | +0.0 | +0.0 |
| Leuctra | 84.4 | +0.0 | +0.0 | +0.0 | +0.0 | -3.3 | -12.4 | -0.2 | +0.0 | +0.0 |
| Marathon | 86.6 | +0.0 | +0.0 | +0.0 | +0.0 | +0.2 | -1.4 | +0.0 | +0.0 | +0.0 |
| Pharsalus | 86.8 | +0.0 | -1.9 | +0.0 | +0.0 | -1.0 | -1.3 | +0.0 | +0.0 | -3.3 |
| Pydna | 81.7 | +0.0 | +1.0 | +0.0 | +0.0 | +0.1 | +1.0 | +0.0 | +0.0 | -0.1 |
| Thermopylae | 92.0 | +0.0 | -2.6 | +0.0 | +0.0 | -6.5 | -5.4 | +0.0 | +0.0 | +0.0 |
| Waterloo | 81.6 | +0.0 | +0.0 | -0.6 | -1.5 | +0.1 | +0.2 | -0.7 | +0.0 | +0.0 |
| Zama | 82.0 | +0.0 | -1.7 | -1.6 | +0.0 | -0.6 | -1.1 | -1.3 | +0.0 | +0.1 |
| **Sum** | | **+2.4** | **-11.7** | **+0.9** | **+0.5** | **-15.8** | **-20.3** | **-3.1** | **+0.0** | **-6.6** |

## What it shows

- **None passes the +8 screen.** The best are `near_level_k` (+2.4, Cannae only, the same as its README
  entry) and `cav_overlap_k` (+0.9). Both are inside noise.
- **`reserve_foe_k` changes nothing** on these seeds, as the README says.
- **Clear or likely losses:**
  - `router_geo_k` -20.3 (Leuctra -12.4).
  - `lat_lean_k` -15.8 (Thermopylae -6.5, Agincourt -6.0).
  - `klisis_k` -11.7 (Cynoscephalae -9.5).
- **Cannae rises under almost every switch** (+1 to +3). It is the battle most sensitive to small changes in the
  melee and movement, which fits S4's view that Cannae is limited by the frontal exchange.
- **Ownership:** `near_level_k` and `klisis_k` belong to S4; `router_geo_k`, `lead_size_k` and `hold_station_k`
  belong to S2 (WORKSTREAMS.md). These numbers are for those sessions; no flip is recommended here.

## Not run

The remaining 29 variants were not run: `helpless_geo_k`, `respite_k`, `lull_hold_k`, `safety_k`,
`graze_k`, `break_news_k`, `frame_k`, `charge_screen_k`, `wing_pursuit_k`, `recall_rear_k`, `axis_keep_k`,
`pin_behind_k`, `chief_rally_k`, `face_k`, `second_front_k`, `cleft_k`, `rush_k`, `last_stand_k`,
`keep_dress_k`, `keep_arr_k`, `refuge_safe_k`, `unwilling_stick_k`, `eleph_crew_k`, `depth_phys_k`,
`rev_slope_k`, `prone_k`, `eff_range_k`, and `strike_room_k` at levels 2 and 3. `lat_push_k` was excluded
because it breaks an invariant. To resume, use the same base, add each switch, and run 15 x seeds 1-4.
`last_stand_k` (Thermopylae +5.7 in its own note) is the most promising of the remaining switches.
