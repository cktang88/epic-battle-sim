# Cannae: why the crescent never gave ground (crescent yield)

Question: the Roman mass presses the Gallic/Iberian centre, but the crescent stays convex and holds. Polybius
3.115.5-12 [V] and Livy 22.47.4-10 [V]: the thin Celtic/Iberian line, "overpowered by the weight of the heavy-armed
lines", gave way and bowed in; the Romans followed into the pocket and the Libyans took them in flank. That yield
must come out of the push mechanics.

Setup: main 391adea, seeds 1-2. Metric: `scripts/analysis/crescent_yield.py SNAP.jsonl` (new, analysis only) on a
`battlesim run --snap` record. `give_c` is how far the front of the 4 middle bins (of 8 over the crescent's 06:30 span)
has moved back along the Carthaginian axis, in metres (+ = ground given). `bulge` is the outer bins' front minus the
middle bins' front (+ = convex, - = concave).

## 1. Trace (seed 1, defaults)

- The crescent never lost a push contest: `BSIM_DEBUG_GIVE="Gauls W front 1"` gives 0 lines 07:00-08:15, while
  every Hastati C body was the loser on each tick of contact (~1,600-1,750 give lines each).
- Its front moved 40 m *toward* the Romans by 08:00 (give_c -41.7, bulge 44-55 m, still convex). After 09:05
  it broke up in rout; it never yielded in order.
- Not a hold rule. The crescent is in Hold with `x_hold_anchor` 0, so ground it gives stays given
  (combat.rs `goal += d`). The yield is not clamped either. It simply never lost.
- Pressure terms (a temporary debug print, removed), Hastati C 7 against Gauls W front 1, 17 m of contact,
  07:05:

| term | Hastati C 7 | Gauls W front 1 |
|---|---|---|
| push_men (files in contact x 2 ranks) | 18.5 (1.8 m file) | 41.7 (0.8 m file) |
| ranks + supports (lat_lean_k) | 32 + 32 (cap 50) | 24 + 0 |
| depth_f (depth_k 0.5, n0 4) | 2.30 | 1.97 |
| armour | 1.28 | 0.74 |
| q | 0.93 | 1.06 |
| pressure | 50.7 | 59.4 |

The 3:1 depth reaches the front: the principes' 32 ranks are counted. But the log depth law turns it into only x1.17,
while the Gauls' push counts every 0.8 m file of their deep mass, x2.25. The Gallic sword is "only fit for a slash,
and that at a distance" (Polybius 3.114.2-3 [V]). A man needs about 3 ft each way to use it (18.30.6-8 [V];
`strike_w` 1.8 m in ancient.json). The sourced switch for this, `strike_room_k`, was off. `depth_k` 1.5 / n0 16
alone (tried at seed 1) does not change it: the front still advanced.

## 2. Fix: `strike_room_k` 1 on by default

There is no new mechanism. The switch was sourced and micro-tested, and it is scoped in the data by weapon
(only types with `strike_w`: legionary, Gaul, scutarius, Libyan). It had been held for score, which the
2026-12-09 adoption rule no longer allows. At level 1, Gauls W front 1 strikes and pushes with 17/1.8 x 2 =
19 men, so the hastati win the push contest and the crescent gives ground through the existing push and bout
step. No numbers were added.

Micro test `crates/sim/tests/crescent_yield.rs` (scenario `scenarios/tests/crescent_yield.json`): a 1,200-man
Gallic line, 24 ranks in a 0.8 m deep mass, holds. A 704-man legionary column of 32 ranks at 1.8 m attacks it on
the same 40 m of front. Over 10 min of contact: strike_room_k 0, the Gauls advance 9.0 m; strike_room_k 1, they
give 12.5 m (1.25 m/min) and are still formed at 5 min. The test asserts that they give more than 5 m and less
than a quarter of a walk, and that they are formed at 5 min. The rate comes from the engine's push_speed and
bout step, not from a source: no source gives metres per minute for Cannae.

## 3. Metric before and after (give_c m / bulge m)

| clock | s1 off | s1 on | s2 off | s2 on |
|---|---|---|---|---|
| 07:30 | -10 / 33 | -2 / 20 | -19 / -63 | -12 / -21 |
| 07:50 | -36 / 55 | +8 / 28 | -28 / -55 | +11 / -34 |
| 08:10 | -41 / 44 | +16 / 36 | -32 / -53 | +22 / 12 |
| 08:20 | -42 / 43 | +61 / -10 | -38 / -53 | +266 / -230 |
| 08:30 | -39 / 35 | +181 / -125 | -189 / 86 | +124 / -87 |

In seed 2 with the switch off, the negative bulge is the crescent's horns pressing forward, not the centre giving:
give_c is negative throughout. With it on, the centre gives ground from about 07:45 and the crescent turns concave
by 08:20 in both seeds. **Not yet historical:** after 15-25 m in order, the centre breaks through from about 08:20
(hundreds of metres within 10 min), not a steady few hundred metres. Historically the centre gave a few hundred
metres and was concave before the Libyans engaged. The `lib` column only says whether a Libyan body has any
contact (in seed 2 they are fighting the allied horse from 07:10), so it does not time the flank attack.

## 4. Smoke (15 battles x 2 seeds, BSIM_EVAL_INV=1)

inv: 0 runs with violations before and after. cargo test --release: all pass. Score (information only): only two
battles move, Cannae 64.9 -> 57.4 (-7.5) and Zama 68.9 -> 69.7 (+0.8). Sum -6.7.

Cannae traced by checkpoint, 2 seeds:
- Up: the shape. d0815_rom_inf_c 0.71 -> 0.92, d0815_car_centre 0.72 -> 0.92, d0930_rom_inf_c/l/r
  0.06 -> 0.19-0.39, k_hasdrubal_allied 0.16 -> 0.93, d0815_car_lib_w 0.12 -> 0.44, lib_w_contact 0.62 -> 1.00,
  car_losses 0.49 -> 0.88.
- Down: the outcome. crescent_holds 1.00 -> 0.28 (it breaks at 08:51 median), car_wins and rear_taken
  1.0 -> 0.5 (the Romans break through in one seed), rom_army_breaks 0.97 -> 0.25, rom_losses 1.00 -> 0.27,
  ratio 0.94 -> 0.11.
- Explained: the centre now gives and the Romans get into the pocket, but the Libyan wings do not close on
  the flanks in time (k_libyan_e_flank 0.48 -> 0.25, k_libyan_w_flank 0.18). So the Roman column breaks
  through the crescent instead of being enveloped. Before, the outcome was right for the wrong reason: the
  crescent out-pushed the legions head-on.

## 5. Open (handoffs)

- The Libyans' inward wheel onto the flanks of a Roman column that has passed them (Polybius 3.115.8-12) is too
  late or too weak. This is the next item for Cannae.
- The in-order yield is short before the break: the bout step and push_speed (0.35 m/s, unsourced) set the pace
  of giving ground. A sourced pace for a line giving ground in order would replace push_speed.
- Zama +0.8 is within noise (the same sword types); not traced further.
