# The cell lattice: bodies as lattices of sub-units (design)

Supersedes docs/design/subunits.md (its phases 1-2a: depth bands, `seg*`, `turned*`, `second_front_k`).

Marks: [V] read in a source, [S] from a secondary source or the repo's research notes (not re-read here),
[U] unsourced (debt), [D] derived by stated arithmetic from marked inputs.

## 1. Why

Today an element is one rigid oriented box (`pos`, `facing`, `width`, `depth`, `ranks`) plus semi-physical
lateral segments (`seg`, `seg_mor`, `seg_gone`, `seg_engaged`: `[f32; NSEG = 8]`), `turned`/`turned_rear` and
depth bands. The user sees the faults of that model on screen and in the traces:

- **"X's in lines."** A body's outline is the box with its front edge set back by `seg` (web/app.js `draw`:
  `hd - sg(k, 2*hd)`, capped at twice the half depth). `combat.rs deform` adds the push of a contact to the
  segments it covers, removes only the common part, and caps at `depth + 10 m`, so one segment can be set back
  through its own rear edge: the outline folds into a V or an X (docs/img/cannae_closeup.png, the hastati of the
  Roman left at 07:30). Neighbouring boxes meet at angles, corner to corner, because each box turns about its own
  centre; nothing ties the end of one maniple's front to the next one's.
- **Rigid bodies cannot deform round friends and obstacles.** Every stuck/stalled family in
  docs/research/audit/stuck_report.md is a rigid footprint against something it could have flowed round:
  a gallop stride cutting a friend's corner (Austerlitz s1 5e Chasseurs), a corner of the footprint on La Haye
  Sainte's buildings (Waterloo s6 9e Cuirassiers), friend-held marches (~850k body-s, friendheld_paused_notes.md).
  The rules that answer them (oblique, side-step, march_hold, barred_k, step_room_k, line_room_k, unjam_k,
  give_way, horse_lanes, screen_pass) are all special cases of "a body of men flows round what it meets".
- **One facing per body.** A body in hand contact is turned as a unit: the about-face branch in movement.rs runs
  before the "locked in contact cannot wheel" branch, so a phalanx in melee given the general retreat faces about
  and walks off unharmed (Pydna s1: 12 of ~55 phalanx bodies, breaknews_paused_notes.md cause 1).
- **Press and protection are element-level.** `press_friend`, `packed`, the compression crush and the flank threat
  are computed from whole boxes; a gap in a line is only a gap between boxes, never inside one.

## 2. The model

Each element is a lattice of **cells**. A cell is a drill sub-unit (a file-group of a few files x the ranks of one
depth band). The element keeps identity, command, orders, type and formation; its `pos`/`facing`/`width`/`depth`
become **derived aggregates** of the cells (a fitted frame) used by command and tactics.

### 2.1 Cell size (formula, not a constant)

A cell holds about one drill sub-division of the period:
- foot: `M_foot = 60` men. Roman: a maniple of 120 is two centuries (Polybius 6.24 [S]; close_order_infantry.md
  section 4 [S]); Napoleonic: the company (120-140 at the 1808 establishment [S]) drills as two sections/pelotons
  (Reglement 1791 [S]; Dundas 1792 half-companies [S]).
- horse: `M_horse = 30`: the Roman turma of 30 (Polybius 6.25 [S]); half a Macedonian ile of 64 [S]; a Napoleonic
  troop is ~half a squadron of 100-150 [S] so 30 is at the low end [U].
- beasts, cars, guns: one cell per element of the formation's `elem_w` grid row (an elephant, a car, a gun section)
  grouped to at least 20 m of front [U].

Depth bands: a cell spans `band = max(melee_ranks, 4)` ranks [U on the 4]; `nv = clamp(ceil(ranks / band), 1, 4)`.
The front band holds the ranks that can strike (`melee_ranks`, Polybius 18.29-30 [S]: five sarissae project beyond
the front; the rest lean on the men in front), the rear bands are the ranks that press and feel fear without
fighting (du Picq [S]). Files per cell `f = max(1, round(M / min(ranks, band)))`, cell front `cw = f x file_w`
(the formation's frontage per man), lateral count `nu = clamp(round(width / cw), 1, 24)`.

Examples (current data): a Napoleonic battalion of 600 in line3 (file_w 0.6 m): f = 20, cw = 12 m, ~10 x 1 cells.
A manipular maniple of 160 at 8 ranks (file_w 1.8 m): band 4, nv = 2, f = 15, cw = 27 m -> 1 x 2 (the maniple
IS the sub-unit). A sarissa syntagma 256 at 16 ranks: band 5, nv = 4, f = 12, cw = 12 m -> 1 x 4. A Gallic
warband of 4,000 in deep_mass (20 ranks, 0.8 m): band 4, nv = 4, f = 15, cw = 12 m -> 24 x 4: a body that can
take the crescent's curve in itself.

Total cells: Waterloo ~ 3,000, Zama ~ 2,500 [D, from men / M] (section 6).

### 2.2 State (SoA, cache and WASM friendly)

`World.lat: Lattice`, flat arrays indexed by cell, cells of one element contiguous (`el_start[e]`, `el_n[e]`):

| array | type | meaning |
|---|---|---|
| `px, py` | f32 | position (m) |
| `vx, vy` | f32 | velocity (m/s) |
| `fa` | f32 | own facing (bearing) |
| `col, row` | u8 | lattice index (u across the front, v from the front) |
| `men` | f32 | men in the cell (phase 3) |
| `mor, coh, fat` | f32 | offsets from the element's morale, cohesion, fatigue (phase 3) |
| `alive` | u8 | 0 = detached / gone (phase 3) |
| per element: `nu, nv, cw, cd` | | lattice shape, cell front and depth (m) |

No `Vec` per cell, no pointers; the solver walks the arrays in order and the per-element ranges split cleanly
for rayon (CLI) and run serial in WASM.

### 2.3 Integrator and stability

Position-based dynamics (Muller et al. 2007), unconditionally stable at the engine's dt = 2 s:
1. **Predict.** Each cell moves toward its **slot** (section 2.4) by at most `v_cell x dt`, a fraction
   `a = 1 - exp(-dt x drill x cohesion / tau)` of the way: a drilled, ordered body re-takes its slots fast;
   a disordered one drifts. The slot's own displacement this tick (the ordered move) is carried first, so a
   marching body's cells do not trail it; the deviation then relaxes by `a`. The step is capped at
   `v_cell x dt`, `v_cell` = the body's pace bound (phys.rs `speed_bound`, the drill paces of
   docs/research/params/drill_paces.md) x 1.25 [U]; `tau = 2 s` [U].
2. **Constraints**, `K = 4` Gauss-Seidel sweeps [U] (each projects positions only):
   - *lateral bonds* (same row, adjacent columns), rest = `cw`; free between `(1 - c) cw` and `(1 + s) cw`, with
     `s = 0.1 + 0.6 (1 - cohesion)` [U] (a disordered line stretches and gaps), stiffness `drill x cohesion`;
   - *depth bonds* (same column, adjacent rows), rest = `cd`, same law; carries the push (2.6);
   - *contact*: a cell is the rectangle `cw x cd` it is drawn as; two cells
     of different elements that hold ground against each other (phys.rs `occ_body` + `occ_pair`, not passing in a
     relief) are pushed apart along their least-overlap axis (separating axis test), split by inverse men. Lines are chains of rectangles,
     so two lines can touch but **never cross**;
   - *ground*: a cell on impassable ground for its kind (terrain `move_cost >= 99`) goes back to where it was,
     before the contact-only sweeps and at the end; off the map is open ground.
   K = 4 sweeps of bonds + contact, then 6 sweeps of contact alone [U], so the bonds' pull leaves no overlap.
3. **Velocity** `v = (p - p_prev) / dt` (render; phase 2 uses it for inertia and push).

### 2.4 Slots, formations and facing (formations become slot layouts)

A slot is `frame.pos + R(frame.facing) (u, v)` with the formation's layout:
- *line, block, column, mass*: a `nu x nv` grid; `nu, nv` re-derived each tick from the current front, so a change
  of formation re-lays the cells and **the cells walk to their new slots at the drill rate** (2.3), instead of the
  `form_target`/`form_left` timer (phase 5);
- *square* (`all_round`): the cells on the perimeter, each facing out; *orbis* (BG 4.37, 5.33 [S]) the same on a
  circle; *wedge/cuneus* a triangle of slots; *crescent* the line's slots bowed by the order's `bow` (Polybius 3.113
  [S]); *echelon* the line's slots stepped back per cell; *open order* the grid at the formation's file_w with
  friends' cells passing (occ_pair); *testudo* a tight grid at elem spacing; *column of attack deploying into line*
  the column grid re-laid as a line grid with the head cell as pivot.
- every cell has its own **facing**. Phase 4 turns cells to meet a threat off the front: the cells nearest a flank
  threat wheel back (refused flank), rear-band cells face about (Caesar's third line, BG 1.25 [S]); the element's
  facing is the men-weighted mean of the front band. This replaces `turned`, `turned_rear` and `second_front_k`.
- a cell in hand contact cannot turn its back: its facing is locked to the contact and it can only step back
  facing (fixes the Pydna about-face; du Picq: "would be killed if he turned his back" [S]).

### 2.5 The frame (derived aggregates)

Command, tactics, orders and morale keep working on the element. Phase 1 keeps the existing box motion as the
**ordered move** (where the drill would put the body) and lets the cells follow it. Phase 2 inverts it: the frame is
fitted to the cells each tick (`pos` = men-weighted centroid, `facing` = the front band's mean facing, `width` =
front-band extent, `depth` = band extent), so a body held by its men is held, and the box collision
(phys.rs `displace`, `collide_len`, `clear_step`, `ground_len`, `resolve_friend_overlaps`, `separate`) is replaced
by the cells' contact constraint.

### 2.6 Pushing (othismos, press, crush)

Pressure is force through the lattice. Each cell carries a scalar `push` (N-equivalent, men x lean): the rear bands
add their men's lean to the cell in front through the depth bond (Thucydides 4.96 [S]; Xenophon Hell. 4.3.19 [S];
the deep Theban column at Leuctra, Xen. Hell. 6.4.12 [S]); a front cell in contact with an enemy cell pushes it
along the contact normal with its push minus the enemy's; the net displaces both lines. A cell packed between
friends and enemies with no free direction (all bonds compressed past `(1 - c) cw` and contacts on its front) is
**compressed**: the existing compression crush (compression_crush.md [S]) takes its rate from the cell's
compression instead of the element's `packed` flag (Cannae encirclement; Agincourt press). This replaces
`press_friend`, `press_recv/press_out` and the element `packed` logic (phase 3b).

### 2.7 Mutual protection, breakthrough, roll-up

A cell's flank is covered when its lateral neighbour is present and the bond holds (stretch < `1 + s`): the shield
of the man on the right (Thucydides 5.71 [S], the drift to the right). A torn bond (stretch beyond `1 + s` or the
neighbour detached) exposes the two cells' inner flanks: an enemy cell in contact there strikes a flank
(combat.rs `Aspect::Flank`) and the flank threat in morale is felt per cell. Support from behind is the depth bond to
the cell behind (du Picq on support [S]). Breakthrough and roll-up then emerge: a gap tears, the cells beside it
are flanked, they break, the next bond tears.

### 2.8 Contact, melee, fire, visibility per cell pair (phase 3)

- melee: contacts are capsule-capsule pairs within `reach`; the engaged front of an element is the sum of its cells'
  contact widths (replacing `seg_engaged`, `contact_w`, the box-edge `face_contact`), the aspect is from the struck
  cell's facing;
- fire: targets are cells; the beaten zone covers cells (firegeo.rs uses the cell outline);
- flank/rear threat, visibility, front_enemy: per cell, aggregated with men weights for element-level decisions.

### 2.9 Morale and detachment (phase 4)

Per-cell offsets `mor, coh, fat` (replacing `seg_mor`, `seg_gone`, depth band morale): fear arrives where it comes
from and spreads through bonds; a cell whose morale breaks tears its bonds and becomes its own routing body (a new
element of the command), the element shrinks; when too few cells remain the element routs.

### 2.10 Rendering: an aerial view of men, placed by the cells

No box outlines and no 8-segment polyline (user direction 2026-12-04). The viewer draws men:
- **near zoom**: one figure per `men_per_dot` men, each in the frame of the cell that holds it (dots.rs), so files
  and ranks show in close order and loosen and fray with the cell's disorder; where a bond tears the gap shows;
  fallen men stay where they fell; routers scatter from their cell. Horse are larger elongated figures, guns are a
  piece with its team, skirmishers stand loose. Colour from the army/uniform, varied per figure (no flat fill).
- **far zoom**: a soft density blob per cell (a blurred sprite stretched to the cell's capsule), so a line reads
  as a continuous band that bends with its cells, never a rectangle.
- **identification without outlines**: a faint shadow under each cell, a thin dark front cue along the front
  row's front edge, a small standard marker at the frame centre; the label on hover or at the zoom that shows it;
  the selection highlight (the cells' outline) only for the selected body.
- **budget**: all figures and blobs are instanced sprites in one ParticleContainer per layer; the lattice render
  buffer is one flat Float32Array (`lattice_render`: x, y, facing, cw, cd, element, row|col<<8, flags per cell).

## 3. Mapping of the existing code

| subsystem | box today | on the lattice |
|---|---|---|
| render (web/app.js `draw`, sim.rs `render_buffer`) | rect + `seg[8]` front | outline through the cells (front row's front corners, rear row's rear corners), phase 1 |
| figures (dots.rs `slot_target`) | slot in box frame bent by `seg` | slot in the frame of the cell holding it, phase 1 |
| march (movement.rs `movement_phase` 54-915) | box step + oblique/side-step/hold rules | frame = ordered move (ph. 1); cells flow round (ph. 2); the special cases go (ph. 5) |
| collision (phys.rs `displace`, `collide_len`, `ground_len`, `clear_step`, `resolve_friend_overlaps`, movement.rs `separate`) | OBB/Occ sweeps | capsule contact + ground constraints (ph. 2) |
| deformation (combat.rs `deform`, the wrap curl at 3575, movement.rs `relax_segments`) | `seg` | push on the struck cells; `seg` derived from cells (ph. 2), then removed (ph. 5) |
| contacts (combat.rs `face_contact`, `contact_w`, `seg_engaged`) | box edges | capsule pairs (ph. 3) |
| press/crush (combat.rs `press_friend`, `packed`) | element flags | force through bonds (ph. 3b) |
| fire (firegeo.rs) | target box | target cells (ph. 3) |
| morale bands (`seg_mor`, `seg_gone`, depth bands) | per segment | per cell (ph. 4) |
| facing (`turned`, `turned_rear`, `second_front_k`, about-face) | element | per cell (ph. 4) |
| formation change (`form_target`, `form_left`, `reshape_to`) | timer + reshape | re-laid slots (ph. 5) |
| invariants (phys.rs `check_invariants`), audit | OBB overlap | + cell-outline crossing (`xcell`, ph. 1) |

## 4. Performance budget

Per tick: predict O(cells), K sweeps of O(bonds) + O(contact pairs) through a uniform hash of the cells (bucket
24 m). ~3,000 cells, ~6,000 bonds, ~10 neighbours each: ~10^5 capsule tests per tick, about 0.3 ms native [U, to be
measured: section 7]. Eval runs 15 battles x seeds on the CLI: target <= +15% wall time at phase 1; the WASM viewer
runs at 60x-1200x and must stay real time (at 1200x, 10 ticks a frame: <= 3 ms a frame for the lattice).

## 5. Phased migration (each phase behind `lattice_k`, off = byte-identical, gated)

| phase | switch | content | gate |
|---|---|---|---|
| 1 | `lattice_k` 1 | lattice simulated every tick (slots from the box frame + seg, bonds, capsule contact friend and enemy, ground); viewer draws men placed by the cells (2.10), no boxes; dots in cell frames; `xcell` audit metric. The sim reads nothing from it: eval identical by construction | eval identical; perf; audit xcell lattice vs box |
| 2 | `lattice_k` 2 | frame fitted to the cells (the body is held where its men are held); `deform` pushes cells; `seg` derived from the cells | 15 x 24 A/B, inv, audit |
| 3 | 3 | contacts, melee, fire, threat, visibility per cell pair; push through bonds; crush from cell compression; covered flanks | same |
| 4 | 4 | per-cell facing, morale, cohesion, fatigue; detachment of broken cells; cells in contact cannot turn their backs | same |
| 5 | default | remove `seg*`, `turned*`, `second_front_k`, the box collision and the march special cases it made necessary; formations as slot layouts; `form_left` timers go | same + dead-code delete |

Acceptance cases on the battles (traced per phase, from the paused workstreams' notes):
- **Pydna s1, the general retreat reaching phalanx bodies in hand contact** (breaknews_paused_notes.md cause 1:
  12 of ~55 face about at t 8372 and walk off unharmed): phase 4, cells in contact step back facing.
- **Cynoscephalae, the tribune's 20 maniples** (Polybius 18.26 [S]; breaknews notes cause 3: ordered 10:05, they
  straggle, stand Idle at the via, one reaches melee at 11:20): phases 2 and 5, a march that flows round friends.
- **Friend-held marches** (friendheld_paused_notes.md item 1, ~850k body-s): phase 2, a body bends round a friend
  instead of standing 'Moving' behind it.
- **Cannae's Roman centre** (Polybius 3.115.5-12 [S]: the mass presses forward and contracts inward toward where the
  Celts give way): deep bodies pressing on, the rear lines closing up into one mass, the line contracting toward the
  breach: phases 2-3 (push through depth bonds, cells flowing into gaps). The second agent's rigid-box findings go to
  /tmp/claude-0/dpm/cannae_for_lattice.md.

Micro tests to add in scenarios/tests with the phases: a line bending round a wood (1-2); two lines meeting obliquely
(no crossing, 1-2); two columns of different depth pushing (3); a line with a gap exploited (3); a body in contact
ordered to withdraw (4: steps back facing); a refused flank and a square forming from column (4-5).

## 5a. The inversion (phase 2, after 2a and the 2c prototype were parked)

2a (fit the box to the cells after the march) and the 2c prototype (formed friends not solid to boxes) both failed for
one reason: two geometries move the same body. The march moves the box with the box's own collision; the cells
then disagree and the fit fights the march (2a: audit spread/idle_off/holes worse), or, with the box free of friends,
the march drives the box through them and the fit has no speed budget left to pull it back (2c: 15 x 4 -85, Zama
physical closeness 97.6 -> 69.4%). /tmp/claude-0/dpm/lattice_phase2_notes.md has the traces.

The inversion: **the cells are the body; the box is only their fit.** Concretely, at lattice_k 3:
1. **One move API.** Every move of a formed body goes through `displace(i, delta, cause)` already (18 callers:
   march, give_way, separate, push, bout, lull, recoil, reshape, clear, pivot, displace_defer/apply_pending) except
   a few direct writes (movement.rs revert of a failed step ~847, phys.rs uncrowd revert ~585, reshape steps ~1317
   and ~1422, command.rs layout shift ~1232 before arrival). Step (1) routes those through named functions so
   displace is the only door; pure refactor, bit-identical at 0.
2. **displace on cells, synchronously.** For a formed body at lattice_k 3, displace(i, delta) keeps today's speed
   budget, enemy and ground tests on the box for the *allowed* length (enemies are phase 3), then translates the
   body's cells by it and resolves them in place against the cells of formed friends, which do not move (friends
   are moved only by the push law of phase 3) and against impassable ground, with the body's own bonds letting it
   bend (a few PBD sweeps over this body's cells only, its neighbours' cells from the grid). The box is then the fit
   of the cells (men-weighted centroid; facing kept), and displace returns the fit's move: the *achieved* move.
   So "held by a friend" is achieved < desired, measured by the same call every caller already reads, and the
   oblique, side-step, march_hold/sup_hold and barred_k keep firing (step_room_k already asks "did the last step make
   way"). clear_step's friend test becomes a dry run of the same cell resolve (no write).
3. **lattice_step** then only re-dresses cells toward slots of the fitted frame, with friend contact symmetric
   (bodies standing side by side settle), and does not move frames.
4. **Invariants and audit on cells**: ground_pair / resolve_friend_overlaps / the eval's physical aspect use
   `lattice_gap` (cell-cell SAT, in the parked 2c patch) for formed friends; the audit's `xcell_f` is already on
   cells. Gate the whole at lattice_k 3: 15 x 24 A/B, inv 0, audit no worse, plus the acceptance cases (5).
5. Then phase 3: the push law through depth bonds (rear cells lean on front cells; a friend's cells move when the
   push exceeds their resistance), compression from packed cells, covered flanks from bonded neighbours; acceptance
   Cannae mass share (scripts/analysis/mass_contact.py, 0.482 at 86d537e).

## 6. Status

- 2026-12-04: design written. **Phase 1 landed (8ef9741)** (`lattice_k` 1, default 0 in the engine; the WASM viewer
  always runs it): crates/sim/src/lattice.rs (cells, slots from the frame + `seg`, PBD bonds with slot-distance rest
  lengths, rectangle contact friend and enemy, ground), dots.rs places each man in his cell, web/app.js draws the
  cells (soft blobs far off, a faint shadow under the men close in, front cue, standard marker; no box outline, no
  8-segment polyline), realism audit `xcell_f/xcell_e` (cells or boxes of two bodies on each other by > 0.5 m) and
  `xself` (the old drawn outline folding through itself), tests/lattice.rs. Next: phase 2 (frame fitted to the
  cells; `deform` pushes cells; box collision replaced by cell contact), see section 5.
- Found on the way, fixed in the same landing: the viewer's figures (dots.rs) overshot their places on a long
  render step (`sim_advance` of minutes: 8 sub-steps of up to 450 s), flinging men 1-2 km off (Cannae 07:30:
  mean 930-2,100 m off their body -> 13-21 m); loose-order figures were drawn on ruled files and read as lines
  crossing where two screens passed (now scattered over their files).
- Viewer, second pass (coordinator review of the phase 1 close-up): men drawn as figures seen from above (an oval,
  a darker head, a shield toward the front) at their own shape instead of front-to-back squashed dashes (which read
  as striped cells, a barcode); each man off his file and rank by up to a quarter of their spacing (half in loose
  order), so files and ranks show but are not ruled and cell edges are ragged; two loose screens of one side that are
  not marching through each other stand apart in the lattice (they had stood on the same ground in an X); the
  legend describes men and cells (insert-only override of the box legend until the guard window passes).
  docs/img/lattice/cannae_closeup_lattice.png, cannae_near_lattice.png.
- Phase 2c prototype parked (15 x 4 -85; see 5a). Phase 2a tried and parked (frame fitted to the cells through displace): 15 x 8 seeds about -1.8 a seed-set, inv 0,
  but the audit's spread, idle_off and holes worse: a tug of war between the box's march and the fit (second lines
  pushed back by the front line's seg-bent cells, then marching forward again). Notes and patch:
  /tmp/claude-0/dpm/lattice_phase2_notes.md, lattice_2a_parked.patch. Phase 2 has to move the march itself onto the
  cells (2c), not fit the box afterwards. Acceptance number for it: scripts/analysis/mass_contact.py Roman "mass"
  share at Cannae 07:00-09:00, seeds 1-8, 0.482 at 86d537e (sources: near the whole infantry).
- 5a step 1 landed: a body's position changes only through `displace` and three named doors in phys.rs:
  `move_undo` (a failed step off the map, a give-way step with no room, a reshape edge that freed nothing),
  `move_reshape` (reshape_step's centre shift) and `move_unplaced` (a command's layout before it arrives). Pure
  refactor: `battlesim eval` 15 battles x seeds 1-4 --json byte-identical to main (cmp). Insert-only: the old direct
  writes after each door write the same value and go once the revert guard's window passes (2026-12-06).
- 5a steps 2-4 landed behind `lattice_k` 3 (default 0; 0 byte-identical to main, 15 x 4 `eval --json` cmp):
  displace moves a formed body's cells (`cell_move`: translated, resolved against formed friends' cells with the
  body's own bonds, off impassable ground; a move that would leave its cells deeper in a friend's is cut to half,
  a quarter, none) and the frame takes the achieved move along the step; collide_len no longer stops a step at a
  formed friend's box (turn_room and footprint_room still do); clear_step's friend test is a dry run of the same
  resolve (`cell_resolve`), so oblique / side-step / march_hold / barred_k keep firing; lattice_step carries the
  cells only by the part of the frame's move they did not already make (wheel, reshape), turns a body that faces
  about by reversing its cells (rear rank becomes the front), re-finds contact pairs before the contact-only sweeps,
  holds cells off impassable ground per sweep (a held cell does not give way), and a last hard pass puts back (or,
  when both stood there, steps apart) friends' cells still inside each other; then `fit_frame` moves the frame by
  its cells' mean offset from their slots as far as its box may go (enemies, ground, pace). ground_pair,
  resolve_friend_overlaps, the friendly-overlap checkpoint and the eval's physical aspect judge formed friends by
  `lattice_gap` (cell-cell SAT); realism_audit.py `--cells` does the same.
  Gate at lattice_k 3 (fastrel, local, 2026-12-05): 15 battles x 24 seeds vs main **-2.2** (threshold 16: not worse);
  Hastings +3.2, Austerlitz +1.8, Leuctra +1.6, Hydaspes +1.6; **Pydna -5.9, Thermopylae -6.8** (consistent at 4,
  12 and 24 seeds: masked or missing mechanism, not yet traced; Thermopylae s1: the first Median assault loses 606
  men by 09:20 against 320 and its fugitives stand at x 817 instead of leaving the pass). Physical aspect: overlap
  0 on 15 x 4 except Gaugamela 0.5 / Hastings 0.75 a run (was 4-182 a run in the first try). inv seeds 1-2: 0 on
  13 of 15 battles; left: Cannae s1 6 (Velites 4 inside the Hastati boxes, gap -15: the loose-room test still reads
  formed friends' boxes, which at k3 are only the cells' fit), Pydna s1 2 (two Ala dextra bodies at box gap -11.5:
  a lat pair that stops being one leaves its boxes overlapping), Austerlitz s1 1, Waterloo s1 3 / s2 7. Not yet
  adopted: inv must be 0 and the audit (`--cells`) run. Cost: 15 x 4 eval 4m39 against 3m00.
  First try for the record (no frame fit, cells not held off ground per sweep): 15 x 4 -79, Waterloo s1 friend
  overlaps 4,029 (contact pairs found before the bonds moved the cells, ground reverts undoing contact, a 180
  degree about-face walking every cell through the body).
- 5a, second pass at lattice_k 3 (default still 0; 0 byte-identical to main, 15 x 4 `eval --json`):
  (1) **Thermopylae -6.8 traced and fixed**: s1, the dismissed Peloponnesians (Arcadians, 63 m front; Mantineans)
  stood at x 2209-2342 for the rest of the battle: the pass at x 2400 is 50 m between sea (y < 340) and cliff
  (y > 390); the k0 box straddles both (ground_len tests only the centre against water and cliff), the k3 cells are
  held off them (lattice_ground_hold) and fit_frame pulls the frame back as far as the march carried it (+1.75 m a
  tick each way). The allies never left and Hydarnes met them (k_allies_gone 1.0 -> 0.06). New, k3 only (lat_body):
  a body whose flank file would step onto impassable ground ahead while its centre would not doubles into depth a
  rank at a time (`defile_deepen`, never narrower than deep, `phs.defile`), gives the ranks back when its wider front
  stands clear for two depths ahead (`defile_restore`, every 15 ticks), and on a one-sided narrowing takes the 45
  degree oblique step away from it. Thermopylae 8 seeds k0 80.8 / k3 83.7; 24 seeds +6.9.
  (2) inv: the contact sweeps and the hard pass used body pairs found once after the predict; bonds, or the hard
  pass's put-back to where a cell stood before the re-dress (13 m at Zama s2 Hastati W 5/6), brought cells into
  friends never paired. `lattice_bpairs` re-finds them before the contact sweeps and the hard pass (with that reach).
  (3) a loose body of men against a formed friend at k3 reads the friend's cells: its room (`loose_room_fp`), its
  overlap (`ground_pair`, `loose_cells_gap`) and its give-way / press-wall steps (`clear_step_in`, `obb_cells_gap`);
  elephants and chariots stay on boxes (collide_len holds them by boxes).
  Gate at k3 (24 seeds, local, m5 = (1)+(2)+loose room): **+12.6** vs main (threshold 16: not worse); Thermopylae
  +6.9, Hastings +3.2, Austerlitz +2.1, Hydaspes +1.8; **Pydna -5.6, Zama -3.1, Cannae -1.4**. Audit seeds 1-2 k0 ->
  k3: face 103 -> 90.5, xcell_f 0.68 -> 0.04, xself 16.7 -> 12.3, idle_off 6.28 -> 5.41; worse: **drift_idle 0.24 ->
  0.70** (Waterloo 0.22, Austerlitz 0.16, Pydna 0.12: the fit moving idle frames after their cells), spread 231 ->
  256, holes 15.9 -> 19.4, xcell_e 0 -> 0.05. inv seeds 1-4 at k3: friend overlaps left Cannae 9/14/6/21 (loose
  velites among the hastati's cells, onsets give_way / none), Hastings s2 7, Austerlitz s1 2, Waterloo s1 2, Pydna
  s3 1 / s4 2. Pydna: first divergence s1 15:03 (allied cavalry +1.4 m, the Thracians attack a tick earlier); the river
  fight drifts west onto the Macedonian cavalry (k_cav_never 0.91 -> 0.25) and the agema routs at 16:10
  (pd1615_mac_agema 0.92 -> 0.12); mechanism not isolated. Not adopted (audit drift_idle, inv).
- 5a third pass, drift_idle (lattice_k 3, default 0; 0 byte-identical to main, 15 x 4 `eval --json`): the idle
  frames slid because the body-level give-way judged two formed friends by their **boxes** (movement.rs `give_way`,
  and resolve_friend_overlaps' inner loop, which walked a pair chosen by `lattice_gap` until its boxes cleared),
  which at k3 are only the cells' fit, and stepped out to 0.5 m. Waterloo s1, idle moves over 0.2 m a tick by cause:
  k0 805 (89 give-way), k3 17,350 (16,573 give-way: 18,688 calls from give_way, 4,609 from the resolve). Now a lat
  pair is judged by `lattice_gap` and steps out to touching, and only past `CELL_SETTLE` 0.02 m (the invariant's
  deadlock tolerance; shallower the lattice's hard pass parts the cells itself). Not the fit: `fit_frame` moves the
  frame after idle_m is summed. Waterloo s1 idle moves 17,350 -> 740. Tried and dropped: CELL_SETTLE 0.25
  (ground_viol's allowance): the hard pass's 16 rounds do not settle a squeeze between closed-up maniples (Cannae s4:
  2,293 body-pair ticks left at -0.02..-0.1 m, every one at the 16th round), inv Cannae s2 1,903 + 758 stuck.
  Cheap circle test (`cells_circle`) before the loose-room / cell-gap rectangles are built (k3 identical).
  Gate at k3: 15 x 24 vs main **+7.5** (threshold 16); audit seeds 1-2 k0 -> k3: **drift_idle 0.24 -> 0.005**,
  xcell_f 0.68 -> 0.06, xself 16.7 -> 14.9, idle_off 6.28 -> 5.55; worse spread 231 -> 279 (2-seed noise is large:
  k3 m5 -> d3 per battle -7 to +11), holes 15.9 -> 19.7, xcell_e 0 -> 0.21. inv seeds 1-4 at k3: 60 (was ~66):
  Cannae s3 29 (Velites 5 evading inside the hastati line), Waterloo s2 11 / s4 3 / s1 1, Thermopylae s4 7,
  Hastings s4 4 / s3 2 / s1 1, Austerlitz s2 1 / s4 1. Cost (Waterloo s1, fastrel, one core): 43.2 s k0, 80.6 s k3
  (movement 10.5 -> 28.2 s).
- 5a, inv residues at lattice_k 3 (default 0; 0 byte-identical, 15 x 4 `eval --json`): (1) the hard pass's 16
  rounds leave squeezes of several bodies unsettled (Thermopylae s4 hazarabams in the pass, Hastings knights'
  echelons: -0.3 m): `lattice_hard_more` runs up to 64 more rounds on the bodies the last round moved and their
  pairs. (2) a lat body and a formed friend that is not one (a square) were judged by the two boxes: Waterloo s2,
  Dutch Carabiniers (a 236 m line) and Landwehr Hildesheim forming square, boxes 14.8 m into each other, cells clear.
  `lat_mixed` pairs are judged (ground_pair, give_way, resolve_friend_overlaps) and held (hard pass) by their cells;
  cells against the square's box was tried first: Waterloo s1/s2/s4 533/989/378 (the cells are not held off a box).
  (3) a lat body whose cells moved this tick onto ground loose friends stand on is moving there as its box marching
  is (`lattice_cells_moving`, the loose_transit exemption). inv at k3 seeds 1-4 (formed residues): Hastings,
  Thermopylae, Austerlitz, Pydna 0; Waterloo s1 3, s3 2, s4 1; Cynoscephalae 0. Cannae velites left (a velites
  body inside all three Roman lines, Velites 6 s4 t 3182-3264, gaps -7 m): s1 0, s2 170, s3 4, s4 69. 15 x 8 at k3 vs
  main +3.1 (threshold 28).
  Pydna traced (s1): the Roman hastati give ~50 m more ground before the agema at k3 (hastati 7 y 2829 -> 2884 at
  15:52; principes in melee by then), their cells bending into the principes' intervals where the boxes stopped them;
  the agema follow onto ground of disorder 0.02, where the phalanx's rough-ground cap 0.43 (movement.rs, Polybius
  18.31) drains its cohesion while it moves (coh_acc movement 0.25-0.36 at rout against ~0 at k0,
  BSIM_DEBUG_COHROUT=Agema) and it routs at 16:10 (pd1615_mac_agema 24-seed mean 0.95 -> 0.27). The phalanx
  following onto uneven ground and losing its order is Plutarch's account (Aem. 20 [S]); whether the hastati should
  give that ground is the push law of phase 3 (the rear lines' lean). No change.
- 5a cost at lattice_k 3 (BSIM_PROF with timers on the lattice calls, seed 1, fastrel, one core): Waterloo 114.6 s
  in phases: movement 31.8 s, of it resolve_friend_overlaps 13.8 s (12%: `lattice_gap` for every pair of
  overlapping boxes, twice a tick, with four sines and cosines per cell pair), cell_move 4.7 s, clear_step's dry
  run 4.6 s; lattice_step 18.2 s, of it the body pairs 2.4 s (3 finds a tick), the extra hard-pass rounds 1.6 s;
  fit 0.7 s; loose room 0.4 s (after the cells_circle test). Cannae 49.2 s: resolve 5.4, cell_move 3.5, dry run 3.0,
  lattice 7.4. Cut: `lattice_gap` reads the fronts lattice_step computed (`fx_ok`) and returns the cells' circles'
  separation when they are apart (every caller reads only the sign of the gap within centimetres): k3
  `eval --json` identical (Cannae, Zama, Waterloo, Austerlitz x 2), 142.7 -> 130.6 s for those 8 runs (loaded
  machine). Left: the RFO pre-filter on boxes, cell_move/dry run (8-14%), three pair finds a tick.
- 5a Cannae velites at lattice_k 3 (inv s2 170, s4 69): not the evade goal. s4: Hastati C 9 (one cell wide, four
  rank cells) in melee had its slots 41 m behind its box: `lattice_slots` bent every cell by `seg` at the stretch
  under the cell's centre (one of 8, 3.5 m of a 28 m front; combat.rs `deform` had driven it in 41 m), so the whole
  column of cells stood behind the box, its rear cell passing between the principes' cells behind (t 2930, y 1858),
  and on the ground the velites were crossing; the velites (150 x 60 m loose, room needed = the whole footprint)
  could then not step back through them (clear_step `press_wall` against Hastati C 9's cells, gap -24 m) and stood
  evading at (2627,1872) 07:23-07:25. At k3 a cell gives ground by the mean bend along its own front. Cannae inv
  seeds 1-4 at k3: 2 / 0 / 6 / 2. k0 byte-identical (15 x 4 eval --json); k3 15 x 8 vs main k3 -6.0 (thr 28).
- 5a loose cells (lattice_k 3, default 0; k0 byte-identical, 15 x 4 `eval --json` cmp). Loose bodies always had
  cells (lattice_shape cuts every body: the Cannae velites, 150 x 60 m, are 12 cells of ~45 x 15 m), and their cells
  were already solid against formed friends' (`lattice_solid`), but each pair split the push by inverse men and the
  invariants read the loose body's **box**: crowded only when the friends' cells covered all but its men's ground
  (`loose_room_fp`), never while it marched (`transit`). A 150 x 60 m velites body among three closing lines never
  found that room (Cannae inv at k3 s1-4 2/0/6/2 on bee632f). Now, at k3:
  (1) `loose_core`: a loose cell pressed among formed friends stands on its men's own ground, men x elem_w x elem_d
  (the need of `loose_room_fp`; open_order_footprint.md), as a rectangle of the cell's shape: 0.27 of the velites'
  cell, 13 x 4 m. Men in loose order close into their own intervals to let others through (phys.rs `occ_pair`,
  Polybius 15.12.4 [S]); the maniples at Cannae stood closer than usual and many times deeper than wide (Polybius
  3.113.3 [V]), and the velites went back through the intervals as small groups (Livy 30.33.3, 30.34.6 [S]).
  (2) Contact loose cell / formed friend's cell: the core against the cell, and the formed cell does not give way
  (a formed body's intervals stay open while its light troops pass them). (3) `lattice_loose_walk`: a loose cell's
  predicted step is walked in parts no longer than its core is deep, each held off the friends' cells, and its bonds
  pull it no further than that a sweep: without it the cores tunnelled into the Roman mass (inv 18,994-38,330 a
  seed). (4) `lattice_loose_hard`: a core still in a friend's cell steps out (32 rounds), else to the nearest free
  ground in 16 ways out to two cells' reach, else to the least overlap (a pocket closing on it). (5) `ground_pair`:
  a loose body against a formed friend whose cells are its body is judged by its cores against the friend's cells
  (`loose_cores_gap`), with no room or march allowance. inv k3 15 x seeds 1-4: 13 -> 1 (Cannae 10 -> 0; Waterloo s3
  1, a reshape). 15 x 8 at k3 vs main k3 +6.0 (threshold 28). rout_thru (audit 0.04 -> 0.17 at k3, seeds 1-4) is all
  Gaugamela: Macedonian horse fugitives inside the Persian scythed chariots' boxes (beasts, not cells), the same pairs
  at k0 s4: not a lattice crossing.
- 5a inv to 0 at lattice_k 3 (default 0; k0 byte-identical). (1) Waterloo s3 t 16466 (debug in the hard pass):
  a cell of the 2nd Life Guards stood between two cells of the 1st Life Guards, both held off impassable ground, after
  its body's reshape grew its cells (depth 5.5 -> 6.0 m); the hard pass stepped it out of one along their least overlap
  into the other, 80 rounds at 0.546 m. `lattice_hard_free`: a cell still in a formed friend's cell after the rounds
  goes to the nearest ground free of every formed friend's cell (16 ways, 0.25 m steps, out to twice its front plus
  depth); the held cell stays. (Tried first and dropped: turn_room / footprint_room judging a lat friend by the new
  box against its cells: inv 15 x 4 1 -> 126, Cannae s2 114, and Waterloo s3 still 1.) (2) Cannae s4 t 2396: Numidian
  horse 1 (loose, evading) walked a cell into Libyans E 10, a pair `lattice_bpairs` never found: it looks for each
  body's partners only after it in order, from its cells, by the partners' frame positions, and the horse's frame had
  gone on far from its held-back cells. `lattice_bpairs_more` looks from the later body's side too; and the
  free-ground searches (`lattice_loose_hard`, `lattice_hard_free`) avoid every formed friend's cells within reach,
  paired or not. inv k3 15 x seeds 1-4: 1 -> 0.
- 5a enemy cells at lattice_k 3 (default 0; k0 byte-identical). The realism audit's xcell_e (cells of two formed
  enemy bodies on each other by > 0.5 m, per snapshot) was 0.22 at k3 on cdcdeb6 against 0 for the box: enemies in
  melee and lull pressed together (Cannae hastati / Libyans, Waterloo attackers on the Coldstream remainder, KGL,
  Nassau at Papelotte). The contact sweeps project enemy pairs like any pair, but the friends' hard pass then puts
  cells back to where they stood before the re-dress, into the enemy. Tried alone: (a) 8 more contact sweeps on enemy
  pairs only, past 0.25 m (half the audit's margin), before the hard pass: xcell_e 0.22 -> 0.20; (b) the hard pass over
  enemies too (`lattice_hard_all`, parked from session 4): inv 15 x 4 0 -> 68, all loose velites cores in pockets of
  cells it froze (-0.3..-1.2 m, the free-ground search found no ground within 61 m). Landed (a) + (b) + the loose men's
  search going on to three times its reach in 32 ways when the least overlap left would still count (> 0.25 m):
  xcell_e 0.22 -> 0.02, inv 0, audit overlap 0.015 -> 0, holes 17.7 -> 18.1 (k0 17.7), spread 270 -> 276.
- realism_audit.py `--cells` judges loose men against a formed friend as `inv` does since f8400c5: the loose cells at
  their men's own ground (men x elem_w x elem_d a cell) against the friend's cells (the room test on boxes counted the
  velites among the maniples, Cannae k3 seeds 1-4 overlap 0.025 / xcross 0.0175 a snapshot -> 0 / 0).
- 5a standing friends at lattice_k 3 (default 0; k0 byte-identical). The audit's facing spread at k3 (237 -> 276 a
  snapshot summed, seeds 1-4) was not only bodies in contact facing their attackers: for bodies not engaged (not in
  melee, lull or charging, no enemy within 150 m) it rose 189 -> 232 (scratchpad spr2.py). Largest, Gaugamela 12.7 ->
  21.2: s1, the allied hoplites' first line (Peloponnesian 1 / 2, 169 m fronts) was shoved forward by its second line
  standing right behind it (the layout has them touching; debug: fit_frame moved Peloponnesian 1 forward 0.1-0.3 m a
  tick, its cells pushed by the second line's in the symmetric contact), then marched back toward its place facing
  about (-151 deg) from 06:45 to the end, its march step's way given back by the fit each tick. Two rules:
  (1) `lat_marching` (a lat body whose march moved it this tick, or moving to a place): against a formed friend that is
  not, its cells take the whole of the contact and the hard passes' step-out (the standing friend stands); (2)
  movement.rs `held_at` at k3: a lat body within its half-diagonal of its place that was moving to it last tick and
  made under 5 cm of way toward it, its cells' fit included (`phs.last_net`), is at its place and dresses to its front
  (as the box rule does when collide_len holds the step). Gaugamela s1: the hoplites stand Idle at their places.
  Audit k0 -> k3 seeds 1-4: spread 276 -> 251 (disengaged 232 -> 209), idle_off 6.43 -> 5.48 (k0 6.1), holes 18.1 ->
  18.0, xcell_e 0.02 -> 0.005, face 102 -> 99.9. inv k3 15 x 1-4 0. 15 x 8 at k3 vs main k3 -6.8 (threshold 28;
  Cowpens -6.4, Pydna -3.1, Cynoscephalae +3.0). Tried: held only after 30 s without way: 4 seeds -11.0 (v20 -8.1).
- **lattice_k 3 on by default** (2026-12-05). Gate, 15 battles x 24 seeds, k3 against k0 on the same build (main
  3535d1a's engine; fastrel, local, wall 3,433 s: k0 chunks 181-236 s, k3 347-417 s): **+9.0** (threshold 16).
  Thermopylae +8.4, Cynoscephalae +2.6, Austerlitz +1.8, Hydaspes +1.5, Pharsalus +1.4, Hastings +1.2; Pydna -3.8,
  Cowpens -3.6, Cannae -1.5. Confirmed on main 41a7f3b with sup_line_k and obj_taken_k on: 15 x 8 k3 vs k0 +6.7 (threshold 28; wall 1,606 s). inv at k3
  on 15 x seeds 1-4: 0. Realism audit k0 -> k3, seeds 1-4 (`--cells`): face 105 -> 99.9, drift_idle 0.18 -> 0.01,
  idle_off 6.1 -> 5.5, xcell_f 0.79 -> 0.04, xself 17.7 -> 13.5, rout_thru 0.04 -> 0.035 better; spread 237 -> 251,
  holes 17.7 -> 18.0, xcell_e 0 -> 0.005 a little worse (spread: Hydaspes, Marathon, Agincourt; holes within seed noise).
  Handoffs read at k3: Hastings s1 Fyrd 4 closes beside Fyrd 3 (cells side by side) rather than 1 m behind it, formation
  audit CLUTTERED at Hastings 0.193 -> 0.116; the Cannae Libyan wheel is not made by the cells (34.7 -> 33.2 deg against
  ~90 in the sources, Libyans off the struck front 0.49 -> 0.41): all ten bodies of a wing still take one target
  (tactics) and nothing pushes through the bonds yet (phase 3). Phase 3 baseline: Cannae Roman mass share
  (mass_contact.py, 300 s snapshots, s1-4) k0 0.518, k3 0.457.
- README screenshots (docs/img/*.png, 19) retaken with lattice_k 3 on by default (2493b17; the viewer runs the
  engine's default): same views and sim times (seed 1, 1600x1000 at DPR 2, 256-colour PNG), scratchpad readme_shots.js.
- README screenshots (docs/img/*.png, 18 changed) retaken on the lattice viewer at the same views (seed 1, 1600x1000,
  DPR 2, 256 colours). The README text's captions still describe blocks: the helper does not stage README.md.

- Phase 3 baseline re-measured by cells: `mass_contact.py --cells` judges "closed up behind an engaged friend" (gap
  <= 3 m) by the least separating-axis gap between a cell of each body where both have cells (snapshot `cl`). At k3
  the box is the cells' fit and stands metres off where the men stand. Cannae Roman mass share, 07:00-09:00, seeds
  1-4 (300 s snapshots, main 3535d1a engine): k0 0.512/0.522/0.522/0.515 = 0.518 (cells and boxes agree); k3 by
  boxes 0.439/0.413/0.495/0.481 = 0.457, by cells 0.562/0.549/0.698/0.694 = 0.626.

- Phase 3, first try: `lat_push_k` (engine default 0; 0 byte-identical, 15 x 4 `eval --json`). A formed foot body
  driving on the enemy (attack, charging or marching on along its step) whose march step a formed friend's cells hold
  up (clear_step's dry run of the cells) leans on that friend: its files' weight, the men's pushes adding down the
  file to what a chest bears (Fruin: ~457 N a man, 4,000 N: 8.75 ranks; the law of combat.rs depth_phys_k), x its
  cohesion (closed files, Polybius 18.31), x the share of its men facing along the step; the friend, ahead of it in
  the same file and facing the same way, gives way when that lean exceeds its own against it (none when it drives the
  same way, else its braced files): it is moved by `displace` (its own cells, pace, enemies, ground) and the step is
  asked again. First version also pushed neighbours along the line (any friend whose cells the step entered):
  Cannae s1 163k held march steps, 105k pushes, mostly Hastati R 8 -> R 9 sideways in the contraction; mass share
  (cells, s1-4) 0.616 -> 0.573. Same-file only: 0.585, contact 0.259 -> 0.267, closed-up behind 0.357 -> 0.317, front
  bodies with no friend ahead moving 0.068 -> 0.110 (shoved out ahead of their line). 15 x 4 at k3, push 0 -> 1 (same
  build): -10.9 (threshold 40): Leuctra +6.5, Cowpens -8.9, Thermopylae -3.8, Zama -2.5. Not adopted. Why it does
  not make the mass: a body attacking behind a friend that stands is stood in support by tactics (tactics.rs, sup_hold:
  Idle within sup_gap + 3 m, Polybius 15.13-14) before it takes a march step, so it never leans; the push fires only
  where the friend ahead is itself moving and slower. The Cannae rear lines that are not in the mass stand 3-30 m back
  (0.10 of the men) or behind a friend whose file does not reach the fight (0.09): their distance is the support rule's
  sup_gap, not the bonds. Micro tests (tests/lattice.rs, k3): a 16-rank column drives a 4-rank line of the same
  frontage back (~40 m in 20 min, cells never in each other); a column striking the joint of two blocks side by side
  meets fronts only; a column ordered through an 80 m interval passes between the blocks' cells.

- Cost, exact cuts (2026-12-06; eval 15 x 4 `--json` identical to main 2e50635, timing keys aside). Profile of
  Waterloo s1 at k3 with timers inside lattice_step (fastrel, one job): lattice 29.9 s of 134 s in phases; its parts
  `lattice_bpairs_more` 2.0 + 2.0 (two call sites), `lattice_bpairs` 1.24 x 2, hard_free 2.78, hard pass 2.72, first
  pairs 2.52, `lattice_slots` 2.52, contact-only sweeps 1.91, hard_all 1.72, hard_more 1.64. Cuts: (a) the contact-only
  sweeps (lattice_step, cell_resolve) stop at the first that moves no cell (the ground hold leaves unmoved cells, so
  every later sweep would do the same); (b) in the six all-cells-of-a-body-pair loops (first pairs, re-pair, hard
  pass, hard_more, hard_all, hard_free) a cell farther than the reach outside the box of the other body's cells is
  skipped (the box recomputed after a move there, so it stays a superset); (c) `lattice_bpairs_more` reuses
  `lattice_bpairs`'s centres and partner lists: the pairs it adds are those that hold where the later body was not
  among the earlier one's partners (same pairs, same order). Lattice 29.9 -> 23.9 s (hard_free 2.78 -> 1.11, hard
  pass 2.72 -> 2.00, bpairs_more 4.0 -> 1.6, hard_all 1.72 -> 1.22, hard_more 1.64 -> 1.12); the contact-only sweeps
  rarely settle before the sixth somewhere on the field (1.91 -> 2.01, noise). 15 x 4 eval wall (fastrel, lock held,
  machine shared): 351 -> 344 s: the lattice step is a fifth of a k3 run; movement (cell_resolve, give-way, 29 s)
  and the k0 phases are the rest.

- Cost, cut (d) (2026-12-06; eval 15 x 4 `--json` identical to main 2e50635): resolve_friend_overlaps' pair search
  was 8.1 s of its 10.4 s at Waterloo s1 (k3, timers): for every pair of formed friends whose boxes are not surely
  apart it took the full gap of their cells, twice a tick, to ask only whether it is under -CELL_SETTLE.
  `lattice_gap_below` answers that by the first cell pair that overlaps by more (exact: rectangles overlapping by `ov`
  on every separating axis overlap by at least `ov` along x and y, so lattice_gap's x/y skip never passes that pair).
  Waterloo s1 single run (fastrel, one core, lock held, sequential): 92.3 s (main 2e50635) -> 85.9 s with cuts a-d.

- Phase 3, the lean in the push contest: `lat_lean_k` (engine default 0; 0 byte-identical, eval 15 x 4 `--json` vs
  main 2e50635). In the push of a body x in front contact with y (combat.rs, the depth law), the friend on x's back
  is found by the cells instead of combat.rs press_friend's box probe (support_push_k, parked): a formed foot friend on
  the attack, not fighting itself, facing within 60 deg of the way to y, whose cells stand within one rank interval
  (its formation's rank_d) of x's rear-row cells (its front rank where x's next rank would stand, so its men lean as
  x's own ranks do: Fruin, the pushes add down the file; Polybius 18.30.4; Livy 22.47.4), adds its ranks x its
  cohesion (closed files, Polybius 18.31) x the share of x's rear cells it touches to x's ranks in the law. It needs
  no march step (unlike `lat_push_k`): a support stood closed up by sup_hold leans too. 15 x 4 at k3, lean 0 -> 1
  (same build): -2.9 (threshold 40): Cannae +1.6, Pharsalus +1.4, Cynoscephalae +1.3, Austerlitz +0.8; Thermopylae
  -3.0, Marathon -2.6, Agincourt -1.4, Zama -0.9, Waterloo -0.7. Not yet gated (24 seeds, inv, audits).

- Mixed pairs judged by cells: `lat_mixed_k` (engine default 0; 0 byte-identical, eval 15 x 4 `--json` vs main). A
  formed body whose cells are its body and a formed friend whose cells are not (a square, `lat_mixed`) were judged by
  boxes in the march step (clear_step: only the reverse case, a loose or square body against a lat friend's cells,
  read cells) and in a change of footprint (reshape_to, footprint_room), while the invariant and
  resolve_friend_overlaps judge them by cells (mixed_gap). Waterloo s1 with footing_k (branch lp_footing): the 1st
  Life Guards, a remnant in cav_line 1 m wide and 6 m deep whose cells stood 4-12 m before its box (mixed gap 32.3 m
  against a box gap of 44.2 m at t 18340), marched 1.6 m a tick at the Brunswick Leib Bn's square (Idle, widening
  26.5 -> 39.4 m) and at t 18390 its cells stood 1.0 m in the square's while the boxes were 4.4 m apart: inv
  friend_ovl 3. With `lat_mixed_k` 1 the step is judged by this body's cells shifted by it against the friend's cells
  (lattice_gap with the step's shift, the box rules otherwise) and a new footprint by the box against the lat
  friend's cells: that run's friend_ovl 3 -> 0. Not yet gated.

- The Cannae Libyan wheel's cap measured, and a quarter turn by files: `klisis_k` (engine default 0; 0 byte-identical,
  eval 15 x 4 `--json` vs main 130a268). Cannae s1 with a per-tick print of each Libyan body's turn (wanted facing,
  facing, whether the turn was refused): after the wheel order (07:14, axis 90 deg) Libyans W 1 turns 15 -> 30 -> 45
  deg in three ticks and every further step is refused by `friend_turn_clear` (line_room_k): W wing 07:14-07:19, 1,494 of
  1,500 body-ticks refused; to ~08:15 55-95% of W and 40-95% of E body-ticks, mean |wanted - facing| 20-50 deg. Not the
  order's facing (the axis is 90/270), not the press (refused for being in hand contact < 1%), not the bonds: a 2 x 5
  block of 16 x 36 m columns at 24 m centres cannot pivot about the centres past ~45 deg without the corners cutting
  the neighbours. The men did not pivot: they 'faced to the right' (Polybius 3.115.10), the klisis, 'the movement of
  the individual men, by spear to the right, and by shield to the left' (Asclepiodotus 10.2 [V]), which needs no
  room, as the about-face (front_k, 10.3) does not. `klisis_k`: a formed foot body deeper than its front, out of
  contact, wanting a facing more than 45 deg and at most the about-face's 1.9 rad off its own and within 22.5 deg of the
  front its order gave (a facing is a word of command, 10.1; not a step of a march round a friend), faces a right angle
  where it stands: width and depth swap on the same ground, its files become its ranks, cohesion -0.01 as the
  about-face; the 15-tick re-dress (reshape_to) re-takes the formation's spacing where there is room. Cannae s1-4 at 1:
  'Libyan wheel' inward 28.8 -> 39.5 deg (sources ~90), flankhit 0.46 -> 0.45, 8 seeds 76.7 -> 75.4 (same binary;
  Carthage 8/8 both). The W wing faces 72-90 at 07:15-07:30, then charges the hastati: the legions stand 73-115 m ahead
  of the Libyans' front at the order (enemy_near 250 m fires on any bearing) and never pass between the blocks, so the
  Libyans close on the Roman front, not its flank (Polybius 3.115.8: the Romans 'had the Libyans on both flanks').
  That depth of the Roman advance is the next limit (the Celtic centre's give), not the turn. Not gated.
- A square's cells on its own box: `sq_rect_k` (engine default 0; 0 byte-identical, eval 15 x 4 `--json` vs main
  130a268). `lattice_slots` laid an all-round body's cells on a square of side = its width, but a body changing into
  square keeps a long box for minutes (Waterloo s2: 73rd Foot 87 x 10 m), so with `lat_mixed_k` judging a lattice
  body against the square's cells, those cells stood tens of metres outside the box (Waterloo audit xcell_f s1-4
  .01/.02/0/0 -> .04/.07/.02/.06 under lat_mixed_k). At 1 the cells go round the perimeter of the box as it is
  (w x d); a box shallower than one cell's front (d < 2(w + d)/n) has no flank a cell could stand on and its cells
  stand closed along front and rear only (the rear facing out). Waterloo s1-4 with an earlier form: xcell_f 0/0/0/0.
  The 'face and idle_off worse' read then compared builds on two different mains (collapse_file_k and obj_taken_k 2
  had landed between): face_pct 23.3 -> 25.1, face3_pct 20.0 -> 19.3, the count rising with the bodies within 400 m
  of an enemy (s3 41 -> 59), and the idle_off examples are not squares. Audit at 1 on one binary pending.

## 7. Measurements

Phase 1 (on 1fbe879):
- **Identity.** `battlesim eval` 15 battles x seeds 1-4: main (1fbe879 release), this build at `lattice_k` 0 and at
  `lattice_k` 1 give the same output line for line (timings aside). tests/lattice.rs runs four interpenetration
  micro tests on and off and asserts the same battle bit for bit.
- **Crossing lines** (realism audit, seeds 1-2, 300 s snapshots, per snapshot; formed non-fleeing bodies, limbered
  guns not counted):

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

  The drawn folds (`xself`, 0.05-3.56 a snapshot: the "X's in lines"; 15.4 summed over the 15 battles) are gone by construction. Cells of two bodies
  on each other: the residue is (a) Austerlitz/Waterloo foot lines pressed against a friend's line one behind the
  other, (b) Thermopylae pursuers in the pass, whose boxes stand on the cliffs (the box's ground test is its corners
  and edge midpoints) while their cells are held off them, (c) Cannae maniples pressed back onto the line behind in
  melee. All three are the box frame forcing the cells (phase 2: the frame follows the cells). Summed over the 15
  battles, crossings a snapshot (xself + xcell) 16.3 (box as drawn) -> 1.1 (lattice).
- **Cost** (fastrel, one core, `BSIM_PROF`): Cannae 223 bodies / 1,292 cells 249 us a tick (9% of the run);
  Waterloo 344 / 3,709 cells 528 us (17%). Eval 15 x 4: 182 s off, 296 s on (machine shared). WASM viewer (Chromium,
  headless): one draw 5-12 ms with 1,292-3,709 cells; the sim's own tick dominates at 1200x.
