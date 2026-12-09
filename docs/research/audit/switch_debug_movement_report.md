# C5: movement, facing and formation switches, debugged (2026-12-09)

Workstream C5 (docs/research/WORKSTREAMS.md). Switches: `frame_k`, `charge_screen_k`, `axis_keep_k`,
`pin_behind_k`, `keep_dress_k`, `keep_arr_k`, `refuge_safe_k`, `cav_overlap_k`, `sq_rect_k`. Rule: WORKFLOW.md
"The adoption rule (changed 2026-12-09)": a switch goes on when it is right (micro test, no bug, inv 0, tests
pass), the score is recorded, not a veto. Smoke check: 15 battles x seeds 1-2, `battlesim inv` 15 x 1-2.

Base for the smoke runs: main 2274a58 (fastrel build, bit-identical to release).

## Micro tests (crates/sim/tests/)

| Switch | Test | On | Off |
|---|---|---|---|
| `axis_keep_k` | axis_keep.rs: hoplite block attacking along axis 0, foe 70 m out at 60 deg drawing off at 2.5 m/s | facing stays within 6 deg of the axis; a foe that stands is still met (60 deg) | wheels 60 deg after it |
| `sq_rect_k` | sq_rect.rs: battalion in square with an 87 x 10 m box (changing formation) | every cell centre inside the box (0.0 m) | cells 36.5 m outside it |
| `cav_overlap_k` | cav_overlap.rs: 80 dragoons on ~40 m vs 40 on ~20 m, head on, 12 seeds | the narrow line gives way 11 of 12 (none the wide) | wide gives way 4, narrow 7 |
| `charge_screen_k` | charge_screen.rs: hoplite block attacking, a friendly block holding between it and the foe | 0 ticks Charging, no overlap | 22 ticks Charging into the friend |
| `frame_k` | frame.rs: body with axis north wheeled to face east, foes 220 m north and 160 m east | front enemy east | front enemy north (on its flank) |

## pin_behind_k: deleted (redundant)

`room_behind`'s test was `behind = (pin_behind_k <= 0 && bend_k <= 0) || {...}`. `bend_k` has been on by
default since its adoption (it pins only by a friend behind, as pin_behind_k), so `pin_behind_k` changed
nothing at defaults: its rule is already the engine's. Deleted; the test now reads `bend_k <= 0 || {...}`.
Byte-identical by construction.

## axis_keep_k

Doc: formed close-order foot attacking does not follow a foe drawn more than 45 deg off its ordered axis
while giving ground (Asclepiodotus 10.1-4, Arrian Tactica 21, Polybius 18.32.3-4). Originating commit c7feaf5.

- Micro test: the switch reads the gap opening (the foe's velocity relative to the attacker's along the line
  between them, > 0.2 m/s). A foe walking off at 0.5 m/s is caught by a charge (closing), so the switch does
  not fire, and that is the doc's own condition ("only a foe giving ground"); at 2.5 m/s it does.
- Cowpens, seeds 1-2 (one.sh): 73.9 -> 73.4 (noise). Realism audit: face3_pct 22.9/28.2 -> 23.3/22.6, face_n
  12.4/9.5 -> 7.2/7.5, holes 0.63/0.41 -> 0.37/0.39. The face3 rise recorded in c7feaf5 (20 -> 25%) is gone on
  today's engine (retire_face_k and nobay_k 2 since, 31f67d2). `howard_contact` comes earlier (median 2792 ->
  1332 s): the British companies no longer wheel after the retiring militia and march on along their axis to
  Howard. That is the mechanism doing what it claims; the old later contact was the companies' chase.
