# Epic Battle Sim

A large-scale, research-driven simulation of historical battles from Marathon (490 BC) to Waterloo (1815).
Every soldier is accounted for, every number has a source, and **outcomes are emergent**: a scenario
scripts only what the commanders actually ordered, and the engine works out what happens when tens of
thousands of men with real weapons, armour, formations, fatigue and fear collide on real ground.

- **Engine:** Rust (`crates/sim`, about 22k lines), deterministic per seed, parallel with rayon.
- **Front ends:** a command-line tool (`crates/cli`) and a WebAssembly build (`crates/wasm`) with a PixiJS
  viewer (`web/`).
- **Validation:** 15 real battles plus 45 micro tests, graded against sourced historical checkpoints by Monte
  Carlo, and a separate held-out set of battles the engine is never tuned on.

---

## Screenshots

Taken in the web viewer (seed 1) at the current engine defaults, retaken after the physical invariants (no body
moves faster than its pace, none overlaps a friend or passes through an enemy) and the command, gap-closing and
support-station fixes landed. The right-hand panel shows live losses
per side and the historical checkpoints for that battle (pass/fail is final only at battle end). Unit
fill is the side colour; the outline shows state only when a body is in trouble (amber shaken, orange/red routing, green rallying).
Overview shots show every unit at its true footprint (a battalion is a few tens of metres wide, a 5-squadron
cavalry regiment in two-rank line about 350 m). The viewer can instead draw a bounding box per command when
zoomed out (Settings, "Command boxes"); those boxes enclose a whole column or corps on the march and are not units.

### Formations at a glance

The viewer draws each formation differently:
- **Fighting line or block:** solid fill with a bright front edge.
- **Column** (route, attack or limbered): pale fill with forward chevrons.
- **Square:** a hollow heavy box.
- **Skirmish or loose order:** dashed.

The two shots below are Austerlitz at 09:30 and Waterloo at 15:30.
- **Austerlitz:** Soult's columns (chevrons) climb the Pratzen in two echelons toward the Allied columns.
- **Waterloo:** the Allied army (red) stands in battalion lines behind the ridge. The French (blue) attack across the
  valley. A few battalions on the ridge still face the body they last attacked rather than the common front of
  their division.

| Austerlitz 09:30 | Waterloo 15:30 |
|---|---|
| ![Austerlitz formations](docs/img/austerlitz_formations.png) | ![Waterloo formations](docs/img/waterloo_formations.png) |

### Cannae, 216 BC

The Roman legions (red) drive into Hannibal's Gallic and Spanish centre while the Libyans wait on the
wings and Hasdrubal's heavy horse breaks the Roman cavalry by the river.

| 06:30, deployment | 07:30, the centre engaged | 08:30 |
|---|---|---|
| ![Cannae deployment](docs/img/cannae_000min.png) | ![Cannae 07:30](docs/img/cannae_060min.png) | ![Cannae 08:30](docs/img/cannae_120min.png) |

Close-up at 07:30: the three Roman lines, maniples deeper than wide as Polybius describes (3.113.3), pressing
into the Gallic and Spanish crescent, with the Libyans on the right edge. Engaged bodies are drawn as dots.
At seed 1 the Roman army breaks at about 08:00, which is early. Historically the encirclement took most of the day.

![Cannae close-up](docs/img/cannae_closeup.png)

### Waterloo, 1815

| 11:00 | 15:00, the cavalry charges on the squares | 18:00 |
|---|---|---|
| ![Waterloo 11:00](docs/img/waterloo_000min.png) | ![Waterloo 15:00](docs/img/waterloo_240min.png) | ![Waterloo 18:00](docs/img/waterloo_420min.png) |

Close-up at 17:00 around La Haye Sainte, which the French have taken (`lhs_falls`): French line and light
battalions, deployed from column into three-rank lines, stand round the farm, with the carabiniers and Guard
lancers of the cavalry reserve at the top of the frame.

![Waterloo close-up](docs/img/waterloo_closeup.png)

### Agincourt, 1415

The French battles advance across the ploughed field into the English line of men-at-arms and archer wedges.

| 10:30 | 12:00 |
|---|---|
| ![Agincourt 10:30](docs/img/agincourt_000min.png) | ![Agincourt 12:00](docs/img/agincourt_090min.png) |

![Agincourt close-up](docs/img/agincourt_closeup.png)

### Gaugamela, Austerlitz, Hastings

| Gaugamela 06:30 | Gaugamela 07:30 |
|---|---|
| ![Gaugamela 06:30](docs/img/gaugamela_000min.png) | ![Gaugamela 07:30](docs/img/gaugamela_060min.png) |

| Austerlitz 06:30, in the fog | Austerlitz 09:30 |
|---|---|
| ![Austerlitz 06:30](docs/img/austerlitz_000min.png) | ![Austerlitz 09:30](docs/img/austerlitz_180min.png) |

| Hastings 08:45 | Hastings 14:45 |
|---|---|
| ![Hastings 08:45](docs/img/hastings_000min.png) | ![Hastings 12:45](docs/img/hastings_240min.png) |

---

## Quick start

```bash
# build the CLI
cargo build --release -p battlesim-cli

# run one battle and print the summary and checkpoint table
./target/release/battlesim run scenarios/cannae.json --seed 1

# Monte Carlo against the historical checkpoints (16 runs by default)
./target/release/battlesim eval scenarios/waterloo.json --runs 8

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
- **Zoom levels:** zoomed out shows command boxes, mid zoom shows unit rectangles, and zoomed in shows one dot per soldier with weapon ticks.
- **Settings (gear):** dot budget, fire lines, fallen markers, labels, echelon, hillshade, seed.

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

**Held-out set.** Carrhae, Adrianople, Bannockburn, Rocroi and Leuthen are run only by a separate validation
agent. The engine is never tuned on them, and the main development loop never reads their scenarios. They
measure whether a mechanism generalises or was overfit. Results live in `heldout/results.md`.

**Micro tests** (`scenarios/tests/`, 25 of them) isolate one mechanism against unit-level evidence:
- cavalry against a square, and line against column;
- hoplites against sparabara, and pike against horse;
- guns firing over a crest, canister ranges, enfilade against frontal musketry;
- horse archers against a legion, and archers against a testudo or a pike phalanx;
- knights against a schiltron;
- rifles against muskets;
- second fronts, and more.

### Fidelity

`eval` reports a **battle fidelity** score for each battle: the mean over checkpoints and runs of a closeness in
[0, 1], averaged per aspect (checkpoints weighted by grade: A "must" 3, B "should" 2, C "nice" 1), then over the
aspects with the battle's aspect weights. 100 means every run matches every checkpoint.

**An aspect's weight scales with its evidence:** weight x min(1, E / 6), where E is the sum of the grade weights
of its checks and 6 is two grade-A or three grade-B checks. A lone check is one observation of what its aspect
grades, and usually a yes/no one: given the whole aspect weight, a single leader check was 23% of Thermopylae and
25% of Gaugamela and dominated their seed noise, and a grade-C check alone in its aspect weighed as much as thirty
grade-A keyframes in theirs. Scaling keeps the weights' meaning ("how much this aspect counts when it is
evidenced") and needs no reclassification of checks. Folding leader fates into events was the alternative; it
was not taken because it would let the event aspect's many timed checks swamp a leader's death that the sources
treat as decisive.

| Aspect | Default weight | What it grades |
|---|---|---|
| `disposition` | 3 | Where each command stood at documented moments: centre, facing, frontage, depth, and how far its bodies agreed on one front |
| `contact` | 3 | Who fought whom, and when: engagement keyframes per pair of commands |
| `physical` | 2 | Physical plausibility of the run itself: no bodies through each other, no teleports, bodies facing the enemy, melee only in contact |
| `objective`, `event`, `losses`, `leaders`, `position` | 1 | Winner and ground held; timed events (routs, contact, army break); loss bands; leaders killed; old point positions |

A scenario's `grading` block sets the minor aspects from 1 to 3 for what that battle was fought over and what its
sources are sure of (the derivations are in `docs/research/grading/<battle>.md`, section 2). In all 15 battles the
objective is 3, so the objective counts as much as the dispositions and the contacts; the losses, events and leaders
range from 1 to 3. Positional uncertainty is carried by each disposition keyframe's sds, not by an aspect weight;
the `position` weight applies only to the old point checks (four battles have them).

A further aspect, `setup` (weight 0: reported, not scored), holds the disposition keyframes that test the scenario
file or the script rather than the simulation: those at deployment (at the start, or before contact on the command's
starting ground) and those taken before contact at a scripted destination, where in eight seeds the sim was never
more than 0.25 sigma off. They were about 40% of every battle's score and never varied with the seed, so a
physics change could only lose points on them. The rule is `scripts/analysis/setup_keyframes.py`; the list is in each
`docs/research/grading/<battle>.md`. Keyframes at a scripted point that the sim could miss (a march that must
arrive in time, a position held under attack) stay scored.

- **Dispositions.** A keyframe says, from the sources, where a command stood at a documented moment. Each
  component has a one-sigma source uncertainty; the keyframe scores the root mean square of the normalised
  differences z = diff/σ as exp(−z²/2) at every z (1σ off scores 0.61, 2σ 0.14; within 1σ counts as a pass in
  the pass rates). A command with only fugitives left is scored on where they are, if the keyframe gives a
  position.
- **Contact.** An engagement keyframe (`"kind": "engagement"`) names a command or list of commands on each side
  (`a`, `b`; subordinates included) and an expected state: `engaged` through a window [`from`, `to`],
  `not_engaged` through a window, or `first_contact` at `at`, each with a timing sd in minutes. The engine logs,
  every tick, which pairs of commands are touching (fugitives being cut down included) and which are hitting each
  other with missiles; `mode` picks `melee` (default), `missile` or `any`, and `on` can require the contact to
  strike `b` on its `flank`, `rear` or `flank_or_rear`. The timing miss over sd is a z, scored exp(−z²/2) with no
  pass bonus: for a window the miss is the minutes that do not match, read as the equivalent timing shift. A lull
  of up to 3 minutes is the same fight. The 15 battles carry 6-10 keyframes each, derived in
  `docs/research/grading/<battle>.md` (section "Contact keyframes").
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

**Other checks.** Loss checks count killed + wounded + captured by default; `"count": "killed"` (or `"captured"`)
on `losses` and `loss_ratio` scores the dead alone, and every check whose source figure is of the dead uses it.
Times in windows count from the scenario's `start`; first contact is recorded on the tick it happens. A scenario whose checkpoints name an unknown command, side or
zone, a malformed clock, or a field the format does not know fails to load (it used to score silently against
command 0, side 0 or t = 0).

**Breakdown.** `eval` prints, per battle, every checkpoint, then the aspects (closeness, weight, points of
fidelity each costs), the worst checkpoints ranked by points lost (what the median run did against what was
expected, and the z per component), and a per-command table (mean disposition z for position, facing, front and
depth; mean contact z; physical violations by its bodies). Given several scenarios it ends with a suite summary:
mean closeness per aspect and the worst checkpoints overall. Each battle also reports the share of its score
carried by checks that never vary with the seed.

```bash
battlesim eval scenarios/cannae.json --runs 4                  # text breakdown
battlesim eval scenarios/*.json --runs 4 --top 10              # all battles, then the suite summary
battlesim eval scenarios/*.json --runs 4 --json > eval.json    # the same as JSON
BSIM_EVAL_JSON=1 battlesim eval ...                            # text plus one EVAL_JSON line per battle
python3 scripts/analysis/fidelity_report.py eval.json --real-only > report.md
python3 scripts/analysis/fidelity_report.py variant.json --vs base.json --real-only   # A/B by aspect
```

The latest breakdown at the current defaults is `docs/research/audit/fidelity_breakdown.md`.

Measured values at the current defaults under the current score (contact and physical aspects included), 15
battles × seeds 1–8; noise is about ±5 per battle at 8 seeds. The mean was 72.8 before this round's melee-rate,
re-form, arrival and script-trigger fixes, and 69.8 before the command, line-keeping and casualty fixes. Per-aspect
points and the worst checkpoints of every battle are in `docs/research/audit/fidelity_breakdown.md` (seeds 1–4).

| Battle | Fidelity | | Battle | Fidelity |
|---|---|---|---|---|
| Pydna | 86 | | Cowpens | 75 |
| Agincourt | 86 | | Cynoscephalae | 74 |
| Pharsalus | 82 | | Austerlitz | 74 |
| Gaugamela | 82 | | Cannae | 69 |
| Marathon | 80 | | Hydaspes | 67 |
| Zama | 78 | | Hastings | 67 |
| Thermopylae | 78 | | Leuctra | 60 |
| Waterloo | 75 | | **Mean** | **75.6** |

Held-out mean is 74.2 at the current defaults (4 runs each; Adrianople 89, Carrhae 83, Leuthen 71, Rocroi 66,
Bannockburn 62), against about 72 on an older engine under the old score. The held-out battles are run only by a
separate agent, which reports the scores and nothing else.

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

### One tick (dt = 2 s by default)

1. **Command:** script entries fire (on a clock time or a condition), orders are distributed down the
   hierarchy, and leaders move to their posts.
2. **Perception:** what each body can see is computed from line of sight over terrain, fog, darkness and
   smoke. Bodies remember the last-seen position of an enemy that has gone out of sight. Threats to the
   flank and rear are evaluated geometrically.
3. **Tactics:** within its orders, each body chooses its target, facing, formation and mode: advance, hold,
   fire, charge, skirmish, evade, pursue, rally or withdraw. Horse archers keep to bowshot, and javelin
   cavalry skirmish.
4. **Movement:** gaits come from the energy cost of locomotion; terrain and slope cost energy and
   cohesion. Formed bodies dress on their neighbours and wheel at physical rates. Loose bodies turn on
   their own ground. Fugitives look for a way round obstacles.
5. **Fire:** muskets, rifles, bows, crossbows, slings, javelins, roundshot and canister.
   - Hit chance comes from sourced test-firing curves.
   - Line of fire is masked by friendly bodies, per weapon trajectory.
   - Shot that cannot be answered harms morale more.
6. **Melee:**
   - **Contact geometry:** each pair of bodies in contact fights across the faces that touch.
   - **Lethality** is a per-matchup formula: weapon class, armour penetration against protection, reach,
     quality, cohesion, fatigue and charge impulse.
   - **Push** depends on depth and mass.
   - **Tempo:** fights come in bouts and lulls, and bodies wrap round an overhanging flank.
7. **Morale:**
   - **Drains:** losses, suppression, flank and rear threats, contagion from visible fugitives, fatigue,
     and being pushed back.
   - **Recovery:** helped by leaders and support behind.
   - **Shocks:** news of a disaster, such as the commander killed or an elite corps broken.
   - **Army break:** an army breaks when too large a share of its committed men are lost or fleeing.
8. **Physiology:** fatigue, heat strain, breath, and recovery of energy during lulls.
9. **Surrender and pursuit:** pursuit losses depend on relative speed and armour; quarter is given or
   refused according to era and culture.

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

Every engine change lands behind a field in `crates/sim/src/tuning.rs` that defaults to the old behaviour.
It is A/B tested over the whole suite, then adopted by flipping its default. Any run can override switches:

```bash
BSIM_TUNE='{"contact_face_k":3,"flank_once_k":1}' ./target/release/battlesim eval scenarios/cannae.json --runs 4
```

A scenario can also carry its own `"tuning"` block.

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

---

## Research and documentation

| Path | Contents |
|---|---|
| `docs/VALIDATION.md` | Validation methodology and the root-cause log of past fixes |
| `docs/design/` | Design notes and modelling principles |
| `docs/research/params/` | Sourced parameter notes, e.g. melee tempo (Sabin, verified), leader risk, compression and crush, armour masses, rout and pursuit, musket fire |
| `docs/research/conduct/` | How each battle was actually fought, from the primary sources |
| `docs/research/grading/` | The checkpoint proposals for each battle |
| `docs/research/audit/` | Compensation audits (combat, morale, constants) and the fix reports: contact geometry, melee and pursuit, morale mechanisms, leader risk, fire geometry, line engagement |
| `docs/research/*_report.md` | Battle deep dives: Marathon, Leuctra, Hydaspes, Cannae, Pharsalus, Hastings, Agincourt, Carrhae, and others |
| `heldout/` | The held-out validation set and its results (maintained by a separate agent) |

---

## Debugging a battle

When a run diverges from history, the workflow is: trace, find the mechanism, compare it with how real
troops behaved, and fix the model.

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
- teleports.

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
| `podab.sh <label> '<tune json>'` | Sequential A/B: starts at 4 seeds and extends to 8, 16 and 24 only while the summed real-battle delta is inside its 2σ noise band |
| `podq.sh` | Show the queue |
| `podget.sh A B` | Compare two results |
| `podwait.sh` | Wait for a label to finish |
| `podfull.sh` | Fetch full per-scenario output |
| `podcancel.sh` | Cancel queued jobs |

The pod's address comes from the `RUNPOD_TERM_URL` environment variable or an untracked local config file.
It is never committed.

---

## Repository layout

```
crates/sim/        engine: world.rs (state), sim.rs (tick loop), command.rs, tactics.rs, movement.rs,
                   combat.rs, firegeo.rs, morale.rs, physio.rs, terrain.rs, env.rs, spatial.rs, tuning.rs
crates/sim/data/   unit types, weapons, formations and doctrines per era
crates/cli/        battlesim command-line tool (run, timeline, eval, bench)
crates/wasm/       WebAssembly bindings for the viewer
web/               PixiJS viewer (index.html, app.js)
scenarios/         15 battles, plus tests/ with 25 micro tests
scripts/           eval_all.sh, compare.sh, build_web.sh, analysis/, runpod/
docs/              validation, design, research, screenshots (docs/img)
heldout/           held-out validation battles and results
```

## Status

**Recently adopted** (all now defaults; each has a report in `docs/research/audit/`):
- **Physical plausibility is enforced, not scored.**
  - Every position change goes through `World::displace`, which caps it at the body's pace and stops it at contact.
  - Friendly overlaps are resolved every tick, and a stuck pair is an invariant violation.
  - Fugitive crowds and loose bodies are solid to formed enemies (`fug_solid_k`): pursuers stop at the crowd and
    cut it down there, and a breaking line about-faces where it stands instead of sweeping its box into the enemy.
  - `battlesim inv` reports zero friendly overlaps, enemy interpenetrations, fugitives inside enemy bodies, pace
    violations and teleports on all 15 battles, seeds 1–4.
- **Scoring with a detailed breakdown.** Disposition (where each block stands, its facing and its size at each
  keyframe) and contact (which block is engaged with which) are the two heaviest aspects. `eval` prints the
  points lost per aspect, the worst checkpoints and a per-command table (`fidelity_report.py` turns it into markdown).
- **Bugs found by a five-area audit and fixed:**
  - pila thrown for the whole body by the front rank only;
  - rear ranks never firing;
  - melee that never tired anyone;
  - typos in scenario files silently ignored (`BSIM_TUNE` and tuning keys are now strict);
  - a stale commander-in-chief (Gyrth at Hastings);
  - dead triggers.
- **Hand-set compensations replaced by mechanisms:**
  - per-battle army-break values and about 110 tuned triggers;
  - off-map pursuit and recall;
  - fatigue in melee;
  - pike-phalanx gaps on broken ground;
  - relief into the interval.
- **Command:**
  - orderly retreat;
  - panic spreading from a broken wing (contagion);
  - succession when a general falls;
  - rallying;
  - a sourced commander-in-chief for every side.
- **Line keeping:**
  - lines close the gap left by a body that has routed, surrendered or left the field;
  - supporting lines halt at their station behind the line they support and follow it (Livy 8.8, Polybius 15.13);
  - the audit's idle-sliding measure (`drift_idle`) is down from 0.58 to 0.01.
- **Melee kills at the sourced rate.** The global melee scale was a per-army band of the victors' dead read as
  casualties per engaged man; the sourced conversion (`melee_mult` 1.95, with `steel_k` for bayonet fights and
  `standoff_k` for the pike hedge) has bodies rout after realistic losses (melee_rate_report.md,
  melee_unblock_report.md). Fatigue lowers the level morale settles at instead of draining it flat (`fat_target`).
- **Script triggers are events.** A `routed` condition stays met once the command has been beaten that far, so a
  sortie that broke and rallied still counts as routed (Hydaspes: Alexander's attack was never ordered before).
- **Smaller adoptions:**
  - horses draw off from elephants (Arrian 5.10–11);
  - skirmishers evade a charge once, not repeatedly;
  - the first volley is fired once;
  - a body wedged between two friends no longer edges to and fro every tick while re-forming;
  - elephants and chariots riding back onto the field are checked against their friends' beasts;
  - when both armies break, the one that broke first is the beaten one (`first_break_k`);
  - the Indian bow, drawn set on the ground, loses its rate of shooting on wet ground (Curtius 8.14.19, verified in
    the Latin; `ground_rest_k`);
  - a held line keeps its front, cohesion is counted once in the push, and the flat push and flank drains are
    replaced by ground given and by flank harm (rout_attrition_report.md).

**Known problems:**
- Leuctra (60): the Spartans win every seed. The Spartan horse sometimes beats a Boeotian squadron and charges the
  Sacred Band; the Theban column wheels onto it and is taken in flank by the Spartiates.
- Cannae (69): the left-wing maniples rout from the flank attack before the encirclement closes, so the Roman army
  breaks about 08:00 and Carthaginian losses are 3% against the sourced 12-16%.
- Hastings (67): Harold can fall hours early (13:10 in seed 1) and the English army breaks about 14:00 against the
  sourced 16:00-18:30; Gyrth and Leofwine are rarely killed.
- Hydaspes (67): the Indians still win about one seed in five.
- Zama: the returning horse does not take the Carthaginian rear. Off-by-default switches for a commanded pursuit
  that follows its quarry off the map wait on the facing audit (pursuit_return_report.md).
- Some Waterloo battalions keep facing the last body they attacked instead of their division's front.
- Holes in lines come mostly from a changed course of battle, and lines in attack mode never close their intervals.
