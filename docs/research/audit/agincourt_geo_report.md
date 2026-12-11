# Agincourt drop under `router_geo_k` 1 (83.0 -> 72.2, 4 seeds; 01c8a67)

## Question

`router_geo_k` 1 (fugitives disorder a friend by the share of its ground they stand on) cost Agincourt about 10
points. Why, and is the old score or the new one right?

## Setup

Base 01c8a67 (router_geo_k 1, cmarch_room_k 1). Agincourt eval, `--seed0` per seed, `BSIM_DEBUG_ROUTPASS`,
`BSIM_DEBUG_MV`.

## Findings

1. **Who wins.** At 8 seeds the English win 6/8 under geo 0 (82.3) and 3/8 under geo 1 (75.7). The lost points are
   the outcome checks: en_win, fr_breaks, ratio, en_losses (p50 English loss 21% -> 64% at 4 seeds), and
   disp_en_1230. Seed 3: under geo 0 the French army breaks at 11:53; under geo 1 it holds, and the English break
   at 12:07.
2. **Which side.** A diagnostic run kept the old lane share on one side only (8 seeds). Old share on the English
   and geo on the French gave 75.3 (English 3/8). Old share on the French and geo on the English gave 84.3 (English
   7/8). So the whole effect is the disorder French fugitives put into the following French battles.
3. **How much.** Seed 3: the cohesion the French formed bodies lost to fugitive overlaps over the battle was 5.3
   units under the old share and 0.9 under geo 1.
4. **The geometry.** The fugitive van bodies do not pass into the main battle. clear_step's `solid` rule stops a
   close-order fugitive at a formed, fighting, close-order friend. Example: Vanguard (Constable's battle) 4, step 0
   and `byfr` from 11:20 to 11:35, its box 1-2 m into a corner of Main battle (Alencon) 4. The geo share charges
   that corner (0.005-0.02), and the old lane share charged 0.07-0.15 for it. The old share also gave 0.9 where the
   main battle had walked deep into standing fugitives at an angle; the area share there was 0.37-0.57.
5. **Which is right.** The area share is right about the ground the fugitives stand on (circ_hastings_report.md
   pass 5 found the old share 5-20x too big, and the French were "held to defeat partly" by it). What level 1 does
   not count is the passage itself. The French main battle came up into the press of the beaten van, and "the
   living fell on top of the dead" (Gesta, via Curry p.37 [S]). Monstrelet [V] describes the press as so thick that
   only the front rank could raise their arms. A body walking into its own fugitives breaks up every file it
   enters, not only those still under the fugitives at the end of a tick. `router_geo_k` 2 already charged the
   ground newly entered each tick, but by the router's own velocity, so a standing fugitive that a friend walked
   into cost nothing. That was the bug.

## Fix

`router_geo_k` 2 now sweeps the router's motion relative to the friend, `(r.vel - o.vel) * dt`
(movement.rs `separate`), and level 2 is now the default. I also tried a separate switch that let fugitives
break into a formed friend (dropping `solid` for them): it was within noise (73.4 alone, 80.5 with level 2
relative, against 79.8), so I left it out.

## Numbers

| | Agincourt 8 seeds | English wins | Hastings 8 seeds |
|---|---|---|---|
| geo 0 | 82.3 | 6/8 | |
| geo 1 (before) | 75.7 | 3/8 | 68.2 |
| geo 2, router-only sweep | 78.5 | 5/8 | |
| **geo 2, relative sweep (after)** | **79.8** | **6/8** | 68.5 |

Smoke, 15 x seeds 1-2, BSIM_EVAL_INV=1: inv 0 in both configs. Mean 77.02 -> 77.44.

| | agin | aust | cann | cowp | cyno | gaug | hast | hyda | leuc | mara | phar | pydn | ther | wate | zama |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| geo 1 | 77.7 | 69.8 | 76.8 | 78.1 | 77.5 | 83.4 | 71.1 | 69.7 | 68.6 | 84.6 | 83.0 | 81.8 | 86.5 | 77.4 | 69.2 |
| geo 2 rel | 80.5 | 75.9 | 75.6 | 78.7 | 79.8 | 83.6 | 61.2 | 73.1 | 74.0 | 83.9 | 81.4 | 81.6 | 85.2 | 78.2 | 68.8 |

Hastings -9.9 at 2 seeds is noise: at 8 seeds it is 68.2 -> 68.5.

## Open

- Close-order fugitives held at a friend's face for up to 15 min (`solid`, flee_round finds no way round). No
  source says they stand still there. Whether they should break into the files (Xen. Hell. 6.4.13; Monstrelet on
  the horses of the wings) is still open. That variant was within noise here.
- Austerlitz +6.0 and Leuctra +5.3 at 2 seeds are not traced (they move in the right direction; check at 8 seeds).
