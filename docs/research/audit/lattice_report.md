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

## 5a second pass (lattice_k 3, default 0)

Claims, each checkable (k0 is byte-identical to main: 15 x 4 `eval --json`, timing keys aside):

1. **Thermopylae at k3 lost 6.8 because the dismissed allies could not leave the pass.** Seed 1, `battlesim run
   scenarios/thermopylae.json --seed 1 --trace peloponnesians`: at k0 Arcadians 1 passes x 2342 at 06:14 and is at
   x 2843 by 06:20; at k3 (07b38fc) it stops at x 2342 from 06:14 to the end, Mantineans at x 2209. The map's passage
   at x 2400 is 50 m (sea below y 340, cliff above y 390, scenario features); the Arcadians' front is 63 m. k0's box
   crosses (ground_len tests only the centre against water and cliff); k3's cells are held off sea and cliff and the
   frame fit pulls the frame back by what the march carried (BSIM_DEBUG_MV: displace reports 1.75 m a tick, the frame
   does not advance). Counterfactual: with `defile_deepen` / `defile_restore` / the oblique step all bodies are off
   the map side by 06:20 (x 2817-3033) and k_allies_gone / allies_dismissed pass. Thermopylae 24 seeds: 78.6 -> 85.5.
2. **inv residues from pairs found once a tick.** Zama s2 t=4226 Hastati W 5/6: cell overlap 1.08 m after the hard
   pass, the pair absent from the hard pass's list because Hastati W 6's cells were put back 13 m (to where they stood
   before the re-dress) after the pairs were found (centroid distance 51.3 > reach 50.1). Re-finding pairs before
   the contact sweeps and the hard pass (with that reach) clears it; Pydna s1 likewise (t=6312 Ala dextra triarii 5).
3. **Gate** (local, fastrel): 15 x 24 at k3 vs main +12.6 (threshold 16). Audit seeds 1-2 (`--cells` for k3):
   drift_idle 0.24 -> 0.70 worse (not adoptable), xcell_f 0.68 -> 0.04, xself 16.7 -> 12.3, face 103 -> 90.5.
   inv seeds 1-4: residues listed in lattice.md 6.

## 5a third pass: drift_idle (lattice_k 3, default 0)

Claim (refutable): **at k3 idle frames slid because the body-level give-way measured two formed friends by their
boxes, which at k3 are only the cells' fit.** Evidence, Waterloo s1, every idle move over 0.2 m in a tick tallied
by its Cause bits (temporary eprintln at sim.rs idle_m, displace tagged with its caller line):
- k0: 805 idle moves, 89 of them give-way. k3 (98dafa4): 17,350, of which 16,573 give-way; by caller 18,688
  movement.rs `give_way` (box `gap_axis`, step out to 0.5 m) and 4,609 phys.rs `resolve_friend_overlaps` (the pair was
  chosen by `lattice_gap`, but its inner loop's `gap` closure was the boxes', so it walked on until the boxes cleared).
- Not the fit: `fit_frame` runs in lattice_step after `idle_m` is summed for the tick, and `ph.p0` is reset at the
  next tick's start, so the fit's moves never reach `idle_m`.
- Counterfactual: judge a lat pair by `lattice_gap` (box axis as the way out), step out to touching: 17,350 -> 3,139;
  also only past 0.02 m (`CELL_SETTLE`, the invariant's deadlock tolerance; the hard pass leaves <= 0.01 m): 740.
  Austerlitz s1 535 -> 258 (k0 185), Pydna s1 854 -> 314 (k0 37; the rest are bouts while Idle in a different fight).
- Audit seeds 1-2 (`--cells`): drift_idle 0.24 (k0) / 0.70 (98dafa4 k3) -> 0.005.
- Rejected variant: settle 0.25 m (ground_viol's allowance). The hard pass then has to settle squeezes between
  closed-up maniples itself and does not: Cannae s4, 2,293 body-pair ticks end the tick at -0.02..-0.1 m, all after
  the 16th round (debug at the end of lattice_step); inv Cannae s2 1,903 overlaps + 758 stuck.
Gate: 15 x 24 at k3 vs main +7.5 (threshold 16); per battle Thermopylae +8.7, Leuctra +3.7, Hastings +1.9; Pydna
-2.9, Cannae -2.6, Zama -2.2. inv seeds 1-4: 60 (lattice.md 6). Audit worse: spread 231 -> 279, holes 15.9 -> 19.7,
xcell_e 0 -> 0.21 (open).

## 5a inv residues (lattice_k 3)

- Squeezes: Cannae s4, debug at the end of lattice_step, 2,293 body-pair ticks left at -0.02..-0.1 m after the hard
  pass, every one at its 16th round (non-convergence, not a missed pair). `lattice_hard_more`: Thermopylae s4 7 -> 0,
  Hastings s4 4 -> 0, s3 2 -> 0.
- Square beside a lat body: Waterloo s2 t 17786 (BSIM_DEBUG_OCC onset): Dutch Carabiniers w 236.5, Landwehr
  Hildesheim w 27.5 -> 26.5, causes give_way / march+give_way, box sep -14.79. Judged by cells: Waterloo s2 11 -> 0.
- Moving cells onto loose friends (transit): Cannae s2 462 -> 170, s4 112 -> 69, s3 9 -> 4. Left: a velites body
  standing inside all three lines (open).
- Pydna: see lattice.md 6 (traced, no change). Gate: k0 identical; 15 x 8 at k3 +3.1 (threshold 28).

## 5a loose cells (lattice_k 3)

Claim (refutable): **the Cannae velites' inv residue at k3 was the loose body judged as one rectangle.** A loose body
was crowded only when its formed friends' cells covered all of its 150 x 60 m footprint but its men's own ground
(`loose_room_fp`: 750 men x 0.9 x 1.0 m = 675 of 9,000 m^2), and the lattice split the push between its cells and
the maniples' by inverse men, so the maniples' cells gave way into the intervals. Evidence: inv k3 bee632f seeds 1-4
Cannae 2/0/6/2 (velites among Principes/Hastati, gaps -4 to -7 m).
Change (k3 only, insert-only): each loose cell's ground among formed friends is its men's own ground (`loose_core`,
0.27 of the cell: 13 x 4 m for the velites), the friends' cells do not give way to it, it walks round them
(`lattice_loose_walk`), steps out of any left (`lattice_loose_hard`), and the invariants judge it by those cores
against the friends' cells. Counterfactuals (Cannae s1-4, inv friend_ovl): cores + no-yield + hard step-out only
38,330 / 35,360 / 18,994 / 28,292 (cores tunnel 15 m a predict into the closed lines; debug: no free spot within
61 m in 16 ways); + walk in parts 0 / 0 / 1 / 14 (pockets closing on cores at 0.05-0.3 m); + least-overlap
fallback 0 / 0 / 0 / 0.
Gate: inv k3 15 x 1-4: 13 -> 1 (Waterloo s3: 1st / 2nd Life Guards, reshape, -0.5 m). 15 x 8 at k3 vs main k3
+6.0 (threshold 28; Austerlitz +1.9, Hydaspes +1.7, Gaugamela -1.2). k0 byte-identical (15 x 4 eval --json cmp).

## 5a invariants to 0 (lattice_k 3)

Claims (refutable), with the debug that shows each:
1. **Waterloo s3: a wedged cell.** t 16466, 2nd Life Guards cell 2408 between 1st Life Guards cells 2389 and 2390,
   both held off impassable ground; the hard pass's put-back / step-apart moved it out of one into the other on every
   round (0.546 m left after 16 + 64 rounds). The 2nd Life Guards' reshape had grown its cells 5.5 -> 6.0 m deep.
   `lattice_hard_free` (nearest ground free of all formed friends' cells) clears it. Counterfactual tried: judging
   turn_room / footprint_room by the friend's cells against the new box: inv 15 x 4 126 (Cannae s2 114), Waterloo
   s3 still 1.
2. **Cannae s4: an unfound pair.** t 2396, Numidian horse 1 / Libyans E 10 absent from the hard pass's body pairs
   (debug: in bpairs false), its cells sent by the loose free-ground search into Libyans E 10 (gap -1.3).
   `lattice_bpairs` looks for a body's partners only after it in order, from its cells' centre within their reach
   + 40 m by the partners' frame positions; the horse's frame had evaded far from its cells. `lattice_bpairs_more`
   looks from the later body's side; the free-ground searches avoid unpaired friends' cells too.
Gate: inv k3 15 x seeds 1-4: 1 -> 0 (v7 hard_free alone: 1, the Cannae s4 pair). 15 x 8 at k3 vs main k3 (before
f8400c5) +5.1 (threshold 28). k0 byte-identical (15 x 4 eval --json cmp).

## 5a enemy cells (lattice_k 3)

Claim (refutable): **enemy cells stood in each other at k3 (audit xcell_e 0.22 a snapshot, seeds 1-4, cdcdeb6) because
the friends' hard pass puts a cell back where it stood before the re-dress, which can be inside an enemy's cell**, and
nothing held enemies apart after it. Counterfactuals (realism audit seeds 1-4, --cells, SUM over 15 battles):
- 8 more contact sweeps on enemy pairs only, before the hard pass: xcell_e 0.22 -> 0.20 (the put-back undoes them);
- the hard pass over enemies too (`lattice_hard_all`): xcell_e -> ~0 but inv 15 x 4 0 -> 68 (Cannae, loose
  velites cores in pockets of frozen cells; the free-ground search found none within 61 m);
- both + the loose search on to 3 x its reach in 32 ways: xcell_e 0.02, inv 0, overlap 0.015 -> 0, holes 17.7 ->
  18.1 (k0 17.7), spread 270 -> 276 (k0 237; see the spread note in lattice.md 6), idle_off 5.95 -> 6.43 (k0 6.1).
Gate: 15 x 8 at k3 vs main k3 (pre-f8400c5 base) +13.7 (threshold 28; Thermopylae +3.8, Austerlitz +2.7, Cannae
+2.5, Zama +2.3, Leuctra -1.4). k0 byte-identical (15 x 4 eval --json cmp).

## Phase 3: the mass measured by cells

Claim: at lattice_k 3 the Cannae "mass" share (scripts/analysis/mass_contact.py) was undercounted by the box test.
Its "closed up behind an engaged friend" was a box-gap test (<= 3 m); at k3 the box is only the cells' fit and two
fits stand apart where the cells touch. `--cells` reads the least cell-cell separating-axis gap (snapshot `cl`,
BSIM_SNAP_OUTLINE=1). Roman infantry 07:00-09:00, seeds 1-4, 300 s snapshots (main 3535d1a engine):

| | s1 | s2 | s3 | s4 | mean |
|---|---|---|---|---|---|
| k0, boxes | | | | | 0.518 |
| k0, cells | 0.512 | 0.522 | 0.522 | 0.515 | 0.518 |
| k3, boxes | 0.439 | 0.413 | 0.495 | 0.481 | 0.457 |
| k3, cells | 0.562 | 0.549 | 0.698 | 0.694 | 0.626 |

Check: `python3 scripts/analysis/mass_contact.py cannae_S.jsonl [--cells]` on the snapshots of
`BSIM_SNAP_OUTLINE=1 battlesim run scenarios/cannae.json --seed S --snap F --snap-every 300`.

## Phase 3: the push through the bonds (`lat_push_k`, in at 0)

Claim: a push of a friend's cells by the march step does not make the Cannae mass; the rear lines outside it are held
by the tactics support rule. Evidence (k3, main ac9e27d engine + this switch, fastrel, local):
- Cannae s1 with a debug counter: 163,203 march steps of lat bodies held by a friend's cells, 105,624 pushes in the
  first version (any friend the step entered), mostly sideways between neighbours of one line (Hastati R 8 -> R 9).
- Mass share (mass_contact.py --cells, 07:00-09:00, seeds 1-4): push 0: 0.563/0.509/0.698/0.694 = 0.616; any friend:
  0.573/0.489/0.601/0.628 = 0.573; same file only (landed form): 0.592/0.566/0.624/0.556 = 0.585.
- 8 seeds, push 0 -> 1 (same file): Cannae 75.2 -> 75.4, Leuctra 73.6 -> 77.3, Pydna 82.7 -> 82.6, Zama 80.9 -> 79.3.
  15 x 4: -10.9 (threshold 40; Leuctra +6.5, Cowpens -8.9, Thermopylae -3.8, Zama -2.5, Agincourt -1.8).
- Counterfactual for the cause: scenarios/tests/push_column_line.json's first form (a 16-rank column sent to attack
  behind its own 4-rank line standing) leaves the column Idle at its start for 15 minutes with the push on or off:
  tactics.rs stands a body attacking behind a standing friend in support (sup_hold within sup_gap + 3 m) before any
  march step. Removing the line, the column marches 58 m a minute.

## Cost: exact cuts in lattice_step (2026-12-06)

Claim: the k3 lattice step's cost is in the loops over every cell pair of two bodies, not in the contact sweeps, and
three exact cuts take a fifth of it. Evidence: Waterloo s1 profile (timers inside lattice_step, fastrel, one job;
scratchpad lat/prof7b_waterloo.txt, prof7c_waterloo.txt): lattice 29.9 -> 23.9 s (hard_free 2.78 -> 1.11, hard pass
2.72 -> 2.00, bpairs_more 2 x 2.0 -> 0.82 + 0.77, hard_all 1.72 -> 1.22, hard_more 1.64 -> 1.12, re-pair cells 1.19 ->
0.71, first pairs 2.52 -> 2.07). The contact-only sweeps (1.9 s) rarely settle before the sixth: somewhere on the field
a pair always still moves. Identity: `battlesim eval scenarios/*.json --runs 4 --json` base vs cuts identical (timing
keys aside). Wall 15 x 4 (lock held, shared machine): 351 -> 344 s.

## Phase 3: the lean in the push contest by the cells (`lat_lean_k`, in at 0)

Claim: the friend on a fighting body's back is found by the cells (within one rank interval of its rear cells) and its
ranks enter the depth law, without a march step. Evidence: 15 x 4 at k3 (fastrel, main 2e50635 engine + the switch;
scratchpad lat/id15_lean0.json, id15_lean1.json): lean 0 eval identical to main; lean 0 -> 1 -2.9 (threshold 40),
Cannae 75.4 -> 77.0, Pharsalus 86.5 -> 87.9, Cynoscephalae 80.5 -> 81.8; Thermopylae 88.1 -> 85.0, Marathon 85.4 ->
82.8, Agincourt 85.3 -> 83.9 (one of four seeds' winner English -> French). Counterfactual: the switch off is main.

## Cost: the overlap question in resolve_friend_overlaps (2026-12-06)

Claim: rfo's pair search at k3 needs only whether two formed friends' cells overlap past CELL_SETTLE, and the first
cell pair that does answers it. Evidence: Waterloo s1 profile (scratchpad lat/prof7d_waterloo.txt): rfo 10.4 s, of
which the pair search 8.1 s, the resolution 1.7 s. With lattice_gap_below: eval 15 x 4 --json identical to main
2e50635 (id15_es5.json); Waterloo s1 single run 92.3 -> 85.9 s (cuts a-d, one core, sequential under the lock).

## Mixed pairs (a lat body and a square) judged by cells (`lat_mixed_k`, in at 0)

Claim: the march step and the change of footprint judged a lat body against a square by boxes while inv judges the
pair by cells; a body whose cells stand metres off its box walks them into the square. Evidence: Waterloo s1 on
branch lp_footing (dcb5ab6) with a per-tick print of the pair (scratchpad lat/fdbg.err): 1st Life Guards cav_line
w 1.00 d 6.00, cells 4-12 m before the box (mixed gap 32.3 vs box gap 44.2 at t 18340); at t 18390 after the march
mixed -1.01 m, box gap 4.37 m; the Brunswick Leib Bn square widening 0.76 m a tick. Counterfactual: lat_mixed_k 1 on
the same branch: inv friend_ovl 3 -> 0 (lat/fdbg2_inv.txt). Identity at 0: eval 15 x 4 --json identical to main.

## The Libyan wheel's turn cap; quarter turn by files (`klisis_k`, in at 0)

Claim: the Libyans' turn after the wheel order stops at ~45 deg because the box rule `friend_turn_clear` refuses a
turn about the body's centre that cuts a neighbour's box; the drill turn the sources give (klisis, each man turning
in place) needs no room. Evidence: Cannae s1, debug print in movement.rs (branch-only build, scratchpad
lat/whd_s1.err): Libyans W 1 facing 15/30/45 at t 2692/2694/2696, then 'blk 1' (refused) every tick to t 2770 and
beyond; W wing 07:14-07:19 1,494 of 1,500 body-ticks refused; contact lock ('blk 2') < 1%. Counterfactual: klisis_k 1
(same binary, Cannae s1-4 snapshots): inward 28.8 -> 39.5 deg; the W wing faces 72-90 deg 07:15-07:30 (gm1 base: 45).
What remains: the legions stay ahead of the Libyans (73-115 m at the order, s1), so the Libyans then turn onto the
Roman front (-20..-90 deg by 07:45-08:10, s1). Sources: Polybius 3.115.8-10; Asclepiodotus 10.2 [V, LacusCurtius].
Identity at 0: eval 15 x 4 --json identical to main 130a268.
## A square's cells on its own box (`sq_rect_k`, in at 0)

Claim: under lat_mixed_k a forming square's cells stood far outside its box (lattice_slots: a square of side = width),
which raised Waterloo's xcell_f. At 1 they stand on the box's perimeter (front and rear only when the box is shallower
than a cell's front). Evidence: Waterloo s1-4 xcell_f .04/.07/.02/.06 (lat_mixed_k 1) -> 0/0/0/0 (sq_rect_k 1, earlier
form). The face/idle_off rise first read was a base confound (two different mains). Identity at 0: eval 15 x 4 --json
identical to main 130a268. Gate at 1 pending (audit 15 x s1-4, inv, 24 seeds).
