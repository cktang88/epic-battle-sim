# Epic Battle Sim

A large-scale, research-driven simulation of historical battles from Marathon (490 BC) to Waterloo (1815).
Every soldier is accounted for, every number has a source, and **outcomes are emergent**: a scenario
scripts only what the commanders actually ordered, and the engine works out what happens when tens of
thousands of men with real weapons, armour, formations, fatigue and fear collide on real ground.

- **Engine:** Rust (`crates/sim`, about 27k lines), deterministic per seed, parallel with rayon.
- **Front ends:** a command-line tool (`crates/cli`) and a WebAssembly build (`crates/wasm`) with a PixiJS
  viewer (`web/`).
- **Validation:** 15 real battles plus 61 micro tests, graded against sourced historical checkpoints by Monte
  Carlo, plus a separate validation set with [documented prior use](heldout/README.md).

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

#### Archived scores before historical-v2

The [earlier breakdown](docs/research/audit/fidelity_breakdown.md) and the following 24-seed
measurements used the earlier scoring rules. At `70fa4d7` the mean was 79.5, up from 78.6.
The [combined switch report](docs/research/audit/combined_switches_report.md) describes that comparison.

| Battle | Fidelity | Change | | Battle | Fidelity | Change |
|---|---|---|---|---|---|---|
| Thermopylae | 89.1 | +0.9 | | Cynoscephalae | 79.5 | +1.1 |
| Marathon | 86.0 | +0.8 | | Leuctra | 79.1 | +2.9 |
| Agincourt | 84.4 | +3.3 | | Cannae | 75.5 | -0.7 |
| Gaugamela | 83.5 | +1.2 | | Hydaspes | 75.5 | +0.7 |
| Pydna | 82.8 | -0.5 | | Austerlitz | 74.6 | -2.5 |
| Waterloo | 81.5 | +0.4 | | Cowpens | 69.9 | +2.7 |
| Pharsalus | 81.1 | -0.1 | | Hastings | 68.6 | +1.8 |
| Zama | 80.9 | +0.5 | | **Mean** | **79.5** | **+0.9** |

Under the previous defaults (3427178, the same seeds): By aspect (suite means): setup 97.0, event 93.1, physical 92.5, objective 92.1, losses 77.0, position 75.3,
leaders 74.9, contact 67.1, disposition 59.8. The worst single checkpoints are Hastings' English break (never in its
16:00-18:30 window: 5.4 points of that battle), Cleombrotus falling at Leuctra (3.4), Hydaspes' Indian foot at 09:00
(3.2), Hastings' long assault (3.2) and the tribune's position at Cynoscephalae (3.0).

Held-out mean was 68.4 at a087603 (8 runs each; not re-run for this table; Adrianople 89.6, Carrhae 73.7, Leuthen 71.1,
Rocroi 56.2, Bannockburn 51.5), down from 74.2 in the previous table (4 runs each). The held-out battles were meant never
to be tuned on, but Carrhae, Adrianople, Leuthen and Bannockburn are contaminated: engine changes were adopted or
designed on their scores (9371813, 938d577, 1f99e92, bb2180c) and their scenarios were edited in the main loop
(e6af7e8, 6439264). Read their scores as training-adjacent; see heldout/README.md.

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

**The cell lattice (in progress, docs/design/lattice.md).** A body is being rebuilt as a lattice of cells (drill
sub-units of about 60 foot or 30 horse, sized from frontage per man and ranks) bonded to their neighbours, in place
of one rigid box with eight front segments. The viewer already draws every body from its cells. Inside the engine,
`lattice_k` 3 moves a body by moving its cells: they bend round friends, the box is only their fit, and "held by a
friend" is how far the cells got against the step asked for. It is on by default (15 battles x 24 seeds +9.0
against the box, no invariant failures): loose men stand on their own ground among formed friends' cells and go back
through their intervals, and the cells of friends and of enemies are held apart, so lines touch but never cross.
Still to come: pushing through the bonds (rear ranks on the front, crush from packed cells), flanks covered by
bonded neighbours, per-cell facing and morale, formations as cell layouts, and removal of the segments and box
collision.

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
   - **Tempo:** fights come in bouts and lulls, and bodies wrap round an overhanging flank.
7. **Morale:**
   - **Drains:** losses, suppression, flank and rear threats, contagion from visible fugitives, fatigue,
     being pushed back, and a line broken through (once per breach).
   - **Recovery:** helped by leaders and support behind.
   - **Shocks:** news of a disaster, such as the commander killed or an elite corps broken.
   - **Army break:** an army breaks when too large a share of its committed men are lost or fleeing (a routing
     body counts whole; a body under a withdraw order is no reserve). If both break, the one that broke first is
     beaten.
8. **Physiology and environment:** fatigue, heat strain, breath, and recovery of energy during lulls (at the
   unfed rate when the enemy is close). Wet ground dries by evaporation (FAO-56, from temperature, humidity, wind
   and sun).
9. **Surrender and pursuit:** pursuit losses depend on relative speed and armour; quarter is given or
   refused according to era and culture. An order with `"pursue": false` holds the troops back, and a body under a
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

A scenario can also carry its own `"tuning"` block. Switches still off by default (for example `last_stand_k`,
`chief_rally_k`, `keep_arr_k`) are built and documented, but were not adopted; their reports say why.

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
| `docs/design/` | Design notes and modelling principles |
| `docs/research/params/` | Sourced parameter notes, e.g. melee tempo (Sabin, verified), leader risk, compression and crush, armour masses, rout and pursuit, musket fire |
| `docs/research/conduct/` | How each battle was actually fought, from the primary sources |
| `docs/research/grading/` | The checkpoint proposals for each battle |
| `docs/research/terrain_sources.md`, `land_cover.md` | Where each map's elevation comes from (GLO-30, lidar, landmarks, corrections), and the land cover: Craan's Waterloo outlines, footing, parked patches |
| `docs/research/BATTLE_TODO.md` | The running per-battle list of what still diverges from history, with owners and status |
| `docs/research/audit/` | Compensation audits (combat, morale, constants), the adversarial review of the hillclimbing (`hillclimb_review.md`) and its re-gates (`adversarial_regate_report.md`), the fix reports (cohesion, passage of lines, repulse, leader post, drying and more) and the phase-by-phase history matches, `circ_<battle>_report.md` |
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
crates/sim/        engine: world.rs (state), sim.rs (tick loop), command.rs, tactics.rs, movement.rs,
                   combat.rs, firegeo.rs, morale.rs, physio.rs, terrain.rs, env.rs, spatial.rs, geom.rs,
                   phys.rs (physical invariants), path.rs, scenario.rs, fidelity.rs (scoring), tuning.rs
crates/sim/data/   unit types, weapons, formations and doctrines per era
crates/cli/        battlesim command-line tool (run, timeline, eval, inv, bench)
crates/wasm/       WebAssembly bindings for the viewer
web/               PixiJS viewer (index.html, app.js)
scenarios/         15 battles, plus tests/ with 45 micro tests
scripts/           eval_all.sh, compare.sh, build_web.sh, analysis/, runpod/
docs/              validation, design, research, screenshots (docs/img)
heldout/           held-out validation battles and results
```

## Status

### Historical fidelity and movement

The [v3.7 review and scores](docs/research/audit/judging_review.md) cover all 15 training
battles and five separate validation battles. The [scoring audit](docs/research/audit/scoring_risks.md)
shows repeated observations and outcomes that hide other changes. See the [historical queue](docs/research/WORKSTREAMS.md#historical-fidelity-queue)
for the next discrepancies to investigate.

### Movement and playback

The [work queue](docs/research/WORKSTREAMS.md#playback-and-movement-queue) tracks the next
replays and the [engine design](docs/design/engine_architecture.md) describes how orders,
formations and occupied cells share responsibility for movement. The current defaults keep
withdrawal destinations separate, follow terrain detours and protect later orders from delayed
follow-ups. The [playback measurements](docs/research/audit/playback_report.md) cover the
worker, WebGPU and WebGL, and the cost of running at 60× and 100×.

Three movement trials remain opt-in. `skirm_advance_k=1` keeps loose infantry screens with
their cells and routes them around blocked lines. Level 2 also constrains the position of
mounted screens. `withdraw_slot_k=1` changes how a returning company takes its place in a
withdrawal. `rally_k=2` reuses a verified layout when a follow-up arrives after a rally.
Each needs historical checks beyond the small movement tests.

**Done on 2026-12-11 (all on by default unless marked off):**

- **Invariants:** 0 violations in 60 runs. `cmarch_room_k`: a countermarch no longer turns into a formed body.
- **Fugitives:**
  - `router_geo_k` 2: fugitives disorder only the files they stand among, swept at their speed relative to them.
  - `flee_clear_k`: fugitives take the clearest bearing instead of running onto the enemy.
  - `map_edge_k`: beaten armies leave the field, and formed bodies stay on the map (0 off the map in 30 runs).
- **Army break:**
  - `chief_wing_k`: no general retreat while the chief's own division holds.
  - Zama horse fixes; the horse-return test is un-ignored (it fails again on main: on the TODO list).
- **Facing:** `turn_commit_k` (wiggling units): turn reversals 26.8 -> 8.5 per body-hour.
- **Cannae centre:**
  - `strike_room_k`: the Cannae crescent yields and turns concave.
  - `abreast_room_k` and `exchange_give_k` (bend without breaking): built but OFF, waiting on traces.
- **Flank lapping:** `lap_wheel_k`: built but OFF; tests/second_front.rs must pass first.
- **Idle units:**
  - `sup_pass_k`: an attack march passes a friend holding its post.
  - `obj_next_k`: a command that took its objective marches to the fighting (idle on objectives -75%).
- **Skirmishers:** `skirm_retire_k`: skirmishers retire through the intervals and re-form behind.
- **Thin bodies:** `wedge_depth_k` and a formation-change bug fix (no more 271 x 1 m lines at Waterloo).
- **Bugs fixed:**
  - Weather tables read 0 past their end, so Austerlitz saw 30 m all day.
  - A rally hold never lifted.
  - Stale labels in the viewer.
- **Silence in the sources is not an order** (WORKFLOW.md): 195 scenario holds audited.

**Defect counters to hillclimb on:**
- in `battlesim eval`:
  - idle and targeting minutes;
  - facing reversals, rotation and line discordance;
  - enemy overlap and flank lap;
- in `scripts/analysis/realism_audit.py`: detached, flee_into, offmap, thin and rally_near.

Ranked visual defects: [docs/research/audit/visual_defects.md](docs/research/audit/visual_defects.md).

**Fidelity at 4 seeds** (fidelity_log.md): 77.4 at 04:34, then **76.1** at 06:11 (08b5798), after all of the above.

| Battle | Change |
|---|---|
| Cowpens | -8.5 |
| Hastings | -7.9 |
| Cynoscephalae | -5.2 |
| Pharsalus | -4.2 |
| Leuctra | +3.2 |
| Pydna | +2.4 |

These drops are not traced yet and are first on the TODO list. Per the adoption rule the switches went on because
they are correct and tested, and score is information only. The visible behaviour is much closer to the sources,
but the score has not caught up.

### Course correction (2026-12-09): where the points actually go

Mean fidelity rose only +1.2 in the week to 2026-12-09 (78.3 -> 79.5), against a lot of combat-engine work. The
eval's own breakdown shows why (docs/research/audit/where_points_go.md): of the points lost per battle,
**disposition is 37% and contact timing 29%** (where armies stand and face, who meets whom and when). Losses
are 12%, objective 6% and leaders 6%. Push, crush, recovery and army-break work only moves that last quarter. The
largest single errors:
- first contact 25-90 min early (approach runs too fast);
- reserve and flank strokes that never land (Coenus at Hydaspes, the fourth line at Pharsalus, the Russian Guard at
  Austerlitz, Agincourt's rear charge);
- facings near 180 deg wrong at disposition checks.

**New program (user, 2026-12-09): build it right, accept a temporary fidelity loss.** Score gates no longer
decide adoption (docs/research/WORKFLOW.md):
- Every off switch that is a correct, sourced mechanism is debugged and switched on: it does what it says, every
  battle it moves is traced, inv is 0 and tests pass.
- Wrong and dead switches are deleted.
- Unsourced multipliers, per-unit and per-scenario compensations and timing crutches are removed
  (docs/research/audit/fudge_inventory.md).
- A mechanism that really applies only to some armies is scoped by a sourced era, culture, troop or weapon
  attribute in the data, never by battle.

The six sessions split the switches between them (docs/research/WORKSTREAMS.md):

| Session | Area |
|---|---|
| S1 | fudges |
| S2 | holding and fugitives |
| S3 | morale and the army break |
| S4 | push and melee |
| S5 | movement and facing |
| S6 | fire, ground and dead switches |

Expect the fidelity table to dip before it rises. It is re-measured as the program lands.

**Switched on under the new rule:**
- `pack_push_k` (S4, 7b0cd9a): packing takes a foot body's blows, not its weight in the shove (Fruin; Polybius
  3.115.5). At Cannae the hastati's push had fallen 46 -> 2 in 7 minutes under the packing its own loss caused.
  Smoke 15 x 2 mean 81.0 -> 79.9 (Thermopylae -7.1, traced). docs/research/audit/cannae_exchange_report.md 7.
- Bug fix with it (7008baa): a change of formation reads an elephant or chariot body by its beasts, as inv does.
- `near_level_k` (S4, bc22195): Cannae's Libyans wheel only once the Roman foot stand level with them (Polybius
  3.115.8); only Cannae reads it.
- `klisis_k` (S4, 5d4421e): a deep block standing in its order faces to the flank man by man on its own ground
  (Asclepiodotus 10.2); its scope bug (it fired on columns on the march and at the charge) fixed first (56a9944).

### Where things stand (2026-12-07)

Mean battle fidelity 79.5 over 15 battles x 24 seeds (table above). Three battles are at 85 or above
(Thermopylae 89.1, Marathon 86.0, and Agincourt is close at 84.4); the goal is all fifteen. The lowest are Hastings
(68.6), Cowpens (69.9), Austerlitz (74.6), Cannae (75.5) and Hydaspes (75.5).

**Switched on 2026-12-09 (70fa4d7).** The sets that had passed the score gate alone but were held by the audit
rule, together with footing, were gated as one set: +12.5 over 15 x 24, zero invariant violations, formation
faults down (FAR .052 -> .034), and no realism counter worse beyond its noise
(docs/research/audit/combined_switches_report.md). They are now defaults:
- `post_stay_k` (a front-fighting leader stays with his own body: William no longer dies riding between
  twelve knight bodies).
- `retire_round_k`, `recharge_k`, `impact_rel_k` (Cowpens' militia go round the end of Howard's line; a body
  giving ground is followed, not re-charged at the run; a charge's impact uses the closing speed).
- `obj_done_k` 6, `sup_mutual_k` 2, `sup_cycle_k` 2, `line_change_k` 1 (winners stop standing on a taken place
  or before a fled enemy; halted bodies take their neighbour's front; lines change front by subdivisions and the
  phalanx countermarches).
- `footing_k` (the footing of wet, soft ground).
Turning on every off switch at once was also tried and is clearly worse (-41 at four seeds; the same report).

**Six parallel sessions** now work on separate machines (docs/research/WORKFLOW.md has the shared rules and
the gate script): forward selection of the remaining off switches on top of the new defaults; Hastings' wall;
Zama's army break; Cannae's frontal exchange; Cowpens' low-loss British collapse; Austerlitz's timing with
Hydaspes and Leuctra.

**Found this round, not yet scoring:**
- **Room to strike** (`strike_room_k` 1-3, Polybius 18.30, 3.114): the men who can strike along a metre of front are
  limited by their weapon's room, sword bodies deploy at it, and only a sword line's front rank fights. Cannae up
  (76.2 -> 78.3 at level 2, 79.4 at 3), Pydna 85.4 and Pharsalus 83.4 at level 3, but Zama down at every level and
  Cynoscephalae down at level 3. The overlap rise first blamed on it was a harness artefact (snapshots without cell
  outlines).
- **Zama's army break:** the second line's unsourced 'elite' rating is gone (its `not_elite` data applies; the
  switch `elite_src_k` is deleted), the fresh-reserves hold (`last_line_k`, Clausewitz IV.9, counting only reserves
  at hand) and the horse's ride-off and return on the rear (`wing_pursuit_k`, `recall_rear_k`) are on. The veterans
  now fight as Polybius has them, but Hannibal's army rarely breaks: the horse comes back too early (07:41, the
  beaten Numidian allies destroyed on the field, not driven off) and Laelius loses the horse fight, so nothing falls
  on the veterans' rear (army_break_report.md, Build-it-right pass).
- **Hastings' wall:** it breaks early from gaps opening inside it (a holding body creeps toward foes off its front),
  fugitives passing through formed friends, and the unanswered-fire drain (81% of it archery at range). Fugitives'
  route (`router_geo_k`) and a leader-death shock scaled by his following (`lead_size_k`) are in at 0, gate pending.
- **Cannae:** the Romans lose the frontal exchange against the crescent, so no pocket forms; a wheel trigger that
  waits until the Romans are level with the Libyans (`near_level_k`) is in at 0.
- **Audit fixes:** realism_audit's idle-drift rates were divided by about zero (863f215); the formation audit
  counts winners standing on their ground after the enemy army broke as 'won' (e398fd3).

### Switches that are off, and why

The original review covered 72 switches introduced with a default of 0 in `crates/sim/src/tuning.rs`
since 70fa4d7. It grouped them into five categories. Adoption required a 15 × 24 score difference
within ±16, zero invariant failures, no regression in realism or formation audits, and improvement
in the target battle.

**Switched on together (2026-12-09, docs/research/audit/combined_switches_report.md):** groups 1, 2, 4 and 5 all on
at once score clearly worse than the defaults (-41 summed over 15 battles at seeds 1-4: Leuctra -14, Agincourt
-11), and `lat_push_k` breaks a friend-overlap invariant. Group 2's losses add up rather than cancel (-33 and -45
for its two halves on top of group 1). Group 1 + footing reads +4.6 at 4 seeds, the only positive combination;
its 24-seed run is next.

**1. Passed the score gate; held only by the audit rule.** All of this group, with footing, is now on by
default (70fa4d7, see above).

**2. Tested and worse, or the target battle went down.** Kept for the trace they record; most name what would
have to change first.

| Switch | What it does | Why it is off |
|---|---|---|
| `strike_room_k` 1-3 | men who can strike limited by their weapon's room; sword bodies deploy at it; one striking rank | Zama down at every level (Hannibal's sword lines no longer out-strike the Romans, too few Roman dead); level 3 costs Cynoscephalae (-4.3: it also halves the Roman rear attack on the phalanx). Cannae +2 to +3, Pydna 85.4 at 3 (old defaults). On the new defaults, 15 x 8 at level 2: Cannae -1.2, Zama -2.4 (80.1 with the elite rating off). Waits on Zama's cavalry return |
| `lap_wheel_k` | a wider foot line's overhanging files wheel about the enemy's front corner onto its flank, where the strip beside it is passable and free (Thuc. 5.71, Hdt. 7.176); new eval diagnostics `enemy_ovl`, `flank_lap` | 15 x 2 smoke 69.8 -> 71.5, inv 0, micro test lap 0/76 -> 64/76; but tests/second_front.rs fails at 1 (the frontal mass laps the legion). audit/lap_overlap_report.md |
| `near_level_k` | Cannae's Libyan wheel fires only when the Romans are level with them | Cannae 76.2 -> 76.4, inside noise: the pocket fails on the frontal exchange, not the trigger |
| `klisis_k` | deep blocks face to the flank man by man (the Libyans at Cannae) | fixes the turn (29 -> 40 deg) but Cannae 75.3; the legions never get between the Libyans |
| `lat_push_k` | a body driving on leans its weight on the friend ahead | 15 x 4 -10.9; does not raise Cannae's pressing mass |
| `lat_lean_k` | a friend's ranks behind add to the push, found by cells | 15 x 4 -2.9; its 24-seed gate never ran; stale sideways facings at Pydna |
| `router_geo_k`, `lead_size_k` | fugitives disorder only the files they stand on; a subordinate leader's death shock from morale_cohesion.md 9.1 | together, gate on the 70fa4d7 defaults: 15 x 24 -5.6 (Hastings 68.6 -> 71.2; Leuctra -5.2, Agincourt -3.3, where the French then win 4/8), inv 0, but realism `xself` and the facing counts worse beyond noise (circ_hastings_report.md, Deep pass 6) |
| `hold_station_k`, `helpless_geo_k` | shield-wall foot receives the attack in place; only men in reach of blows feel helpless | on the cell lattice Hastings 63.5 against 68.8; Pydna audit worse |
| `respite_k`, `lull_hold_k`, `safety_k` | recovery in the lulls of a fight; stand-off at the safety distance | no gain at Hastings on the lattice (68.2, 67.3 against 68.8); respite gives recovery to the side winning the shove, so the French recover face to face at Agincourt |
| `graze_k` | roundshot grazing on the real ground (von Decker) | gate -1.5, not worse, but realism idle_off, holes and face3 worse |
| `chief_rally_k` | the C-in-C rides to his fugitives and rallies them where they run | -50 at 4 seeds before limits; still Cynoscephalae -8.3, Leuctra -3.9 |
| `face_k` | a formed body changes front to a threat | gate WORSE, -24 |
| `second_front_k` | cells re-face to meet flank and rear threats | hands Cannae to the Romans; with a turning cost Pharsalus and Leuctra fail |
| `cleft_k` | a pike front is entered where its line has clefts | breaks Philip's winning right at Cynoscephalae (its syntagmata arrive 9-35 m out of line) |
| `rush_k` | shorter weapons that rushed the pikes are struck at the full rate | no effect at Pydna; the hedge's kill rate is the limit |
| `last_stand_k` | Leonidas' men neither rout nor surrender | its note records +5.7 at Thermopylae (78.2 -> 83.9) "to be adopted", but it was never flipped; needs re-gating on the lattice |
| `keep_dress_k`, `keep_arr_k` | a 'keep' order re-dresses a pile into line / keeps its arrangement; a camp refuge protects | keep_dress opens holes (with keep_arr the pair is hole-neutral); not gated as a set |
| `unwilling_stick_k`, `eleph_crew_k` | reluctant troops go only where sent; elephant riders hit by presented area | not adopted; their own commits put the cause elsewhere |

**3. Superseded or dead.** An adversarial review (docs/research/audit/hillclimb_review.md) recommends deleting
them; at 0 they change nothing.
- Deleted 2026-12-09 (C6, audit/switch_debug_fire_dead_report.md 1): the superseded `melee_kill_k`, `push_coh_k`,
  `melee_class_k`, `flight_physio_k`, `pursuit_enc_k`, `pursuit_armour_k`, `pursuit_catch_k`, `impact_once_k`,
  `push_once_k`, `collapse_k`, `crush_k`, `support_push_k`; the half-built `leth_k`, `leth_lead_k`, `contact_face_k`,
  `flank_once_k`, `seg_fear_k`; the duplicates and probes `bow_empty_k`, `hold_line_k`, `army_break_k`.
- Deleted 2026-12-09 (C2): `router_mor_k`, the old direct morale write of fugitives passing through a friend (its
  default 0 was already the corrected form, cohesion only; the fear is the contagion term's).
- Deleted 2026-12-09 (C6, report 4): `field_wounded_k` (no sourced fraction), `unans_harm_k` (the harm is
  m_loss_k's), `bout_shock_k` (the bout's step back is ground given, push_ground_k's). On since 2026-12-09
  (C6): `foot_pursuit_k`, `elite_rally_k`.
- Older geometry and movement fixes, re-tested on the cell lattice 2026-12-09 (C6, report 2): on `line_face_k`,
  `line_charge_k`, `relief_pass_k`; deleted `offmap_pursuit_k`; held `dress_abreast_k` (a Gaugamela inv overlap
  with line_face/line_charge, handed off); `cof_k`, `fire_ranks_k`, `slot_width_k`, `pursuit_anchor_k` see the
  report.

**4. Sourced physics waiting for one decision.**
- `depth_phys_k`: the depth law of the shove from Fruin's measured pushes. It would replace `depth_k`, and two
  depth laws must not both survive.
- Done 2026-12-09 (C6): `rev_slope_k` merged into `graze_k`; `eff_range_k` merged with the half-hit range
  (World::half_hit_range, one effective-range law); `graze_k` and `prone_k` on (audit/switch_debug_fire_dead_report.md 3).

**5. Footing** (`footing_k`) is on main and, since 70fa4d7, on by default.

**Next, in order:**
1. Done 2026-12-09: the three ready sets and footing are on (70fa4d7). Items 2-7 are now each a parallel session.
2. Zama: an army-break rule that holds while a formed, fresh line stands (with Pharsalus, Gaugamela and
   Austerlitz still breaking), then remove the second line's unsourced elite rating; then re-gate room to strike.
3. Hastings: the wall's endurance (gap creep, fugitives' route, what counts as answering fire), the brothers'
   and Harold's deaths in their windows.
4. Cowpens: British companies breaking one by one at low loss (07:06-07:20).
5. Cannae: the frontal exchange and the crescent's give; room to strike at level 2 with Zama fixed.
6. Austerlitz: the scripted 12:00 turn against the 13:30-14:15 contact checkpoint (scenario timing).
7. Hydaspes and Leuctra deep passes; Cleombrotus' death; elephants' cells inside infantry in melee.
8. Held-out re-run, and the performance of the cell lattice (about 2x the box).
9. Land the `.dhypot` fix: six lines of the now-default switches call the platform `hypot`, which can differ
   between the native and WASM builds (`fmath_guard` test fails on main).


**Recently adopted** (all now defaults; reports in `docs/research/audit/` unless noted, open items in
`docs/research/BATTLE_TODO.md`):
- **Cell lattice and killing at the break (2026-12-06):** formed bodies move as cells with bonds (`lattice_k` 3,
  15 x 24 +9.0); a foot body breaking in hand contact with formed foot loses 0.72 dead per file in contact
  (`collapse_file_k`; Krentz, GRBS 1985: winners ~5% dead, losers ~14%; Thuc. 5.68.3), and the commander who gave an
  attack order on a place sends it on once the place is taken, though he holds himself (`obj_taken_k` 2; Hdt.
  7.212). Together 15 x 24 -0.5 (not worse): Leuctra 74.0 -> 76.3, Thermopylae 86.0 -> 88.2, Marathon 84.3 -> 85.2;
  Pharsalus 84.4 -> 81.2 and Agincourt -2.2 (open). Formation fixes `sup_line_k` and `obj_taken_k` also on
  (melee_collapse_report.md, formation_audit_report.md).
- **Order in the press:** foot losing the shove loses order through its compression alone (`push_order_k`);
  fugitives inside a friend disorder only the files they stand among, once per passage (`router_pass_k`), and a
  breach costs the share of files broken through (`breach_coh_k`); packed men who cannot strike lose heart
  (`helpless_k`) (cohesion_report.md, circ_leuctra_report.md).
- **Threats and sight:** an enemy ahead of the army's front is a flank threat, not a rear one (`line_threat_k`,
  cohesion_report.md); a body screened by its own side is not seen, and first sight inside 60 m is a surprise
  (`screen_k`, circ_pharsalus_report.md).
- **Fugitives and passage of lines:** fugitives head for the intervals of a formed friend (`fug_interval_k`,
  cohesion_report.md) and run for the open ground round a formed enemy across their rear (`flee_clear_k`,
  flee_offmap_report.md); formed bodies are held at the map edge and a broken army's general retreat leaves
  the field there (`map_edge_k`, flee_offmap_report.md); light troops fall back through their own line as it closes (`screen_pass_k`,
  passage_report.md); formed foot opens lanes for its own horse going in to the charge (`horse_lane_k`,
  circ_waterloo_report.md).
- **Movement and line keeping:** a line bends where a neighbour blocks its step back and nobody marches onto
  friends locked in the press (`bend_k`, `press_wall_k`, circ_leuctra_report.md); steps stop at the first contact
  along their path, found exactly (`sweep_k`, BATTLE_TODO); horse with no room to wheel fights it out
  (`wheel_room_k`, circ_cannae_report.md).
- **Retreat and repulse:** militia without bayonets cannot lean on a bayonet front and retire by order facing the
  enemy (`nobay_k` 2, `retire_face_k`, circ_cowpens_report.md); foot beaten off at low loss falls back, re-forms and
  comes again (`repulse_k`, repulse_report.md); an order with `"pursue": false` binds (`no_pursue_k`,
  circ_agincourt_report.md).
- **Weapons and armour:** hand blows against plate by their energy (`plate_blow_k`) and fatigue taking at most 5% of
  a blow's power (`blow_fatigue_k`) (melee_armor.md, circ_agincourt_report.md); arrows by their energy against the
  bronze panoply (`arrow_energy_k`, params/arrow_energy.md); a shield covers only its own side against missiles
  from the flank (`shield_hand_k`, circ_thermopylae_report.md).
- **Charges:** one contest of nerve per charge run (`nerve_once_k`, circ_marathon_report.md); a charge after a thrown
  standard does not falter (`standard_k`, circ_pydna_report.md); troops driven with the lash go in instead of
  standing off (`driven_k`, circ_thermopylae_report.md); formed horse keeps its charge under an infantry fire
  doctrine (`horse_doctrine_k`, circ_waterloo_report.md).
- **Commanders:** the C-in-C's household shields him according to the state of the press, he rides clear of a rout,
  and the rumour of his death spreads until he shows himself (`chief_shield_k`, `chief_post_k`, `chief_rumour_k`,
  leader_post_report.md).
- **Ground and physiology:** ground dries by FAO-56 evaporation (`dry_et_k`, drying_report.md); a halt with the
  enemy close recovers at the unfed rate (`halt_feed_k`, rally_report.md); dust in the face blinds (`dust_k`,
  circ_cannae_report.md).
- **Real ground:** eight battles on surveyed elevation, most recently Cannae on Kromayer's site (with the Aufidus
  fitted to where the ground lets it run), Gaugamela west of Tell Gomel and Hydaspes on Stein's plain; Waterloo's
  woods, villages and the Prussian arrival roads traced from Craan's 1816 plan (terrain_sources.md, land_cover.md 7).
  A wood or village screens sight except the patch the viewer or target stands in (`los_own_k`, los_own_report.md).
- **Marches and the army break:** a march held up by a formed friend halts behind it instead of standing 'Moving'
  for hours, and ranked horse faces about by threes (`march_hold_k`, `cav_about_k`, facing_report.md); a body
  under a withdraw order is no reserve and a routing body counts whole in the army break (`reserve_order_k`,
  `army_rout_k`), and a body under a move order follows up only its own foe (`move_follow_k`)
  (circ_leuctra_report.md 10-11).
- **Review:** an adversarial review of a week of hillclimbing classified every sim commit and found a circular
  Waterloo grading chain, held-out battles used to adopt changes and unsourced trigger thresholds
  (hillclimb_review.md). Since then Waterloo's d'Erlon checks are graded on attested clock times (64dd90b), the
  held-out battles concerned are marked contaminated, Austerlitz's Vandamme holds the Stare Vinohrady on
  Stutterheim's words instead of a threshold (4af4476), and the switches it questioned were re-gated
  (adversarial_regate_report.md).
- **Sourced circumstances, battle by battle:** the troops' rest, food and wet, the ground, arrival routes and
  strongpoints re-read from the sources with page numbers, among them Hougoumont's walls and Plancenoit at
  Waterloo, the fog and Friant's arrival at Austerlitz, Hydarnes' route at Thermopylae, the routed horse's refuge at
  Pharsalus and Hydaspes, and Cynoscephalae's deployment (`circ_<battle>_report.md`).
- **Stuck bodies and the Roman approach:** a body whose step makes no way asks the step's own test and slides round
  a wall or waits on the friend it meets (`step_room_k`); a charge held by a friend that is not itself fighting
  stands down (`barred_hold_k`), together cutting the time bodies stood still while 'Moving' or 'Charging' by about
  98% (stuck_report.md); a body dresses its pace only on its own line, not the line behind it, so Cannae's first
  line no longer creeps at 0.17 m/s, and the legions advance once the Roman horse is beaten (Polybius 3.115.5)
  (`dress_line_k`, cannae_closeup_report.md).
- **Earlier:** the physical invariants (every move through `World::displace`; `battlesim inv` is zero on all 15
  battles at seeds 1-4), the scoring breakdown, melee at the sourced rate, script triggers as events.

**In progress, in order** (one workstream at a time; BATTLE_TODO has the detail):
1. Cell lattice (above): `lattice_k` 3 is on by default (15 x 24 +9.0 against the box; Thermopylae +8.4, Pydna -3.8,
   Cowpens -3.6). Light troops are cells of men too (the velites go back through the maniples' intervals, Polybius
   3.113, Livy 30.33); invariant failures 13 -> 0 over 15 battles x 4 seeds; enemy cells no longer stand in each other
   in the press; a body coming up behind a standing friend no longer shoves it. Left: Pydna and Cowpens deficits, the
   realism audit's facing spread (237 -> 251) and holes (17.7 -> 18.0), and its cost (about 2x the box; exact cuts
   to the cells' pair loops and the friends' overlap search took a Waterloo run from 92 to 86 s, results unchanged).
   A body whose cells are its body and a square beside it are now judged by cells in the march step and in a change of
   footprint as well (`lat_mixed_k`, in at 0): a horse remnant whose cells stood metres before its box walked them into
   a square at Waterloo while the boxes stood apart, an invariant failure that blocked four ground patches.
   A square's cells can stand on its own box while it forms from line (`sq_rect_k`, in at 0): Waterloo's friend-cell
   crossings go to 0, but Austerlitz's facing audit gets a little worse, so it stays off for now.
   The cells' resolve now stops its bond sweeps once a sweep changes nothing (results unchanged; about half the
   solves go quiet on Waterloo, but the run is only about 1% faster: the cost is the contact loop against friends'
   cells).
2. Lattice phase 3: push through the bonds, covered flanks and breakthrough; the test is Cannae's Roman mass (the
   foot in contact or closed up behind an engaged friend, where the sources have nearly all of it pressing). Measured
   by the cells it is 0.63 at k3 against 0.52 for the box (the box test had read 0.46). A first push law (`lat_push_k`,
   in at 0: a body driving on leans its files' weight on the friend ahead in its file) does not raise it (0.62 -> 0.59;
   15 x 4 -10.9, Leuctra +6.5): the rear lines outside the mass are stood in support by the tactics rule before they
   take a step. Micro tests at k3: a deep column drives a shallow line back, a column striking the joint of two blocks
   meets fronts only, a column passes an interval between the blocks' cells.
   A second law (`lat_lean_k`, in at 0) puts the lean where the push is fought: a formed friend on the attack whose
   cells stand within one rank interval of a fighting body's rear cells adds its ranks to that body's weight in the
   push, found by the cells instead of the old box probe (15 x 4 -2.9: Cannae +1.6, Pharsalus +1.4, Thermopylae -3.0;
   the 24-seed gate is next).
   The Libyans at Cannae turned only about 45 degrees after the order to wheel (the sources give 90): each deep block
   pivoted about its own centre, and its corners would have cut into the next block, so the turn was refused. The men
   actually faced to the flank where they stood (Polybius 3.115.10; Asclepiodotus 10.2). That is now a quarter turn
   by files (`klisis_k`, in at 0), which needs no room. The wing's facing goes from 29 to 40 degrees. The rest of the
   gap is that the legions never get in between the Libyan blocks. Not landed yet: a second level of the same turn
   that lets near-square maniples turn back to their front. In two Pydna runs it removed the stale sideways facings
   that `lat_lean_k` showed.
   The common blocker for these switches is what happens after a side breaks: the winners stand where their last
   order put them, facing whatever they last faced. A fix for orders on a place (`obj_done_k`, in at 0) sends a
   command on once its place is taken even while some of its bodies are off pursuing, and lets a leaderless
   grouping (Pydna's main line under Paullus) be sent on by the commander above it. It fires at Pydna in every run.
   It is not worse over 24 seeds (-1.0), but it does not shorten the tail on its own: at Pydna the Romans are
   then sent against phalanx commands that have already all fled, and they stand there until dark. The realism
   audit no longer counts squares as stale facings.
   Level 2 of the same switch ends an attack on an enemy command with no body left in the field (the command is
   sent on, or holds its ground). Tried together with the two support-halt fixes (`sup_mutual_k`, `sup_cycle_k`):
   24 seeds -0.9, invariants clean, the formation audit better (bodies out of the fight 0.106 -> 0.084 of formed
   men, crowded 0.050 -> 0.038), but the realism audit is mixed (facing 101 -> 104, stale fronts 4.12 -> 4.56)
   and Pydna (-0.4) and Cynoscephalae (-1.5) go down, so it stays off. At Pydna the Romans stand on a place they
   were sent to after the enemy is gone: the place-taken test is held back by a few bodies standing just off
   their goals, and an attack on a place has no 'hold' when no enemy is left.
   Level 3 (in at 0) closes that: an attack on a place with no enemy still fighting within the commander's
   1500 m look ends with the command holding the ground it took. What held the test back was not distance but
   the surrendered and fleeing Macedonians standing within each maniple's reach; at level 3 they no longer
   count, and a body is on its goal within its own footprint's diagonal rather than a fixed 60 m. At Pydna the
   Romans now hold their ground from 16:31. The formation audit now counts winners standing idle under a hold
   or attack order after the enemy army has broken as 'won', not as out of the fight (bodies out of the fight:
   0.106 -> 0.054 on the current engine). With the two support-halt fixes: 24 seeds -0.9, formation better
   (0.054 -> 0.034, crowded 0.050 -> 0.040), but the realism audit is still worse (facing 101 -> 104, stale
   fronts 4.12 -> 4.40, gaps 20.8 -> 21.8) and Pydna (-0.5) and Cynoscephalae (-1.5) go down, so it stays off.
   Level 3 alone worsens facing more (101 -> 108, at Austerlitz and Waterloo), while the support-halt fixes own
   the extra gaps (Cannae) and Cynoscephalae's loss.
   Level 4 (in at 0) traces the facing rise to commands sent on that marched to the centre of a scattered
   enemy command, past fights that were not theirs (Austerlitz: two French brigades sent at Liechtenstein's
   cuirassiers marched past one regiment's melee toward a centre the others, a kilometre or two off, made).
   At level 4 an attack on an enemy command goes at the part of it nearest the attacker, a command sent on
   picks an enemy no friend is already fighting, and with the place clear a body halted behind a friend
   counts as arrived (this ended the extra gaps at Cannae, where one such body kept a whole Gallic command
   on its attack all day). Facing at Austerlitz and Waterloo falls back near the base, but going at the
   nearest part of a phalanx that stands together costs Cynoscephalae badly (81.5 -> 68 over four seeds).
   With the support-halt fixes (the second now also turns a body halted beside its place to its
   neighbour's front): 24 seeds -1.4, gaps 20.8 -> 19.2, but facing (101 -> 106) and stale fronts
   (4.12 -> 4.90) are still worse, Cynoscephalae -6.0, so it stays off. The remaining stale fronts are
   wide lines that a melee turned about and that have no room to wheel back to their front.
   Level 5 (in at 0) keeps that near-part aim only for a command its commander sent on after it took its
   objective: at level 4 it had also re-aimed the attacks the script orders on a whole command (at
   Cynoscephalae Philip's phalanx on the Roman left, by about 300 m from the start, and the tribune's circuit
   onto the phalanx's rear, by about 600 m; the Roman army broke in three of four seeds). Two more fixes, both
   in at 0: a battalion that deployed out of its column to fire and then stands, with the fight over, on a
   station laid out for the column, with no room to wheel to its front among its neighbours, folds back
   into its column (the 1791 Reglement's "ployer en colonne"; Austerlitz: three battalions of the 28e Ligne
   stood half-turned from their front all afternoon), and a pike phalanx, whose men cannot face about one
   by one, reverses its front by the countermarch (Asclepiodotus 10; Hydaspes: one taxis faced away from its
   line all day). And a body queued behind friends short of a waypoint that friends already stand on now
   passes it (Thermopylae: two Immortal columns stood 550 m from their places facing away from their line).
   All four together over 24 seeds: -0.4 (Cynoscephalae -0.5 instead of -6.0, Austerlitz -2.2, Leuctra
   +3.0), no physical violations, formation faults down (far .054 -> .036, cluttered .050 -> .036, misfaced
   flat), facing 101 -> 96, stale fronts 4.12 -> 3.85, gaps 20.8 -> 20.3, spread 240 -> 236. It stays off:
   two realism counters are still up (idle bodies drifting 29.7 -> 30.0, enemy bodies standing on each
   other .0075 -> .015, at Hydaspes) and Austerlitz and Cynoscephalae go down. Austerlitz loses the French
   turn south (.60 -> .24).
   A later look: most of the drifting count was the audit's own error (it measured some idle bodies' speed
   over no time at all); fixed, it is 3 bodies against 3. The French turn south does happen with the four
   switches on, at 12:00-12:40, and the Allied columns break by 13:00 with or without them. The
   checkpoint wants a first contact after 13:30, and without the switches that comes only from bodies that
   keep charging the broken columns' fugitives (every contact after 13:25 in four seeds). With the switches
   the brigades are told to hold as soon as no enemy stands near them. A further level (in at 0) makes a
   command take the fugitives within 120 m of it before it holds: Austerlitz 75.0 -> 75.5 against 77.1
   without the switches. Each switch alone costs Austerlitz 0 to 0.7; together they cost more. At Hastings
   the switches do not put William in more danger (his summed risk in the melee is the same over 24 seeds);
   the runs part and his death draws fall differently (8 to 14 of 24). A last fix (in at 0) times a held
   march by the ground it really made, and lets a body halted just behind a friend on its own place take
   its station there (Agincourt: two archer wedges stood "Moving" into a third one until dark). It raised
   stale fronts at Gaugamela, Pydna, Zama and Pharsalus, so it is left out of the candidate.
   The candidate with the fugitives level instead of level 5: 24 seeds +0.4 (Austerlitz -1.6, Hastings -1.7,
   Leuctra +3.0), no physical violations, formation faults down as before, but gaps 20.8 -> 21.1 and the two
   small counters (3 against 3 drifting bodies, elephants inside the phalanx at Hydaspes) are up. It stays off.
3. Then per-cell facing and morale (a body in hand contact cannot simply face about and walk off, as at Pydna),
   formations as cell layouts, and deletion of the eight segments and box collision.
4. The army break as news (`break_news_k` with `break_word_k`, on since 2026-12-09): each body hears the army's
   demoralization by sight or by the chief's courier and it fades, so a wing 4-6 km off is no longer routed by the
   standing drain (army_break_report.md, Build-it-right pass). Beaten formed bodies now march off under the general
   retreat instead of dissolving, which the facing audit counts within 400 m of an enemy.
6. Formation fixes `sup_line_k` and `obj_taken_k`: on by default (formation faults 0.273 -> 0.218 of formed men out of the fight, Pydna far-from-the-fight 0.091 -> 0.009).
6a. Recovery between bouts (`respite_k`, landed at 0): a line face to face with the enemy now gets back nerve in
   the share of the time no blows reach it (Sabin JRS 2000 p. 16: recovery at the safety distance; du Picq's
   breathing spells), not only once the enemy is 16 m off; an enemy body taking over without a pause gives none.
   15 x 24 -5.6 (not worse; Zama -5.0, Leuctra -1.9, Pharsalus +1.5). With `lull_hold_k` (foot keeps the safety
   distance through its lull instead of charging straight back in) being gated. Flip parked on the revert guard
   (respite_report.md).
6b. The march after a won fight (`keep_dress_k`, `sup_mutual_k`, with `sup_cycle_k`; landed at 0, gated, not yet
   on): an order that keeps the bodies' arrangement no longer keeps a pile (bodies converged on one enemy are dressed
   out side by side when the order is given, Hdt 6.113), and a body no longer halts behind a friend that is itself
   held up by it. Marathon's taxeis had queued for an hour on the march to the ships. 15 x 24 +4.6 (Pharsalus 81.2 ->
   84.2, Leuctra +2.5; Austerlitz -1.7, Hastings -1.5), inv 0, formation faults far-from-the-fight 0.130 -> 0.112
   (Marathon 0.162 -> 0.087); waiting on the realism audit's holes (18.5 -> 20.0, mixed by battle)
   (formation_audit_report.md 6).
6c. Traced, open: Pharsalus loses points under `collapse_file_k` because Caesar's first-line cohorts rout in the
   frontal fight (8-12 of 32 before 08:30; none did, BC 3.93-94) and now pay for it at the break; Agincourt's outcome
   is bimodal by seed, and under `respite_k` the King's battle can break before a charge in a lull whose timer has run
   out (circ_pharsalus_report.md, circ_agincourt_report.md).
6d. Followed up: the 4-seed audit puts the holes rise of 6b down to seed noise (base / pair / all three 20.3 / 20.5 /
   19.9). What stays worse is idle bodies facing away from their command (idle_off 4.1 / 5.0 / 5.2, the pair up in all
   four seeds), so none of the three is on yet (formation_audit_report.md 6). Caesar's first line at Pharsalus is
   never relieved: each of his lines is its own command, so the line behind is not a reliever, and the cohorts break
   on the loss drain of the frontal fight. Letting the sibling line relieve (and cover the relieved body), or
   counting a line in the intervals as a support, leaves the number of routs unchanged (56 / 53 / 56 in 8 seeds), so
   the open question is the exchange rate itself. Under `respite_k`, the French win at Agincourt (3 of 8 seeds)
   because their deep columns recover face to face while the English archers they push back do not
   (circ_pharsalus_report.md, circ_agincourt_report.md).
7. Queued battle work: Hastings, Hydaspes, Cynoscephalae and Cannae deep passes; Leuctra's Spartiate rally; the
   Cannae line resting on the river; Gaugamela's gap check; Waterloo's Vivian/Vandeleur move and Prussian timings;
   Agincourt's vanguard in the press.

**Known problems** (current open items per battle from `docs/research/BATTLE_TODO.md`; scores from the table above):
- **Hastings (62.6; 70.0 at 24 seeds with post_stay_k on):** on the lattice the Norman army broke after
  Duke William's death (the English wins were the seeds where he died). He was moved every tick to whichever of his 12
  knight bodies stood nearest the enemy, so he took the summed front-band losses of all of them, against a hazard law
  calibrated on one front-rank file. `post_stay_k` (passed its gate, +2.9; held at 0 pending a call on the audit rule) keeps a leader with his own body while it fights:
  William lives in 24/24 runs, Normans win 17/24. The English still break too early (2/24 in 16:00-18:30, median
  about 13:20). Deep pass 4 found the knights' break-before charges are the last straw, not the cause: they fall
  on bodies already worn, or on interior bodies taken in flank through gaps that open when a wall body walks along
  the line toward a foe off its front. A leader's death shock (0.15, unsourced) and fugitives passing through
  their neighbours spread the break. Four drafts gave no gain (69.1-69.9 against 70.0), and a deployment with no
  Norman overlap gave 68.8. Nothing landed (circ_hastings_report.md, Deep passes 3-4).
- **Cowpens (67.1 at 24 seeds on 4d200dd, lattice):** the militia's ordered retirement ran straight at Howard's line
  and its cells bent through a 17 m interval with a British company 1 m off it (seed 1, routing 07:14); the drill
  passes a line only through openings it makes (Reglement 1791, Dundas 1788). `retire_round_k` (round the end of a
  standing friendly line) and `cav_overlap_k` (the wider horse line's overlapping files count in the horse fight,
  Warnery 1798) are in at 0. With `recharge_k` and `impact_rel_k` the three gate +2.7 (15 x 24) and lift Cowpens to
  71.4, inv 0, but idle_off and the formation FAR share rise, so they are not flipped. The British companies still
  rout one by one at 07:06-07:20 on the loss drain, so the army breaks at ~07:36-07:40 against ~07:50-08:00
  (circ_cowpens_report.md, Deep pass 2).
- **Leuctra (73.8 at 24 seeds):** the fight round the king kills too few: the column's blows give the Spartiates
  about 1-1.5 casualties a minute (51 in the whole fight against Xenophon's ~400), so Cleombrotus is rarely struck
  and the Lacedaemonian toll comes from the allies' rout at their camp and the horse's pursuit off the map until
  dark. A camp that protects (`refuge_safe_k`) and a keep attack that holds its arrangement (`keep_arr_k`) are in
  the engine at 0: both are right but lower Leuctra until that killing is modelled (circ_leuctra_report.md 13).
- **Austerlitz (77.5):** the Russian Guard strikes Vandamme at about 12:00 against 13:00, so Rapp's charge is early;
  Telnitz contact at 07:33 against 08:00; the Satschan ice is not modelled (circ_austerlitz_report.md).
- **Hydaspes (77.2):** the elephants are beaten in about 15 min, so neither the rallied Indian horse's second charge
  nor the penning is reproduced; Macedonian dead about 90 against Arrian's partial 300 (circ_hydaspes_report.md).
- **Cynoscephalae (77.0):** the Roman left routs maniple by maniple instead of slowly retiring, and the tribune's
  rear attack is late or declined (circ_cynoscephalae_report.md).
- **Thermopylae (80.1):** `last_stand_k` is still off; the Spartans lose about a quarter killed, because the archers
  stand off at 167 m and the hillock phase occurs in few runs (circ_thermopylae_report.md).
- **Cannae (77.8):** the Roman foot stands queued nose to tail behind maniples in melee instead of pressing as one
  mass (a rigid box cannot compress; waits on the lattice), and the maniples rout at low loss before the crescent
  yields, so the pocket never closes;
  Hasdrubal's rear charge is mistimed and Carthaginian losses are 4-8% against 12-16%. On the real ground the river
  cannot reach the Roman right, so the flank squadron gives way at the first shock instead of fighting it out
  (circ_cannae_report.md, terrain_sources.md).
- **Waterloo (81.6):** Milhaud's cuirassiers are spent in the counter-charge and do not rally for Ney's later
  charges; the French get into Hougoumont's garden over the north hedge before Hepburn reaches the orchard
  (circ_waterloo_report.md). Bülow's attack on Lobau comes at about 16:50 against ~16:30, and Zieten's column halts
  behind Vivian's hussars, whose sourced move to the centre is not in the scenario (land_cover.md 7.7).
- **Gaugamela (81.9):** Mazaeus stops short of Parmenion's flank, and the second line never faces about on the
  raiders (circ_gaugamela_report.md).
- **Zama (80.6):** Masinissa is recalled at once to the nearest fight instead of pursuing, so the horse never
  returns on the Carthaginian rear; every commanded-pursuit switch tried scored worse (circ_zama_report.md).
- **Pharsalus (85.1):** Caesar's cohorts rout at about 21% loss in 20-40 min of the frontal exchange
  (circ_pharsalus_report.md).
- **Marathon (84.3), Agincourt (82.6), Pydna (88.1):** the Persians never break the 4-deep Greek centre; French dead
  14% against 30-50%, and the French win 3 runs in 16 since the real ground and `army_rout_k`; the Paelignians lose
  under 1% against the sarissae (circ_marathon, circ_agincourt and circ_pydna reports).
- **Engine-wide:** an advance on a target that a friend holds up never halts, about 850k body-seconds over 15 battles x 4 seeds (stuck_report.md; the lattice should remove it); wetness is one value for the whole field; thin map lines on cell boundaries paint nothing; the
  casualty disorder (1.2 x share lost) is unsourced; the C-in-C's rally of his own fugitives (`chief_rally_k`) is off
  pending a sourced limit.
