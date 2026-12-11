# Detached bodies (#1) and rallies next to the enemy (#6)

Question: why are formed bodies left more than 1 km from the rest of their command (`detached`,
visual_defects.md #1), and why do fugitives re-form within 150 m of a formed enemy (#6)? Fix both
generally, with a source.

Setup: main at 0a98d03. 15 battles x seeds 1-2, 60 s snapshots with cell outlines, counted with
`realism_audit.py --cells --scen`. Scratch runner: 15 x 2 snapshot runs take about 9 min on 4 cores.

## Counter added: `rally_near`

`realism_audit.py` now counts `rally_near`. A rally is a body that is Routing or Broken in one snapshot
and formed in the next. It counts when it stands within 150 m (gap) of a formed enemy.
`rally_near_pct` is its share of all rallies.

A rally inside the command's or the side's refuge (read from `--scen`) is not counted, because it is
attested. Arrian 5.17.2 has the beaten Indian horse "driven to the elephants, as to a friendly wall,
for refuge", and it rallied there for its second charge (5.17.4). At Marathon the refuge is the ships
(Hdt 6.113). All three Hydaspes cases at seeds 1-2 were rallies inside this refuge.

## #6 Rallies next to the enemy: the fog that never lifted

**Trace** (Austerlitz s1, a debug print at the rally transition in morale.rs):
- 195 of 218 rallies saw no enemy at all (`nearest_enemy = None`). With no enemy perceived, the
  400 m clear-of-the-enemy gate (`rally_clear_m`) passes.
- Example: 3e Ligne 1/3 (Telnitz) rallied at 10:07 (t = 13054). The Novoingermanland Musketeers 2/2
  were charging 67 m off, and a dozen Russian battalions stood within 650 m.
- Its perception range was 30 m. The cause is `data::interp`, which returns 0 past a table's last
  point. That is right for a range table (`p_hit`, `pen_mm`: nothing hits past the last range), but
  wrong for a time series.
- Austerlitz's fog table ends at 3.0 h with 3,000 m. The fog has cleared (fog_note: Stutterheim pp.
  86-87, "the fog having dispersed"). But from 09:30 on, `fog_vis = max(interp, 30) = 30` m for every
  body below 255 m, which is the whole Goldbach valley: Telnitz, Sokolnitz and the Allied columns.
- So the valley fought blind all day. Fugitives saw no enemy and rallied in the middle of it.

**Fix (a bug fix, not a switch):** add `data::interp_hold`, which holds a table's last value past its
end. env.rs reads the weather time series (rain, wind_t, fog) with it. `graze.rs` and `combat.rs`
already held the last value by hand for their descent tables.

**Who moves:**
- Only Austerlitz is affected by the fog.
- Agincourt's and Hydaspes' rain tables end at 0, so they read the same.
- Cannae's wind table ends at 7 h with 10.8 m/s. A day longer than 7 h now keeps that wind instead
  of dropping to calm.

After the fix, Austerlitz s1 has 136 rallies, and 59 of them see no enemy within the 700 m survey.

**Test:** `tests/detached_rally.rs`, `weather_table_holds_its_last_value` and
`fog_lifts_and_stays_lifted`. In the second, a fugitive 300 m from a formed enemy sees it once a fog
table has ended clear. Before the fix it read 30 m and saw nothing.

## #1 Detached: three causes found in the trace

Detached body-snapshots at seed 1 were grouped by body, mode, activity and the command's order
(scratch `det.py`). The worst bodies fall into three classes.

### (a) Rallied foot held for good where a later pursuit ended (fixed)

**Trace:** Pharsalus s1, Centre 1st line 3 (`cae_c1`), with a debug print in `rejoin_order_k`.
1. It routed at t = 3618, rallied, and was released by rally_k at t = 4074 (08:08) under its
   command's Attack order (ready at t = 350).
2. It pursued. At t = 5552 (08:33) the pursuit ended and called `rejoin_order`.
3. rally_k's foot hold (`!mounted && !release && order.ready_t <= rout_t`) applied again, because the
   order was still older than the rout. Mode went to Hold with goal = its own position.
4. The release (`release_rallied`, morale.rs) needs `order_t < rout_t`. But order_t was 4074 from the
   first release, so the hold never lifted.
5. Its command advanced 1.5 km in the next 15 minutes. It stood there, detached (1-3 km), for 245
   snapshots.

**Fix (a bug fix):** the hold applies only to the rally's own rejoin. That is, while no order has
been applied since the rout (`order_t < rout_t`). Once released, a later rejoin (the end of a
pursuit, a recoil, a relief) takes the standing order up again, as rally_k's doc already says ("then
go back under the standing order, as William rallied his men and led them back").

**Test:** `tests/detached_rally.rs`, `rallied_foot_hold_only_until_released`.

### (b) Foot seeking out an elusive named target across the field (open: next item)

**Correction, 2026-12-11 23:34 UTC.** The follow-up below rules out the proposed bit-4
explanation at defaults. The original trace and hypothesis are preserved here.

**Trace:** Pharsalus s1 after fix (a), VII/X 1st line 4 (`cae_r1`), whose command order is Attack on
`pom_light`:
- From 10:00 to 12:00 it marches alone along the eastern map edge, x 4040-4200, after the scattered
  Pompeian archers and slingers. Its goals are off the map, at x 4300-5700.
- Its four mates stand 1.7 km away, at about (2467, 0-600).
- The cause is `order_stick` bit 4 (tactics.rs). Foot ordered against a named command seek out the
  nearest element of that command within 1.5 km of themselves (`ordered_target_el`), unless an enemy
  is upon them.
- The bit-1 test for an "elusive" target (fleeing, or horse that will not stand) is not applied to
  that sought-out element. Light troops who evade are chased by a single cohort indefinitely.

**Source for the fix:** formed foot cannot catch light troops who give way, and do not try for long.
- Thucydides 4.33-34 (Sphacteria): the Lacedaemonians "could not overtake them".
- Xenophon, Anabasis 3.3.7-10: the hoplites' sally could not catch the Persian slingers and archers.
- Caesar BC 3.93 is consistent: the archers and slingers were cut down where the cohorts' charge
  caught them at the horse's flank, not hunted across the plain.

**Proposed (not done):**
- Exclude an elusive element (evading or skirmishing light troops, or horse beyond `order_stick`)
  from the bit-4 seek-out, as bit 1 already does for `tgt`.
- Put it behind a switch, trace Pharsalus and Gaugamela, and run the smoke.

### (c) Horse riding after a far target, and horse held where it rallied (not traced further)

- Gaugamela: Prodromoi 2 and 3 are Attack/Moving 3.3-3.4 km from their command for 80-110 snapshots.
- Hydaspes: Bactrian/Sogdian horse 1 and 3 are Attack, or Hold/Idle, 1.0 km off for 250-300
  snapshots.
- Two candidates:
  - `ordered_target_el` for horse (1.5 km reach), with the named target moving away;
  - `rally_recharge`, which holds rallied horse where it rallied until a fresh order reaches its
    command, however far that is from its command.
- Not traced within this item's budget.
- No case in the worst lists was an attested detachment such as a flank march, so nothing is
  excluded from `detached` yet.

## Numbers (15 battles x seeds 1-2)

| run | detached /snap before | after | detached % before | after | rally_near % before | after |
|---|---|---|---|---|---|---|
| agincourt_1 | 0.2 | 0.2 | 0.55% | 0.55% | 0.0% | 0.0% |
| agincourt_2 | 0.44 | 0 | 1.7% | 0.0% | 0.0% | 2.56% |
| austerlitz_1 | 8.32 | 8.19 | 4.22% | 4.15% | 19.25% | 0.0% |
| austerlitz_2 | 8.69 | 9.19 | 4.35% | 4.8% | 17.7% | 0.0% |
| cannae_1 | 1.94 | 2.14 | 1.91% | 2.19% | 1.32% | 1.43% |
| cannae_2 | 1.15 | 1.28 | 0.97% | 1.07% | 0.0% | 0.0% |
| cowpens_1 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% |
| cowpens_2 | 0.21 | 0.21 | 1.4% | 1.4% | 0.0% | 0.0% |
| cynoscephalae_1 | 2.2 | 0.97 | 1.44% | 0.62% | 0.0% | 0.0% |
| cynoscephalae_2 | 1.38 | 1.29 | 0.98% | 0.93% | 0.0% | 0.0% |
| gaugamela_1 | 2.48 | 2.48 | 7.1% | 7.1% | 0.0% | 0.0% |
| gaugamela_2 | 0.49 | 0.49 | 1.21% | 1.21% | 0.0% | 0.0% |
| hastings_1 | 0.0 | 0.0 | 0.01% | 0.0% | 0.0% | 0.0% |
| hastings_2 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% |
| hydaspes_1 | 2.12 | 3.26 | 7.93% | 12.11% | 8.7% | 0.0% |
| hydaspes_2 | 3.0 | 3.0 | 11.3% | 11.3% | 5.0% | 0.0% |
| leuctra_1 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% |
| leuctra_2 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% |
| marathon_1 | 0 | 0 | 0.0% | 0.0% | -% | -% |
| marathon_2 | 0 | 0 | 0.0% | 0.0% | 0.0% | -% |
| pharsalus_1 | 3.02 | 3.85 | 3.06% | 3.89% | 0.0% | 0.0% |
| pharsalus_2 | 1.84 | 3.24 | 1.62% | 2.84% | 0.0% | 0.0% |
| pydna_1 | 0.52 | 0.52 | 0.24% | 0.24% | 0.0% | 0.0% |
| pydna_2 | 0.99 | 0.99 | 0.48% | 0.48% | 0.0% | 0.0% |
| thermopylae_1 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% |
| thermopylae_2 | 0.05 | 0.05 | 0.22% | 0.22% | 0.0% | 0.0% |
| waterloo_1 | 1.27 | 1.09 | 0.66% | 0.56% | 0.0% | 0.64% |
| waterloo_2 | 1.0 | 0.91 | 0.54% | 0.5% | 0.0% | 0.0% |
| zama_1 | 0.33 | 0.71 | 0.23% | 0.51% | 0.0% | 11.76% |
| zama_2 | 0.51 | 0.51 | 0.38% | 0.38% | 0.0% | 0.0% |
| sum | 42.15 | 44.57 | | | | |

Before: main 0a98d03, the `rally_near` counter without the refuge exclusion. After: this commit. The
"before" Hydaspes rally_near (8.7% and 5.0%) were all refuge rallies, which the counter now excludes.

- **rally_near:**
  - Austerlitz goes from 19.3% and 17.7% to 0 and 0: the fog fix.
  - New single cases: Zama s1 (11.8%, 2 of 17 rallies), Agincourt s2 (2.6%), Cannae s1 (1.4%) and
    Waterloo s1 (0.6%), each 1-2 rallies.
  - The Agincourt, Zama and Waterloo runs follow other trajectories after the rally_k fix, so these
    are new runs rather than regressions of the same event. Not traced: budget.
- **detached** (sum over 30 runs, per snapshot): 43.6 to 46.0.
  - Cynoscephalae s1 2.20 to 0.97 (released foot take the order up again).
  - Pharsalus 3.02 / 1.84 to 3.85 / 3.24, and Hydaspes s1 2.12 to 3.26. Traced in Pharsalus: these
    are class (b). Cohorts that were held for good now go back to the Attack order, and some of them
    seek out the evading `pom_light` across the field. That is the next fix. The rise is the exposed
    mechanism, not the hold fix being wrong.
  - Austerlitz moves by noise: 8.32 / 8.69 to 8.19 / 9.19.

## Gates

- `cargo test --release --no-fail-fast`: 64 passed, 1 failed. The failure is
  `horse_return::recall_comes_on_the_rear`, which fails identically on unmodified main (checked with the
  change stashed).
- `BSIM_EVAL_INV=1 battlesim eval scenarios/*.json --runs 2`: inv 0 violations in all 30 runs.
- Score, information only: mean battle fidelity 76.3% at 2 seeds. No before-run at the same seeds was
  taken (budget). Austerlitz is the battle that moves most: the valley now sees past 30 m after 09:30.

## Next steps

1. (b) above: an elusive named target is not sought out by formed foot. Behind a switch, with a micro
   test of a cohort against evading slingers, then trace Pharsalus.
2. (c) above: trace the Gaugamela Prodromoi and the Hydaspes Bactrian horse.
3. `horse_return.rs recall_comes_on_the_rear` fails on main at 0a98d03, before this change. It is not
   from this item.

## Follow-up on (b), 2026-12-11 23:34 UTC

**Which branch actually runs?** Both `0a98d03` and `492e49d` default to `order_stick = 0`
and `order_stick_mode = 1`. The foot branch of `decide_attack` requires a positive distance,
and bit 4 is clear. Neither Pharsalus nor Hydaspes overrides these settings. An order naming
a command in a snapshot does not establish that a body selected any individual enemy.

**Pharsalus, seed 1.** Ran the saved `492e49d` baseline at defaults with `BSIM_ORDLOG=1`
and `run scenarios/pharsalus.json --seed 1 --snap pharsalus.jsonl --snap-every 60 --until 12:00`.
The 301 snapshots, including the last, yield 835 detached body observations by the
`realism_audit.py` rule. Of these, 270 have a command order naming `pom_light` and 146
have a goal outside the 4200 × 4000 m map. These categories overlap. On this revision,
all 16 detached observations of VII/X 1st line 4 precede the order against `pom_light`.
VII/X 1st line 6 has 46 detached observations under that order, 35 with off-map goals.

The sixth cohort routed at t = 5282 and rallied at t = 9390. The follow-up order reached
`cae_r1` at 9464, went out to the cohorts at 9498 and refreshed at 9588. Distances below
are in metres. The friendly distance uses the audit's width-adjusted separation from the
nearest formed command mate. Enemy gap uses the audit's box gap to a non-fleeing enemy.

| t (s) | State and activity | Position | Goal | Friendly distance | Enemy gap |
|---|---|---|---|---:|---:|
| 9482 | Rallying, idle | 2104,3247 | 2104,3247 | 2139 | 1120 |
| 9542 | Rallying, idle | 2104,3247 | 1140,−566 | 2117 | 1126 |
| 9602 | Shaken, moving | 2110,3232 | 3631,3282 | 2095 | 1104 |
| 10442 | Shaken, moving | 2420,3666 | 2492,4185 | 1997 | 1167 |
| 11342 | Steady, moving | 2338,3991 | 1893,4246 | 1584 | 1707 |

**Mechanism.** The cohort was detached before the new attack. `command.rs` sends an automatic
follow-up without a deployment, so `distribute` uses `DeployKind::Keep`. It turns the bodies'
present offsets from the command centroid onto the attack front. A rally position kilometres
away enters that calculation as a place in the ranks. The first off-map goal appears while
the cohort is idle. At defaults each 90 s refresh repeats the calculation. With no nearby
enemy `decide_attack` marches to the assigned slot.

**Command-phase reproduction.** Two equal cohorts face north at (1420,800) and (1580,920).
Move the second 2400 m south into `Rallying` and issue an automatic attack on slingers at
(1500,400). Calling `execute_orders` alone assigns (1420,−860) and (1580,1660). Both
`keep_arr_k = 0` and `1` give the same first assignment. The 120 m depth difference becomes
2520 m before perception or target selection. Freezing an arrangement at issue can therefore
freeze the error. A repair must distinguish the formation from the rally displacement at
issue and retain its right and depth offsets when the objective moves. Check previous slots
before reusing them since a retarget can also overwrite a fleeing body's slot.

This trace establishes one mechanism. It does not classify every detached observation or
resolve the mounted cases in (c). The older totals cover the full battle on another revision.

**Isolated experiment, 23:36 UTC.** A temporary build saved each body's assigned offset to
the right and forward at issue, before any retarget. If a command of formed foot with no
subcommands received an automatic named follow-up while a cohort was rallying, it used
those offsets for the attack and subsequent refreshes. Re-forming for a second advance
has a precedent in Xenophon, *Anabasis* 1.10.10. Reusing the previous order's exact
geometry is a modelling choice.

All six command-phase tests passed. In the example above the goals became (1420,340)
and (1580,460). After the target moved 600 m east, the cohorts still had 160 m separation
across the new front and 120 m in depth. This held at both levels of `keep_arr_k`. The
other checks covered a retarget during flight, a changed prior deployment, a long march,
an explicit attack and the disabled control.

The experiment was opt-in in the temporary build only. No engine default changed. The
previous order could itself have been issued while scattered. Before adoption, check this
case and trace the candidate through Pharsalus to measure actual rejoining and the
detached count. Battle-wide effects and invariants remain unmeasured for this candidate.

### Follow-up at 23:53 UTC, `rally_k=2`

The saved baseline also shows the previous attack forming up. At t = 422 all eight
`cae_r1` cohorts were steady and idle on y = 2100. At t = 482 they were moving abreast
after the attack issued at t = 442. By t = 9482 one had surrendered and another was
broken. The new assignment needs each surviving cohort's own place in the line.

Level 2 stores the signed offsets on the previous attack order. The objective courier's
`objective_origin` identifies an automatic follow-up under `obj_next_k=1`. An explicit
attack naming the same target stays independent. At distribution, a command of formed
foot with no subcommands can reuse the layout if a cohort is rallying and every current
body has an assigned station. The existing `keep_arr` path carries those stations through
target refreshes. A new deployment replaces them. A Keep order inferred from bodies
that have routed, are rallying or are away fighting or pursuing supplies no trusted
layout. The exact offsets remain a modelling choice.

All nine [command-phase tests](../../../crates/sim/tests/rally_slots.rs) passed in an
isolated build, along with ten existing tests for orders, rally and deployment. The
fixture uses a commander sending an actual follow-up after taking an objective. Level 1
reproduced 2520 m of separation in depth. Level 2 kept 120 m in depth and 160 m across
the front, including after release and a turn toward the moving target. Controls include
a prior retarget during flight, a replacement line, a repulse without a recorded rout,
an absent body, a change to loose order and a long march. **Level 1 remains the default.**
The Pharsalus replay, detached count and invariant checks for level 2 are still open.
