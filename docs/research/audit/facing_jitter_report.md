# Facing jitter: bodies swinging back and forth, lines standing in a zigzag (2026-12-11)

User report (web viewer): formed bodies "wiggle left and right rotating"; a line of adjacent
bodies (English archers facing Balearic slingers across a gap) stands as a sawtooth, neighbours
tilted about +/-20-30 deg in alternate directions. Formed troops in line hold one common facing.
The fidelity score did not see it.

## 1. Measures (fidelity.rs `jit_tick`, `jit_sample`; `battlesim eval`, not scored)

Eligible: formed bodies (formed order, not all-round, not artillery) out of hand contact, holding,
firing or marching (`Act::Idle | Moving | Firing`).

- **reversals / body-hr**: per eligible body, a turn reversal is counted when it has swung back
  JIT_REV_DEG = 5 deg from the furthest facing reached in its last turn direction (the tracker
  resets when the body is ineligible). A deliberate wheel is monotonic and counts none.
- **rotation deg / body-min**: |facing change| summed over eligible ticks.
- **line discordance**: once a minute, mean |facing difference| of adjacent eligible bodies of
  one leaf command standing side by side (lateral gap < 40 m, fronts within 30 m; pairs more than
  75 deg apart are not in one line and are skipped), and the share of pairs > 10 deg.

Per battle in the suite table (`FACING JITTER per battle`) and per battle in the text and JSON
(`jitter`). Debug: `BSIM_DEBUG_JIT=1` prints every reversal (time, body, act, mode, facing,
goal facing, axis, order); `BSIM_DEBUG_JIT=big` every tick turn > 30 deg; `BSIM_DEBUG_JIT=<name>`
the turn-hysteresis decisions for that body.

## 2. Causes (1-seed traces, Pharsalus s1: 21,466 reversals in one run)

| share of reversals | act / mode | cause |
|---|---|---|
| 54% | Idle / Hold | `front_threat` ranked threats by `gap - reach`, reach growing with the time to turn *from the current facing*. Of two threats on either side, the one the body faced away from always looked more urgent: goal facing +24/-24 deg on alternate 2 s ticks (Centre 2nd line 10). |
| 29% | Moving / Hold, Withdraw | Station keeping and short moves: a formed body wheeled toward each step's direction, faced about for a step to the rear, then faced about again when stationary: facing 86 / -94 on alternate ticks (3rd line centre 1). |
| 7% | Moving / Attack | `frame_k`: the front-foe corridor measured across the body's *instantaneous* facing. Each tick of a wheel toward foe A moved the corridor onto foe B: march target swapping between two cohorts 80 m apart every tick, facing -3 / -11 (3rd line centre 2). |
| (line zigzag) | Firing / Hold | The stationary branch of movement faced each firing body onto its own target's centre: every body of a line turned to its own nearest foe, so a staggered enemy line produced the sawtooth. |

Switch toggles (1 seed, Pharsalus): frame_k 0, face_k 0 and axis_keep_k 0 each cut the rotation
but not the reversals. front_k 0 made both worse. None of them is the cause alone.

## 3. Fix: `turn_commit_k` (default 1; 0 = old)

A change of front is a drill movement, not a per-tick re-aim. "If once the operation is begun, the
line must be completely formed before any other movement can commence" (Dundas 1788,
drill_manuals_1791_1792.md D4). Wheeling pace 120 steps/min of 30 in (Dundas 1792 [V]; the
engine's `turn_rate` already wheels the outer file at walk x 1.3).

1. **Threats judged from the standing front** (`front_threat`): the turn time is reckoned from
   the axis, not this tick's facing.
2. **Front commitment** (`commit_front`): a holding body that turns to a new front keeps it for
   the wheel's time plus TURN_DRESS_S = 20 s before it may turn again. 20 s is an *estimate*:
   "Halt, Dress" and the dressing on the markers set out on the new direction (Règlement 1791
   art. 619-620, jalonneurs). No timed source was found [U].
3. **Front-foe corridor across the committed front** (`perceive`, frame_k): goal facing, not
   instantaneous facing. The frame micro test (body wheeled east, axis north) still passes: its
   goal facing is east.
4. **Short steps keep the front** (movement): a formed body within STEP_KEEP_M = 10 m of its
   place steps there facing its goal facing (the side and back steps of the drill books), and
   does not wheel or face about.
5. **Line front for fire**: a formed body shooting at a target within its fire arc
   (fire_arc_deg 60) of its goal facing keeps that facing. It turns only to a target outside
   the arc.
6. **Turn hysteresis** (`turn_hysteresis`, end of the movement phase): a formed body out of
   contact, not fleeing, charging, pursuing or evading, may not reverse its last turn (or face
   about again) until TURN_DRESS_S after that turn ended. A counter-turn is undone where the old
   facing's ground is clear of friends and enemies, and the body makes its step with its front
   kept.

## 4. Results (15 battles x seeds 1-2, same main; off = `BSIM_TUNE={"turn_commit_k":0}`)

| | reversals / body-hr | rotation deg / body-min | line discordance deg | pairs > 10 deg | mean score |
|---|---|---|---|---|---|
| off | 26.8 | 70.9 | 5.7 | 17% | 71.42 |
| on | 8.5 | 34.3 | 4.5 | 14% | 71.49 |

Invariants (`BSIM_EVAL_INV=1`, 30 runs): 0 violations, both runs. `cargo test --release` passes.

Per-battle score moves at 2 seeds (off -> on): Agincourt 77.4 -> 68.3, Cynoscephalae 73.2 ->
64.5, Hastings 61.2 -> 56.9, Marathon 80.3 -> 76.1, Austerlitz 57.1 -> 68.1, Leuctra 66.4 ->
72.3, Hydaspes 63.6 -> 68.2. **Not traced** (out of this item's budget). At 2 seeds these are
within the noise the workflow names (about 3 points at 8 seeds, more at 2). An 8-seed run and
traces of Agincourt and Cynoscephalae are the next step under the adoption rule.

Micro test `tests/facing_jitter.rs`: 5 English longbow blocks in line facing 5 Balearic slinger
blocks 140 m off, staggered half a body to the side and +/-25 m in depth, both holding and shooting
for 15 min. On: 0.0 reversals / body-hr, worst adjacent facing difference 0.0 deg. Off: 67.1 and
178.3 deg (the test asserts < 1 and < 5).

## 5. Left (follow-ups)

- **Places beyond the map edge.** A body whose withdraw or hold destination lies off the map
  (Leuctra s1, the Peloponnesian allies at y 2999 bound for y 5398; Pharsalus s1, Centre 2nd
  line 4 bound for y -56) slides along the edge by the obstacle-slide's +/-1.8 rad tries, one way
  then the other, and faces about each time the hysteresis lets it (every ~20 s). Leuctra's
  rotation rose 54 -> 145 deg / body-min (2,473 eligible body-min, a few bodies).
  - Tried: slide the way it already moves. Rotation fell to 71, but it exposed a loose body at
    the map edge turning 128 deg in one tick onto a friend (Cynoscephalae s1 t 8958, Aetolian
    foot 6 / Legio II triarii 3: `loose_turn` checks no friend's ground). Reverted.
  - The fix belongs in the destination: clamp to the map or leave the field. The loose-turn
    friend check is a separate bug.
- **Residual line discordance** (Thermopylae 8-10 deg, 30% of pairs; Hastings 7.5): not traced.
  Likely deep blocks wheeling to flank threats (`klisis_k`, second_front), which is deliberate.
- **Small residual swings in Attack**: about 3 deg every 20-30 s as the lock expires; the
  reversal measure counts them once they pass 5 deg.
