# Workflow for engine changes (shared by every session)

Several Claude Code sessions work on this repository in parallel, each on its own machine. Follow this so
their work lands cleanly and stays comparable.

## Who works on what

`docs/research/WORKSTREAMS.md` lists each session's workstream and what it owns. Read it before starting, stay
inside your own area, and put anything you find in another's area under its Handoffs list.

## Goal and principles

- Goal: every one of the 15 training battles at 85 or above on battle fidelity (`battlesim eval`), with the
  outcomes emerging from the engine: scenarios script only what the commanders ordered, never when or how
  events happen.
- Fix root causes with general mechanisms. Every number comes from a source (cite it next to the number, with
  page or section) or is derived by a stated formula. No per-battle fudge factors.
- Silence in the sources is not an order (the user, 2026-12-11). An account that does not mention a unit closing
  or fighting at some moment does not mean it stood still; it may well have fought and the end result is the same.
  Units act on their general doctrine unless an attested order or a physical reason holds them. Scenarios hold a
  unit only where the sources say so, and eval scores attested outcomes, never penalising engagement or movement
  the sources merely do not record.
- Never read or tune on `heldout/` (held-out validation battles).

## Token budget (added 2026-12-11; audit/token_efficiency.md)

The weekly limit was spent in 8 hours on 2026-12-09. About 85% of the cost was re-reading 250-350 k token
contexts on ~3,400 calls, most of them while waiting on runs. Rules:

1. **One item per worker, fresh context.** One switch, fudge or bug per worker, self-contained brief, end when
   pushed. Keep context under ~100 k tokens and calls under ~80 per item.
2. **No polling.**
   - Run a sim in the foreground if it takes minutes; otherwise background it and wait for the completion notice.
   - Never read a running job's partial output.
   - Batch a question's variants into one run.
3. **Match workers to cores.**
   - Keep six agents on distinct items from `WORKSTREAMS.md` when the agent limit and available work permit.
     When an item finishes, record its evidence and assign the highest-priority unowned item.
   - On a shared four-core machine, coordinate one historical simulation at a time. Use the other agents for
     source review, fixtures, trace analysis and review. Batch builds and reuse the binaries across workers.
4. **Cheaper models for mechanical steps:** deleting code, smoke checks, bisects and doc updates.
5. **Status in files, not messages.** Each worker keeps its WORKSTREAMS.md row current. The coordinator reads `git log`
   hourly and relays only what blocks someone.
6. **Measure in batches,** not after every flip.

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

## The adoption rule (changed 2026-12-09 by the user: build it right, accept a temporary fidelity loss)

The fidelity score is no longer the gate. A week of per-switch score gates moved the mean +1.2: correct mechanisms
were held off because they lowered a battle that an existing fudge or compensation had tuned to the old engine.
Now:

**A switch goes on when it is right, not when it scores.** A sourced or derived mechanism is switched on by default
once all of these hold:
1. It does what its doc comment says. Prove this with a micro test (`crates/sim/tests/`) or a trace in the battle
   where it acts.
2. It has no bug. Every battle whose score moves by more than noise (about 3 points at 8 seeds) is traced until
   the change is explained. If it exposes a bug elsewhere, fix that bug (its own switch, or directly). If it
   exposes a fudge, remove the fudge (below). Do not keep a correct mechanism off because it scores worse.
3. Invariants: `battlesim inv` 15 x seeds 1-4, zero violations.
4. `cargo test --release` passes.
5. Audits (`scripts/gate/gate.sh` still runs them, along with the score): a counter that gets worse must be
   explained as correct behaviour or fixed.

Record the score change, all 15 battles at 8+ seeds, in the commit message and the report. It is information,
not a veto.

**Speed (user, 2026-12-09): no giant sims in the loop.** Prove each mechanism with small, fast experiments:
- a micro test in `crates/sim/tests/`, i.e. two bodies, one rule and an assertion, taking seconds;
- or a single-battle trace at 1-2 seeds.

Iterate on those. The full suite is only a smoke check before a flip: 15 battles x 2-4 seeds plus `inv`. Run
24-seed suites rarely, for the record, never as a step you wait on. Flip as soon as the micro test and the smoke
check are clean, and push.

**Mixed effect: check the scope before anything else.** When a mechanism gains a lot in some battles and loses in
others, ask whether it really applies only to some armies. Sourced distinctions that justify a narrower scope:
- era;
- culture or drill (Greek hoplite othismos versus Roman manipular relief, Napoleonic squares);
- troop type, weapon or armour;
- formation (close order versus loose).

If a source draws the line, scope the mechanism by that attribute in the unit or era data. Examples: a `drill`,
`weapon_reach` or `era` field the mechanism reads, set in `crates/sim/data/*.json` with a citation. Never scope by
battle or scenario name, and never with a per-scenario flag. If no source draws the line, the mechanism is general.
Then look for the bug or fudge that makes it lose.

Tweaking is allowed only within the source's range. A parameter may move inside the band its source gives, or be
re-derived with a better formula. It may not be fitted to the score.

**Fudges come out.** Remove the following, even if fidelity drops:
- unsourced multipliers and calibration constants;
- per-battle or per-unit compensations (stats raised or lowered to get an outcome);
- scenario-level timing crutches;
- "era" or "class" factors fitted to scores.

Replace each with a sourced number or a stated derivation, or delete it. Each removal is its own commit, citing
what the factor was compensating for. The inventory is `docs/research/audit/fudge_inventory.md`.

**Superseded or dead switches are deleted** from the code, not kept at 0.

Two mechanisms that model the same thing must not both survive. Pick the sourced one and delete the other (for
example depth_phys_k vs depth_k).

Noise is unchanged: at 4 seeds one battle moves 3-9 points, so describe score effects from 8-24 seeds.

## Writing it up

Every experiment, including the ones that fail, goes into a report under `docs/research/audit/`
(`<topic>_report.md`): question, setup (commit, switches, seeds), the numbers, what they show, next step. Add
the open items to `docs/research/BATTLE_TODO.md`. The README's Status section lists what is on, what is off and
why; update it when a default changes.

## Current state (2026-12-09)

- Defaults since 70fa4d7: group 1 of the README's off switches plus `footing_k` are on. Mean battle fidelity 79.5
  over 15 x 24 seeds (README table). `scripts/gate/candidate_g1ft.json` is now redundant: measure against plain
  defaults.
