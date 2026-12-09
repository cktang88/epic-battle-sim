# Fudge inventory (S1, 2026-12-09)

Every factor that is **on by default** and is neither sourced nor derived. The four groups:
- unsourced multipliers and calibration constants in `tuning.rs`;
- hard-coded literals in the engine;
- unit stats in `crates/sim/data/*.json`;
- per-battle stat compensations and timing crutches in `scenarios/*.json`.

Rule (WORKFLOW.md, "The adoption rule"): each item is replaced by a sourced number or a stated derivation, or
deleted, one commit per item, even if fidelity drops. Each removal's 8-seed effect on the 15 battles is recorded in
the commit and in the log at the end of this file.

**Method.** Read-only sweeps of tuning.rs defaults, engine literals (combat.rs, morale.rs, command.rs, tactics.rs,
movement.rs, sim.rs), the seven data files and the 15 scenarios. Doc comments and notes were checked for
citations and for words like "tuned", "fitted", "design" and "[U]".

**Git history cannot give origins.** The repository starts at one squashed import (4d200dd, 2026-12-06), so
`git log -S` returns that commit for almost everything. Origins come from the earlier audits instead:
- `constants_audit.md` (classes A sourced, B a constant standing in for a dependence, C a compensation; cited
  below as M-n, X-n, C-n, F-n, D-n);
- `morale_audit.md`;
- `compensation_inventory.md` (CI);
- `script_audit.md` (SA);
- `rates_audit.md`.

**Owner** says who may remove an item (WORKSTREAMS.md):
- S1 = this session;
- S2 = Hastings;
- S3 = the army-break rule and Zama;
- S4 = the melee exchange inputs and Cannae;
- S5 = movement, facing and Cowpens.

Items in another session's area are listed here and passed to it, not removed by S1.

## A. tuning.rs: non-switch constants on by default

| Sev | Parameter (tuning.rs field) | Default | Role / what it compensates for | Source? | Owner |
|---|---|---|---|---|---|
| HIGH | `m_army_drain` (F645) | 0.06 /min | drain = 0.06 x side demoralization on every body at any distance; demoralization never decays (+0.8 at the army break, so -0.048/min all day). Routs beaten armies (BATTLE_TODO: Austerlitz left, Leuctra allies) | none; M-10 class C. The sourced replacement (`break_news_k`) is off | S3 |
| HIGH | `m_loss_k` (F632) + `m_loss_ref` 0.01 + amplifier literal (morale.rs:371, knee 3%/min) | 0.03 | morale drain from the loss rate | doc: "UNSOURCED ... the engine's tuned value"; design note suggests 0.10. M-1 C (losses counted twice) | S1 |
| HIGH | `m_recover` / `m_leader` / `m_support` (F642-644) | 0.04 / 0.03 / 0.012 | additive recovery constants | none; M-8 C. The sourced relaxation model (`mor_relax`) is off | S1 |
| HIGH | `contact_rec_k` (F433) | 3 | patch: no recovery in contact, because the additive recovery is wrong | M-14 C; `mor_cap_fix` (the bug fix) is off; S5's `win_rec_k` touches the same term | S1/S5 |
| HIGH | `m_flank` / `m_rear` (F635-636) | 0.10 / 0.18 | flank and rear fear | none; M-5 C+B (three overlapping measures summed) | S1 |
| HIGH | `flank_mult` / `rear_mult` (F37-38) | 2 / 3 | casualty multipliers struck in flank or rear | none; X-2 C. The sourced `flank_once_k` is off | S4 (melee) |
| HIGH | `pursuit_rate` (F1115) | 10 | the old hidden x10 in the pursuit kill rate | doc "10 = old", none; X-4 C+B: pursuit makes 70-95% of the losers' dead | S1 |
| HIGH | `push_speed` (F448) | 0.35 m/s | push velocity in every melee | none; X-9 B | S4 |
| HIGH | `depth_k` / `depth_n0` (F453-454) | 0.5 / 4 | log depth law of the shove | "the old law", none; the sourced `depth_phys_k` (Fruin) is off. **Known stand-in (S4, 2026-12-09):** kept until the push contest has a sourced behavioural form. The sourced crowd forces cap the shove near 4 kN a file and make files deeper than ~6 immovable by weight (params/depth_staying_power.md), so depth acts on the front's stepping back, for which no quantitative source was found (Goldsworthy 1997, Krentz, Matthew). depth_phys_k alone flips Leuctra; rear_hold_k (depth in the rout) does not carry it (cannae_exchange_report.md 9, 20) | S4 (delete the loser) |
| MED | `th_shaken` / `th_waver` / `th_rout` (F646-648) | 0.5 / 0.38 / 0.25 | morale state thresholds | none; M-11 B | S1 |
| MED | `m_shock` (F655) | 0.35 | instant shock per fear-weighted casualty | none; M-2 C (fire counted four times) | S1 |
| MED | `m_supp_k` / `m_unanswered` (F634, 640) | 0.015 / 0.03 | suppression and unanswered-fire fear | none (note suggests 0.02 / 0.05) | S1 |
| MED | `elite_demor_cap` (F915) + literal x8 (morale.rs:1080-1092) | 0.3 | demoralization when an elite body routs | none; M-10 C, rates_audit M18/M19 | S3 |
| MED | `rally_base`, `broken_after_min`, `broken_strength`, `rally_min_s`, `rally_clear_m` (F649-661) | 0.03, 15, 0.25, 300, 400 | rally mechanics | none; M-12 B | S1 |
| MED | `capture_frac` (F45) x era table 0.4/0.6/1.0 (combat.rs:1106) | 0.35 | share of fugitives captured | none (rout_pursuit.md says 20% [M]); X-5 | S1 |
| MED | `lull_fatigue`, `bout_end_k`, `bout_lull_s` (F47-53) | 0.75, 1.0, 90 s | bout and lull timing | direction only (Sabin), "PROVISIONAL"; X-7 B | S4 |
| MED | `reach_gap_m` / `reach_penalty` (F40-41) | 2 / 0.4 | shorter weapon against a longer | none; X-3 B | S4 |
| MED | `cav_charge_dist` / `inf_charge_dist` (F621-622) | 250 / 70 m | charge launch distance (also foot reach elsewhere) | none; C-11 B | S1 |
| MED | `gallop_blow_s`, `blown_recover_s`, `gallop_cohesion_per_100m` (F616-619) | 150, 2400, 0.04 | horse stamina, cohesion at the gallop | weak; C-9/C-10 B | S1 |
| MED | `fire_q_lo` / `fire_q_span` (F15-16) | 0.6 / 0.8 | shooter quality on top of battle-rate p_hit tables | none; F-2 C (double count) | S1 (S6 owns fire switches) |
| MED | `melee_mult` (F35) | 1.95 | global melee casualty scale | a unit conversion (Krentz 1985, Sabin 2000), not fitted to scores, but sourced target / engine rate absorbs engine errors; its inline comment (D3319-3332, "Not yet the default") is stale | S4 |
| LOW-MED | `push_coh` (F1134) | 0.3/min | cohesion lost by the shove's loser (cavalry, uncramped bodies) | "PROVISIONAL, unsourced" | S4 |
| LOW-MED | `m_contagion` / `_shock` / `_r` (F637-639) | 0.02 / 0.07 / 200 m | contagion from routing friends | low-confidence design note (morale_cohesion.md 5); M-6 | S1 |
| LOW-MED | era tables behind `staff_min` / `order_loss` / `succession_min` (command.rs) | courier 3.5/4/4.5 m/s, loss 0.01/0.02/0.025, succession 40/25 min | command friction by era | none; K-1/K-4/K-9 B | S1 |
| LOW | `melee_kill` (F1036) | 0.11 | killed share of melee casualties | Ilerda, but a missile ratio by its own doc; the armour formula (`melee_kill_k`) is off | S4 |
| LOW | `smoke_k`, `smoke_half_life_s`, `fire_cone`, `roundshot_max_files`, `breach_m`, `m_fatigue`, `loose_max_w`, `swarm_front_m`, `embark_s`, `stake_plant_s`, `band_leave_k` | various | | none or "PROVISIONAL" | S1/S6 |

Also note: about 40 logic switches were adopted by score A/B gates. Their numbers are mostly sourced, so they are
not counted here.

## B. Engine literals (not in tuning.rs, no switch)

| Sev | file:line | Literal | Controls | Source? | Owner |
|---|---|---|---|---|---|
| HIGH | combat.rs:1875, reused 1890 | `era_k = 0.35` for pre-gunpowder heavy foot (melee >= 0.4 or shield >= 0.15), not horse | cuts p_break of the charged foot by 65% (and the attacker's falter) | direction only (Hanson, Sabin); 0.35 none; C-4 C, "decides Marathon, Leuctra, Hastings, Waterloo, Agincourt" | S1 |
| HIGH | combat.rs:1876, 1894 | `p_break = ((r-0.45)*2*k*era_k).clamp(0,0.9)`, `p_falter = ((0.55-r)*2).clamp(0,0.9)` | every infantry charge's result | none | S1 |
| HIGH | morale.rs:372 | `sens = (1.3-0.6q-0.25exp).max(0.3)` | multiplies every morale drain and shock | none | S1 |
| HIGH | morale.rs:294 | `contagion = 4.0*fleeing/seen` (saturates at 25%) | panic spread | partial (rate cited, not the gain) | S1 |
| HIGH | morale.rs:751, 506 | `th_rout + 0.1(0.5-q) - 0.03 motivation` | rout threshold per body | none | S1 |
| HIGH | morale.rs:1625 | `resolve = 0.85+0.3 courage`, 0.6 with the chief gone | army-break threshold | none | S3 |
| HIGH | morale.rs:1660-1669 | break must persist 180 s | when an army breaks | none | S3 |
| HIGH | combat.rs:359 | morale_factor 1/0.8/0.55/0.4/0.15 by state | melee power by morale state | none | S4 |
| HIGH | combat.rs:1426-1436 | steadiness tables (sf 1/.75/.45/.3, forming 0.45, `0.4+0.6coh`, `1-0.3fat`, `0.6+0.4q`, `+0.1fb+0.1exp`) | every charge, both sides | none | S1 |
| HIGH | combat.rs:3861, 4019 | `q = (0.5+0.7q+0.2exp)*leadership` | melee kill power | none | S4 |
| HIGH | morale.rs:711 | `cohesion -= cas/men*1.2` | cohesion from casualties | none | S1 |
| MED-HIGH | combat.rs:3919-3923 | push mass Cav 1.6, Elephant 6.0, Chariot 2.5 | push by kind | none | S4 |
| MED | morale.rs:1614 | `theta = 0.40-0.15 fat` | army-break share | range cited (25-40%), slope not | S3 |
| MED | combat.rs:1779-1784, 1837-1839, 1845, 1865, 1800, 1924 | cavalry/infantry charge aspect weights, impetus `0.4+0.6 speed`, defence `0.8+0.4 fired`, horse vs elephant +0.3, falter -0.05 morale | charge contest | direction only or none | S1 |
| MED | combat.rs:1966-1983, 4154-4163, 3874, 3972, 3858 | impact 0.04/file, recoil, charge_bonus x0.6, right flank x1.15, `1+0.5(sides-1)`, forming x1.4, crowd `1/(1+0.6(sides-1))`, armour `0.6+melee+0.5 shield`, fatigue `1-0.6 fat` | casualty and push terms | none or direction only | S4 |
| MED | morale.rs:893-918, 1012, 561 | rally multipliers, elite contagion x2.0, recovery `0.01fb+0.004mot` | rally, elite shock | none | S1 (elite: S3) |
| MED | command.rs:1986-1991, 2014, 119, 1719, 2086-2089 | initiative attack `0.1 ai (1-obed)`, costly-attack halt `loss > 0.25+0.4(1-caution)`, order acceptance, leader flight `(0.45-courage)*0.9`, leader-loss shock | leaders' choices | none | S1 |
| MED | tactics.rs:1578-1579, 3585-3599 | pursuit temptation weights ("PROVISIONAL ... direction, not the size"), stall rates | unordered pursuit, stalls | none (admitted) | S1 |
| MED | sim.rs:299 | `score -= loss_frac*2.0` | winner when no side broke | none | S1 |
| LOW | movement.rs:970 | rough-ground disorder `20*(1.3-0.5 drill)` cap 0.15 | | fitted to one target (Polybius 18.31 ~0.3) | S5 |

## C. Unit data (crates/sim/data/*.json)

The data has no per-field source key; provenance sits in `note` texts and [V]/[S]/[M]/[D]/[U] tags. Judgement fields
(`quality`, `discipline`, `drill`, `melee`, `shock`, `terror`, `pursuit`, `bonus_vs`, the `elite` tag) and every
formation multiplier in common.json carry no source.

| Sev | file:line | Unit / field = value | Compensates for | Source? | Owner |
|---|---|---|---|---|---|
| HIGH | napoleonic.json:999 | `br_heavy_cav.discipline` 0.22 (lowest in the library) | makes the Union Brigade unrecallable ~18 min so Jacquinot catches it, "as in Siborne" (command2_report.md:47) | none | S1 |
| HIGH | napoleonic.json:935 | `lancer.bonus_vs` inf 1.4, cav 1.15, broken 1.4 | lancers vs the Union Brigade and squares | none | S1 |
| HIGH | ancient.json:1074-1080 | `libyan_heavy` elite tag, q 0.88 | Zama's second line rout shock (`not_elite` / `elite_src_k` added to undo it); same type at Cannae | none | S3 |
| HIGH | medieval.json:30-45 | French men-at-arms discipline 0.35, mounted knights 0.30 | Agincourt indiscipline as a stat | none | S1 |
| HIGH | napoleonic.json:1219 | `awi_redcoat.terror` 1.2 (line foot) | Cowpens charge contest | none | S5 |
| HIGH | napoleonic.json:1314-1315 | `militia` q 0.32 / d 0.28 (Cowpens overrides back to 0.55) | Cowpens militia | none | S5 |
| HIGH | napoleonic.json:579-586 | `fr_old_guard` elite, q 0.93, terror 1.3 | "La Garde recule" x2 rout shock (M18/M19) | none | S3 (elite) |
| HIGH | medieval.json:11 | `huscarl` q 0.92, elite | Hastings wall | "library defaults" | S2 |
| HIGH | common.json:213 | `shield_wall` melee_def 1.4, missile_def 1.6, target_mult 0.85 | Hastings | none (D-12) | S2 |
| MED | ancient.json:862 | `roman_legionary.quality` 0.55 (raised to 0.7 per scenario at Cynoscephalae and Pydna, not Pharsalus) | per-battle regrading | none | S1 |
| MED | ancient.json (spartan_hoplite, sacred_band, companion_cav, immortal, hypaspist), napoleonic.json (br_guards, russian_guard_inf) | elite tags and q 0.93-0.97 | elite rout shock | none / [D] | S3 (elite) |
| MED | common.json:311, 187 | `mounted_wedge` melee x1.25, morale +0.35; `sarissa_phalanx` melee x1.25, def x1.3 | Gaugamela, Pydna, Cynoscephalae | none | S1 |
| MED | ancient.json:1210-1248, 821, 621, 938, 551; common.json:460 | elephant terror 2.6/2.2, chariot terror 2.2; `bonus_vs` against elephants and chariots (velites 2.0/1.8, agrianians 2.5/2.2, phalangites cav 1.5); `elephant_line.target_mult` 2.5 | Hydaspes, Zama, Gaugamela | none (D-3, D-6) | S1 (Zama: S3) |
| MED | all files | `melee` per type (0.002-0.09) tracks quality (counted twice, D-1); `pursuit` (0.008-0.12) stands in for speed difference (D-4) | every melee and pursuit | none | S4 / S1 |
| MED | napoleonic.json:893-894, 834 | cuirassier terror 1.4 / shock 2.0; `austrian_line.quality` 0.5 | Waterloo, Austerlitz | none | S1 |
| LOW | common.json (24 formations), linear/early_modern/acw | formation multipliers ("all UNVERIFIED"), tercio, cossack, us_xi_corps | | none or [M] | S1 |

## D. Scenarios

Already cleared, per CI: no scenario has `army_break`, a `tuning` block or a unit `morale` override; the `routed`
fractions are re-derived. The Cannae Gauls' and Hastings archers' hand values are dormant (overridden at
defaults by `sourced_k` and `resupply`).

| Sev | file:line | Field = value | Compensates for | Source? | Owner |
|---|---|---|---|---|---|
| HIGH | zama:637-678 | second line `libyan_heavy` elite (not_elite ignored at elite_src_k 0) | the 09:05 army break | contradicts Polybius 15.13.3 | S3 |
| HIGH | zama:861-1201 | clock gates 07:00-07:45 on every Roman phase | timing | none | S3 |
| HIGH | hastings:1155-1210, 994-1135 | feigned flights at 12:30/14:30/14:45, high shooting at 15:30, advance 09:40, counter-attack gate 10:15 | lands events in graded windows | none for the hours | S2 |
| HIGH | hastings:487-548 | `supply.loads` 9 ("enough to shoot again in the last phase"); Breton/infantry/knight q/d below library, no note | outcome-sized stock; who breaks first | none | S2 |
| HIGH | hydaspes:490 | Craterus `arrive: "09:15"` | forces his entry; Arrian 5.18.1 gives a condition (he crossed when he saw Alexander winning) | none for 09:15 | S1 (S6 had Hydaspes; workstream closed) |
| HIGH | waterloo:9428-9516 | general advance `any[routed middleguard, after 20:15]` | forced advance at a clock time | none for 20:15 | S1 |
| HIGH | austerlitz:8424, 8443 | Friant `after 10:15`; Gudin+Friant `after 12:15` | pure clock times | none | S1 |
| HIGH | cowpens:878 | Pickens' militia return at 07:30 | clock return of a rallied body | relative sequence only | S5 |
| MED | pydna:1154-1253 | `at 15:20` gate ("design earliest time"); `after 15:40` on Paullus' cohorts and Nasica | stand-ins for missing gap/cohesion conditions (SA gap 4) | none | S1 |
| MED | leuctra:761 | `after 13:07` on the envelopment wheel | stand-in for a relative delay (SA gap 6) | none | S1 |
| MED | cynoscephalae:1183-1231 | `at 09:10/09:15/09:20` gates on Flamininus' right and the tribune | stand-in for "driven back" | none | S1 |
| MED | gaugamela:1873-2195 | `at` gates 07:15-08:30 (wedge, counter-charge, pursuit) | binding gates (SA 5-7, 12, 23) | none ([E]) | S1 |
| MED | hydaspes:972-1229 | `at` gates 07:40-09:15 | binding (SA 18-19, 23) | none | S1 |
| MED | agincourt:1175-1292 | `at 11:15` gate on the archers' melee and the halt | SA gap 1 | none | S1 |
| MED | cannae:2280-2478 | `at 06:40-07:00` floors on the legions and the encirclement | [U] | none | S4 |
| MED | cowpens:749-815 | `at 07:05/07:10/07:20` floors | SA class C | 07:45 only | S5 |
| MED | austerlitz:7941-8364, 3561-3937, 8163-8234, 2369 | Russian Guard 07:00, Rapp 11:00, Davout arrivals 08:00-11:10, Lochet/Heudelet/Gudin moves, fog 09:30 | "[U] the hour is not sourced" | none | S1 |
| MED | waterloo:8330-8999, 8416 | Byng 12:00, cavalry formed 15:10, d'Erlon 12:45, Bachelu 14:30 (Brown: c.16:00-18:00) | "[U]" hours | none / contradicted | S1 |
| MED | marathon:464 | Persian/Sakae centre q 0.62, d 0.65 (library 0.45/0.5), no note | stiffens the centre that beats the Athenian centre | none | S1 |
| MED | thermopylae:453, 442; pharsalus:72 | `reserve_men` 74000; Greek `reputation` 0.2; Caesarian `reputation` 0.1 | | partly [D] / none | S1 |
| MED | gaugamela (18 groups), hydaspes:214-474, cowpens:344-666 | unnoted quality/discipline overrides | per-battle hand grading | none | S1 (Cowpens: S5) |
| LOW | austerlitz:4833ff, thermopylae:549-1020, agincourt:137-382, waterloo:4891-4905, austerlitz/waterloo leaders | Guard grenadiers 0.82, Greek allies graded, archers ammo 0.75, KGL ammo 0.2, leader `aggression 0.58` filler | | none | S1 |

**Systemic:** about 110 conditional script entries carry an `at` floor; SA finds about 20 that bind. They come out
once the conditions SA lists exist: a relative delay (`since`), `driven_back`, and a gap or cohesion condition.

## Removal order (S1)

Worst first, in S1's area; one commit each, 8-seed effect recorded below:
1. `era_k` 0.35 (combat.rs:1875, and its reuse in the attacker falter): delete. It is an era factor of the kind the
   rule names. The killing volley it stands in for already comes from the fire model.
2. Marathon Persian centre q/d override (no note): back to the library.
3. `br_heavy_cav.discipline` 0.22 and `lancer.bonus_vs`: the Union Brigade compensation.
4. French men-at-arms and knights discipline 0.35/0.30.
5. Scenario clock crutches in unowned battles: Hydaspes Craterus `arrive 09:15`, Waterloo `after 20:15`, Austerlitz
   `after 10:15`/`after 12:15`. Each needs its sourced condition in place of the clock.
6. `pursuit_rate` 10, `m_loss_k` 0.03, `m_recover`/`m_leader`/`m_support`, `m_flank`/`m_rear`: replace with the
   sourced alternatives that exist at 0, or re-derive.

Handed to their owners: army-break terms and elite tags (S3); melee and push constants (S4); Hastings data and
clocks (S2); Cowpens data and clocks (S5).

## Items that cannot simply be deleted

- `pursuit_rate` 10 (tuning.rs; x the type's `pursuit` 0.008-0.12 = 0.08-1.2 fugitives cut down per engaged pursuer
  per minute). Neither rout_pursuit.md nor any repo note gives a rate of pursuit killing or a blow rate to derive one
  from (rout_pursuit.md 3: "No source gave kill rates per minute"; its 0.3-1%/min of fugitive strength are [L]
  guesses). Deleting it (x1) would cut pursuit deaths tenfold against every narrative where most of the losers' dead
  fall in the pursuit (Polyb. 3.116-117, Hdt 6.113). Needs research (Sabin, Goldsworthy; Napoleonic pursuit returns)
  before it can be replaced. Kept, flagged.

## Removal log

| # | Commit | Item | 8-seed sum (15 battles) | Battles moved > 3 | Notes |
|---|---|---|---|---|---|
| 1 | (this commit) | `era_k` 0.35 (combat.rs) and its reuse `attacker_era_k` (tuning.rs, deleted) | **-9.3** (mean 80.1 -> 79.5; 15 x seeds 1-8 against main f3015e7) | Leuctra 80.6 -> 75.0, Thermopylae 89.5 -> 86.5 | inv 0/60, cargo test ok. Trace (Leuctra s1): the Spartiates' p_break before contact against the Theban column 0.08 -> 0.24, the allied hoplites' 0.26 -> 0.59. Xenophon (Hell. 6.4.13-14) has the Spartans meet the charge hand to hand, so the loss shows what era_k was patching: the unsourced break-before-contact law itself (r thresholds 0.45/0.55, slope x2, cap 0.9; table B row 2). That law is next to be re-derived. |
| 2 | (this commit) | Marathon Persian/Sakae centre q 0.62 / d 0.65 override, no note (library `persian_sparabara` 0.45 / 0.5) | **Marathon 87.6 -> 84.3 (-3.4)**, 8 seeds; scenario-only change, the other 14 battles untouched | Marathon | inv 0 on seeds 1-4. Persian dead fall further below their band (worst check mar_pers_killed 0.105 vs 0.22-0.30); `centre_broken` (Hdt 6.113: the Persians and Sakae broke the Greek centre) was already 0% and stays 0%. Hdt 6.113 does say the native Persians and the Sakae held the centre and won there. If that is to count, it belongs in a sourced library type for native Persian foot (Hdt 7.61, 7.211: the Persians proper as the core infantry), not in a one-battle override. |
| 3 | (this commit) | `br_heavy_cav.discipline` 0.22 -> 0.6, the dragoon class value (napoleonic.json); used only at Waterloo | **Waterloo 82.1 -> 81.0 (-1.1)**, 8 seeds; the type is in no other battle | Waterloo | inv 0 on seeds 1-4. As the compensation predicts: the Union Brigade is now recalled in hand, so the French counter-charge that destroyed it rarely lands (k_counter_charge closeness 0.16 -> 0.06; union_destroyed 100% -> 75% of runs). A runaway charge should come from a mechanism (pursuit of a broken enemy by blown, excited horse: Wellington's 'galloping at everything', to Hill 18.6.1812 [S]), not from a 0.22 discipline. Open item. |
| 4 | (this commit) | `lancer.bonus_vs` infantry 1.4 / cavalry 1.15 / broken 1.4 (napoleonic.json), unsourced, stacked on the lance reach 3.0 m | **+0.2**, 8 seeds, the two battles that use the type: Waterloo 81.0 -> 81.5, Austerlitz 75.5 -> 75.8 | none | inv 0 on Waterloo and Austerlitz seeds 1-4. The reach (3.0 m against a sabre's 1.9) still decides the lance's edge through the engine's reach terms. |
| 5 | (this commit) | French men-at-arms and mounted knights discipline 0.35 / 0.30 -> 0.6, the knight class value (medieval.json, plain and _1415 types; English men-at-arms stay 0.85) | **Agincourt 85.1 -> 74.8 (-10.3)**, 8 seeds; the French now win 5 of 8 (were 0 of 8); no other battle uses the types | Agincourt | inv 0 on seeds 1-4. Why: discipline drives (a) the press from behind (combat.rs press_friend, eagerness = 1 - discipline: the rear ranks shoving the front into the English line, the sourced crush of Agincourt, compression_crush.md 1) and (b) men helping wounded to the rear under arrows (combat.rs, 0.6 (1 - discipline)). So the Agincourt crush rested on a nation's stat. Open: the eagerness of the press should come from a sourced attribute (the French nobles' eagerness for the front rank, Monstrelet; depth of the column), not discipline; and the English 0.85 / drill 1.2 are themselves unsourced (next). |
| 6 | (this commit) | Hydaspes Craterus `arrive: "09:15"` plus the `at 09:15` floors on his two orders -> `arrive_when` routed ind_cavl 0.5 (new scenario field, 52be545), the condition his order already carried (Arrian 5.18.1) | **Hydaspes 75.5 -> 74.8 (-0.7)**, 8 seeds; scenario-only | none | inv 0 seeds 1-4. Seed 1: he arrives at 08:10, when the Indian left horse breaks, and gets his order at 08:24, an hour earlier than the clock. |
| 7a | 79ac4e4 (at 0) | Re-derivation of the charge's break-before-contact law, `nerve_state_k` (replaces the knees 0.45/0.55, slopes x2, cap 0.9 that era_k patched): a steady body charged in front stands; a shaken one, or one struck in flank or rear, breaks with the attacker's share r | **+14.8** over 15 battles, 8 seeds (vs main 79ac4e4): Leuctra 70.3 -> 79.5, Agincourt +4.3, Cowpens +4.3, Cannae +1.4; Thermopylae 89.1 -> 86.2, Cynoscephalae -1.1, Austerlitz -1.0 | Leuctra, Agincourt, Cowpens (up); Thermopylae (down) | **Not flipped: inv 1/60.** Austerlitz s2 t=25430: Austrian Jager bn / Vladimir Musketeers 1/2, both broken and fleeing at the west map edge (x ~314-367), a 4.9 m overlap for one tick classed 'arrive' (a body leaving and re-entering the map edge). Clean on main for that seed, but it comes from the edge handling, not the charge rule. Handed to S5. Thermopylae traced (s1): the Greeks' charges no longer break steady Median hazarabam before contact (p_break .17-.28 -> 0); Hdt 7.210-211 has the Medes close and fall in numbers, not run, so the change is right and the score drop sits elsewhere. |
| 7b | 79ac4e4 (at 0) | Re-derivation of the press from behind, `press_order_k` (replaces eagerness = 1 - discipline) | first form (every follower under an attack order presses): **-26.4**, 8 seeds vs main 79ac4e4: Agincourt +5.5, Leuctra +8.2; Cannae -10.4, Pharsalus -9.0, Thermopylae -7.7, Zama -5.9, Austerlitz -4.5, Cynoscephalae -4.5; inv 0/60 | mixed | The losses are the Roman reserve lines (and the Thermopylae contingents) pressing into their own front, which their drill forbade: they waited to relieve it (Polyb. 6.23, Livy 8.8). Scoped by the sourced `relief` doctrine already in ancient.json, and by weapon (foot that fights by fire does not shove into its own front). Re-measured on the current main (below). |
| 7c | (this commit) | **Flip `nerve_state_k` 1** with the two bugs it exposed fixed and flipped: `sep_out_k` (a body already inside an enemy could not step out of it in any direction: Cynoscephalae s1, routed light infantry 8 min inside Legio I hastati 7) and `return_fix_k` (pursuers riding back onto the field straddled the map edge, their cells held inside and closing on each other: Austerlitz s2) | 15 x 2 smoke on main (score is information): the two fixes -11.6 (Leuctra -11.8, winners flip by seed; Zama +5.7, Waterloo +4.8), nerve_state_k on top +15.5 (Agincourt +13.4, Cowpens +6.7, Leuctra +2.8; Thermopylae -4.0, Austerlitz -2.4); earlier 15 x 8 for nerve_state_k +14.8 | | inv 0/30 for each of base, fixes, fixes + nerve; cargo test ok. The unsourced break-before-contact law (knees 0.45/0.55, slopes x2, cap 0.9) is now off by default. |
| 7d | e0ac539 (at 0) | `press_order_k` scoped (relief doctrine or firearms: no press) on main 3dce0d8 | 15 x 2 smoke (information): **-6.4**; Leuctra +12.9, Agincourt +5.9; Cannae -11.2, Cynoscephalae -10.2, Marathon -4.0, Thermopylae -4.0 | mixed | inv 1/30: Pharsalus s2 t 6042, a 1.2 m wide remnant of Gallic horse charging through a cohort of Caesar's 4th line ('reshape' onset; box gap -10 m, cells -1.1 m), the remnant-of-horse overlap class, not the press. Cannae turns over (Romans win 2/2; Roman loss 68% -> 24%, Carthaginian 19% -> 40%): the relief-doctrine scope stops the Roman press, but at Cannae Varro closed the intervals and deepened the maniples (Polyb. 3.113.3), so the scope is too coarse. Cynoscephalae: Macedonian loss 33% -> 68%, the phalanx's rear syntagmata pressing (Polyb. 18.30 has the rear ranks lend their weight, so the press itself is sourced; the loss is in how it kills). **Not flipped. Handed to S4** (the press is a melee exchange input). |
| 8 | (at 0, existing) | `mor_relax` + `mor_cap_fix` (the derived gap-closing recovery replacing the additive m_recover 0.04 / m_leader 0.03 / m_support 0.012 and the contact_rec_k patch) | 15 x 2 smoke on main 3dce0d8: **-24.4**; Agincourt +14.0; Cowpens -14.0, Pharsalus -11.6, Cannae -9.5 | mixed | inv 0/30. Cowpens s1 traced: the British companies break earlier (07:03-07:11 vs 07:06-07:41) but now rally, and the American army breaks at 07:44 (the British won). The American drain while engaged is 41% unanswered fire, 28% loss, 18% flank. The derived recovery (rec_k0 0.02/min, from rally times of 10-90 min) is slower out of contact than the additive m_recover 0.04, so the American line no longer outlasts the unsourced m_unanswered 0.03 drain. Next: m_unanswered (table A) before mor_relax can be judged. |
| 9 | (this commit) | English men-at-arms discipline 0.85 -> 0.6, the knight class value (medieval.json, plain and _1415; the French were already 0.6 after removal 5) | **Agincourt 74.7 -> 73.6 (-1.1)**, seeds 1-4 (eval runs 4); French wins 2/4 -> 3/4 | Agincourt | inv 0/4. Both sides' men-at-arms now carry the same unsourced class value. What is left of Agincourt's outcome rests on the archers, the mud and the press (press_order_k, with S4). |
