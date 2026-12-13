# Epic Battle Sim

A large-scale, research-driven simulation of historical battles from Marathon (490 BC) to Waterloo (1815).
Every soldier is accounted for, every number has a source, and **outcomes are emergent**: a scenario
scripts only what the commanders actually ordered, and the engine works out what happens when tens of
thousands of men with real weapons, armour, formations, fatigue and fear collide on real ground.

- **Engine:** Rust (`crates/sim`, about 39k lines), deterministic per seed, parallel with rayon.
- **Front ends:** a command-line tool (`crates/cli`) and a WebAssembly build (`crates/wasm`) with a PixiJS
  viewer (`web/`).
- **Validation:** 15 real battles plus 61 micro tests, graded against sourced historical checkpoints by Monte
  Carlo, plus a separate validation set with [documented prior use](heldout/README.md).
- **Tests:** about 510 Rust tests (119 integration test files in `crates/sim/tests`), Node tests for the viewer
  and worker (`web/tests`), and Python tests for the analysis scripts (`scripts/analysis/test_*.py`).
- **Current state:** see [Current fidelity](#current-fidelity). In the last full-suite run
  under the `historical-v3.7` judge, the 15 battles average 71.4 weighted and 34.4 final. Too few casualties cap
  most runs.
- **License:** MIT ([LICENSE](LICENSE)).

---

## Screenshots

Archived web viewer images from eb95df5 (seed 1, 1600x1000 at 2x). The right-hand
panel shows live losses per side, the legend, and the historical checkpoints for that battle (pass/fail is final
only at battle end).

The map is drawn in the viewer's natural style (the default; Settings > Natural map off gives the older atlas style)
from the engine's own height grid and the scenario's map features. Eight battles stand on real elevation
(Copernicus GLO-30, or USGS lidar at Cowpens), so their relief is the surveyed ground; Waterloo's woods, villages and the
Prussians' roads are traced from Craan's 1816 plan (see The battles):
- **Ground:** multi-directional hill shading sampled bicubically, contours (with height labels on real elevation),
  woods, fields, marsh and water with irregular natural outlines, woods as tree crowns with scattered trees at their
  edges, crops and plough as a patchwork of parcels whose strips follow the contour, bounded by hedgerows, smooth
  tapered streams, cased roads, farms such as Hougoumont and La Haye Sainte as building ranges round a walled court,
  and villages as house clusters.
- **Units:** each body is drawn as its men, placed by the engine's cell lattice (docs/design/lattice.md): a body is
  a lattice of cells (drill sub-units of about 60 foot or 30 horse) bonded to their neighbours, so a line bends,
  flows round its friends and never crosses another. Colours are the period's (French blue, British red, Prussian
  dark blue, Austrian white, Russian green, Roman red, Carthaginian purple, Persian ochre). A thin dark line along
  the front row of cells marks the front, and a small standard stands at each body's centre; the type shows in the
  figures (horse as long figures, guns with their teams, skirmishers scattered).
- **Battlefield effects:** powder smoke from muskets and guns drifts with the scenario's wind and thins out,
  muzzle flashes flicker along firing lines, arrow, sling and javelin volleys fly along shallow arcs, and moving
  horse and melee raise dust. Horse leaves churned tracks and close fighting darkens the ground.
- **State:** shaken men tinted amber, routing men greyed and scattering, rallying men green. Yellow wedges mark
  fire, and arrows show commands moving or charging.
- **Zoom levels:** zoomed out, labels are aggregated by command (corps first, divisions where there is room) and
  never overlap each other or a unit. Zoomed out, each cell is a soft patch of its army's colour, so a line reads as
  a continuous band that follows its cells. Mid zoom adds unit labels and a sample of the men in their ranks. Close
  in, every body is drawn as its soldiers (figures seen from above, in files and ranks but not ruled, looser and
  more ragged as order is lost) over a faint shadow, and the fallen lie on the ground.

### Formations at a glance

Each formation is a layout of the same cells:
- **Fighting line or block:** cells side by side, the front row with a dark front line.
- **Column** (route, attack or limbered): the cells re-laid deeper than wide.
- **Square:** the cells round a hollow perimeter, each facing out.
- **Skirmish or loose order:** men scattered thinly over their ground, pale.

The two shots below are Austerlitz at 09:30 and Waterloo at 15:30.
- **Austerlitz:** on the Pratzen, Vandamme's brigades (blue) are locked with the Russian wing of the 4th Column
  (green), with its Austrian wing (white) and centre to the south and Saint-Hilaire's division coming up at the
  bottom.
- **Waterloo:** the Allied army (red) stands in battalion lines along the ridge, with the second line and the
  cavalry behind. At the bottom left the French (blue) are fighting round Hougoumont; at the bottom right the
  cuirassiers and the Guard light horse are forming for Ney's charges.

| Austerlitz 09:30 | Waterloo 15:30 |
|---|---|
| ![Austerlitz formations](docs/img/austerlitz_formations.png) | ![Waterloo formations](docs/img/waterloo_formations.png) |

### Cannae, 216 BC

The Roman legions (red) drive into Hannibal's Gallic and Spanish crescent on Kromayer's site, on the real ground. The
Aufidus is drawn where the ground lets it run, 700-800 m west of the Roman right (on the surveyed terrace it cannot
reach the flank the sources give it). The images below show an earlier run. They cannot establish that the
legions were trapped. [The current audit](docs/research/audit/outcome_checks.md) separates Roman deaths from
prisoners. A separate test checks whether both flanks, the front and the rear came under pressure at once.
Even a successful contact test can leave escape routes open.

| 06:30, deployment | 07:30, the centre engaged | 08:30, the crescent yields |
|---|---|---|
| ![Cannae deployment](docs/img/cannae_000min.png) | ![Cannae 07:30](docs/img/cannae_060min.png) | ![Cannae 08:30](docs/img/cannae_120min.png) |

Close-up at 07:30: the three Roman lines, maniples deeper than wide as Polybius describes (3.113.3), pressing
into the Gallic and Spanish crescent, which bends as a chain of cells, with Libyans and Iberians at its western end
(lower left) and Balearic slingers scattered behind it. At this zoom every body is drawn as its soldiers, placed by
its cells.

<details>
<summary>Earlier Cannae experiments and tradeoffs under the previous scoring rules</summary>

At seed 1 the Roman army breaks at 08:23, which is early: historically the encirclement took most of the day.
Why the pocket does not form (Cannae deep pass, 2026-12-07): the hastati lose the frontal fight with the crescent.
On the same contact width the Gauls bring 2.5 strikers a metre (`deep_mass`, 0.8 m a file) and the hastati 1.1 (the
manipular 1.8 m file of Polybius 18.30.6-9), so a maniple takes about five times the casualty rate it gives and is
beaten off at ~19% loss within ten minutes; the crescent then moves toward the Romans instead of giving. The Libyan
wheel's trigger now has a bearing (`enemy_level`, `near_level_k` at 0: the Romans level with or past the Libyan front,
Polybius 3.115.8), which brings the flank charges later but cannot help while there is no pocket (24 seeds, within noise).
Room to strike (`strike_room_k`, level 1 on since daec782: the Cannae crescent yield, docs/research/audit/cannae_yield_report.md): the men who can strike along a metre are limited by the room their weapon
needs, not only by the file. The Roman needs 3 ft for himself and 3 ft to the next man to cut and thrust with sword and
scutum (Polybius 18.30.6-8); the Spanish sword cuts and thrusts the same way and the Gallic sword only slashes,
'requiring a long sweep' (3.114.2-3), so a Gaul packed at 0.8 m a file strikes no more often a metre than a hastatus.
With it Cannae gains 0.6 (24 seeds; Carthaginian losses 4% -> 8%, the centre gives back by 08:15 more often), but
Zama loses 3.9 (Hannibal's sword-armed lines at 1.0 m a file now strike with 1/1.8 of their men) and bodies overlap
more in both battles, so it is not on.
Drawing sword infantry at the room it needs (`strike_room_k` 2, at 0; Polybius 18.30.8: three feet from the next man
'if they are to be of proper use') closes the intervals in Hannibal's lines at Zama and stands the Cannae crescent ~48
deep on its 1 km chord. Cannae gains 2.1 and Zama gives back 2.1 (24 seeds): with Hannibal's lines no longer striking
1.8 times as densely a metre, too few Romans fall at Zama (403 dead against Polybius' 1,500), and the realism audit
counts more overlap and, at Cannae, 500-man bodies deeper than twice their front, so it is not on. Striking with the
front rank only (level 3; 18.30.10, 'the rear ranks can be of no help ... in the use of the sword') lifts Cannae, Pydna
and Pharsalus by 2-3 but costs Cynoscephalae 4.3. The extra overlap is the Roman support lines closing onto the line in
contact, which the law exposes.
The extra overlap turned out to be the boxes drawn round the bodies, not men standing on men: counted by the bodies'
cells, as the engine's own check counts them, there is none with or without the law. Too few Romans die at Zama
(634 against Polybius' 1,500) because Hannibal's army breaks with its two beaten lines before his veterans have
their long, even fight with Scipio's principes and triarii (Polybius 15.14.5-6); the veterans also stopped counting
as a reserve once their own stampeding elephants trod on a few of them (fixed by `reserve_foe_k`, on since 2026-12-09; no effect
on the score). Striking with the front rank only costs Cynoscephalae because the Romans then strike with one rank
everywhere, even into the phalanx's unguarded rear.

</details>

![Cannae close-up](docs/img/cannae_closeup.png)

### Waterloo, 1815

| 11:00 | 15:00, d'Erlon's attack thrown back to the grand battery | 18:00, Bülow's Prussians out of the Bois de Paris against Lobau |
|---|---|---|
| ![Waterloo 11:00](docs/img/waterloo_000min.png) | ![Waterloo 15:00](docs/img/waterloo_240min.png) | ![Waterloo 18:00](docs/img/waterloo_420min.png) |

Close-up at 17:00 at Hougoumont: French line and light battalions (the 93e, 108e, 72e and 61e Ligne, the 2e Léger)
are at the château's south wall and in its garden, with Craan's Hougoumont wood to the south. At seed 1 the garrison
is down to Byng's 2/2nd Foot Guards at the west end, and the 5e and 9e Cuirassiers have ridden round to the north
side; historically the Guards held the buildings and the garden all day.

![Waterloo close-up](docs/img/waterloo_closeup.png)

### Agincourt, 1415

The French battles advance across the ploughed field into the English line of men-at-arms and archer wedges. By
11:15 the vanguard is locked against the English line, with the archers shooting into it from the wings; at seed 1
the French army breaks before noon.

| 10:30 | 11:15 |
|---|---|
| ![Agincourt 10:30](docs/img/agincourt_000min.png) | ![Agincourt 11:15](docs/img/agincourt_045min.png) |

Close-up at 11:30, where the French van and main battle meet the English line, drawn as soldiers:

![Agincourt close-up](docs/img/agincourt_closeup.png)

### Gaugamela, Austerlitz, Hastings

| Gaugamela 06:30 | Gaugamela 07:30 |
|---|---|
| ![Gaugamela 06:30](docs/img/gaugamela_000min.png) | ![Gaugamela 07:30](docs/img/gaugamela_060min.png) |

| Austerlitz 06:30, in the fog | Austerlitz 09:30 |
|---|---|
| ![Austerlitz 06:30](docs/img/austerlitz_000min.png) | ![Austerlitz 09:30](docs/img/austerlitz_180min.png) |

| Hastings 08:45 | Hastings 10:45, the Normans against the shield wall |
|---|---|
| ![Hastings 08:45](docs/img/hastings_000min.png) | ![Hastings 10:45](docs/img/hastings_120min.png) |

At seed 1 the English army breaks at 11:08, hours early (see Known problems); Gyrth and Leofwine fall at 10:11 and
10:45, and Harold survives.

---

## Quick start

```bash
# build the CLI
cargo build --release -p battlesim-cli

# or, while developing: the fastrel profile (no LTO, incremental) rebuilds after a one-file edit in about 2 s
# instead of a minute; results are bit-identical to release and the binary runs about 10% slower
cargo build --profile fastrel -p battlesim-cli     # -> ./target/fastrel/battlesim

# run one battle and print the summary and checkpoint table
./target/release/battlesim run scenarios/cannae.json --seed 1

# Monte Carlo against the historical checkpoints (16 runs by default)
./target/release/battlesim eval scenarios/waterloo.json --runs 8

# several battles in one call: every (battle, seed) run shares one thread pool, so this is faster than a loop
./target/release/battlesim eval scenarios/*.json --runs 4

# a time-stepped trace of one unit, with every morale-drain term
./target/release/battlesim timeline scenarios/hastings.json --seed 3 --trace "Fyrd" --every 30

# a machine-readable battle record (events, periodic snapshots of every body, end summary)
./target/release/battlesim run scenarios/zama.json --seed 2 --snap zama.jsonl --snap-every 60
python3 scripts/analysis/snap_summary.py zama.jsonl --every 10

# performance benchmark on a synthetic 5,000-element battle
./target/release/battlesim bench --elements 5000
```

### Web viewer

```bash
./scripts/build_web.sh                 # builds web/battlesim.wasm and web/scenarios.json
python3 -m http.server 8000            # from the repo root
# open http://localhost:8000/web/        or  http://localhost:8000/web/?s=waterloo
```

Viewer controls:
- **Navigation:** drag to pan, wheel to zoom. Click a unit to inspect its men, morale, cohesion, fatigue and current order.
- **Time:** Space plays and pauses, `[` and `]` change speed, and the +10m and +1h buttons jump ahead.
- **Zoom levels:** zoomed out shows formation blocks with type symbols and command labels, mid zoom adds unit
  labels, and zoomed in draws every soldier (one figure per 1-2 men) with weapon ticks. When zoomed in, the ground in
  view is re-rendered at screen resolution.
- **On screen:** a legend, a scale bar and north arrow, a compact event log (▴ more expands it), and a minimap
  (click or drag to move the view). Hover a unit for its strength, state, morale and cohesion; the selected unit
  glows. Double-click eases the camera in. Settings has a switch for the smoke and other effects.
- **Settings (gear):** figure budget, weapon ticks, fire markers, movement arrows, effects, fallen, labels, hill
  shading, contours, natural map (on by default; off gives the older atlas style), resolution, seed.

Open **Settings** during playback to see the actual renderer, submitted FPS, achieved speed and
timings for simulation, worker round trips, scene preparation and Pixi submission. On HTTPS or
localhost the viewer prefers **WebGPU** when available and falls back to WebGL. Both can use an
Apple M2 GPU. To compare backends use `/web/?s=waterloo&renderer=webgl`. The **1×** resolution
option applies immediately and draws one quarter as many pixels as 2× Retina.

### Lightweight playback checks

The viewer runs fixed simulation ticks in a worker and displays motion between completed states.
A 2-second tick means 30 steps per wall-clock second at 60× and 50 at 100× if the machine keeps up.
The overview omits individual movement springs while retaining casualties. Zooming back in places the
survivors at their current cells. The simulation, events and outcome are independent of the camera.

With Node 22.7+ and the WASM from the web build, run these commands from the repository root.
They use the same worker and compiled engine as the viewer, with no browser, server or npm install.
One optional terrain pixel test skips if `@napi-rs/canvas` is absent. For a separate offscreen
WebGPU pixel check see [webgpu_smoke.mjs](scripts/analysis/webgpu_smoke.mjs).

```bash
node --test --test-concurrency=1 web/tests/*.test.mjs
node scripts/analysis/playback.mjs
node scripts/analysis/playback.mjs --contact
node scripts/analysis/playback.mjs --scenario scenarios/waterloo.json
```

The first benchmark uses 80 units and approximately 76,000 figures. The second starts the lines
12 m apart. Each row runs one second of virtual display time at 60 Hz without sleeping. The report
shows worker round trips, peak process memory and how much of that second the engine used.
Graphics and browser scheduling are outside this measurement. See the
[playback report](docs/research/audit/playback_report.md) for the limits and optional browser check.

For viewer automation, await `window.__bsim.goto(t)`, `.view(x, y, scale)`, `.select(i)`
and `.pause()` before inspecting `.frame`. For screenshots, let the browser present that frame
by waiting for two `requestAnimationFrame` callbacks after the last command. Add `&sync=1` to a
scenario URL to debug with the raw `window.__bsim.wasm()` exports on the main thread.

To include the terrain pixels on a clean checkout, install the optional canvas dependency outside
the repository. The test renders both terrain styles and should report zero skips.

```bash
prefix=$(mktemp -d)
npm install --prefix "$prefix" --include=optional --ignore-scripts --no-audit --no-fund @napi-rs/canvas@0.1.100
NODE_PATH="$prefix/node_modules" node --test web/tests/terrain-pixels.test.mjs
```

---

## The battles

Fifteen training battles, each with a sourced scenario (order of battle, terrain, weather, the commanders'
orders and their timing) and graded checkpoints:

| Era | Battles |
|---|---|
| Classical Greek | Marathon (490 BC), Thermopylae (480 BC), Leuctra (371 BC) |
| Macedonian | Gaugamela (331 BC), Hydaspes (326 BC) |
| Roman Republic | Cannae (216 BC), Zama (202 BC), Cynoscephalae (197 BC), Pydna (168 BC), Pharsalus (48 BC) |
| Medieval | Hastings (1066), Agincourt (1415) |
| Gunpowder | Cowpens (1781), Austerlitz (1805), Waterloo (1815) |

**Ground.** Eight battles stand on real elevation, placed on the earth from sourced landmarks
(`docs/research/terrain_sources.md`): Waterloo, Agincourt, Leuctra, Pydna, Cannae (Kromayer's site), Gaugamela (the
plain west of Tell Gomel) and Hydaspes (Stein's plain) on Copernicus GLO-30, and Cowpens on USGS lidar. Woods and
buildings are masked out of the surface model; the period woods, farms and villages are the scenario's own features.
At Waterloo they are traced from Craan's 1816 plan, placed by the elevation's georeference, with the Prussian
arrival roads (`docs/research/land_cover.md` 7). Thermopylae and Austerlitz have been built on real ground and parked
(their gates are in terrain_sources.md); Marathon, Pharsalus, Cynoscephalae, Zama and Hastings still use hand-built
relief, the first four because the site or the scenario's frame is too uncertain to place.

**Held-out set.** Keep Carrhae, Adrianople, Bannockburn, Rocroi and Leuthen outside the tuning loop.
Four of the five have already influenced development. Only Rocroi has no known use in engine decisions.
See the [validation history](heldout/README.md) and [results](heldout/results.md).

**Micro tests** (`scenarios/tests/`, 61 of them) isolate one mechanism against unit-level evidence:
- cavalry against a square, and line against column;
- hoplites against sparabara, and pike against horse;
- guns firing over a crest, canister ranges, enfilade against frontal musketry;
- horse archers against a legion, and archers against a testudo or a pike phalanx;
- knights against a schiltron;
- rifles against muskets;
- second fronts, and more.

### Fidelity

The current scores are under [Current fidelity](#current-fidelity).

Use **BATTLE FIDELITY** (`fidelity` in JSON) for the [historical comparison](docs/research/audit/historical_fidelity_v3.md).
The CLI and viewer use `historical-v3.7`. **The declared winner earns no points.** The result
summarises army breaks, control of key ground and relative losses. The judge tests measured
events and losses directly. Legacy `winner` entries still undergo validation, then drop out
before calculating evidence, aspect weights and the legacy pass rate.

For each run, take the lower of the weighted score
(`weighted_fidelity`) and the weakest [defining outcome](docs/research/audit/outcome_checks.md)
(`outcome_ceiling`). Average these final scores over the seeds. The CLI exposes individual scores
in `run_scores`. The viewer shows provisional checks during a battle and scores the completed run.

For example, 9,000 deaths against a minimum of 40,000 permit at most 22.5 points.
A surplus also limits the score by the ratio of the maximum to the observed count. The 15 training battles
and five separate validation scenarios select these checks explicitly in `grading.outcome_checks`. A scenario without selected
checks keeps its weighted score. The breakdown by aspect describes the score before the limit.

Version 3.4 scores [surrender](docs/research/audit/surrender.md) separately where the evidence supports
a check. An accepted surrender adds every remaining soldier to the prisoners and adds zero deaths.
The expectation of quarter still affects whether a unit offers to surrender.
Version 3.3 corrects the pass flag for [explicit no-contact claims](docs/research/audit/silence_audit.md#absence-and-participation).
That changes the legacy pass rate while preserving the same timing credit and battle fidelity points.
Six [loss checks](docs/research/audit/movement_review.md#losses) now exclude wounded soldiers from
totals for the dead and captured. Keep the archived v3.1 comparisons separate.
The legacy `HISTORICAL FIDELITY SCORE` (`fidelity_score`) is a separate grade-weighted pass rate that
includes setup. Results from different scoring versions need separate baselines.

Each checkpoint earns between zero and its allocated points. Within an aspect, A checks carry 3 grade
points, B checks 2 and C checks 1. An aspect with E grade points gets its configured weight times
`min(1, E / 6)`. This limits the influence of an aspect supported by only one observation. Normalise the
effective aspect weights to 100 points and divide each aspect's points among its checkpoints in proportion
to their grades. This gives each run its weighted score. A missing disposition or absent expected
rout, army break, command contact or leader death earns zero credit. The weight of a checkpoint stays fixed when its observation is missing.

| Aspect | Default weight | What it grades |
|---|---|---|
| `disposition` | 3 | Where each command stood at documented moments: centre, facing, frontage, depth, and how far its bodies agreed on one front |
| `contact` | 3 | Who fought whom, and when: engagement keyframes per pair of commands |
| `physical` | 2 | Physical plausibility of the run itself: no bodies through each other, no teleports, bodies facing the enemy, melee only in contact |
| `surrender` | 1 | Troops taken prisoner when their unit gives up, by command or side |
| `objective`, `event`, `losses`, `leaders`, `position` | 1 | Control of ground, joint pressure, timed events such as routs and army breaks, loss bands, leader deaths and historical positions |

The [grading notes](docs/research/grading/) explain each scenario's priorities and source uncertainties.
Fourteen training battles set objective to 3 and Hydaspes sets it to 2. Thermopylae splits its
original loss budget between losses and surrender. Cowpens gives a grade C check to the 71st.
Battles with no surrender check allocate it zero points. The `position` weight applies to legacy position checks, which can now use a
moving reference. A disposition requires a surviving fighting formation. A plain absolute position
can still describe the location of fugitives.

A further aspect, `setup` (weight 0: reported, not scored), holds the disposition keyframes that test the scenario
file or the script rather than the simulation: those at deployment (at the start, or before contact on the command's
starting ground) and those taken before contact at a scripted destination, where in eight seeds the sim was never
more than 0.25 sigma off. They were about 40% of every battle's score and never varied with the seed, so a
physics change could only lose points on them. The rule is `scripts/analysis/setup_keyframes.py`; the list is in each
`docs/research/grading/<battle>.md`. Keyframes at a scripted point that the sim could miss (a march that must
arrive in time, a position held under attack) stay scored.

- **Dispositions.** Divide each observed error by its source uncertainty. Use the root mean square of
  those normalised errors, with the centre error as a lower bound when the source specifies a centre.
  A command two standard deviations away therefore earns at most 0.135 credit even with perfect frontage
  and facing. Credit is `exp(−z²/2)`. A pass requires `z ≤ 1` and the stated spatial constraints.
  The centre weights surviving fighters by men.
- **Relationships.** A `relation` replaces the centre term in a `disposition` or `position`.
  For example, `{"kind":"offset","reference":"wing","x":[0,null],"within_m":300}` places the
  subject on or to the right of the wing on the map, within 300 m. Signed offsets use subject minus
  reference, with positive x right and positive y down. `near` checks separation, `between` tests one
  axis in either reference order, and `sector` uses a fixed band on one or both axes. A range gives
  full location credit inside it. The gap outside divided by `pos_sd` (or `tol`) controls partial
  credit. Equal ends represent a line estimate with one scale of tolerance. Reversing a signed
  offset fails the pass check even when its distance is within that tolerance. A missing fighting
  reference earns zero. The original `pos` is retained for diagnostics only.
- **History.** Deployment is recorded before movement. Subsequent observations use elapsed minutes and
  the final tick. For a time between observations, interpolate the two neighbouring samples and turn by
  the shorter angle. Missing positions, a change between fighting men and fugitives, or a time outside
  the replay break the path. Leader positions are sampled independently. Clocks accept `HH:MM:SS`.
- **Contact.** An engagement keyframe (`"kind": "engagement"`) names a command or list of commands on each side
  (`a`, `b`; subordinates included) and an expected state: `engaged` through a window [`from`, `to`],
  `not_engaged` through a window, `contact_in_window` for participation at any point in a phase,
  or `first_contact` at `at`, each with a timing sd in minutes. The engine logs,
  every tick, which pairs of commands are touching and which hit each other with missiles.
  The default `mode` is `melee`, including pursuit of fugitives. Use `non_fleeing_melee` when both
  units must have begun that tick in the fight. A strike that causes a rout still counts.
  Other modes are `missile` and `any`. The `on` filter can require the same pair to strike `b` on its
  `flank`, `rear` or `flank_or_rear`. The timing miss over sd is a z, scored exp(−z²/2) with no
  pass bonus. For sustained contact, an observed minute counts once, clipped to the time window. A lull
  can extend the same fight by up to 180 seconds. A forbidden contact gets no such extension.
  A participation check needs a matching tick in the inclusive window to pass. A near miss uses the gap
  to the nearest tick. For the same filters, `not_engaged` passes exactly when no such tick exists.
  Its timing miss is the occupied minutes in the window. The 15 battles carry 6-10 keyframes each, derived in
  `docs/research/grading/<battle>.md` (section "Contact keyframes").
- **Ground.** A `zone_held` checkpoint uses current control at each historical sample. A side
  needs more than 75% of the fighting men whose formation centres are inside the zone. An empty
  or contested zone gives neither side control. At one time, a miss earns zero. For an interval,
  holding the zone in 95% of samples earns full credit, with proportional credit below that.
  A prohibition earns the fraction of samples without the prohibited side in control, and passes
  only if that side never controls the zone. Map flags can persist for script triggers.
- **Simultaneous contacts.** `simultaneous_contacts` requires all referenced engagements on the
  same simulation tick. Cannae measures the overlap before the Roman army breaks. Alternating contacts
  within one minute and gaps between fights contribute no time to this check.
- **Physical.** Computed from the run (the in-engine version of `scripts/analysis/realism_audit.py`, sampled
  once a minute; teleports every tick). Hard invariants, with tolerance zero, each scored 1/(1 + violations):
  friendly bodies standing on each other's ground (counted as `battlesim inv` counts them, by one shared
  function, phys.rs `ground_pair`/`ground_viol`: close order by its rectangles deeper than 0.25 m, elephants and
  chariots by their beasts and cars, loose men when crowded off their friends' ranks; a relief passing a line is
  not counted; docs/research/audit/idle_label_report.md), the X-crossings among them, formed enemy bodies
  interpenetrating outside melee, fugitives running through a formed enemy body, and any step faster than a man (7 m/s) or a horse
  (12 m/s). Soft measures, z = share / tolerance: formed bodies facing more than 60° away from the nearest free
  enemy within 400 m (tolerance 10% of body-minutes) and bodies in melee with no enemy within 25 m (5%). The
  facing measure leaves out bodies in hand contact (in melee, in a lull or touching an enemy: their facing is the
  fight's) and passes a body screened from that enemy by a formed friend if it faces its command's front (a support
  or second line): `docs/research/audit/facing_report.md`. `eval`
  prints a `!!! PHYSICAL INVARIANTS VIOLATED` line for every battle with a hard violation.

**Other checks.** Both `losses` and `loss_ratio` count killed, wounded and captured by default.
Set `count` to `"killed"` for deaths, `"captured"` for all prisoners, `"surrendered"` for prisoners
taken by capitulation or `"killed_captured"` for the sum of deaths and prisoners. A unit that loses
10 men to pursuit captures before its remaining 90 surrender reports 100 captured and 90 surrendered.
The total loss is 100. The `"surrendered"` count selects the `surrender` aspect by default.
These options apply to sides and commands at the specified time or at battle end. A missing
positive count earns zero credit. A ratio with a zero denominator is undefined and earns zero credit.
`run --snap FILE` reports `surrendered` in each side's final record. `eval --json` reports
`killed_mean`, `captured_mean` and `surrendered_mean` per side across runs.
Times in windows count from the scenario's `start`. First contact is recorded on the tick it happens. A scenario whose checkpoints name an unknown command, side or
zone, a malformed clock, or a field the format does not know fails to load (it used to score silently against
command 0, side 0 or t = 0).

**Breakdown.** `eval` prints, per battle, each graded checkpoint, then the aspects (closeness, weight, points lost
before outcome limits), the worst checkpoints ranked by points lost (what the median run did against what was
expected, and the z per component), and a per-command table (mean disposition z for position, facing, front and
depth; mean contact z; physical violations by its bodies). Given several scenarios, it runs every (scenario, seed)
pair in one rayon thread pool, so the cores stay busy until the last run of the suite, then prints each battle's
report in order and ends with a suite summary: mean closeness per aspect and the worst checkpoints overall.
`--seed0 N` starts at seed N+1, to extend an earlier eval with new seeds. Each battle also reports the share of its score
carried by checks that never vary with the seed.

```bash
battlesim eval scenarios/cannae.json --runs 4                  # text breakdown
battlesim eval scenarios/*.json --runs 4 --top 10              # all battles in one pool, then the suite summary
BSIM_EVAL_INV=1 battlesim eval scenarios/*.json --runs 1 --json > eval.json
python3 scripts/analysis/weight_audit.py eval.json
BSIM_EVAL_JSON=1 battlesim eval ...                            # text plus one EVAL_JSON line per battle
python3 scripts/analysis/fidelity_report.py eval.json --real-only > report.md
python3 scripts/analysis/fidelity_report.py variant.json --vs base.json --real-only   # A/B by aspect
python3 scripts/analysis/fidelity_report.py variant.json --target 85 --real-only     # shortfall per battle
```

The [four-seed comparison of all 15 battles](docs/research/audit/battle_sweep.md)
traces a score decline to changes in movement, outcomes and recorded casualties.
The [movement follow-up](docs/research/audit/movement_followup.md) traces
reversals, blocked detours and delayed orders to individual decisions.
With `--vs`, the report shows how many points each battle gained or lost from
army break, casualty and engagement checks. It also recalculates the
weighted change without army breaks to isolate changes in the other evidence.
The comparison leaves the official score and its weights unchanged.
Use `--target 85` or `--target 90` to count battles that reach the threshold
before rounding. The remaining gap estimates how much must still improve
if every army break check receives full credit.
The [per-battle review](docs/research/audit/fidelity_targets.md) includes
paired results and replay observations on the remaining errors.

For a visual check, record the actual trajectory that supplies the score.
The following example runs two scenarios sequentially and creates a small
offline viewer. Using `scenarios/*.json` covers the full historical set.

```bash
mkdir -p runs
for scene in scenarios/{marathon,gaugamela}.json; do
  name=$(basename "$scene" .json)
  BSIM_SNAP_OUTLINE=1 battlesim run "$scene" --seed 1 --inv \
    --snap "runs/$name.snap" --snap-every 30 --eval-json "runs/$name.json" \
    > "runs/$name.log"
done
python3 -B scripts/analysis/field_review.py runs review.html marathon gaugamela --label 'Seed 1'
python3 -B scripts/analysis/fidelity_report.py runs/*.json > movement.md
```

With all scenarios recorded, omit the scene names after `review.html`.
The review selects four-minute windows from complete 30-second recordings.
It shows recorded positions and skips the time between samples. Each
replay selects its own examples, so compare rates using the full run.
`--eval-json` needs a complete run with a positive seed. It accepts
`--inv` or `BSIM_EVAL_INV=1` to include the every-tick measurements.
For each matched seed the report counts each eligible formation once per
tick if any of its cells overlap by more than 0.25 m. Hard violations are
reported separately. A long battle with many live units contributes more
observations to the pooled overlap rate. Check the rows for individual battles too.

The [event order report](docs/research/audit/phase_order.md) checks one cited sequence per
battle using per-seed clocks. It adds no points. Comparisons require matching scenarios, versions,
seeds, observations and weights. `--allow-partial` explicitly compares the intersection of two
battle sets. Review missing events and locations, changes in coverage and invariant failures.
A comparison also reports [ranking sensitivity](docs/research/audit/shared_evidence.md) to
weights, repeated references and single battles. Grade A alone can omit most of the positions.
Recompute both sides when the scoring rules change. A candidate's historical case should stand
on movement and contact evidence even when a plausible weight choice reverses a small gain.

To measure how often a unit reports Moving while making little progress,
compare two directories of 30-second recordings from the same seed. The
last argument is the seed. Older snapshot files do not contain it. When
adjacent evaluation reports are present, the tool checks their seed.

```bash
node scripts/analysis/field_jitter.cjs original revised movement.csv 1
node --test scripts/analysis/test_field_jitter.cjs
```

The CSV groups overlapping four-minute windows into one episode per
unit and counts large heading changes separately. See the
[cross-battle review](docs/research/audit/battle_sweep.md) for the sampling
rules and their limits. `fired` in a snapshot records only the most recent
simulation tick. The action label describes the current activity and can
change after that tick’s fire phase.

#### Tracing a position

```bash
python3 scripts/analysis/historical_coverage.py
battlesim run scenarios/cowpens.json --seed 1 --snap cowpens.jsonl --snap-every 60
python3 scripts/analysis/position_trace.py scenarios/cowpens.json --snap cowpens.jsonl --every 60 > cowpens.csv
python3 scripts/analysis/position_plot.py cowpens.csv --cmd militia -o militia.svg
```

The [example plot](docs/img/cowpens_position_trace.svg) places the two tracks on the same map.
The CSV identifies the map point's role, the relationship and the population used for the centre.
Dotted segments between reference points are unscored estimates. A parent's centre cannot locate
each of its units. New snapshots carry unrounded command centres, leader positions and a flag for
whether a fighting body remains. Older files can lack this information. A centre can jump when one distant
company rallies. The [two paired Cowpens videos](docs/research/audit/cowpens_video.md) follow
individual companies to distinguish changes in membership, orders, contact and movement.

#### Archived scores

Scores under the rules before `historical-v2`, and the dated status notes up to 2026-12-11, are kept in
[the status history](docs/research/status_history.md). They are not comparable with `historical-v3.7`.

---

## How the engine works

### Bodies, not tokens

Each **element** is a formed body: a maniple, a cohort, a hoplite taxis, a battalion, a squadron or a battery.
It has:
- a real **footprint**: frontage = files × file width, depth = ranks × rank spacing, both taken from drill
  manuals per formation;
- **men**, split between front ranks and rear bands;
- **morale**, **cohesion** (order in the ranks), **fatigue** (a physiological energy model) and **ammunition**;
- a **state**: formed, shaken, wavering, routing, rallying, broken or surrendered;
- a **command** in a hierarchy: army, wing, division, brigade.

Leaders are placed physically on the field and can be wounded, killed, captured or flee.

**The cell lattice (docs/design/lattice.md).** A body is built as a lattice of cells (drill
sub-units of about 60 foot or 30 horse, sized from frontage per man and ranks) bonded to their neighbours, in place
of one rigid box with eight front segments. The viewer already draws every body from its cells. Inside the engine,
`lattice_k` 3 moves a body by moving its cells: they bend round friends, the box is only their fit, and "held by a
friend" is how far the cells got against the step asked for. It is on by default (15 battles x 24 seeds +9.0
against the box, no invariant failures): loose men stand on their own ground among formed friends' cells and go back
through their intervals, and the cells of friends and of enemies are held apart, so lines touch but never cross.
Still to come: pushing through the bonds (rear ranks on the front, crush from packed cells), flanks covered by
bonded neighbours, per-cell facing and morale, formations as cell layouts, and removal of the segments and box
collision. Since 2026-12-13, hand contact is judged by the occupied files: two bodies exchange blows only where
their occupied cells meet, not where their fitted boxes do (docs/research/audit/occupied_contact.md).

### One tick (dt = 2 s by default)

1. **Command:** script entries fire (on a clock time or a condition; conditions such as `routed` or `fought` are
   latched events). For example, `{"fought_with":{"command":"a","enemy":"b","on":"flank_or_rear"}}`
   remains true once a subordinate of a touches b on that face. The optional face refers to b.
   Contact is recorded every tick even when scripts are polled less often.
   With `enemy_near`, an optional `enemy` command narrows both distance
   measures to that opponent and its subordinates. A `kind` filter still
   applies within this group. `{"on_order":{"command":"guard","kind":"hold"}}`
   requires a current hold order that has reached the units. Combine the
   two conditions with `all` to limit a response to the relevant phase.
   In a delivered light infantry attack,
   `"style": "shock"` orders the screen to close through its normal evasion.
   In [Austerlitz](scenarios/austerlitz.json), `zone_secured` requires both current
   control (over 75% of the standing troops inside) and a fraction of the named
   command's initial strength standing there (default 0.5). The ordinary
   `zone_held` condition still reads the last owner of an empty or contested zone.
   In [Hydaspes](scenarios/hydaspes.json), `departed_toward` lets Coenus act on a visible
   departure by the Indian horse. At each poll it counts the men advancing beyond the
   initial line toward Alexander, visible to at least one standing observer behind them.
   The fraction is relative to the selected arm's original strength. A condition on an arrival
   must also hold when the arrival time has passed. Orders are distributed down the hierarchy, and leaders move to their posts. The
   commander-in-chief rides with his household, which shields him according to the state of the press around
   it; a rumour of his death spreads, and is corrected when he shows himself. A command whose attack on a place is
   done, with nothing more for it in the plan, is sent on by its commander (if he is attacking) against the nearest
   enemy still in the field (`obj_taken_k`, on: 15 x 24 -0.7, not worse).
2. **Perception:** what each body can see is computed from line of sight over terrain, fog, darkness, smoke and
   dust blown into its face. A wood or village screens sight, except the patch the viewer or the target stands in
   (`los_own_k`). A body hidden behind its own side's bodies is not seen, and one first seen inside
   60 m catches its enemy by surprise. Bodies remember the last-seen position of an enemy that has gone out of
   sight. Threats to the flank and rear are evaluated geometrically; an enemy behind a body but still ahead of its
   army's front is the line it was sent against, a flank threat rather than a rear one.
3. **Tactics:** within its orders, each body chooses its target, facing, formation and mode: advance, hold,
   fire, charge, skirmish, evade, pursue, rally or withdraw.
   - Each charge run has one contest of nerve. Men without the will to close falter on a steady enemy, unless
     driven on (the lash) or recovering a thrown standard.
   - Foot whose assault is beaten off at low loss falls back, re-forms and comes again instead of routing.
   - Horse archers keep to bowshot, and javelin cavalry skirmish. Horse with no room to wheel fights it out.
   - Militia without bayonets retire by order, facing the enemy until clear of its charge.
4. **Movement:** gaits come from the energy cost of locomotion; terrain and slope cost energy and cohesion.
   - Every step goes through `World::displace`, capped at the body's pace and stopped at the first contact
     along its path.
   - Formed bodies dress on their neighbours and wheel at physical rates, and a line bends where a neighbour
     blocks its step back. Loose bodies turn on their own ground. A march held up by a formed friend halts behind it
     (`march_hold_k`), and ranked horse at the halt faces about by threes (`cav_about_k`). Behind a friend that is
     not its own line (another command's body at its post) it side-steps round that body's nearer open flank after
     half a minute (`sup_line_k`, on: 15 x 24 +0.4, not worse).
   - Passage of lines: light troops fall back through their own line as it closes, reliefs pass through the
     intervals, and formed foot opens lanes for its own horse going in to the charge.
   - Fugitives head for the intervals of a formed friend and look for a way round obstacles. Fugitives inside a
     friend put out of order only the files they stand among.
5. **Fire:** muskets, rifles, bows, crossbows, slings, javelins, roundshot and canister.
   - Hit chance comes from sourced test-firing curves.
   - Arrows wound by their energy against the armour they strike, and a shield covers its own side of the body.
   - Line of fire is masked by friendly bodies, per weapon trajectory.
   - Shot that cannot be answered harms morale more.
6. **Melee:**
   - **Contact geometry:** each pair of bodies in contact fights across the faces that touch.
   - **Lethality** is a per-matchup formula: weapon class, armour penetration against protection (hand blows
     against plate by their energy), reach, quality, cohesion and charge impulse. Fatigue takes little from a
     blow's power.
   - **Push** depends on depth and mass. Foot losing the shove loses order through its compression; packed men
     who cannot strike take harm they cannot answer.
   - **Tempo:** fights come in bouts and lulls, and bodies wrap round an overhanging flank. Each pair in melee
     is remembered until the two separate by more than 5 m or one stops fighting, so a pause or a short step back
     is not a fresh charge.
7. **Morale:**
   - **Drains:** losses, suppression, flank and rear threats (the added fear spread across the depth bands),
     contagion from visible fugitives, fatigue, being pushed back, and a line broken through (once per breach).
   - **Recovery:** helped by leaders and support behind.
   - **Shocks:** news of a disaster, such as the commander killed or an elite corps broken.
   - **Army break:** an army breaks when too large a share of its committed men are lost or fleeing (a routing
     body counts whole; a body under a withdraw order is no reserve). If both break, the one that broke first is
     beaten.
8. **Physiology and environment:** fatigue, heat strain, breath, and recovery of energy during lulls (at the
   unfed rate when the enemy is close). Wet ground dries by evaporation (FAO-56, from temperature, humidity, wind
   and sun).
9. **Surrender and pursuit:** pursuit losses depend on relative speed and armour; quarter is given or
   refused according to era and culture. Pursuit beyond the map edge is kept as a separate ledger of deaths,
   wounds and captures (`offmap_losses`). An order with `"pursue": false` holds the troops back, and a body under a
   move order follows up only a foe it was itself fighting (`move_follow_k`).

### Data

Unit types, weapons, formations and doctrines are defined per era in `crates/sim/data/`:

| Library | Period |
|---|---|
| `ancient.json` | Greek, Persian, Macedonian, Roman, Carthaginian, Indian |
| `medieval.json` | |
| `early_modern.json` | 1600–1660: pike and shot, tercios, harquebusiers |
| `linear.json` | 1700–1790: Prussian and Austrian linear armies, jaeger, hussars |
| `napoleonic.json` | |
| `acw.json` | |
| `common.json` | shared across eras |

Values carry their sources in the JSON or in `docs/research/params/`.

### Tuning switches

Every engine change lands behind a field in `crates/sim/src/tuning.rs`, so the old behaviour stays one setting
away. Most switches are named `<mechanism>_k`, where 0 is the old behaviour. A switch is adopted by flipping its
default after comparing paired runs over the whole suite. Check the mechanism against its sources,
watch for movement regressions and reject increases in physical violations. Compare runs with the
same score version, suite and seeds. The old significance thresholds predate the outcome limits.
Any run can override switches, and unknown keys are rejected:

```bash
BSIM_TUNE='{"repulse_k":0,"screen_k":0}' ./target/release/battlesim eval scenarios/hastings.json --runs 4   # the old behaviour
```

A scenario can also carry its own `"tuning"` block. There are 253 `_k` switches, and 35 of them are still off
by default. They are built and documented but were not adopted, and their reports say why. The list is under
[Switches that are off by default](#switches-that-are-off-by-default).

---

## Modelling principles

See `docs/design/modeling_principles.md`. In short:

1. **Outcomes are emergent.** Orders are scripted; routs, deaths and collapses are not.
2. **Formulas, not constants.** Rates are functions of the physical inputs that drive them: weapon against
   armour, formation, depth, fatigue, terrain, era, morale and time in contact. A bare number is allowed only
   as a unit conversion set once from a sourced anchor, or as a sourced physical quantity.
3. **One mechanism per cause, counted once.** No term may duplicate another, and no constant may exist to
   cancel another error. Systematic audits of the engine for such compensations are in
   `docs/research/audit/`.
4. **Every number cited.** About 50 parameter research notes are in `docs/research/params/`, each grading
   its quotes as verified, secondary or from memory.
5. **Never fit to battle totals.** Calibrate each matchup against sourced anchors. When fixing a mechanism
   lowers a score, trace the drop to the missing mechanism instead of hiding it.
6. **Inputs before mechanisms.** A divergence from history is first checked against the sourced inputs (troop
   state, ground, arrivals, deployment geometry), then fixed by a general mechanism behind a switch, adopted only
   if the suite, the realism audit and the physical invariants do not get worse.
7. **Root causes, not outcomes.** No event is made to happen at a set time or in a set way, and no trigger is
   re-keyed or re-timed because it gives the right result; an unsourced value is marked [U] and counted as debt.
   Every root-cause claim states its trace, seeds and counterfactual so that an adversarial reviewer can try to
   refute it (`docs/research/audit/hillclimb_review.md`, `adversarial_regate_report.md`).

---

## Research and documentation

| Path | Contents |
|---|---|
| `docs/VALIDATION.md` | Validation methodology and the root-cause log of past fixes |
| `docs/design/` | Design notes and modelling principles, the cell lattice (`lattice.md`) and the engine architecture (`engine_architecture.md`) |
| `docs/research/WORKSTREAMS.md` | The current work queues: combat and command, cross-battle movement, historical fidelity, playback |
| `docs/research/WORKFLOW.md` | Shared rules for sessions: adopting a switch, sourcing, the gate script |
| `docs/research/status_history.md` | The README's dated status notes from 2026-12-07 to 2026-12-11, archived |
| `docs/research/params/` | Sourced parameter notes, e.g. melee tempo (Sabin, verified), leader risk, compression and crush, armour masses, rout and pursuit, musket fire |
| `docs/research/conduct/` | How each battle was actually fought, from the primary sources |
| `docs/research/grading/` | The checkpoint proposals for each battle |
| `docs/research/terrain_sources.md`, `land_cover.md` | Where each map's elevation comes from (GLO-30, lidar, landmarks, corrections), and the land cover: Craan's Waterloo outlines, footing, parked patches |
| `docs/research/BATTLE_TODO.md` | The running per-battle list of what still diverges from history, with owners and status |
| `docs/research/audit/` | The v3.7 scores and scoring risks (`judging_review.md`, `scoring_risks.md`), the latest matched engine results (`queue_engine.md`, `engine_scenario_effects.md`), compensation audits (combat, morale, constants), the adversarial review of the hillclimbing (`hillclimb_review.md`) and its re-gates (`adversarial_regate_report.md`), the fix reports (cohesion, passage of lines, repulse, leader post, drying and more) and the phase-by-phase history matches, `circ_<battle>_report.md` |
| `docs/research/*_report.md` | Battle deep dives: Marathon, Leuctra, Hydaspes, Cannae, Pharsalus, Hastings, Agincourt, Carrhae, and others |
| `heldout/` | The held-out validation set and its results (maintained by a separate agent) |

---

## Debugging a battle

When a run diverges from history, the workflow is: trace, find the mechanism, compare it with how real
troops behaved, and fix the model.

**Formation audit:** `scripts/analysis/formation_audit.py DIR [--battles=..] [--dump=F]` reads `battlesim run --snap`
records (`<battle>_<seed>.jsonl[.gz]`) and flags every formed body out of the fight that stands far from it, queued
behind a friend, or facing off the enemy's front, with why (its order, mode, sup_hold, scripted orders still to
come), separating sourced reserves, stations and exceptions from faults; per side it measures the two fronts
(parallelism, holes, bodies set back, share of men in the front, second line, queued) at t=0 and through the fight,
and tests the sourced exceptions (Leuctra's refusal, Cannae's crescent and wheel, Zama's horse, Pharsalus' lines)
(docs/research/audit/formation_audit_report.md). A wheel is tested per wing, signed inward (two wings turning toward
each other cancel in a single mean), with the share of the wheeling body's contacts that strike the enemy off his
front (Cannae base: 34.5 deg, 0.51; held by the friend-held advance, report 5.2). Leuctra's refusal is formed in the
advance (Diod. 15.55.2, Plut. Pel. 23.1), so the test expects a straight line at t=0 and the right held back in the
fight (6 m / 250 m).

**Physical-realism audit:** `scripts/analysis/realism_audit.py F.jsonl --every=SECONDS [--detail]` checks a
battle record for things that cannot happen on a real field, whatever the score. It runs over all 15 battles in
about 7 s, and no change is adopted if it makes these numbers worse. It reports, per snapshot:
- friends standing on each other's ground, and the subset crossing in an X, counted as `battlesim inv` counts
  them (close-order footprints deeper than 0.25 m; elephants and chariots by their beasts, a loose body of men
  when its close-order friends leave it too little ground: `ovl_beast`, `ovl_loose`; snapshots to 0.1 m and
  0.1 degree, `docs/research/audit/open_order_report.md`);
- enemy bodies interpenetrating outside melee;
- fugitives running through a formed enemy body;
- bodies near the enemy facing more than 60° away from it (`face_pct`, `face2_pct`; `face3_pct` is the physical aspect's measure);
- bodies in melee with no enemy within 25 m;
- idle bodies sliding;
- route columns wider than deep;
- teleports;
- visual defects (`docs/research/audit/visual_defects.md`):
  - `detached`: formed bodies more than 1 km from the rest of their command;
  - `flee_into`: fugitives running onto a formed enemy;
  - `offmap`: formed bodies standing off the map edge;
  - `thin`: close-order bodies in fewer than half their formation's ranks.

**Physical invariants** (`crates/sim/src/phys.rs`): every change of a body's position goes through
`World::displace`, which caps it at the body's pace for the tick (gait for its state, formation, fatigue, ground)
and stops it at contact with a formed body, and a formed body at contact with an enemy fugitive crowd or loose
body (`fug_solid_k`); leaders ride at most at a gallop. `battlesim inv F.json --seed N
[--examples]` runs one battle with the checker on and prints the counts by cause (displacements over the cap,
leaders, friends standing on each other's ground (`friend_cls`: close order, beasts, loose men), friends inside
each other for over a minute, formed enemies inside each
other outside melee, fugitives inside a formed enemy body: `fug_in`, the eval's `rout_thru` checked every tick,
with `fug_onset` saying what put them there) and the documented exceptions (arrival and leaving the map, relief through the intervals,
a loose body passing through a friend's line, the scenario's own t = 0 layout). A body's ground is its occupied footprint
(`World::occ`): its rectangle in close order; in an elephant or chariot line each beast or car on its own 3 x 6 m or
3 x 5 m, the interval between them free ground that friends pass through (`occ_k`); a loose body of men on the ground
its close-order friends leave it, at 0.9 x 1.0 m a man (`docs/research/params/open_order_footprint.md`). The whole suite, 15 battles and every micro test at seeds 1-4, and the 15
battles again under the command-fix switch set (about 20 min on 4 cores):

```bash
cargo test --release -p battlesim --test physical_invariants -- --ignored --nocapture
```

**Battle record:**
- `--snap F.jsonl` writes every body's position, facing, men, state and contact widths at a fixed interval, plus all events.
- `scripts/analysis/snap_summary.py F.jsonl --every 10 [--cmd ID] [--els]` summarises a record.

**Debug environment variables** (set to a unit name, or `1`):

| Variable | Prints |
|---|---|
| `BSIM_DEBUG_MOR` (with `BSIM_MOR_ALL`) | The morale-drain vector |
| `BSIM_DEBUG_MELEE` | Melee pairs |
| `BSIM_DEBUG_MTERMS` | Every factor of every melee pair's casualty rate, each tick (melee_rate_report.md) |
| `BSIM_DEBUG_CHARGE` | Charge tests |
| `BSIM_DEBUG_FIRE` | Every shot, with masking and geometry factors |
| `BSIM_DEBUG_LEADER` | Leader risk |
| `BSIM_DEBUG_ARMY` | Army-break state |
| `BSIM_DEBUG_COVER` | Shield cover |
| `BSIM_DEBUG_EL` | Per-unit perception |
| `BSIM_DEBUG_PURSUIT` | Pursuit |
| `BSIM_DEBUG_FACE` | Every facing-away sample of the physical aspect, with the fields to classify it, and each command-level change of front (`cof_k`) |
| `BSIM_DEBUG_COF` (a command id) | That command's change-of-front threat survey |
| `BSIM_DEBUG_OCC` | Beasts and friends standing on each other: the ways out tried, and each new overlap with both bodies' moves |
| `BSIM_DEBUG_DISP` | Each disposition keyframe: measured centre, facing, spread, frontage, depth and the z per component |
| `BSIM_DEBUG_CAS` | Every casualty, with its cause (used to split on-field and off-field pursuit losses) |
| `BSIM_DEBUG_ROUTLOSS` | Every rout: time, loss share, starting morale and minutes in melee |
| `BSIM_ORDLOG`, `BSIM_ARMYLOG` | Order delivery and the army-break state over time |

Other `BSIM_DEBUG_*` switches (for example `LAP`, `GIVE`, `LULL`, `PRESS`, `SURRENDER`, `RELIEF`, `IDLE`) trace one
mechanism each; grep `crates/sim/src` for the name.

**Audits beside the judge** (they read recordings or run the engine and never change a score):
- `cargo run --profile fastrel -p battlesim --example rout_audit -- scenarios/hastings.json 2` reads the rout
  checks the same way the judge does, and `scripts/analysis/rout_claims.py` compares its output with the 50
  historical rout claims;
- `scripts/analysis/occupied_contact.py` measures the closest occupied files before combat;
- `scripts/analysis/battle_changes.py` and `battle_attribution.py` compare two builds on matched seeds, splitting
  on-field deaths, off-field deaths, captures and surrenders;
- `scripts/analysis/guard_retreat.py`, `howard.py`, `cannae_exits.py` and `cannae_flanks.py` trace single
  episodes at Leuctra, Cowpens and Cannae;
- `scripts/analysis/scoring_risks.py` flags checks that read the same observation.

Each has a `test_*.py` next to it (`python3 -m pytest scripts/analysis`).

**Profiling:** `cargo build --release -p battlesim-cli --features prof`, then
`BSIM_PPROF=out.svg battlesim run ...` writes a flamegraph.

---

## Heavy runs on a pod

Full-suite evaluations and A/B tests run on a RunPod machine through a small job queue (`scripts/runpod/`; see
its README):

| Script | Purpose |
|---|---|
| `podsuite.sh <label> [runs] [ENV] [glob] [seed0]` | Queue a whole-suite eval of local HEAD plus the uncommitted diff |
| `podab.sh <label> '<tune json>'` | Paired final fidelity changes on four seeds. Set `POD_AB_SEEDS` to 8, 16 or 24 for more stages |
| `podq.sh` | Show the queue |
| `podget.sh A B` | Compare two results |
| `podwait.sh` | Wait for a label to finish |
| `podfull.sh` | Fetch full per-scenario output |
| `podcancel.sh` | Cancel queued jobs |

The pod (16 cores) runs one job at a time on all its cores: one `battlesim eval` process per job pools every
(scenario, seed) run, and the binary is cached per commit and patch, so an A/B's base and variant build once.
The pod's address comes from the `RUNPOD_TERM_URL` environment variable or an untracked local config file.
It is never committed.

---

## Repository layout

```
crates/sim/src/    engine: world.rs (state), sim.rs (tick loop), command.rs, tactics.rs, movement.rs,
                   lattice.rs (cells), combat.rs, firegeo.rs, graze.rs, morale.rs, physio.rs, terrain.rs,
                   env.rs, spatial.rs, geom.rs, phys.rs (physical invariants), path.rs, relation.rs,
                   scenario.rs, fidelity.rs (scoring), tuning.rs (switches)
crates/sim/data/   unit types, weapons, formations and doctrines per era
crates/sim/tests/  integration tests: mechanism fixtures, scoring rules, physical invariants
crates/sim/examples/ rout_audit.rs (rout observer)
crates/cli/        battlesim command-line tool (run, timeline, eval, inv, bench)
crates/wasm/       WebAssembly bindings for the viewer
web/               PixiJS viewer (app.js, renderer.js, terrain.js, sim-worker.js, playback.js, ...) and tests/
scenarios/         15 battles, terrain/, and tests/ with 61 micro tests
scripts/           build_web.sh, eval_all.sh, compare.sh, analysis/ (audits and reports), gate/ (adoption
                   gate), runpod/ (pod job queue), terrain/ (elevation and land cover)
docs/              validation, design, research, screenshots (docs/img)
heldout/           held-out validation battles and results
```

## Status

*As of 2026-12-13 (`87a6c48`). Earlier dated notes, from 2026-12-07 to 2026-12-11, are in
[the status history](docs/research/status_history.md). They use older scoring rules and older switch defaults.*

### Current fidelity

These are the latest full-suite scores. The judge is `historical-v3.7`, and the
[v3.7 review](docs/research/audit/judging_review.md) scored every battle at seeds 1–4 on engine `b942990`.
"Weighted" is the score before outcome limits, and "Final" is the reported battle fidelity. Across the 15 training
battles the **weighted mean is 71.4** and the **final fidelity is 34.4**. No battle reaches 85. The final score is far below the weighted score because outcome limits
bound 52 of the 60 runs. Almost all of these limits are death or capture counts that miss the sourced band by a
wide margin.

| Battle | Weighted | Final | Limiting check (runs of 4) |
|---|---:|---:|---|
| Marathon | 81.0 | **76.4** | `mar_greek_killed` (2) |
| Waterloo | 69.2 | **69.2** | none |
| Gaugamela | 78.0 | **60.6** | `per_losses` (3) |
| Austerlitz | 64.1 | **48.8** | `loss_french` (4) |
| Hydaspes | 64.4 | **44.6** | `hyd_ind_killed` (3) |
| Hastings | 58.5 | **32.7** | `en_losses` (4) |
| Cynoscephalae | 77.1 | **31.9** | `cyn_mac_killed` (4) |
| Pydna | 84.2 | **25.7** | `pyd_mac_killed` (4) |
| Cannae | 65.7 | **25.1** | `rom_killed_livy` (4) |
| Pharsalus | 80.9 | **24.9** | `pom_killed` (4) |
| Thermopylae | 75.9 | **24.5** | `spartans_killed` (4) |
| Agincourt | 78.4 | **21.7** | `fr_killed_total` (4) |
| Zama | 69.0 | **18.0** | `zm_rom_killed` (1), `zm_car_killed` (3) |
| Cowpens | 62.4 | **7.5** | `cp_br_captured` (4) |
| Leuctra | 62.6 | **4.6** | `lacedaemonian_wing_dead` (4) |
| **Mean** | **71.4** | **34.4** | outcome limits bound 52 of 60 runs |

The five validation battles average 40.5 final (Leuthen 72.5, Adrianople 57.9, Rocroi 41.3, Carrhae 28.4,
Bannockburn 2.4). Only Rocroi is independent of tuning ([validation history](heldout/README.md)).

The [scoring audit](docs/research/audit/scoring_risks.md) explains where a higher score can mislead:
- a capped run hides changes in the weighted score;
- one observation can be counted by several checks (Leuctra, Pharsalus);
- a correct total can hide the wrong split between deaths and prisoners (Waterloo, Austerlitz);
- some casualty targets contradict each other (Gaugamela);
- doing nothing can earn credit twice (Pydna, Thermopylae).

### Latest per-battle changes

Changes since that run: final fidelity on the latest engine, `4a63a73`, against the build before it ([queue_engine.md](docs/research/audit/queue_engine.md)). No checkpoint, weight, loss rate or
outcome limit changed between the two.

| Battle | Seeds | Before | After | Change |
|---|---|---:|---:|---:|
| Hastings | 1 | 12.39 | 37.73 | +25.34 |
| Pharsalus | 1 | 12.90 | 38.13 | +25.23 |
| Cynoscephalae | 1 | 27.71 | 28.45 | +0.74 |
| Agincourt | 1 | 18.44 | 23.24 | +4.80 |
| Cannae | 1 | 19.10 | 22.49 | +3.39 |
| Cowpens | 1–80 | 14.93 | 17.17 | +2.24 |
| Leuctra | 1–80 | 8.38 | 7.38 | −1.00 |

The two kinds of row are not equally reliable:
- **The single-seed rows** compare `aba6061` with `4a63a73` on seed 1 only. They show what happened in one run,
  not a mean. Most of the Hastings and Pharsalus gain comes from off-field pursuit deaths, which the new loss
  ledger now records (English 59 → 482, Pompeian 31 → 535). At seed 2 Agincourt fell from 21.32 to 18.24.
- **The 80-seed rows** compare `4a63a73` with the previous matched build. Both 95% paired bootstrap intervals
  include zero (Leuctra −4.01 to +1.94, Cowpens −1.68 to +6.30). The uncapped weighted scores were Leuctra
  66.94 → 65.79 and Cowpens 66.99 → 67.43.

The full suite has not been re-run on `4a63a73`, so the table above is still the current four-seed picture.

### What changed on 2026-12-13

About 45 commits after the v3.7 baseline (`5da6d43`). All engine changes are general rules. No battle-specific
exceptions, loss rates or grading changes were added.

- **Contact by occupied cells.** A frontal exchange needs the occupied files to meet, not only the fitted boxes.
  Before, the reference build credited 17,099 of 24,184 exchanges across gaps of more than 2.75 m. Now it credits
  none ([occupied contact](docs/research/audit/occupied_contact.md)). Free files return at walking pace, and a
  reopening wing advances by at most one walking step. Displaced ranks close an empty corner. Complete rear ranks
  are kept through attrition, and a mounted line keeps a complete row when one loss would leave a lone cell behind.
- **Charges.** Every active melee pair is remembered until the two bodies separate by more than 5 m or one stops
  fighting. A pause, a switch of attention or a short step out of the fight no longer counts as a fresh charge.
  A charge that breaks its target before contact gets only a limited follow-up. An infantry charge with a clear
  path continues when a nearer enemy is screened by friends.
- **Orders and movement.** An ordered march checks an approaching enemy front before it turns away. Infantry no
  longer reverse repeatedly toward a distant enemy that is already pinned in melee. Formed infantry do not follow
  retiring screens beyond their assigned ground. Blocked horse re-forms at the halt instead of turning back
  repeatedly. Occupied flanks hold through a pause in the melee. Corner exits are kept apart, and simultaneous
  pursuits are settled at shared intercept times. Pursuit losses fall only on fugitives the pursuer can reach. A
  partly regrouped counterattack keeps its ordered company posts.
- **Morale.** The added fear of a flank threat is spread across depth bands, while direct blows still fall on the
  fighting ranks.
- **Scenarios.** At Leuctra the Theban column is now directed at the king's troops as both lines advance. Cowpens
  keeps its original orders after their effects were isolated from screen pursuit. Zama's chief-division command
  assignment was built (`chief_division.rs`), but the scenario leaves it off because it missed the collapse window
  in every trial.
- **Measurement.** Runs record exact off-field pursuit deaths, wounds and captures
  (`run_scores[].sides[].offmap_losses`, and the last snapshot). Several new audits sit beside the judge without
  changing it:
  - [50 historical rout claims](docs/research/audit/rout_claims.md), checked by an observer that reads the same
    moments as the judge (`crates/sim/examples/rout_audit.rs`);
  - the [Leuctra guard trace](docs/research/audit/guard_retreat.md);
  - [Howard's orders at Cowpens](docs/research/audit/howard.md);
  - matched engine-versus-order comparisons
    ([engine and scenario effects](docs/research/audit/engine_scenario_effects.md)).

  The web tests now check that scheduled orders are delivered across skipped ticks, zoom changes and worker
  playback.

**Behind the [latest per-battle changes](#latest-per-battle-changes).** At Leuctra the column reached combat in 79 of 80 runs. The
Spartan army broke on time in only 6, and the median Lacedaemonian wing loss was 1.2–1.6% killed against a sourced
36–50%. **The historical collapse is still missing.** At Cowpens, Washington reached the 17th in 54 runs (39
before), and British captures limited the score in all 80. On the 61 micro tests, hard invariant violations stayed
at zero. Internal cell overlap fell from 2.20% to 1.30%, and unjustified idle time fell from 460 to 380
body-minutes. Facing reversals rose from 2.16 to 2.47 per body-hour.

### What's next

The [work queues](docs/research/WORKSTREAMS.md) list each investigation with its reproduction and acceptance test.
The top items:
1. **Leuctra collapse.** Compare matched breaks with stands at similar pressure: files fighting, displacement,
   rear cohesion, the king's exposure and what happens to the men after the break. In seed 4 the guard waited 99
   minutes behind a neighbour before its first charge.
2. **Repeated charges.** Five control replays (Hastings, Cowpens, Agincourt) still have 14 repeat charges within
   8 s, and three of them caused breaks.
3. **Flight claims.** 19 of the 50 claims call for actual flight, and 7 of those still lack direct replay coverage.
4. **Cowpens.** Trace all 80 order sequences for the 71st and Howard, and the 17th Dragoons' giving-ground signal.
5. **Cannae.** The riverbank corridor still has stuck pursuers. Joint pressure on the front, both flanks and the
   rear lasts at most 66 s, and Roman deaths are far short of the sources.
6. **Scoring.** Give each observation one budget, match casualty populations and cutoffs to the sources, and
   freeze the next scoring version before comparing engine changes
   ([historical fidelity queue](docs/research/WORKSTREAMS.md#historical-fidelity-queue)).

Movement and playback have their own queue
([playback and movement](docs/research/WORKSTREAMS.md#playback-and-movement-queue)). The
[engine design](docs/design/engine_architecture.md) describes how orders, formations and occupied cells share
responsibility for movement. The [playback measurements](docs/research/audit/playback_report.md) cover the
worker, WebGPU and WebGL, and the cost of running at 60× and 100×.

### Switches that are off by default

`crates/sim/src/tuning.rs` has 253 `_k` switches. These 35 are off (0) by default. Each is built and documented in
its field comment, and most have a report in `docs/research/audit/` explaining why it is off:

| Area | Switches |
|---|---|
| Melee and push | `depth_phys_k` (Fruin's depth law, would replace `depth_k`), `rush_k`, `cleft_k`, `safety_k`, `engage_k`, `lull_hold_k`, `respite_k`, `win_rec_k`, `helpless_geo_k`, `abreast_room_k`, `exchange_give_k`, `press_order_k` |
| Facing and lines | `second_front_k`, `sf_locked_k`, `lap_wheel_k` (waits on `tests/second_front.rs`), `line_face_k`, `line_charge_k`, `dress_abreast_k`, `cof_k`, `order_face_k` |
| Orders and arrangement | `keep_arr_k`, `keep_dress_k`, `hold_station_k`, `unwilling_stick_k`, `withdraw_slot_k`, `skirm_advance_k` |
| Morale and leaders | `last_stand_k`, `last_wounded_k`, `chief_rally_k`, `lead_size_k`, `lead_harness_k` |
| Fire, pursuit and other | `fire_ranks_k`, `pursuit_anchor_k`, `flight_wind_k`, `eleph_crew_k` |

Opt-in levels above the default also exist. Examples are `rally_k=2` (reuses a verified layout when a
follow-up arrives after a rally), `route_march_k=2` and `recharge_k=2` (a contact-based charge cooldown). Each
needs matched historical checks before adoption. The rules for adopting a switch are in
[WORKFLOW.md](docs/research/WORKFLOW.md).

### Known problems

- **Casualties.** Losses are too low almost everywhere (see the limiting checks above). Cannae averages about
  9,700 Roman dead against a sourced minimum of about 38,500, and Leuctra's Spartan wing loses about 1.5%.
- **Collapses.** Army breaks come at the wrong time or not at all. The Spartan army at Leuctra breaks on time
  in only 6 of 80 runs. At Hastings, seed 1, the English army broke 160 minutes earlier on `aba6061` than on the
  v3.7 baseline, and the latest build moves the break only three minutes later
  ([queue_engine.md](docs/research/audit/queue_engine.md)). The graded window is 16:00–18:30.
- **Flank and rear strokes.** The pocket at Cannae, Coenus at Hydaspes and the tribune at Cynoscephalae rarely
  land on the right face before the army break.
- **Movement.** Internal cell overlap, repeated turns and long waits behind friends remain. The per-battle
  history of these problems is in `docs/research/BATTLE_TODO.md` and the `circ_<battle>_report.md` files.
