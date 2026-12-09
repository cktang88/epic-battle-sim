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
- 15 x 2 (bs on fbe727d): mean 79.91 -> 79.81 (-0.1). Hastings +7.2, Waterloo +2.6, Thermopylae +1.5;
  Leuctra -4.0, Austerlitz -2.2, Cowpens -2.2 (2-seed noise is 3-9 a battle). BSIM_DEBUG_AXISKEEP (added) counts
  the firings: Leuctra s1 0, s2 16 (allied hoplites letting the refused Boeotian wing draw off at 46-93 deg, the
  column letting Lacedaemonian horse go, the Sacred Band letting a mora behind it go); Hastings s2 16
  (Franco-Flemish infantry letting the fyrd go). Leuctra's -4.0 is a trajectory change from a handful of
  decisions, not a pattern.

## keep_arr_k and keep_dress_k: a composition bug

- keep_arr.rs: two hoplite blocks abreast attack a foe 600 m north, deploy keep; the west block is held on its
  start line every tick. The east block's northmost station over 8 min: keep_arr_k 1 y 1200 (the foe's front),
  0 y 992 (200 m past the foe, carried on by the held body's lag at each 90 s retarget). The switch does what
  it claims.
- keep_dress.rs: two blocks with 20 m fronts stand 10 m apart, half in each other's ranks, and are ordered to
  attack, deploy keep. Gap between their stations: keep_dress_k 1 -> 3.2 m (the 3 m dressing tolerance), 0 ->
  -10 m (the pile kept).
- **Bug found:** command.rs distribute ran the dressing only in the `else` branch of `keep_arr_k`, so with
  keep_arr_k on, keep_dress_k never acted (the README's "with keep_arr the pair is hole-neutral" was the
  dressing not running). Fixed directly (both switches were off, so byte-identical at defaults): the dressing
  is a closure used in both branches; under keep_arr_k it runs on the order's issue, where the arrangement is
  fixed, and the stored arrangement takes the dressed across positions. keep_dress.rs checks both: 3.2 m with
  keep_arr_k 0 and 1.

## refuge_safe_k

refuge_safe.rs: a routed block stands in its side's camp (radius 250 m), a formed enemy 300 m off. After 180 s:
refuge_safe_k 1 0 m from where it stood (it stops among its own), 0 122 m (it keeps running from the enemy near
the camp); with the refuge marked `embark` (ships to board, not a camp) the switch changes nothing (122 m).
Scenarios with a non-ship refuge: Hydaspes (the Indian left horse's refuge at its own elephants, Arrian 5.17.2)
and Pharsalus (Labienus' horse, off the map). No battle has a side camp as refuge today, so the switch acts at
Hydaspes only, where Arrian has the horse rally at the elephants (5.17.4).

## Smoke runs (15 battles x seeds 1-2, invariants in the same runs: BSIM_EVAL_INV)

Base: main 3251bed + df236bf (bs_m3; main had moved: era_k removed, near_level_k on). Base mean 78.85, inv 0/30.

## sq_rect_k: flipped on

Micro test sq_rect.rs: cells of a square with an 87 x 10 m box stand 0.0 m outside it (36.5 m at 0). 15 x 2:
78.85 -> 78.45; only Austerlitz (-3.4) and Waterloo (-2.7) change, the two battles with squares (the others
byte-identical). inv 0/30. The handoff from S4 (Waterloo s3 friend overlap with the all-on set) does not occur
with sq_rect_k alone: Waterloo s3 inv 0. Reading the code, the likely mechanism is elsewhere: while a body
changes into square it is still a lattice body (its old formation), so reshape_to checks its growing box
against a lattice friend's box, but the moment it completes it is all-round, the pair becomes `lat_mixed` and
inv measures it by cells; a friend's cells standing outside its box then overlap the new square. Open item
(not reproduced alone): check reshape_to against the friend's cells when the target formation is all-round.
The README's "facing audit at Austerlitz and Waterloo worse" was a comparison of two different mains (d1d5051
note in the originating commit).

## cav_overlap_k: flipped on

Micro test cav_overlap.rs: 80 light dragoons on ~40 m against 40 on ~20 m, head on, 12 seeds: with the switch
the narrow line gives way 11 times (the wide never); without, the wide 4 and the narrow 7 (decided on the 20 m
in contact). 15 x 2: 78.85 -> 79.09 (+0.2): Zama +2.3, Austerlitz +1.5, Cannae +1.1, Hydaspes +0.8, Waterloo
-2.2; the other ten identical, among them Hastings, Agincourt and Cynoscephalae, whose -17.6 in the first gate
chunk was blamed on it (a mounted-against-mounted fight decides cav_decide, which Hastings and Agincourt do not
have, so that chunk read noise). Cowpens is identical at seeds 1-2 today. inv 0/30. Noted, not changed: the
overlap takes the other body's `width` as its front along this body's line, which is right head on and
overstates the overlap for an oblique contact.

## axis_keep_k: smoke exposed a footprint bug elsewhere (reshape_occ_k, landed at 0)

15 x 2 on bs_m3 (base 78.85): 78.51 (-0.3); Leuctra +7.3, Marathon +2.8, Cannae +2.4; Cynoscephalae -6.6,
Thermopylae -3.9, Pydna -3.3 (2-seed noise). inv: 1 run of 30, Gaugamela s1 friend_ovl 11, beast class:
Immortals/Guard 2 onto Indian elephants (15), -2.1 m at t 5680, onset 'reshape'. Traced (`run --trace`): the
Immortals' periodic re-fit of frontage (movement.rs, every 15 ticks: recompute_dims, reshape_to) took them from
109 x 7 m to 80 x 9 m in one tick. reshape_to judged the elephant friend by its box, which spans the intervals
between the beasts; the narrower, deeper box was no deeper in that box but stood on a beast, which is how inv
(and footprint_room since 7008baa) judge a beast body: by `occ`. Not axis_keep_k's doing (it fired at
2140-2200 s, hoplites letting horse archers go, far from there); the switch moved the trajectory onto it.
Fix: `reshape_occ_k` (phys.rs reshape_to): a friendly beast body is judged by its occ. Landed at 0. Gaugamela s1
with axis_keep_k: friend_ovl 11 -> 0 with reshape_occ_k 1.

## keep_arr_k + keep_dress_k smoke (pair)

15 x 2 on bs_m3: 78.85 -> 78.79 (-0.1), inv 0/30. Agincourt +8.6, Leuctra +5.0 (keep_arr_k's old -6.9 there is
gone), Hastings +2.8, Cannae +2.0; Thermopylae -6.8, Cynoscephalae -5.8, Pydna -5.3. Split at Cynoscephalae
(seeds 1-2): base 78.0, keep_arr_k alone 69.7, keep_dress_k alone 81.1. The loss is keep_arr_k's, all in seed
2: the Romans break at 09:48 (base: Macedonians at 10:12). Legio II routs 09:01-09:22 in both (the beaten
Roman left, Polybius 18.24-25), but with keep_arr_k the rout spreads to Ala sinistra, Legio I and Ala dextra
(the tribune's maniples among them), and the Macedonian left's tail never routs (15 rout events in base). The
Roman right's 09:10 attack on mac_left is a 'keep' order on sub-commands (leg1, alaD, elephants, horse) whose
arrangement is now fixed at issue. Not traced further: why the fixed arrangement loses the right wing's
attack. keep_arr_k stays at 0 until that is explained; keep_dress_k gets its own smoke.

## reshape_occ_k smoke (alone, on main f727e53-era build bs_m4, base 78.23, inv 0/30)

78.23 -> 78.30 (+0.1): Hydaspes +2.8, Gaugamela -1.8, the rest identical. inv: Gaugamela s2 fug_in 253 ticks,
one onset 'routed_formed_deep g0in', t 10216: Parthian/Sacian horse archers 2 [Routing, Melee] inside Companion
ile 4 [Attack, Melee]. A routed body held in melee inside the enemy's box for 8 minutes is a rout/melee
disengagement fault (the fugitive neither gets out nor is ridden down), not a footprint one; reshape_occ_k only
moves the trajectory onto it. Handed off (unowned: horse melee and fugitives). reshape_occ_k stays at 0 until
that is fixed, and with it axis_keep_k, whose Gaugamela s1 overlap needs reshape_occ_k.

## Waterloo s3 (coordinator's question)

With sq_rect_k on by default (bs_m4, current main defaults): `battlesim inv waterloo --seed 3` friend_ovl 0;
with lat_push_k 1 on top: 0. On fbe727d with sq_rect_k alone: 0. The S4 case needs the whole all-on set of
combined_switches_report.md and does not occur with sq_rect_k on today's defaults. The suspected mechanism (a
body completing a change into square goes from lattice body to `lat_mixed` in one tick, and its box was checked
against the friend's box, not its cells, while it changed) is written up above as an open item.

## Austerlitz: the French turn on the Allied left (coordinator's item), traced, not fixed

Seed 1, defaults plus the four flips below (bs_m5), snapshots every 300 s (scratchpad aus.py: each brigade's
centroid, goal, acts, states and the commands it is in contact with, 12:30-15:30). `left_wing_routs` fails
(never). What happens:
- The turn orders come at 12:38 (St-Hilaire, wheel on Sokolnitz) and 12:47 (Vandamme, onto the 1st Column at
  Augezd).
- The Allied left is far off by then: the 1st and 3rd Columns, Kienmayer and Langeron's 3rd brigade march on
  south-west to x 2400-3000, y 12600-13700 (13:00-14:30). Only col2_a, col2_b and col3_b fight
  (Legrand at Sokolnitz, Friant's Lochet and Gudin, Thiebault). At 15:00 the columns go to Hold and at 15:30
  Withdraw east (Buxhoeveden's 15:00 retreat) in order: nothing has reached their flank or rear.
- St-Hilaire: Morand's brigade gets an `obj_taken` order at 12:38 itself ("on against Miloradovich's 1st
  brigade", north), the same minute as the division's turn order, and fights kol_a/milo_a on the plateau until
  13:46, when obj_taken sends it on against the 3rd Column's guns; it is at x 4300-5800, y 8900 (east of
  Sokolnitz) to 15:30. Thiebault reaches Sokolnitz (3700-3900, 8800-9100) at 13:30 and fights col3_b, the only
  Allied body it meets. leader_ai's obj_taken does not look at whether the parent has just given a newer order
  that has not reached the brigade (command.rs ~1794): a candidate bug (the brigade is sent elsewhere for a few
  minutes before the division's order arrives).
- Vandamme: Schiner's goal goes south at 13:00 ((6228,9320)) and back to the plateau by 13:30 ((7469,6912)):
  both brigades stay at x 6500-8000, y 6000-7600 in contact with kol_b, milo_a, milo_b and the Russian Guard
  infantry until 15:30. decide_attack keeps a body on the enemy fighting it, which is right; the cause is that
  the 4th Column and the Guard are still in the field at 14:30 (historically beaten by about 11:00-13:00,
  Stutterheim pp. 111-112), so Vandamme is never free to turn.
So the left wing is not reached because (1) the centre fight lasts two hours too long and holds Vandamme, and
(2) the Allied columns march 4-5 km beyond Sokolnitz/Telnitz to the south-west instead of being held in the
villages (Stutterheim p. 117: the 2nd and 3rd Columns surrounded in Sokolnitz). Neither is a movement or
target-choice fault of the turn itself. Next: the 4th Column's endurance on the plateau (melee/morale), and
why col1/col3_a/kien march past Telnitz to y 13700 (their order's objective, or obj_taken sending them on).

## Flipped together: axis_keep_k, reshape_occ_k, charge_screen_k, frame_k (level 2 deleted)

Each smoked alone first (15 x 2, invariants in the same runs):
- charge_screen_k (bs_m3, base 78.85): 78.69 (-0.16); Hastings +9.7, Marathon +3.4, Leuctra +2.2;
  Cynoscephalae -5.7, Thermopylae -4.3, Zama -4.1. inv 0/30: the Cannae s2 movement stall that held it in
  facing_report.md 5b no longer occurs. Micro test charge_screen.rs.
- frame_k 1 (bs_m3): 79.01 (+0.16); Leuctra +10.8, Hydaspes +4.3; Waterloo -5.7, Pydna -4.1, Cowpens -3.3.
  inv 0/30. Micro test frame.rs: at 0 a body wheeled to face east takes the enemy on its flank (on its order's
  axis) for its front enemy while `behind` and the fire arc use its facing; at 1 one frame. Level 2 (the
  command's order facing, facing_report.md 4: -6.7 and more friend overlaps) is the rejected alternative frame
  and is deleted: two frames for one corridor must not both survive. The facing-audit rise recorded in
  tactics_fix_report.md (spread 17.0 -> 18.1) was not re-measured: open.
- axis_keep_k + reshape_occ_k (bs_m4, base 78.23): 77.67 (-0.56); Thermopylae -4.8, Cynoscephalae -3.4,
  Hastings -3.0; Pharsalus +1.9, Cowpens +1.6. inv 0/30 (axis_keep_k alone: the Gaugamela s1 beast overlap,
  fixed by reshape_occ_k; reshape_occ_k alone: Gaugamela s2 fug_in, see below).
- All four on, on main 5201001 (bs_m5): inv 0/30; cargo test passes. Mean 75.93 (main had moved: other
  sessions' flips).

Handed off (unowned, horse/foot melee and fugitives): a routed body held in melee inside a formed enemy's box
('routed_formed_deep g0in'), two repros: Gaugamela s2 with reshape_occ_k alone (Parthian/Sacian horse archers 2
inside Companion ile 4, t 10216, 253 ticks) and Cynoscephalae s1 with keep_dress_k alone (Aetolian foot 4 inside
Right phalanx 7, t 9666, 76 ticks). Neither switch moves fugitives; both only change the trajectory.

## keep_dress_k alone and refuge_safe_k

- keep_dress_k (bs_m4): 78.13 (-0.1), inv 1/30 (the Cynoscephalae s1 fug_in above). Held at 0 until that fault is
  fixed; its micro test passes.
- refuge_safe_k (bs_m3): 79.03 (+0.17), only Hydaspes changes (+2.6; the Indian left horse's refuge at its own
  elephants); inv 0/30.
