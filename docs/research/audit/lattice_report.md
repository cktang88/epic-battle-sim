# The cell lattice, phase 1 (`lattice_k`): bodies as cells, drawn as men

Design: docs/design/lattice.md (sections 1-5; status and measurements in 6-7).

## The fault

The user: "theres still lots of x's in lines ... the whole army sim as blocks ... w the 8 segments, should never be
like that should always sim the cells and the lattice connections instead". Two causes, both in the box model:
1. **Drawn folds.** web/app.js drew each body as its box with the front edge set back by `seg[k]` up to twice the
   half depth (`hd - sg(k, 2*hd)`). combat.rs `deform` piles the push of each contact on the segments it covers and
   caps at `depth + 10 m`, so a segment can be set back through the body's own rear edge: the outline crosses
   itself, a V or an X. Audit `xself` (new): 0.05-3.56 folded bodies a snapshot (Cynoscephalae 3.56, Pydna 3.22,
   Marathon 1.98, Austerlitz 1.86, Zama 1.02; seeds 1-2, table below).
2. **Rigid boxes.** Neighbouring boxes turn about their own centres and meet corner to corner at angles; nothing
   ties one maniple's front to the next. The engine keeps formed boxes apart (box `xcell_f` 0 on most battles; the
   residue is horse and foot boxes the engine itself lets overlap), so the X's on screen were the folds, the angles
   and the loose screens drawn as ruled lines.

## Phase 1

- crates/sim/src/lattice.rs: each body is cut into cells of a drill sub-unit (60 foot: a century, Polybius 6.24
  [S], a half-company/section, Reglement 1791 [S]; 30 horse: a turma, Polybius 6.25 [S]) by its ranks and frontage
  per man (lattice.md 2.1). Per tick: slots from the body's frame (the ordered move) bent by `seg`; cells carried by
  the slot's displacement and re-dressed toward it at a rate from drill x cohesion; lateral and depth bonds (rest =
  slot distance, slack from cohesion); rectangle contact between cells of bodies that hold ground against each other
  (friends by the invariants' own rule, enemies both formed); impassable ground. Position-based dynamics, 4 + 6 sweeps.
  Constants marked [U] in the code and the design (tau 2 s, the 1.25 pace margin, the slack law, band of 4 ranks).
- The sim reads nothing back from the lattice in phase 1: `lattice_k` 0 (default) allocates nothing.
- dots.rs: each man stands in the cell that holds him. Two viewer bugs found and fixed on the way: figures overshot
  on a long render step (Cannae 07:30 after one `sim_advance(3600)`: mean 930-2,100 m off their body, now 13-21 m:
  the step is capped at the distance to the man's place); loose-order men stood on ruled files and two screens
  passing drew an X (now scattered over their files, elem_w > 0, not beasts).
- web/app.js: no box, no 8-segment polyline. A soft blob per cell (far and mid zoom), a faint shadow under the men
  (close zoom), a thin front cue along the front row's front edge, a small standard at the body's centre, the
  selected body's cells outlined. The WASM build always runs the lattice (wasm sim_load).
- scripts/analysis/realism_audit.py: `xcell_f`/`xcell_e` (pieces of two formed bodies, cells or boxes, on each other
  by > 0.5 m, from snapshot key `cl` with BSIM_SNAP_OUTLINE=1) and `xself` (the old drawn outline crossing itself,
  key `ol`).
- crates/sim/tests/lattice.rs: four interpenetration micro tests (lines passing, three-block pivot, Cannae crush,
  close interval) run on and off: same battle bit for bit, and no two bodies' cells overlap by 0.6 m at any tick.

## Gate

- Off = main: 15 battles x seeds 1-4 eval identical line for line (1fbe879 release vs this build at 0 and at 1).
  The A/B of the switch is 0 by construction (no reads); 15 x 24 not run for that reason. inv unchanged by the same
  argument (no engine state is written).
- Realism audit: every existing metric identical (same runs); crossing metrics in the table.
- Cost (lattice on): Cannae 249 us a tick (9%), Waterloo 528 us (17%); eval 15 x 4 182 s -> 296 s on a shared
  machine. Engine default stays 0 until phase 2 makes it the physics; the viewer pays it (5-12 ms a draw).

## Crossing lines, seeds 1-2 (per 300 s snapshot)

| battle | box: xcell_f | box: xcell_e | box: xself (drawn X/V) | lattice: xcell_f | lattice: xcell_e | lattice: xself |
|---|---|---|---|---|---|---|
| agincourt | 0.00 | 0.00 | 0.29 | 0.00 | 0.00 | 0 |
| austerlitz | 0.00 | 0.00 | 1.86 | 0.01 | 0.01 | 0 |
| cannae | 0.00 | 0.00 | 0.57 | 0.26 | 0.00 | 0 |
| cowpens | 0.00 | 0.00 | 0.45 | 0.00 | 0.00 | 0 |
| cynoscephalae | 0.52 | 0.00 | 3.56 | 0.08 | 0.04 | 0 |
| gaugamela | 0.07 | 0.00 | 0.09 | 0.00 | 0.00 | 0 |
| hastings | 0.00 | 0.00 | 0.61 | 0.01 | 0.00 | 0 |
| hydaspes | 0.15 | 0.00 | 0.05 | 0.00 | 0.00 | 0 |
| leuctra | 0.00 | 0.00 | 0.33 | 0.00 | 0.00 | 0 |
| marathon | 0.00 | 0.00 | 1.98 | 0.00 | 0.00 | 0 |
| pharsalus | 0.00 | 0.00 | 0.40 | 0.01 | 0.00 | 0 |
| pydna | 0.00 | 0.00 | 3.22 | 0.04 | 0.00 | 0 |
| thermopylae | 0.00 | 0.00 | 0.16 | 0.34 | 0.00 | 0 |
| waterloo | 0.00 | 0.00 | 0.77 | 0.32 | 0.00 | 0 |
| zama | 0.09 | 0.00 | 1.02 | 0.00 | 0.01 | 0 |

Summed over the 15 battles: 16.3 crossings a snapshot as the box was drawn (15.4 of them folds) -> 1.1 on the lattice.

## Screenshots

docs/img/lattice/cannae_closeup_lattice.png (Cannae 07:30, the README close-up's view, z 1.4) and
docs/img/lattice/waterloo_closeup_lattice.png (Waterloo 17:00 at Hougoumont, the README close-up's view, z 1.0);
before: docs/img/cannae_closeup.png.

## Open (phase 2 on)

- The box still moves the body and the cells follow: where the box stands on a cliff (Thermopylae pass) or presses a
  friend (Austerlitz, Waterloo lines one behind the other; Cannae maniples pushed back onto the next line in melee)
  the cells are squeezed and overlap. Phase 2 fits the frame to the cells.
- Manipular maniples are a single cell wide (file_w 1.8 m open order: 15 files = 27 m), so the Roman lines are
  still blocks: the maniple is the sub-unit. Whether the century (half-maniple, side by side) should be the cell is a
  source question for phase 2.
- Loose screens crossing each other: the men pass through each other's files (occ_pair); drawn scattered now.
