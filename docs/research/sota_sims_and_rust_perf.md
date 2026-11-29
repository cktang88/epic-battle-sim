# State of the Art: Battle Simulations and Rust/WASM Simulation Performance

Research note for the historical battle simulation engine (Rust, native + WASM, PixiJS viewer).

Confidence legend: **[V]** verified in this research session via a search or fetch result. **[R]** from recall, not re-checked; verify before relying on specifics. Several sources returned only tables of contents or forum snippets, so most mechanical detail is [R].

---

## Part A: Battle simulations by period

### Ancient and medieval

**Field of Glory II (Byzantine/Slitherine)** [V for structure]
- Cohesion (morale) is an explicit subsystem: cohesion states, cohesion tests, rallying, and autobreak. Source: the FOG II manual TOC, https://www.scribd.com/document/704633493/FOG2-manual-EBOOK (unofficial copy).
- Close combat is resolved through combat strength, "points of advantage" (flank/rear/terrain/formation bonuses), and combat results. Points of advantage are the mechanic to copy: they convert geometry into discrete modifiers instead of a continuous formula.
- Forum discussion confirms that disorder directly changes win/draw/loss probabilities in melee, and that a melee-casualty morale modifier is applied per turn (e.g. "Significant melee casualties received this turn: -1"). https://forum.slitherine.com/viewtopic.php?p=854707
- Model: discrete turn-based, combat-factor tables with dice. Scale: units of a few hundred men; representation is abstract.

**DBA / DBM / Impetus / Black Powder (tabletop rules)** [R]
- DBA: each element has a combat factor (e.g. 4 for heavy knights, 1 for light troops); a combat is resolved by summing factors with modifiers and a dice roll, and the loser's element is "destroyed" or pushed back. Simple and table-driven.
- Black Powder and Impetus: dice pools, per-unit morale/"break" tests, and command-pip or activation systems that gate which units act per turn.
- Mechanic to copy: the **combat factor plus modifier list** (a fixed table of named modifiers) is easy to tune and easy to explain to players.

**Mount & Blade: Bannerlord battles** [R]
- Agent-based real-time battles with formation AI and morale-driven routing of whole troop groups. Per-agent stats are simple; the emergent behavior comes from formation and morale cascades. Scale is hundreds per side.

**Total War (Rome, Medieval II, Napoleon) critiques** [R]
- Widely criticized for morale and routing cascades: one unit breaking causes neighbors to break, and flanking reliably produces rout chains that are faster than historical. Lesson: any morale contagion term needs a cap and a cohesion/leader check, or the battle collapses in a scripted way.
- Pathfinding and formation fidelity are the usual complaints; the 3D simulation is continuous but the decision layer is simple.

**Ultimate Epic Battle Simulator 2 (UEBS2)** [R]
- Scale technique: thousands of agents with cheap per-agent AI and aggressive LOD (distant units are simplified or not individually animated). Good reference for "how many agents can a simple AI handle," though its combat realism is low and it should not be copied for resolution rules.

### Early modern (Napoleonic) and ACW

**Pike & Shot (Byzantine/Slitherine)** [R]
- Turn-based with per-unit morale and "fire/shock" phases; pike blocks and musket lines are modeled with formation-specific combat values. Useful reference for how formation *type* changes the combat table, not just the unit's stats.

**Lost Battles (Napoleonic-era sim)** [R, low confidence]
- Hex-free, map-based with a strong emphasis on order sequence and command timing. I did not verify its specific resolution rules in this session; treat as a candidate to check directly before citing.

**Scourge of War (Gettysburg, Waterloo; Gary Grigsby-era design lineage)** [R]
- Continuous-time or fine-grained turns with explicit fatigue, ammunition, and morale states per unit, and a detailed command hierarchy. Known for accurate line-of-sight and firepower falloff. Mechanic to copy: **fire effect as a function of range and formation, with fatigue reducing effective firepower over time**.

**HPS Napoleonic / ACW series** [R]
- Turn-based with a morale model that tracks unit fatigue, disorder, and "shaken" states; command rules restrict which orders a unit can receive based on distance from a leader, which is the same concept as command delay in a simpler form.

**Take Command (Second Manassas etc.)** [R]
- Real-time-with-pause and an order-based command model. Known for orders that take time to reach subordinates and for "reading the terrain" as a player skill. Relevant because it implements command delay as a first-class part of play.

**Ultimate General (Gettysburg, Civil War)** [R]
- Real-time/pausable, with command delay tied to HQ placement and a morale-driven break system. Useful for its explicit HQ-proximity command model.

### Modern and 20th century

**Command Ops 2 (Battlefront)** [V]
- Continuous time and space; orders delay is modeled, and the engine adjusts order times to simulate sending, receiving, and executing orders. Players report that with "realistic" delay, follow-up orders are awkward; a workaround is that adjusting waypoints does not incur delay. Sources: https://store.steampowered.com/app/521800/Command_Ops_2/ and third-party descriptions. Lesson: **distinguish waypoint edits (cheap, local) from new orders (delayed, command-chain dependent)** to avoid player frustration.

**Graviteam (Tactics series, Ukraine/Mass-scale WWII)** [R]
- Continuous-space, high-fidelity ballistics and armor penetration; command and control is modeled through levels of HQ with communication limits. Strength is physical fidelity; weakness is scale.

**Flashpoint Campaigns (Matrix)** [V for command delay description]
- Command delay is tied to HQ level, distance, and enemy electronic warfare. Source: https://www.matrixgames.com/news/flashpoint-campaigns-southern-storm-dev-log-2 (dev log; verify current implementation). Mechanic to copy: **delay as a function of HQ tier and comms quality**, with EW as a dynamic degrader.

### Hex wargames

**Avalon Hill / GMT (e.g. Waterloo 200, Napoleon's Last Battles)** [R]
- Combat resolution by **combat results table (CRT)**: odds ratio (attacker:defender strength) sets a column; a die roll sets the row; outcomes are step losses, retreats, or exchanges. Morale is abstracted into retreat-before-combat and exchange results.
- Strength: discrete, auditable, and historically calibrated. Weakness: low granularity, and modifiers like terrain and flank are coarse.
- Mechanic to copy: **odds-ratio CRT as a calibrated baseline, with explicit modifiers layered on top**, which is also a natural fit for an engine that needs deterministic and inspectable outcomes.

### Academic models

**Lanchester (1916) and the square law** [R]
- Aimed fire: strength loss rate proportional to the other side's strength times a fire coefficient. Good for macro validation; poor for morale and terrain.

**Engel (1954), "A Verification of Lanchester's Law"** [V]
- Engel tested Lanchester against US casualty data from the Iwo Jima campaign and found a reasonable fit. Source discussed at https://dupuyinstitute.org/tag/lanchester-equations/. Use it as a calibration target: a macro model should reproduce attrition curves from historical data.

**Dupuy, Quantified Judgment Model (QJM) and TNDM** [V]
- The QJM is detailed in Dupuy's *Numbers, Predictions and War* (1977) and simplified in *Attrition* (1990). It computes combat power from firepower, vulnerability, and a set of "surprise" and judgment multipliers. TNDM (1990, with James G. Taylor) was used for Desert Storm estimates.
- Dupuy argued Lanchester-only models cannot represent behavioral and moral factors, and disputed the 3-to-1 rule as lacking historical support. Validation claims are largely from the Dupuy Institute's own work; independent confirmation is limited, and critics have questioned whether the multipliers were validated against data. Sources: https://dupuyinstitute.org/tag/trevor-n-dupuy/ and https://apps.dtic.mil/sti/pdfs/ADA238163.pdf.
- Mechanic to copy: **explicit, named multipliers with a documented source and a validation test**, not hidden constants.

**Rowland and Engel-style extensions** [R]
- Morale-extended Lanchester models (e.g. the Rowland and Engel-style "breakpoint" models) add a morale threshold at which a side's effectiveness collapses. This is the closest academic analogue to the "break at X% casualties" rule used in most games.

### Cross-cutting comparison

| Title | Resolution | Morale | Command delay / AI | Formations | Fatigue | Scale / LOD |
|---|---|---|---|---|---|---|
| FOG II | Discrete tables, points of advantage | Cohesion states, tests, autobreak [V] | Abstract | Yes (blocks) | Implicit | Battalion-level, abstract |
| DBA/Black Powder | Factor sums + dice | Per-unit break tests | Activations/pips | Element-based | No | Table-scale |
| Scourge of War | Fine-grained fire/melee | Explicit states | Command hierarchy | Yes | Yes | Regiment-scale |
| Command Ops 2 | Continuous | Yes | Realistic order delay [V] | Yes | Yes | Continuous, company-scale |
| Flashpoint Campaigns | Continuous | Yes | HQ-tier + range + EW delay [V] | Yes | Yes | Continuous |
| Hex CRT (GMT/AH) | Odds-ratio table | Retreat/exchange results | None (turn-based) | Coarse | Coarse | Brigade-scale |
| Bannerlord | Agent-based | Morale cascades | Formation AI | Yes | Stamina | Thousands of agents |
| UEBS2 | Simple agent rules | Minimal | Minimal | No | No | Very large, LOD |
| QJM / TNDM | Analytic, multipliers | Multipliers | None | Implicit | Implicit | Corps/division |

---

## Part B: Rust simulation and performance

### ECS: crates vs hand-rolled SoA

- **Bevy ECS** [V for the 2020 claim, R for current state]: Bevy's launch post cited ecs_bench_suite as showing it fastest, but noted that suite is single-threaded and micro-benchmark only. The suite is now archived. Bevy ECS supports table and sparse-set storage; the schedule and parallel executor are its real value. Source: https://bevy.org/news/introducing-bevy/
- **hecs** [V]: minimalist, archetype-only, high-performance; Bevy maintains a fork. Source: https://docs.rs/crate/hecs/latest
- **legion** [V]: archetype-based; described as in maintenance mode. Do not start a new project on it.
- **specs / shipyard** [R]: specs is less active; shipyard is a smaller alternative.
- **Hand-rolled SoA**: For a sim where the entity types are known and the systems are fixed (units, formations, fire events, morale), a struct-of-arrays with indices and generation counters is easier to reason about, serialize deterministically, and port to WASM. Most of the speed in battle sims comes from data layout and avoiding per-tick allocation, not from the ECS framework.

Recommendation: **hand-roll SoA for the core sim**; keep ECS-style systems as functions over slices. Revisit only if entity kinds multiply.

### Parallelism with rayon

- `par_iter` for independent per-unit computations; `par_chunks_mut` for writing into disjoint output slices without locks.
- **Compute-then-apply**: each system reads the previous tick's state and writes into a command buffer (per-thread `Vec<Command>`), then a sequential or reduction phase applies commands in a fixed order (sorted by unit id). This preserves determinism regardless of thread scheduling. This is the most important pattern for a replayable sim.
- Avoid shared mutable state across threads; reductions (e.g. total casualties per side) should use `fold`/`reduce` with associative operations, or per-thread partials summed in a fixed order.
- Floating-point sums are not associative; fix the reduction tree or use integer/fixed-point accumulators for anything that feeds back into state.
- [R] rayon's work-stealing is nondeterministic in scheduling but deterministic in result if the reduction is order-fixed.

### Spatial indexing

- **Flat uniform grid** [R]: for battlefields with bounded extent and roughly uniform density, a grid of cell buckets (CSR-style: counts, prefix sums, flat index array) is faster than trees and trivially rebuilt each tick.
- **rstar** (R*-tree) and **kiddo** (k-d tree) [R]: good for dynamic queries with irregular density; rebuild cost is higher than the grid. Use if units cluster heavily.
- **BVH** [R]: good for ray/LOS queries against terrain or obstacles, less so for neighbor queries.
- Recommendation: start with the flat grid for neighbor and fire-range queries; benchmark before adding a tree.

### SIMD

- **glam** [R]: SIMD-backed vector math, fine for position/velocity.
- **wide** [R]: stable SIMD types for loops over f32x4/f32x8.
- **std::simd** [R]: nightly/portable SIMD; check current stabilization status before adopting.
- Auto-vectorization on SoA slices often beats hand-written SIMD; check with `cargo asm` before hand-writing intrinsics.
- WASM: enable `-C target-feature=+simd128` for wasm32 builds [R].

### Cache, allocation, and RNG

- Keep hot fields contiguous (SoA); pack per-unit state into the smallest type that works (u16 for ids where possible, f32 not f64 unless needed).
- Avoid per-tick allocation: reuse `Vec`s with `clear()`, use `SmallVec` for short lists, and consider a bump arena (e.g. `bumpalo`) for per-tick scratch [R].
- **Deterministic RNG**: seed one RNG stream per subsystem (e.g. `rand_pcg` or ChaCha) from a master seed and the subsystem id, so changing one system's draw count does not shift another's randomness. Log seeds with replays.
- **Fixed timestep**: simulate on a fixed tick (e.g. 100 ms of battle time); render interpolates. Never drive sim logic from frame time.

### Profiling

- `cargo flamegraph` (wraps perf on Linux) [R] for CPU hotspots; `perf stat` for cache misses.
- **criterion** for regression benchmarks on a fixed scenario with a fixed seed [R].
- Track ticks/sec and units/sec on a canonical scenario in CI; a performance regression should fail the build.

### WASM performance

- **wasm-bindgen vs raw exports**: wasm-bindgen gives ergonomic JS types but adds glue cost on each call. For a hot path (per-tick state), use raw exports or wasm-bindgen only for setup and bulk data handoff.
- **Shared memory and threads** [V for COOP/COEP requirement]: wasm-bindgen-rayon runs rayon on Web Workers over a shared `WebAssembly.Memory` (SharedArrayBuffer). It requires cross-origin isolation, i.e. COOP and COEP headers, which must also be set for local dev. Call `init()`, then `initThreadPool(navigator.hardwareConcurrency)`. Build with `--target web` and atomics/bulk-memory target features [R for the build flags]. Source: https://docs.rs/crate/wasm-bindgen-rayon/1.2.2/source/README.md and https://web.dev/articles/webassembly-threads.md.txt
- Feature-detect and ship a single-threaded fallback build; not all browsers support threads in every context, and COOP/COEP can break third-party embeds. Current crate version reported as 1.3.0 on docs.rs.
- **Zero-copy Float32Array views of WASM memory** [R]: `new Float32Array(memory.buffer, ptr, len)` gives PixiJS direct access to positions without a copy. The view is detached when memory grows, so re-create views after any allocation that may grow memory, and never hold a view across a call into WASM that may allocate.
- For rendering, upload positions as a typed array per frame and update the particle container's buffer, not per-object JS updates.

### PixiJS v8 for 100k+ sprites

- **ParticleContainer in v8** [V]: children are lightweight `Particle` objects, not `Sprite`s; adding a Sprite is a common mistake. Mat Groves' official post reports 200k sprites in a Container at 60 fps versus 1M particles in a ParticleContainer at 60 fps, on one M3 MacBook Pro, and over 3x faster than the v7 particle container. Treat as vendor figures from one machine. Source: https://pixijs.com/blog/particlecontainer-v8
- **Dynamic properties**: only mark the properties you animate (position, scale, rotation, tint, etc.); turning off the rest is the main speed lever. [V]
- **Bounds gotcha** [V]: ParticleContainer returns empty bounds by default for performance; culling and hit-testing break unless you set `boundsArea`.
- **Feature tradeoffs** [V]: child-management APIs differ (e.g. swapChildren is not available); expect fewer per-object features.
- **Graphics vs Sprites** [R]: Graphics objects that are redrawn each frame are expensive; prefer textured particles for many moving units, and reserve Graphics for static overlays (e.g. formation outlines, which can be cached).
- For units that need per-unit tint or frame changes, use a sprite sheet atlas so the whole batch stays in one draw call [R].

---

## Recommendations for our engine

Prioritized by impact on the stated goals (historical fidelity, deterministic replay, 100k+ units in the viewer).

1. **Make the sim deterministic first.** Fixed tick, per-subsystem seeded RNG streams, compute-then-apply with fixed-order application, and fixed-point or integer accumulators for anything fed back into state. Everything else (rayon, WASM threads) depends on this. Add a replay hash test in CI.
2. **Hand-roll SoA for units and formations; do not adopt an ECS framework yet.** Battle entity types are few and known. Keep systems as plain functions over slices.
3. **Use a flat uniform grid for neighbor and fire-range queries**, rebuilt each tick with CSR layout. Add rstar/kiddo only if benchmarks show clustering problems.
4. **Adopt the FOG/hex-CRT pattern for combat resolution**: an odds-ratio or points-of-advantage baseline table, with explicit named modifiers (flank, rear, terrain, formation, fatigue, disorder). This keeps outcomes inspectable and calibratable against history.
5. **Model morale as cohesion states with tests and caps**, borrowing FOG II's structure: cohesion tests, rallying, and autobreak. Cap morale contagion (the Total War lesson) with a leader/cohesion check so cascades require cause.
6. **Implement command delay as a first-class mechanic**: distance and HQ-tier based delay (Command Ops 2 / Flashpoint model), with waypoint adjustments exempt from delay to avoid player frustration.
7. **Calibrate macro outcomes against Lanchester/Engel-style attrition data** for validation tests. Keep Dupuy-style multipliers in a documented, versioned table with their source.
8. **Benchmark before optimizing.** Add criterion benchmarks and a flamegraph workflow against a canonical seeded scenario; track ticks/sec and units/sec in CI.
9. **Eliminate per-tick allocation.** Reusable buffers, SmallVec for short lists, and a per-tick scratch arena.
10. **Ship native rayon first, WASM threads second.** Get the threaded native build deterministic; then add wasm-bindgen-rayon behind COOP/COEP with a single-threaded fallback build. Measure whether the browser build gains enough to justify the header requirements.
11. **Expose positions to PixiJS as zero-copy Float32Array views**, re-created after any WASM memory growth. Update the ParticleContainer with only the dynamic properties you animate and set `boundsArea` explicitly.
12. **Use ParticleContainer for unit rendering, not Sprites, and atlas the textures** so the batch stays in one draw call. Cache formation outlines as Graphics and redraw only on change.

### Open items to verify before committing design decisions
- Lost Battles, Scourge of War, and HPS mechanics: check their manuals directly; this note has recall-level detail for them.
- Current Bevy ECS and hecs benchmarks: the archived suite is stale.
- Whether `std::simd` is stable on the toolchain we use.
- Real WASM thread gains on our scenario, measured, not assumed.
