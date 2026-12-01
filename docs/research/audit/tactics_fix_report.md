# Tactics bug fixes (tactics.rs): seven switches, six adopted

Source: the tactics bug hunt (worktree bh_tactics, findings #1-#5, #7, #9). The experimental patches read
env vars (BH_*). Here every fix is a Tuning switch in `crates/sim/src/tuning.rs` with a sourced doc comment.
Code is only in `tactics.rs` and `tuning.rs`.

## Switches

| switch | bug (tactics.md #) | fix |
|---|---|---|
| `los_pick_k` | #1. The fire target was chosen without line of sight, then dropped when LOS < 0.15, with no fallback. Waterloo s1: 35,776 drops, 15,747 of them with visible alternatives. Jerome's battery had no target for 7.8 h. | Candidates are kept in score order. When the best fails LOS, take the next one the body can see that has (flat fire) a clear line of fire. The search starts after the dropped candidate: those ahead of it already failed the line of fire. |
| `pursuit_gate_k` | #2. A pursuit was started under conditions that stopped it on the next tick (fresh enemy within 60/90 m, blown, exhausted). Gaugamela s1: 2,499 stops. Each restart reset `pursue_origin`, so the 500/1,800 m limit never bound. Each disobedient stop cost 0.15 cohesion. | Neither start branch (army pursuit, temptation) begins while `pursuit_halted` holds. A temptation start is also barred while `pursue_spent` is set (the body ran out its limit and is not yet back on station). A pursuer whose quarry is gone takes the next fugitive within 120 m in the same pursuit, measured from the same origin. |
| `limber_fix_k` | #3. A marching battery with a target beyond its fire range was read as halted and unlimbered, then limbered again, in a ~60 s loop. | A Moving battery stays limbered whatever its target. It unlimbers when it halts. |
| `charge_clear_k` | #4. The `e.charge` pointer was cleared only when it pointed at the current target. In FireThenCharge it was never cleared. | Shock and FireThenCharge clear a charge at any body other than the current target. FireThenCharge also clears one whose target is beyond 2 x 1.5 x charge_d. |
| `stall_hold_k` | #5. A stalled shock body without missiles took the Fire style's no-missile case and walked in. | It holds (Idle, facing the enemy) until it steadies. |
| `frame_k` | #7 (confirmed here). `lat_excess` was measured across the order axis while `behind` and the fire arc used facing. | `lat_excess` is measured across the facing. |
| `relief_beaten_k` | #9 (confirmed here). covering_friend held a support behind any formed friend. Relief (command.rs) fires only in melee or a lull, so a front body beaten out of contact was never relieved. | A front body that is Wavering or stalled, out of contact and not in a lull, no longer covers. The support comes up and takes over the fight (Livy 8.8.9, "profligare non possent"). |

### Confirming #7 and #9 (temporary env-gated instrumentation, seed 1, not committed)
- **#7:** perceive cycles with an enemy within 300 m where the two frames pick a different front enemy:
  - Waterloo: 35,686 of 305,570 (12%);
  - Zama: 15,684 of 144,785 (11%);
  - Pharsalus: 8,742 of 115,193 (8%);
  - Austerlitz: 5,643 of 109,889 (5%).

  A different best fire target: Waterloo 9,207 (3%).
- **#9:** decide ticks in which a support held station behind a Wavering or stalled front body of its command
  that was out of contact and not in a lull:
  - Cannae: 29,667, in 102 episodes. 30 of them lasted over 10 min, the longest 58 min (Principes L 12 behind its hastati).
  - Cynoscephalae: 13,813, the longest 53 min.
  - Pydna: 7,104.

## A/B on the pod (4 seeds, main 6ae1d17, threshold 2.5 x 32 / sqrt(n) = 40)

One shared base (tx_los_b4; the duplicate bases were cancelled at the coordinator's request).
"Tests" is the summed micro-test delta, which is outside the verdict.

| variant | real-battle sum | verdict | tests | largest moves |
|---|---|---|---|---|
| los_pick_k | -6.3 | UNCLEAR | 0 | Cowpens -2.8. Bit-identical where nothing is hidden. |
| pursuit_gate_k | **+37.7** | UNCLEAR | -6.2 (triplex_vs_deep_line: one run) | Thermopylae +15.2, Hydaspes +14.4, Gaugamela +8.2, Pharsalus +7.9, Cowpens -4.7 |
| limber_fix_k | +0.1 | UNCLEAR | -28.4 (limber_move) | gunpowder battles only |
| charge_clear_k | +0.9 | UNCLEAR | 0 | Hydaspes -7.5, Thermopylae +6.2 |
| stall_hold_k | +22.8 | UNCLEAR | -7.5 (second_front_phalanx: one run) | Thermopylae +12.1, Leuctra -7.3 |
| frame_k | +1.7 | UNCLEAR | -5.5 (knights_vs_shield_wall) | Thermopylae +10.8, Gaugamela -5.3 |
| relief_beaten_k | -2.3 | UNCLEAR | -6.2 (triplex_vs_deep_line: one run) | Cannae -4.6, Cynoscephalae +2.1 |
| all seven | +27.9 | UNCLEAR | -48.9 | Thermopylae +18.0, Pharsalus +7.8, Agincourt +6.0, Cowpens -6.2 |
| adopted six (all but frame_k) | -9.9 | UNCLEAR | -42.1 | Gaugamela +8.0, Hydaspes -4.4, Leuctra -3.5 |

None is near -40, so none was extended: under the rule "adopt unless WORSE" no extension could change a
decision.

**limber_move -28.4 (masked mechanism, traced).** The old pass relied on the bug.
- Old behaviour: the battery had the distant battalion as its target, so it crawled east unlimbered for 15 min
  (800 -> 837 m by 08:15). It then limbered and arrived at 08:40.
- With the fix: it limbers at once and arrives at 08:25. Its target is in range, so it turns to it (bearing
  -146). At the 08:45 facing check it still faces it, and only later goes back to its ordered front of 180.
- A battery that comes into action against an enemy in range is right. The test's facing checkpoint assumes
  the battery arrives late. The scenario file belongs to the micro-test owners and is left unchanged.

The other test moves are one run of four failing one checkpoint (-5.5 to -7.5).

## Realism audit (`scripts/analysis/realism_audit.py --every=300`, 15 battles)

**Per-switch audit.** Seeds 1-4. Sums over battles of the per-snapshot counts, averaged over seeds.
Percentages and spread are means.

| metric | base | los | pgate | limber | charge | stall | frame | relief | all 7 | set (6) |
|---|---|---|---|---|---|---|---|---|---|---|
| overlap | 17.57 | 17.81 | 17.77 | 18.49 | 18.09 | 17.95 | 17.62 | 17.42 | 19.79 | 21.17 |
| xcross | 1.25 | 1.11 | 1.26 | 1.35 | 1.36 | 1.17 | 1.50 | 1.20 | 2.60 | 3.48 |
| holes | 18.02 | 17.62 | 18.38 | 17.61 | 18.37 | 17.95 | 18.31 | **16.71** | 19.20 | 19.14 |
| spread (deg) | 17.03 | 17.32 | 17.09 | 17.11 | 17.14 | 16.66 | **18.12** | 17.43 | 18.62 | 18.23 |
| face_pct | 23.75 | 23.93 | 22.95 | 23.77 | 24.07 | 23.74 | **24.34** | 23.93 | 23.91 | 23.18 |
| idle_off | 9.52 | 8.54 | 7.19 | 9.12 | 9.60 | 7.77 | 9.71 | 9.82 | 8.20 | 9.10 |
| drift | 2.51 | 2.52 | 2.64 | 2.52 | 2.39 | 2.94 | 2.77 | 2.51 | 2.66 | 2.46 |
| edge | 0.81 | 0.60 | 1.11 | 0.67 | 0.76 | 0.91 | 1.51 | 0.72 | 1.28 | 0.77 |
| rout_thru | 3.27 | 3.20 | 2.85 | 3.30 | 3.37 | 3.44 | 3.10 | 3.26 | 2.92 | 2.81 |
| blob | 5.53 | 6.05 | 6.07 | 6.23 | 5.54 | 6.10 | 5.79 | 4.90 | 6.15 | 5.87 |

**Audit noise.** The same code on seeds 5-8 (base58) gives overlap 17.68, xcross 1.38, holes 17.23,
spread 18.43, drift 2.12 and edge 0.55. Changes of about ±1 in overlap, holes and spread, ±0.4 in drift and
±0.3 in edge are noise. Each single-switch change is inside that band, except frame_k: it is worse on every
facing measure together (spread +1.1, face_pct +0.6, xcross +0.25, edge +0.7, drift +0.26).

**The six together.**

| metric | base 1-4 | set 1-4 | base 5-8 | set 5-8 |
|---|---|---|---|---|
| overlap | 17.57 | 21.17 | 17.68 | **17.10** |
| xcross | 1.25 | 3.48 | 1.38 | **1.12** |
| holes | 18.02 | 19.14 | 17.23 | 20.43 |
| spread | 17.03 | 18.23 | 18.43 | 18.43 |
| face_pct | 23.75 | 23.18 | 23.82 | 23.57 |
| rout_thru | 3.27 | 2.81 | 3.25 | 3.13 |

- **Overlap and xcross on seeds 1-4** come from seed 4 alone: overlap total 28.6 against 16-19 on the other seeds.
  - At Hastings s4, Duke's knights (first echelon) 2 routed in melee at 10:30 and stayed in place, "fleeing"
    without moving, for 25 min. It rallied where it stood and then stood Idle on top of its neighbours until
    12:50.
  - A stuck fugitive and a rallied body that does not rejoin its order are flight, movement and morale
    mechanisms outside tactics.rs. Base Hastings s4 shows the same thing (overlap 2.21, xcross 1.39).
  - On seeds 5-8 the set is better on both measures.
- **Holes are up on both seed sets.** At Cynoscephalae this comes from pursuit_gate_k (2.38 -> 3.66 alone).
  - The extra holes are triarii and alae that pursued and re-formed at their order's slot spacing: even rows,
    Idle and Steady, 26-30 m apart (Legio I triarii 3-8 at 11:30).
  - The metric's reference is the deployment interval. It reads a re-formed line at slot spacing as holed. This
    is not a ragged line, and pursuit_gate_k is kept.
  - The slot spacing of small bodies under rejoin_order (command.rs) is left to its owners.

## Rebased check on main cfec13b (displace(), new scoring)
Main moved on during the A/B: the central displace() path and the new physical and contact scoring. After
the rebase, the six adopted switches were checked again as one block: six at 0 against the new defaults.

**Pod, 4 seeds.** Real-battle sum **+7.9**, UNCLEAR (threshold 40).
- Thermopylae +5.3, Hastings +4.3, Cannae +2.1.
- Cowpens -3.6, Hydaspes -3.2, Marathon -2.2.
- Tests -14.5: limber_move -14.2 (traced above), interp_reserve_behind -2.1.

**Realism audit, seeds 1-4, 15 battles.** Before (six off) -> after (defaults).

| metric | before | after |
|---|---|---|
| overlap | 6.27 | 6.37 |
| xcross | 1.01 | 1.21 |
| holes | 17.25 | 18.40 |
| spread | 17.39 | 17.15 |
| face_pct | 24.37 | 24.26 |
| face2_pct | 30.20 | 30.04 |
| idle_off | 7.39 | 8.69 |
| drift | 2.64 | 2.39 |
| rout_thru | 2.98 | 2.79 |
| edge | 0.74 | 1.08 |
| blob | 5.08 | 5.97 |
| shape | 9.76 | 9.45 |

- The directions are mixed, and every change is inside the seed-noise band measured above. The exception is
  holes, which rises by the same amount as on the old main, from the same cause (re-formed triarii at slot
  spacing).
- The new displace() already holds friendly overlap at 6.3 per snapshot, and the switches leave it there.
- No metric shows a consistent worsening that traces to a tactics mechanism, so the six are adopted.

## Decision
| switch | A/B (4 seeds) | audit | adopted |
|---|---|---|---|
| los_pick_k | -6.3 UNCLEAR | neutral | **yes** |
| pursuit_gate_k | +37.7 UNCLEAR | neutral. Holes up at Cynoscephalae from re-formed triarii (metric artefact, above). idle_off and rout_thru better. | **yes** |
| limber_fix_k | +0.1 UNCLEAR | neutral | **yes** (limber_move drop traced above) |
| charge_clear_k | +0.9 UNCLEAR | neutral | **yes** |
| stall_hold_k | +22.8 UNCLEAR | neutral, idle_off better | **yes** |
| frame_k | +1.7 UNCLEAR | **worse** on the facing measures | **no** (default 0) |
| relief_beaten_k | -2.3 UNCLEAR | holes better (18.0 -> 16.7) | **yes** |

**frame_k, not adopted.** The mixed frames are a real inconsistency. But measuring the corridor across the
body's own front makes the facing audit worse. The likely cause: a body that picks its foe in its present front
keeps a stale front. The right frame is probably the command's front (the "command-level change of front" in
the README's Status), not either body frame. This is recorded as open.

**Left for other owners.**
- Relief by passage of lines (command.rs relieve_lines) still needs melee or a lull for the beaten body to pass
  back. relief_beaten_k only brings the support up.
- Fugitives stuck in place (Hastings s4).
- tests/limber_move facing checkpoint timing.
