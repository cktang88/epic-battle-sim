# Fidelity breakdown

## Suite

Mean battle fidelity **75.7** over 15 battles (without the contact and physical aspects: 74.9).

Share of the score carried by checks that never vary with the seed: mean 50% (range 29-66%).

| aspect | mean closeness | | weight (range over battles) | battles | mean points lost |
|---|---|---|---|---|---|
| disposition | 54.7 | `██████████▌·········` | 3 | 15 | 8.6 |
| contact | 67.2 | `█████████████·······` | 3 | 15 | 6.2 |
| physical | 92.9 | `██████████████████▌·` | 2 | 15 | 0.9 |
| objective | 87.9 | `█████████████████▌··` | 2-3 | 15 | 2.2 |
| event | 90.2 | `██████████████████··` | 1-3 | 15 | 1.1 |
| losses | 71.2 | `██████████████······` | 1-3 | 15 | 3.4 |
| leaders | 70.0 | `██████████████······` | 0.33-2 | 13 | 1.9 |
| position | 70.3 | `██████████████······` | 0.17-1 | 4 | 1.0 |
| setup | 97.2 | `███████████████████·` | 0 | 15 | 0.0 |

| battle | fidelity | old score | disposition | contact | physical | objective | event | losses | leaders | position | hard violations / run |
|---|---|---|---|---|---|---|---|---|---|---|---|
| agincourt | 87.2 | 88.2 | 77 | 77 | 98 | 100 | 100 | 89 | 55 | - | 0 |
| pydna | 84.9 | 81.9 | 65 | 90 | 92 | 100 | 85 | 75 | 100 | 80 | 0 |
| gaugamela | 82.7 | 87.2 | 69 | 63 | 90 | 100 | 91 | 83 | 100 | - | 0 |
| pharsalus | 81.0 | 84.4 | 74 | 58 | 97 | 95 | 95 | 47 | 91 | - | 0 |
| marathon | 79.0 | 76.4 | 74 | 81 | 91 | 100 | 80 | 59 | 25 | - | 0 |
| zama | 78.2 | 76.7 | 44 | 71 | 98 | 91 | 97 | 79 | 100 | - | 0 |
| thermopylae | 77.9 | 74.0 | 44 | 81 | 95 | 90 | 90 | 58 | 81 | - | 0 |
| austerlitz | 75.7 | 81.7 | 63 | 46 | 90 | 93 | 93 | 82 | - | - | 0 |
| cowpens | 74.9 | 74.8 | 32 | 65 | 90 | 100 | 92 | 84 | - | - | 0 |
| waterloo | 74.8 | 77.5 | 47 | 54 | 91 | 86 | 94 | 89 | 36 | 100 | 0 |
| cynoscephalae | 73.2 | 69.2 | 42 | 77 | 91 | 72 | 93 | 89 | 62 | 56 | 0 |
| cannae | 70.1 | 69.3 | 32 | 55 | 97 | 87 | 99 | 63 | 90 | - | 0 |
| hastings | 68.2 | 65.1 | 59 | 64 | 91 | 74 | 89 | 70 | 39 | - | 0 |
| hydaspes | 66.7 | 65.8 | 49 | 55 | 90 | 78 | 87 | 57 | 81 | 45 | 0 |
| leuctra | 60.7 | 51.4 | 49 | 73 | 91 | 53 | 68 | 45 | 50 | - | 0 |

Worst checkpoints overall (points of their battle's fidelity):

| pts | battle | aspect | checkpoint | measured |
|---|---|---|---|---|
| 5.1 | cynoscephalae | objective | `mac_breaks` | at 09:58 (expected 10:30-12:30) |
| 5.0 | hastings | objective | `en_breaks` | at 14:01 (expected 16:00-18:30) |
| 4.8 | leuctra | leaders | `cleombrotus_falls` | never (expected 13:05-15:00) |
| 3.8 | hastings | contact | `k_long_assault` | engaged 173/241 min of 11:30-15:30 (first contact 09:06) |
| 3.6 | leuctra | objective | `boeotian_win` | winner spartan (expected boeotian) |
| 3.6 | leuctra | objective | `spartan_army_breaks` | never (expected 13:15-15:00) |
| 3.2 | cynoscephalae | contact | `k_tribune_rear` | no contact in 08:30-12:30 (expected 10:15) |
| 3.2 | hastings | leaders | `harold_killed` | never (expected 15:30-17:45) |
| 3.0 | cynoscephalae | disposition | `cyn_d1015_tribune` | pos (2752,2557) vs (1950,2400), facing 302 vs 180 |
| 2.9 | hydaspes | disposition | `hyd_d0845_mac_alex` | pos (1539,2720) vs (1400,2350) |

## Battles

### Leuctra, 371 BC (leuctra): fidelity 60.7

Runs: 4. Score without the contact and physical aspects: 51.4. Share of the score from checks that never vary with the seed: 43%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 49.2 | `█████████▌··········` | 3 | 8 | 9.7 |
| contact | 73.2 | `██████████████▌·····` | 3 | 7 | 5.1 |
| physical | 91.4 | `██████████████████··` | 2 | 7 | 1.1 |
| objective | 53.1 | `██████████▌·········` | 3 | 3 | 9.0 |
| event | 68.1 | `█████████████▌······` | 1 | 6 | 2.0 |
| losses | 44.7 | `████████▌···········` | 2 | 12 | 7.1 |
| leaders | 50.0 | `██████████··········` | 1.7 (2) | 2 | 5.3 |
| setup | 84.8 | `████████████████▌···` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 4.8 | leaders | `cleombrotus_falls` | 0.25 |  | never (expected 13:05-15:00) |
| 3.6 | objective | `boeotian_win` | 0.50 |  | winner spartan (expected boeotian) |
| 3.6 | objective | `spartan_army_breaks` | 0.25 |  | never (expected 13:15-15:00) |
| 2.2 | disposition | `lc_d4_spartans` | 0.07 | pos 4.10 | pos (1689,1601) vs (1614,2400) |
| 1.8 | objective | `boeotian_army_holds` | 0.75 |  | never (expected not in start-end) |
| 1.6 | disposition | `lc_d2_spartiates` | 0.31 | facing 3.41, pos 0.49 | pos (1628,1660) vs (1614,1600), facing 333 vs 0 |
| 1.6 | contact | `k_refused_wing` | 0.53 | timing 2.00 | in contact 0 min of 13:00-16:00 (first at -) |
| 1.5 | contact | `k_column_spartiates` | 0.57 | timing 1.43 | first contact 13:06 (expected 13:15) |
| 1.4 | disposition | `lc_d3_column` | 0.41 | facing 2.73, pos 0.72 | pos (1665,1735) vs (1614,1740), facing 153 vs 180 |
| 1.4 | losses | `spartan_losses` | 0.09 |  | 0.006 (band 0.07-0.2) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartan_army | 12.6 | 2.55 | 1.60 | - | - | 0.76 | 0.0 | 36% |
| spartiates | 6.0 | 0.49 | 3.41 | - | - | 1.04 | 0.0 | 41% |
| theban_column | 5.4 | 0.58 | 3.11 | - | 0.00 | 1.24 | 0.0 | 150% |
| spartan_allies | 2.7 | 3.28 | - | - | - | 2.00 | 0.0 | 57% |
| sacred_band | 2.4 | 0.73 | - | - | - | 1.46 | 0.0 | 31% |
| boeotian_right | 1.8 | - | - | - | - | 1.00 | 0.0 | 45% |
| lac_right | 0.8 | 0.59 | - | - | - | 0.64 | 0.0 | 40% |
| boeotian_army | 0.5 | - | - | - | - | - | 0.0 | 45% |

### Hydaspes, 326 BC (hydaspes): fidelity 66.7

Runs: 4. Score without the contact and physical aspects: 65.8. Share of the score from checks that never vary with the seed: 29%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 48.8 | `█████████▌··········` | 3 | 4 | 9.1 |
| contact | 54.6 | `██████████▌·········` | 3 | 7 | 8.1 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 78.1 | `███████████████▌····` | 2 | 2 | 2.6 |
| event | 87.3 | `█████████████████···` | 2 | 6 | 1.5 |
| losses | 56.8 | `███████████·········` | 3 | 6 | 7.7 |
| leaders | 81.2 | `████████████████····` | 1.3 (2) | 2 | 1.5 |
| position | 45.5 | `█████████···········` | 0.5 (1) | 2 | 1.6 |
| setup | 93.3 | `██████████████████▌·` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.9 | disposition | `hyd_d0845_mac_alex` | 0.51 | pos 1.19 | pos (1539,2720) vs (1400,2350) |
| 2.8 | disposition | `hyd_d1000_mac_phalanx` | 0.29 | facing 1.79, pos 1.70 | pos (3149,3505) vs (3250,2550), facing 174 vs 180 |
| 2.6 | contact | `k_alex_left` | 0.18 | timing 2.26 | first contact 08:18 (expected 08:50) |
| 2.0 | contact | `k_horsearch` | 0.07 | timing 2.46 | first contact 07:53 (expected 08:40) |
| 1.9 | disposition | `hyd_d0915_mac_coenus` | 0.06 | pos 3.78 | pos (5168,2996) vs (2300,3100) |
| 1.7 | losses | `ratio` | 0.48 |  | 9.644 (band 12-300) |
| 1.7 | losses | `hyd_ind_captured` | 0.25 |  | 0.081 (band 0.2-0.3) |
| 1.5 | position | `hyd_cavl_at_elephants` | 0.24 |  | 887 m off (tolerance 350) |
| 1.5 | disposition | `hyd_d0900_ind_inf` | 0.75 | pos 0.76 | pos (3315,2596) vs (3100,2750) |
| 1.5 | losses | `hyd_ind_killed` | 0.55 |  | 0.313 (band 0.32-0.68) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_alex | 8.3 | 1.19 | - | - | - | 1.82 | 0.0 | 55% |
| ind_cavl | 6.8 | - | - | - | - | 1.81 | 0.0 | 43% |
| mac_phalanx | 5.4 | 1.70 | 1.79 | - | - | 0.58 | 0.0 | 97% |
| mac_coenus | 2.6 | 3.78 | - | - | - | 0.71 | 0.0 | 86% |
| ind_inf | 2.3 | 0.76 | - | - | - | 0.68 | 0.0 | 51% |
| mac_horsearch | 2.1 | - | - | - | - | 2.46 | 0.0 | 0% |
| ind_son | 1.3 | - | - | - | - | 1.38 | 0.0 | 83% |
| ind_eleph | 0.8 | - | - | - | - | 0.68 | 0.0 | 0% |

### Hastings, 14 October 1066 (hastings): fidelity 68.2

Runs: 4. Score without the contact and physical aspects: 65.1. Share of the score from checks that never vary with the seed: 50%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 59.4 | `███████████▌········` | 3 | 23 | 7.8 |
| contact | 64.1 | `████████████▌·······` | 3 | 6 | 6.9 |
| physical | 91.0 | `██████████████████··` | 2 | 7 | 1.2 |
| objective | 73.7 | `██████████████▌·····` | 3 | 3 | 5.0 |
| event | 88.8 | `█████████████████▌··` | 1.7 (2) | 2 | 1.2 |
| losses | 70.4 | `██████████████······` | 1 | 6 | 1.9 |
| leaders | 38.7 | `███████▌············` | 2 | 4 | 7.8 |
| setup | 99.9 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 5.0 | objective | `en_breaks` | 0.30 |  | at 14:01 (expected 16:00-18:30) |
| 3.8 | contact | `k_long_assault` | 0.07 | timing 2.67 | engaged 173/241 min of 11:30-15:30 (first contact 09:06) |
| 3.2 | leaders | `harold_killed` | 0.17 |  | never (expected 15:30-17:45) |
| 2.9 | leaders | `gyrth_killed` | 0.25 |  | never (expected 13:00-17:30) |
| 2.6 | contact | `k_standard` | 0.06 | timing 3.77 | engaged 0/46 min of 16:00-16:45 (first contact 10:50) |
| 1.8 | leaders | `leofwine_killed` | 0.30 |  | at 11:19 (expected 13:00-17:30) |
| 1.2 | event | `breton_rout` | 0.81 |  | at 10:43 (expected 10:00-11:15) |
| 1.2 | physical | `phys_facing` | 0.14 | share 2.08 | 18.9% of 11872 (tolerance 10%) |
| 1.0 | disposition | `disp_en_1530` | 0.12 |  | nothing of the command standing |
| 0.8 | losses | `en_pursuit_dest` | 0.25 |  | 0.031 (band 0.15-) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| royal | 7.1 | 0.03 | 0.00 | - | - | 3.77 | 0.0 | 126% |
| english | 5.9 | 0.84 | 0.17 | 0.69 | - | 0.89 | 0.0 | 74% |
| gyrth | 4.5 | 0.04 | 0.50 | 0.03 | - | 0.00 | 0.0 | 59% |
| norman | 3.9 | - | 0.20 | 0.51 | - | 2.67 | 0.0 | 29% |
| centre | 3.2 | 0.82 | 0.73 | - | - | 3.77 | 0.0 | 28% |
| leofwine | 3.1 | 0.27 | 0.52 | 0.29 | - | - | 0.0 | 58% |
| bre_inf | 1.4 | - | - | - | - | 0.33 | 0.0 | 29% |
| franco | 1.4 | 1.92 | 1.62 | - | - | - | 0.0 | 43% |

### Cannae, 2 August 216 BC (cannae): fidelity 70.1

Runs: 4. Score without the contact and physical aspects: 69.3. Share of the score from checks that never vary with the seed: 42%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 31.9 | `██████··············` | 3 | 19 | 12.8 |
| contact | 54.9 | `██████████▌·········` | 3 | 10 | 8.4 |
| physical | 97.4 | `███████████████████·` | 2 | 7 | 0.3 |
| objective | 87.1 | `█████████████████···` | 3 | 3 | 2.4 |
| event | 99.3 | `███████████████████▌` | 1 | 6 | 0.0 |
| losses | 63.0 | `████████████▌·······` | 2 | 6 | 4.6 |
| leaders | 90.2 | `██████████████████··` | 2 | 3 | 1.2 |
| setup | 94.9 | `██████████████████▌·` | 0 | 10 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.4 | objective | `rom_army_breaks` | 0.55 |  | at 08:04 (expected 08:30-13:00) |
| 2.3 | contact | `k_hasdrubal_rear` | 0.07 | timing 3.26 | first contact 07:17 (expected 08:30) |
| 1.7 | losses | `car_losses` | 0.33 |  | 0.027 (band 0.08-0.17) |
| 1.5 | contact | `k_libyan_e_flank` | 0.10 | timing 2.63 | first contact 07:25 (expected 08:15) |
| 1.4 | contact | `k_libyan_w_flank` | 0.11 | timing 2.62 | first contact 07:07 (expected 08:15) |
| 1.3 | losses | `car_killed` | 0.24 |  | 0.027 (band 0.11-0.17) |
| 1.0 | leaders | `paullus_killed` | 0.81 |  | at 07:55 (expected start-end) |
| 1.0 | contact | `k_inf_first` | 0.60 | timing 0.95 | first contact 07:10 (expected 07:30) |
| 0.9 | disposition | `d0700_rom_cav_r` | 0.06 | pos 2.79 | only fugitives: pos (1820,1132) vs (1810,1750) |
| 0.9 | disposition | `d0930_rom_inf_r` | 0.06 |  | nothing of the command standing |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_inf_l | 6.3 | 2.00 | 0.48 | - | - | 2.28 | 0.0 | 14% |
| rom_inf_r | 6.2 | 1.85 | 0.48 | - | - | 2.28 | 0.0 | 25% |
| rom_inf_c | 5.6 | 4.37 | 2.50 | - | - | 1.60 | 0.0 | 4% |
| car_cav_l | 5.4 | 2.04 | 1.91 | - | - | 1.42 | 0.0 | 117% |
| car_lib_e | 3.1 | 2.74 | 0.98 | - | - | 2.63 | 0.0 | 50% |
| car_lib_w | 2.4 | 1.09 | 1.00 | - | - | 2.62 | 0.0 | 11% |
| car_centre | 1.9 | 0.96 | 0.12 | - | - | 0.78 | 0.0 | 4% |
| rom_cav_l | 1.7 | 3.95 | - | - | - | 0.83 | 0.0 | 41% |

### Cynoscephalae, June 197 BC (cynoscephalae): fidelity 73.2

Runs: 4. Score without the contact and physical aspects: 69.2. Share of the score from checks that never vary with the seed: 56%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 42.4 | `████████············` | 3 | 7 | 10.5 |
| contact | 77.0 | `███████████████·····` | 3 | 6 | 4.2 |
| physical | 91.0 | `██████████████████··` | 2 | 7 | 1.1 |
| objective | 72.1 | `██████████████······` | 3 | 2 | 5.1 |
| event | 93.0 | `██████████████████▌·` | 2 | 6 | 0.9 |
| losses | 88.7 | `█████████████████▌··` | 2 | 8 | 1.4 |
| leaders | 62.5 | `████████████▌·······` | 0.67 (2) | 1 | 1.5 |
| position | 56.0 | `███████████·········` | 0.83 (1) | 3 | 2.2 |
| setup | 96.5 | `███████████████████·` | 0 | 5 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 5.1 | objective | `mac_breaks` | 0.44 |  | at 09:58 (expected 10:30-12:30) |
| 3.2 | contact | `k_tribune_rear` | 0.06 | timing 4.00 | no contact in 08:30-12:30 (expected 10:15) |
| 3.0 | disposition | `cyn_d1015_tribune` | 0.06 | facing 2.69, pos 3.07 | pos (2752,2557) vs (1950,2400), facing 302 vs 180 |
| 2.0 | disposition | `cyn_d1015_mac_right` | 0.06 | facing 5.91, pos 2.38 | pos (2014,2376) vs (1850,2650), facing 5 vs 180 |
| 1.7 | disposition | `cyn_d1015_rom_right` | 0.19 | pos 1.92 | pos (3685,1589) vs (3400,2050) |
| 1.7 | position | `cyn_philip_on_right_crest` | 0.17 |  | 532 m off (tolerance 150) |
| 1.6 | disposition | `cyn_d0900_rom_left` | 0.27 | facing 2.16, pos 0.85 | pos (1607,2563) vs (1750,2750), facing 54 vs 0 |
| 1.5 | leaders | `philip_lives` | 0.62 |  | at 10:16 (expected not in start-end) |
| 1.1 | physical | `phys_facing` | 0.15 | share 2.02 | 18.5% of 6558 (tolerance 10%) |
| 1.1 | disposition | `cyn_d0930_mac_left` | 0.66 | depth 1.52, facing 0.03, pos 0.34 | pos (3351,2098) vs (3300,2000), facing 183 vs 180, depth 73 vs 400 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| tribune | 7.1 | 3.07 | 2.69 | - | - | 4.00 | 0.0 | 38% |
| mac_right | 6.8 | 1.49 | 2.63 | - | - | 1.55 | 0.0 | 141% |
| macedon | 3.2 | - | - | - | - | 0.00 | 0.0 | 63% |
| rom_right | 3.1 | 1.23 | 0.47 | - | - | 0.15 | 0.0 | 42% |
| rom_left | 2.2 | 0.85 | 2.16 | - | - | 0.32 | 0.0 | 27% |
| mac_left | 1.4 | 0.34 | 0.03 | - | 1.52 | 0.23 | 0.0 | 20% |

### Waterloo, 18 June 1815 (waterloo): fidelity 74.8

Runs: 4. Score without the contact and physical aspects: 77.5. Share of the score from checks that never vary with the seed: 48%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 47.2 | `█████████···········` | 3 | 15 | 9.7 |
| contact | 53.7 | `██████████▌·········` | 3 | 10 | 8.5 |
| physical | 91.5 | `██████████████████··` | 2 | 7 | 1.0 |
| objective | 85.9 | `█████████████████···` | 3 | 6 | 2.6 |
| event | 94.0 | `██████████████████▌·` | 2 | 11 | 0.7 |
| losses | 89.3 | `█████████████████▌··` | 2 | 10 | 1.3 |
| leaders | 36.2 | `███████·············` | 0.33 (2) | 1 | 1.3 |
| position | 100.0 | `████████████████████` | 1 (2) | 1 | 0.0 |
| setup | 94.9 | `██████████████████▌·` | 0 | 5 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | objective | `hougoumont_held` | 0.50 |  | held by side index 0 (expected al) |
| 1.7 | contact | `k_heavies` | 0.27 | timing 3.11 | no contact in 11:00-21:00 (expected 14:15) |
| 1.4 | contact | `k_plancenoit` | 0.06 | timing 3.84 | engaged 0/91 min of 18:00-19:30 (first contact never) |
| 1.4 | contact | `k_hougoumont_day` | 0.09 | timing 3.21 | engaged 211/301 min of 12:00-17:00 (first contact 11:32) |
| 1.3 | leaders | `picton_killed` | 0.36 |  | at 15:19 (expected 13:30-14:30) |
| 1.2 | disposition | `dp_milhaud_squares` | 0.06 | facing 0.88, pos 6.75 | pos (4224,2843) vs (3450,2050), facing 336 vs 0 |
| 1.2 | disposition | `dp_donzelot_ridge` | 0.07 | pos 3.88 | only fugitives: pos (4452,2534) vs (4470,2120) |
| 1.1 | disposition | `dp_marcognet_ridge` | 0.13 | facing 1.75, pos 2.27, spread 1.94 | pos (4812,2025) vs (4850,2120), facing 289 vs 0, spread 18 deg |
| 1.0 | physical | `phys_facing` | 0.19 | share 1.84 | 17.1% of 20494 (tolerance 10%) |
| 1.0 | contact | `k_cav_squares` | 0.56 | timing 1.17 | first contact 16:06 (expected 15:55) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| donzelot | 3.8 | 3.88 | - | - | - | 2.07 | 0.0 | 66% |
| marcognet | 3.8 | 2.27 | 1.75 | - | - | 2.07 | 0.0 | 22% |
| quiot | 3.1 | 1.06 | - | - | - | 2.22 | 0.0 | 66% |
| union | 3.1 | 2.40 | 0.16 | - | - | 1.98 | 0.0 | 20% |
| milhaud | 2.7 | 6.75 | 0.88 | - | - | 1.00 | 0.0 | 65% |
| household | 2.6 | 2.10 | 0.47 | - | - | 3.11 | 0.0 | 36% |
| bulow | 2.5 | 2.04 | 0.12 | - | - | 2.00 | 0.0 | 28% |
| picton | 2.2 | - | - | - | - | 1.03 | 0.0 | 49% |

### Cowpens, 17 January 1781 (cowpens): fidelity 74.9

Runs: 4. Score without the contact and physical aspects: 74.8. Share of the score from checks that never vary with the seed: 51%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 31.9 | `██████··············` | 3 | 8 | 13.6 |
| contact | 65.0 | `█████████████·······` | 3 | 9 | 7.0 |
| physical | 90.3 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| event | 92.0 | `██████████████████··` | 2 | 3 | 1.1 |
| losses | 84.3 | `████████████████▌···` | 2 | 6 | 2.1 |
| setup | 99.3 | `███████████████████▌` | 0 | 4 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.1 | disposition | `dp_washington_br_right` | 0.17 | pos 3.62 | pos (1116,1771) vs (1450,1000) |
| 2.0 | disposition | `dp_howard_charges` | 0.22 | facing 1.20, pos 3.22 | pos (1144,790) vs (1185,880), facing 217 vs 180 |
| 1.9 | disposition | `dp_brline_on_howard` | 0.23 | facing 0.94, pos 3.24, spread 1.13 | pos (1156,1003) vs (1200,925), facing 30 vs 0, spread 24 deg |
| 1.9 | disposition | `dp_militia_br_left` | 0.23 | pos 1.86 | pos (1044,1093) vs (900,920) |
| 1.8 | contact | `k_dragoons_rifles` | 0.06 | timing 3.95 | no contact in 06:45-08:15 (expected 06:52) |
| 1.7 | disposition | `dp_71st_on_right` | 0.30 | facing 3.05, pos 1.94 | pos (987,809) vs (960,900), facing 70 vs 20 |
| 1.7 | disposition | `dp_militia_retired_left` | 0.32 | pos 1.52 | pos (1225,883) vs (1420,760) |
| 1.4 | contact | `k_line_howard` | 0.25 | timing 2.17 | engaged 3/18 min of 07:25-07:42 (first contact 07:39) |
| 1.4 | disposition | `dp_howard_holds_rise` | 0.43 | facing 0.85, front 0.37, pos 1.05, spread 1.90 | pos (1182,850) vs (1185,850), facing 156 vs 180, front 277 vs 300, spread 20 deg |
| 1.3 | physical | `phys_facing` | 0.08 | share 2.38 | 22.5% of 632 (tolerance 10%) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| howard | 7.5 | 2.13 | 1.02 | 0.37 | - | 1.80 | 0.0 | 36% |
| brline | 5.2 | 2.44 | 0.52 | 0.85 | - | 1.03 | 0.0 | 18% |
| militia | 4.7 | 1.69 | - | - | - | 1.23 | 0.0 | 42% |
| drag_r | 3.9 | - | - | - | - | 2.31 | 0.0 | 28% |
| 71st | 3.7 | 1.94 | 3.05 | - | - | 1.61 | 0.0 | 133% |
| washington | 2.7 | 3.62 | - | - | - | 0.64 | 0.0 | 81% |
| rifles | 1.8 | - | - | - | - | 2.10 | 0.0 | 0% |
| drag_l | 1.8 | - | - | - | - | 3.95 | 0.0 | 19% |

### Austerlitz, 2 December 1805 (austerlitz): fidelity 75.7

Runs: 4. Score without the contact and physical aspects: 81.7. Share of the score from checks that never vary with the seed: 51%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 63.0 | `████████████▌·······` | 3 | 15 | 7.4 |
| contact | 45.8 | `█████████···········` | 3 | 9 | 10.8 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 92.8 | `██████████████████▌·` | 3 | 7 | 1.4 |
| event | 93.4 | `██████████████████▌·` | 2 | 7 | 0.9 |
| losses | 81.6 | `████████████████····` | 2 | 8 | 2.4 |
| setup | 99.8 | `███████████████████▌` | 0 | 2 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.7 | contact | `k_rguard` | 0.06 | timing 2.79 | first contact 11:36 (expected 13:00) |
| 1.8 | contact | `k_vandamme` | 0.06 | timing 4.00 | first contact 13:28 (expected 09:30) |
| 1.6 | contact | `k_telnitz` | 0.42 | timing 1.31 | first contact 07:33 (expected 08:00) |
| 1.4 | contact | `k_friant` | 0.29 | timing 2.65 | first contact 08:18 (expected 10:00) |
| 1.3 | physical | `phys_facing` | 0.06 | share 2.98 | 28.7% of 12580 (tolerance 10%) |
| 1.3 | losses | `austerlitz_fr_captured` | 0.22 |  | 0.052 (band 0.006-0.012) |
| 1.2 | contact | `k_rapp` | 0.35 | timing 1.96 | first contact 12:36 (expected 13:15) |
| 1.2 | contact | `k_sokolnitz` | 0.38 | timing 1.39 | first contact 09:11 (expected 08:30) |
| 1.1 | disposition | `dp_rguard_counter` | 0.37 | facing 1.99, pos 0.52 | pos (8004,5382) vs (8000,5500), facing 308 vs 245 |
| 1.1 | objective | `telnitz_french` | 0.50 |  | held by side index 1 (expected fr) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| vandamme | 5.9 | 0.61 | 0.50 | - | - | 2.64 | 0.0 | 52% |
| col1 | 4.8 | 0.94 | 1.52 | - | - | 1.70 | 0.0 | 52% |
| rguard_inf | 4.3 | 0.52 | 1.99 | - | - | 2.79 | 0.0 | 113% |
| col2 | 3.7 | 1.05 | 0.51 | - | - | 1.72 | 0.0 | 65% |
| col3 | 3.4 | - | - | - | - | 1.72 | 0.0 | 72% |
| col4 | 3.3 | 0.90 | 1.02 | - | - | 1.41 | 0.0 | 26% |
| legrand_tel | 2.7 | 1.83 | 0.50 | - | - | 1.31 | 0.0 | 27% |
| st_hilaire | 2.2 | 1.74 | 1.04 | - | - | 0.67 | 0.0 | 93% |

### Thermopylae, 480 BC (day 3: Leonidas' last stand) (thermopylae): fidelity 77.9

Runs: 4. Score without the contact and physical aspects: 74.0. Share of the score from checks that never vary with the seed: 50%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 43.7 | `████████▌···········` | 3 | 10 | 10.2 |
| contact | 81.3 | `████████████████····` | 3 | 8 | 3.4 |
| physical | 95.4 | `███████████████████·` | 2 | 7 | 0.6 |
| objective | 89.8 | `█████████████████▌··` | 3 | 5 | 1.9 |
| event | 90.1 | `██████████████████··` | 3 | 3 | 1.8 |
| losses | 58.0 | `███████████▌········` | 1 | 6 | 2.5 |
| leaders | 81.2 | `████████████████····` | 1.5 (3) | 1 | 1.7 |
| setup | 99.7 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.8 | event | `phocians_routed` | 0.61 |  | at 07:21 (expected 06:00-07:00) |
| 1.7 | contact | `k_hydarnes_rear` | 0.40 | timing 1.61 | first contact 09:53 (expected 10:30) |
| 1.7 | leaders | `leonidas_killed` | 0.81 |  | at 09:39 (expected 09:15-12:00) |
| 1.7 | objective | `kolonos_stand` | 0.50 |  | held by side index 1 (expected greek) |
| 1.6 | disposition | `th_d4_hydarnes` | 0.10 | pos 2.74 | pos (2592,857) vs (2100,360) |
| 1.5 | disposition | `th_d3_hydarnes` | 0.17 | facing 3.45, pos 1.45 | pos (2448,802) vs (2300,380), facing 332 vs 270 |
| 1.3 | disposition | `th_d4_spartans` | 0.26 | pos 3.91 | only fugitives: pos (2202,400) vs (1950,356) |
| 1.3 | disposition | `th_d2_thebans` | 0.28 | facing 2.46, pos 0.36 | pos (1119,296) vs (1200,356), facing 220 vs 270 |
| 1.3 | disposition | `th_d2_spartans` | 0.31 | facing 2.39, pos 0.20 | pos (1144,351) vs (1200,356), facing 234 vs 270 |
| 1.3 | disposition | `th_d2_persians` | 0.31 | facing 4.42, pos 0.42 | pos (1145,382) vs (1050,350), facing 40 vs 90 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| spartans | 8.0 | 1.79 | 2.39 | - | - | 0.94 | 0.0 | 53% |
| hydarnes | 5.3 | 2.09 | 3.45 | - | - | 0.78 | 0.0 | 12% |
| thespians | 5.0 | 0.36 | 1.50 | - | - | 0.94 | 0.0 | 66% |
| phocians | 2.3 | 0.02 | - | - | - | 0.37 | 0.0 | 56% |
| wave2 | 1.7 | 0.42 | 4.42 | - | - | 0.44 | 0.0 | 24% |
| archers | 1.5 | 1.43 | 0.47 | - | - | 1.27 | 0.0 | 17% |
| thebans | 1.4 | 0.36 | 2.46 | - | - | 0.00 | 0.0 | 19% |
| wave1 | 0.5 | - | - | - | - | 0.44 | 0.0 | 13% |

### Zama, October 202 BC (zama): fidelity 78.2

Runs: 4. Score without the contact and physical aspects: 76.7. Share of the score from checks that never vary with the seed: 47%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 44.2 | `████████▌···········` | 3 | 12 | 10.9 |
| contact | 70.5 | `██████████████······` | 3 | 10 | 5.8 |
| physical | 97.6 | `███████████████████▌` | 2 | 7 | 0.3 |
| objective | 90.6 | `██████████████████··` | 3 | 2 | 1.8 |
| event | 96.6 | `███████████████████·` | 1 | 6 | 0.2 |
| losses | 79.2 | `███████████████▌····` | 2 | 7 | 2.7 |
| leaders | 100.0 | `████████████████████` | 1.3 (2) | 2 | 0.0 |
| setup | 98.6 | `███████████████████▌` | 0 | 13 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.8 | objective | `car_breaks` | 0.81 |  | at 09:15 (expected 07:45-10:30) |
| 1.7 | contact | `k_cav_rear` | 0.31 | timing 2.56 | first contact 08:56 (expected 09:30) |
| 1.5 | disposition | `zd0930_rom_cav_l` | 0.06 | pos 5.18 | only fugitives: pos (2990,1331) vs (3300,2400) |
| 1.5 | disposition | `zd0930_rom_cav_r` | 0.06 |  | nothing of the command standing |
| 1.5 | contact | `k_cav_away` | 0.06 | timing 3.90 | in contact 65 min of 07:30-09:10 (first at 07:31) |
| 1.4 | disposition | `zd0830_rom_tri_e` | 0.14 | facing 0.24, pos 2.80 | pos (3300,1388) vs (3800,2050), facing 186 vs 180 |
| 1.4 | disposition | `zd0830_rom_tri_w` | 0.15 | facing 0.24, pos 2.76 | pos (2300,1388) vs (1800,2050), facing 174 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_e` | 0.15 | facing 0.19, pos 2.76 | pos (3300,1438) vs (3600,2050), facing 186 vs 180 |
| 1.4 | disposition | `zd0830_rom_prin_w` | 0.15 | facing 0.22, pos 2.73 | pos (2300,1438) vs (2000,2050), facing 174 vs 180 |
| 1.0 | contact | `k_vets_clash` | 0.61 | timing 0.97 | first contact 08:33 (expected 08:45) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| car_vets | 5.4 | 0.96 | 0.02 | - | - | 1.66 | 0.0 | 3% |
| rom_cav_r | 5.1 | 1.53 | 3.52 | - | - | 2.39 | 0.0 | 0% |
| rom_cav_l | 5.1 | 5.18 | 3.75 | - | - | 2.37 | 0.0 | 29% |
| rom_hast | 3.7 | 1.07 | 0.57 | - | - | 0.51 | 0.0 | 21% |
| rom_tri_e | 2.9 | 2.80 | 0.24 | - | - | 0.91 | 0.0 | 8% |
| rom_tri_w | 2.9 | 2.76 | 0.24 | - | - | 0.91 | 0.0 | 1% |
| rom_prin_e | 2.9 | 2.76 | 0.19 | - | - | 0.91 | 0.0 | 5% |
| rom_prin_w | 2.8 | 2.73 | 0.22 | - | - | 0.91 | 0.0 | 2% |

### Marathon, 490 BC (marathon): fidelity 79.0

Runs: 4. Score without the contact and physical aspects: 76.4. Share of the score from checks that never vary with the seed: 49%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 73.9 | `██████████████▌·····` | 3 | 10 | 4.8 |
| contact | 81.0 | `████████████████····` | 3 | 7 | 3.5 |
| physical | 90.8 | `██████████████████··` | 2 | 7 | 1.1 |
| objective | 100.0 | `████████████████████` | 3 | 3 | 0.0 |
| event | 79.7 | `███████████████▌····` | 2 | 5 | 2.5 |
| losses | 58.9 | `███████████▌········` | 3 | 6 | 7.5 |
| leaders | 25.0 | `█████···············` | 0.33 (2) | 1 | 1.5 |
| setup | 99.4 | `███████████████████▌` | 0 | 3 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.2 | losses | `mar_pers_killed` | 0.41 |  | 0.080 (band 0.22-0.3) |
| 1.8 | event | `centre_broken` | 0.25 |  | never (expected 07:20-08:30) |
| 1.8 | contact | `k_wings_let_go` | 0.22 | timing 1.73 | in contact 26 min of 08:00-08:25 (first at 07:59) |
| 1.6 | disposition | `mar_d3_right` | 0.13 | facing 2.53, pos 1.36 | pos (1863,784) vs (1600,1000), facing 4 vs 250 |
| 1.6 | losses | `mar_greek_killed` | 0.36 |  | 0.002 (band 0.012-0.03) |
| 1.5 | leaders | `callimachus` | 0.25 |  | never (expected 07:25-09:30) |
| 1.5 | disposition | `mar_d3_left` | 0.17 | facing 2.48, pos 0.99 | pos (975,785) vs (1130,1000), facing 0 vs 110 |
| 1.4 | losses | `ratio` | 0.45 |  | 102.743 (band 12-60) |
| 1.3 | losses | `greek_losses_floor` | 0.46 |  | 0.002 (band 0.006-0.05) |
| 1.1 | physical | `phys_facing` | 0.13 | share 2.04 | 20.0% of 1497 (tolerance 10%) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| athens_right | 5.8 | 0.49 | 1.40 | - | - | 0.83 | 0.0 | 91% |
| athens_centre | 2.5 | - | - | - | - | 0.34 | 0.0 | 138% |
| athens_left | 2.4 | 0.55 | 2.48 | - | - | 0.37 | 0.0 | 75% |
| persian_e | 2.3 | - | - | - | - | 0.99 | 0.0 | 17% |
| persian_centre | 2.1 | 1.21 | 0.16 | - | - | 0.39 | 0.0 | 37% |
| greek_army | 1.1 | 0.71 | 0.02 | 0.18 | - | 0.31 | 0.0 | 92% |
| plataeans | 0.9 | 0.09 | 0.42 | - | - | 0.37 | 0.0 | 62% |
| persian_army | 0.3 | 0.01 | 0.07 | 0.24 | - | 0.31 | 0.0 | 26% |

### Pharsalus, 9 August 48 BC (pharsalus): fidelity 81.0

Runs: 4. Score without the contact and physical aspects: 84.4. Share of the score from checks that never vary with the seed: 52%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 73.9 | `██████████████▌·····` | 3 | 11 | 4.9 |
| contact | 57.8 | `███████████▌········` | 3 | 8 | 7.9 |
| physical | 97.3 | `███████████████████·` | 2 | 7 | 0.3 |
| objective | 94.6 | `██████████████████▌·` | 3 | 3 | 1.0 |
| event | 95.0 | `███████████████████·` | 3 | 9 | 0.9 |
| losses | 46.8 | `█████████···········` | 1 | 5 | 3.3 |
| leaders | 90.6 | `██████████████████··` | 1 | 5 | 0.6 |
| setup | 99.9 | `███████████████████▌` | 0 | 9 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.1 | contact | `k_fourth_horse` | 0.27 | timing 1.61 | first contact 07:16 (expected 07:40) |
| 1.9 | contact | `k_fourth_left_rear` | 0.37 | timing 1.87 | first contact 08:28 (expected 08:00) |
| 1.6 | disposition | `ph0930_pom_c2` | 0.06 | pos 6.86 | only fugitives: pos (1507,617) vs (1510,1800) |
| 1.3 | contact | `k_third_in` | 0.33 | timing 1.50 | first contact 07:43 (expected 08:05) |
| 1.3 | disposition | `ph0800_cae_fourth` | 0.22 | facing 1.88, pos 1.99 | pos (2212,1823) vs (2350,1700), facing 347 vs 210 |
| 1.2 | losses | `pom_killed` | 0.42 |  | 1923.088 (band 6000-15000) |
| 1.0 | objective | `cae_wins` | 0.88 |  | winner cae (expected cae) |
| 0.9 | contact | `k_lines_first` | 0.69 | timing 0.86 | first contact 07:07 (expected 07:20) |
| 0.9 | losses | `cae_killed` | 0.58 |  | 1723.016 (band 200-1200) |
| 0.7 | event | `fourth_line_holds` | 0.62 |  | at 08:05 (expected not in start-end) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| cae_fourth | 6.7 | 1.99 | 1.88 | - | - | 1.43 | 0.0 | 106% |
| pom_l1 | 4.2 | 0.01 | 0.11 | - | - | 1.06 | 0.0 | 10% |
| pom_cav | 3.2 | 0.88 | - | - | - | 1.18 | 0.0 | 48% |
| cae_third | 2.5 | 0.74 | 0.03 | - | - | 1.07 | 0.0 | 43% |
| pom_c1 | 2.3 | 0.01 | 0.03 | - | - | 0.79 | 0.0 | 6% |
| pom_r1 | 2.3 | 0.01 | 0.29 | - | - | 0.79 | 0.0 | 6% |
| pom_l2 | 1.9 | - | - | - | - | 1.87 | 0.0 | 12% |
| pom_c2 | 1.6 | 6.86 | - | - | - | - | 0.0 | 4% |

### Gaugamela, 1 October 331 BC (gaugamela): fidelity 82.7

Runs: 4. Score without the contact and physical aspects: 87.2. Share of the score from checks that never vary with the seed: 54%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 68.9 | `█████████████▌······` | 3 | 7 | 6.2 |
| contact | 62.8 | `████████████▌·······` | 3 | 9 | 7.4 |
| physical | 90.1 | `██████████████████··` | 2 | 7 | 1.3 |
| objective | 100.0 | `████████████████████` | 3 | 4 | 0.0 |
| event | 91.1 | `██████████████████··` | 2 | 7 | 1.2 |
| losses | 83.2 | `████████████████▌···` | 1 | 8 | 1.1 |
| leaders | 100.0 | `████████████████████` | 1 (3) | 1 | 0.0 |
| setup | 99.1 | `███████████████████▌` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 2.9 | disposition | `gau_d0745_mac_comp` | 0.22 | pos 2.28 | pos (4344,1410) vs (3950,1800) |
| 1.8 | disposition | `gau_d0745_per_right` | 0.26 | pos 1.65 | pos (1637,2436) vs (2300,2800) |
| 1.7 | contact | `k_chariots` | 0.13 | timing 2.00 | first contact 06:45 (expected 07:25) |
| 1.6 | contact | `k_second_baggage` | 0.20 | timing 3.25 | no contact in 06:30-12:30 (expected 08:05) |
| 1.3 | physical | `phys_facing` | 0.06 | share 3.57 | 36.2% of 2010 (tolerance 10%) |
| 1.0 | contact | `k_parmenion_pressed` | 0.49 | timing 1.21 | engaged 23/46 min of 07:45-08:30 (first contact 07:40) |
| 1.0 | contact | `k_mazaeus_first` | 0.66 | timing 0.87 | first contact 07:13 (expected 07:35) |
| 1.0 | event | `gap` | 0.37 |  | at 06:44 (expected 07:15-09:00) |
| 0.9 | contact | `k_wedge_darius` | 0.69 | timing 0.84 | first contact 07:26 (expected 07:45) |
| 0.7 | contact | `k_flank_guard` | 0.67 | timing 0.87 | first contact 06:59 (expected 07:15) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| mac_comp | 5.6 | 2.28 | - | - | - | 1.42 | 0.0 | 72% |
| per_right | 3.9 | 1.65 | - | - | - | 1.04 | 0.0 | 1789% |
| mac_phalanx | 2.4 | 0.56 | 0.91 | - | - | 1.03 | 0.0 | 68% |
| per_chariots_l | 2.3 | - | - | - | - | 2.00 | 0.0 | 0% |
| mac_left | 2.3 | 0.41 | - | - | - | 1.04 | 0.0 | 67% |
| mac_light | 1.7 | - | - | - | - | 2.00 | 0.0 | 0% |
| per_chariots_c | 1.7 | - | - | - | - | 2.00 | 0.0 | 0% |
| per_left | 1.7 | 0.54 | - | - | - | 0.78 | 0.0 | 116% |

### Pydna, 22 June 168 BC (pydna): fidelity 84.9

Runs: 4. Score without the contact and physical aspects: 81.9. Share of the score from checks that never vary with the seed: 55%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 65.2 | `█████████████·······` | 3 | 8 | 6.9 |
| contact | 90.3 | `██████████████████··` | 3 | 7 | 1.9 |
| physical | 91.9 | `██████████████████··` | 2 | 7 | 1.1 |
| objective | 100.0 | `████████████████████` | 3 | 2 | 0.0 |
| event | 85.0 | `█████████████████···` | 1.7 (2) | 2 | 1.6 |
| losses | 74.6 | `██████████████▌·····` | 2 | 11 | 3.3 |
| leaders | 100.0 | `████████████████████` | 0.33 (2) | 1 | 0.0 |
| position | 79.8 | `███████████████▌····` | 0.17 (1) | 1 | 0.2 |
| setup | 97.3 | `███████████████████·` | 0 | 7 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.7 | disposition | `pd1610_leg1` | 0.30 | facing 0.23, pos 2.19 | pos (2127,2903) vs (1786,2650), facing 350 vs 0 |
| 1.7 | disposition | `pd1610_leg2` | 0.33 | facing 0.48, pos 2.01 | pos (2557,2914) vs (2254,2650), facing 350 vs 0 |
| 1.6 | event | `cav_never` | 0.62 |  | at 15:47 (expected not in start-end) |
| 1.4 | disposition | `pd1600_rom_pael` | 0.45 | pos 1.26 | pos (3213,2717) vs (3300,2950) |
| 1.1 | physical | `phys_facing` | 0.23 | share 1.74 | 16.0% of 7382 (tolerance 10%) |
| 0.9 | contact | `k_cav_never` | 0.74 | timing 0.78 | in contact 1 min of 14:30-18:00 (first at 16:35) |
| 0.7 | losses | `pyd_rom_killed` | 0.39 |  | 0.016 (band 0.002-0.005) |
| 0.6 | contact | `k_river` | 0.74 | timing 0.77 | first contact 15:05 (expected 14:50) |
| 0.6 | losses | `pael_hurt` | 0.06 |  | 0.002 (band 0.06-) |
| 0.6 | disposition | `pd1550_mac_agema` | 0.78 | facing 0.07, pos 0.90 | pos (3119,2777) vs (3126,2720), facing 176 vs 180 |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| rom_pael | 2.6 | 1.26 | - | - | - | 0.26 | 0.0 | 24% |
| mac_cav | 2.6 | - | - | - | - | 0.78 | 0.0 | 68% |
| leg1 | 2.0 | 2.19 | 0.23 | - | - | 0.18 | 0.0 | 22% |
| leg2 | 1.9 | 2.01 | 0.48 | - | - | 0.18 | 0.0 | 20% |
| mac_agema | 1.3 | 0.68 | 0.10 | - | - | 0.13 | 0.0 | 120% |
| mac_pc | 1.1 | 0.93 | 0.01 | - | - | 0.31 | 0.0 | 88% |
| roman | 0.9 | - | - | - | - | 0.39 | 0.0 | 21% |
| mac_pr | 0.7 | 1.00 | 0.02 | - | - | 0.18 | 0.0 | 124% |

### Agincourt, 25 October 1415 (agincourt): fidelity 87.2

Runs: 4. Score without the contact and physical aspects: 88.2. Share of the score from checks that never vary with the seed: 66%.

| aspect | closeness | | weight (set) | checks | points lost |
|---|---|---|---|---|---|
| disposition | 77.1 | `███████████████·····` | 3 | 9 | 4.3 |
| contact | 76.7 | `███████████████·····` | 3 | 9 | 4.4 |
| physical | 97.5 | `███████████████████▌` | 2 | 7 | 0.3 |
| objective | 100.0 | `████████████████████` | 3 | 2 | 0.0 |
| event | 100.0 | `████████████████████` | 2 | 6 | 0.0 |
| losses | 89.0 | `█████████████████▌··` | 2 | 5 | 1.4 |
| leaders | 55.0 | `███████████·········` | 0.83 (1) | 3 | 2.4 |
| setup | 99.8 | `███████████████████▌` | 0 | 6 | 0.0 |

Top issues (points of fidelity lost; "measured" is the median run):

| pts | aspect | checkpoint | closeness | z | measured |
|---|---|---|---|---|---|
| 1.6 | leaders | `dalbret_killed` | 0.25 |  | never (expected 11:10-13:30) |
| 1.5 | disposition | `disp_en_1230` | 0.15 | facing 0.35, pos 3.12 | pos (1014,899) vs (1000,1180), facing 350 vs 0 |
| 1.5 | contact | `k_archers_melee` | 0.15 | timing 1.95 | first contact 10:56 (expected 11:35) |
| 1.3 | contact | `k_rear_charge` | 0.24 | timing 2.67 | first contact 11:49 (expected 12:30) |
| 1.0 | disposition | `disp_rear_1145` | 0.46 | facing 4.60, pos 0.34 | pos (954,618) vs (1000,470), facing 172 vs 180 |
| 1.0 | disposition | `disp_main_1145` | 0.47 | facing 2.74, pos 2.08 | pos (1063,1175) vs (1000,1140), facing 164 vs 180 |
| 0.9 | losses | `fr_killed_total` | 0.57 |  | 0.177 (band 0.3-0.5) |
| 0.9 | contact | `k_van_ma_first` | 0.65 | timing 0.92 | first contact 10:57 (expected 11:10) |
| 0.8 | leaders | `york_killed` | 0.25 |  | never (expected 11:15-13:30) |
| 0.4 | losses | `fr_captured_total` | 0.81 |  | 0.044 (band 0.05-0.17) |

Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):

| command | pts | pos | facing | front | depth | contact | hard | facing away |
|---|---|---|---|---|---|---|---|---|
| english | 3.3 | 1.15 | 0.15 | 0.14 | - | 0.98 | 0.0 | 15% |
| vanguard | 3.1 | 0.22 | 0.05 | 0.71 | - | 0.93 | 0.0 | 15% |
| main | 2.6 | 2.08 | 2.74 | - | - | 1.11 | 0.0 | 38% |
| eng_ma_r | 1.9 | - | - | - | - | 0.60 | 0.0 | 15% |
| eng_arch_w | 1.8 | 0.11 | 0.00 | - | - | 0.68 | 0.0 | 16% |
| eng_arch_e | 1.8 | 0.11 | 0.00 | - | - | 0.68 | 0.0 | 15% |
| eng_wedge_e | 1.8 | - | - | - | - | 0.68 | 0.0 | 3% |
| eng_wedge_w | 1.8 | - | - | - | - | 0.68 | 0.0 | 13% |

