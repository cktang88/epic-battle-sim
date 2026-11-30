# Perf: ancient-battle regression since 572dd21. Results unchanged.

Main moved on while this work was in progress, so there are two patches:

- **`/tmp/claude-0/perf.diff`**: rebased onto 910cee5, which is main as of the end of the work. It also applies cleanly to the current main, 210fe73, but I have not run the checks there.
- **`/tmp/claude-0/perf_4e6a906.diff`**: the same change against 4e6a906, the HEAD the task was measured on.

Each touches 10 files in `crates/sim/src`, adding about 355 lines and removing 140. Nothing is committed.

Rebasing hit two small conflicts. One was the list of `BSIM_DEBUG_*` names in `dbg_env`, which had grown. The other was the new `deliver_news()` call in `morale_phase`; the per-body snapshot is now taken after that call. On 910cee5 I ran both checks described under Verification, for 41 scenarios × 2 configurations, and every output matched.

## Results (wall time, `run <scn> --seed 1`, `RAYON_NUM_THREADS=1`, best of 3)

| Scenario | 572dd21 (old) | HEAD | patched | speed-up vs HEAD |
|---|---|---|---|---|
| Zama, defaults | 5.44 s | 7.44 s | **4.37 s** | 1.70× |
| Zama, bundle | – | 6.36 s | **4.20 s** | 1.51× |
| Cannae, defaults | 11.16 s | 14.66 s | **6.47 s** (median 7.24) | 2.0–2.3× |
| Cannae, bundle | – | 14.65 s | **6.02 s** | 2.4× |
| Agincourt, defaults | 1.50 s | 2.33 s | **1.05 s** | 2.2× |
| Agincourt, bundle | – | 1.06 s | **0.44 s** | 2.4× |
| `bench --elements 5000`, 1 thread | – | 6.01 s (20.0 ms/tick) | **4.02 s (13.4 ms/tick)** | 1.5× |
| `bench --elements 5000`, 4 threads | – | 6.24 s (20.8 ms/tick) | **4.11 s (13.7 ms/tick)** | 1.5× |

The patched build is faster than the old commit 572dd21 on all three battles.

The same measurement on the rebased patch at 910cee5 (best of 2):

| Scenario | 910cee5 | patched |
|---|---|---|
| Zama, defaults / bundle | 7.86 s / 6.49 s | 4.40 s / 4.08 s |
| Cannae, defaults / bundle | 14.79 s / 13.71 s | 6.64 s / 5.90 s |
| Agincourt, defaults / bundle | 2.30 s / 0.99 s | 1.17 s / 0.43 s |
| `bench --elements 5000`, 1 thread | 6.16 s (20.5 ms/tick) | 3.82 s (12.7 ms/tick) | The host is shared and timings vary by about ±10% from run to run.

Phase times (`BSIM_PROF=1`, seconds, HEAD → patched):

| Phase | Zama | Cannae |
|---|---|---|
| perceive | 1.86 → 1.52 | 5.62 → 2.85 |
| movement_phase | 1.86 → 0.81 | 1.31 → 0.78 |
| morale_phase | 1.59 → 1.38 | 1.95 → 1.68 |
| fire_phase | 0.86 → 0.08 | 1.40 → 0.15 |
| melee_phase | 0.66 → 0.15 | 3.55 → 0.73 |
| update_leaders | 0.22 → 0.12 | 0.38 → 0.19 |

Callgrind instruction counts for Cannae fell from 106.7 G to 49.3 G, and for Zama from 48.1 G to below 38.9 G (that figure was measured partway through the work).

## Where the extra time went

1. **Element boxes rebuilt with sin/cos inside neighbour loops.** `o.obb()` computes sin and cos on every call. It ran over all elements in `overhang_wrap` (67 M box gaps in Cannae), and per neighbour in `separate`, `clear_step`, `turn_clear_at`, `room_behind`, `pressed_from_behind`, `flank_approach`, `line_aspect` and `leader_with`. sincosf alone was about 6% of instructions.
2. **Exact box-gap tests on bodies that are obviously far apart**, in the same loops and in `perceive`: contacts between full surveys, the `exposed` / `screened` / `covered` flank tests, and `friends_k`.
3. **`dbg_env` hashed its key with SipHash on every call.** Some calls sit in per-neighbour loops. This was 2.6% of Zama and 3.6% of Agincourt.
4. **`fire_phase` handed its job to the rayon pool on every tick**, even with `RAYON_NUM_THREADS=1`. The main thread is not a pool worker, so every tick paid a cross-thread wake-up of about 70–100 µs. That was 0.86 s in Zama and 1.4 s in Cannae. It does not affect `eval`, which already runs inside the pool.
5. **Probes evaluated eagerly whose results were then unused**:
   - `room_behind` and `behind_barrier` ran every bout even when `foot && free` was false.
   - `horse_archer_kind` ran for every enemy.
   - In casualties, `leader_with` ran even for dead or fled leaders.
   - The terrain lookup in `surrender_phase` ran even when the hemmed-in test could not apply.
   - `cmd_median` did a full sort.
   - Smoke advection ran on an all-zero grid.

`seen_cache` contention is not a factor: `los_perceive` is 0 by default and in every scenario, so the cache is never used. The `turn_clear` / pivot grid queries were a small cost once their box tests became cheap.

## What changed (all exact)

- **`World::obb_of(j)`** (tactics.rs). It returns the box cached at `rebuild_grid` when the element's (pos, facing, width, depth) bits are unchanged, and otherwise calls `e.obb()`. Because `Obb::new` is a pure function of those inputs, the cached box is identical bit for bit. It is used at every hot site listed in item 1.
- **Conservative box-gap early-outs** in geom.rs: `Obb::surely_clear_of` and `surely_apart_obb`.
  - `gap` is a maximum over four axes, two of which are the first box's own. Along those two axes the other box reaches no further than its half-diagonal. That gives a lower bound on the gap with no trig.
  - The bound is used only to skip a gap call when the gap is certainly above the threshold, with a 0.1 m rounding margin. The actual `gap` calls are unchanged, so every value that is computed is the same.
- **`perceive`**:
  - A packed per-tick copy of the fields the neighbour loop reads first. None of them change during perception.
  - Between full surveys, contacts skip bodies that are surely more than 2.5 m away.
  - On full surveys, an enemy is skipped when a lower bound on its distance proves it cannot change any result: not in contact, no flank threat, out of range, no nearer than the current nearest, no better than the best front score, and no nearer horse threat. This is disabled when `los_perceive` is on, because that cache updates on every pair visited.
  - `fixed`, `exposed` and `screened` are evaluated lazily and short-circuit (all three are pure). The debug path still computes all of them.
  - `exposed` uses the new early-exit `Grid::query_any`.
  - `friends_k` computes each friend's gap only when it is needed.
  - `skirm_vs_formed` (with its `horse_archer_kind` call) is evaluated only when the distance is under 150 m.
  - A per-enemy `from_bearing(facing)` is replaced by the `face` value already computed.
- **`movement`**:
  - `separate` and `clear_step` now apply the cheap same-side, fleeing and passage-of-lines filters before any geometry. Then the early-out, then the cached box.
- **`melee`**:
  - `overhang_wrap` returns before its all-elements loop when the result cannot reach 8 m of overhang or a wrap above 0.05 anyway. The loop stops once both wings are zeroed, and its gap tests use the early-out.
  - `room_behind` and `pressed_from_behind` use `query_any` with cheap filters first, and no `Vec`.
  - The bout's `room_behind` and `behind_barrier` are evaluated lazily.
  - `line_aspect` uses cached boxes and `query_any`.
- **`morale_phase`**: the contagion survey reads a compact per-body copy. Iteration i changes only body i, so its entry is refreshed before the next survey.
- **Smaller changes**:
  - `dbg_env` returns at once when no `BSIM_DEBUG_*` variable is set.
  - `fire_phase` runs serially when the rayon pool has one thread. This is the same order the pool would use.
  - In casualties, the `leader_with` test runs only for leaders still on the field and within 10 m of the body.
  - `cmd_median` uses `select_nth_unstable_by`. It falls back to the old stable sort if any ±0 value is present, because only ±0 could make the two differ.
  - `Env::update` skips advection while the smoke grid is known to be all zeros.
  - Neighbour `Vec`s get a starting capacity.
  - `Obb::gap` is marked `#[inline]`. Rust does not contract or reassociate floating-point operations, so inlining does not change values.

Two changes were tried and dropped because they did not help: splitting the grid's cells by side for the morale survey, and a sqrt-free pre-test in that survey.

## Verification

- **`eval --runs 2`**: run for all 37 scenarios (`scenarios/*.json` and `scenarios/tests/*.json`), with defaults and with the correctness bundle. The timing line is removed before comparing. All 74 outputs are identical to HEAD.
  - One caveat: the CLI prints `winners:` from a `HashMap`, so the key order varies from process to process even for HEAD against itself. That line is compared as a set.
- **`run --seed 3 --events`** (full event log and final state), for the same 37 scenarios × 2 configurations: identical to HEAD, apart from the "in X s" timing.
- `cargo test -p battlesim` passes. `battlesim` builds without the `parallel` feature, and `cargo check -p battlesim-wasm` succeeds.

## Left alone

These remaining costs are inherent: the O(n·k) neighbour loops in `perceive` (the full survey within 700 m) and `morale_phase` (the contagion survey within 350 m every tick), and `physio` `heat_storage`. Making them cheaper would mean changing the order of floating-point sums, or the order in which candidates are visited, which ties and the stable fire-target sort depend on.
