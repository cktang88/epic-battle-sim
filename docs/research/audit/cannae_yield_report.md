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

## 6. Follow-up (W15): why the centre broke after a short yield

Setup: main 4beedde, Cannae seeds 1-2, `battlesim run --snap`, `crescent_yield.py`, `BSIM_DEBUG_ROUTLOSS`,
`BSIM_DEBUG_MOR`, `BSIM_DEBUG_GIVE`, temporary prints (removed).

The four suspects:
- **Morale cost of ground given.** `push_ground_k` charges morale per metre given, growing with the ground already
  given (a square law), whatever the exchange. It is a real cause, but the second one (below).
- **A formed withdrawal as a rout trigger.** No rule routs a body for stepping back. But the step back itself was
  blocked, and the block was booked as a crush (below). This is the first cause.
- **Hannibal in the centre (Polyb. 3.114.7).** He is modelled as the leader of `car_centre` ("Mago Barca / Hannibal",
  charisma 0.9). The Gauls' trace shows his recovery term (`rec` 0.03-0.04/min). Nothing to change.
- **Depth.** 24 ranks in one line at the 0.8 m file. The sources say only that the line was thin (Polyb. 3.115.7;
  Livy 22.47.5 "tenuis"), and no source gives a number to replace this one. Unchanged.

### 6.1 First cause: the step back was blocked, and the block was booked as a crush

Seed 1, defaults: Gauls E front 3 routs at 07:39 after 30 min of contact. Its losses are 10.6%, its cohesion 0.98,
and it has given 0 m of ground. Morale fell 0.79 -> 0.24 in 16 min. The drain by cause, engaged:

| cause | morale |
|---|---|
| loss | 0.044 |
| unanswered (helpless_k: packed) | 0.314 |
| push+shock+ground given | 0.274 |

`BSIM_DEBUG_GIVE` shows the company "cramped" and `packed` at every push from 07:22. It cannot step back, so each
shove packs it. A packed body is helpless (helpless_k): m_unanswered on the packed share, as a blow that recovery
does not offset. It also strikes with only 1 - packed of its men, so it starts to lose the exchange.

The probe showed what stops the step: `clear_step` stops a step that ends within 0.5 m of any enemy, even a step
away from it. A bout is fought at under 0.5 m, so the very enemy the body is drawing back from held it in place.
The neighbour companies abreast (16 m Gallic and 18 m Iberian companies, staggered in depth, shoulder to shoulder)
blocked a step at a slant as well.

Fix `abreast_room_k` (tuning.rs, `Movement::clear_step_abreast`, `World::give_free`). A body driven back is packed
only by what stands in the way of its step back:
- ranks behind it (the bend_k test of room_behind: behind its rear half-depth and within its frontage);
- an obstacle;
- a body the step closes on.

A friend abreast does not pack it, and neither does the enemy it draws back from: the press is the ranks behind
(Polybius 18.30.4; Hdt. 7.223; compression_crush.md). Only the packing changes. The displacement still goes through
bend_step and room_step.

Seed 1: packed ticks for Gauls W front 3 before 08:15 fell from 628 to 2.

Micro test `line_gives_in_order.rs::company_pushed_at_a_slant_is_not_held_by_its_neighbour`
(scenarios/tests/line_gives_in_order.json, the Cannae geometry): the middle company's free step back is 0.000 m
of 0.13 m with the switch off, and 0.130 m with it on.

### 6.2 Second cause: ground given cost heart whatever the exchange

With packing gone (helpless_k 0, as an upper bound), the routs in seed 1 still come from index 7 (0.49-0.60 of
morale each, losses 0.04-0.08) at 9-13% loss. That is `push_ground_k`: the heart lost per metre given, escalating.

The breaks it was sourced on came with losing the fight: Leuctra (the king and the front ranks, Xen. Hell.
6.4.13-14) and Delium (the beaten left, then the cavalry, Thuc. 4.96.3-6). A line that gives ground while it kills
as many as it loses steps back in order: Polybius 2.68-9 via Sabin p. 7; Caesar BG 1.25; Cannae itself,
Polyb. 3.115.6-9 and Livy 22.47.5-7.

Fix `exchange_give_k`: the ground-given morale cost is multiplied by (cas_l - cas_w)/(cas_l + cas_w), clamped to
0..1, from that pair's expected casualties this tick. No new constant.

Micro test `ground_given_costs_heart_only_when_losing_the_exchange`, the crescent_yield line: the ground-given
morale 0.031 -> 0.018 for the same 12.5 m given.

### 6.3 Effect at Cannae (both switches on)

The switches were committed off (byte-identical at defaults: Cannae s1 output and snapshots compare equal). They
go on in a separate commit once the smoke check (15 battles x 2 seeds, BSIM_EVAL_INV=1) is clean.

Gallic and Iberian rout events by 10:00, and give_c / bulge in m:

| run | routs | 08:00 | 08:40 | 09:20 | 09:40 |
|---|---|---|---|---|---|
| s1 defaults | 37 | 29 / 22 | 43 / 8 | 190 / -132 (broken) | - |
| s1 on | 14 | 8 / 37 | 17 / 38 | 35 / 11 | 43 / 1 |
| s2 defaults | 35 | 22 / 15 | 783 / -372 (broken by 08:20) | - | - |
| s2 on | 36 | 15 / -1 | 21 / 37 | 135 / -73 | 84 / -25 |

Seed 1 now bends without breaking. The centre gives ground steadily and turns concave by 09:40, but only 43 m in
2 h. The pace is push_speed (0.35 m/s x share, unsourced; handoff in section 5). The few hundred metres of the
sources need a sourced pace.

Seed 2 still breaks at 09:00. Traced: at 07:02 the routed Balearic slingers 6 (354 men, 106 m wide) ran back
through the crescent. Passing through Gauls E front 7 took its cohesion 1.00 -> 0.52 in 4 s (routpass, movement.rs).
The disordered companies then lose the killing exchange (p 0.1 vs 0.4), so ground given costs them heart, as it
should. Handoff to the skirmisher / flee-direction workers: a light screen falling back should pass by the
intervals or round the line.

## 7. The Libyans' inward turn (Polyb. 3.115.8-11)

- **Orders.** `car_lib_w` and `car_lib_e` hold; their script order is attack rom_inf_r / rom_inf_l with facing
  90 / 270 at the quick pace.
- **Trigger.** It fires (sourced_when) when the pocket zone is held, or when Roman foot are within 200 m of the
  Libyan block and level with or past its front (enemy_level, near_level_k). This is Polybius' condition, "had the
  Libyans on both flanks". There is no clock.
- **Turn.** It works. After the order the blocks face 270 (E) and 90 (W) and move or charge inward (seed 1, both
  switches on: at 08:40, Libyans E 6 and E 10 face -90 and move west, and E 6 charges at 08:50).

Why late: the Libyan front stands 113 m behind the crescent's front (y 2102 against 1986-1989 at 06:30). The
trigger needs the Romans level with it, so the pocket must be about 110 m deep at the horns. With the centre
holding (section 6), the Roman foremost front reaches y 2090-2130 only at 08:20-09:00. The orders fire at
08:21 (E) and 08:54 (W) in seed 1.

At defaults they fired at 07:25 (E) and 08:38 (W), but only because the companies broke and the legions poured
through the gaps. So the lateness is the depth of the pocket, which is the yield pace of section 6.3. It is not the
order, the trigger or the turn. No change: a timed or nearer trigger would be the scripted event the brief rules out.

One open point: in seed 1, Libyans E 5 (in melee with the allied horse from 07:10) is drawn 400 m out in front of
the crescent by 08:40, where it strikes nothing in the pocket.

## 8. Smoke (15 battles x seeds 1-2, BSIM_EVAL_INV=1), both switches on vs defaults

inv: 0 of 30 runs with violations, before and after. Score (information only), sum 1082.0 -> 1074.2 (-7.8):

| battle | before | after | note |
|---|---|---|---|
| Cannae | 64.9 | 71.3 | car wins 2/2 (was 1/2 rom), rom_army_breaks at 09:10, ratio 0.9 -> 5.1, rom_losses 0.20 -> 0.65 |
| Agincourt | 80.0 | 72.2 | winners en 1 / fr 1 -> fr 2 |
| Austerlitz | 61.8 | 55.0 | col4_counter 11:24 -> 12:29, allies_break 12:44 -> 15:01 |
| Waterloo | 75.2 | 69.9 | k_guard_attack 19:49 -> 19:44; the rest not traced |
| Leuctra | 66.4 | 62.3 | winners boeotian 1 / spartan 1 -> spartan 2 |
| Pydna, Cynoscephalae, Pharsalus | 74.3, 70.2, 82.4 | 78.2, 73.7, 85.4 | not traced |

Each switch alone, Agincourt and Leuctra at seeds 1-2:

| switch | Agincourt | Leuctra |
|---|---|---|
| abreast_room_k | 78.3 (en 1, fr 1) | 61.4 (spartan 2) |
| exchange_give_k | 73.5 (fr 2) | 62.7 (spartan 2) |

Agincourt seed 2, traced (exchange_give_k): the English archers routed 11 times instead of 2. They routed later
(76-85 min of melee instead of 18) and at 33-56% losses (loss term 0.34-0.56). So the French, who no longer lose
heart for ground given while they kill archers as fast as they lose men, stay in the fight and grind the archers
down. This is the rule doing what it says. Whether it is right for Agincourt depends on the French men-at-arms'
exchange with the archers (Monstrelet: the English were at first driven back a lance's length), and that is not
traced. Leuctra flips with either switch; both are crush battles (helpless_k, press_k: circ_leuctra_report.md 6).

**Decision: both switches stay off** (committed at 0, ede1040). The adoption rule requires every battle that moves
to be traced and explained before a flip. Agincourt, Leuctra, Austerlitz and Waterloo are not yet explained.

Next (one worker):
1. Trace Leuctra with abreast_room_k. Does the Spartan line give ground where it used to be packed? Which body
   held it: the enemy within 0.5 m, or a friend?
2. Trace Agincourt with exchange_give_k: the French against the archers.
3. Trace Austerlitz and Waterloo (firearms; exchange_give_k changes the cost of ground given in steel contact).
