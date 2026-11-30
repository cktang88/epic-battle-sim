# Sub-unit cells inside each block (design, proposed)

## Why
Today an element (maniple, cohort, battalion, warband) is one rigid oriented box: one facing, one
morale, one cohesion, one fatigue, plus a cosmetic front-line deformation (`seg`). That cannot
produce, from the underlying factors, behaviour the sources describe:
- part of a body turning to face a flank while the rest fights front (Caesar's third line facing
  about at Bibracte, BG 1.25; refused flanks; Polybius 18.26 on the phalanx's difficulty);
- dissolution starting at the rear ranks, which feel the danger without fighting (du Picq; Caesar
  BG 2.25 at the Sabis, rear ranks drifting away);
- one end of a line routing before the other, gradual shedding vs sudden collapse;
- a body bulging, thinning or tearing (the Cannae crescent is several blocks only because of this).

## Model
Each element keeps its identity (command, orders, type, formation) but is made of cells:
- **Lateral segments** L (4-8 across the front, by width): own position offset and facing.
- **Depth bands** D (front ranks that can strike = formation `melee_ranks`; the rest): own morale,
  fatigue, men. The front band fights and tires; the rear band takes fear (threats, contagion,
  what it sees) without fighting -- rear-first dissolution and line relief then emerge.
- **Formation bond** pulling cells to their slots in the formation, strength from drill x cohesion.
  A drilled, cohesive body bends and recovers; a disordered one comes apart. A cell whose morale
  breaks detaches and routs on its own; the body shrinks; when too few cells remain the element
  routs.
- Melee contacts and pressure are computed per front cell (only cells actually in contact fight:
  "only the front line can hit"), so a long line engaged at one end fights only there.
- Fire, flank threat and visibility are evaluated per cell (a flank threat on the left segments is
  not felt the same on the right).

## Cost
~L x D (8-16) cells per element; Zama 261 elements -> ~3,000 cells. Neighbour queries already
use a grid; well within budget for the CLI and still viable for the WASM viewer.

## Phasing
1. Depth bands only (front/rear morale and fatigue) -- tests rear-first dissolution and relief.
2. Lateral segments with own facing -- partial wheel, refused flank, per-segment flank threat.
3. Detachment of broken cells -- progressive vs sudden collapse.
Each phase: micro tests in scenarios/tests, then the 15 training battles and the held-out set.
Depends on: the morale-rate rework (rates_audit.md, morale_dynamics.md, flanking_dynamics.md,
reinforcement_morale.md), so the per-cell morale uses the reworked, sourced terms.

## Status (2026-11-30)
- Phase 1 (depth bands): ON by default.
- Phase 2a (re-facing cells, lateral cell morale): implemented, merged OFF (`second_front_k`,
  `seg_*` = 0). See VALIDATION.md. Next:
  - per-cell contacts (only the cells touching an enemy fight);
  - per-cell flank threat;
  - cell-to-cell panic and breakthrough spread judged on the held-out set.
- Phase 3 (detachment of broken cells): segments already shed files; next, a broken segment
  becomes its own routing body.
