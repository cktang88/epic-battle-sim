# Fugitives through formed enemy bodies (`rout_thru`): root cause and `fug_solid_k`

**Summary.**
- **Problem.** The eval's physical aspect counted `rout_thru`, fugitives inside a formed enemy body with both
  footprints shrunk to 0.7, in body-minutes. On main it was 815 body-minutes in total over 15 battles x 4 seeds,
  including Austerlitz 236, Gaugamela 119 and Waterloo 85. `battlesim inv` read 0 because it did not check
  fugitives at all.
- **Cause.** Four exemptions in the displacement and footprint code, listed in section 1. Fugitives did not
  spawn or flee into enemy ground: `displace()` already stopped a fugitive's own step at a formed enemy.
- **Fix.** `fug_solid_k` (tuning.rs, default 2). A fugitive crowd is solid to a formed enemy body, and the
  formed enemy body is solid to the crowd, for every change of footprint: a step, a push, a turn, a change of
  formation and an arrival. At level 2, bodies not in close order are solid to formed enemy bodies in the same
  way: skirmishers, open-order horse, elephants and batteries.
- **Invariant.** `battlesim inv` and `tests/physical_invariants.rs` count `fug_in`: fugitives inside a formed
  enemy body, the eval's measure checked every tick, at zero tolerance. `fug_onset` says what put each one
  there. No exemptions.
- **Result.** Measured on main adf0b04, 15 battles:
  - **Eval `rout_thru`:** 804 body-minutes to 0, at 8 seeds.
  - **`inv`:** 0 in every category, `fug_in` included, at seeds 1-4.
  - **Local A/B:** +15.2 at 8 seeds, which is neutral (threshold 28). Physical +26.8 points; the other aspects
    together -11.6, within noise.
  - **Realism audit:** level, at 8 seeds. `drift_idle` +0.00 +- 0.01; `rout_thru` -2.03.
  - **Adopted.**

## 1. Root cause

Instrument: `fug_in` with an onset cause per (fugitive, body) pair. Each onset is attributed to the fugitive's
moves (`fug:`), the formed body's moves (`frm:`), a rout while touching (`routed`), a turn, or a footprint
that grew. The table gives fugitive-ticks by onset cause, at seed 1 on main (`fug_solid_k` 0):

| Battle | fug_in | Main onset causes (ticks) |
|---|---|---|
| Austerlitz | 6156 | routed + fugitive turned 3783; fugitive turned 926; fugitive turned + formed body marched 1223 |
| Gaugamela | 3872 | fugitive turned + formed body marched and turned 2553; routed + turned 758; turned 531 |
| Hastings | 802 | formed body marched 416; both marched + fugitive turned 166; routed 106; turned 89 |
| Pydna | 1356 | fugitive turned + formed body marched 530; formed body marched 507; both 293 |

The four exemptions:
1. **A fugitive's footprint swung round freely** (movement.rs, the fleeing branch: "individuals simply turn and
   go"). It rotated about its centre at 1.2 rad/s.
   - `turn_clear` acts only on bodies with file intervals of 2 m or more, and `friend_turn_clear` returned
     true for fugitives.
   - A line 200 m wide that broke in contact and turned to flee swung each half-front 100 m through the
     intermediate angles, into the enemy before it.
   - No displacement was made, so `displace()` never saw it. This is the onset recorded as `routed` (the rout
     tick) and `fug:turn`.
2. **Formed bodies walked through fugitives.**
   - `collide_len` treated only formed bodies as obstacles (`!formed_body(j) => continue`).
   - The march step's `clear_step` skipped them on purpose ("pursue through routers").
   - The result: pursuers, advancing lines and melee pushes went over fugitive crowds (`frm:march`, `frm:push`).
3. **A fugitive crowd's footprint grew** (`reshape_to` with `formed_as` false is unchecked) into the enemy
   (`fug:grow`).
4. **Bodies not in close order overlapped formed enemies.** Both sides were unchecked: `collide_len` returned
   early for loose bodies and ignored them as obstacles. Turns and footprint growth were unchecked as well.
   When such a body routed where it stood (Austerlitz Jäger and Russian batteries, Zama and Hydaspes
   elephants), it was a fugitive inside the enemy from its first tick. These are the `routed_loose` onsets that
   remained after level 1: 264 fugitive-ticks over 15 battles x seeds 1-4.

`enemy_in` in `inv` checks formed-against-formed pairs only, so none of this was counted. The realism audit
counted it (`rout_thru` 2.27 per battle-run).

## 2. Mechanism (`fug_solid_k`)

Men cannot pass through a body of men standing in its ranks. A crowd of fugitives that meets a formed enemy
does one of three things:
- **It goes round.** This already existed: `flee_round_k`, a fugitive held up tries the oblique ways round.
- **It is held against the enemy and cut down at contact.** This already existed as `pursuit_hit`, for any pair
  within the 2.5 m contact gap.
- **It surrenders.** This already existed in morale.rs (blocked, hemmed, caught).

Sources:
- Polybius 3.116.9-11, Cannae: the closing circle, the Romans killed where they stood.
- Xenophon, Hellenica 4.4.11-12, the Long Walls of Corinth: the Argive fugitives jammed against the wall
  were cut down and fell in heaps.

The model already had all three outcomes. What was missing was the solidity that forces them, so the switch adds
no new rate or constant.

- **`World::solid_for(i, j)`** (phys.rs) is the one rule used by every footprint check: `collide_len`
  (`displace`), `turn_room`, `footprint_room`, `reshape_to` and `arrival_clear`.
  - A formed body is solid as before.
  - At level 1 or more, an enemy fugitive crowd is solid to a formed body. The formed body stops at contact
    and its men cut the fugitives down there.
  - At level 2, an enemy body not in close order is solid to a formed body, and a formed enemy body is solid to
    it. The march step already halted at contact with such a body (`clear_step`); now pushes, turns and
    footprint growth do too.
  - A line storming guns comes up to them and fights the gunners there. It walks onto the ground once they
    have fled or been taken.
- **`World::fugitive_turn`** (movement.rs):
  - A broken body's men turn each on his own ground. A turn of more than a right angle is an about-face where
    they stand: the same rectangle, so nothing sweeps.
  - The crowd's ground swings round further only where it enters no formed enemy (`turn_room`). Otherwise
    the men run as they stand, and the crowd's rectangle does not turn. Its step direction does not depend on
    its facing.
- **Turns of loose bodies** (`loose_room`): at level 2, a loose body's turn also respects `turn_room` against
  formed enemies. The `loose_turn_clear` sweep test allows a creep of 1 m per tick.
- **Footprint growth.** A fugitive crowd or a loose body grows only where it enters no formed enemy
  (`reshape_to`: pushed clear at its pace first, else the change waits).

## 3. Invariant

- **`InvLog::fug_in`** (phys.rs `check_invariants`, step 4) counts, every tick, every fugitive whose footprint,
  shrunk to 0.7, intersects a formed enemy's footprint shrunk the same way. This is the eval's `rout_thru` test
  in `fid_sample`, run every tick instead of once a minute.
- It is part of `violations()`, so `tests/physical_invariants.rs` fails on it. The test prints `fug_in` per run
  and in total.
- `fug_onset` and `fug_ticks` give the onset cause.
- **Exemptions: none.**
  - Arrival and leaving the map do not produce one: a body that is not present is not checked.
  - A body routing while touching is held to the rule like any other. Its turn is the about-face, which
    sweeps nothing.

## 4. Results

Local, on the rebased tree (main adf0b04). Base: `{"fug_solid_k":0}`. Variant: the defaults
(`fug_solid_k` 2). Eval at 15 battles x seeds 1-8, one run per (battle, seed). Audit at seeds 1-8 with 300 s
snapshots. `inv` at seeds 1-4. The pod was down.

- **A/B.** Summed real-battle delta +15.2 at 8 seeds, sd 27.0 per seed, se 9.6. Threshold +-28, so neutral.
  - Per seed: +19.3, +10.8, +4.7, -4.4, -33.7, +43.1, +34.5, +47.4.
  - At 4 seeds the A/B was close (+26.8 before the rebase, threshold 40), so it was extended to 8 seeds.
  - By battle: Pharsalus +8.6, Hydaspes +4.1, Cynoscephalae +3.4, Austerlitz +2.4, Thermopylae +2.0;
    Leuctra -5.4, Cannae -2.0, Gaugamela -0.9, Marathon -0.8. The rest are within +-1.
  - By aspect, in points gained over the suite:

    | Aspect | Points |
    |---|---|
    | physical | +26.8 |
    | objective | +0.3 |
    | event | -0.7 |
    | contact | -1.4 |
    | leaders | -2.8 |
    | disposition | -3.2 |
    | losses | -3.9 |

    The non-physical loss is within the seed noise. Its biggest parts are in Leuctra (objective -2.8 and
    losses -2.8: the Boeotian win and Cleombrotus' fall in fewer seeds) and Cannae (losses -1.9,
    `paullus_killed` -1.0).
- **Eval `rout_thru`** (body-minutes per run, base to variant):

  | Battle | Base | Variant |
  |---|---|---|
  | Austerlitz | 233.0 | 0 |
  | Gaugamela | 107.6 | 0 |
  | Waterloo | 84.5 | 0 |
  | Hydaspes | 69.4 | 0 |
  | Cannae | 56.4 | 0 |
  | Cynoscephalae | 48.6 | 0 |
  | Hastings | 42.6 | 0 |
  | Pydna | 37.9 | 0 |
  | Pharsalus | 36.1 | 0 |
  | Zama | 31.9 | 0 |
  | Marathon | 20.6 | 0 |
  | Leuctra | 11.5 | 0 |
  | Thermopylae | 10.1 | 0 |
  | Agincourt | 8.5 | 0 |
  | Cowpens | 5.6 | 0 |
  | **Total** | **804** | **0** |

  This was 26.6 fidelity points lost per suite.
- **Audit.** Paired, mean +- se over 8 seeds; base to variant:

  | Measure | Base | Variant | Paired difference |
  |---|---|---|---|
  | drift_idle | 0.03 | 0.03 | +0.00 +- 0.01 |
  | rout_thru | 2.10 | 0.07 | -2.03 +- 0.07 |
  | overlap | 2.72 | 3.00 | +0.28 +- 0.29 |
  | xcross | 0.65 | 0.95 | +0.30 +- 0.36 |
  | face3_pct | 16.62 | 16.91 | +0.29 +- 0.64 |
  | holes | 16.54 | 16.44 | -0.10 +- 0.85 |
  | idle_off | 7.61 | 6.52 | -1.09 +- 0.77 |
  | drift (old) | 3.40 | 3.10 | -0.30 +- 0.07 |

  No measure is worse beyond 2 se.
  - The audit's `rout_thru` (0.07) is read from 300 s snapshots, and it is not the engine's test. Its
    `formed()` takes as formed any body whose formation is not in its short LOOSE list, so elephant lines and
    open-order horse count as formed. The engine's `formed_body` requires close order.
  - In the first A/B, before the rebase (4 audit seeds), `idle_off` read +3.10 +- 1.02. The cases traced were
    Zama s1, where Principes stood facing the enemy behind them, and Cannae s2, a horse body whose wheel was
    blocked by a formed friend at 1.6 m (`turn_room`, existing behaviour). No Idle formed body's turn was
    blocked by a fugitive or loose enemy body (zero hits on Zama s1, Cannae s2, Hastings s1 and Gaugamela
    s2). At 8 seeds on the rebased tree `idle_off` is -1.09 +- 0.77, so the earlier reading was trajectory
    noise.
- **Invariants.**
  - 15 battles x seeds 1-4 at the defaults: 0 in every category. `fug_in` is 0, as are the displacement cap,
    leaders, friend overlap, stuck friends and `enemy_in`.
  - Before the fix, at seed 1: Austerlitz 6156, Gaugamela 3872, Pydna 1356 and Hastings 802 fugitive-ticks.
  - Level 1 alone left 264 fugitive-ticks over the 60 runs, all of them `routed_loose` (section 1, item 4).
    Level 2 takes them to 0.
  - Rebased again onto main 65dd5d6 (the leader set, `ground_dress_k`): `inv` is 0 in every category on 15
    battles x seeds 1-4.
  - The full `physical_invariants` test (micro tests and the command-fix set too) passes on adf0b04: 300 runs, all counts 0, `fug_in` 0.

## 5. What remains

- **Losses in Leuctra and Cannae** are slightly down (-2.8 and -1.9 points, within noise). A possible masked
  mechanism:
  - A pursuer that used to ride through a fugitive crowd now stops at its back and kills at contact. The
    `pursuit_hit` rate is per pair in contact.
  - The pursuer no longer reaches the other fugitives it was passing over. A crowd's mass and the share of
    its men within a pursuer's reach are not modelled; that is a pursuit question for combat.rs.
- **Loose bodies against loose enemies, and loose bodies against batteries,** still pass through each other.
  Their men filter through. No invariant counts that, and level 2 only makes formed bodies solid to them and
  them to formed bodies.
- The audit script's `rout_thru` (0.07, against 2.10) is not an engine count. Its `formed()` is wider than
  `formed_body` (elephant lines, open-order horse), and loose-against-loose pass-through is still allowed.
  Aligning the script with `formed_body` is a scripts task.
