# Fidelity breakdown

> Archived scoring example. The table below includes points for the declared winner.
> [Current scores](../../../README.md#fidelity) exclude winner labels and limit each run
> by its defining historical outcomes.

## Suite

Mean battle fidelity **78.6** over 15 battles (without the contact and physical aspects: 78.9).

Share of the score carried by checks that never vary with the seed: mean 50% (range 24-61%).

| aspect | mean closeness | | weight (range over battles) | battles | mean points lost |
|---|---|---|---|---|---|
| disposition | 58.8 | `███████████▌········` | 3 | 15 | 7.8 |
| contact | 67.8 | `█████████████▌······` | 3 | 15 | 6.1 |
| physical | 92.8 | `██████████████████▌·` | 2 | 15 | 0.9 |
| objective | 92.0 | `██████████████████··` | 2-3 | 15 | 1.5 |
| event | 94.1 | `██████████████████▌·` | 1-3 | 15 | 0.7 |
| losses | 76.5 | `███████████████·····` | 1-3 | 15 | 2.7 |
| leaders | 75.0 | `██████████████▌·····` | 0.33-2 | 13 | 1.7 |
| position | 79.1 | `███████████████▌····` | 0.17-1 | 4 | 0.7 |
| setup | 97.4 | `███████████████████·` | 0 | 15 | 0.0 |

| battle | fidelity | old score | disposition | contact | physical | objective | event | losses | leaders | position | hard violations / run |
|---|---|---|---|---|---|---|---|---|---|---|---|
| pydna | 88.1 | 85.9 | 72 | 93 | 92 | 100 | 95 | 77 | 100 | 71 | 0 |
| pharsalus | 85.1 | 89.2 | 77 | 63 | 95 | 100 | 95 | 76 | 90 | - | 0 |
| marathon | 84.3 | 82.8 | 77 | 84 | 94 | 100 | 85 | 77 | 25 | - | 0 |
| agincourt | 82.6 | 81.9 | 77 | 76 | 97 | 87 | 98 | 74 | 62 | - | 0 |
| gaugamela | 81.9 | 87.5 | 67 | 58 | 90 | 100 | 93 | 86 | 100 | - | 0 |
| waterloo | 81.6 | 81.1 | 49 | 78 | 90 | 93 | 95 | 93 | 53 | 100 | 0 |
| zama | 80.6 | 81.4 | 47 | 68 | 95 | 98 | 94 | 91 | 97 | - | 0 |
| thermopylae | 80.1 | 78.4 | 61 | 75 | 97 | 93 | 100 | 61 | 53 | - | 0 |
| cannae | 77.8 | 79.5 | 45 | 59 | 97 | 99 | 98 | 73 | 99 | - | 0 |
| austerlitz | 77.5 | 83.3 | 63 | 50 | 90 | 95 | 99 | 81 | - | - | 0 |
| hydaspes | 77.2 | 84.6 | 56 | 39 | 90 | 100 | 97 | 87 | 100 | 84 | 0 |
| cynoscephalae | 77.0 | 74.2 | 53 | 79 | 90 | 83 | 92 | 73 | 97 | 61 | 0 |
| leuctra | 73.2 | 70.9 | 62 | 70 | 91 | 86 | 90 | 57 | 66 | - | 0 |
| cowpens | 69.0 | 66.4 | 30 | 63 | 91 | 91 | 87 | 64 | - | - | 0 |
| hastings | 62.6 | 56.7 | 46 | 64 | 93 | 56 | 94 | 77 | 33 | - | 0 |

Worst checkpoints overall (points of their battle's fidelity):

| pts | battle | aspect | checkpoint | measured |
|---|---|---|---|---|
| 6.2 | hastings | objective | `en_breaks` | at 11:15 (expected 16:00-18:30) |
| 4.3 | thermopylae | leaders | `leonidas_killed` | at 10:48 (expected 09:15-12:00) |
| 3.8 | hastings | contact | `k_long_assault` | engaged 13/241 min of 11:30-15:30 (first contact 09:05) |
| 3.6 | leuctra | leaders | `cleombrotus_falls` | never (expected 13:05-15:00) |
| 3.1 | hastings | leaders | `gyrth_killed` | never (expected 13:00-17:30) |
| 3.0 | cynoscephalae | disposition | `cyn_d1015_tribune` | pos (3297,2890) vs (1950,2400), facing 0 vs 180 |
| 3.0 | hastings | leaders | `harold_killed` | never (expected 15:30-17:45) |
| 2.9 | hydaspes | disposition | `hyd_d0900_ind_inf` | pos (3334,2690) vs (3100,2750) |
| 2.9 | hydaspes | contact | `k_alex_left` | first contact 08:07 (expected 08:50) |
| 2.7 | cynoscephalae | contact | `k_tribune_rear` | first contact 10:57 (expected 10:15) |

## Battles

### Hastings, 14 October 1066 (hastings): fidelity 62.6

Runs: 16. Score without the contact and physical aspects: 56.7. Share of the score from checks that never vary with the seed: 36%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 46.0 | `█████████···········` | 3 | 23 | 10.3 |
| contact | 63.5 | `████████████▌·······` | 3 | 6 | 7.0 |
| physical | 92.7 | `██████████████████▌·` | 2 | 7 | 0.9 |
| objective | 55.8 | `███████████·········` | 3 | 3 | 8.5 |
| event | 93.7 | `██████████████████▌·` | 1.7 (2) | 2 | 0.7 |
| losses | 77.5 | `███████████████·····` | 1 | 6 | 1.4 |
| leaders | 33.2 | `██████▌·············` | 2 | 4 | 8.5 |
| setup | 99.9 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 6.2 | objective | `en_breaks` | 0.13 |  | at 11:15 (expected 16:00-18:30) |
| 3.8 | contact | `k_long_assault` | 0.06 | timing 4.00 | engaged 13/241 min of 11:30-15:30 (first contact 09:05) |
| 3.1 | leaders | `gyrth_killed` | 0.18 |  | never (expected 13:00-17:30) |
| 3.0 | leaders | `harold_killed` | 0.21 |  | never (expected 15:30-17:45) |
| 2.6 | contact | `k_standard` | 0.06 | timing 4.00 | engaged 0/46 min of 16:00-16:45 (first contact 09:51) |
| 2.2 | leaders | `leofwine_killed` | 0.16 |  | never (expected 13:00-17:30) |
| 1.3 | objective | `nm_win` | 0.81 |  | winner nm (expected nm) |
| 0.9 | physical | `phys_facing` | 0.30 | share 1.59 | 15.6% of 5522 (tolerance 10%) |
| 0.9 | objective | `crest_held` | 0.81 |  | held by side index 1 (expected nm) |
| 0.8 | disposition | `disp_en_1200` | 0.27 |  | nothing of the command standing |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| royal | 7.3 | 0.62 | 0.63 | - | - | 4.00 | 0.0 | 82% |
| english | 6.3 | 0.29 | 0.49 | 0.55 | - | 1.25 | 0.0 | 45% |
| gyrth | 4.5 | 0.36 | 0.63 | 0.59 | - | 0.00 | 0.0 | 35% |
| norman | 4.1 | - | 0.09 | 0.44 | - | 4.00 | 0.0 | 25% |
| centre | 3.8 | 1.82 | 0.71 | - | - | 4.00 | 0.0 | 24% |
| leofwine | 3.6 | 0.67 | 0.74 | 0.32 | - | - | 0.0 | 40% |
| franco | 1.5 | 1.11 | 1.51 | - | - | - | 0.0 | 25% |
| breton | 1.2 | 1.24 | 1.61 | - | - | 0.00 | 0.0 | 27% |

### Cowpens, 17 January 1781 (cowpens): fidelity 69.0

Runs: 16. Score without the contact and physical aspects: 66.4. Share of the score from checks that never vary with the seed: 24%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 30.0 | `█████▌··············` | 3 | 8 | 14.0 |
| contact | 63.0 | `████████████▌·······` | 3 | 9 | 7.4 |
| physical | 90.9 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 90.6 | `██████████████████··` | 3 | 3 | 1.9 |
| event | 86.8 | `█████████████████···` | 2 | 3 | 1.8 |
| losses | 64.2 | `████████████▌·······` | 2 | 6 | 4.8 |
| setup | 99.3 | `███████████████████▌` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.3 | disposition | `dp_washington_br_right` | 0.07 |  | nothing of the command standing |
| 2.3 | disposition | `dp_militia_br_left` | 0.09 | pos 3.94 | pos (1336,727) vs (900,920) |
| 2.2 | disposition | `dp_71st_on_right` | 0.11 | facing 4.01, pos 4.61 | pos (892,1876) vs (960,900), facing 180 vs 20 |
| 2.2 | disposition | `dp_brline_on_howard` | 0.12 | facing 0.45, pos 7.49, spread 0.45 | pos (1237,1746) vs (1200,925), facing 11 vs 0, spread 0 deg |
| 1.9 | disposition | `dp_howard_holds_rise` | 0.26 | facing 1.92, front 1.40, pos 3.85, spread 1.89 | pos (1301,905) vs (1185,850), facing 126 vs 180, front 246 vs 300, spread 38 deg |
| 1.8 | contact | `k_dragoons_rifles` | 0.06 | timing 3.99 | no contact in 06:45-08:15 (expected 06:52) |
| 1.7 | disposition | `dp_howard_charges` | 0.34 | facing 4.60, pos 2.78 | pos (1253,1314) vs (1185,880), facing 188 vs 180 |
| 1.3 | contact | `k_dragoons_militia` | 0.29 | timing 1.63 | first contact 07:23 (expected 07:15) |
| 1.3 | losses | `cp_br_captured` | 0.32 |  | 0.223 (band 0.45-0.6) |
| 1.2 | physical | `phys_facing` | 0.14 | share 2.75 | 27.3% of 706 (tolerance 10%) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| howard | 8.0 | 3.32 | 3.26 | 1.40 | - | 1.54 | 0.0 | 50% |
| brline | 5.0 | 4.48 | 0.29 | 0.85 | - | 0.95 | 0.0 | 32% |
| drag_r | 4.4 | - | - | - | - | 2.67 | 0.0 | 107% |
| 71st | 4.4 | 4.61 | 4.01 | - | - | 1.63 | 0.0 | 81% |
| militia | 4.4 | 2.34 | - | - | - | 0.92 | 0.0 | 35% |
| washington | 3.3 | 4.54 | - | - | - | 2.38 | 0.0 | 58% |
| rifles | 1.9 | - | - | - | - | 2.15 | 0.0 | 0% |
| drag_l | 1.8 | - | - | - | - | 3.99 | 0.0 | 21% |

### Leuctra, 371 BC (leuctra): fidelity 73.2

Runs: 16. Score without the contact and physical aspects: 70.9. Share of the score from checks that never vary with the seed: 36%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 61.6 | `████████████········` | 3 | 8 | 7.3 |
| contact | 69.7 | `█████████████▌······` | 3 | 7 | 5.8 |
| physical | 90.6 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 85.8 | `█████████████████···` | 3 | 3 | 2.7 |
| event | 89.6 | `█████████████████▌··` | 1 | 6 | 0.7 |
| losses | 57.0 | `███████████·········` | 2 | 12 | 5.5 |
| leaders | 66.2 | `█████████████·······` | 1.7 (2) | 2 | 3.6 |
| setup | 96.6 | `███████████████████·` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 3.6 | leaders | `cleombrotus_falls` | 0.44 |  | never (expected 13:05-15:00) |
| 2.1 | disposition | `lc_d4_spartans` | 0.13 | pos 3.15 | pos (1612,1695) vs (1614,2400) |
| 1.9 | contact | `k_refused_wing` | 0.44 | timing 0.97 | in contact 2 min of 13:00-16:00 (first at 13:28) |
| 1.5 | contact | `k_column_spartiates` | 0.55 | timing 2.44 | first contact 13:05 (expected 13:15) |
| 1.2 | disposition | `lc_d4_allies` | 0.48 | pos 2.51 | pos (1172,2285) vs (1150,2400) |
| 1.2 | physical | `phys_facing` | 0.11 | share 2.60 | 23.7% of 1588 (tolerance 10%) |
| 1.1 | objective | `spartan_army_breaks` | 0.76 |  | never (expected 13:15-15:00) |
| 1.1 | objective | `boeotian_win` | 0.84 |  | winner spartan (expected boeotian) |
| 1.1 | contact | `k_no_camp_fight` | 0.51 | timing 3.30 | in contact 67 min of 14:30-16:00 (first at 14:29) |
| 0.9 | disposition | `lc_d3_spartans` | 0.63 | facing 1.73, pos 0.54 | pos (1637,1618) vs (1614,1780), facing 334 vs 0 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartan_army | 8.7 | 1.85 | 1.73 | - | - | 1.10 | 0.0 | 50% |
| spartiates | 4.3 | 1.66 | 0.64 | - | - | 1.98 | 0.0 | 67% |
| spartan_allies | 4.1 | 2.51 | - | - | - | 0.97 | 0.0 | 51% |
| theban_column | 3.7 | 0.50 | 1.75 | - | 0.00 | 1.91 | 0.0 | 141% |
| sacred_band | 2.7 | 2.08 | - | - | - | 2.41 | 0.0 | 132% |
| boeotian_right | 1.9 | - | - | - | - | 0.49 | 0.0 | 54% |
| lac_right | 1.3 | 0.70 | - | - | - | 1.51 | 0.0 | 81% |
| boeotian_cav | 0.5 | - | - | - | - | 0.45 | 0.0 | 20% |

### Cynoscephalae, June 197 BC (cynoscephalae): fidelity 77.0

Runs: 16. Score without the contact and physical aspects: 74.2. Share of the score from checks that never vary with the seed: 56%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 53.4 | `██████████▌·········` | 3 | 7 | 8.5 |
| contact | 79.2 | `███████████████▌····` | 3 | 6 | 3.8 |
| physical | 90.2 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 82.9 | `████████████████▌···` | 3 | 2 | 3.1 |
| event | 91.7 | `██████████████████··` | 2 | 6 | 1.0 |
| losses | 72.5 | `██████████████▌·····` | 2 | 8 | 3.3 |
| leaders | 96.9 | `███████████████████·` | 0.67 (2) | 1 | 0.1 |
| position | 60.9 | `████████████········` | 0.83 (1) | 3 | 2.0 |
| setup | 94.1 | `██████████████████▌·` | 0 | 5 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 3.0 | disposition | `cyn_d1015_tribune` | 0.06 | facing 3.04, pos 4.05 | pos (3297,2890) vs (1950,2400), facing 0 vs 180 |
| 2.7 | contact | `k_tribune_rear` | 0.21 | timing 2.30 | first contact 10:57 (expected 10:15) |
| 2.0 | objective | `mac_breaks` | 0.78 |  | at 10:36 (expected 10:30-12:30) |
| 1.7 | disposition | `cyn_d1015_mac_right` | 0.19 | facing 3.76, pos 0.70 | pos (2003,2689) vs (1850,2650), facing 37 vs 180 |
| 1.7 | position | `cyn_philip_on_right_crest` | 0.16 |  | 535 m off (tolerance 150) |
| 1.2 | physical | `phys_facing` | 0.07 | share 2.81 | 28.3% of 8227 (tolerance 10%) |
| 1.1 | objective | `rom_win` | 0.88 |  | winner rom (expected rom) |
| 1.0 | disposition | `cyn_d0930_mac_left` | 0.70 | depth 1.02, facing 0.18, pos 0.28 | pos (3297,2067) vs (3300,2000), facing 169 vs 180, depth 541 vs 400 |
| 0.9 | losses | `cyn_rom_killed` | 0.43 |  | 0.060 (band 0.019-0.032) |
| 0.7 | disposition | `cyn_d0900_mac_right` | 0.65 | facing 1.06, pos 0.75 | pos (1942,2596) vs (1850,2450), facing 152 vs 180 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| tribune | 6.4 | 4.05 | 3.04 | - | - | 2.30 | 0.0 | 37% |
| mac_right | 6.3 | 0.72 | 2.41 | - | - | 0.98 | 0.0 | 115% |
| rom_right | 2.1 | 0.54 | 0.42 | - | - | 0.18 | 0.0 | 42% |
| macedon | 1.8 | - | - | - | - | 0.00 | 0.0 | 77% |
| mac_left | 1.4 | 0.28 | 0.18 | - | 1.02 | 0.26 | 0.0 | 26% |
| rom_left | 1.3 | 0.70 | 0.50 | - | - | 0.32 | 0.0 | 46% |

### Hydaspes, 326 BC (hydaspes): fidelity 77.2

Runs: 16. Score without the contact and physical aspects: 84.6. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 56.5 | `███████████·········` | 3 | 4 | 7.8 |
| contact | 39.3 | `███████▌············` | 3 | 7 | 10.8 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 100.0 | `████████████████████` | 2 | 2 | 0.0 |
| event | 97.4 | `███████████████████·` | 2 | 6 | 0.3 |
| losses | 87.2 | `█████████████████···` | 3 | 6 | 2.3 |
| leaders | 100.0 | `████████████████████` | 1.3 (2) | 2 | 0.0 |
| position | 84.5 | `████████████████▌···` | 0.5 (1) | 2 | 0.5 |
| setup | 93.3 | `██████████████████▌·` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.9 | disposition | `hyd_d0900_ind_inf` | 0.51 | pos 0.90 | pos (3334,2690) vs (3100,2750) |
| 2.9 | contact | `k_alex_left` | 0.09 | timing 2.46 | first contact 08:07 (expected 08:50) |
| 2.2 | contact | `k_phalanx_elephants` | 0.30 | timing 1.62 | engaged 23/61 min of 09:30-10:30 (first contact 08:51) |
| 2.1 | disposition | `hyd_d0845_mac_alex` | 0.65 | pos 0.81 | pos (1596,2616) vs (1400,2350) |
| 2.0 | contact | `k_horsearch` | 0.06 | timing 2.54 | first contact 07:46 (expected 08:40) |
| 1.9 | disposition | `hyd_d0915_mac_coenus` | 0.06 | pos 3.69 | pos (4963,2512) vs (2300,3100) |
| 1.6 | contact | `k_phalanx_waits` | 0.23 | timing 1.50 | in contact 22 min of 07:00-09:00 (first at 08:29) |
| 1.2 | contact | `k_son` | 0.41 | timing 1.33 | first contact 07:03 (expected 07:30) |
| 1.2 | physical | `phys_facing` | 0.06 | share 3.50 | 34.3% of 1658 (tolerance 10%) |
| 1.1 | losses | `hyd_mac_killed` | 0.52 |  | 0.005 (band 0.01-0.07) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_alex | 6.2 | 0.81 | - | - | - | 1.90 | 0.0 | 48% |
| ind_cavl | 6.1 | - | - | - | - | 1.95 | 0.0 | 22% |
| ind_inf | 5.1 | 0.90 | - | - | - | 1.62 | 0.0 | 73% |
| mac_phalanx | 5.0 | 1.52 | 1.84 | - | - | 1.56 | 0.0 | 77% |
| mac_coenus | 2.8 | 3.69 | - | - | - | 0.83 | 0.0 | 105% |
| ind_eleph | 2.2 | - | - | - | - | 1.62 | 0.0 | 0% |
| mac_horsearch | 2.1 | - | - | - | - | 2.54 | 0.0 | 0% |
| ind_army | 1.7 | - | - | - | - | 0.81 | 0.0 | 72% |

### Austerlitz, 2 December 1805 (austerlitz): fidelity 77.5

Runs: 16. Score without the contact and physical aspects: 83.3. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 63.2 | `████████████▌·······` | 3 | 15 | 7.4 |
| contact | 49.9 | `█████████▌··········` | 3 | 9 | 10.0 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 94.7 | `██████████████████▌·` | 3 | 7 | 1.1 |
| event | 98.6 | `███████████████████▌` | 2 | 7 | 0.2 |
| losses | 81.1 | `████████████████····` | 2 | 8 | 2.5 |
| setup | 99.8 | `███████████████████▌` | 0 | 2 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.7 | contact | `k_rguard` | 0.06 | timing 2.59 | first contact 11:42 (expected 13:00) |
| 1.7 | contact | `k_telnitz` | 0.41 | timing 1.37 | first contact 07:32 (expected 08:00) |
| 1.6 | contact | `k_rapp` | 0.16 | timing 2.84 | first contact 12:22 (expected 13:15) |
| 1.4 | contact | `k_sokolnitz` | 0.26 | timing 1.59 | first contact 09:17 (expected 08:30) |
| 1.3 | physical | `phys_facing` | 0.06 | share 2.77 | 28.2% of 8419 (tolerance 10%) |
| 1.2 | disposition | `dp_col4_plateau` | 0.30 | facing 1.46, pos 1.62 | pos (8142,5812) vs (8700,6400), facing 291 vs 262 |
| 1.1 | losses | `austerlitz_fr_captured` | 0.34 |  | 0.025 (band 0.006-0.012) |
| 1.1 | objective | `telnitz_french` | 0.50 |  | held by side index 1 (expected fr) |
| 0.9 | disposition | `dp_rguard_counter` | 0.47 | facing 2.40, pos 1.16 | pos (8352,4965) vs (8000,5500), facing 203 vs 245 |
| 0.9 | disposition | `dp_vandamme_climbing` | 0.47 | facing 0.20, pos 1.21, spread 1.30 | pos (7118,5666) vs (7550,5900), facing 106 vs 112, spread 47 deg |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| vandamme | 5.4 | 0.95 | 0.68 | - | - | 1.45 | 0.0 | 31% |
| rguard_inf | 3.7 | 1.16 | 2.40 | - | - | 2.59 | 0.0 | 102% |
| col1 | 3.4 | 0.47 | 0.22 | - | - | 1.30 | 0.0 | 48% |
| col2 | 3.2 | 0.96 | 0.52 | - | - | 1.37 | 0.0 | 73% |
| col4 | 3.1 | 1.28 | 1.42 | - | - | 0.47 | 0.0 | 51% |
| col3 | 3.0 | - | - | - | - | 1.37 | 0.0 | 62% |
| st_hilaire | 2.9 | 3.11 | 0.66 | - | - | 0.94 | 0.0 | 106% |
| rguard_cav | 2.3 | - | - | - | - | 2.84 | 0.0 | 54% |

### Cannae, 2 August 216 BC (cannae): fidelity 77.8

Runs: 16. Score without the contact and physical aspects: 79.5. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 45.2 | `█████████···········` | 3 | 19 | 10.3 |
| contact | 58.9 | `███████████▌········` | 3 | 10 | 7.7 |
| physical | 97.1 | `███████████████████·` | 2 | 7 | 0.4 |
| objective | 99.2 | `███████████████████▌` | 3 | 3 | 0.2 |
| event | 98.3 | `███████████████████▌` | 1 | 6 | 0.1 |
| losses | 73.0 | `██████████████▌·····` | 2 | 6 | 3.4 |
| leaders | 98.7 | `███████████████████▌` | 2 | 3 | 0.2 |
| setup | 95.7 | `███████████████████·` | 0 | 10 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.2 | contact | `k_hasdrubal_rear` | 0.10 | timing 2.07 | first contact 07:57 (expected 08:30) |
| 1.3 | contact | `k_libyan_e_flank` | 0.19 | timing 2.56 | first contact 07:25 (expected 08:15) |
| 1.3 | contact | `k_inf_first` | 0.46 | timing 1.25 | first contact 07:02 (expected 07:30) |
| 1.3 | contact | `k_libyan_w_flank` | 0.21 | timing 3.20 | first contact 07:10 (expected 08:15) |
| 1.3 | losses | `car_losses` | 0.50 |  | 0.043 (band 0.08-0.17) |
| 1.1 | losses | `car_killed` | 0.36 |  | 0.043 (band 0.11-0.17) |
| 0.9 | disposition | `d0930_rom_inf_l` | 0.06 |  | nothing of the command standing |
| 0.9 | disposition | `d0930_rom_inf_r` | 0.08 |  | nothing of the command standing |
| 0.9 | disposition | `d0930_rom_inf_c` | 0.08 | pos 8.24 | only fugitives: pos (3093,3) vs (2585,2000) |
| 0.8 | contact | `k_hasdrubal_allied` | 0.50 | timing 1.24 | first contact 07:34 (expected 07:55) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_inf_l | 6.4 | 1.63 | 0.58 | - | - | 1.96 | 0.0 | 11% |
| rom_inf_r | 6.2 | 1.26 | 0.59 | - | - | 2.17 | 0.0 | 14% |
| rom_inf_c | 5.2 | 2.08 | 0.12 | - | - | 1.11 | 0.0 | 9% |
| car_cav_l | 4.5 | 1.17 | 1.02 | - | - | 0.96 | 0.0 | 77% |
| car_lib_e | 2.6 | 1.33 | 1.13 | - | - | 2.56 | 0.0 | 11% |
| car_lib_w | 2.6 | 1.38 | 1.15 | - | - | 3.20 | 0.0 | 17% |
| car_centre | 1.7 | 0.66 | 0.07 | - | - | 0.62 | 0.0 | 7% |
| rom_cav_l | 1.6 | 2.56 | - | - | - | 0.81 | 0.0 | 30% |

### Thermopylae, 480 BC (day 3: Leonidas' last stand) (thermopylae): fidelity 80.1

Runs: 16. Score without the contact and physical aspects: 78.4. Share of the score from checks that never vary with the seed: 54%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 61.0 | `████████████········` | 3 | 10 | 7.1 |
| contact | 75.2 | `███████████████·····` | 3 | 8 | 4.5 |
| physical | 97.2 | `███████████████████·` | 2 | 7 | 0.3 |
| objective | 92.6 | `██████████████████▌·` | 3 | 5 | 1.3 |
| event | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| losses | 61.4 | `████████████········` | 1 | 6 | 2.3 |
| leaders | 53.1 | `██████████▌·········` | 1.5 (3) | 1 | 4.3 |
| setup | 99.7 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 4.3 | leaders | `leonidas_killed` | 0.53 |  | at 10:48 (expected 09:15-12:00) |
| 2.1 | contact | `k_hydarnes_rear` | 0.25 | timing 2.22 | first contact 09:44 (expected 10:30) |
| 1.5 | disposition | `th_d4_hydarnes` | 0.18 | pos 2.66 | pos (2465,516) vs (2100,360) |
| 1.4 | contact | `k_hill_shot` | 0.25 | timing 1.89 | engaged 0/41 min of 10:50-11:30 (first contact 09:11) |
| 1.1 | disposition | `th_d4_thespians` | 0.37 |  | nothing of the command standing |
| 1.1 | disposition | `th_d3_hydarnes` | 0.38 | facing 1.47, pos 1.03 | pos (2330,578) vs (2300,380), facing 302 vs 270 |
| 0.9 | disposition | `th_d4_spartans` | 0.52 | pos 0.31 | pos (1907,371) vs (1950,356) |
| 0.8 | losses | `spartans_killed` | 0.35 |  | 0.417 (band 0.9-1) |
| 0.7 | losses | `thespians_killed` | 0.43 |  | 0.440 (band 0.85-1) |
| 0.7 | objective | `kolonos_stand` | 0.78 |  | held by side index 1 (expected greek) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartans | 10.5 | 0.21 | 1.75 | - | - | 1.18 | 0.0 | 67% |
| thespians | 5.9 | 0.78 | 0.17 | - | - | 1.18 | 0.0 | 33% |
| hydarnes | 5.4 | 1.85 | 1.47 | - | - | 0.99 | 0.0 | 5% |
| archers | 1.9 | 1.00 | 0.48 | - | - | 1.89 | 0.0 | 2% |
| wave2 | 0.8 | 0.39 | 0.90 | - | - | 0.29 | 0.0 | 32% |
| phocians | 0.7 | 0.50 | - | - | - | 0.37 | 0.0 | 31% |
| thebans | 0.7 | 0.12 | 1.12 | - | - | 0.00 | 0.0 | 7% |
| wave1 | 0.3 | - | - | - | - | 0.29 | 0.0 | 10% |

### Zama, October 202 BC (zama): fidelity 80.6

Runs: 16. Score without the contact and physical aspects: 81.4. Share of the score from checks that never vary with the seed: 57%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 46.7 | `█████████···········` | 3 | 12 | 10.4 |
| contact | 68.1 | `█████████████▌······` | 3 | 10 | 6.2 |
| physical | 95.2 | `███████████████████·` | 2 | 7 | 0.6 |
| objective | 98.3 | `███████████████████▌` | 3 | 2 | 0.3 |
| event | 94.4 | `██████████████████▌·` | 1 | 6 | 0.4 |
| losses | 91.0 | `██████████████████··` | 2 | 7 | 1.2 |
| leaders | 96.9 | `███████████████████·` | 1.3 (2) | 2 | 0.3 |
| setup | 98.6 | `███████████████████▌` | 0 | 13 | 0.0 |

**Physical invariants violated** (mean per run): overlap 0.2, xcross 0.1.

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.0 | contact | `k_cav_rear` | 0.20 | timing 2.67 | first contact 09:00 (expected 09:30) |
| 1.5 | disposition | `zd0930_rom_cav_l` | 0.06 | pos 5.38 | only fugitives: pos (3636,14) vs (3300,2400) |
| 1.4 | disposition | `zd0930_rom_cav_r` | 0.12 |  | nothing of the command standing |
| 1.4 | contact | `k_cav_away` | 0.13 | timing 3.28 | in contact 48 min of 07:30-09:10 (first at 07:33) |
| 1.4 | disposition | `zd0830_rom_tri_e` | 0.14 | facing 0.25, pos 2.81 | pos (3300,1388) vs (3800,2050), facing 186 vs 180 |
| 1.4 | disposition | `zd0830_rom_tri_w` | 0.15 | facing 0.24, pos 2.76 | pos (2300,1388) vs (1800,2050), facing 174 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_e` | 0.15 | facing 0.20, pos 2.78 | pos (3292,1435) vs (3600,2050), facing 180 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_w` | 0.15 | facing 0.23, pos 2.73 | pos (2300,1438) vs (2000,2050), facing 174 vs 180 |
| 0.9 | contact | `k_vets_clash` | 0.65 | timing 0.56 | first contact 08:52 (expected 08:45) |
| 0.8 | losses | `zm_car_captured` | 0.43 |  | 0.134 (band 0.3-0.5) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| car_vets | 5.6 | 1.13 | 0.77 | - | - | 1.55 | 0.0 | 8% |
| rom_cav_l | 5.3 | 5.38 | 3.67 | - | - | 2.22 | 0.0 | 19% |
| rom_cav_r | 5.2 | 2.15 | 1.43 | - | - | 2.23 | 0.2 | 0% |
| rom_hast | 3.5 | 0.85 | 0.48 | - | - | 0.53 | 0.2 | 27% |
| rom_tri_e | 3.0 | 2.81 | 0.25 | - | - | 0.90 | 0.0 | 7% |
| rom_tri_w | 3.0 | 2.76 | 0.24 | - | - | 0.90 | 0.0 | 0% |
| rom_prin_e | 3.0 | 2.78 | 0.20 | - | - | 0.90 | 0.0 | 7% |
| rom_prin_w | 3.0 | 2.73 | 0.23 | - | - | 0.90 | 0.0 | 2% |

### Waterloo, 18 June 1815 (waterloo): fidelity 81.6

Runs: 16. Score without the contact and physical aspects: 81.1. Share of the score from checks that never vary with the seed: 45%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 48.8 | `█████████▌··········` | 3 | 11 | 9.4 |
| contact | 78.0 | `███████████████▌····` | 3 | 10 | 4.0 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 93.4 | `██████████████████▌·` | 3 | 6 | 1.2 |
| event | 94.6 | `██████████████████▌·` | 2 | 11 | 0.7 |
| losses | 92.7 | `██████████████████▌·` | 2 | 10 | 0.9 |
| leaders | 53.3 | `██████████▌·········` | 0.33 (2) | 1 | 1.0 |
| position | 100.0 | `████████████████████` | 1 (2) | 1 | 0.0 |
| setup | 88.8 | `█████████████████▌··` | 0 | 9 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | disposition | `dp_union_charge` | 0.09 | facing 0.00, pos 3.12 | pos (4900,1770) vs (4800,2700), facing 180 vs 180 |
| 1.6 | disposition | `dp_milhaud_squares` | 0.11 | facing 0.55, pos 3.51 | pos (3812,2472) vs (3450,2050), facing 10 vs 0 |
| 1.4 | contact | `k_counter_charge` | 0.10 | timing 3.40 | no contact in 11:00-21:00 (expected 14:35) |
| 1.3 | disposition | `dp_middleguard_attack` | 0.27 | facing 0.16, pos 3.71 | pos (3746,2776) vs (3550,2100), facing 343 vs 350 |
| 1.2 | physical | `phys_facing` | 0.06 | share 2.83 | 28.0% of 19981 (tolerance 10%) |
| 1.1 | contact | `k_hougoumont_day` | 0.25 | timing 3.56 | engaged 123/301 min of 12:00-17:00 (first contact 11:37) |
| 1.1 | objective | `hougoumont_held` | 0.69 |  | held by side index 0 (expected al) |
| 1.0 | disposition | `dp_household_charge` | 0.44 | facing 1.33, pos 1.37 | pos (4013,2089) vs (4100,2500), facing 162 vs 180 |
| 1.0 | leaders | `picton_killed` | 0.53 |  | at 14:22 (expected 13:30-14:30) |
| 0.9 | disposition | `dp_kellermann_squares` | 0.06 | facing 0.16, pos 4.87 | pos (3339,3212) vs (3450,2100), facing 7 vs 0 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| milhaud | 3.2 | 3.51 | 0.55 | - | - | 1.94 | 0.0 | 37% |
| union | 3.1 | 3.12 | 0.00 | - | - | 1.84 | 0.0 | 46% |
| bulow | 1.7 | 0.50 | 0.97 | - | - | 0.98 | 0.0 | 36% |
| middleguard | 1.6 | 3.71 | 0.16 | - | - | 0.30 | 0.0 | 54% |
| jacquinot | 1.4 | - | - | - | - | 3.40 | 0.0 | 39% |
| youngguard | 1.3 | 1.29 | 0.08 | - | - | 1.14 | 0.0 | 85% |
| foy | 1.2 | - | - | - | - | 1.94 | 0.0 | 63% |
| hougoumont | 1.2 | - | - | - | - | 1.94 | 0.0 | 202% |

### Gaugamela, 1 October 331 BC (gaugamela): fidelity 81.9

Runs: 16. Score without the contact and physical aspects: 87.5. Share of the score from checks that never vary with the seed: 60%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 67.4 | `█████████████·······` | 3 | 7 | 6.5 |
| contact | 57.7 | `███████████▌········` | 3 | 9 | 8.5 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 100.0 | `████████████████████` | 3 | 4 | 0.0 |
| event | 93.3 | `██████████████████▌·` | 2 | 7 | 0.9 |
| losses | 85.8 | `█████████████████···` | 1 | 8 | 0.9 |
| leaders | 100.0 | `████████████████████` | 1 (3) | 1 | 0.0 |
| setup | 98.9 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.7 | disposition | `gau_d0745_mac_comp` | 0.29 | pos 2.70 | pos (4668,2103) vs (3950,1800) |
| 1.9 | contact | `k_second_baggage` | 0.06 | timing 4.00 | no contact in 06:30-12:30 (expected 08:05) |
| 1.8 | disposition | `gau_d0745_per_right` | 0.28 | pos 1.59 | pos (1651,2555) vs (2300,2800) |
| 1.7 | contact | `k_chariots` | 0.14 | timing 1.95 | first contact 06:45 (expected 07:25) |
| 1.3 | physical | `phys_facing` | 0.06 | share 4.04 | 43.5% of 2221 (tolerance 10%) |
| 1.3 | contact | `k_parmenion_pressed` | 0.37 | timing 1.86 | engaged 8/46 min of 07:45-08:30 (first contact 07:13) |
| 1.3 | contact | `k_mazaeus_first` | 0.58 | timing 1.02 | first contact 07:13 (expected 07:35) |
| 1.0 | disposition | `gau_d0830_mac_phalanx` | 0.61 | facing 1.64, pos 0.35 | pos (4207,1627) vs (4100,1750), facing 329 vs 0 |
| 0.9 | contact | `k_wedge_darius` | 0.70 | timing 0.58 | first contact 07:49 (expected 07:45) |
| 0.9 | contact | `k_flank_guard` | 0.57 | timing 1.18 | first contact 06:48 (expected 07:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_comp | 5.3 | 2.70 | - | - | - | 1.26 | 0.0 | 65% |
| per_right | 4.3 | 1.59 | - | - | - | 1.44 | 0.0 | 417% |
| mac_left | 2.8 | 0.50 | - | - | - | 1.44 | 0.0 | 79% |
| mac_phalanx | 2.7 | 0.35 | 1.64 | - | - | 1.05 | 0.0 | 82% |
| per_chariots_l | 2.3 | - | - | - | - | 1.95 | 0.0 | 0% |
| per_left | 2.0 | 0.68 | - | - | - | 0.96 | 0.0 | 136% |
| mac_second | 1.9 | - | - | - | - | 2.00 | 0.0 | 12% |
| per_indian | 1.9 | - | - | - | - | 4.00 | 0.0 | 112% |

### Agincourt, 25 October 1415 (agincourt): fidelity 82.6

Runs: 16. Score without the contact and physical aspects: 81.9. Share of the score from checks that never vary with the seed: 37%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 77.0 | `███████████████·····` | 3 | 9 | 4.4 |
| contact | 75.6 | `███████████████·····` | 3 | 9 | 4.6 |
| physical | 96.8 | `███████████████████·` | 2 | 7 | 0.4 |
| objective | 87.1 | `█████████████████···` | 3 | 2 | 2.4 |
| event | 97.8 | `███████████████████▌` | 2 | 6 | 0.3 |
| losses | 73.8 | `██████████████▌·····` | 2 | 5 | 3.3 |
| leaders | 61.5 | `████████████········` | 0.83 (1) | 3 | 2.0 |
| setup | 99.8 | `███████████████████▌` | 0 | 6 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.5 | objective | `fr_breaks` | 0.84 |  | at 11:34 (expected 11:30-14:30) |
| 1.5 | contact | `k_rear_charge` | 0.11 | timing 4.00 | no contact in 10:30-15:00 (expected 12:30) |
| 1.5 | contact | `k_archers_melee` | 0.15 | timing 1.95 | first contact 10:56 (expected 11:35) |
| 1.3 | leaders | `dalbret_killed` | 0.38 |  | at 11:00 (expected 11:10-13:30) |
| 1.2 | losses | `fr_killed_total` | 0.43 |  | 0.159 (band 0.3-0.5) |
| 1.1 | disposition | `disp_main_1145` | 0.39 | facing 5.95, pos 4.08 | pos (941,1102) vs (1000,1140), facing 358 vs 180 |
| 1.0 | contact | `k_van_ma_first` | 0.63 | timing 0.93 | first contact 10:56 (expected 11:10) |
| 0.9 | objective | `en_win` | 0.91 |  | winner en (expected en) |
| 0.9 | disposition | `disp_en_1115` | 0.68 | facing 0.16, front 0.20, pos 0.09, spread 1.13 | pos (997,1202) vs (1000,1200), facing 2 vs 0, front 664 vs 680, spread 17 deg |
| 0.8 | losses | `fr_captured_total` | 0.61 |  | 0.034 (band 0.05-0.17) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| vanguard | 3.2 | 0.19 | 0.17 | 0.58 | - | 1.01 | 0.0 | 17% |
| english | 3.2 | 1.34 | 0.45 | 0.17 | - | 1.45 | 0.0 | 17% |
| main | 2.7 | 4.08 | 5.95 | - | - | 1.14 | 0.0 | 45% |
| eng_arch_w | 2.0 | 0.12 | 0.00 | - | - | 0.73 | 0.0 | 10% |
| eng_ma_r | 1.9 | - | - | - | - | 0.71 | 0.0 | 18% |
| eng_arch_e | 1.8 | 0.12 | 0.00 | - | - | 0.73 | 0.0 | 11% |
| eng_wedge_e | 1.7 | - | - | - | - | 0.73 | 0.0 | 20% |
| eng_wedge_w | 1.7 | - | - | - | - | 0.73 | 0.0 | 28% |

### Marathon, 490 BC (marathon): fidelity 84.3

Runs: 16. Score without the contact and physical aspects: 82.8. Share of the score from checks that never vary with the seed: 60%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 76.6 | `███████████████·····` | 3 | 10 | 4.3 |
| contact | 83.6 | `████████████████▌···` | 3 | 7 | 3.0 |
| physical | 93.6 | `██████████████████▌·` | 2 | 7 | 0.8 |
| objective | 99.6 | `███████████████████▌` | 3 | 3 | 0.1 |
| event | 85.0 | `█████████████████···` | 2 | 5 | 1.8 |
| losses | 77.2 | `███████████████·····` | 3 | 6 | 4.2 |
| leaders | 25.0 | `█████···············` | 0.33 (2) | 1 | 1.5 |
| setup | 99.4 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.3 | losses | `mar_pers_killed` | 0.38 |  | 0.101 (band 0.22-0.3) |
| 1.8 | event | `centre_broken` | 0.25 |  | never (expected 07:20-08:30) |
| 1.6 | disposition | `mar_d3_right` | 0.13 | facing 2.51, pos 1.34 | pos (1860,788) vs (1600,1000), facing 2 vs 250 |
| 1.5 | leaders | `callimachus` | 0.25 |  | never (expected 07:25-09:30) |
| 1.3 | disposition | `mar_d3_left` | 0.27 | facing 2.35, pos 0.90 | pos (1028,785) vs (1130,1000), facing 2 vs 110 |
| 1.3 | contact | `k_pursuit_sea` | 0.44 | timing 1.41 | engaged 10/36 min of 08:40-09:15 (first contact 07:17) |
| 1.2 | contact | `k_wings_let_go` | 0.50 | timing 1.08 | in contact 13 min of 08:00-08:25 (first at 07:59) |
| 1.1 | losses | `mar_greek_killed` | 0.55 |  | 0.006 (band 0.012-0.03) |
| 0.8 | physical | `phys_facing` | 0.39 | share 1.60 | 14.7% of 498 (tolerance 10%) |
| 0.6 | disposition | `mar_d4_sea` | 0.65 | pos 0.90 | pos (2441,1022) vs (2550,950) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| athens_right | 4.5 | 0.48 | 1.39 | - | - | 0.50 | 0.0 | 48% |
| athens_centre | 2.1 | - | - | - | - | 0.19 | 0.0 | 81% |
| greek_army | 2.0 | 0.53 | 0.05 | 0.19 | - | 1.41 | 0.0 | 45% |
| athens_left | 1.6 | 0.49 | 2.35 | - | - | 0.21 | 0.0 | 39% |
| persian_army | 1.4 | 0.03 | 0.14 | 0.23 | - | 1.41 | 0.0 | 24% |
| persian_e | 1.2 | - | - | - | - | 0.67 | 0.0 | 13% |
| persian_centre | 1.0 | 1.19 | 0.05 | - | - | 0.18 | 0.0 | 39% |
| plataeans | 0.2 | 0.05 | 0.24 | - | - | 0.21 | 0.0 | 29% |

### Pharsalus, 9 August 48 BC (pharsalus): fidelity 85.1

Runs: 16. Score without the contact and physical aspects: 89.2. Share of the score from checks that never vary with the seed: 60%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 76.8 | `███████████████·····` | 3 | 11 | 4.4 |
| contact | 63.0 | `████████████▌·······` | 3 | 8 | 6.9 |
| physical | 95.4 | `███████████████████·` | 2 | 7 | 0.6 |
| objective | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| event | 95.0 | `███████████████████·` | 3 | 9 | 0.9 |
| losses | 75.7 | `███████████████·····` | 1 | 5 | 1.5 |
| leaders | 90.2 | `██████████████████··` | 1 | 5 | 0.6 |
| setup | 99.9 | `███████████████████▌` | 0 | 9 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.1 | contact | `k_fourth_left_rear` | 0.28 | timing 3.19 | no contact in 07:00-13:00 (expected 08:00) |
| 1.9 | contact | `k_fourth_horse` | 0.37 | timing 1.54 | first contact 07:17 (expected 07:40) |
| 1.5 | disposition | `ph0930_pom_c2` | 0.12 |  | nothing of the command standing |
| 1.4 | disposition | `ph0800_cae_fourth` | 0.16 | facing 3.13, pos 1.69 | pos (2681,1879) vs (2350,1700), facing 19 vs 210 |
| 0.9 | contact | `k_lines_first` | 0.69 | timing 0.86 | first contact 07:07 (expected 07:20) |
| 0.7 | contact | `k_third_in` | 0.63 | timing 1.37 | first contact 07:57 (expected 08:05) |
| 0.7 | contact | `k_fourth_light` | 0.63 | timing 1.31 | first contact 08:06 (expected 07:50) |
| 0.6 | losses | `pom_captured` | 0.12 |  | 1925.560 (band 20000-26000) |
| 0.6 | leaders | `domitius_killed` | 0.25 |  | never (expected start-end) |
| 0.6 | physical | `phys_facing` | 0.56 | share 1.11 | 11.2% of 14453 (tolerance 10%) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| cae_fourth | 6.6 | 1.69 | 3.13 | - | - | 2.01 | 0.0 | 72% |
| pom_l1 | 3.9 | 0.05 | 0.06 | - | - | 1.36 | 0.0 | 22% |
| pom_cav | 2.6 | 0.31 | - | - | - | 1.14 | 0.0 | 54% |
| pom_l2 | 2.1 | - | - | - | - | 3.19 | 0.0 | 12% |
| pom_c1 | 1.8 | 0.06 | 0.08 | - | - | 0.74 | 0.0 | 32% |
| pom_r1 | 1.7 | 0.08 | 0.28 | - | - | 0.74 | 0.0 | 47% |
| pom_c2 | 1.5 | - | - | - | - | - | 0.0 | 6% |
| cae_third | 1.3 | 0.46 | 0.22 | - | - | 0.75 | 0.0 | 28% |

### Pydna, 22 June 168 BC (pydna): fidelity 88.1

Runs: 16. Score without the contact and physical aspects: 85.9. Share of the score from checks that never vary with the seed: 61%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 72.0 | `██████████████······` | 3 | 8 | 5.5 |
| contact | 93.0 | `██████████████████▌·` | 3 | 7 | 1.4 |
| physical | 92.2 | `██████████████████··` | 2 | 7 | 1.0 |
| objective | 100.0 | `████████████████████` | 3 | 2 | 0.0 |
| event | 95.0 | `███████████████████·` | 1.7 (2) | 2 | 0.5 |
| losses | 76.7 | `███████████████·····` | 2 | 11 | 3.1 |
| leaders | 100.0 | `████████████████████` | 0.33 (2) | 1 | 0.0 |
| position | 70.8 | `██████████████······` | 0.17 (1) | 1 | 0.3 |
| setup | 97.3 | `███████████████████·` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | disposition | `pd1610_leg1` | 0.32 | facing 0.27, pos 2.11 | pos (2130,2891) vs (1786,2650), facing 4 vs 0 |
| 1.6 | disposition | `pd1610_leg2` | 0.36 | facing 0.18, pos 2.04 | pos (2570,2905) vs (2254,2650), facing 4 vs 0 |
| 1.4 | disposition | `pd1600_rom_pael` | 0.45 | pos 1.27 | pos (3247,2700) vs (3300,2950) |
| 1.0 | physical | `phys_facing` | 0.26 | share 1.56 | 13.8% of 8714 (tolerance 10%) |
| 1.0 | contact | `k_river` | 0.56 | timing 1.07 | first contact 15:11 (expected 14:50) |
| 0.8 | losses | `pyd_rom_killed` | 0.32 |  | 0.036 (band 0.002-0.005) |
| 0.5 | event | `cav_never` | 0.88 |  | never (expected not in start-end) |
| 0.5 | losses | `pyd_agema_killed` | 0.60 |  | 0.469 (band 0.8-1) |
| 0.5 | losses | `pael_hurt` | 0.24 |  | 0.012 (band 0.06-) |
| 0.4 | losses | `pyd_mac_killed` | 0.66 |  | 0.383 (band 0.55-0.85) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_pael | 2.2 | 1.27 | - | - | - | 0.03 | 0.0 | 16% |
| leg1 | 2.0 | 2.11 | 0.27 | - | - | 0.22 | 0.0 | 21% |
| leg2 | 1.9 | 2.04 | 0.18 | - | - | 0.22 | 0.0 | 23% |
| mac_thracians | 1.0 | - | - | - | - | 1.07 | 0.0 | 0% |
| rom_guard | 1.0 | - | - | - | - | 1.07 | 0.0 | 26% |
| mac_pc | 0.8 | 0.53 | 0.01 | - | - | 0.24 | 0.0 | 83% |
| mac_agema | 0.8 | 0.44 | 0.18 | - | - | 0.02 | 0.0 | 110% |
| mac_pl | 0.6 | 0.44 | 0.06 | - | - | 0.22 | 0.0 | 78% |

