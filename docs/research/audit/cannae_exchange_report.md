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
