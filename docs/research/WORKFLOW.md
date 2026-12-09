# Workflow for engine changes (shared by every session)

Several Claude Code sessions work on this repository in parallel, each on its own machine. Follow this so
their work lands cleanly and stays comparable.

## Goal and principles

- Goal: every one of the 15 training battles at 85 or above on battle fidelity (`battlesim eval`), with the
  outcomes emerging from the engine: scenarios script only what the commanders ordered, never when or how
  events happen.
- Fix root causes with general mechanisms. Every number comes from a source (cite it next to the number, with
  page or section) or is derived by a stated formula. No per-battle fudge factors.
- Never read or tune on `heldout/` (held-out validation battles).

## Making a change

1. Trace first: run the battle, read the trace (`battlesim run --trace`, `BSIM_DEBUG_*` env switches, snapshots)
   until you can name the mechanism that goes wrong and the source that says what should happen.
2. Put the fix behind a new switch in `crates/sim/src/tuning.rs` (or a new level of an existing one), default
   0, with a doc comment: what it does, the source, the traced case. Prefer insert-only edits.
3. Check that at defaults the engine is byte-identical:
   `battlesim eval scenarios/*.json --runs 4 --json` before and after must compare equal (`cmp`).
4. Run `cargo test --release -p battlesim` (the `fmath_guard` test requires the deterministic
   `crate::fmath::DetMath` methods, e.g. `.dhypot`, `.dsin`, never the platform `hypot`/`sin`).
5. Commit to `main` (pull with rebase first), small and often. Commit messages say what changed and the
   measured effect; no model names in commits.

## The adoption gate (to switch a default on)

`scripts/gate/gate.sh OUT TUNE.json` (resumable) runs, against the defaults on the same seeds:
- score: 15 battles x seeds 1-24, paired in chunks of 4. The sum of per-battle changes must stay within ±16;
  the target battle must go up.
- invariants: `battlesim inv`, 15 battles x seeds 1-4: zero runs with violations.
- audits: snapshots with cell outlines (`BSIM_SNAP_OUTLINE=1`; without it the realism audit falls back to
  boxes and reports false overlaps), `scripts/analysis/realism_audit.py --cells` and
  `scripts/analysis/formation_audit.py`: no counter worse beyond its noise (the script prints 2 standard
  errors next to each).

Flip a default only when all of that passes: change the value line in `tuning.rs` alone, with the gate's
numbers in the commit message.

Noise: at 4 seeds one battle moves 3-9 points between equivalent runs (Agincourt and Leuctra flip winners by
seed) and the 15-battle sum about ±15-20. Decide on 24 seeds.

## Writing it up

Every experiment, including the ones that fail, goes into a report under `docs/research/audit/`
(`<topic>_report.md`): question, setup (commit, switches, seeds), the numbers, what they show, next step. Add
the open items to `docs/research/BATTLE_TODO.md`. The README's Status section lists what is on, what is off and
why; update it when a default changes.

## Current state (2026-12-09)

- Defaults: mean battle fidelity 78.6 over 15 x 24 seeds (README table).
- Group 1 of the README's off switches (`post_stay_k` 1, `retire_round_k` 1, `recharge_k` 1, `impact_rel_k` 1,
  `obj_done_k` 6, `sup_mutual_k` 2, `sup_cycle_k` 2, `line_change_k` 1) plus `footing_k` 1 scores +12.5 over
  15 x 24 (mean 79.5), with 0 invariant violations; its audits are in
  `docs/research/audit/combined_switches_report.md`. Measure new switches on top of it as well as on the
  defaults until it is adopted.
