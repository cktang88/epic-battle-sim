# Script audit: hard-coded times in scenario scripts

Rule (project owner): a hard-coded time is allowed only for an order a commander actually gave (his pre-battle plan, or an order issued during the battle), and only when a source gives or reasonably implies that time. Anything that was not ordered (a unit routing, rallying, breaking, returning from a pursuit, giving way, the consequence of a misunderstood order) must be emergent. It must never be scripted at a time.

Scope: every `script` entry in `scenarios/*.json` (not `scenarios/tests`, not `heldout/`). Each entry was checked against its own `note`, the scenario `description`, `docs/research/conduct/<battle>.md` and, where cited, `docs/research/battles/*.md`.

## Classes

- **A**: an order or plan whose time is sourced or reasonably implied. Kept. For ancient battles with no clock times, an order issued at the sim start (the opening move of the plan) counts as A: it claims no clock time. `[implied]` marks a time that falls inside a sourced window but is not itself stated.
- **B**: an order whose trigger should be something the commander could observe. The fix is to remove any unsourced `after` fallback and keep the observable condition, or to replace a bare unsourced time with an observable condition. B entries that were already purely observable were left alone ("already observable").
- **C**: an entry that scripts an unplanned outcome. It is converted to emergent behaviour, or flagged where the engine cannot express it.

Counts: A = 165, B = 130, C = 3 (total 298). Entries changed: B 53, C 2; no class-A entry was changed. Of the B entries, 69 were already purely observable (no action) and 8 were kept but flagged (see below).

## Fidelity before and after

`battlesim eval <scenario> --runs 12`, BATTLE FIDELITY line. Both columns were run with the same frozen copy of `target/release/battlesim`. Another session was editing `crates/sim/src/{combat,sim,world}.rs` and rebuilding during this audit, and Agincourt moved from 62.2% to 57.0% between two builds with no scenario change. So compare these numbers only with each other, not with figures from other builds. "Before" was run on a pristine copy of the scenarios.

| Battle | Entries | Changed | Before | After |
|---|---|---|---|---|
| agincourt | 18 | 3 | 57.0% | 57.0% |
| austerlitz | 34 | 6 | 77.5% | 78.5% |
| cannae | 14 | 2 | 59.9% | 56.4% |
| cowpens | 11 | 2 | 79.9% | 79.9% |
| cynoscephalae | 11 | 3 | 61.0% | 61.0% |
| gaugamela | 28 | 12 | 72.9% | 76.7% |
| hastings | 19 | 5 | 69.0% | 65.9% |
| hydaspes | 27 | 9 | 87.0% | 86.4% |
| leuctra | 15 | 0 | not run (unchanged) | - |
| marathon | 12 | 0 | not run (unchanged) | - |
| pydna | 10 | 3 | 82.8% | 82.8% |
| thermopylae | 14 | 0 | not run (unchanged) | - |
| waterloo | 63 | 3 | not measured | not measured |
| zama | 22 | 7 | 89.9% | 89.3% |

Waterloo was not measured. Both `eval --runs 12` jobs were still running after 2 h (about 130 CPU-min each) and were stopped at the tool's time limit. Its edits only remove three `after` fallbacks (Union and Household brigades at 14:15, I Corps re-forming at 15:20). A single-seed order-timing comparison was also started, but it had not finished after 40 min and was stopped.

Notes on the larger moves:
- **Cannae**: the Libyan wheel no longer has the `engaged centre + after 07:15` branch. It now fires on `fatigue_above car_centre 0.5` (the salient is worn and giving ground, CN-4), at about 07:25 instead of 07:17. Thresholds of 0.3 and 0.4 gave the same result (56.5% and 57.0%), so the drop is the cost of removing the unsourced time, not a badly tuned trigger.
- **Hastings**: the cavalry now goes in when its own division's infantry is engaged (about 09:55) instead of at 10:15. The earlier commitment costs about 3 points.
- **Gaugamela**: the order times now come from what happens in the run (the Sarissophoroi go in at 07:20 when the wedge engages; Mazaeus's order is now conditional), and fidelity rose.
- **Zama**: the timed "Laelius/Masinissa return from the pursuit and charge the rear" entries were removed, and both wings' doctrine changed from `pursuit: free` to `limited`. Total fidelity barely moves. But the rear-position checks are weak (zm_cav_l_rear_east 33%, zm_cav_r_rear_west 8%): a body that ends its pursuit returns to its standing order (attack the routed horse) and holds. It does not ride on to the enemy rear. See the engine gaps below.

## Engine gaps (needed features)

1. **No ammunition condition.** There is no `ammo_below` / `out_of_ammo` condition. The Agincourt archers' change to melee is still gated at an unsourced 11:15 plus `engaged`. The source trigger is running out of arrows (conduct §5.3). La Haye Sainte (falls "after its ammunition runs out", CW-10) has the same problem.
2. **No post-pursuit initiative.** After a limited pursuit, a body returns to its standing order. When that order's target has broken, the body just holds. It cannot "return to the fight and strike the nearest engaged enemy in flank or rear" (Zama 15.14.7, Livy 30.35; also Cannae's Hasdrubal). Issuing a follow-up order during the pursuit recalls the pursuers as soon as the courier arrives, because `apply_to_element` clears `charge`. So "pursue, then come back and attack X" cannot be written as one order either. A `then:` follow-on order, or a `pursuit_done` condition, would cover both.
3. **No misunderstood orders.** Cowpens: Howard's "refuse the right flank" was taken as "retire". The engine can only script the consequence (a withdraw order on `enemy_near`). A garbled-order mechanic would let the real order be scripted and the retreat emerge. The entry is kept and flagged.
4. **No condition on enemy cohesion or gaps.** Pydna (Paullus sends cohorts into the clefts, Plutarch 20.4), Gaugamela (Alexander drives at the gap left by the Persian left, Arrian 3.14.2) and Hydaspes (phalanx goes in once the Indian horse is disordered) all need something like `enemy_cohesion_below {command, value}` or `gap_in_line {command}`. As a stand-in they use `engaged` / `routed` plus an unsourced `at` gate.
5. **No "pushed back" condition.** Cynoscephalae ("Flamininus, seeing his left driven back") and Cannae ("the salient gives ground") need a measure of how far a command has been displaced from its position, e.g. `driven_back {command, dist}`. Without it, Cynoscephalae's right-wing attack still fires at its unsourced 09:10 gate.
6. **No relative delay.** There is no "N minutes after condition X first held" (e.g. `since {cond, min}`). Delays are therefore written as absolute `at` gates (Leuctra 13:07, Gaugamela 07:15, Agincourt 11:15).

## Remaining issue: unsourced `at` gates on conditional entries

`at` is the earliest time an entry can be issued. On many observable-trigger entries the `at` value is itself unsourced. When the condition becomes true before the gate, the gate is what actually sets the time. In a seed-1 check this was true for, among others: Cynoscephalae 7-9 (09:10/09:15), Gaugamela 5-7, 12, 23, Hastings 11-12, Hydaspes 18-19, 23, Pydna 1-2, 6, Zama 7-13, 16, 18, and Cowpens 5. These gates do not force an outcome at a time, so they were not changed in this pass (to stay conservative). But they are hard-coded times in practice. Most need gap 4, 5 or 6 before they can be removed without the order firing too early.

Flagged but kept: Waterloo 5 (Bachelu at 14:30: Brown has him at c.16:00-18:00, and the sources give no observable trigger), Cowpens 6 (gap 3), Cowpens 8 (the militia's rally is emergent; its return is Pickens's order at a relative time, T+32), and Agincourt 14-17 (gap 1).

## Every entry

Index = position in the scenario's `script` array before the edit (Zama 20-21 are now deleted). Trigger = the `when` before the edit.

| Battle | # | To | At | Trigger (before) | Class | Source for the time | Action |
|---|---|---|---|---|---|---|---|
| agincourt | 0 | `eng_arch_w` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 1 | `eng_ma_l` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 2 | `eng_wedge_w` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 3 | `eng_ma_c` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 4 | `eng_wedge_e` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 5 | `eng_ma_r` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 6 | `eng_arch_e` | 10:32 | - | A | Barker p.290 (~3 h standoff after sunrise), Mortimer pp.436-439 (advance to ~300 yd); conduct §4.3 | keep |
| agincourt | 7 | `cav_w` | 10:30 | `{"enemy_near":{"command":"cav_w","dist":330}}` | A | plan (Gesta: mounted companies to break the archers); `at` = sim start; trigger enemy_near (CP-A3) | keep |
| agincourt | 8 | `cav_e` | 10:30 | `{"enemy_near":{"command":"cav_e","dist":330}}` | A | plan (Gesta: mounted companies to break the archers); `at` = sim start; trigger enemy_near (CP-A3) | keep |
| agincourt | 9 | `xb_w` | 10:30 | `{"enemy_near":{"command":"xb_w","dist":330}}` | A | plan (Gesta: mounted companies to break the archers); `at` = sim start; trigger enemy_near (CP-A3) | keep |
| agincourt | 10 | `xb_e` | 10:30 | `{"enemy_near":{"command":"xb_e","dist":330}}` | A | plan (Gesta: mounted companies to break the archers); `at` = sim start; trigger enemy_near (CP-A3) | keep |
| agincourt | 11 | `vanguard` | 10:36 | `{"any":[{"routed":{"command":"cav_w","frac":0.3}},{"routed":{"command":"cav_e","frac":0.3}},{"after":{"time":"10:55"}}]}` | B | none (doc §4.5: infantry timing [L], unverified) | removed `after` fallback; observable kept (cav_w/cav_e routed 30%) |
| agincourt | 12 | `main` | 10:36 | `{"any":[{"engaged":{"command":"vanguard"}},{"after":{"time":"11:15"}}]}` | B | none | removed `after` fallback; observable kept (vanguard engaged) |
| agincourt | 13 | `rear` | 10:36 | `{"any":[{"engaged":{"command":"main"}},{"after":{"time":"11:50"}}]}` | B | none | removed `after` fallback; observable kept (main engaged) |
| agincourt | 14 | `eng_arch_w` | 11:15 | `{"engaged":{"command":"eng_ma_c"}}` | B | none: doc §5.3 "no source gives when the ammunition ran out"; `at` 11:15 gate unsourced | kept (trigger engaged); flagged: real trigger is ammunition exhaustion, no such condition |
| agincourt | 15 | `eng_wedge_w` | 11:15 | `{"engaged":{"command":"eng_ma_c"}}` | B | none: doc §5.3 "no source gives when the ammunition ran out"; `at` 11:15 gate unsourced | kept (trigger engaged); flagged: real trigger is ammunition exhaustion, no such condition |
| agincourt | 16 | `eng_wedge_e` | 11:15 | `{"engaged":{"command":"eng_ma_c"}}` | B | none: doc §5.3 "no source gives when the ammunition ran out"; `at` 11:15 gate unsourced | kept (trigger engaged); flagged: real trigger is ammunition exhaustion, no such condition |
| agincourt | 17 | `eng_arch_e` | 11:15 | `{"engaged":{"command":"eng_ma_c"}}` | B | none: doc §5.3 "no source gives when the ammunition ran out"; `at` 11:15 gate unsourced | kept (trigger engaged); flagged: real trigger is ammunition exhaustion, no such condition |
| austerlitz | 0 | `kienmayer` | 07:00 | - | A | Weyrother disposition; columns moving from 07:00 (Wikipedia), first contact ~08:00 (CA-1) | keep |
| austerlitz | 1 | `col1` | 07:00 | - | A | Weyrother disposition; columns moving from 07:00 (Wikipedia), first contact ~08:00 (CA-1) | keep |
| austerlitz | 2 | `col2` | 07:35 | - | A | Weyrother disposition; columns moving from 07:00 (Wikipedia), first contact ~08:00 (CA-1) | keep |
| austerlitz | 3 | `col3` | 08:05 | - | A | Weyrother disposition; columns moving from 07:00 (Wikipedia), first contact ~08:00 (CA-1) | keep |
| austerlitz | 4 | `col4` | 08:15 | - | A | disposition; 4th Column descends ~08:00-09:00 (conduct §9.1) | keep |
| austerlitz | 5 | `liechtenstein` | 07:15 | - | A | disposition (5th Column, Liechtenstein) | keep |
| austerlitz | 6 | `kister` | 07:15 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 7 | `lochet` | 07:55 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 8 | `heudelet` | 08:35 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 9 | `bourcier` | 08:55 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 10 | `gudin_a` | 10:35 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 11 | `gudin_b` | 11:15 | - | A | Davout's forced march: on the Goldbach by ~08:00, full corps by ~11:00 (C-B5); arrival-paced | keep |
| austerlitz | 12 | `st_hilaire` | 08:45 | - | A | Napoleon's order ~09:00 after "less than twenty minutes, sire"; mist clears ~08:45 (Wikipedia, historyofwar) | keep |
| austerlitz | 13 | `vandamme` | 08:45 | - | A | Napoleon's order ~09:00 after "less than twenty minutes, sire"; mist clears ~08:45 (Wikipedia, historyofwar) | keep |
| austerlitz | 14 | `soult_arty` | 08:50 | - | A | Napoleon's order ~09:00 after "less than twenty minutes, sire"; mist clears ~08:45 (Wikipedia, historyofwar) | keep |
| austerlitz | 15 | `bernadotte` | 09:00 | - | A | general advance with the Pratzen attack ~09:00 (Wikipedia, historyofwar) | keep |
| austerlitz | 16 | `lannes` | 09:00 | - | A | general advance with the Pratzen attack ~09:00 (Wikipedia, historyofwar) | keep |
| austerlitz | 17 | `murat` | 09:00 | - | A | general advance with the Pratzen attack ~09:00 (Wikipedia, historyofwar) | keep |
| austerlitz | 18 | `oudinot` | 09:15 | - | A | general advance with the Pratzen attack ~09:00 (Wikipedia, historyofwar) | keep |
| austerlitz | 19 | `guard_foot` | 09:15 | - | A | general advance with the Pratzen attack ~09:00 (Wikipedia, historyofwar) | keep |
| austerlitz | 20 | `miloradovich` | 09:00 | `{"any":[{"enemy_near":{"command":"col4","dist":700}},{"after":{"time":"09:25"}}]}` | B | none | removed `after` fallback; observable kept (enemy_near col4 700 m) |
| austerlitz | 21 | `kollowrath` | 09:00 | `{"any":[{"enemy_near":{"command":"col4","dist":700}},{"after":{"time":"09:25"}}]}` | B | none | removed `after` fallback; observable kept (enemy_near col4 700 m) |
| austerlitz | 22 | `friant` | 10:15 | `{"after":{"time":"10:15"}}` | A | Friant counter-attacks Telnitz ~10:00 (historyofwar) | keep |
| austerlitz | 23 | `gudin` | 12:15 | `{"after":{"time":"12:15"}}` | A | Sokolnitz retaken 13:00-15:00; full corps by ~11:00 (C-B5, C-B6) [implied] | keep |
| austerlitz | 24 | `st_hilaire` | 12:00 | `{"after":{"time":"12:00"}}` | A | French centre-right turns on the Allied centre/left 11:00-13:00 (battles doc) [implied] | keep |
| austerlitz | 25 | `oudinot` | 11:30 | - | A | same window (11:00-13:00) [implied] | keep |
| austerlitz | 26 | `rguard_inf` | 11:20 | - | A | Russian Guard moving ~11:30 (historyofwar) | keep |
| austerlitz | 27 | `rguard_cav` | 11:50 | `{"any":[{"engaged":{"command":"rguard_inf"}},{"after":{"time":"12:15"}}]}` | B | none | removed `after` fallback; observable kept (rguard_inf engaged) |
| austerlitz | 28 | `guard_cav` | 12:10 | `{"any":[{"routed":{"command":"vandamme","frac":0.2}},{"engaged":{"command":"rguard_cav"}}]}` | B | - | already observable (no time fallback) |
| austerlitz | 29 | `bernadotte` | 12:20 | - | A | Guard fight 11:30-13:00 (historyofwar; CA-6) [implied] | keep |
| austerlitz | 30 | `nansouty` | 10:00 | - | B | none (Murat's charges answer the Allied horse; no time in conduct doc §3) | timed order replaced: `at` 09:00 (general advance) + enemy_near 600 m |
| austerlitz | 31 | `hautpoul` | 10:15 | - | B | none (Murat's charges answer the Allied horse; no time in conduct doc §3) | timed order replaced: `at` 09:00 (general advance) + enemy_near 600 m |
| austerlitz | 32 | `kellermann` | 10:30 | - | B | none (Murat's charges answer the Allied horse; no time in conduct doc §3) | timed order replaced: `at` 09:00 (general advance) + enemy_near 600 m |
| austerlitz | 33 | `liechtenstein` | 10:00 | `{"enemy_near":{"command":"liechtenstein","dist":500}}` | B | - | already observable (no time fallback) |
| cannae | 0 | `rom_vel` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 1 | `car_sling` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 2 | `car_cav_l` | 06:45 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 3 | `rom_cav_r` | 06:45 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 4 | `car_cav_r` | 06:45 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 5 | `rom_cav_l` | 06:45 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 6 | `rom_inf_r` | 06:40 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 7 | `rom_inf_c` | 06:40 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 8 | `rom_inf_l` | 06:40 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 3.113-115 sequence: light troops, horse, legions) | keep |
| cannae | 9 | `car_cav_l` | 06:50 | `{"routed":{"command":"rom_cav_r","frac":0.5}}` | B | - | already observable (no time fallback) (rom_cav_r routed) |
| cannae | 10 | `car_cav_l` | 07:00 | `{"all":[{"routed":{"command":"rom_cav_l","frac":0.5}}]}` | B | - | already observable (no time fallback) (rom_cav_l routed) |
| cannae | 11 | `car_lib_w` | 06:50 | `{"any":[{"zone_held":{"zone":"pocket","side":"rom"}},{"all":[{"engaged":{"command":"car_centre"}},{"after":{"time":"07:15"}}]}]}` | B | none: "Clock times are absent from every ancient source" (conduct §3) | removed all[engaged, after 07:15] branch; replaced with fatigue_above car_centre 0.5 (salient worn and giving ground, CN-4); zone_held pocket kept |
| cannae | 12 | `car_lib_e` | 06:50 | `{"any":[{"zone_held":{"zone":"pocket","side":"rom"}},{"all":[{"engaged":{"command":"car_centre"}},{"after":{"time":"07:15"}}]}]}` | B | none | as above |
| cannae | 13 | `car_cav_r` | 07:00 | `{"routed":{"command":"rom_cav_l","frac":0.5}}` | B | - | already observable (no time fallback) (rom_cav_l routed) |
| cowpens | 0 | `brline` | 06:55 | - | A | attack "about sunrise"/"around dawn" (NPS, JAR); conduct §4 | keep |
| cowpens | 1 | `drag_l` | 06:55 | - | A | attack "about sunrise"/"around dawn" (NPS, JAR); conduct §4 | keep |
| cowpens | 2 | `drag_r` | 06:55 | - | A | attack "about sunrise"/"around dawn" (NPS, JAR); conduct §4 | keep |
| cowpens | 3 | `drag_r` | 07:05 | `{"any":[{"routed":{"command":"militia","frac":0.25}},{"after":{"time":"07:14"}}]}` | B | none | removed `after` fallback; observable kept (militia routed 25%) |
| cowpens | 4 | `71st` | 07:08 | - | A | 71st advance T+25 (NPS, relative) [implied] | keep |
| cowpens | 5 | `washington` | 07:10 | `{"any":[{"engaged":{"command":"drag_r"}},{"enemy_near":{"command":"militia","dist":120}},{"after":{"time":"07:20"}}]}` | B | none (conduct: "Scenario has Washington at 07:10-07:20 [not sourced]") | removed `after` fallback; observable kept (drag_r engaged / enemy near militia) |
| cowpens | 6 | `howard` | 07:20 | `{"enemy_near":{"command":"howard","dist":90}}` | C | 07:45 Virginia militia withdrawal (Wikipedia) is the only clock time, but the withdrawal is a misunderstood order's consequence | kept on enemy_near trigger; FLAGGED - engine cannot model a misunderstood order (the order given was "refuse the right flank") |
| cowpens | 7 | `howard` | 07:23 | `{"enemy_near":{"command":"howard","dist":70}}` | A | Morgan's order, T+31 (NPS); trigger enemy_near 70 m | keep |
| cowpens | 8 | `militia` | 07:30 | - | A | Pickens's militia return T+32 (NPS; relative sequence, low on minute) | kept; flagged: the rally itself is emergent, the return is Pickens's order |
| cowpens | 9 | `washington` | 07:28 | `{"routed":{"command":"brline","frac":0.3}}` | B | - | already observable (no time fallback) |
| cowpens | 10 | `legion_cav` | 07:35 | `{"routed":{"command":"brline","frac":0.4}}` | B | - | already observable (no time fallback) |
| cynoscephalae | 0 | `mac_right` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 1 | `mac_right_light` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 2 | `mac_cav_r` | 08:35 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 3 | `mac_left` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 4 | `mac_left_light` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 5 | `rom_left` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 6 | `aetol` | 08:30 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 18.21-24) | keep |
| cynoscephalae | 7 | `rom_right` | 09:10 | `{"any":[{"engaged":{"command":"rom_left"}},{"after":{"time":"09:40"}}]}` | B | none; `at` 09:10 gate also unsourced | removed `after` fallback; observable kept (rom_left engaged); flagged: the 09:10 gate is the operative time since rom_left engages earlier - real trigger is "left driven back" |
| cynoscephalae | 8 | `rom_eleph` | 09:10 | `{"any":[{"engaged":{"command":"rom_left"}},{"after":{"time":"09:40"}}]}` | B | none; `at` 09:10 gate also unsourced | removed `after` fallback; observable kept (rom_left engaged); flagged: the 09:10 gate is the operative time since rom_left engages earlier - real trigger is "left driven back" |
| cynoscephalae | 9 | `rom_cav` | 09:15 | `{"any":[{"engaged":{"command":"rom_left"}},{"after":{"time":"09:40"}}]}` | B | none; `at` 09:10 gate also unsourced | removed `after` fallback; observable kept (rom_left engaged); flagged: the 09:10 gate is the operative time since rom_left engages earlier - real trigger is "left driven back" |
| cynoscephalae | 10 | `tribune` | 09:20 | `{"all":[{"engaged":{"command":"mac_right"}},{"routed":{"command":"mac_left","frac":0.3}}]}` | B | - | already observable (no time fallback) (tribune: all[mac_right engaged, mac_left routed 30%]) |
| gaugamela | 0 | `mac_right` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 3.13) | keep |
| gaugamela | 1 | `mac_phalanx` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 3.13) | keep |
| gaugamela | 2 | `mac_second` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 3.13) | keep |
| gaugamela | 3 | `mac_left` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 3.13) | keep |
| gaugamela | 4 | `per_chariots_l` | 06:30 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 3.13) | keep |
| gaugamela | 5 | `per_scyth` | 06:45 | `{"any":[{"enemy_near":{"command":"per_scyth","dist":1100}},{"after":{"time":"06:55"}}]}` | B | none ([E], no ancient clock times) | removed `after` fallback; observable kept (enemy_near 1100 m) |
| gaugamela | 6 | `per_bact` | 06:50 | `{"any":[{"enemy_near":{"command":"per_bact","dist":900}},{"after":{"time":"07:00"}}]}` | B | none | removed `after` fallback; observable kept (enemy_near 900 m) |
| gaugamela | 7 | `per_chariots_l` | 06:40 | `{"any":[{"enemy_near":{"command":"per_chariots_l","dist":480}}]}` | B | - | already observable (no time fallback) (enemy_near 480 m) |
| gaugamela | 8 | `per_chariots_c` | 06:40 | `{"any":[{"enemy_near":{"command":"per_chariots_c","dist":480}}]}` | B | - | already observable (no time fallback) (enemy_near 480 m) |
| gaugamela | 9 | `per_chariots_r` | 06:40 | `{"any":[{"enemy_near":{"command":"per_chariots_r","dist":480}}]}` | B | - | already observable (no time fallback) (enemy_near 480 m) |
| gaugamela | 10 | `per_right` | 06:55 | - | B | none (06:55 unsourced; Mazaeus attacks with the general Persian advance, Arrian 3.14) | timed order replaced: any[per_scyth engaged, per_bact engaged, enemy_near per_right 900 m] |
| gaugamela | 11 | `per_indian` | 07:20 | `{"any":[{"engaged":{"command":"mac_phalanx"}},{"after":{"time":"08:00"}}]}` | B | none | removed `after` fallback; observable kept (mac_phalanx engaged) |
| gaugamela | 12 | `per_royal` | 07:40 | `{"enemy_near":{"command":"per_royal","dist":380}}` | B | - | already observable (no time fallback) |
| gaugamela | 13 | `per_greeks` | 07:40 | `{"enemy_near":{"command":"per_greeks","dist":300}}` | B | - | already observable (no time fallback) |
| gaugamela | 14 | `mac_right` | 07:00 | `{"any":[{"enemy_near":{"command":"mac_light","dist":350}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (enemy_near mac_light 350 m) |
| gaugamela | 15 | `mac_left` | 07:30 | `{"enemy_near":{"command":"mac_left","dist":350}}` | B | - | already observable (no time fallback) |
| gaugamela | 16 | `tx_simmias` | 07:20 | `{"engaged":{"command":"mac_left"}}` | B | - | already observable (no time fallback) |
| gaugamela | 17 | `mac_comp` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 18 | `tx_polyperchon` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 19 | `tx_meleager` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 20 | `tx_perdiccas` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 21 | `tx_coenus` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 22 | `mac_hypasp` | 07:15 | `{"all":[{"after":{"time":"07:15"}},{"any":[{"engaged":{"command":"mac_left"}},{"after":{"time":"07:45"}}]}]}` | B | none; `at` 07:15 gate unsourced | removed inner `after 07:45` fallback (trigger mac_left engaged, `at` 07:15 kept); flagged: the real trigger is the gap opening as the Persian left rides out (Arrian 3.14.2) |
| gaugamela | 23 | `mac_prodromoi` | 07:20 | `{"after":{"time":"07:25"}}` | B | none | timed (`after 07:25`) replaced by mac_comp engaged |
| gaugamela | 24 | `mac_rear` | 08:00 | `{"enemy_near":{"command":"mac_camp","dist":300}}` | B | - | already observable (no time fallback) |
| gaugamela | 25 | `mac_comp` | 08:20 | `{"routed":{"command":"per_centre","frac":0.5}}` | B | - | already observable (no time fallback) |
| gaugamela | 26 | `mac_prodromoi` | 08:25 | `{"routed":{"command":"per_centre","frac":0.5}}` | B | - | already observable (no time fallback) |
| gaugamela | 27 | `mac_thess` | 08:30 | `{"any":[{"routed":{"command":"per_centre","frac":0.5}},{"routed":{"command":"per_right","frac":0.6}}]}` | B | - | already observable (no time fallback) |
| hastings | 0 | `bre_arch` | 09:00 | - | A | "the third hour of day" (William of Jumièges) ~09:00 | keep |
| hastings | 1 | `nor_arch` | 09:00 | - | A | "the third hour of day" (William of Jumièges) ~09:00 | keep |
| hastings | 2 | `fla_arch` | 09:00 | - | A | "the third hour of day" (William of Jumièges) ~09:00 | keep |
| hastings | 3 | `bre_inf` | 09:40 | - | A | sequence archers-infantry-cavalry (Poitiers); first assaults 09:00-10:00 (conduct §4.2) [implied] | keep |
| hastings | 4 | `nor_inf` | 09:40 | - | A | sequence archers-infantry-cavalry (Poitiers); first assaults 09:00-10:00 (conduct §4.2) [implied] | keep |
| hastings | 5 | `fla_inf` | 09:40 | - | A | sequence archers-infantry-cavalry (Poitiers); first assaults 09:00-10:00 (conduct §4.2) [implied] | keep |
| hastings | 6 | `bre_kn` | 10:15 | - | B | none (the entry's own note: "once the infantry are engaged") | timed 10:15 replaced: `at` 09:40 + engaged of the same division's infantry |
| hastings | 7 | `nor_kn1` | 10:15 | - | B | none (the entry's own note: "once the infantry are engaged") | timed 10:15 replaced: `at` 09:40 + engaged of the same division's infantry |
| hastings | 8 | `nor_kn2` | 10:15 | - | B | none (the entry's own note: "once the infantry are engaged") | timed 10:15 replaced: `at` 09:40 + engaged of the same division's infantry |
| hastings | 9 | `odo` | 10:15 | - | B | none (the entry's own note: "once the infantry are engaged") | timed 10:15 replaced: `at` 09:40 + engaged of the same division's infantry |
| hastings | 10 | `fla_kn` | 10:15 | - | B | none (the entry's own note: "once the infantry are engaged") | timed 10:15 replaced: `at` 09:40 + engaged of the same division's infantry |
| hastings | 11 | `nor_kn1` | 10:15 | `{"routed":{"command":"bre_inf","frac":0.25}}` | B | - | already observable (no time fallback) (bre_inf routed 25%) |
| hastings | 12 | `nor_kn2` | 10:15 | `{"routed":{"command":"bre_inf","frac":0.25}}` | B | - | already observable (no time fallback) (bre_inf routed 25%) |
| hastings | 13 | `nor_kn1` | 12:30 | - | A | feigned flights 12:00-15:00, "early afternoon" (Gravett; CP-H5) [L window] | keep |
| hastings | 14 | `nor_kn2` | 14:30 | - | A | feigned flights 12:00-15:00, "early afternoon" (Gravett; CP-H5) [L window] | keep |
| hastings | 15 | `fla_kn` | 14:45 | - | A | feigned flights 12:00-15:00, "early afternoon" (Gravett; CP-H5) [L window] | keep |
| hastings | 16 | `bre_arch` | 15:30 | - | A | afternoon attrition 15:00-16:30 (conduct §4.6) [L window] | keep |
| hastings | 17 | `nor_arch` | 15:30 | - | A | afternoon attrition 15:00-16:30 (conduct §4.6) [L window] | keep |
| hastings | 18 | `fla_arch` | 15:30 | - | A | afternoon attrition 15:00-16:30 (conduct §4.6) [L window] | keep |
| hydaspes | 0 | `mac_alex` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 1 | `mac_horsearch` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 2 | `mac_phalanx` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 3 | `mac_light` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 4 | `mac_coenus` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 5 | `ind_son` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 6 | `ind_eleph` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 7 | `ind_inf` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 8 | `ind_cavl` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 9 | `ind_cavr` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Arrian 5.14-15) | keep |
| hydaspes | 10 | `mac_alex` | 07:05 | `{"routed":{"command":"ind_son","frac":0.5}}` | B | - | already observable (no time fallback) (ind_son routed) |
| hydaspes | 11 | `mac_horsearch` | 07:05 | `{"routed":{"command":"ind_son","frac":0.5}}` | B | - | already observable (no time fallback) (ind_son routed) |
| hydaspes | 12 | `mac_horsearch` | 07:40 | `{"any":[{"routed":{"command":"ind_son","frac":0.6}},{"after":{"time":"08:05"}}]}` | B | none ([E]) | removed `after` fallback; observable kept (ind_son routed 60%) |
| hydaspes | 13 | `mac_alex` | 07:50 | `{"any":[{"routed":{"command":"ind_son","frac":0.6}},{"after":{"time":"08:10"}}]}` | B | none | removed `after` fallback; observable kept |
| hydaspes | 14 | `mac_coenus` | 07:50 | `{"any":[{"routed":{"command":"ind_son","frac":0.6}},{"after":{"time":"08:10"}}]}` | B | none | removed `after` fallback; observable kept |
| hydaspes | 15 | `ind_cavr` | 08:00 | `{"any":[{"enemy_near":{"command":"ind_cavl","dist":450}}]}` | B | - | already observable (no time fallback) |
| hydaspes | 16 | `mac_phalanx` | 08:30 | `{"any":[{"routed":{"command":"ind_cavl","frac":0.4}},{"routed":{"command":"ind_cavr","frac":0.4}},{"after":{"time":"10:30"}}]}` | B | none (fallback 10:30) | removed `after` fallback; observable kept (Indian horse routed 40%; Arrian 5.16) |
| hydaspes | 17 | `mac_light` | 08:30 | `{"any":[{"routed":{"command":"ind_cavl","frac":0.4}},{"routed":{"command":"ind_cavr","frac":0.4}},{"after":{"time":"10:30"}}]}` | B | none (fallback 10:30) | removed `after` fallback; observable kept |
| hydaspes | 18 | `mac_alex` | 08:40 | `{"any":[{"routed":{"command":"ind_cavl","frac":0.6}}]}` | B | - | already observable (no time fallback) |
| hydaspes | 19 | `ind_eleph` | 08:40 | `{"enemy_near":{"command":"ind_eleph","dist":420}}` | B | - | already observable (no time fallback) |
| hydaspes | 20 | `ind_inf` | 08:40 | `{"enemy_near":{"command":"ind_inf","dist":330}}` | B | - | already observable (no time fallback) |
| hydaspes | 21 | `mac_craterus` | 09:15 | `{"routed":{"command":"ind_cavl","frac":0.4}}` | B | - | already observable (no time fallback) |
| hydaspes | 22 | `mac_craterus` | 10:30 | `{"after":{"time":"10:30"}}` | B | none (pure `after 10:30`) | replaced by ind_centre routed 50% (Arrian 5.18.1: Craterus takes over the pursuit) |
| hydaspes | 23 | `mac_alex` | 09:10 | `{"routed":{"command":"ind_centre","frac":0.5}}` | B | - | already observable (no time fallback) |
| hydaspes | 24 | `mac_phalanx` | 07:05 | `{"any":[{"routed":{"command":"ind_son","frac":0.5}},{"after":{"time":"07:40"}}]}` | B | none | removed `after` fallback; observable kept (ind_son routed 50%) |
| hydaspes | 25 | `mac_light` | 07:05 | `{"any":[{"routed":{"command":"ind_son","frac":0.5}},{"after":{"time":"07:40"}}]}` | B | none | removed `after` fallback; observable kept |
| hydaspes | 26 | `mac_coenus` | 08:20 | `{"any":[{"enemy_near":{"command":"mac_coenus","dist":900}},{"after":{"time":"08:45"}}]}` | B | none | removed `after` fallback; observable kept (enemy_near mac_coenus 900 m; Arrian 5.16) |
| leuctra | 0 | `boeotian_cav` | 13:00 | - | A | "at the middle of the day" (Xen. 6.4.8); sim start 13:00 | keep |
| leuctra | 1 | `spartan_cav` | 13:00 | - | A | "at the middle of the day" (Xen. 6.4.8); sim start 13:00 | keep |
| leuctra | 2 | `boeotian_cav` | 13:00 | `{"routed":{"command":"spartan_cav","frac":0.5}}` | B | - | already observable (no time fallback) |
| leuctra | 3 | `theban_column` | 13:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| leuctra | 4 | `theban_column` | 13:04 | `{"enemy_near":{"command":"theban_column","dist":150}}` | B | - | already observable (no time fallback) |
| leuctra | 5 | `sacred_band` | 13:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| leuctra | 6 | `boeotian_right` | 13:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| leuctra | 7 | `boeotian_right` | 13:00 | `{"enemy_near":{"command":"boeotian_right","dist":200}}` | B | - | already observable (no time fallback) (planned withdrawal, Diod. 15.55.2) |
| leuctra | 8 | `spartiates` | 13:02 | - | A | start + 2 min (Xen. 6.4.13 sequence) | keep |
| leuctra | 9 | `lac_left` | 13:02 | - | A | start + 2 min (Xen. 6.4.13 sequence) | keep |
| leuctra | 10 | `lac_right` | 13:02 | - | A | start + 2 min (Xen. 6.4.13 sequence) | keep |
| leuctra | 11 | `spartan_allies` | 13:02 | - | A | start + 2 min (Xen. 6.4.13 sequence) | keep |
| leuctra | 12 | `lac_right` | 13:05 | `{"enemy_near":{"command":"lac_right","dist":300}}` | B | - | already observable (no time fallback) |
| leuctra | 13 | `lac_right` | 13:05 | `{"all":[{"engaged":{"command":"spartiates"}},{"after":{"time":"13:07"}}]}` | B | none (2-min `after 13:07` inside all[] is a gate, not a fallback) | kept; trivial gate |
| leuctra | 14 | `sacred_band` | 13:05 | `{"enemy_near":{"command":"lac_right","dist":300}}` | B | - | already observable (no time fallback) |
| marathon | 0 | `plataeans` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Hdt 6.112) | keep |
| marathon | 1 | `plataeans` | 07:00 | `{"enemy_near":{"command":"greek_army","dist":330}}` | B | - | already observable (no time fallback) |
| marathon | 2 | `athens_left` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| marathon | 3 | `athens_left` | 07:00 | `{"enemy_near":{"command":"greek_army","dist":330}}` | B | - | already observable (no time fallback) |
| marathon | 4 | `athens_centre` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| marathon | 5 | `athens_centre` | 07:00 | `{"enemy_near":{"command":"greek_army","dist":330}}` | B | - | already observable (no time fallback) |
| marathon | 6 | `athens_right` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed | keep |
| marathon | 7 | `athens_right` | 07:00 | `{"enemy_near":{"command":"greek_army","dist":330}}` | B | - | already observable (no time fallback) |
| marathon | 8 | `persian_centre` | 07:00 | `{"engaged":{"command":"athens_centre"}}` | B | - | already observable (no time fallback) |
| marathon | 9 | `plataeans` | 07:00 | `{"routed":{"command":"persian_w","frac":0.4}}` | B | - | already observable (no time fallback) |
| marathon | 10 | `athens_left` | 07:00 | `{"routed":{"command":"persian_w","frac":0.4}}` | B | - | already observable (no time fallback) |
| marathon | 11 | `athens_right` | 07:00 | `{"routed":{"command":"persian_e","frac":0.4}}` | B | - | already observable (no time fallback) |
| pydna | 0 | `rom_guard` | 15:00 | - | A | the skirmish begins ~the ninth hour (Livy 44.40; Plutarch Aem. 18); start incident | kept; note the guard's sally is itself semi-accidental |
| pydna | 1 | `mac_thracians` | 15:03 | `{"enemy_near":{"command":"mac_thracians","dist":350}}` | B | - | already observable (no time fallback) |
| pydna | 2 | `mac_phalanx` | 15:20 | `{"any":[{"engaged":{"command":"rom_guard"}},{"after":{"time":"15:35"}}]}` | B | none | removed `after` fallback; observable kept (rom_guard engaged) |
| pydna | 3 | `mac_light_w` | 15:20 | `{"any":[{"engaged":{"command":"rom_guard"}},{"after":{"time":"15:35"}}]}` | B | none | removed `after` fallback; observable kept (rom_guard engaged) |
| pydna | 4 | `mac_light_e` | 15:20 | `{"any":[{"engaged":{"command":"rom_guard"}},{"after":{"time":"15:35"}}]}` | B | none | removed `after` fallback; observable kept (rom_guard engaged) |
| pydna | 5 | `rom_pael` | 15:25 | `{"enemy_near":{"command":"rom_pael","dist":110}}` | B | - | already observable (no time fallback) |
| pydna | 6 | `rom_main` | 15:40 | `{"all":[{"engaged":{"command":"mac_phalanx"}},{"after":{"time":"15:40"}}]}` | B | none; `after 15:40` inside all[] equals `at` | kept; flagged: real trigger is the phalanx losing alignment (no cohesion/gap condition) |
| pydna | 7 | `rom_nasica` | 15:40 | `{"all":[{"engaged":{"command":"mac_phalanx"}},{"after":{"time":"15:40"}}]}` | B | none; `after 15:40` inside all[] equals `at` | kept; flagged: real trigger is the phalanx losing alignment (no cohesion/gap condition) |
| pydna | 8 | `mac_cav` | 15:40 | `{"leader_lost":{"command":"macedon"}}` | B | - | already observable (no time fallback) |
| pydna | 9 | `rom_cav` | 16:00 | `{"routed":{"command":"mac_phalanx","frac":0.4}}` | B | - | already observable (no time fallback) |
| thermopylae | 0 | `peloponnesians` | 06:10 | - | A | dismissal at dawn after the runners (Hdt 7.219-222) | keep |
| thermopylae | 1 | `hydarnes` | 06:00 | - | A | Hydarnes on the ridge at dawn (Hdt 7.217-218) | keep |
| thermopylae | 2 | `phocians` | 06:00 | `{"enemy_near":{"command":"phocians","dist":200}}` | B | - | already observable (no time fallback) (Phocian commander's choice when shot at) |
| thermopylae | 3 | `hydarnes` | 09:00 | - | A | timed to Xerxes' attack "at the filling of the agora" (Hdt 7.217, 7.223) | keep |
| thermopylae | 4 | `hydarnes` | 07:45 | `{"zone_held":{"zone":"greek_rear","side":"persian"}}` | B | - | already observable (no time fallback) |
| thermopylae | 5 | `wave1` | 09:00 | - | A | "the filling of the agora" (Hdt 7.223) | keep |
| thermopylae | 6 | `wave2` | 09:00 | `{"engaged":{"command":"wave1"}}` | B | - | already observable (no time fallback) |
| thermopylae | 7 | `wave3` | 09:00 | `{"engaged":{"command":"wave2"}}` | B | - | already observable (no time fallback) |
| thermopylae | 8 | `archers` | 09:00 | - | A | with the first division (Hdt 7.223) | keep |
| thermopylae | 9 | `spartans` | 08:50 | - | A | Leonidas's sortie as Xerxes attacks (Hdt 7.223) | keep |
| thermopylae | 10 | `thespians` | 08:50 | - | A | Leonidas's sortie as Xerxes attacks (Hdt 7.223) | keep |
| thermopylae | 11 | `thebans` | 08:50 | - | A | Leonidas's sortie as Xerxes attacks (Hdt 7.223) | keep |
| thermopylae | 12 | `helots` | 08:50 | - | A | Leonidas's sortie as Xerxes attacks (Hdt 7.223) | keep |
| thermopylae | 13 | `league` | 06:00 | `{"zone_held":{"zone":"greek_rear","side":"persian"}}` | B | - | already observable (no time fallback) |
| waterloo | 0 | `jerome` | 11:25 | - | A | Hougoumont 11:20-11:30 (Brown) | keep |
| waterloo | 1 | `grandbattery` | 11:50 | - | A | Grand Battery 11:50 (Hill, via Brown) | keep |
| waterloo | 2 | `foy` | 12:30 | - | A | Hougoumont fighting intensifies 11:20-13:15 (Brown) [implied] | keep |
| waterloo | 3 | `byng` | 12:00 | - | A | Allies pushed out then counter-attack 11:20-12:20 (Brown) [implied] | keep |
| waterloo | 4 | `duplat` | 13:15 | - | A | 12:20-13:15 window (Brown) [implied] | keep |
| waterloo | 5 | `bachelu` | 14:30 | - | B | none: Brown has Bachelu c.16:00-18:00, not 14:30 | kept, FLAGGED: unsourced time and no observable trigger in the sources |
| waterloo | 6 | `simmer` | 13:40 | - | A | Napoleon sees the Prussians 13:15 (Brown); Lobau sent to face them | keep |
| waterloo | 7 | `jeannin` | 13:40 | - | A | Napoleon sees the Prussians 13:15 (Brown); Lobau sent to face them | keep |
| waterloo | 8 | `domon` | 13:40 | - | A | Napoleon sees the Prussians 13:15 (Brown); Lobau sent to face them | keep |
| waterloo | 9 | `subervie` | 13:40 | - | A | Napoleon sees the Prussians 13:15 (Brown); Lobau sent to face them | keep |
| waterloo | 10 | `lobau_arty` | 13:40 | - | A | Napoleon sees the Prussians 13:15 (Brown); Lobau sent to face them | keep |
| waterloo | 11 | `quiot` | 13:00 | - | A | d'Erlon advances a little after 13:00 (Brown; CW-2) | keep |
| waterloo | 12 | `donzelot` | 13:00 | - | A | d'Erlon advances a little after 13:00 (Brown; CW-2) | keep |
| waterloo | 13 | `marcognet` | 13:00 | - | A | d'Erlon advances a little after 13:00 (Brown; CW-2) | keep |
| waterloo | 14 | `durutte` | 13:00 | - | A | d'Erlon advances a little after 13:00 (Brown; CW-2) | keep |
| waterloo | 15 | `jacquinot` | 13:00 | - | A | d'Erlon advances a little after 13:00 (Brown; CW-2) | keep |
| waterloo | 16 | `wathier` | 13:45 | - | A | in support of d'Erlon 13:30-14:00 [implied] | keep |
| waterloo | 17 | `kempt` | 13:30 | `{"any":[{"enemy_near":{"command":"kempt","dist":110}},{"enemy_near":{"command":"pack","dist":110}}]}` | B | - | already observable (no time fallback) (enemy_near 110 m) |
| waterloo | 18 | `pack` | 13:30 | `{"any":[{"enemy_near":{"command":"kempt","dist":110}},{"enemy_near":{"command":"pack","dist":110}}]}` | B | - | already observable (no time fallback) (enemy_near 110 m) |
| waterloo | 19 | `union` | 13:30 | `{"any":[{"engaged":{"command":"kempt"}},{"engaged":{"command":"pack"}},{"after":{"time":"14:15"}}]}` | B | none (14:00-15:00 window [K], no time in source) | removed `after` fallback; observable kept (kempt/pack engaged) |
| waterloo | 20 | `household` | 13:30 | `{"any":[{"engaged":{"command":"kempt"}},{"engaged":{"command":"pack"}},{"after":{"time":"14:15"}}]}` | B | none | removed `after` fallback; observable kept |
| waterloo | 21 | `jacquinot` | 13:45 | `{"any":[{"routed":{"command":"donzelot","frac":0.2}},{"routed":{"command":"marcognet","frac":0.2}}]}` | B | - | already observable (no time fallback) |
| waterloo | 22 | `delort` | 13:45 | `{"any":[{"routed":{"command":"donzelot","frac":0.2}},{"routed":{"command":"marcognet","frac":0.2}}]}` | B | - | already observable (no time fallback) |
| waterloo | 23 | `derlon` | 14:50 | `{"any":[{"routed":{"command":"donzelot","frac":0.4}},{"after":{"time":"15:20"}}]}` | B | none | removed `after 15:20` fallback: the re-forming of I Corps is ordered only once it has been repulsed (donzelot routed 40%); the rally of the routed men stays emergent |
| waterloo | 24 | `wathier` | 15:40 | - | A | first cavalry attack "a little before 16:00" (Brown; CW-7) | keep |
| waterloo | 25 | `delort` | 15:40 | - | A | first cavalry attack "a little before 16:00" (Brown; CW-7) | keep |
| waterloo | 26 | `guardcav_light` | 15:45 | - | A | same wave (Brown) | keep |
| waterloo | 27 | `lheritier` | 16:30 | - | A | second wave ~16:00-17:00 (Brown, napoleonguide) | keep |
| waterloo | 28 | `roussel` | 16:30 | - | A | second wave ~16:00-17:00 (Brown, napoleonguide) | keep |
| waterloo | 29 | `guardcav_heavy` | 17:00 | - | A | second wave ~16:00-17:00 (Brown, napoleonguide) | keep |
| waterloo | 30 | `bachelu` | 17:40 | - | A | Bachelu/Foy infantry attack c.16:00-18:00 (Brown) | keep |
| waterloo | 31 | `foy` | 17:40 | - | A | Bachelu/Foy infantry attack c.16:00-18:00 (Brown) | keep |
| waterloo | 32 | `quiot` | 17:15 | - | A | La Haye Sainte falls 17:30-18:30 (Wikipedia 18:00, Brown) | keep |
| waterloo | 33 | `donzelot` | 17:15 | - | A | La Haye Sainte falls 17:30-18:30 (Wikipedia 18:00, Brown) | keep |
| waterloo | 34 | `grenier` | 17:15 | - | A | La Haye Sainte falls 17:30-18:30 (Wikipedia 18:00, Brown) | keep |
| waterloo | 35 | `nogues` | 17:15 | - | A | La Haye Sainte falls 17:30-18:30 (Wikipedia 18:00, Brown) | keep |
| waterloo | 36 | `youngguard` | 16:40 | - | A | Prussians at Plancenoit from 16:30 (Brown) [implied] | keep |
| waterloo | 37 | `oldguard_plan` | 18:35 | `{"routed":{"command":"youngguard","frac":0.3}}` | B | - | already observable (no time fallback) |
| waterloo | 38 | `middleguard` | 19:05 | - | A | Middle Guard attack c.19:30 (Brown) | keep |
| waterloo | 39 | `bachelu` | 19:15 | - | A | with the Guard attack c.19:30 | keep |
| waterloo | 40 | `donzelot` | 19:15 | - | A | with the Guard attack c.19:30 | keep |
| waterloo | 41 | `marcognet` | 19:15 | - | A | with the Guard attack c.19:30 | keep |
| waterloo | 42 | `maitland` | 19:20 | `{"enemy_near":{"command":"maitland","dist":100}}` | B | - | already observable (no time fallback) |
| waterloo | 43 | `halkett` | 19:20 | `{"enemy_near":{"command":"maitland","dist":120}}` | B | - | already observable (no time fallback) |
| waterloo | 44 | `adam` | 19:20 | `{"enemy_near":{"command":"maitland","dist":150}}` | B | - | already observable (no time fallback) |
| waterloo | 45 | `detmers` | 19:20 | `{"enemy_near":{"command":"maitland","dist":150}}` | B | - | already observable (no time fallback) |
| waterloo | 46 | `vivian` | 19:50 | `{"routed":{"command":"middleguard","frac":0.3}}` | B | - | already observable (no time fallback) |
| waterloo | 47 | `vandeleur` | 19:50 | `{"routed":{"command":"middleguard","frac":0.3}}` | B | - | already observable (no time fallback) |
| waterloo | 48 | `orange` | 20:00 | `{"any":[{"routed":{"command":"middleguard","frac":0.4}},{"after":{"time":"20:15"}}]}` | A | Wellington signals the general advance ~20:00 (Brown); fallback 20:15 consistent with source | kept |
| waterloo | 49 | `hill` | 20:00 | `{"any":[{"routed":{"command":"middleguard","frac":0.4}},{"after":{"time":"20:15"}}]}` | A | Wellington signals the general advance ~20:00 (Brown); fallback 20:15 consistent with source | kept |
| waterloo | 50 | `picton` | 20:00 | `{"any":[{"routed":{"command":"middleguard","frac":0.4}},{"after":{"time":"20:15"}}]}` | A | Wellington signals the general advance ~20:00 (Brown); fallback 20:15 consistent with source | kept |
| waterloo | 51 | `losthin` | 15:50 | - | A | Bulow attacks Lobau 16:30 (Brown; CW-11) [approx.] | keep |
| waterloo | 52 | `hiller` | 16:15 | - | A | Prussian pressure on Plancenoit 16:30-20:00 (Brown) | keep |
| waterloo | 53 | `hacke` | 16:45 | - | A | Prussian pressure on Plancenoit 16:30-20:00 (Brown) | keep |
| waterloo | 54 | `ryssel` | 17:15 | - | A | Prussian pressure on Plancenoit 16:30-20:00 (Brown) | keep |
| waterloo | 55 | `pwilliam` | 16:10 | - | A | Prussian pressure on Plancenoit 16:30-20:00 (Brown) | keep |
| waterloo | 56 | `bulow_arty` | 16:20 | - | A | Prussian pressure on Plancenoit 16:30-20:00 (Brown) | keep |
| waterloo | 57 | `tippelskirch` | 17:50 | - | A | Plancenoit falls 18:00-18:30 (Brown) | keep |
| waterloo | 58 | `krafft` | 18:20 | - | A | Plancenoit falls 18:00-18:30 (Brown) | keep |
| waterloo | 59 | `pirch_arty` | 18:05 | - | A | Plancenoit falls 18:00-18:30 (Brown) | keep |
| waterloo | 60 | `steinmetz` | 18:25 | - | A | Zieten engages ~18:00 (Brown), 19:00 in others | keep |
| waterloo | 61 | `pirch2` | 18:55 | - | A | Zieten engages ~18:00 (Brown), 19:00 in others | keep |
| waterloo | 62 | `roder` | 18:45 | - | A | Zieten engages ~18:00 (Brown), 19:00 in others | keep |
| zama | 0 | `car_eleph` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 1 | `car_sling` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 2 | `rom_vel` | 07:00 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 3 | `rom_cav_l` | 07:02 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 4 | `rom_cav_r` | 07:02 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 5 | `car_cav_l` | 07:02 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 6 | `car_cav_r` | 07:02 | - | A | battle opening at sim start (plan); no clock time claimed (Polybius 15.11-12) | keep |
| zama | 7 | `rom_vel` | 07:03 | `{"enemy_near":{"command":"rom_vel","dist":220}}` | B | - | already observable (no time fallback) |
| zama | 8 | `rom_hast` | 07:10 | `{"any":[{"routed":{"command":"car_eleph","frac":0.4}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (car_eleph routed 40%) |
| zama | 9 | `rom_prin_w` | 07:10 | `{"any":[{"routed":{"command":"car_eleph","frac":0.4}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (car_eleph routed 40%) |
| zama | 10 | `rom_prin_e` | 07:10 | `{"any":[{"routed":{"command":"car_eleph","frac":0.4}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (car_eleph routed 40%) |
| zama | 11 | `rom_tri_w` | 07:10 | `{"any":[{"routed":{"command":"car_eleph","frac":0.4}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (car_eleph routed 40%) |
| zama | 12 | `rom_tri_e` | 07:10 | `{"any":[{"routed":{"command":"car_eleph","frac":0.4}},{"after":{"time":"07:20"}}]}` | B | none | removed `after` fallback; observable kept (car_eleph routed 40%) |
| zama | 13 | `rom_prin_w` | 07:30 | `{"routed":{"command":"car_mercs","frac":0.45}}` | B | - | already observable (no time fallback) |
| zama | 14 | `rom_prin_e` | 07:30 | `{"routed":{"command":"car_mercs","frac":0.45}}` | B | - | already observable (no time fallback) |
| zama | 15 | `rom_tri_w` | 07:30 | `{"routed":{"command":"car_mercs","frac":0.45}}` | B | - | already observable (no time fallback) |
| zama | 16 | `rom_tri_e` | 07:30 | `{"routed":{"command":"car_mercs","frac":0.45}}` | B | - | already observable (no time fallback) |
| zama | 17 | `rom_hast` | 07:35 | `{"routed":{"command":"car_mercs","frac":0.45}}` | B | - | already observable (no time fallback) |
| zama | 18 | `car_vets` | 07:30 | `{"engaged":{"command":"car_second"}}` | B | - | already observable (no time fallback) |
| zama | 19 | `car_mercs` | 07:08 | - | A | Polybius 15.13.1: the infantry advance once the elephant fight is over (sequence, start + 8 min) [implied] | kept; could be observable (car_eleph routed) |
| zama | 20 | `rom_cav_l` | 08:10 | `{"all":[{"routed":{"command":"car_cav_r","frac":0.5}},{"after":{"time":"08:10"}}]}` | C | none (08:10 gate) | REMOVED: the return from the pursuit is not an order (Polybius 15.14.7 "providentially"); rom_cav_l doctrine pursuit free -> limited so the return is emergent |
| zama | 21 | `rom_cav_r` | 08:10 | `{"all":[{"routed":{"command":"car_cav_l","frac":0.5}},{"after":{"time":"08:10"}}]}` | C | none (08:10 gate) | REMOVED (as above, Masinissa); rom_cav_r doctrine pursuit free -> limited |

