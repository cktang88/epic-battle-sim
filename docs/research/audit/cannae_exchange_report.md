# Cannae: the frontal exchange (S4)

Question: why do the Romans lose the frontal exchange against the Gallic-Iberian crescent, so that the crescent
never gives ground and no pocket forms (Polybius 3.115.5-8 [V]: the Celts and Iberians "stood their ground" a short
time, then, "overpowered by the weight of the heavy-armed lines", gave way; the Roman maniples, "crowded up from the
wings towards the centre", followed into the crescent; Livy 22.47.4-7 [V])?

Setup: main d10f1a1 (pre-flip defaults) for the traces; switch `pack_push_k` landed at a17d062. Debug switches
`BSIM_DEBUG_MTERMS`, `BSIM_DEBUG_MELEE`, `BSIM_DEBUG_PRESS`, `BSIM_DEBUG_CAS`, `BSIM_DEBUG_MOR`; snapshots every 30 s.
Seed 1 unless noted. t = seconds after 06:30.

## 1. Trace: where the Roman men go (seed 1)

Infantry losses by cause, formed bodies (fugitives' losses excluded), velites and slingers excluded:

| window | Roman crush | Roman blows | Roman missiles | Carthaginian crush | Carthaginian blows | Carthaginian missiles |
|---|---|---|---|---|---|---|
| 07:00-07:10 | 0 | 12 | 5 | 0 | 9 | 4 |
| 07:10-07:20 | 115 | 102 | 33 | 0 | 59 | 13 |
| 07:20-07:30 | 364 | 200 | 56 | 0 | 140 | 18 |

The crush (press_k) is the largest single cause of Roman loss in the first 20 minutes of contact, and the
Carthaginians suffer none. Hastati C 6 (520 men) against Gauls W front 2/3 and Iberians W front 1: 520 -> 424 men
07:13-07:19, morale 0.74 -> 0.36, rout 07:21; its three opponents lost 2 men between them.

## 2. The exchange's inputs (blow terms, MTERMS, 07:10-07:20, all foot-vs-foot pairs)

Mean factors of the striker's blow, by the side struck (rows = pair-ticks):

| term | Carthaginian strikers (Romans struck) | Roman strikers (Carthaginians struck) |
|---|---|---|
| engaged men per pair | 36.5 | 18.7 |
| q (quality x leadership) | 1.10 | 0.93 |
| formation melee_mult | 0.82 (deep_mass) / 1.1 | 1.10 |
| crowd (1 - packed) | 0.92 | **0.71** |
| pen (vs the target's armour) | 0.39 | 0.96 |
| fatigue factor (blow_fatigue_k 1) | 0.98 | 0.97 |
| casualty_mult on the target | 1.17 (some flank) | 1.00 |

- **Strikers per metre.** Gauls in `deep_mass` stand at a 0.8 m file, Iberians in `sword_order` at 1.0 m, the
  hastati at the Polybian 1.8 m (18.30.6-8): 2.5 and 2.0 strikers a metre against 1.1. This is the half
  `strike_room_k` already covers (Polybius 3.114.3 gives the Gallic slashing sword its own room); it belongs with
  S3 (Zama falls under every level), not changed here.
- **Fatigue per striker vs per man.** Front-band fatigue (`fatigue_front`) of Hastati C 6 rose 0.19 -> 0.82 in
  6 minutes against 0.17 -> 0.52 for Gauls W front 2. The fighters' work is concentrated on the front band in both
  (physio.rs `fighter`); the difference is the load carried, 28 kg against 12 kg (the naked Gauls, Polybius
  3.114.4). Under `blow_fatigue_k` 1 the blow and the push take 0.05 x fatigue_front, so it costs the Romans ~3%.
  Its morale term (m_fatigue x fat_front) was 0.027/min at 07:18, a third of the loss term (0.057). Sourced and
  small: not the lever.
- **Depth.** Depth law 1 + 0.5 ln(1 + ranks/4): hastati 32 ranks 2.10, crescent 24 ranks 1.97. The principes and
  triarii behind add nothing to the hastati's push at defaults (`lat_lean_k` 0).
- **The crush and the support lines.** See section 3.

## 3. Root cause: the push collapses under the packing it causes

Push contest of Hastati C 6 (BSIM_DEBUG_MELEE; pressure per pair on 17-19 m of front):

| t | Hastati C 6 push | opponent push | balance s |
|---|---|---|---|
| 2370 (07:09) | 46.4 | 59.6 (Gauls) | -0.12 |
| 2520 | 35.1 | 71.5 (Iberians) | -0.35 |
| 2640 | 22.0 | 58.8 | -0.46 |
| 2760 | 11.5 | 70.4 | -0.71 |
| 2820 (07:17) | 1.9 | 70.2 | -0.94 |

The hastati begin 13-20% short in the shove (the striker density of section 2 enters `push_men`). Driven back,
they cannot give ground: the principes stand behind them (`room_behind` false), so the ground they lose becomes
packing (`packed` 0.52 at t 2642 -> 1.00 at 2832, BSIM_DEBUG_PRESS). The push takes `crowd_p = 1 - packed`, so the
packing their losing push causes takes their push away: 46 -> 2 in 7 minutes, a runaway. At packed 1 the hastati
also strike nothing (crowd 0 in the blows), and the principes' eager ranks (32 x (1 - discipline 0.7) = 9.6)
press on them, so the crush kills them in their own ranks (press hazard 0.12 -> 0.72).

The support line is counted against the hastati (it blocks their give, it adds the crushing load) but never for
them (its weight is not in their push at defaults). Physically packing removes the men's room to swing, not their
weight: in a crowd the leaning forces add down the file (Fruin 1993; compression_crush.md 4). The old
`support_push_k` had this as its half (b); `lat_lean_k` replaced only its half (a), the friend's ranks.

## 4. Fix: `pack_push_k` (a17d062, default 0)

`pack_push_k` 1: the push leaves out the crowd factor (packing takes blows, not weight); the blows keep it. Insert-only
(combat.rs `crowd_p`); eval --json 15 battles x 4 seeds byte-identical at defaults; cargo test passes except
`fmath_guard`, which fails on main without this change (hypot in command.rs 1850, tactics.rs 2549-3520, from other
commits).

Seed 1 with it: Hastati C 6 holds a steady -0.16 balance (push ~51 vs ~70) for 43 minutes and routs at 07:53
instead of 07:21. Roman formed crush 07:10-07:30 479 -> 197; blows 302 -> 426 Roman, 199 -> 266 Carthaginian.

Cannae, 8 seeds (pre-flip defaults, then the g1ft candidate set, now the defaults since 70fa4d7):

| variant | fidelity | winners |
|---|---|---|
| defaults (old) | 76.7 | car 8 |
| + pack_push_k 1 | 76.3 | car 8 |
| + pack_push_k 1 + lat_lean_k 1 | 77.1 | car 8 |
| g1ft | 75.0 | car 8 |
| g1ft + pack_push_k 1 | 76.2 | car 8 |

Checkpoints moving by more than 0.05 closeness, old defaults -> pack_push_k (8 seeds): d0815_rom_inf_c 0.35 -> 0.50
(the Roman centre gets further in), k_hasdrubal_allied 0.44 -> 0.53, d0730_car_cav_r 0.13 -> 0.25; down: car_losses
0.77 -> 0.68, rom_losses 0.99 -> 0.90, k_libyan_w_flank 0.23 -> 0.12, d0745_car_cav_l 0.47 -> 0.27, d0815_car_lib_e
0.33 -> 0.24, d0830_car_cav_l 0.23 -> 0.15. The hastati now stand, but they still lose the shove by ~16%, so the
crescent still does not give ground: the front holds longer instead of the crescent yielding.

## 5. 24 seeds on the new defaults

Main 70fa4d7 + a17d062 (group 1 + footing now the defaults), Cannae seeds 1-24 in three chunks of 8:

| variant | seeds 1-8 | 9-16 | 17-24 | mean | winners |
|---|---|---|---|---|---|
| defaults | 75.0 | 75.9 | 75.6 | 75.5 | car 24 |
| pack_push_k 1 | 76.2 | 77.1 | 76.1 | 76.5 | car 24 |
| pack_push_k 1 + lat_lean_k 1 | 76.7 | 75.1 | 74.9 | 75.6 | car 24 |

`pack_push_k` is up in every chunk (+1.0). Adding the principes' weight (`lat_lean_k`) gives it back: not pursued here.
Full gate on `pack_push_k` 1 running (section 7).

## 6. What remains

- The shove is still lost by the hastati on striker density (2.5 vs 1.1 a metre in `push_men`). Whether the push
  should count files of strikers or men per metre is the open question; `strike_room_k` 2 (the sword bodies drawn
  at their weapon's room) answers it for the blows and the packing, and is held by Zama (S3).
- The principes' weight: `lat_lean_k` adds it (section 4: +0.4 at 8 seeds on top of pack_push_k), not gated.
- `fmath_guard` fails on main (hypot in command.rs/tactics.rs): the owners of those lines.

## 7. Flip under the new adoption rule (WORKFLOW.md, 2026-12-09)

The score gate (section 5's runs) was stopped after 4 of 6 chunks when the rule changed. As information, 15 battles x
seeds 1-16 on 70fa4d7: sum -14.2 (Cowpens -4.9, Agincourt -3.8, Leuctra -3.8, Hastings +2.5, Pharsalus +1.5, Cannae +0.8).

- **Does what it says:** `crates/sim/tests/pack_push.rs`. Two identical worlds, one body packed 0.8 for one tick:
  push 159.7 against 159.7 at 1, 31.9 (x0.2) at 0.
- **Where it acts** (seed 1, share of foot melee pair-ticks whose striker is packed above 0.1): Thermopylae
  Persians 0.67, Leuctra Spartans 0.46, Waterloo 0.22-0.42, Austerlitz 0.31-0.38, Agincourt French 0.32, Cowpens
  Americans 0.29, Cannae Romans 0.61 (pre-flip); Pharsalus, Zama, Hydaspes, Pydna under 0.15.
- **Inv:** the first run (15 x 1-4) found 41 pair-minutes at Gaugamela s4, which defaults do not show: Immortals/Guard
  2 re-forming 0.31 m onto the Indian elephants. Cause: `footprint_room` judged an elephant body by its box (450 m,
  spanning the intervals), so a body already inside that box was "no worse" re-forming onto a beast; inv judges
  the beasts (`occ`). Fixed unswitched (7008baa): the room test reads the beasts. Inv with the fix and pack_push_k
  1: 0 on 15 x 1-4. The fix alone moves only the two elephant battles (2 seeds: Gaugamela +1.5, Hydaspes -3.0).
- **Smoke, 15 x 2 seeds, fix vs fix + pack_push_k:** mean 81.0 -> 79.9. Thermopylae 91.8 -> 84.7, traced on s1:
  packed Persians keep their weight, are driven back into their own ranks less, so less packing and fewer crushed
  (Persian dead 2,160 -> 1,504); Leonidas survives that seed. Herodotus 7.223 has the Persians driven on from
  behind; the remaining shortfall in Persian dead is a crush/pursuit question for the Thermopylae owner, not this
  switch. Waterloo -4.8, Hastings -3.5, Marathon -3.0 (2-seed noise is 3-9 a battle); Zama +2.6, Pydna +1.9,
  Cannae +0.7.
- Flipped on: 7b0cd9a.

## 8. lat_push_k (in progress)

- The Waterloo s3 friend overlap blamed on it (combined_switches_report.md) is `sq_rect_k`'s (S5 handoff, 3c1ea8c):
  2/3rd Foot Guards completing a square beside 3rd Line Bn KGL; all-on minus sq_rect_k 0; no lat_push displacement
  touches either body after t 17500. `lat_push_k` alone: inv 0 on 15 x 1-4.
- Micro test not yet: in each setup tried (a 16-rank column ordered on an enemy behind a 4-rank friend: 300 m off,
  friend 3x wider, enemy 40 m off), the march goes round the friend, halts behind it (`sup_hold`) or passes its
  line as a relief before a blocked step reaches `lat_push_target`. It fires in battle (Waterloo s3: 2nd Light
  KGL coy 1 leaning coy 4 forward 0.06-0.47 m a tick).

## 9. depth_phys_k vs depth_k (not decided)

Two laws for the weight of depth in the shove: `depth_k` (default, 1 + 0.5 ln(1 + n/4): unsourced constants; its
own comment proposes 1.5 / 16) and `depth_phys_k` (Fruin: each rank adds ~457 N down the file until the front man
bears ~4,000 N, so flat beyond 8.75 ranks). On main 45d6686 (pack_push_k on), 2 seeds:

| | Leuctra | winners | Cannae |
|---|---|---|---|
| depth_k (default) | 81.8 | Boeotian 2 | 76.1 |
| depth_phys_k 1 | 73.6 | Boeotian 1, Spartan 1 | 76.5 |

Micro (push_column_line, 16 vs 4 ranks): the line gives 52 m under depth_k, 127 m under depth_phys_k (2.2x against
1.24x). Beyond ~9 ranks the physical law gives no weight: the Theban 50-deep column (Xen. Hell. 6.4.12) pushes no
harder than the Spartans' 12, and Leuctra's winner flips, against the source (6.4.14, the Spartans "pushed back by
the mass"; Diod. 15.55.4). Fruin's ceiling is right for what the front man can bear; what the deep files gave
beyond it is the staying power of the files behind (Krentz; Goldsworthy; Matthew, A Storm of Spears ch. 10:
replacements for the fallen, a front that cannot run). The engine has no such term, and depth_k's log law is
standing in for it. Not flipped and depth_k not deleted: depth_phys_k can replace depth_k once depth's staying
power (rear ranks filling the front band, morale of a file that cannot run) is modelled. Open in BATTLE_TODO.

## 10. The other S4 switches (debug-then-flip, WORKFLOW.md 2026-12-09)

| switch | micro test | state |
|---|---|---|
| `near_level_k` | trace: Cannae's Libyan wheel s1 07:12/07:14 -> 07:31/07:23, s2 07:15/07:21 -> 07:38/08:33 (keyframe 08:15); only cannae.json reads `enemy_level`; inv Cannae s1-4 0; Cannae 4 seeds 76.1 -> 76.6 | **on** (bc22195) |
| `second_front_k` | `second_front.rs`: flanked legion (BG 1.25-26) routs at 2878 s with it, 1536 s without; the phalanx (Polybius 18.26.4) identical either way | smoke below |
| `klisis_k` | `klisis.rs` (klisis_block.json): a 30-rank block between neighbours 1 m off faces 90 deg on its own ground with it, never without | scope bug fixed (56a9944): it fired on bodies on the march, at the charge or held up (Cynoscephalae s1 peltasts mid-charge, a 32-deep syntagma pair on the march turned into a line facing off its way; Cannae s1 hastati held up in their attack), smoke -10.2 at Cynoscephalae; now only a body standing in its order. Re-smoke pending |
| `face_k` | `face.rs` (face_flank.json): a line on the march attacked from its flank halts, faces about, wheels to 132 deg and stays faced; without it marches on | three bugs fixed (55a8e1a): the halt was dropped by the 'already faced' exits, re-set only for a moving body, and the threat judged from the facing already turned to, so the line flipped between its march and the threat each tick and took the charge in the rear. Re-smoke pending |
| `cleft_k`, `rush_k` | not yet: in a two-pike-block scenario the legionaries' pila broke the pikes before contact (unanswered fire 45% of their drain, no Roman loss: worth its own look), and triarii stood off at the points with no fight; a setting with blades at the hedge is needed | 2-seed smoke: cleft -0.9 (Cynoscephalae -4.7), rush +1.6 |
| `lat_push_k`, `lat_lean_k` | see 8 | smoke below |

## 11. Smoke results and the state of each switch (main 2026-12-09, afternoon)

15 battles x 2 seeds, each switch against the defaults of the same binary (noise 3-9 points a battle at 2 seeds).

| switch | sum | battles beyond ~3 | trace | inv 15 x 1-4 | state |
|---|---|---|---|---|---|
| `face_k` (after 55a8e1a) | +12.2 | Hydaspes +4.6, Zama +3.4, Leuctra +3.3, Pydna -3.4 | micro test face.rs | 1 run: Gaugamela s1, Immortals / Indian elephants 15 pair-min (give_way of the beasts; handed off) | off until that is fixed |
| `lat_push_k` | +6.6 | Waterloo +4.5, Cowpens -3.4, Thermopylae +3.2 | fires in battle (Waterloo s3 KGL light coys); no micro test (section 8) | 0 (earlier main) | off: micro test and Cowpens trace pending |
| `lat_lean_k` | +4.8 | Hastings +9.4, Zama -5.7, Leuctra -4.7 | Hastings s1: the Normans hold to 16:36 instead of 14:41, the long assault passes. Zama s1: the Roman principes and triarii, ordered round the hastati's flanks (Polybius 15.14.3-4), stand behind them instead and their weight is (rightly) counted; the Carthaginian break 09:19 -> 11:14 (handed to S3) | 0 | off: Leuctra untraced; the Zama passage first |
| `second_front_k` | -13.0 | Leuctra -8.7, Pharsalus -6.0, Waterloo +4.9, Thermopylae +4.1 | micro test second_front.rs. Leuctra s1: Spartiate losses 0.45 -> 0.16 of the expected (the flank files re-face when the column strikes); Pharsalus s1: Pompey's left re-faces to Caesar's fourth line, the blow is never in the rear (Caesar BC 3.93-94), break 08:07 -> 08:40 | - | off: the re-facing is instant and free while held in front; it needs a sourced cost of turning in contact (`second_front_cost` is PROVISIONAL) |
| `klisis_k` | before 56a9944: -13.0 (Cynoscephalae -10.2, Zama -5.9); after: -0.5 | none beyond 1.4 | scope bug fixed (section 10); micro test klisis.rs | 0 | **on** (5d4421e) |
| `cleft_k` | -5.5 | Cynoscephalae -4.7 | no micro test yet (section 10) | - | off |
| `rush_k` | -3.0 | - | no micro test yet | - | off |
| `depth_phys_k` | - | Leuctra (2 seeds 81.8 -> 73.6, winner flips once) | section 9 | - | off; depth_k kept until depth's staying power is modelled |

On: `pack_push_k` (7b0cd9a), `near_level_k` (bc22195), `klisis_k` (5d4421e). Bugs fixed on the way: elephant room in `footprint_room` (7008baa, default engine), `face_k`'s halt (55a8e1a), `klisis_k`'s scope (56a9944).

## 12. Second round (coordinator's list, 2026-12-09 evening)

Smokes: 15 battles x 2 seeds with `BSIM_EVAL_INV=1`, against the same binary's defaults.

- **`lat_lean_k` on** (6750187). Leuctra s1 traced: without it the Spartan army broke at a median 1,710 s, before
  the Theban column struck; with the files behind leaning the Lacedaemonian line holds, the column strikes,
  Cleombrotus falls, break at 8,130 s (Leuctra 73.0 -> 84.3, lc_d3_column 0.45 -> 0.89). Inv 0 in 30 runs, sum
  +0.4. Zama -8.1 is the principes' passage (coordinator's C3).
- **`face_k`:** the Gaugamela beast overlap is gone on current main (another session's beast room tests). Two
  more faults fixed (e65c041): it re-turned bodies on standing orders that `front_k` (on) already handles, so the
  English wall at Hastings ratcheted toward each Norman division (Housecarls 3: 1,042 wheel ticks; now 1 change of
  front in the battle); and flank cover is by the line's order front (axis). Smoke after: sum +8.2 (Zama +6.5,
  Hastings +5.2) but Leuctra -9.4 (-4.9 at 4 seeds): early halts on the march (Boeotian horse facing Lacedaemonian
  horse 5-7 m off; the outer-right mora facing the Sacred Band's charge) put the column and the Spartiates out of
  place by lc_d2 (0.97 -> 0.68). Whether a body on a Move order halts for horse it is about to fight needs a
  source-level look. Also 1 inv run (Pydna s1, below). **Off.**
- **`lat_push_k`:** bug fixed (73d8460): it shoved friends not in the fight (Agincourt s1: Crossbowmen (east) 4
  shoved Crossbowmen (east) 1 311 m with no contact; the English archers shoved each other 87 m on their advance;
  France won both seeds). Now only a friend in hand contact is leaned on. Smoke after: sum -4.7, Leuctra -13.0
  (s1: the Sacred Band leans on the column 19.6 m, allied hoplites on the inner mora; Lacedaemonian losses 8.7%,
  break 15:21; not yet explained), Zama +6.1. Cowpens no longer moves. 1 inv run (Pydna s1). **Off.**
- **Pydna s1 `fug_in` 46-48** under either face_k or lat_push_k (defaults 0): onset class `routed_formed_deep g0in
  fug:turn`, a body routing while deep in a formed enemy's box from the melee, 48 ticks to get out. Rout-from-melee
  geometry, not either switch; handed off.
- **`second_front_k`:** `sf_locked_k` at 0 (76232dd): a segment locked in hand contact to its front does not wheel;
  only the uncommitted part turns (BG 1.25; Polybius 18.30.4; Thuc. 5.71-72; second_front.md finds no time or
  order-cost figure for an engaged line re-facing, so it is not done, rather than done at the PROVISIONAL cost).
  And a bug: `seg_engaged` is cleared at the tick's start and filled in melee, after decide's
  `update_second_front`, so the engaged test always read 0 and the provisional cost never applied; it reads the
  last tick's now. Seed 1, second_front_k 1, sf_locked_k 0 -> 1: Pharsalus fourth line holds (fail -> pass) and
  strikes Pompey's left in rear (0.03 -> 0.60). Smoke of the pair next.
- **`cleft_k`, `rush_k`:** no foot charge reaches an intact pike hedge (falter 0.75-0.87; the attackers stand off
  6-20 m), so neither can act in a frontal micro test; a test needs a disordered hedge. Side finding: legionaries
  standing off throw their pila a tenth at a time for 16 min and the pikes break on unanswered-fire drain with no
  Roman loss (pike_pila scenario; fire/morale owner).
- **Depth's staying power:** not modelled yet. The push already loses ranks with losses (a 12-deep file below ~9
  ranks loses push, a 50-deep one never), which is part of staying power. What the sources have is depth beyond 9
  ranks winning the shove from the first contact (Xen. Hell. 6.4.14); Fruin's chest ceiling bounds what one man
  bears, and hoplites pushed shield on back, which may spread the load. A friction-of-braced-files model gives the
  wrong sign at Leuctra. Needs sourced othismos load figures (Matthew, A Storm of Spears ch. 10; Krentz), not a
  fitted law. depth_k stays.

## 13. State at the end of the second round

- **`second_front_k` + `sf_locked_k`**, smoke 15 x 2 with inv: inv 0 in 30 runs, sum -12.3; Leuctra -8.2 (one seed
  goes to the Spartans, Spartan army break 8,130 -> 4,890 s, loss ratio 34 -> 93), Hydaspes +2.5, Pharsalus,
  Thermopylae, Waterloo about -2. Leuctra not yet traced. **Off.**
- **`cleft_k` prototype** (a Rust test holding the pikes' cohesion at 1.0 / 0.6 / 0.4 for the first 10 min, so the
  hedge is disordered): the triarii are in contact with the right block from 18 s at every cohesion (a standoff at
  the points; breaches at 0.6 and 0.4), but the left block is never engaged, and `cleft` needs the neighbour held
  by its own enemy, so cleft 0 and 1 run identically. Next: put the left legion squarely on the left block.
- Off with blockers named: `face_k` (Leuctra early march halts; Pydna s1 rout-from-melee `fug_in`), `lat_push_k`
  (Leuctra -13.0 untraced; Pydna s1), `depth_phys_k` (section 12), `rush_k` (as cleft).
- On from S4: `pack_push_k`, `near_level_k`, `klisis_k`, `lat_lean_k`.

## 14. Pydna fug_in fixed; Leuctra traced for three switches

- **Pydna s1 `fug_in` (38ac812):** a measure fault, not a rout geometry. Light infantry (left) 5 in skirmish order
  (open order: 3 m files, 57 x 52 m, 249 men) routed at the map edge with Paelignians 3 (formed, 25 x 25 m) fighting
  inside its box; the check judged it by its box shrunk to 0.7. Now a fugitive in open order is judged as loose
  men are against friends (`loose_room`): a fault only where its box, less the formed enemies' ground in it
  (sampled 5 x 5), is too small for its men. face_k and lat_push_k: Pydna s1 0. It can only lower the count.
- **Leuctra, 4 seeds, the three switches** (fidelity: defaults 81.4, face_k 76.5, lat_push_k 75.3, second front
  pair 78.8). No common cause:
  - face_k: the early dispositions (lc_d2_column 0.97 -> 0.68, lc_d2_spartiates 0.93 -> 0.70). The outer-right mora
    on the march halts and faces about in one tick (front_k's man-by-man about-face) to meet the Sacred Band's
    charge; Plutarch Pel. 23 has Pelopidas fall on the Spartans while they were changing formation. The question
    is how fast a body on the march can form front against a charge, not the halt itself.
  - lat_push_k: the Spartiates break early (window median 5,520 -> 1,980 s) at low loss (0.42 -> 0.23), Cleombrotus
    survives; s1 trace: the inner mora leans on the Spartiates from behind and carries them into contact early.
  - second front pair: the Spartan army breaks earlier (5,640 -> 4,890 s), the Boeotian loss is tiny (ratio 37 -> 93).
  - All three improve k_refused_wing (0.06 -> 0.22-0.57).

## 15. face_k countermarch attempt (not landed)

A foot body on the march facing about more than a right angle countermarches by files (Xen. Lak. Pol. 11.8;
Asclepiodotus 10, exeligmos): each file leader walks back the length of his file, so it re-forms for depth / walk
seconds (~6-10 s for 8-12 ranks), modelled with the re-forming state (form_left: halted, struck at the forming
rate), faced the new way. Leuctra 4 seeds under face_k: 76.5 -> 80.1 with the countermarch (defaults 81.4), but the
micro test then flipped the line back to its march facing each time a countermarch ended: change_front clears the
halt before its eligibility test (a re-forming body is ineligible), and after keeping the halt through the
re-forming one flip is still left at the countermarch's end (the body is Moving again between decide and movement:
source not found), and Leuctra moved to 77.3. Reverted; next: find what sets the act Moving at the end of the
re-forming, then land the countermarch time. The derived time (~6-10 s) is short against the Sacred Band's ~60 s
approach, so it may not by itself give Plutarch's 'caught while changing formation' (Pel. 23); that needs the
Spartan line's extension to the right to be a change of formation in the scenario (Xen. Hell. 6.4.12-13), which it
is not.

## 16. face_k fixed in the micro test; the Spartan extension tried (not landed)

- **The halt released mid-threat (af7b0e6):** a per-phase act trace on face_flank showed decide releasing the halt
  at t 194 because the column, swinging round to the flank, stopped closing for a tick (gap 157 -> 167 m). A halted
  body now keeps its threat while that enemy is no farther off than at the halt plus its charge run (face_gap), and
  a foot body on the march facing about countermarches by files for depth / walk seconds (Lak. Pol. 11.8), holding
  the halt through it. face.rs passes; Leuctra under face_k 76.5 -> 76.8 (defaults 81.4).
- **The Spartan extension as a change of formation:** an order field `ranks` (re-form to a new depth in the same
  formation over its change time) and leuctra.json's 13:05 'open out the right' given ranks 6 (12 deep, Xen. Hell.
  6.4.12, doubled front). Leuctra 4 seeds at defaults 81.4 -> 77.1 (the opened mora holds better: Spartan army
  break 5,640 -> 7,350 s, Cleombrotus survives, Lacedaemonian losses 0.41 -> 0.21); under face_k 78.6. The
  opening-out is sourced (Plut. Pel. 23.1-2), the depth it reached is not (the doubling is an inference from the
  named evolution, Asclepiodotus 10.17-18). Not landed: fitting the depth to the score would be a fudge. What is
  sourced is that Pelopidas struck while they were extending; the formation change's own vulnerability (form_left
  x 1.4) did not outweigh the wider front's extra strikers.
- face_k stays off: its Leuctra cost (-4.6 at 4 seeds) is the early horse halts and the mora's countermarch timing;
  neither has a fix that the sources pin down yet.

## 17. lat_push_k deleted; second_front at Leuctra traced

- **lat_push_k deleted (be95a3e):** restricted to its sources (a friend locked in the press), it moved that front
  body a second time outside the push contest, which lat_lean_k (on) already feeds with the files behind: at
  Leuctra the inner mora carried the Spartiates into contact early (break window 5,520 -> 1,980 s at low loss).
  Unrestricted it shoved friends out of the fight. Two mechanisms for one thing; the one in the contest stays.
- **second_front_k + sf_locked_k at Leuctra s1:** the Theban column faces its rear ranks about from t 460, almost at
  once (turned_rear 1.0 for 1,923 ticks), which halves the column's depth in the push (depth_f x (1 - 0.5
  turned_rear)); Boeotian hoplites 1 and allied hoplites 2/6 turn flank segments later. The early rear threat is
  most likely the Lacedaemonian horse beaten in front of the armies and riding back through (Xen. Hell. 6.4.10-13),
  not an attack on the column's rear. Next: the second front's rear (and flank) threat should be a real, closing
  one, as front_k already rules for a standing body's front (horse at a walk pins only by its fire; closing
  observed, not guessed); then re-smoke.

## 18. second_front at Leuctra: the rear threat is real in the run, and unhistorical

The debug flank-threat lines for the Theban column (s1, second_front_k + sf_locked_k): 396 ticks of a *rear* threat
from Peloponnesian allied hoplites 6, charging the column's rear from t 1,038 and in melee there for most of the
battle (asp Rear, gap 0-6 m), 58 flank ticks from the same allies, 6 from the inner mora's flank charge (t 456,
an attempted envelopment, Plut. Pel. 23.2). With second_front_k the column faces its rear ranks about to meet them,
which is what the mechanism should do, and that halves its push (depth_f x (1 - 0.5 turned_rear)). What is
unhistorical is the allies reaching the column's rear: Xenophon's allies on the left gave way without a fight
once the right was beaten (Hell. 6.4.14) and the Boeotian right was held back (refused). The scenario note says the
allied order was already re-aimed once for this (it used to take them 650 m forward onto the column's flank).
flank_closing 1 does not change it (the allies are closing). Handed off (Leuctra scenario / allied movement).
second_front_k stays off until that is fixed; then re-smoke. Leuctra at defaults on today's main: 77.5 (4 seeds;
was 81.4 earlier today, from other sessions' changes).

## 19. Leuctra: the allies' conduct, and today's drop bisected

- **The allies:** already marked unwilling in leuctra.json (motivation -0.5, Xen. Hell. 6.4.15, Paus. 9.13.9);
  unwilling_k (on) applies it to their charges. `unwilling_stick_k` (C2, off) is the mechanism for exactly this
  ('the allies sent against the refused Boeotian wing turned onto the Theban column's flank'). With it, Leuctra
  s1: rear-threat ticks on the column 396 -> 34. Leuctra 4 seeds 77.5 -> 73.5 (Spartans win 1 of 4): the Spartan army
  breaks earlier (6,420 -> 3,900 s), the Spartan right routs earlier (5,100 -> 3,600 s), Cleombrotus survives, and
  the allies end farther from their keyframe (lc_d4_allies 0.26 -> 0.08). The run's timing had leaned on the allies'
  unhistorical attack on the column. No scenario change needed; the switch is C2's (handoff).
- **Leuctra 81.4 -> 77.5 today, bisected (4 seeds):** before 2b50f88 81.4; the one effective-range law (2b50f88,
  C6) 79.6; graze, prone, foot_pursuit 79.8; **line_face_k + line_charge_k on (ef1352f, C6) 76.0**; elite_rally
  77.5; relief_pass, slot_width 77.5. Handed to C6.

## 20. Depth as behaviour: rear_hold_k (at 0)

Sources give no number for depth's staying power, only a mechanism: unless the rear ranks turned, the front could
not escape (Goldsworthy, 'The Othismos, Myths and Heresies', War in History 4, 1997; du Picq: flight begins in the
rear; Polybius 18.30.4). `rear_hold_k` (at 0): a body whose front band breaks does not rout while its rear band
holds; the existing rear-first dissolution decides when it goes, so a deeper rear holds longer. No new constants.

| 4 seeds | defaults | rear_hold_k | rear_hold_k + depth_phys_k |
|---|---|---|---|
| Leuctra | 77.5 | 76.6 (Spartans win 1) | 71.4 (Spartans win 1) |
| Cannae | 78.5 | 77.6 | 79.6 |

It does not carry Leuctra: there the sources' depth effect is on who gives ground (Xen. Hell. 6.4.14, 'pushed back by
the mass'), which in the engine is the push contest, not the rout. The behavioural reading of the push contest
(the front's willingness to stand or step back, held by the files behind) is the open item; depth_k's log stays as
its stand-in until that has a sourced form. Searched (Goldsworthy 1997; Krentz; Matthew): no quantitative source.

## 21. rear_hold_k and face_k on; the 'routed body held in melee inside a formed enemy' handoff

- **rear_hold_k on (3566152)** and **face_k on (5e0b6b4)**. Smoke 15 x 2 with BSIM_EVAL_INV=1 on 1312d38: inv 0/30
  each; rear_hold_k sum +7.7 (Hastings +8.0, Zama +4.4, Austerlitz +3.2; Thermopylae -3.2, Cannae -2.4), face_k
  sum +15.1 (Zama +6.9, Austerlitz +4.8, Leuctra +4.5, Cynoscephalae +3.0; Thermopylae -3.5); the losses inside
  2-seed noise. rear_hold_k's first smoke exposed a panic (Pharsalus s2: the overlap narrowing step drove a 4-man
  horse remnant to negative size), fixed in 1312d38 with rear_hold_k scoped to close-order foot with a real rear.
- **C5's handoff (switch_debug_movement_report.md 'Left open'):** both repros, Gaugamela s2 (Parthian/Sacian horse
  archers 2 inside Companion ile 4) and Cynoscephalae s1 under keep_dress_k (Aetolian foot 4 inside Right
  phalanx 7), were measured on f727e53, before 38ac812. Both fugitives are in open order (horse archers in
  cav_loose; Aetolian light foot), the case 38ac812 judges by the ground its men leave (a formed enemy fighting
  among loose men stands in their intervals). On today's main: Gaugamela s1-4 fug_in 0, Cynoscephalae s1-2 with
  keep_dress_k 0. No engine change needed; keep_dress_k is unblocked on that count.

## 22. Leuctra's drop bisected (2026-12-11): face_k, and the disordered front that stood a charge

- **Bisect, current main (3c06952), Leuctra 2 seeds:** defaults 70.3; sep_out_k 0 70.7 and return_fix_k 0 70.3
  (S1's -11.8 on 3dce0d8 does not reproduce on today's main); wing_pursuit_k, recall_rear_k, last_line_k 0: 70.3
  (no effect); rear_hold_k 0 72.6; **face_k 0 76.9** (4 seeds: 70.3 vs 76.0, Boeotians win 3/4 vs 4/4).
- **Trace, s1:** without face_k the outer-right mora, marching east to open out the right (13:05 order), is struck
  by the Sacred Band **in the rear** (charge t 418, asp Rear, p_break 0.72) and breaks before contact; the Band
  then rolls up the wing. With face_k the mora halts at t 352 (column 103 m off, closing 0.9 m/s) and wheels to
  front; the Band meets it head-on at t 468 with the mora at cohesion 0.44 (its march), and under nerve_state_k a
  steady front never breaks before contact (p_break 0), whatever its order. The fight becomes an hour's stalemate
  (Spartiates lose 2.5%, the right never routs). face_k is right (a marching body does face a threat closing on
  it, Lak. Pol. 11); what Leuctra leaned on was the unhistorical rear blow. The sources' blow is to a front in
  disorder: Pelopidas struck before Cleombrotus had extended or closed his line, the Spartans 'moving confusedly
  among each other' (Plut. Pel. 23.2); charge_nerve.md 3's verdict: 'allow a pre-contact morale penalty from a
  disordered or flanked defender'.
- **disorder_k (on):** under nerve_state_k the steady front stands only with the men in their ranks: of a steady
  body charged in front, the share out of order (1 - cohesion) breaks with the attacker's share r. A body in good
  order still stands (Hanson); no new constant. Micro test disorder.rs: a hoplite body charged at the run breaks
  before contact 0/8 in order, 0/8 held at cohesion 0.3 without the switch, 6/8 with it.
- **Smoke 15 x 2, BSIM_EVAL_INV=1:** inv 0/30; sum +26.5 (Agincourt +14.4, Pharsalus +10.6, Zama +5.6,
  Thermopylae +3.8, Austerlitz +3.2, Gaugamela +2.7; Hastings -7.9, Cynoscephalae -6.6, Cannae -2.4), Leuctra
  +1.0 (2 seeds; 4 seeds 70.3 -> 66.2: the Spartan right routs more often, close 0.32 -> 0.63, but in s4 the
  Sacred Band, disordered by its own run, breaks to the mora's counter-charge). cargo test passes.
- **Open:** Hastings and Cynoscephalae to trace at 8 seeds (likely formed bodies disordered by movement now
  breaking to charges); at Leuctra the attacker's own run costs it order, so the Band's run is a liability now:
  whether a charge at the run should cost the attacker cohesion before its own impact is the next question.

## 23. disorder_k's two drops traced: Hastings and Cynoscephalae lean on the army rule; chief_wing_k (on)

Traced at seeds 1-2, disorder_k on and off (`BSIM_DEBUG_CHARGE`, `--events`, `BSIM_DEBUG_ARMY=cmd`).

- **The disorder breaks are right in both battles.** Hastings: seed 2 is identical on and off (Harold falls at
  10:31 either way, a separate fault). Seed 1 has one disorder break: Fyrd (eastern shires) 3, which broke ranks to
  pursue at 10:58 and stood off the crest at cohesion ~0.03, breaks before Franco-Flemish infantry 4 at 11:31
  (p_break .34). William of Poitiers has the English who ran down after the flight surrounded and cut down, so
  this is right. After it the run diverges chaotically. Cynoscephalae: most disorder breaks fall on Nicanor's
  left phalanx (the tail), caught in column on the crest, before the elephants (09:22-09:48). Polybius 18.25 and
  Livy 33.9 say the same: the left, not yet formed, broke at the first shock. A few low-probability breaks fall on
  both sides' line bodies (rolls of .01-.03), as the rule allows.
- **What the battles leaned on: the army rule breaks the army while the chief's own division is unbeaten.**
  - Hastings s1: the English army breaks at 12:34 (46% lost or fleeing) with Harold's housecarls at 147/1059
    lost, five hours before he dies. With disorder_k off it broke anyway, at 16:50 (59%), before his death
    (17:38). WP: the English fled only when the king and his brothers were dead.
  - Cynoscephalae s1: the army breaks at 09:48 (42%), when the left's rout passes the threshold, while Philip's
    right is still fighting. Polybius 18.26: Philip judged from his own wing that he had won, and gave up only
    when he saw his men throw down their arms with the Romans on their rear.
- **chief_wing_k (new, on):** under army_rule, the army-break pressure does not build while all of these hold:
  - the chief stands (alive, not fled, not believed dead);
  - the division under his own hand (his command and its leaderless sub-commands) is committed;
  - that division's own lost-or-fleeing share is under the army threshold.

  No new constant. It is the form army_break_report.md's Decisions left as the next step ('only where the chief
  stands with it ... not while his own wing is being destroyed').
- **Smoke 15 x 2, BSIM_EVAL_INV=1, switch on vs off:** inv 0/30, sum +13.6.
  - Battles that moved: Hastings +6.9 (s1 breaks at 16:40, 78%), Agincourt +4.4, Cowpens +1.7, Pydna +0.6.
    The other 11 are identical.
  - Agincourt s1: without the switch the English army broke at 12:28, before the French, while Henry's main
    battle stood. With it the French break first (12:54).
  - Cowpens s2: Tarleton's break comes 12 min later.
  - cargo test passes.
- **Cynoscephalae is unchanged (76.2).** Philip's own division is itself past the threshold at 09:48:
  - mac_right, mac_right_light and mac_merc together have lost about .44 against a threshold of .39;
  - the right phalanx has bodies breaking before Roman charges from 08:52;
  - right_unhurt fails (.18-.28, where the claim is a front barely hurt while intact and downhill).

  The drop comes from the left routing faster, which is correct, and that rout then carries the army past an
  over-bled right. **Open:** why Philip's right phalanx bleeds and breaks while it is pushing downhill
  (Polybius 18.24-25). That is a fight-model question, not a disorder one.
