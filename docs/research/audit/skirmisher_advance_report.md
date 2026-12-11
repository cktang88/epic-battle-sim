# Skirmishers advancing through a friendly line

## Cannae, seed 2

The [thin-body replay](thin_bodies_report.md#cannae-seed-2-replay-on-492e49d) on
`492e49d` also captured the return of Velites 5 from behind the legions. At
07:21 its centre was at (2884, 1549), evading. At 07:22 it was advancing toward
Gauls W front 2, 324 m away. By 07:25 it was at (2782, 1772). Its box overlapped
Triarii L 6, Principes L 3 and 4, then Hastati L 3. Its command still held a
Skirmish order against the Balearic slingers.

Across 227 snapshots through 10:16, 469 active light-foot samples overlapped a
formed friend's box by more than 0.25 m. Of those, 81 were Moving and had advanced
over 10 m along their army's starting axis in the preceding minute. Another 193
were Idle and 84 Firing. These are counts from rounded snapshot boxes, once per
body per sample. The invariant checker found zero violations on occupied ground.
The snapshots lack cell positions, so they cannot establish where the velites
themselves stood. The [withdrawal report](skirmisher_withdraw_report.md) covers
the separate retirement rule.

## Reproduction with three bodies

Use the ancient library, a flat 2,000 × 2,000 m map with 20 m cells, seed 2,
08:00 start, 1 s tick and 540 s duration. Use one command per body, leader skill
0.6, experience 0.6, motivation 0.3 and rest 0.9. Give all orders immediately.
A faces north and retreats south. B faces south and retreats north.

| Side | Type | Men | Formation | Ranks | Centre | Order |
|---|---|---:|---|---:|---|---|
| A | `balearic_slinger` | 120 | `skirmish` | 10 | 1000, 1450 | Skirmish against B |
| A | `greek_hoplite` | 800 | `hoplite_phalanx` | 8 | 1000, 1325 | Hold |
| B | `velites` | 400 | `skirmish` | 10 | 1000, 1000 | Hold |

```sh
BSIM_SNAP_OUTLINE=1 battlesim run screen.json --seed 2 --snap screen.jsonl --snap-every 1 --inv
```

Compare the screen's `y` with each `cl` cell's y-coordinate. At 117 s the box
was clear of the hoplites. At 270 s the screen began firing from y 1106.7 while
all three cell centres stood behind the hoplites at y 1330.8. The cells remained
over 300 m from the target's near edge, beyond the sling's 140 m range. The
target suffered one recorded fire casualty. Move only the hoplites to x 1200
and all three cells pass their line at 112 s. Both runs have zero invariant
violations and the same first firing time.

`advance_goal` sends loose foot directly toward the target. `clear_step_in` lets
the box pass a standing friend outside melee. `lattice_loose_walk` holds the
men off that friend's occupied cells. By default only formed bodies have their
frame corrected by `fit_frame`. `compute_fire` then measures range from the box.

## Isolated movement trial

A scratch trial checked the same formed cells on an outward skirmish march and
used the existing `line_round` detour at a closed line. The turning screen needs
its half-diagonal clear at the corners. The detour was separate from ordered
waypoints. Livy 30.33.3 and Polybius 15.9.9 attest passage through intervals.
The geometry and the outward test are design inferences.

Blocking alone stranded four of eight test layouts. With the detour, all eight
screens passed before firing and the maximum difference in y between the frame
and mean cell position was 2.77 m. In the centred case cells cleared at 134 s
and fire began at 294 s. The unobstructed control retained 112 s and 270 s.
Additional checks passed for open and closed intervals, a moving friend, explicit
waypoints, replacement retreat orders, relief and evasion.

That trial could also leave a stationary box behind marching cells. A different
trial, available with `skirm_advance_k=1` at `lattice_k=3`, keeps the detour and
uses the existing `fit_frame` after the loose cells move. It applies to loose
missile foot moving outward under Skirmish orders. Evasion, retirement and
relief retain their passage rules. Explicit waypoints take precedence over
the detour. With a waypoint straight through the closed line at (1000, 1150),
the slingers now stay with their cells behind the line and do not fire during
the 300 s test. All eight layouts without that waypoint reached firing position.
The tests also cover two moving friendly blocks and a moving target.

```sh
cargo test -p battlesim --test skirm_advance
```

## Cannae with cell positions

Compare `b5f8e42` with just the outward change on that revision. Both runs used
seed 2 and stopped at 07:40. For the trial use the command below. For the
baseline omit `BSIM_TUNE` and save a separate snapshot file.

```sh
BSIM_SNAP_OUTLINE=1 BSIM_TUNE='{"skirm_advance_k":1}' battlesim run scenarios/cannae.json \
  --seed 2 --until 07:40 --snap trial.jsonl --snap-every 30 --inv
```

Count each active, non-fleeing `skirmish` body once per snapshot. Overlap means
more than 0.25 m penetration of any active friendly sword order, manipular, deep
mass or cavalry line box. Outside means the mean of the body's `cl` positions
lies outside its box. Distance is from that mean to the reported centre. Each
entry gives baseline then trial, using rounded snapshot positions.

| Action | Samples | Overlap | Outside | Mean distance (m) | Peak distance (m) |
|---|---:|---:|---:|---:|---:|
| All | 2,087 → 2,072 | 459 → 402 | 325 → 261 | 18.60 → 15.86 | 317.7 → 417.0 |
| Moving | 205 → 276 | 86 → 102 | 83 → 63 | 63.41 → 39.76 | 317.7 → 375.5 |
| Firing | 893 → 896 | 22 → 106 | 32 → 46 | 3.30 → 3.55 | 116.0 → 69.1 |
| Evading | 216 → 173 | 102 → 82 | 72 → 80 | 45.08 → 78.48 | 308.5 → 417.0 |

Both runs completed 2,100 ticks with zero invariant violations. Relief
exemptions rose from 9 to 158. Only cavalry had sampled passage flags. The
box counts alone do not establish collisions or shots fired.

Keep the trial off by default. Firing overlaps rose, and a screen can begin
its next advance already far from its cells. At 07:17 Velites 3 was evading
371 m from its cells. Thirty seconds later it was moving 375 m from them.
Velites 2 reached 417 m while evading. Check the transition through evasion
and the return to fire before enabling this rule.
