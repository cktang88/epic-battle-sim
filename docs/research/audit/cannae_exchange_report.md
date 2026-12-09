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
