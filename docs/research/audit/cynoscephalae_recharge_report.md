# Cynoscephalae and the pause between infantry charges

The [four-seed log](fidelity_log.md) fell from 78.4 at `89a99a5` to 73.2 at
`08b5798`. Rome still won every replay. The Macedonian right gave way before the
left in every run at the later defaults. In seed 4 the triarii broke a phalanx
body on a fresh charge check two seconds after fighting it hand to hand.
The proposed repair is available at `recharge_k=2`. Level 1 remains the
default pending the flank-lapping check below.

## Switch comparison

The unmodified `492e49d` release executable (SHA-256 prefix `6909a781c7a1`) has
the same engine, CLI and Cynoscephalae scenario as `08b5798`. I ran the following
for `N` from 0 to 3 and averaged the four unrounded fidelity scores.

```sh
BSIM_EVAL_RUNS=1 BSIM_EVAL_INV=1 BSIM_DEBUG_ARMY=cmd BSIM_DEBUG_ROUTLOSS=1 \
  BSIM_TUNE="$overrides" battlesim eval scenarios/cynoscephalae.json \
  --runs 1 --seed0 "$N" --json
```

Start with these overrides. Remove the groups cumulatively as shown in the table.

```json
{"strike_room_k":0,"router_geo_k":1,"sup_pass_k":0,"turn_commit_k":0,"obj_next_k":0,"skirm_retire_k":0,"wedge_depth_k":0,"flee_clear_k":0,"map_edge_k":0}
```

| Overrides removed | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Mean |
|---|---:|---:|---:|---:|---:|
| None | 80.29 | 75.19 | 79.55 | 81.57 | 79.15 |
| `strike_room_k`, `router_geo_k`, `sup_pass_k` | 70.21 | 77.83 | 72.17 | 78.78 | 74.75 |
| Add `turn_commit_k` | 69.96 | 70.70 | 78.50 | 75.19 | 73.59 |
| Remaining five | 70.69 | 79.21 | 70.40 | 72.65 | 73.24 |

All 16 runs passed the physical invariants. The first row is a proxy. It
retains the unconditional rally rejoin and defile fixes in `264d384` and
`f816f53`, and exceeds the recorded baseline by 0.75 points. This battle has no
weather time series and its scenario changed only in two citation notes.
The table measures switch groups on one build. Four seeds cannot establish
the exact share of the historical loss attributable to any single switch.

## What changed

| Seed | Right rout, proxy | Right rout, later defaults | Left rout, later defaults | Macedonian army break, later defaults | Tribune reaches flank or rear, later defaults |
|---|---|---|---|---|---|
| 1 | 10:19 | 09:19 | 09:48 | 09:50 | Never |
| 2 | 09:47 | 09:17 | 09:56 | 10:29 | 11:34 |
| 3 | 10:04 | 09:22 | 09:44 | 09:38 | Never |
| 4 | 10:05 | 09:24 | 09:41 | 09:38 | Never |

Polybius 18.25.2–18.26.4 and Livy 33.9.8 place the tribune behind Philip's
still victorious right after the left broke. That sequence is attested.
The clock times are estimates. The largest average checkpoint changes from
the proxy to the later defaults were `mac_breaks` −2.03, `right_routs` −0.98,
`tribune_rear` −0.85 and `k_tribune_rear` −0.84 points. `right_unhurt`
improved by 0.19.

Seed 4 rules out an early general retreat as the cause of the right's first
failure. At 09:30 men lost or fleeing accounted for 3,835 of the 6,866 units
of military value in `mac_right` (55.9%). The chief's whole division was at 56.8%
against a 51.3% threshold. Neither left auxiliary had entered the tally.
The army broke at 09:38. The right's casualties at 09:30 were only 4.8%.
The rout checkpoint uses the share out of the fighting ranks, which includes
fugitives as well as losses.

## First breaks in seed 4

I also ran the first twenty minutes on the same binary, with the overrides
through `router_geo_k` removed, then at the later defaults.

```sh
BSIM_DEBUG_ARMY=cmd BSIM_DEBUG_CHARGE=1 BSIM_DEBUG_ROUTPASS=1 \
  BSIM_TUNE="$overrides" battlesim run scenarios/cynoscephalae.json \
  --seed 4 --until 08:50 --events --inv --snap /tmp/cynoscephalae.jsonl --snap-every 10
```

At 08:50 the right's lost-or-fleeing value was 79 of 6,866 in the proxy,
76 after strike room and router geometry, 696 after support passage, 889
after turn commitment and 1,307 at the later defaults. This isolates the
first large change in that sample to `sup_pass_k` (`85b3e59`), which lets
an attacking body pass a different command holding its place. It does not
establish a defect in passage. The only unit type here with `strike_w` is
the legionary. Its 1.8 m equals the manipular file width.

At the later defaults three flank checks broke phalanx bodies before
08:50. Each target was steady at the preceding ten-second sample.

| Seconds after 08:30 | Roman body | Right phalanx body | Break probability | Draw |
|---|---|---:|---:|---:|
| 1,154 | Legio II triarii 9 | 4 | 0.36 | 0.23 |
| 1,158 | Legio II hastati 9 | 5 | 0.46 | 0.18 |
| 1,184 | Ala sinistra principes 2 | 11 | 0.42 | 0.32 |

Triarii 9 had already struck phalanx 4 at t = 1,012. They appear in each
other's contact lists at every ten-second sample through t = 1,152.
At that last sample the phalanx had 507 of 512 men, 0.94 morale and 0.87
cohesion. The triarii were in melee with no pending charge. Two seconds
later the engine recorded `broke_before_contact` against that very opponent.

## Candidate repair and regression test

A lull lets infantry recover after stepping apart (Sabin, *JRS* 90, 2000,
pp. 14–16, [research notes](../params/melee_bouts_lulls.md)). The existing
`recharge_k=1` clock uses the initial impact, so it can expire while the
opponents are still fighting. Level 2 updates `impact_t` in
`melee_pair` while the attacking foot continue hand contact with the same
opponent within the existing `bout_lull_s` interval. A standoff, a lull,
flight or fighting a different opponent cannot refresh it. The 90 seconds
come from the existing provisional lull setting. No new parameter was added.

[The regression test](../../../crates/sim/tests/recharge.rs) starts a rush
at t = 2, keeps the fronts together through t = 94, then opens a 3 m gap.
Levels 0 and 1 charge again at t = 96. Level 2 resumes the ordered march
without a fresh charge. A full lull apart or a new opponent still allows
a charge. A separate test checks
standoff and flight. The sustained contact case failed on the original
library and passed with the new timer.

## Why level 2 remains off

The [open-ground lapping test](../../../crates/sim/tests/lap_overlap.rs)
requires the wide block to reach at least half the eligible flanks with
`lap_wheel_k=1`. With the candidate enabled the [fixture](../../../scenarios/tests/lap_open.json)
went from 34/68 to 34/70, below the unchanged 50% minimum. Restoring only
the original impact timestamp after each step in a two-body probe returned
the count to 34/68.

* The first different action is at t = 458. The Gallic warband impacted at
  t = 362 and was still fighting at t = 456, when a lull opened a 3.61 m
  gap. The old clock permitted another charge at 1.56 m/s and impact at
  t = 460. Level 2 followed at 0.87 m/s. The full probe counted 11 impacts
  on the old clock and six on the new one.
* Both runs recorded the same cumulative flank counts through t = 2,340.
  At t = 2,346 the lines stepped apart again. At the final sample, t = 2,400,
  the old warband was firing 4.45 m away. The level 2 warband had walked to
  0.50 m, with both wings at 37.31 degrees. The hoplites were idle in both
  runs. The closer formation added two eligible flanks with neither engaged.

Sampling every two-second tick instead of once a minute reversed the
direction of the measured change. In a diagnostic run calling
`fid_sample()` on the intervening ticks, the engaged share rose from
1,044/2,130 (49.0%) to 1,094/2,178 (50.2%). During a lull `melee_phase`
skips the pair, so its wings lose their `lap_hit` marks. The next step
unwinds the wheel even if the bodies are still alongside one another.
A probe preserving the existing wheel angle only while a contact persisted
in a lull gave 64/68 on both clocks at the original sampling rate.
The probe made no changes to the engine or test. Keep level 1 while the
[lap audit](lap_overlap_report.md) checks whether the same opponent still
occupies the flank during the pause and when the files should withdraw.

The regression proves the individual mechanism. The other two encounters
and the tribune's route still need tracing. Recheck the order of the two
wing routs separately before attributing the full score change to repeat
charges.

## Bounded verification

With the opt-in timer from `42b9bed`, seed 4 ran from 08:30 to 08:50
with `BSIM_TUNE='{"recharge_k":2}'` and `--inv`. All 600 ticks passed
the invariant checks (163,200 displacements checked). The only logged
event naming either member of the original pair was the 08:45 relief
by Legio II triarii 9. The original impact against Right phalanx 4
did not recur in this window, so this run cannot show whether a second
charge check would have occurred after that impact. The regression
test isolates that question. The combined suite passed 107 tests with
one ignored. This short run gives no final battle score.
