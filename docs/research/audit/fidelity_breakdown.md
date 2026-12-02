# Fidelity breakdown

## Suite

Mean battle fidelity **78.3** over 15 battles (without the contact and physical aspects: 78.8).

Share of the score carried by checks that never vary with the seed: mean 41% (range 18-55%).

| aspect | mean closeness | | weight (range over battles) | battles | mean points lost |
|---|---|---|---|---|---|
| disposition | 57.9 | `███████████▌········` | 3 | 15 | 8.0 |
| contact | 66.6 | `█████████████·······` | 3 | 15 | 6.4 |
| physical | 92.9 | `██████████████████▌·` | 2 | 15 | 0.9 |
| objective | 91.9 | `██████████████████··` | 2-3 | 15 | 1.5 |
| event | 93.6 | `██████████████████▌·` | 1-3 | 15 | 0.7 |
| losses | 78.1 | `███████████████▌····` | 1-3 | 15 | 2.5 |
| leaders | 72.7 | `██████████████▌·····` | 0.33-2 | 13 | 1.8 |
| position | 76.4 | `███████████████·····` | 0.17-1 | 4 | 0.8 |
| setup | 97.7 | `███████████████████▌` | 0 | 15 | 0.0 |

| battle | fidelity | old score | disposition | contact | physical | objective | event | losses | leaders | position | hard violations / run |
|---|---|---|---|---|---|---|---|---|---|---|---|
| pydna | 88.6 | 85.9 | 72 | 95 | 93 | 100 | 95 | 77 | 100 | 69 | 0 |
| agincourt | 86.4 | 87.1 | 85 | 77 | 97 | 92 | 99 | 79 | 68 | - | 0 |
| marathon | 85.8 | 84.6 | 74 | 85 | 95 | 100 | 85 | 87 | 25 | - | 0 |
| pharsalus | 85.4 | 89.5 | 77 | 63 | 96 | 100 | 95 | 79 | 91 | - | 0 |
| zama | 81.3 | 81.3 | 46 | 71 | 97 | 100 | 92 | 88 | 100 | - | 0 |
| gaugamela | 80.6 | 86.7 | 67 | 54 | 90 | 100 | 92 | 85 | 97 | - | 0 |
| waterloo | 78.8 | 81.0 | 55 | 63 | 90 | 91 | 96 | 91 | 24 | 100 | 0 |
| cannae | 78.3 | 80.1 | 47 | 59 | 97 | 100 | 97 | 74 | 98 | - | 0 |
| thermopylae | 77.1 | 76.0 | 49 | 68 | 97 | 92 | 100 | 65 | 58 | - | 0 |
| cynoscephalae | 76.8 | 73.7 | 55 | 80 | 90 | 80 | 91 | 74 | 94 | 61 | 0 |
| hydaspes | 76.6 | 83.6 | 51 | 40 | 90 | 100 | 98 | 90 | 100 | 76 | 0 |
| austerlitz | 74.8 | 79.9 | 55 | 48 | 90 | 94 | 98 | 77 | - | - | 0 |
| leuctra | 70.2 | 65.6 | 62 | 73 | 91 | 75 | 80 | 58 | 55 | - | 0 |
| cowpens | 69.5 | 68.0 | 34 | 60 | 91 | 92 | 91 | 61 | - | - | 0 |
| hastings | 64.0 | 59.2 | 40 | 64 | 90 | 63 | 97 | 86 | 36 | - | 0 |

Worst checkpoints overall (points of their battle's fidelity):

| pts | battle | aspect | checkpoint | measured |
|---|---|---|---|---|
| 6.6 | hastings | objective | `en_breaks` | at 11:14 (expected 16:00-18:30) |
| 4.5 | leuctra | leaders | `cleombrotus_falls` | never (expected 13:05-15:00) |
| 3.8 | hastings | contact | `k_long_assault` | engaged 5/241 min of 11:30-15:30 (first contact 09:05) |
| 3.8 | thermopylae | leaders | `leonidas_killed` | never (expected 09:15-12:00) |
| 3.2 | hastings | leaders | `harold_killed` | never (expected 15:30-17:45) |
| 3.0 | cynoscephalae | disposition | `cyn_d1015_tribune` | pos (3147,2769) vs (1950,2400), facing 300 vs 180 |
| 2.8 | hydaspes | disposition | `hyd_d0900_ind_inf` | pos (3579,2690) vs (3100,2750) |
| 2.8 | hydaspes | contact | `k_alex_left` | first contact 08:07 (expected 08:50) |
| 2.7 | hastings | leaders | `gyrth_killed` | never (expected 13:00-17:30) |
| 2.7 | gaugamela | disposition | `gau_d0745_mac_comp` | pos (4632,1520) vs (3950,1800) |

## Battles

### Hastings, 14 October 1066 (hastings): fidelity 64.0

Runs: 16. Score without the contact and physical aspects: 59.2. Share of the score from checks that never vary with the seed: 30%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 40.5 | `████████············` | 3 | 23 | 11.4 |
| contact | 63.6 | `████████████▌·······` | 3 | 6 | 7.0 |
| physical | 90.2 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 63.3 | `████████████▌·······` | 3 | 3 | 7.0 |
| event | 96.8 | `███████████████████·` | 1.7 (2) | 2 | 0.3 |
| losses | 85.8 | `█████████████████···` | 1 | 6 | 0.9 |
| leaders | 36.4 | `███████·············` | 2 | 4 | 8.1 |
| setup | 99.9 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 6.6 | objective | `en_breaks` | 0.07 |  | at 11:14 (expected 16:00-18:30) |
| 3.8 | contact | `k_long_assault` | 0.06 | timing 3.93 | engaged 5/241 min of 11:30-15:30 (first contact 09:05) |
| 3.2 | leaders | `harold_killed` | 0.16 |  | never (expected 15:30-17:45) |
| 2.7 | leaders | `gyrth_killed` | 0.28 |  | never (expected 13:00-17:30) |
| 2.6 | contact | `k_standard` | 0.06 | timing 4.00 | engaged 0/46 min of 16:00-16:45 (first contact 09:51) |
| 2.1 | leaders | `leofwine_killed` | 0.19 |  | at 11:26 (expected 13:00-17:30) |
| 1.2 | physical | `phys_facing` | 0.07 | share 2.51 | 27.4% of 7308 (tolerance 10%) |
| 1.1 | disposition | `disp_en_1530` | 0.08 | facing 4.10, front 2.93, pos 8.55, spread 3.51 | pos (1757,0) vs (1000,495), facing 57 vs 180, front 40 vs 650, spread 141 deg |
| 1.0 | disposition | `disp_royal_1615` | 0.12 | facing 2.91, pos 4.54, spread 2.83 | pos (1757,0) vs (1001,500), facing 64 vs 180, spread 142 deg |
| 0.9 | disposition | `disp_en_1200` | 0.22 |  | nothing of the command standing |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| royal | 8.0 | 1.37 | 2.29 | - | - | 4.00 | 0.0 | 106% |
| english | 6.7 | 2.00 | 2.13 | 1.05 | - | 1.24 | 0.0 | 76% |
| gyrth | 4.5 | 0.54 | 2.07 | 0.31 | - | 0.00 | 0.0 | 77% |
| norman | 4.0 | - | 0.15 | 0.54 | - | 3.93 | 0.0 | 38% |
| leofwine | 3.7 | 0.28 | 1.00 | 0.39 | - | - | 0.0 | 81% |
| centre | 3.5 | 1.47 | 1.26 | - | - | 4.00 | 0.0 | 42% |
| franco | 1.6 | 1.76 | 2.51 | - | - | - | 0.0 | 32% |
| breton | 1.0 | 1.48 | 0.69 | - | - | 0.00 | 0.0 | 38% |

### Cowpens, 17 January 1781 (cowpens): fidelity 69.5

Runs: 16. Score without the contact and physical aspects: 68.0. Share of the score from checks that never vary with the seed: 18%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 33.9 | `██████▌·············` | 3 | 8 | 13.2 |
| contact | 60.2 | `████████████········` | 3 | 9 | 8.0 |
| physical | 90.5 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 91.8 | `██████████████████··` | 3 | 3 | 1.6 |
| event | 90.9 | `██████████████████··` | 2 | 3 | 1.2 |
| losses | 60.7 | `████████████········` | 2 | 6 | 5.2 |
| setup | 99.3 | `███████████████████▌` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.3 | disposition | `dp_washington_br_right` | 0.06 |  | nothing of the command standing |
| 2.3 | disposition | `dp_brline_on_howard` | 0.07 | facing 2.49, pos 12.54, spread 0.26 | pos (1078,1810) vs (1200,925), facing 357 vs 0, spread 5 deg |
| 2.2 | disposition | `dp_71st_on_right` | 0.14 | facing 3.19, pos 4.68 | pos (1195,325) vs (960,900), facing 74 vs 20 |
| 2.1 | disposition | `dp_militia_br_left` | 0.17 | pos 3.35 | pos (1228,825) vs (900,920) |
| 1.8 | contact | `k_dragoons_rifles` | 0.06 | timing 3.97 | no contact in 06:45-08:15 (expected 06:52) |
| 1.4 | losses | `cp_br_captured` | 0.24 |  | 0.108 (band 0.45-0.6) |
| 1.4 | contact | `k_line_howard` | 0.25 | timing 2.01 | engaged 0/18 min of 07:25-07:42 (first contact 07:06) |
| 1.4 | disposition | `dp_howard_holds_rise` | 0.45 | facing 0.73, front 0.54, pos 1.74, spread 1.58 | pos (1168,867) vs (1185,850), facing 178 vs 180, front 259 vs 300, spread 42 deg |
| 1.4 | contact | `k_71st_right` | 0.29 | timing 2.17 | first contact 08:01 (expected 07:42) |
| 1.3 | disposition | `dp_howard_charges` | 0.49 | facing 1.59, pos 2.79 | pos (1150,741) vs (1185,880), facing 180 vs 180 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| howard | 7.3 | 2.27 | 1.16 | 0.54 | - | 2.09 | 0.0 | 43% |
| brline | 5.9 | 7.09 | 1.18 | 0.85 | - | 1.11 | 0.0 | 34% |
| 71st | 4.7 | 4.68 | 3.19 | - | - | 2.12 | 0.0 | 84% |
| drag_r | 4.4 | - | - | - | - | 2.65 | 0.0 | 38% |
| militia | 4.1 | 2.08 | - | - | - | 1.44 | 0.0 | 27% |
| washington | 3.1 | 4.03 | - | - | - | 1.22 | 0.0 | 73% |
| rifles | 1.8 | - | - | - | - | 2.10 | 0.0 | 0% |
| drag_l | 1.8 | - | - | - | - | 3.97 | 0.0 | 39% |

### Leuctra, 371 BC (leuctra): fidelity 70.2

Runs: 16. Score without the contact and physical aspects: 65.6. Share of the score from checks that never vary with the seed: 21%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 62.1 | `████████████········` | 3 | 8 | 7.3 |
| contact | 72.9 | `██████████████▌·····` | 3 | 7 | 5.2 |
| physical | 90.9 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 74.9 | `██████████████▌·····` | 3 | 3 | 4.8 |
| event | 80.2 | `████████████████····` | 1 | 6 | 1.3 |
| losses | 58.1 | `███████████▌········` | 2 | 12 | 5.4 |
| leaders | 55.3 | `███████████·········` | 1.7 (2) | 2 | 4.8 |
| setup | 94.9 | `██████████████████▌·` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 4.5 | leaders | `cleombrotus_falls` | 0.30 |  | never (expected 13:05-15:00) |
| 2.6 | objective | `spartan_army_breaks` | 0.47 |  | never (expected 13:15-15:00) |
| 2.1 | disposition | `lc_d4_spartans` | 0.12 | pos 2.87 | pos (1615,1611) vs (1614,2400) |
| 1.6 | contact | `k_column_spartiates` | 0.53 | timing 1.44 | first contact 13:06 (expected 13:15) |
| 1.4 | disposition | `lc_d3_spartans` | 0.44 | facing 1.87, pos 0.70 | pos (1633,1911) vs (1614,1780), facing 330 vs 0 |
| 1.3 | objective | `boeotian_win` | 0.81 |  | winner boeotian (expected boeotian) |
| 1.3 | contact | `k_no_camp_fight` | 0.41 | timing 2.36 | in contact 91 min of 14:30-16:00 (first at 14:29) |
| 1.3 | contact | `k_refused_wing` | 0.62 | timing 1.01 | in contact 0 min of 13:00-16:00 (first at -) |
| 1.2 | physical | `phys_facing` | 0.13 | share 2.27 | 20.1% of 688 (tolerance 10%) |
| 0.9 | objective | `boeotian_army_holds` | 0.88 |  | never (expected not in start-end) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartan_army | 10.9 | 1.78 | 1.87 | - | - | 0.79 | 0.0 | 31% |
| spartiates | 5.1 | 0.44 | 1.51 | - | - | 1.17 | 0.0 | 27% |
| theban_column | 4.0 | 0.48 | 0.81 | - | 0.00 | 1.27 | 0.0 | 120% |
| sacred_band | 2.6 | 0.72 | - | - | - | 1.62 | 0.0 | 100% |
| spartan_allies | 2.6 | 1.51 | - | - | - | 1.01 | 0.0 | 58% |
| boeotian_right | 1.4 | - | - | - | - | 0.51 | 0.0 | 51% |
| lac_right | 1.3 | 0.95 | - | - | - | 0.89 | 0.0 | 46% |
| boeotian_cav | 0.3 | - | - | - | - | 0.45 | 0.0 | 24% |

### Austerlitz, 2 December 1805 (austerlitz): fidelity 74.8

Runs: 16. Score without the contact and physical aspects: 79.9. Share of the score from checks that never vary with the seed: 46%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 55.1 | `███████████·········` | 3 | 15 | 9.0 |
| contact | 47.8 | `█████████▌··········` | 3 | 9 | 10.4 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 94.4 | `██████████████████▌·` | 3 | 7 | 1.1 |
| event | 98.0 | `███████████████████▌` | 2 | 7 | 0.3 |
| losses | 77.0 | `███████████████·····` | 2 | 8 | 3.1 |
| setup | 99.8 | `███████████████████▌` | 0 | 2 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.7 | contact | `k_rguard` | 0.07 | timing 2.49 | first contact 11:42 (expected 13:00) |
| 1.6 | contact | `k_telnitz` | 0.43 | timing 1.30 | first contact 07:33 (expected 08:00) |
| 1.5 | contact | `k_rapp` | 0.24 | timing 2.45 | first contact 14:12 (expected 13:15) |
| 1.4 | contact | `k_sokolnitz` | 0.24 | timing 1.69 | first contact 09:21 (expected 08:30) |
| 1.3 | contact | `k_friant` | 0.30 | timing 1.66 | first contact 09:05 (expected 10:00) |
| 1.3 | physical | `phys_facing` | 0.06 | share 3.15 | 29.8% of 12308 (tolerance 10%) |
| 1.3 | losses | `austerlitz_fr_captured` | 0.24 |  | 0.058 (band 0.006-0.012) |
| 1.2 | disposition | `dp_col4_plateau` | 0.31 | facing 1.46, pos 1.62 | pos (8143,5813) vs (8700,6400), facing 291 vs 262 |
| 1.1 | disposition | `dp_telnitz_held` | 0.32 | facing 0.17, pos 2.17 | pos (2288,11184) vs (2700,11130), facing 82 vs 90 |
| 1.1 | objective | `telnitz_french` | 0.50 |  | held by side index 1 (expected fr) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| vandamme | 5.5 | 0.79 | 1.20 | - | - | 1.41 | 0.0 | 45% |
| col1 | 4.7 | 1.00 | 1.36 | - | - | 1.35 | 0.0 | 43% |
| col2 | 3.8 | 0.95 | 0.52 | - | - | 1.48 | 0.0 | 78% |
| rguard_inf | 3.7 | 1.35 | 1.47 | - | - | 2.49 | 0.0 | 79% |
| col3 | 3.6 | - | - | - | - | 1.48 | 0.0 | 85% |
| col4 | 3.1 | 1.17 | 1.48 | - | - | 0.46 | 0.0 | 66% |
| st_hilaire | 2.9 | 1.63 | 0.92 | - | - | 0.92 | 0.0 | 91% |
| legrand_tel | 2.8 | 2.17 | 0.17 | - | - | 1.30 | 0.0 | 58% |

### Hydaspes, 326 BC (hydaspes): fidelity 76.6

Runs: 16. Score without the contact and physical aspects: 83.6. Share of the score from checks that never vary with the seed: 49%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 51.0 | `██████████··········` | 3 | 4 | 8.7 |
| contact | 40.2 | `████████············` | 3 | 7 | 10.7 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 100.0 | `████████████████████` | 2 | 2 | 0.0 |
| event | 97.7 | `███████████████████▌` | 2 | 6 | 0.3 |
| losses | 89.9 | `█████████████████▌··` | 3 | 6 | 1.8 |
| leaders | 100.0 | `████████████████████` | 1.3 (2) | 2 | 0.0 |
| position | 75.7 | `███████████████·····` | 0.5 (1) | 2 | 0.7 |
| setup | 93.3 | `██████████████████▌·` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.8 | disposition | `hyd_d0900_ind_inf` | 0.53 | pos 1.13 | pos (3579,2690) vs (3100,2750) |
| 2.8 | contact | `k_alex_left` | 0.12 | timing 2.19 | first contact 08:07 (expected 08:50) |
| 2.2 | disposition | `hyd_d1000_mac_phalanx` | 0.44 | facing 2.34, pos 1.02 | pos (3440,3257) vs (3250,2550), facing 180 vs 180 |
| 2.1 | contact | `k_phalanx_elephants` | 0.33 | timing 1.67 | engaged 23/61 min of 09:30-10:30 (first contact 08:51) |
| 2.0 | contact | `k_horsearch` | 0.07 | timing 2.52 | first contact 07:50 (expected 08:40) |
| 1.9 | disposition | `hyd_d0845_mac_alex` | 0.68 | pos 0.87 | pos (1442,2691) vs (1400,2350) |
| 1.9 | disposition | `hyd_d0915_mac_coenus` | 0.06 | pos 3.93 | pos (5219,3811) vs (2300,3100) |
| 1.3 | contact | `k_phalanx_waits` | 0.36 | timing 1.48 | in contact 22 min of 07:00-09:00 (first at 08:28) |
| 1.3 | contact | `k_son` | 0.40 | timing 1.35 | first contact 07:03 (expected 07:30) |
| 1.2 | contact | `k_coenus_rear` | 0.61 | timing 1.25 | first contact 08:53 (expected 09:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| ind_cavl | 6.6 | - | - | - | - | 1.99 | 0.0 | 28% |
| mac_phalanx | 5.9 | 1.02 | 2.34 | - | - | 1.58 | 0.0 | 59% |
| mac_alex | 5.9 | 0.87 | - | - | - | 1.77 | 0.0 | 58% |
| ind_inf | 4.9 | 1.13 | - | - | - | 1.67 | 0.0 | 75% |
| mac_coenus | 3.1 | 3.93 | - | - | - | 1.25 | 0.0 | 124% |
| ind_eleph | 2.1 | - | - | - | - | 1.67 | 0.0 | 0% |
| mac_horsearch | 2.0 | - | - | - | - | 2.52 | 0.0 | 0% |
| ind_army | 1.4 | - | - | - | - | 0.80 | 0.0 | 75% |

### Cynoscephalae, June 197 BC (cynoscephalae): fidelity 76.8

Runs: 16. Score without the contact and physical aspects: 73.7. Share of the score from checks that never vary with the seed: 32%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 55.1 | `███████████·········` | 3 | 7 | 8.2 |
| contact | 79.7 | `███████████████▌····` | 3 | 6 | 3.7 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 79.8 | `███████████████▌····` | 3 | 2 | 3.7 |
| event | 90.9 | `██████████████████··` | 2 | 6 | 1.1 |
| losses | 74.0 | `██████████████▌·····` | 2 | 8 | 3.2 |
| leaders | 93.8 | `██████████████████▌·` | 0.67 (2) | 1 | 0.3 |
| position | 60.9 | `████████████········` | 0.83 (1) | 3 | 2.0 |
| setup | 94.1 | `██████████████████▌·` | 0 | 5 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 3.0 | disposition | `cyn_d1015_tribune` | 0.06 | facing 2.68, pos 4.27 | pos (3147,2769) vs (1950,2400), facing 300 vs 180 |
| 2.6 | contact | `k_tribune_rear` | 0.23 | timing 2.85 | no contact in 08:30-12:30 (expected 10:15) |
| 2.5 | objective | `mac_breaks` | 0.72 |  | at 10:19 (expected 10:30-12:30) |
| 2.0 | disposition | `cyn_d1015_mac_right` | 0.08 | facing 4.16, pos 0.77 | pos (1825,2782) vs (1850,2650), facing 19 vs 180 |
| 1.7 | position | `cyn_philip_on_right_crest` | 0.16 |  | 544 m off (tolerance 150) |
| 1.2 | physical | `phys_facing` | 0.06 | share 2.88 | 31.5% of 8331 (tolerance 10%) |
| 1.1 | objective | `rom_win` | 0.88 |  | winner rom (expected rom) |
| 0.9 | losses | `cyn_rom_killed` | 0.44 |  | 0.067 (band 0.019-0.032) |
| 0.8 | disposition | `cyn_d0900_mac_right` | 0.62 | facing 1.03, pos 0.79 | pos (1950,2612) vs (1850,2450), facing 151 vs 180 |
| 0.7 | disposition | `cyn_d0930_mac_left` | 0.77 | depth 1.09, facing 0.17, pos 0.28 | pos (3310,2066) vs (3300,2000), facing 170 vs 180, depth 569 vs 400 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_right | 6.5 | 0.78 | 2.60 | - | - | 1.16 | 0.0 | 119% |
| tribune | 6.4 | 4.27 | 2.68 | - | - | 2.85 | 0.0 | 65% |
| macedon | 2.0 | - | - | - | - | 0.00 | 0.0 | 80% |
| rom_right | 1.7 | 0.67 | 0.46 | - | - | 0.17 | 0.0 | 41% |
| rom_left | 1.2 | 0.67 | 0.95 | - | - | 0.32 | 0.0 | 45% |
| mac_left | 1.2 | 0.28 | 0.17 | - | 1.09 | 0.26 | 0.0 | 27% |

### Thermopylae, 480 BC (day 3: Leonidas' last stand) (thermopylae): fidelity 77.1

Runs: 16. Score without the contact and physical aspects: 76.0. Share of the score from checks that never vary with the seed: 46%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 48.5 | `█████████▌··········` | 3 | 10 | 9.4 |
| contact | 67.8 | `█████████████▌······` | 3 | 8 | 5.9 |
| physical | 97.3 | `███████████████████·` | 2 | 7 | 0.3 |
| objective | 92.0 | `██████████████████··` | 3 | 5 | 1.4 |
| event | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| losses | 65.2 | `█████████████·······` | 1 | 6 | 2.1 |
| leaders | 57.8 | `███████████▌········` | 1.5 (3) | 1 | 3.8 |
| setup | 99.7 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 3.8 | leaders | `leonidas_killed` | 0.58 |  | never (expected 09:15-12:00) |
| 2.4 | contact | `k_hydarnes_rear` | 0.17 | timing 2.37 | no contact in 06:00-12:00 (expected 10:30) |
| 1.8 | contact | `k_hill_shot` | 0.06 | timing 3.93 | engaged 0/41 min of 10:50-11:30 (first contact 09:10) |
| 1.7 | disposition | `th_d4_spartans` | 0.06 |  | nothing of the command standing |
| 1.7 | disposition | `th_d4_hydarnes` | 0.06 | pos 2.54 | pos (2613,442) vs (2100,360) |
| 1.6 | disposition | `th_d4_thespians` | 0.14 |  | nothing of the command standing |
| 1.2 | objective | `kolonos_stand` | 0.62 |  | held by side index 1 (expected greek) |
| 1.1 | disposition | `th_d3_hydarnes` | 0.37 | facing 2.10, pos 0.93 | pos (2595,399) vs (2300,380), facing 330 vs 270 |
| 0.8 | disposition | `th_d2_persians` | 0.54 | facing 2.41, pos 0.46 | pos (1133,352) vs (1050,350), facing 65 vs 90 |
| 0.8 | losses | `spartans_killed` | 0.36 |  | 0.380 (band 0.9-1) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartans | 12.1 | 0.70 | 1.57 | - | - | 1.93 | 0.0 | 11% |
| thespians | 7.9 | 1.80 | 0.35 | - | - | 1.93 | 0.0 | 24% |
| hydarnes | 5.9 | 1.73 | 2.10 | - | - | 1.12 | 0.0 | 9% |
| archers | 2.4 | 1.20 | 0.22 | - | - | 3.93 | 0.0 | 10% |
| wave2 | 1.9 | 0.46 | 2.41 | - | - | 0.70 | 0.0 | 18% |
| wave1 | 1.0 | - | - | - | - | 0.70 | 0.0 | 12% |
| wave3 | 1.0 | - | - | - | - | 0.70 | 0.0 | 13% |
| phocians | 0.9 | 0.48 | - | - | - | 0.50 | 0.0 | 36% |

### Cannae, 2 August 216 BC (cannae): fidelity 78.3

Runs: 16. Score without the contact and physical aspects: 80.1. Share of the score from checks that never vary with the seed: 48%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 46.6 | `█████████···········` | 3 | 19 | 10.0 |
| contact | 59.3 | `███████████▌········` | 3 | 10 | 7.6 |
| physical | 97.2 | `███████████████████·` | 2 | 7 | 0.4 |
| objective | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| event | 96.7 | `███████████████████·` | 1 | 6 | 0.2 |
| losses | 74.4 | `██████████████▌·····` | 2 | 6 | 3.2 |
| leaders | 97.8 | `███████████████████▌` | 2 | 3 | 0.3 |
| setup | 95.7 | `███████████████████·` | 0 | 10 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.1 | contact | `k_hasdrubal_rear` | 0.16 | timing 2.77 | first contact 07:40 (expected 08:30) |
| 1.4 | contact | `k_libyan_e_flank` | 0.13 | timing 2.53 | first contact 07:12 (expected 08:15) |
| 1.4 | contact | `k_libyan_w_flank` | 0.15 | timing 2.54 | no contact in 06:30-13:30 (expected 08:15) |
| 1.1 | contact | `k_inf_first` | 0.53 | timing 1.15 | first contact 07:09 (expected 07:30) |
| 1.1 | losses | `car_losses` | 0.55 |  | 0.044 (band 0.08-0.17) |
| 0.9 | losses | `car_killed` | 0.43 |  | 0.044 (band 0.11-0.17) |
| 0.9 | contact | `k_hasdrubal_allied` | 0.43 | timing 1.76 | first contact 07:30 (expected 07:55) |
| 0.8 | disposition | `d0930_rom_inf_r` | 0.14 |  | nothing of the command standing |
| 0.8 | disposition | `d0730_rom_cav_l` | 0.15 | pos 3.19 | pos (3890,2529) vs (3475,1550) |
| 0.8 | disposition | `d0930_rom_inf_c` | 0.17 | pos 4.81 | only fugitives: pos (3009,2) vs (2585,2000) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_inf_l | 6.0 | 3.36 | 1.01 | - | - | 2.15 | 0.0 | 13% |
| rom_inf_r | 6.0 | 2.95 | 0.70 | - | - | 2.15 | 0.0 | 20% |
| rom_inf_c | 4.7 | 2.19 | 0.11 | - | - | 1.31 | 0.0 | 10% |
| car_cav_l | 4.5 | 1.25 | 1.27 | - | - | 1.23 | 0.0 | 95% |
| car_lib_w | 2.7 | 1.20 | 1.64 | - | - | 2.54 | 0.0 | 11% |
| car_lib_e | 2.6 | 1.30 | 1.30 | - | - | 2.53 | 0.0 | 19% |
| rom_cav_l | 1.9 | 3.19 | - | - | - | 0.95 | 0.0 | 38% |
| car_centre | 1.4 | 0.56 | 0.10 | - | - | 0.58 | 0.0 | 7% |

### Waterloo, 18 June 1815 (waterloo): fidelity 78.8

Runs: 16. Score without the contact and physical aspects: 81.0. Share of the score from checks that never vary with the seed: 38%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 54.6 | `██████████▌·········` | 3 | 15 | 8.3 |
| contact | 63.0 | `████████████▌·······` | 3 | 10 | 6.8 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 90.7 | `██████████████████··` | 3 | 6 | 1.7 |
| event | 96.0 | `███████████████████·` | 2 | 11 | 0.5 |
| losses | 90.9 | `██████████████████··` | 2 | 10 | 1.1 |
| leaders | 24.1 | `████▌···············` | 0.33 (2) | 1 | 1.5 |
| position | 100.0 | `████████████████████` | 1 (2) | 1 | 0.0 |
| setup | 94.9 | `██████████████████▌·` | 0 | 5 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.5 | leaders | `picton_killed` | 0.24 |  | never (expected 13:30-14:30) |
| 1.5 | contact | `k_cav_squares` | 0.37 | timing 1.96 | first contact 16:21 (expected 15:55) |
| 1.4 | objective | `hougoumont_held` | 0.59 |  | held by side index 0 (expected al) |
| 1.4 | contact | `k_hougoumont_day` | 0.11 | timing 3.37 | engaged 98/301 min of 12:00-17:00 (first contact 11:31) |
| 1.2 | disposition | `dp_milhaud_squares` | 0.06 | facing 1.08, pos 7.38 | pos (4641,3286) vs (3450,2050), facing 328 vs 0 |
| 1.2 | physical | `phys_facing` | 0.06 | share 3.21 | 27.2% of 24210 (tolerance 10%) |
| 1.1 | disposition | `dp_union_charge` | 0.14 | facing 3.17, pos 2.39 | pos (5102,1759) vs (4800,2700), facing 74 vs 180 |
| 0.9 | disposition | `dp_household_charge` | 0.33 | facing 2.42, pos 1.32 | pos (4321,2740) vs (4100,2500), facing 118 vs 180 |
| 0.8 | disposition | `dp_quiot_lhs` | 0.40 | facing 1.24, pos 1.60 | pos (3900,2098) vs (3990,2300), facing 319 vs 0 |
| 0.7 | contact | `k_heavies` | 0.68 | timing 0.84 | first contact 13:58 (expected 14:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| milhaud | 3.3 | 7.38 | 1.08 | - | - | 1.52 | 0.0 | 63% |
| union | 2.6 | 2.39 | 3.17 | - | - | 0.96 | 0.0 | 47% |
| quiot | 2.2 | 1.60 | 1.24 | - | - | 0.98 | 0.0 | 78% |
| picton | 2.1 | - | - | - | - | 0.73 | 0.0 | 100% |
| kellermann | 2.1 | 4.15 | 0.05 | - | - | 1.96 | 0.0 | 57% |
| donzelot | 1.9 | 0.56 | 1.66 | - | - | 0.78 | 0.0 | 39% |
| alten | 1.8 | 0.84 | - | - | - | 1.96 | 0.0 | 24% |
| marcognet | 1.8 | 0.62 | 1.39 | - | - | 0.78 | 0.0 | 39% |

### Gaugamela, 1 October 331 BC (gaugamela): fidelity 80.6

Runs: 16. Score without the contact and physical aspects: 86.7. Share of the score from checks that never vary with the seed: 49%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 67.0 | `█████████████·······` | 3 | 7 | 6.6 |
| contact | 54.0 | `██████████▌·········` | 3 | 9 | 9.2 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 100.0 | `████████████████████` | 3 | 4 | 0.0 |
| event | 91.9 | `██████████████████··` | 2 | 7 | 1.1 |
| losses | 85.0 | `████████████████▌···` | 1 | 8 | 1.0 |
| leaders | 96.9 | `███████████████████·` | 1 (3) | 1 | 0.2 |
| setup | 99.1 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.7 | disposition | `gau_d0745_mac_comp` | 0.28 | pos 2.27 | pos (4632,1520) vs (3950,1800) |
| 1.9 | disposition | `gau_d0745_per_right` | 0.23 | pos 1.71 | pos (1628,2429) vs (2300,2800) |
| 1.9 | contact | `k_second_baggage` | 0.06 | timing 4.00 | no contact in 06:30-12:30 (expected 08:05) |
| 1.7 | contact | `k_chariots` | 0.14 | timing 2.00 | first contact 06:45 (expected 07:25) |
| 1.4 | contact | `k_parmenion_pressed` | 0.29 | timing 1.73 | engaged 9/46 min of 07:45-08:30 (first contact 07:13) |
| 1.3 | physical | `phys_facing` | 0.06 | share 3.70 | 44.0% of 2054 (tolerance 10%) |
| 1.2 | contact | `k_mazaeus_first` | 0.59 | timing 1.02 | first contact 07:13 (expected 07:35) |
| 1.1 | contact | `k_wedge_darius` | 0.64 | timing 0.91 | first contact 07:24 (expected 07:45) |
| 0.8 | disposition | `gau_d0830_mac_phalanx` | 0.68 | facing 1.21, pos 0.45 | pos (4185,1588) vs (4100,1750), facing 341 vs 0 |
| 0.8 | contact | `k_flank_guard` | 0.61 | timing 0.99 | first contact 06:59 (expected 07:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_comp | 5.5 | 2.27 | - | - | - | 1.45 | 0.0 | 65% |
| per_right | 4.6 | 1.71 | - | - | - | 1.38 | 0.0 | 601% |
| mac_left | 2.9 | 0.45 | - | - | - | 1.38 | 0.0 | 63% |
| mac_phalanx | 2.8 | 0.45 | 1.21 | - | - | 1.20 | 0.0 | 71% |
| per_chariots_l | 2.4 | - | - | - | - | 2.00 | 0.0 | 0% |
| per_left | 2.4 | 0.73 | - | - | - | 0.96 | 0.0 | 117% |
| mac_second | 1.9 | - | - | - | - | 2.00 | 0.0 | 5% |
| per_indian | 1.9 | - | - | - | - | 4.00 | 0.0 | 118% |

### Zama, October 202 BC (zama): fidelity 81.3

Runs: 16. Score without the contact and physical aspects: 81.3. Share of the score from checks that never vary with the seed: 49%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 46.3 | `█████████···········` | 3 | 12 | 10.5 |
| contact | 70.7 | `██████████████······` | 3 | 10 | 5.7 |
| physical | 96.9 | `███████████████████·` | 2 | 7 | 0.4 |
| objective | 100.0 | `████████████████████` | 3 | 2 | 0.0 |
| event | 91.7 | `██████████████████··` | 1 | 6 | 0.5 |
| losses | 88.2 | `█████████████████▌··` | 2 | 7 | 1.5 |
| leaders | 100.0 | `████████████████████` | 1.3 (2) | 2 | 0.0 |
| setup | 98.6 | `███████████████████▌` | 0 | 13 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | contact | `k_cav_rear` | 0.30 | timing 2.74 | no contact in 06:30-11:30 (expected 09:30) |
| 1.5 | disposition | `zd0930_rom_cav_l` | 0.06 |  | nothing of the command standing |
| 1.5 | disposition | `zd0930_rom_cav_r` | 0.09 | pos 2.93 | only fugitives: pos (1927,591) vs (2300,2400) |
| 1.4 | disposition | `zd0830_rom_tri_e` | 0.13 | facing 0.22, pos 2.84 | pos (3290,1388) vs (3800,2050), facing 182 vs 180 |
| 1.4 | disposition | `zd0830_rom_tri_w` | 0.15 | facing 0.24, pos 2.77 | pos (2300,1388) vs (1800,2050), facing 174 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_e` | 0.15 | facing 0.23, pos 2.77 | pos (3298,1434) vs (3600,2050), facing 184 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_w` | 0.15 | facing 0.24, pos 2.73 | pos (2300,1438) vs (2000,2050), facing 174 vs 180 |
| 1.3 | contact | `k_cav_away` | 0.19 | timing 2.63 | in contact 57 min of 07:30-09:10 (first at 07:36) |
| 0.8 | losses | `zm_car_captured` | 0.42 |  | 0.133 (band 0.3-0.5) |
| 0.7 | disposition | `zd0900_rom_hast` | 0.55 | facing 0.81, pos 1.27 | pos (2771,1909) vs (2800,2110), facing 195 vs 180 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_cav_l | 4.9 | 4.97 | 3.32 | - | - | 2.03 | 0.0 | 9% |
| rom_cav_r | 4.9 | 2.93 | 3.46 | - | - | 2.04 | 0.0 | 0% |
| car_vets | 4.9 | 0.54 | 0.03 | - | - | 1.48 | 0.0 | 8% |
| rom_hast | 3.4 | 0.99 | 0.46 | - | - | 0.61 | 0.0 | 26% |
| rom_tri_e | 2.8 | 2.84 | 0.22 | - | - | 1.01 | 0.0 | 7% |
| rom_tri_w | 2.7 | 2.77 | 0.24 | - | - | 1.01 | 0.0 | 2% |
| rom_prin_e | 2.7 | 2.77 | 0.23 | - | - | 1.01 | 0.0 | 7% |
| rom_prin_w | 2.7 | 2.73 | 0.24 | - | - | 1.01 | 0.0 | 3% |

### Pharsalus, 9 August 48 BC (pharsalus): fidelity 85.4

Runs: 16. Score without the contact and physical aspects: 89.5. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 76.7 | `███████████████·····` | 3 | 11 | 4.4 |
| contact | 63.0 | `████████████▌·······` | 3 | 8 | 6.9 |
| physical | 96.4 | `███████████████████·` | 2 | 7 | 0.5 |
| objective | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| event | 95.0 | `███████████████████·` | 3 | 9 | 0.9 |
| losses | 79.2 | `███████████████▌····` | 1 | 5 | 1.3 |
| leaders | 90.6 | `██████████████████··` | 1 | 5 | 0.6 |
| setup | 99.9 | `███████████████████▌` | 0 | 9 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.0 | contact | `k_fourth_left_rear` | 0.34 | timing 2.48 | first contact 08:37 (expected 08:00) |
| 1.9 | contact | `k_fourth_horse` | 0.37 | timing 1.42 | first contact 07:17 (expected 07:40) |
| 1.5 | disposition | `ph0800_cae_fourth` | 0.14 | facing 2.44, pos 2.24 | pos (2642,1950) vs (2350,1700), facing 48 vs 210 |
| 1.4 | disposition | `ph0930_pom_c2` | 0.18 |  | nothing of the command standing |
| 0.9 | contact | `k_lines_first` | 0.69 | timing 0.86 | first contact 07:07 (expected 07:20) |
| 0.8 | contact | `k_third_in` | 0.60 | timing 1.25 | first contact 07:54 (expected 08:05) |
| 0.6 | contact | `k_fourth_light` | 0.69 | timing 0.83 | first contact 08:08 (expected 07:50) |
| 0.6 | losses | `pom_captured` | 0.11 |  | 2053.447 (band 20000-26000) |
| 0.6 | leaders | `domitius_killed` | 0.25 |  | never (expected start-end) |
| 0.5 | event | `third_line_engaged` | 0.72 |  | at 08:12 (expected start-end) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| cae_fourth | 6.3 | 2.24 | 2.44 | - | - | 1.58 | 0.0 | 77% |
| pom_l1 | 3.7 | 0.01 | 0.11 | - | - | 1.15 | 0.0 | 12% |
| pom_cav | 2.6 | 0.56 | - | - | - | 1.04 | 0.0 | 50% |
| pom_l2 | 2.0 | - | - | - | - | 2.48 | 0.0 | 13% |
| pom_c1 | 1.8 | 0.03 | 0.05 | - | - | 0.70 | 0.0 | 16% |
| pom_r1 | 1.8 | 0.01 | 0.26 | - | - | 0.70 | 0.0 | 11% |
| cae_third | 1.6 | 0.50 | 0.15 | - | - | 0.87 | 0.0 | 24% |
| pom_c2 | 1.4 | 2.88 | 0.02 | - | - | - | 0.0 | 6% |

### Marathon, 490 BC (marathon): fidelity 85.8

Runs: 16. Score without the contact and physical aspects: 84.6. Share of the score from checks that never vary with the seed: 54%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 73.8 | `██████████████▌·····` | 3 | 10 | 4.8 |
| contact | 84.5 | `████████████████▌···` | 3 | 7 | 2.8 |
| physical | 94.5 | `██████████████████▌·` | 2 | 7 | 0.7 |
| objective | 99.6 | `███████████████████▌` | 3 | 3 | 0.1 |
| event | 84.5 | `████████████████▌···` | 2 | 5 | 1.9 |
| losses | 87.1 | `█████████████████···` | 3 | 6 | 2.4 |
| leaders | 25.0 | `█████···············` | 0.33 (2) | 1 | 1.5 |
| setup | 99.4 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.0 | losses | `mar_pers_killed` | 0.44 |  | 0.093 (band 0.22-0.3) |
| 1.8 | event | `centre_broken` | 0.25 |  | never (expected 07:20-08:30) |
| 1.8 | contact | `k_wings_let_go` | 0.22 | timing 1.73 | in contact 26 min of 08:00-08:25 (first at 07:59) |
| 1.6 | disposition | `mar_d3_right` | 0.13 | facing 2.52, pos 1.35 | pos (1859,785) vs (1600,1000), facing 3 vs 250 |
| 1.5 | leaders | `callimachus` | 0.25 |  | never (expected 07:25-09:30) |
| 1.5 | disposition | `mar_d3_left` | 0.17 | facing 2.49, pos 0.97 | pos (1023,781) vs (1130,1000), facing 358 vs 110 |
| 0.9 | disposition | `mar_d4_sea` | 0.48 | pos 1.24 | pos (2230,956) vs (2550,950) |
| 0.7 | physical | `phys_facing` | 0.48 | share 1.23 | 11.4% of 856 (tolerance 10%) |
| 0.6 | disposition | `mar_d3_pcentre` | 0.69 | facing 0.11, pos 1.21 | pos (1367,766) vs (1365,1070), facing 181 vs 180 |
| 0.5 | contact | `k_centre_first` | 0.86 | timing 0.55 | first contact 07:19 (expected 07:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| athens_right | 5.0 | 0.48 | 1.38 | - | - | 0.66 | 0.0 | 65% |
| athens_centre | 2.3 | - | - | - | - | 0.28 | 0.0 | 92% |
| persian_e | 1.9 | - | - | - | - | 0.99 | 0.0 | 12% |
| athens_left | 1.6 | 0.50 | 2.49 | - | - | 0.13 | 0.0 | 49% |
| greek_army | 1.4 | 0.72 | 0.03 | 0.19 | - | 0.62 | 0.0 | 55% |
| persian_centre | 1.1 | 1.21 | 0.11 | - | - | 0.19 | 0.0 | 24% |
| persian_army | 0.5 | 0.01 | 0.02 | 0.24 | - | 0.62 | 0.0 | 16% |
| plataeans | 0.1 | 0.04 | 0.35 | - | - | 0.13 | 0.0 | 19% |

### Agincourt, 25 October 1415 (agincourt): fidelity 86.4

Runs: 16. Score without the contact and physical aspects: 87.1. Share of the score from checks that never vary with the seed: 26%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 84.6 | `████████████████▌···` | 3 | 9 | 2.9 |
| contact | 77.0 | `███████████████·····` | 3 | 9 | 4.4 |
| physical | 96.6 | `███████████████████·` | 2 | 7 | 0.4 |
| objective | 92.2 | `██████████████████··` | 3 | 2 | 1.5 |
| event | 99.3 | `███████████████████▌` | 2 | 6 | 0.1 |
| losses | 79.4 | `███████████████▌····` | 2 | 5 | 2.6 |
| leaders | 67.8 | `█████████████▌······` | 0.83 (1) | 3 | 1.7 |
| setup | 99.8 | `███████████████████▌` | 0 | 6 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.4 | contact | `k_archers_melee` | 0.16 | timing 1.92 | first contact 10:57 (expected 11:35) |
| 1.2 | contact | `k_rear_charge` | 0.32 | timing 2.90 | no contact in 10:30-15:00 (expected 12:30) |
| 1.0 | leaders | `dalbret_killed` | 0.52 |  | never (expected 11:10-13:30) |
| 1.0 | losses | `fr_killed_total` | 0.53 |  | 0.163 (band 0.3-0.5) |
| 0.9 | objective | `fr_breaks` | 0.91 |  | at 11:50 (expected 11:30-14:30) |
| 0.9 | contact | `k_van_ma_first` | 0.66 | timing 0.90 | first contact 10:57 (expected 11:10) |
| 0.8 | disposition | `disp_main_1145` | 0.54 | facing 2.78, pos 1.53 | pos (924,1192) vs (1000,1140), facing 184 vs 180 |
| 0.7 | losses | `fr_captured_total` | 0.66 |  | 0.038 (band 0.05-0.17) |
| 0.7 | leaders | `york_killed` | 0.34 |  | never (expected 11:15-13:30) |
| 0.7 | disposition | `disp_en_1230` | 0.62 | facing 0.66, pos 2.53 | pos (992,1090) vs (1000,1180), facing 11 vs 0 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| vanguard | 3.1 | 0.27 | 0.26 | 0.57 | - | 0.91 | 0.0 | 22% |
| main | 2.4 | 1.53 | 2.78 | - | - | 1.10 | 0.0 | 44% |
| english | 2.4 | 0.99 | 0.26 | 0.20 | - | 1.06 | 0.0 | 19% |
| eng_arch_w | 2.1 | 0.18 | 0.01 | - | - | 0.77 | 0.0 | 19% |
| eng_arch_e | 2.1 | 0.22 | 0.04 | - | - | 0.77 | 0.0 | 15% |
| eng_wedge_e | 2.1 | - | - | - | - | 0.77 | 0.0 | 18% |
| eng_wedge_w | 2.1 | - | - | - | - | 0.77 | 0.0 | 21% |
| eng_ma_r | 1.7 | - | - | - | - | 0.55 | 0.0 | 27% |

### Pydna, 22 June 168 BC (pydna): fidelity 88.6

Runs: 16. Score without the contact and physical aspects: 85.9. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 72.2 | `██████████████······` | 3 | 8 | 5.5 |
| contact | 94.8 | `██████████████████▌·` | 3 | 7 | 1.0 |
| physical | 93.0 | `██████████████████▌·` | 2 | 7 | 0.9 |
| objective | 100.0 | `████████████████████` | 3 | 2 | 0.0 |
| event | 95.0 | `███████████████████·` | 1.7 (2) | 2 | 0.5 |
| losses | 76.5 | `███████████████·····` | 2 | 11 | 3.1 |
| leaders | 100.0 | `████████████████████` | 0.33 (2) | 1 | 0.0 |
| position | 68.8 | `█████████████▌······` | 0.17 (1) | 1 | 0.3 |
| setup | 97.3 | `███████████████████·` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | disposition | `pd1610_leg1` | 0.31 | facing 0.38, pos 2.12 | pos (2121,2905) vs (1786,2650), facing 350 vs 0 |
| 1.6 | disposition | `pd1610_leg2` | 0.34 | facing 0.29, pos 2.05 | pos (2590,2894) vs (2254,2650), facing 0 vs 0 |
| 1.4 | disposition | `pd1600_rom_pael` | 0.43 | pos 1.30 | pos (3228,2701) vs (3300,2950) |
| 0.9 | physical | `phys_facing` | 0.33 | share 1.49 | 14.2% of 6338 (tolerance 10%) |
| 0.6 | losses | `pyd_rom_killed` | 0.50 |  | 0.010 (band 0.002-0.005) |
| 0.6 | contact | `k_river` | 0.76 | timing 0.73 | first contact 15:04 (expected 14:50) |
| 0.5 | event | `cav_never` | 0.88 |  | never (expected not in start-end) |
| 0.5 | losses | `pyd_mac_killed` | 0.57 |  | 0.310 (band 0.55-0.85) |
| 0.5 | losses | `pyd_mac_captured` | 0.61 |  | 0.176 (band 0.28-0.4) |
| 0.5 | losses | `pyd_pael_killed` | 0.22 |  | 0.005 (band 0.04-0.1) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_pael | 2.3 | 1.30 | - | - | - | 0.01 | 0.0 | 17% |
| leg1 | 2.1 | 2.12 | 0.38 | - | - | 0.26 | 0.0 | 22% |
| leg2 | 2.0 | 2.05 | 0.29 | - | - | 0.22 | 0.0 | 20% |
| mac_pc | 0.9 | 0.52 | 0.01 | - | - | 0.23 | 0.0 | 86% |
| mac_agema | 0.7 | 0.45 | 0.09 | - | - | 0.01 | 0.0 | 115% |
| mac_cav | 0.6 | - | - | - | - | 0.10 | 0.0 | 70% |
| mac_thracians | 0.6 | - | - | - | - | 0.73 | 0.0 | 0% |
| rom_guard | 0.6 | - | - | - | - | 0.73 | 0.0 | 22% |

