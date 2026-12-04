# Hillclimb review: adversarial audit of the last 7 days on main

Reviewer: an independent agent, 2026-12-04. Scope: `git log --since=7.days origin/main` up to 97dd4d8. That is 499 commits, of which **345 touch `crates/sim`, `crates/sim/data` or `scenarios/*.json`**; every one of those has a row below. heldout/ was not read. Method: commit messages, diffs and the code on main.

**Rows in bold** were reviewed against their diff and the code. The other rows are classified from the commit message and the files touched; their verdict is "message-level" and can be overturned. Principles applied: docs/design/modeling_principles.md, plus the 2026-12-04 directive "Root causes, not outcomes". Classes:

- **A**: a general mechanism, driven by inputs.
- **B**: sourced scenario data.
- **C**: a narrow or battle-specific engine rule, or an order or doctrine field that only one scenario sets.
- **D**: outcome-shaping: a re-timed or re-keyed trigger, an unsourced value that moved a score, or a grading or window change.

## Summary of findings

1. **The Waterloo d'Erlon chain is circular** (d316142 -> 69d4d7a -> 97dd4d8).
   - d316142 re-timed the attack from sources and lost 3.8 points, which was the principle working.
   - 69d4d7a then re-windowed the grading. The new windows are *computed* from the same sourced start time + distance / drill pace (13:33, 13:36, 14:01, 14:04), so the checks now test the march model, not history.
   - Its doc says the still-failing dispositions are "now a scenario question". 48 minutes later, 97dd4d8 moved the scenario start to where the windows assume (+1.56).
   - 97dd4d8 also states that the 1,300-1,400 m start "is Wikipedia's, not Houssaye's". The grading table still credits it to Houssaye and uses it for the Houssaye bounds, and was not recomputed.
2. **Artillery ammunition economy is modelled for one army only.** art_husband_k's rate cap (rounds left / daylight left) is behind the British-only doctrine guns_on_troops. art_resupply_k's park is on the twelve RA batteries only ("French park not sourced"). The root cause traced in 125da7d ("the excess is volume of fire") is a property of every gun.
   - Two sourced pieces were bundled under one flag: the narrow no-counter-battery order (fine as doctrine data) and the general husbanding of a finite stock (should apply to all guns).
3. **own_melee_k compares quantities from two different fire models.** Its friendly-fire share comes from `firegeo` (sigma_v_total, MAN), while `fire_geo = 0` and `fire_sigma = 0` on main. So `p` is the table-model hit chance (fire_mult, Rowland degradation) and `aim_state` is 1.
   - Arrows that fall short still kill no friend anywhere. The rule avoids a cost the engine never charges.
4. **first_care_k made first_volley_k and WeaponDef.first_volley dead code.** With fire_sigma 0, `first` (combat.rs:463) now feeds nothing. An adopted switch and a data field are inert, and the sourced "careful first load" cause is no longer modelled.
5. **Held-out battles were used to adopt engine changes.** 9371813 ("held-out mean +7.2, Carrhae 50 -> 85") and 938d577 ("held-out Adrianople +15") adopted changes on held-out scores. 1f99e92, 2ea2b68 and bb2180c were designed from held-out failures. e6af7e8 and 6439264 edited heldout/*.json in the main loop.
   - This breaks principle 8. Carrhae, Adrianople, Leuthen and Bannockburn are no longer independent.
6. **Unsourced trigger thresholds drive large check gains.**
   - a88a630: "30% of it is there [U]", dp_col1_telnitz 0.49 -> 0.92.
   - 3dac841: Vandamme holds "once the 4th Column is 30% routed".
   - ebe7c9c: Kempt and Pack return when d'Erlon is "half in flight", later marked unsourced; k_cav_squares 0.57 -> 0.78.
   - af83986: "reached 0.5"; the sourced Hydarnes departure was later rejected on score in b070084.
7. **Switch sprawl.** Tuning has 385 defaulted fields; 209 are `*_k` (153 on, 56 at 0), and ~95 fields in all sit at 0. No adopted switch has had its off branch deleted. One family (fire_geo) is a parent at 0 with five children that "need fire_geo". The blocked-step, interpenetration, *_once, leader and resupply families each grew one rule per symptom (see Consolidation).
8. **Good practice seen**, and worth keeping:
   - Score drops accepted for sourced changes: d316142, first_care_k (-5.4), 48f4bab, 43cd213.
   - Masked mechanisms reported instead of compensated: last_stand_k, pin_behind_k.
   - Removing unused switches (50c3dfe), and reverting a change whose gain was its own micro test (bec8eac).
   - No battle or unit names in engine code. The string matches found are on weapon ids (`id.contains("rifle")` in combat.rs:1066 and firegeo.rs:86, which should be a `rifled` data field) and the side's display name in the x_chief experiment.

## Named switches: adversarial check of the root-cause claims

| Switch (commit) | Claim | Check | Deeper factor | Verdict |
|---|---|---|---|---|
| art_husband_k (81a2735) | 54e/55e lost 925 to Allied guns before 13:00 because the guns fired freely at long range | The trace is sound (3,024 balls; per-ball lethality matched von Decker in 125da7d). The cure is gated on `guns_on_troops == Some(true)`, set only in british_line_1815. HUSBAND_CLOSING_MS 0.3 and HUSBAND_MIN_MIN 30 are [U]. `half_hit_range()` is a second definition of effective range beside WeaponDef.eff_range / eff_range_k(0). Waterloo fell 77.5 -> 76.7 (honest). | Stock-limited rate of fire for all guns; the French battery is uncapped | should be generalised: split into a general `ammo_economy` and the doctrine `no_counter_battery` |
| art_objective_k (115d126) | Napoleon's order: the 24 guns fire on the troops at Mont-Saint-Jean | The quote fits. Implementation: target score `d + 1.5 lat_excess + dist(objective)` with unsourced equal weights. One check went 0.41 -> 1.00 and the suite +3.04. Only Waterloo sets fire_on. | The target-choice preference duplicates art_husband's target filter | suspect: test the weights; merge into one target-priority function |
| art_resupply_k (f36da37) | Sandham fired more than he carried, so waggons came up | Source fits. Third copy of the refill code (`resupply`, bow_empty_k >= 2, this). The trip is one-way at gun walk speed, although Mercer sent for the waggons. The `resupply_due` early return for guns is ungated. Park [U]. British only. | Logistics asymmetry between sides | should be generalised |
| hollow_sq_k (09bccff) | Roundshot counted the hollow of a square as full, about 2x | Algebra checked: old `path x men / area` gives 4n/file_w per lane, new 2n x lane/file_w, so a factor of 2. Correct. Keyed on `all_round`, which holds only for `square` today. | Density-along-a-path is computed separately in several places | sound; key on an explicit `hollow` formation field |
| sq_gap_k (63997d8) | Close column of squadrons has 12 m between squadrons | 1829 ordonnance used for 1815 [U]; the British get the French gap. Depth is added in world.rs and again inline in morale.rs. The switch duplicates the data's own off state (sub_gap 0). The trigger was an audit threshold. | Infantry columns of divisions have gaps too | sound; drop the switch, reuse sub_gaps() |
| route_march_k (b070084) | Hydarnes' jam = bodies counter-marching to the route head | The trace is convincing and the fix is order semantics. It duplicates nearest-leg logic and sits beside path_k. The same commit keeps a [D] 09:00 departure because the sourced ~06:45 scored 78.4 -> 68.6. | Thermopylae's compressed time frame | sound mechanism; the timing debt is D |
| own_melee_k (6901e55) | Persian archers 170-185 m back killed 300-600 Greeks over their own men | Mixed-model inequality (see finding 3). Friendly casualties are not modelled. The threshold "friend share > p" weighs a friend's death equal to an enemy's [U]. | No friendly-fire casualties | suspect |
| pedem_oblique_k (d8e4571) | Militia stood pinned before Howard's front | The 45-degree candidate search is local to Withdraw. It is the ninth blocked-step rule. +0.15 on one check. | No shared free-step solver; the militia's retirement goal lies behind Howard | should be generalised |
| redress_fire_k (a7d89e5) | Howard broke at cohesion 0 from his own fugitives | The rate under fire equals the rate in quiet [U]. It cancels part of router_pass_k / breach_coh_k's cohesion cap: one term offsetting another (principle 3). | Why the fugitives pass through Howard at all | suspect |
| first_care_k (7d12845) | first_volley 2.0 double-counts aim and clean air | The claim holds, and the drop was accepted. Side effect: first_volley_k and `first_volley` are now dead. | — | sound; delete the dead code |

## Switches at 0 on main

| Switch | Commit | Reads | Recommendation |
|---|---|---|---|
| depth_phys_k | c488e0b | 2 | Keep, track. A sourced (Fruin) replacement for depth_k. Two depth laws must not both survive: gate and pick one. |
| graze_k | 125da7d | 5 | Keep, track. Sourced (von Decker). Merge rev_slope_k (0) and ricochet_wet_k into it before gating. |
| sup_cycle_k | 2862585 | 3 | **Adopt or redesign.** It fixes a deadlock, which is a bug. Make sup_hold acyclic by construction (wait only on a body nearer the enemy). |
| unwilling_stick_k | dbbbd2e | 2 | Remove. Not adopted; its own commit puts the cause elsewhere. |
| eleph_crew_k | 0fea066 | 7 | Remove, or fold into eleph_amok_k / occ_k. |
| axis_keep_k | c7feaf5 | 2 | Remove. Not adopted; root named elsewhere (nobay_k 2). |
| pin_behind_k | e0d51c6 | 3 | Keep (sourced, masked mechanism documented). |
| last_stand_k | a34abf0 | 5 | Keep (sourced doctrine data, masked mechanism documented). |
| wing_pursuit_k, recall_rear_k | 3d509ef | 8, 3 | Keep one pursuit-range law; merge with army_pursuit_k / recall_k. |
| x_a, x_b, x_c, x_chief, x_evade, x_contact_cap, x_hold_anchor | 86e0fb7 | 1-6 | **Remove.** Unnamed bug-hunt experiments. x_chief parses the side's display name. |
| leth_k, leth_dis_mode, leth_lead_k (and leth_cap/leth_free, on but acting on an off term) | a9905cf | 2-8 | Remove the family, or adopt leth_k and keep leth_cap. A cap on an off term is dead. |
| fire_geo, fire_sigma, fire_mdef, fire_cover, fire_canopy, fire_sil | ae69751, e3d979a | 1-6 | Decide fire_geo as one gate. Today five children are dead and own_melee_k uses it half-on. |
| eff_range_k, rev_slope_k, prone_k | 4d196eb | 3-10 | Merge eff_range_k with half_hit_range; merge rev_slope_k into graze_k; prone_k keep or remove with the reverse-slope doctrine. |
| seg_fear_k, seg_diffuse, seg_breach_shock, second_front_k | f4f3a1f | 1-3 | Remove. |
| band_step_s, band_relief_s | bfd4e90 | 2-4 | Remove if depth bands stay as adopted. |
| reserve_shock, fire_harm, news_vis, victor_holds | e9bdbb5 | 2-7 | Remove (leader_news_k and chief_rumour_k now carry the news). |
| mor_relax, army_news, router_mor_k, flank_union | fcdf32c | 2-19 | Remove. army_news has 19 read sites, all inert. |
| melee_kill_k, push_coh_k, melee_class_k, flight_physio_k, pursuit_enc_k, pursuit_armour_k, pursuit_catch_k, impact_once_k, push_once_k | f9d2957 | 2-4 | Remove (superseded by melee_mult 1.95, push_order_k, breach_once_k). |
| contact_face_k, flank_once_k | 6e72060 | 4, 14 | Remove or adopt; flank_once_k is part of the *_once family. |
| mask_missile, refuse_mem, refuse_cost, refuse_max | b36024a | 3-10 | Remove (mask_exact is adopted). |
| order_stick, collapse_k, collapse_trap_min | 59ba0ca, cb7467e | 2-6 | Remove. |
| hold_line_k, bow_empty_k, leader_one_el | 9d94b85 | 2-8 | Remove. bow_empty_k >= 2 is the third refill path. |
| mor_cap_fix, refuse_fire_fix | bd52867, b065ec0 | 2 | Remove. A "fix" left off for days is either not a fix or should be on. |
| support_push_k, cof_k, charge_screen_k, safety_k, fire_ranks_k, offmap_pursuit_k, line_face_k, line_charge_k, face_k, slot_width_k, pursuit_anchor_k, dress_abreast_k, cleft_k, chief_rally_k, relief_pass_k, frame_k, army_break_k | various | 2-12 | Remove unless a named open item in BATTLE_TODO depends on it. |
| field_wounded_k, foot_pursuit_k, flank_closing, unans_harm_k, los_perceive, leader_post_clear, bout_shock_k, give_ground_disorder, push_ground_coh, crush_k, bout_luck, m_push, elite_rally_k | various | 1-8 | Remove. field_wounded_k says "no sourced fraction yet". |

## Consolidation opportunities

1. **Free-step / blocked-movement solver.** line_room_k, pedem_k, pedem_oblique_k, retire_face_k, nobay_k (step), loose_gw_k, wheel_room_k, bend_k, press_wall_k, barred_k, unjam_k and pin_behind_k each answer "the way I want to step is shut; where do I go?" at a different call site, with its own candidate angles.
   - One `World::free_step(body, wish_dir, max_step, allow: {oblique, sidestep, face_about})` that returns the best room-respecting step would replace ~10 switches. Each would then be a policy argument (which candidates a drilled, loose or mounted body may use), driven by formation data.
2. **Interpenetration (passage of lines and fugitives through friends).** fug_solid_k, fug_interval_k, router_pass_k, breach_coh_k, screen_pass_k, horse_lane_k, relief_pass_k(0), relief_iv_k, router_mor_k(0) and 9a10bd0's press rule.
   - One rule should say who may pass through whom, where (interval or file), at what cost to the passed body's cohesion, and at what speed, from the two bodies' order and drill.
3. **One-shot shock latches.** evade_once_k, falter_once_k, nerve_once_k, press_once_k, breach_once_k, impact_once_k(0), push_once_k(0) and flank_once_k(0) all fix the same bug class: a per-tick test re-firing a one-time effect. Use one latched-event helper (fire once per episode, re-arm on a condition), and delete the off branches.
4. **Artillery.** Three groups:
   - (a) Target priority: art_husband's no-CB filter, art_objective_k's fire_on and the "threatening cavalry" priority should become one scored target function whose terms come from doctrine and order fields.
   - (b) Ammunition: art_husband's pacing, art_resupply_k, `resupply` and bow_empty_k >= 2 should become one stock-and-resupply model for every army.
   - (c) Ground: graze_k, rev_slope_k and ricochet_wet_k should become one roundshot-ground model.
   - Also eff_range_k vs half_hit_range: one definition of effective range.
5. **First volley.** first_volley (data), first_volley_k, first_care_k and fire_sigma's first_care should become one term. Today two of them are dead.
6. **Fire geometry.** Decide fire_geo (and with it fire_sigma, fire_mdef, fire_cover, fire_canopy and fire_sil) as one gate. Until then own_melee_k must not call firegeo against a table-model p.
7. **Body density along a path.** hollow_sq_k, own_melee_risk's rho_f and roundshot files_in_path should become one `men_along(body, segment)` from formation geometry (hollow, sub_gap, ranks).
8. **Leaders.** leader_risk_k, leader_stay_k, leader_ride_k, leader_kill_k, leader_news_k, chief_k, chief_shield_k, chief_post_k, chief_rumour_k, chief_leaves, chief_rally_k(0), x_chief(0), leader_one_el(0) and leader_post_clear(0) amount to 14 switches. Adopted ones should lose their off branches; the 0s should go.
9. **Horse vs elephant fear.** horse_fear_k, cav_shun_eleph (100 m [U]), eleph_horse_k and eleph_open_k's fright on horse are four rules; make one horse-fear field around elephants.
10. **Pursuit range and recall.** army_pursuit_k, offmap_pool_k, offmap_pursuit_k(0), wing_pursuit_k(0), pursuit_anchor_k(0), pursuit_gate_k, foot_pursuit_k(0), no_pursue_k, recall_k and recall_rear_k(0).
11. **Elite demoralisation.** elite_demor_cap 0.3 plus elite_cap_mode (cap for mounted bodies only): a mode switch on a cap. Make it one law by the share of the elite lost, for all arms.
12. **Adopted bug-fix switches** (los_pick_k, limber_fix_k, close_fix_k, charge_clear_k, arrive_inside_k, sweep_k, first_break_k and the *_once family): their off state is a known bug. Hard-code them and delete the old branch. The principle-6 A/B was for adoption, not for keeping the bug reachable.
13. **Single-scenario order/doctrine fields** (guns_on_troops, fire_on, standard_thrown, with_chief, last_stand): acceptable as data, but standard_thrown overrides an outcome (p_falter = 0). Route it through the existing will/motivation input (unwilling_k, driven_k) instead.

## Top 10 most suspect changes (ranked)

1. **69d4d7a + 97dd4d8: Waterloo d'Erlon grading re-window, then the start moved to match.**
   - Evidence: the new windows are derived from the start + pace, not observed. The doc says "now a scenario question". The scenario followed 48 min later (+1.56 in total after 69d4d7a's +0.57). The Houssaye column uses a 1,300-1,400 m start that 97dd4d8 says is not Houssaye's.
   - Test: recompute the windows with the corrected provenance (Siborne start only, or both starts at the inner brow) and re-score 24 seeds on the *same* sim. Then grade with the Wikipedia windows restored and compare. If the gain comes only from the window change, the check is circular. Replace the dp_*_ridge times with an independently attested event (Picton's death, the Union Brigade's charge time) or drop them.
2. **9371813, 938d577: adopted on held-out scores.**
   - Evidence: the commit subjects quote held-out deltas as the reason.
   - Test: re-run the A/B on the 15 training battles only (24 seeds) for horse-archer set C and loose_max_w. Adopt only if not WORSE there. Mark Carrhae, Adrianople, Leuthen and Bannockburn as contaminated in heldout reporting.
3. **81a2735 art_husband_k: general cause behind a British-only flag.**
   - Evidence: combat.rs gates the rate cap on `doctrine.guns_on_troops`. The grand battery and the Allied guns face different ammunition physics.
   - Test: apply the stock/daylight cap to all guns (doctrine-free) with guns_on_troops controlling only the counter-battery filter. Run Waterloo, Austerlitz and Cowpens for 24 seeds, and trace the grand battery's rounds fired by 13:30 against Houssaye's and Duncan's figures.
4. **6901e55 own_melee_k: mixed-model inequality.**
   - Evidence: combat.rs:690-698. `p` comes from the table model with fire_geo 0; `own_melee_risk` uses firegeo with aim_state 1.
   - Test: (a) run Thermopylae for 16 seeds with fire_geo = 1 and fire_sigma = 1, with and without own_melee_k, and see if the gain survives under one model. (b) Count how often `continue` fires against how often the friendly share exceeds a tenth of p. If the rule bites only at the margin, the claimed root is not it.
5. **a88a630, 3dac841, ebe7c9c, af83986: unsourced trigger thresholds.**
   - Evidence: "30% [U]", "30% routed" (no figure in Stutterheim p. 107), "half in flight" (marked unsourced later), "reached 0.5".
   - Test: sweep each threshold over {0.1, 0.3, 0.5, 0.9} on 16 seeds. If the graded check swings strongly with an unsourced number, the score is being set by a script, not emergent. Replace it with a sourced condition or a time.
6. **115d126 art_objective_k: +3.04 from one order field and unsourced target weights.**
   - Evidence: lhs_holds_midday 0.41 -> 1.00. The score adds metres of range to metres from the objective with weight 1.
   - Test: vary the objective weight over {0.25, 1, 4} and move fire_on to the Allied ridge crest on the Charleroi road. If lhs_holds_midday stays near 1 across them, the order (not the weight) is the cause. Also trace the rounds falling on LHS per hour against Siborne's account of the garrison under fire.
7. **6996cae: grand-battery source chosen against Siborne.**
   - Evidence: Siborne pp. 391-392 has the 74 guns opening with the advance; Houssaye was chosen; +1.95; the hollow_sq_k fix followed.
   - Test: run 24 seeds with Siborne's timing (all three parts at 13:30). Report both. Settle the source on its merits (eyewitness proximity) without regard to the score.
8. **a7d89e5 redress_fire_k: a term offsetting another.**
   - Evidence: the motivation is Howard's cohesion zeroed by fugitives passing through (router_pass_k cap). Under-fire regen = quiet regen [U].
   - Test: on Cowpens, 16 seeds, run redress_fire_k 0 with pedem_oblique_k 1 and the militia's retirement via sourced. If Howard no longer collapses, redress_fire_k is compensating, not causal. Separately, look for a source on dressing rate under fire.
9. **b923a46 first_break_k: a victor rule changed on one Hydaspes seed.**
   - Evidence: the A/B was 4 seeds, Hydaspes only, outcome rule only.
   - Test: list every run in the 15 x 24 suite where both armies broke. Compare the first_break and zone/loss verdicts with the sourced victor. If the rule matters only in Hydaspes, it is a single-battle grading rule.
10. **f36da37 art_resupply_k: a parallel refill path with a one-way trip and British-only data.**
    - Evidence: combat.rs:986-1001 against 1003-1021. tactics.rs `resupply_due` returns false for guns regardless of the switch.
    - Test: with art_resupply_k 0, check bit-identity against the pre-commit main on a scenario with gun supply (there is none, so a micro test is needed). Then switch to a round trip (2 x distance) and add a French park at Rossomme [U], and see whether Waterloo's artillery checks move by more than noise.

Runner-up: 7d12845 first_care_k is sound, but it left first_volley_k and WeaponDef.first_volley dead.

**Check run** (one short sim, main binary at 09bccff): `battlesim eval scenarios/cowpens.json --runs 1 --seed 1` with defaults, and again with `BSIM_TUNE='{"first_volley_k":0}'`. The outputs are byte-identical (17,033 bytes each, `cmp` clean). first_volley_k is inert on main, as the code reading said. Delete it with the `first_volley` field, or fold the careful-first-load cause back in as a single term.

## Per-commit table (345 commits touching crates/sim, crates/sim/data or scenarios)

**Bold hash** = reviewed against the diff and the code; other rows are classified from the message (message-level).

| Commit | Subject (truncated) | Class | Verdict | Reason | Deeper factor |
|---|---|---|---|---|---|
| **97dd4d8** | Waterloo: d'Erlon's columns start from the inner brow of the intervening ridge (insert-onl... | B (D process) | suspect | Start place sourced (Siborne p. 385), but the 12:45 time and "100-150 m behind the crest" are derived [D]. It landed 48 min after 69d4d7a, whose doc says the failing d'Erlon dispositions are "now a scenario question", and it moves the scenario to the start the new windows already assume (+1.56). The grading Houssaye column still uses the 1,300-1,400 m that this commit says is not Houssaye's. | The windows and the start are computed from the same quotes, so the dp_*_ridge checks now test march pace, not emergent behaviour |
| **69d4d7a** | Waterloo grading: d'Erlon's windows re-sourced from Siborne (13:30-13:45 from the inner br... | D | suspect | Grading re-window after d316142 lost points on exactly these checks. The new times (13:33, 13:36, 14:01, 14:04) are computed as sourced start + distance / drill pace, so they are derived from the scenario's own inputs, not observed. The table credits the 1,300-1,400 m start to Houssaye, which 97dd4d8 contradicts, and the windows were not recomputed after that. | Circular check: order time + pace predicts the arrival the check grades |
| **09bccff** | Roundshot through a hollow square counts the two faces crossed (Tuning hollow_sq_k, adopte... | A | sound | Geometry derived from the square itself (2 faces x ranks per lane). Keyed on all_round, which today is only `square`; a future solid all-round formation (orb, schiltron) would wrongly get the hollow discount. Found because 6996cae lowered squares_hold_all. | Body density along a line of fire is computed in several places (roundshot, own_melee_risk, graze). It should be one function of the formation's geometry |
| **d316142** | Waterloo: d'Erlon's advance re-timed 13:00 -> 13:45 (Siborne pp. 391-392 ~13:30-13:45; Hou... | B | sound | Sourced re-time (Siborne 13:30-13:45; Houssaye ~14:00), disagreement recorded, score fell 80.92 -> 77.12 and was accepted. This is the principle working. It was followed by the grading and start changes (69d4d7a, 97dd4d8), which recovered the score. |  |
| **63997d8** | Close column of squadrons drawn with its distances: FormationDef sub_ranks/sub_gap + Tunin... | A | sound / should be generalised | A FormationDef data field (sub_ranks, sub_gap) driven by the drill book is general. But the 1829 text stands in for 1815 [U], the British column takes the French gap, and depth is added in two code paths (world.rs spawn and an inline copy in morale.rs). The switch is redundant: sub_gap 0 is already "off". The trigger was an audit threshold (shape 5.66 -> 0). | Infantry columns (column of divisions) have the same distances but get none |
| **6996cae** | Waterloo: the grand battery's opening re-timed: the corps 12-pdrs open at 11:50; the Guard... | B | suspect | Sourced (Houssaye pp. 189-193), but Siborne pp. 391-392 has all 74 guns opening with the advance. The source chosen was the one that scored higher (+1.95), and the opening was made possible by splitting one command into three. Knock-on: Pack's squares were bled by the 8-pdrs, which led to hollow_sq_k. | Source choice between disagreeing authors was not settled independently of score |
| **b070084** | Adopt route_march_k: a body ordered along a route joins it at its nearest leg instead of c... | A | sound | Fixes order semantics (join a route at the nearest leg; halt a column on the road). General and input-driven. But it is a second route-following mechanism beside path_k (least-time routes): nearest-point-on-polyline logic is now in command.rs twice. The same message records that Hydarnes' sourced ~06:45 departure was rejected because it scored 78.4 -> 68.6, so a [D] 09:00 time stays because of score. | Thermopylae timing debt: the compressed frame (09:00 [D]) is being kept because of score |
| **115d126** | Waterloo: the grand battery fires on the troops at Mont-Saint-Jean: bombard order field fi... | C | suspect | An order field used by one scenario (fire_on). Target score `d + 1.5 lat + dist(objective)` has unsourced, equal weights. One check moved 0.41 -> 1.00 (lhs_holds_midday), and the suite moved +3.04 from it. The effect is to move the grand battery's fire off La Haye Sainte. | Same kind of target-choice preference as art_husband's no-counter-battery. Both should be one doctrine/order-driven target-priority function |
| 6b786f9 | Waterloo: the French grand battery on Siborne's intervening ridge, 600-800 yards from the ... | B | sound | Scenario data with cited sources (message-level check). |  |
| 9dd60f1 | Waterloo: Allied batteries re-posted per Siborne pp. 351-352 (also pp. 377-378, 424; Merce... | B | sound | Scenario data with cited sources (message-level check). |  |
| ff37744 | Waterloo: Bylandt's brigade at its post-Quatre Bras strength per battalion (De Bas & T'Ser... | B | sound | Scenario data with cited sources (message-level check). |  |
| 442c9f9 | Waterloo: the 1/95th re-posted per Siborne (ch. IX pp. 331-332, ch. X pp. 399-400 [V]): tw... | B | sound | Scenario data with cited sources (message-level check). |  |
| **f36da37** | art_resupply_k (adopted): a shot-out battery is resupplied by the reserve waggons coming u... | A (C data) | should be generalised | Third ammunition-refill path (beside `resupply` and bow_empty_k >= 2), copy-pasted. The trip is one-way at the gun's walk, but the message goes and the waggons come back. The `resupply_due` early return for guns is not gated by the switch. Only British batteries have a park, so French guns cannot refill: an asymmetry. Park position [U]. | One resupply mechanism (who moves, how far, how fast) for every arm and side |
| **e1950a1** | Land cover, Marathon: the Great Marsh holds an open lagoon behind the beach barrier in 490... | B | sound | Sourced land cover; the dispute is recorded. |  |
| **6901e55** | Adopt own_melee_k: archers do not lob over their own men locked hand to hand with the targ... | A | suspect | Decision rule: hold fire when the friendly-fire share > p. The friendly share comes from firegeo (sigma_v_total, MAN), but by default fire_geo = 0 and fire_sigma = 0. So p is the table-model hit chance (fire_mult, Rowland degradation) and aim_state is 1. The two sides of the inequality come from different models. Arrows that fall short still kill no friend: the cost is never applied, only avoided. | Friendly fire is not modelled. The deeper fix is that short arrows land among whoever is there, and the shooters' choice follows from that |
| **92ce039** | Land cover: Cowpens on open woods and Pydna's sea, lagoon and shore. Cowpens base open_woo... | B | sound | Sourced land cover; parameters of the new ground type are partly [U]. |  |
| **81a2735** | art_husband_k (adopted): guns ordered to fire on troops coming under their fire, not on ba... | C | should be generalised | Two mechanisms behind one British doctrine flag. "No counter-battery" is Wellington's order, a narrow sourced doctrine (fine as data). Ammunition economy (rate <= rounds left / daylight left) is not doctrine: every army's gunners husbanded ammunition, yet here only the British do. HUSBAND_CLOSING_MS 0.3 and the 30-min floor are [U]. half_hit_range() duplicates eff_range_k's WeaponDef.eff_range ("effective range"). | Rate of fire at long range not bounded by stock (traced in 125da7d: "the excess is volume of fire") is a property of all guns, not of the British |
| **125da7d** | graze_k (default 0): roundshot grazing fire on the real ground. Traced Waterloo's forward-... | A | parked (keep, track) | A sourced physical model (von Decker) that would replace the unsourced ricochet_wet_k. It overlaps rev_slope_k (0), which models the same ricochet loss behind a crest. | Merge rev_slope_k and ricochet_wet_k into graze_k, then gate it |
| 783bbfd | Pydna on real ground: Copernicus GLO-30 placed by the initial front of Hammond (JHS 1984 f... | B | sound | Sourced terrain/DEM. Map orientations marked [U]. |  |
| **396ab04** | Leuctra on real ground: Copernicus GLO-30 (woods/built-up masked, harmonic fill) anchored ... | B | sound | Real DEM; map north [U]; score neutral. |  |
| **377ba99** | Cowpens on real ground: USGS 3DEP bare-earth lidar (make_dem.py dtm_3dep source) on the lo... | B | sound | Real DEM; map orientation [U]. |  |
| **2862585** | sup_cycle_k (default 0): a body does not halt behind a friend whose own sup_hold leads, fr... | A | should be adopted or redesigned | A deadlock (a cycle of sup_hold waits) is a bug, not a modelling choice. It was not adopted on 4 seeds and a mixed audit. A cycle in support-waits means sup_hold should be a DAG by construction (wait only on a body ahead toward the enemy). | sup_hold has no ordering |
| **48f4bab** | Agincourt on real ground: Copernicus GLO-30 (woods/built-up masked, harmonic fill) anchore... | B | sound | Real DEM; site from Wikipedia coordinates [U]; score fell 86.0 -> 84.4 and was accepted. |  |
| **ac37f89** | Waterloo on real ground: Copernicus GLO-30 (woods and built-up masked by WorldCover, harmo... | B | sound / [U] | DEM warped by six landmarks with rigid residuals up to 398 m. The warp is a fit, and its error is larger than many of the sourced position changes that follow. |  |
| 38d3f9b | Terrain: real elevation support. map.dem names a quantised DEM file next to the scenario (... | A | sound | General engine change (message-level check). |  |
| **a7d89e5** | Adopt redress_fire_k: a halted formed body out of hand contact re-dresses its files under ... | A | suspect | Re-dressing under fire is sourced in kind, but "same regen rate under fire as in quiet" is [U]. The motivating trace is Howard's line zeroed by its own fugitives (router_pass_k / breach_coh_k). So this term partly cancels another term (principle 3). | Why the militia pass through Howard's line at all (retirement route and goal; see pedem_oblique_k) |
| **d8e4571** | Adopt pedem_oblique_k: a body falling back under orders whose way straight back is shut by... | A | should be generalised | The 45-degree oblique search is added at one call site (Withdraw). There are already line_room_k (go round), pedem_k, retire_face_k, loose_gw_k, wheel_room_k, bend_k, press_wall_k, unjam_k and pin_behind_k(0), each with its own "where can I step" logic. Motivated by one check (dp_militia_retired_left 0.62 -> 0.77). | No shared free-step solver; each blocked-movement case gets its own rule |
| **624e617** | Waterloo P6: Guyot's Guard heavy cavalry stationed in rear of Kellermann's corps (Siborne ... | B | sound | Sourced station (Siborne p. 363); neutral score. |  |
| **c9bbfa2** | Waterloo P6: Milhaud, Delort and the Guard light horse form in the hollow west of La Haye ... | B | sound | Sourced form-up place and time (Siborne pp. 443-444). |  |
| **c488e0b** | depth_phys_k (switch off, pod gate pending): shove depth law from summed leaning force sat... | A | parked (keep, track) | Sourced (Fruin 1993) replacement for depth_k's depth law; pod gate pending. Two depth laws now coexist (depth_k/depth_n0 adopted, depth_phys_k off). | Resolve: one depth law |
| **0f68c53** | Clear contact lists of inactive bodies (snapshot hygiene, runs bit-identical); BATTLE_TODO... | A | sound | Hygiene, bit-identical. |  |
| **dbbbd2e** | unwilling_stick_k (switch off, not adopted); Leuctra phase pass: P4 traced to the deep col... | A | remove | Not adopted. The message itself concludes the Leuctra P4 problem lies elsewhere (the deep column's fight). |  |
| **7d12845** | Adopt first_care_k: the opening musket volley no longer takes the unsourced first_volley 2... | A | sound (leaves dead code) | Removes a double count and accepts a -5.4 drop: correct practice. But with fire_sigma 0 (default), `first` now feeds nothing. first_volley_k (adopted) and WeaponDef.first_volley are dead, and the sourced "careful first load" cause is no longer modelled at all. | Consolidate first_volley, first_volley_k, first_care_k and fire_sigma's first_care into one term |
| **1d85722** | Fix arrow_energy_k: a shield with no shield_j now stops the arrows that hit it (shield_sto... | A | sound | Fixes an inconsistency with mail_k. |  |
| **8aefbf5** | Adopt loophole_k (Waterloo P2): a loopholed wall is fired through by a body within 15 m of... | A | sound / [U] | Loopholed wall as terrain data (general). 15 m firing distance [U]. |  |
| **a3cbcfa** | Adopt loose_gw_k: a loose body giving way out of a crowd steps only as far as it frees the... | A | sound | Blocked-movement rule (see consolidation). |  |
| b99afd1 | Hastings: the shire fyrd's equipment sourced in a scenario-local type fyrd_shire. Domesday... | B | sound | Scenario data with cited sources (message-level check). |  |
| **95171e4** | Waterloo P2: Hepburn's 2/3rd Guards go by the hollow way to the Great Orchard's front hedg... | B | sound | Sourced route [V]. |  |
| **8fe67d3** | Cowpens: the rifle screen fires once, then withdraws (JAR 2025 via conduct doc 4.2 [S]; vo... | B | sound | volleys_then_retire 2 -> 1, sourced [S] (secondary). |  |
| **43cd213** | Adopt throw_close_k: line foot with javelins/pila throws as it comes and closes with the s... | A | sound | Sourced; pod -5.x accepted. |  |
| **155b1e0** | Adopt mail_k: arrows against mailed men and the shield wall by energy and coverage. Rivete... | A | sound | Energy and coverage law for mail. |  |
| **f30ee67** | Waterloo P2: only four Companies of the Coldstream go down to Hougoumont with Woodford (37... | B | sound | Sourced garrison split (Siborne). |  |
| **7912a45** | Adopt barred_k: barred bowmen close to hand contact (line foot, Hdt 7.61/9.62) or step bac... | A | sound | barred_k, sourced; another blocked-movement rule. |  |
| **36acda3** | Adopt leader_news_k: a leader's loss reaches his men by sight and by word, not in one tick... | A | sound | Leader news by sight and word (general). |  |
| **a88a630** | Austerlitz P1: the 1st Column marches at seven 'from the heights of Hostieradeck, by Aujes... | B/D | suspect | "then on Telnitz once 30% of it is there ([U])": an unsourced trigger threshold that moves dp_col1_telnitz 0.49 -> 0.92 and dp_telnitz_held 0.37 -> 0.88. | Column march speed and length on the real ground |
| **9e4da9a** | Adopt line_cover_k: a line map feature (wall, hedge, road, stream, trench) also paints eve... | A | sound | Grid traversal is a geometry fix. |  |
| **0fea066** | eleph_crew_k (switch off, not adopted): elephant riders hit by presented area; amok when m... | A | remove or merge | Not adopted (pod -0.1). Elephant crew handling is already split over eleph_flank, eleph_amok_k, eleph_open_k and occ_k. |  |
| 1d362f6 | Drain tables log the one-tick morale shocks (leader loss and news: column army; reserve/el... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **ebe7c9c** | Waterloo P4: Kempt's and Pack's brigades go back to their line on the ridge once they have... | B/D | suspect | Kempt/Pack return keyed on "d'Erlon half in flight". Later commit a88a630 marks the threshold unsourced. k_cav_squares 0.57 -> 0.78. | Why Pack pursued down the slope (no recall / pursuit doctrine for foot) |
| e6da88e | Drain-by-cause tables count the per-minute morale terms only in ticks a body is in hand co... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **90ae6fb** | Adopt repulse_k: foot whose assault is beaten off (under a quarter lost, not flanked, agai... | A | sound | repulse_k: "under a quarter lost" [U]. |  |
| **122a381** | Adopt horse_lane_k (Waterloo P4): formed foot opens lanes for its own horse going in to th... | A | sound | Passage of lines for own horse (general, Waterloo P4). Overlaps screen_pass_k, relief_pass_k(0), fug_interval_k and router_pass_k: five interpenetration rules. | One interpenetration mechanism |
| **fd2255c** | Adopt wheel_room_k (Cannae P2, the horse fight by the river): a horse body that would give... | A | should be generalised | Another blocked-room rule (horse that cannot give way). | Shared free-step solver |
| **b25884f** | Adopt sweep_k: steps stop at the first contact along their path, found exactly (convex sep... | A | sound | Exact sweep. |  |
| **b40145b** | Arrows by energy against the bronze panoply (arrow_energy_k, adopted): hoplite missile pro... | A | sound | Derived, replacing unsourced 0.8/0.75. |  |
| baea041 | Waterloo P2: Hougoumont's garden east wall, the buildings' west wall, the Great Orchard's ... | B | sound | Sourced terrain/DEM. Map orientations marked [U]. |  |
| **9118f23** | fug_interval_k engine code (adopted, default 1) that bb2ebed's patch application dropped: ... | A | n/a (restore) | Code a patch apply dropped. |  |
| **3dac841** | Austerlitz P6/P7: Vandamme holds the Stare Vinohrady once the 4th Column is 30% routed (St... | B/D | suspect | Vandamme holds "once the 4th Column is 30% routed". The threshold is not in Stutterheim p. 107 [U]. Rapp is keyed on "one battalion of six broken", a reading of Rapp's memoir. |  |
| **c2ad4f6** | Adopt chief_shield_k (by the state of the press), chief_post_k and chief_rumour_k (with co... | A + B | sound | chief_shield_k s = 0.23 derived from a formula, not fitted. Leader mechanisms now total ~12 switches. |  |
| 947b000 | Adopt bend_k and press_wall_k: line bends, no march onto friends in the press | A | sound | Adoption of a gated switch (message-level check). |  |
| fbd58f8 | Thermopylae: shield side for missiles into the flank (shield_hand_k, Thuc. 5.71.1 [V]: the... | A | sound | General engine change (message-level check). |  |
| **c7feaf5** | axis_keep_k (switch, default 0, not adopted): formed close-order foot drops its charge and... | A | remove | Not adopted; the message names the root as the militia fire-and-retire (nobay_k 2), left open. |  |
| **e517c02** | Adopt horse_doctrine_k (Waterloo P7/P4): a command doctrine's infantry 'fire' style no lon... | A | sound | Doctrine scope bug fix (an infantry style was applied to horse). |  |
| **60bb85a** | Adopt standard_k (Pydna P3): a charge made under an order with standard_thrown (the standa... | C | should be generalised | standard_thrown forces p_falter = 0 and will = 1: the order dictates the outcome of the nerve test. It should raise motivation/will through the existing unwilling_k/driven_k path. Score unchanged; only Pydna uses it. |  |
| 84f2b7e | Leader hazard, the rumour of the chief's death, the rally re-tested (all at 0): chief_shie... | A | parked | A switch landed off; see the dead-switch list. |  |
| **4e38d34** | Adopt retire_face_k with nobay_k 2: a formed body retiring under orders while an enemy's p... | A | sound | Blocked-movement family. |  |
| **02e26e7** | helpless_k code: 9abcf47 committed only its report section (the 3-way apply skipped morale... | A | n/a (restore) | Code a 3-way apply dropped. |  |
| d2054e7 | Austerlitz P2: Friant's three brigades arrive one hour later (lead at the map edge 08:10, ... | B | sound | Scenario data with cited sources (message-level check). |  |
| **8998a9b** | Adopt line_threat_k: an enemy behind a body but before its army's front (away from the sid... | A | sound | Flank vs rear by the line of retreat. |  |
| d179b0e | Waterloo P9 Plancenoit: Hiller's 16th and Ryssel's 14th Brigades go round Lobau's right on... | B | sound | Scenario data with cited sources (message-level check). |  |
| **ff1e25c** | Adopt blow_fatigue_k: fatigue takes at most 5% of a man's killing power (1 - 0.05 x fatigu... | A | suspect | blow_fatigue_k: "at most 5%" replaces 0.6; source of 0.05 not in the message. |  |
| 178209e | Gaugamela P4 source pass: the screen before Darius (elephants and 50 chariots before the r... | A | sound | General engine change (message-level check). |  |
| **40bdab3** | Restore Waterloo P2/P4 (ebbaca4) that a34abf0 reverted by mistake: the last_stand patch wa... | B | n/a (restore) | Restores ebbaca4 lost by a34abf0's stale patch. |  |
| **a34abf0** | last_stand_k (switch, default 0): a command whose doctrine sets last_stand has resolved to... | C (data) | parked (correct) | A doctrine field set only by Thermopylae. Not adopted because the Spartans survive; the masked mechanism (exhaustion, broken weapons) is named. Good practice. It also accidentally reverted Waterloo work (fixed in 40bdab3). |  |
| **ebbaca4** | Waterloo P2/P4: Hougoumont to Siborne's plan and garrison, walls held by the footprint (ad... | A + B | sound | Hougoumont to plan; edge_ground_k is general. |  |
| **af83986** | Thermopylae: Hydarnes' column reaches the Greek rear. Root cause: the attack was keyed on ... | B/D | suspect | Trigger re-keyed (zone_held -> reached 0.5) and a via added. Both are sourced in kind, but "0.5" is not in Hdt. 7.225.1. The 09:00 departure stays [D] while a sourced ~06:45 was later rejected on score (b070084). +2.85. | Thermopylae's compressed time frame |
| **0df96fd** | Adopt plate_blow_k: hand blows against a man in plate harness (unit plate_mm) defeat it wi... | A | sound | Energy law for plate. |  |
| **b3c4142** | Adopt halt_feed_k (the halt's slow-store recovery at the unfed rate for a body with an ene... | A | sound | Sourced physiology (Burke et al. 2017); chief_rally_k left at 0. |  |
| **863e298** | Restore 36b67cd (router_pass_k, breach_coh_k) and the docs that dc800a4 reverted by mistak... | A | n/a (restore) | Restores 36b67cd. |  |
| **dc800a4** | Hydaspes P4: the beaten Indian left horse makes for its own elephants (command refuge at t... | A + B | n/a | Its stale patch reverted 36b67cd (restored in 863e298). |  |
| 36b67cd | Adopt router_pass_k and breach_coh_k: fugitives inside a formed friend put out of order th... | A | sound | Adoption of a gated switch (message-level check). |  |
| **547cc8f** | Adopt screen_k: a body hidden behind its own side's bodies is not seen, and a body that co... | A | sound | screen_k: "60 m" surprise distance [U]. |  |
| bfff2ee | Remove the English longbowman's bonus_vs {"exhausted": 1.8}: dead data (tag_bonus matches ... | A | sound | General engine change (message-level check). |  |
| **e0d51c6** | Leuctra P4 traced (docs + off switch): the 50-deep column out-shoves the 12-deep Spartiate... | A | parked | pin_behind_k is sourced (Polybius 18.30.4) and lowered Leuctra, which is reported as a masked mechanism. That is correct practice. | Leuctra: shove depth law (depth_phys_k) |
| **2828fd5** | Pydna phalanx advance on the sources' cause: new latched scenario condition fought {comman... | A + B | sound | A new latched condition (fought) that matches the source's trigger. General. |  |
| 7a78a84 | Gaugamela P4: the order to engage the Persian horse riding round the right goes to Menidas... | B | sound | Scenario data with cited sources (message-level check). |  |
| **88d704b** | Adopt no_pursue_k: an order with "pursue": false binds as the 'never' pursuit doctrine (on... | A | sound | Order semantics. |  |
| **396cad3** | Adopt dry_et_k: the ground dries by evaporation from the soil surface at the FAO-56 rate (... | A | sound | FAO-56 drying: a sourced physical model. |  |
| **b7b5155** | Cannae P3 trigger: enemy_near takes an arm filter (kind: foot, horse, chariot, elephant, a... | A + B | sound | An arm filter on enemy_near is general (schema). The Cannae trigger now follows Polybius' condition. The message records that the wheel still comes early from geometry. |  |
| **1efc607** | Agincourt phase-by-phase pass; P8 the English hold the field: once the main battle is half... | B | sound | Reuses an existing sourced trigger (Monstrelet). |  |
| **b686ce8** | Adopt nobay_k: foot whose firearms carry no bayonet (tag no_bayonet: militia, frontier rif... | A | sound | Tag-driven (no_bayonet). |  |
| **8bf1192** | Adopt nerve_once_k: one contest of nerve per charge run; a body already Charging that pass... | A | sound | One of the *_once_k latches. |  |
| **045b533** | Adopt screen_pass_k: formed light troops before their own line fall back through it when i... | A | sound | Passage of lines (see interpenetration family). |  |
| **9c0deca** | Adopt push_order_k: foot losing the shove loses its order through its compression (packed)... | A | sound | Removes a flat push_coh double count. |  |
| **6a94009** | Pharsalus: the routed horse makes for the hills (command refuge). It rallied on the field ... | A + B | sound | Command refuge is a general field (also Hydaspes and Marathon). |  |
| **4c36dd1** | Waterloo phase pass, P2 Hougoumont: library terrain high_wall (impassable to formed bodies... | A + B | sound | high_wall is library terrain (general). |  |
| 402b61d | Cynoscephalae deployment geometry: the Macedonian centre and the mercenaries. The head of ... | B | sound | Scenario data with cited sources (message-level check). |  |
| **e03814a** | Thermopylae circumstances as sourced inputs; adopt driven_k: the three assault divisions m... | A + B | sound | driven_k reads motivation < 0 from a sourced input (the whips, Hdt. 7.223.3). General. |  |
| **746cd04** | Austerlitz phase-by-phase and circumstances: valley fog 150 m to 09:00, clear by 09:30 (St... | B | sound | Fog times sourced [V]. |  |
| 1d3d704 | Cynoscephalae Aetolian foot 7,000 -> 6,000: Livy 33.3.9 Latin 'Phaenea duce sex milia pedi... | B | sound | Scenario data with cited sources (message-level check). |  |
| **0c37253** | Hydaspes phase-by-phase history match: the Indian foot holds its ground behind the elephan... | B | sound | Sourced (Arrian 5.15.6). |  |
| **efe031d** | Waterloo circumstances as sourced inputs: French rest 0.4-0.5 -> 0.3 (Houssaye bk II ch. V... | B | sound | Circumstances sourced. |  |
| eecdf21 | Pharsalus circumstances as sourced inputs: Pompey's horse experience 0.35 -> 0.06 (Plut. P... | B | sound | Scenario data with cited sources (message-level check). |  |
| 9e98861 | Cowpens circumstances as sourced inputs: the British infantry formed with packs off (Tarle... | B | sound | Scenario data with cited sources (message-level check). |  |
| **86a506b** | Adopt breach_once_k: the morale shock of a line broken through is taken once per breach (r... | A | sound | Once per breach. One of the *_once_k family. | Latch semantics for one-shot shocks |
| c7f699c | Cynoscephalae circumstances as sourced inputs: no fog in the battle (Polybius 18.22.2 'the... | B | sound | Scenario data with cited sources (message-level check). |  |
| d19465c | Adopt wall_walk_k: horse whose horses refuse a standing wall of foot may come on at a walk... | A | sound | Adoption of a gated switch (message-level check). |  |
| eba7846 | Negative motivations checked against the sources: Zama Ligurians and Celts -0.2 -> 0.05, B... | B | sound | Scenario data with cited sources (message-level check). |  |
| **29a5fb7** | Adopt eleph_amok_k: a rampaging elephant body disorders only the files its beasts run thro... | A | sound | Replaces a flat unsourced 0.03/s with a lane-share law. |  |
| 6f430aa | Adopt unwilling_k: men without the will to close do not press an attack home on a steady e... | A | sound | Adoption of a gated switch (message-level check). |  |
| 3a85e44 | Cannae circumstances as sourced inputs: adopt dust_k (dust blown into a body's face takes ... | A | sound | General engine change (message-level check). |  |
| 0698b41 | Zama circumstances as sourced inputs: Carthaginian rest 0.7-0.8 -> 0.3 (Polybius 15.6.2 'r... | B | sound | Scenario data with cited sources (message-level check). |  |
| 0ed4008 | Hastings circumstances as sourced inputs: the crest ends at the English line's ends and th... | B | sound | Scenario data with cited sources (message-level check). |  |
| db803b3 | Hydaspes circumstances as sourced inputs: Porus' battle ground is firm sand, not plough (A... | A | sound | General engine change (message-level check). |  |
| 533f3b2 | Leuctra circumstances as sourced inputs: Theban column quality 0.75 -> 0.852, the Lacedaem... | B | sound | Scenario data with cited sources (message-level check). |  |
| **2f6931d** | Adopt ground_rest_k: the Indian bow, drawn set on the ground, shoots at its rate x (1 - gr... | A | sound / narrow | ground_rest_k: the bow "drawn set on the ground" is a weapon data property (general in form, Indian bow only). |  |
| **b923a46** | Adopt first_break_k: when both armies have broken, the one that broke first is beaten (it ... | D | suspect | Outcome (victor) rule changed because of one Hydaspes seed; A/B at 4 seeds, Hydaspes only. "Broke first loses" is reasonable, but it is a grading change made on one case. | The victor should be read from who holds the field at the end (zones), which it overrides |
| **118189c** | Adopt routed_k 3: a script `routed` condition is an event, met once the command's peak bea... | A | sound | Script condition semantics (event vs state). A general change, but routed_k now has modes 2 and 3, and the scenario conditions' meaning depends on a tuning number. |  |
| **96ea9ce** | x | A | suspect (process) | Commit message is just "x": no claim, no evidence. |  |
| **0b90160** | Adopt the sourced melee rate (melee_mult 1.95, steel_k 0.05, standoff_k 1; melee_rate_repo... | A | sound | Adopts the sourced melee rate with its blockers fixed. |  |
| 67c0685 | Label a body with a waypoint ahead Moving, not Idle (Wavering, relief station, no-target a... | A | sound | General engine change (message-level check). |  |
| **b55b002** | Formed melee lethality root cause (melee_rate_report.md): melee_mult 0.1 was matched to me... | A | sound | melee_mult re-derived as a unit conversion with its anchors (principle 2). |  |
| **3d509ef** | Adopt eleph_open_k (a broken or maddened elephant bolts away from the pain onto open groun... | A | sound / parked | eleph_open_k sourced; wing_pursuit_k and recall_rear_k parked at 0. |  |
| **286f39f** | Adopt occ_k (an elephant or chariot body holds only the ground its beasts stand on, 3 x 6 ... | A | sound | occ_k elephant/chariot occupancy. |  |
| **1ae33f3** | Adopt the rout-attrition set: line_keep_k (a block in a held line keeps its front when the... | A | sound | Rout-attrition set. |  |
| **180a410** | Adopt fug_solid_k 2 (fugitive crowds and formed enemy bodies are solid to each other for e... | A | sound | fug_solid_k 2 (interpenetration family). |  |
| 65dd5d6 | Adopt the leader set (leader_risk_k 1.4, leader_stay_k 1, leader_kill_k 1) and leader_ride... | A | sound | Adoption of a gated switch (message-level check). |  |
| c7830c9 | Adopt ground_dress_k (a body at rest re-dresses only to its ground's order, Polybius 18.31... | A | sound | Adoption of a gated switch (message-level check). |  |
| adf0b04 | Adopt path_k (least-time routes round impassable ground, Hdt 7.216): local A/B +2.1 at 8 s... | A | parked | A switch landed off; see the dead-switch list. |  |
| 5c3f8c5 | Adopt cv_evade_k, cv_halt_k and cav_decide_k (cavalry decision): a mounted skirmisher evad... | A | sound | Adoption of a gated switch (message-level check). |  |
| ba82759 | Adopt pedem_k (formed foot held off by a pike hedge steps back from the points at its walk... | A | parked | A switch landed off; see the dead-switch list. |  |
| 76d5f37 | Adopt relief_line_k, falter_once_k, retreat_off_k (JB bug fixes): local A/B -4.7 at 8 seed... | A | parked | A switch landed off; see the dead-switch list. |  |
| 855a8c7 | Holes and drift: close_k closes gaps of bodies that left the field (close_fix_k 1: the gon... | A | parked | A switch landed off; see the dead-switch list. |  |
| 61ac1f4 | Adopt evade_once_k and first_volley_k (casualty bug fixes): local A/B +4.8 at 8 seeds (neu... | A | parked | A switch landed off; see the dead-switch list. |  |
| 9593471 | Adopt eleph_horse_k (horses draw off from elephants, Arrian 5.10-11): local A/B +1.2 at 8 ... | A | parked | A switch landed off; see the dead-switch list. |  |
| 474cc8b | Adopt the command set (retreat_imm 2, cascade_k, succ_k, plan_transit, rally_k, contag_gap... | A | sound | Adoption of a gated switch (message-level check). |  |
| 9b097ed | Movement batch 2: friends never deadlock (resolve_friend_overlaps every tick, relief tail ... | A | parked | A switch landed off; see the dead-switch list. |  |
| a500f7b | Command round 2: the pursuers come back (recall_k: army pursuit limited while the enemy st... | A | sound | General engine change (message-level check). |  |
| 3ba0968 | Horse and elephant combat: push_files_k adopted (the push of a pike or hoplite front count... | A | parked | A switch landed off; see the dead-switch list. |  |
| c8aa2ce | charge_screen_k revised (default 0): a body screened by its own men from the body it would... | A | parked | A switch landed off; see the dead-switch list. |  |
| **50c3dfe** | Tuning cleanup: delete never-read switches melee_fatigue, f_recover, misread (constants_au... | A | sound | Deletes never-read switches. This is the cleanup to repeat. |  |
| **a348000** | Facing: physical-aspect facing measure no longer counts bodies in hand contact or screened... | A | remove (dead parts) | cof_k and charge_screen_k at 0. |  |
| **b1f481e** | Restore 01953f7 (scenario triggers) that 90043c1 reverted by mistake: the phalanx patch wa... | A + B | n/a (restore) | Restores 01953f7. |  |
| **90043c1** | Phalanx battles: gaps in the pike hedge (pike_gap_k, adopted: a long-weapon front whose fi... | A + B | n/a | Its stale patch reverted 01953f7. |  |
| **01953f7** | Scenario triggers: routed_k 2 (a broken body counts while cut down in flight: Hydaspes son... | A + B | suspect | Changes many trigger semantics (routed_k 2, sourced_k, near_gap) and "every enemy_near threshold re-derived for the gap measure". This mass re-keying of trigger thresholds needs per-trigger source checks. |  |
| 58766c1 | Pursuit: off-map stream pursuit (offmap_pool_k, adopted: pursuers ride down the whole off-... | A | parked | A switch landed off; see the dead-switch list. |  |
| 1f21228 | Adopt the sourced army-break rule (army_rule, reserve_cmd_k, army_commit_k): an army break... | A | sound | Adoption of a gated switch (message-level check). |  |
| 20ae749 | Command and morale fixes behind switches (all default 0 until the movement stall is fixed)... | A | parked | A switch landed off; see the dead-switch list. |  |
| 3ee89e1 | Melee fatigue: the fighting men's own physiology (melee_burst_k, adopted): burst work abov... | A | sound | General engine change (message-level check). |  |
| 43355d1 | Data: smoothbore musket muzzle velocity 420 m/s for both muskets (linear musket_1750 was 3... | A | sound | General engine change (message-level check). |  |
| 99e2ddb | Geometry: t=0 overlaps 0 in Waterloo, Hastings, Gaugamela, Thermopylae, Leuctra, Hydaspes,... | B | sound | Scenario data with cited sources (message-level check). |  |
| e6e223e | Geometry: Roman file 1.8 m (Polybius 18.30.6-9: 3 ft a man plus 3 ft to the next, one Roma... | A | sound | General engine change (message-level check). |  |
| 098ce56 | Geometry: hollow square side men*file_w/(4n) + n*rank_d (was + 2n*rank_d, area +38%), swit... | A | sound | General engine change (message-level check). |  |
| 42b014e | Geometry: a scenario's ranks survive a formation change (Element::spawn_ranks, restored on... | A | sound | General engine change (message-level check). |  |
| 16ac584 | Tactics bug fixes (code; the report landed alone in 36f018b): adopt los_pick_k, pursuit_ga... | A | parked | A switch landed off; see the dead-switch list. |  |
| **2f40035** | Compensation inventory and replacements behind switches: army_commit_k (army rule counts a... | A + B | suspect | sourced_k: 48 script triggers "re-derived from the sources" in one commit; army_break_k diagnostic. Needs a per-trigger audit. |  |
| cfec13b | Physical plausibility: one displacement path (World::displace: pace cap, stop at contact),... | A | sound | General engine change (message-level check). |  |
| **292a7a2** | SCORE FIXES (scoring bug hunt): typos fail to load, first contact per tick, smooth disposi... | D | sound | A scoring bug hunt that lowered the suite (73.3 -> 69.8). A grading change against score. |  |
| **5393111** | Casualty asymmetry: safety_k stand-off (Sabin's safety distance), BSIM_DEBUG_CAS trace; bu... | A | remove (dead parts) | safety_k, fire_ranks_k and offmap_pursuit_k at 0. |  |
| **9d71a19** | Tuning: malformed BSIM_TUNE or an unknown switch name is a hard error (a typo used to run ... | A | sound | Unknown switch names are a hard error. |  |
| b7bc354 | Scoring: physical aspect (weight 2) from the run: hard invariants with zero tolerance (fri... | A | sound | General engine change (message-level check). |  |
| **a01b023** | Scoring: contact aspect (engagement keyframes: who fought whom and when, weight 3), per-ti... | D | sound | A new scoring aspect that lowered the suite (78.6 -> 76.0). |  |
| **212a429** | JB bundle fixes behind switches (not adopted: suite -35 at 16 seeds) | A | remove (dead parts) | support_push_k at 0. |  |
| 32be81f | Engine realism round 3: adopt front_k, close_k (slot-march bug fixed), flee_off_k + army_p... | A | sound | General engine change (message-level check). |  |
| ceb721f | Austerlitz re-map on the real ground: OSM/Nominatim places, SRTM relief, Murat facing the ... | B | sound | Sourced terrain/DEM. Map orientations marked [U]. |  |
| f39bab0 | Deterministic math: route every sim transcendental through libm (crate::fmath) so the CLI ... | A | sound | General engine change (message-level check). |  |
| e0bf152 | Adopt eleph_flank (elephant crew no longer counted as the body's men in flank weight; Cyno... | A | sound | Adoption of a gated switch (message-level check). |  |
| beae0d6 | Combat realism switches (default off): cav_strike (riders strike at a hedge their horses r... | A | parked | A switch landed off; see the dead-switch list. |  |
| 1edd723 | Adopt form_ground_k (formation change slowed on broken ground; A/B +0.7 at 4 seeds) | A | sound | Adoption of a gated switch (message-level check). |  |
| cc05eb5 | Adopt plan_waits 2 (a commander waits while his subordinates' planned orders are still to ... | A | parked | A switch landed off; see the dead-switch list. |  |
| **216b32f** | Engine realism: front_k (stand on the order's front; real-threat layer; horse a threat onl... | A | remove (dead parts) | pursuit_anchor_k at 0. |  |
| 6daea1b | Waterloo realism review: I Corps rallies division by division on its own ground (the corps... | B | sound | Scenario data with cited sources (message-level check). |  |
| 3712f63 | Austerlitz realism review: Soult's, Bernadotte's and the Guard's bodies face east toward t... | B | sound | Scenario data with cited sources (message-level check). |  |
| a42a1ce | Cowpens realism review: Pickens's militia retire round the American left as Morgan planned... | B | sound | Scenario data with cited sources (message-level check). |  |
| 5990009 | Cynoscephalae realism review: tribune's 20 maniples take a small circuit onto the phalanx'... | B | sound | Scenario data with cited sources (message-level check). |  |
| **7699a6d** | Pharsalus realism review: first grading file and 20 disposition keyframes from Caesar BC 3... | D | sound | Grading introduced from Caesar (verified). |  |
| 54553db | Pydna realism review: Chalkaspides on the Macedonian right and Leukaspides in the middle (... | B | sound | Scenario data with cited sources (message-level check). |  |
| d38041b | Zama realism review: the army of Italy holds its ground (Polybius 15.12.7, 15.13.9-10; was... | B | sound | Scenario data with cited sources (message-level check). |  |
| 4265176 | Cannae realism review: Carthaginian line re-centred on the Roman one with Hasdrubal on the... | B | sound | Scenario data with cited sources (message-level check). |  |
| c1b6ebd | Hydaspes realism review: Indian infantry 40 m behind the elephants, not 160 (Arrian 5.15.6... | B | sound | Scenario data with cited sources (message-level check). |  |
| 42d9cd8 | Gaugamela realism review: the oblique goes right (targets had moved the army 190-280 m lef... | B | sound | Scenario data with cited sources (message-level check). |  |
| b9d954d | Leuctra realism review: 12 disposition keyframes from Xenophon Hell. 6.4.8-15 and Diodorus... | B | sound | Scenario data with cited sources (message-level check). |  |
| a89005a | Thermopylae realism review: 13 disposition keyframes from Herodotus 7.176-233 (verified) a... | B | sound | Scenario data with cited sources (message-level check). |  |
| b0c460b | Marathon realism review: disposition keyframes from Herodotus 6.111-117 (verified); the ru... | B | sound | Scenario data with cited sources (message-level check). |  |
| 7c0064c | Agincourt realism review: 15 disposition keyframes (Monstrelet verified; Gesta, Curry, Rog... | B | sound | Scenario data with cited sources (message-level check). |  |
| c8bd846 | Hastings realism review: 30 disposition keyframes from William of Poitiers (verified), the... | B | sound | Scenario data with cited sources (message-level check). |  |
| f71344b | Fidelity: disposition keyframes (centre, facing, frontage, depth, facing spread per comman... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 6626b64 | Adopt non-interpenetration (line_room_k=2, press_k=1): formed friends no longer walk, pivo... | A | sound | Adoption of a gated switch (message-level check). |  |
| f1b64c5 | Interpenetration: line_room_k 2 (give way at rest and on the move, oblique step round frie... | A | parked | A switch landed off; see the dead-switch list. |  |
| fd6ae1f | Adopt arrive_inside_k (off-map arrival bug) and deploy_k (situational deploy to line/colum... | A | sound | Adoption of a gated switch (message-level check). |  |
| **4a53415** | Deployment realism: arrive-inside fix for off-map spawns, situational deploy to line/colum... | A | remove (dead parts) | face_k and slot_width_k at 0. |  |
| **50fe501** | Perf: cache element OBBs, trig-free early-outs, packed perceive snapshots, serial fire pha... | A | sound | Perf. |  |
| 028258a | Compression killing: press_k (packing from undriveable ground, flank blows while held, pre... | A | parked | A switch landed off; see the dead-switch list. |  |
| **89b3ae1** | Adopt relief_k=1 (Pydna 78.9 -> 87.1 at 24 seeds, consistent at every stage; only quincunx... | A | suspect | Adopted on Pydna alone (78.9 -> 87.1); only quincunx lines affected. |  |
| 035616d | Line relief: doctrine-driven relief through the intervals (Livy 8.8, Polybius, Caesar), tr... | A | parked | A switch landed off; see the dead-switch list. |  |
| 0f62236 | Fix cover merge: single debug-env list | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **e3d979a** | Missile cover: fire_cover (overhead shields by shield size/spacing/descent), fire_canopy (... | A | remove or re-gate | fire_cover, fire_canopy and fire_sil all "need fire_geo", which is 0: dead while their parent is off. |  |
| **e9bdbb5** | Morale mechanisms: reserve_shock, fire_harm, fat_target, army_rule (break over committed t... | A | remove (dead parts) | reserve_shock, fire_harm, news_vis and victor_holds at 0. |  |
| **4e6a906** | Line engagement: line_face_k (square to the enemy face across own frontage), line_charge_k... | A | remove (dead parts) | line_face_k and line_charge_k at 0. |  |
| **ae69751** | Fire geometry: fire_geo (hit chance from presented area, enfilade, beaten zone; dispersion... | A | re-gate | fire_geo is the parent of five dead switches and is used half-on by own_melee_k. |  |
| 7e3465c | Leader risk: single-counted hazard from the leader's own post (front-rank melee / fire / r... | A | parked | A switch landed off; see the dead-switch list. |  |
| **f9d2957** | F1 melee/pursuit: armour-dependent kill share, melee_mult from Zama anchor, per-class blow... | A | remove (dead parts) | Nine switches left at 0 (melee_kill_k, push_coh_k, melee_class_k, flight_physio_k, pursuit_*, impact_once_k, push_once_k). |  |
| d4e8cb7 | Adopt router_mor_k=0: routers passing through friends no longer duplicate contagion (neutr... | A | sound | Adoption of a gated switch (message-level check). |  |
| **fcdf32c** | Morale audit fixes: mor_relax (gap-closing recovery), army_news (one-time distance-scaled ... | A | remove (dead parts) | mor_relax, army_news, router_mor_k and flank_union at 0. army_news has 19 read sites while off. |  |
| **b36024a** | Repeated-charge loop (refuse_mem/refuse_cost/refuse_max) and missile masking (mask_missile... | A | remove (dead parts) | mask_missile and refuse_* at 0. |  |
| a5476e1 | Adopt jav_horse (sourced javelin-skirmish behaviour; suite +0.1, only Numidian units affec... | A | sound | Adoption of a gated switch (message-level check). |  |
| cb7467e | Cannae: jav_horse (javelin light horse skirmish, Polyb. 3.116) and collapse_trap_min switc... | A | parked | A switch landed off; see the dead-switch list. |  |
| **6e72060** | Contact geometry: contact_face_k (true face overlap, shared frontage, pursuit sharing) and... | A | remove (dead parts) | contact_face_k and flank_once_k at 0 (flank_once_k has 14 read sites). |  |
| f34c534 | Fix morale-audit merge: resolve tuning.rs conflict markers | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **bd52867** | Morale/command compensation audit (16 findings) + mor_cap_fix switch (off) | A | remove | mor_cap_fix at 0: a "fix" never adopted. |  |
| **b065ec0** | Combat/movement compensation audit (12 findings) + refuse_fire_fix switch (off) | A | remove | refuse_fire_fix at 0. |  |
| af35356 | Fix Hastings merge: duplicate debug list and stale shadowing horse-archer lets | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **9d94b85** | Hastings: hold_line_k, cav_era_k, bow_empty_k, leader_one_el switches + charge/leader debu... | A | remove | hold_line_k, bow_empty_k and leader_one_el at 0. |  |
| **9371813** | Adopt horse-archer set C (training +1.7 at 24 seeds; held-out mean +7.2, Carrhae 50 -> 85) | D | should be re-gated | Adopted on held-out scores ("held-out mean +7.2, Carrhae 50 -> 85"). That breaks principle 8: Carrhae is no longer held out. |  |
| e156e6e | Horse archers: ha_bow_only, ha_band, ltc_pivot switches; snap records fire target and ammo... | A | parked | A switch landed off; see the dead-switch list. |  |
| **a9905cf** | Melee lethality under pressure: leth_k/leth_cap/leth_free/... switches (default off; F alo... | A | remove (dead parts) | The leth_* family. leth_k, leth_dis_mode and leth_lead_k stay at 0 while leth_cap 20 and leth_free 1 are on: a cap on a term that is off. |  |
| **53f5228** | Adopt chief_leaves (Pharsalus 56.7 -> 89-95, all other battles unchanged) | C | suspect | The largest single-battle jump from a single-scenario flag (Pharsalus +33-38). |  |
| **2989268** | Pharsalus: chief_leaves switch (a leave_field order marked with_chief takes the commander ... | C | suspect | An order flag (with_chief) used only by Pharsalus. Adopted at 53f5228 with Pharsalus 56.7 -> 89-95. | Leader exit is a general event (the chief's token moving off the map); it needs no special order flag |
| **59ba0ca** | Leuctra 2: order_stick (sticky ordered targets) and collapse_k (killing at a trapped colla... | A | remove | order_stick and collapse_k at 0. |  |
| **938d577** | Adopt loose_max_w 250 (real battles +0.4 at 24 seeds; held-out Adrianople +15) | D | should be re-gated | Adopted on a held-out score ("held-out Adrianople +15"). loose_max_w 250 is [U]. | Frontage of loose bodies should follow from men and file width, not a cap |
| 465b21d | loose_turn_clear=2: mounted loose bodies only | A | sound | General engine change (message-level check). |  |
| **637a768** | Adopt Hydaspes elephant/elite-rout switches (Hydaspes +6.7, 8 others +1.0 at 24 paired see... | A | suspect | Adopted as a Hydaspes bundle (+6.7). cav_shun_eleph 100 m [U] overlaps eleph_horse_k and horse_fear_k. | Horse fear of elephants: one mechanism |
| **6069557** | Hydaspes: horse_fear_k, elite_demor_cap/elite_cap_mode, rampage_away, cav_shun_eleph switc... | A | suspect | elite_demor_cap 0.3 and "8 x share" are [U]. elite_cap_mode then limits the cap to mounted bodies: a switch on a cap. | Demoralisation by the share of the elite lost, for all arms (it already says so); drop the mode |
| fcd7613 | Adopt mask_exact + traj_k (real battles +1.4, micro guns_over_crest 54->100) | A | sound | Adoption of a gated switch (message-level check). |  |
| b2cbd98 | Push law: depth_k/depth_n0 depth law, ground-given morale/cohesion coupling (switches defa... | A | parked | A switch landed off; see the dead-switch list. |  |
| e171971 | Carrhae forensic: loose_turn_clear, swarm_front_m, ha_evade_cav, ha_disengage, feint_shoot... | A | parked | A switch landed off; see the dead-switch list. |  |
| **4d196eb** | Gunpowder realism pass: early_modern + linear libraries, exact fire masking, per-weapon tr... | A | merge | eff_range_k (0) duplicated by art_husband's half_hit_range; rev_slope_k (0) duplicated by graze_k; prone_k (0). |  |
| **2ea2b68** | loose_max_w switch (default off): an open-order body deepens instead of stretching past th... | A | suspect (process) | Designed from a held-out run (run 8, Bannockburn -8.9). |  |
| 477564e | los_perceive memory: an enemy last seen within los_memory_s (600 s, provisional) that has ... | A | sound | General engine change (message-level check). |  |
| d064c9e | los_perceive switch (default off): enemies beyond 60 m with no terrain line of sight (cres... | A | parked | A switch landed off; see the dead-switch list. |  |
| 11b435a | Front-leading commanders posted per the sources (LeaderSpec.with) instead of jumping to wh... | B | sound | Scenario data with cited sources (message-level check). |  |
| 572dd21 | Leuctra: Cleombrotus posted with the Spartiates (Xen. Hell. 6.4.13: he fought and fell wit... | B | sound | Scenario data with cited sources (message-level check). |  |
| cdf956c | Adopt flank_free=27 (an enemy fixed in contact, sitting between two of our fronts, facing ... | A | sound | Adoption of a gated switch (message-level check). |  |
| ee90467 | Horse archer deep dive switches (default off): ha_shot (shoot to any side incl. while reti... | A | parked | A switch landed off; see the dead-switch list. |  |
| ff9c777 | flank_free switch (bit flags, default off) from the flank-threat deep dive: an enemy is no... | A | parked | A switch landed off; see the dead-switch list. |  |
| **bb2180c** | ha_standoff switch (default off): horse archers against foot shoot from beyond its charge ... | A | suspect (process) | Designed from a held-out Carrhae failure. |  |
| **97e330d** | Stakes are a pre-battle order on the unit group (UnitGroupSpec.stakes), not a property of ... | A | sound | Moves stakes from the unit type to the order (a generalisation). Found in held-out, but it is a scope bug fix. |  |
| a0d54c1 | Adopt the Marathon deep-dive set C3: close_fire_m 15 (no bow/sling fire face to face; Hdt ... | A | sound | Adoption of a gated switch (message-level check). |  |
| dc15d98 | Agincourt deep dive: stakes protect the holder (barrier_k, ON: no push or step-back throug... | A | parked | A switch landed off; see the dead-switch list. |  |
| 3615f35 | Adopt flank_interval: an interval no wider than our own front is covered by the neighbour ... | A | sound | Adoption of a gated switch (message-level check). |  |
| 969982c | Marathon deep-dive switches (default off, bit-identical): close_fire_m (no bow/sling fire ... | A | parked | A switch landed off; see the dead-switch list. |  |
| 9366d0f | x_c leader rule: stays only with a body of his post that is still fighting (Polybius 18.26... | A | sound | General engine change (message-level check). |  |
| fa28bbd | LeaderSpec.with: a front-leading general's post under the battle plan (the sub-command he ... | A | sound | General engine change (message-level check). |  |
| 700e7bc | Checkpoints: Position can test the leader's post (leader: true; hist.leader_pos), a comman... | A | sound | General engine change (message-level check). |  |
| 7c91afb | Adopt support_lateral and attacker_era_k (24 runs, real battles: support behind our fronta... | A | sound | Adoption of a gated switch (message-level check). |  |
| c3634a9 | Switches flank_closing (flank threat needs an enemy closing on the flank, by relative moti... | A | parked | A switch landed off; see the dead-switch list. |  |
| 200e63f | plan_waits / leader_follows switches (default on) to A/B the bug-hunt-1 fixes | A | parked | A switch landed off; see the dead-switch list. |  |
| 897ffd7 | Switches for testing: attacker_era_k (pre-gunpowder heavy foot without missiles rarely fal... | A | parked | A switch landed off; see the dead-switch list. |  |
| **b07b875** | field_wounded_k switch: the beaten side's wounded in routed/broken bodies are counted dead... | A | remove or source | field_wounded_k: "no sourced fraction yet". Off. |  |
| 4eeab80 | foot_pursuit_k switch: pursuing foot runs at the fugitives' pace (default off, for testing... | A | parked | A switch landed off; see the dead-switch list. |  |
| **86e0fb7** | Bug-hunt 2 fixes behind switches (default off, bit-identical) for 24-run testing | A | remove | x_a, x_b, x_c, x_chief, x_evade, x_contact_cap and x_hold_anchor are bug-hunt experiments, all at 0. x_chief >= 2 parses the side's display name ("English (Harold)") to find a leader, a string hack. |  |
| fc85dd5 | Engine bug fixes from the Leuctra/Thermopylae/Cynoscephalae bug hunt | A | sound | General engine change (message-level check). |  |
| **f9a06dc** | Fog and darkness limit perception: an enemy beyond the visibility range (at either body's ... | A | sound | Fog and darkness limit perception: general and input-driven. |  |
| **1f99e92** | Named-target cavalry still turns to meet enemy horse riding at it within 250 m (held-out L... | A | suspect (process) | An engine change driven by a held-out (Leuthen) regression; the 250 m constant is [U]. |  |
| 578635d | Carried stakes: stake-carrying units (English longbowmen) plant a stake band before their ... | A | sound | General engine change (message-level check). |  |
| cbff1f1 | Fixes from the Agincourt/Gaugamela root-cause analysis: commander-in-chief found anywhere ... | A | sound | General engine change (message-level check). |  |
| da754e0 | Refuge: fugitives make for their camp/ships, rally only there, embark and get away (Marath... | A | sound | General engine change (message-level check). |  |
| e12242b | Tuning switches for the Marathon regression (neutral): push_share_k (frontage discounted t... | A | sound | General engine change (message-level check). |  |
| efd8027 | Re-facing: turning under fire costs order (Leuthen), and a body packed by friends on both ... | A | sound | General engine change (message-level check). |  |
| **bec8eac** | Revert depth bands to neutral default: the +10.4 was the bands' own micro test; real battl... | A | sound | Reverts a change whose gain was its own micro test: correct. |  |
| da25525 | Per-cell contacts: segments in frontal contact recorded each tick; re-facing pays its cohe... | A | sound | General engine change (message-level check). |  |
| **f4f3a1f** | Cells phase 2a: re-facing cells (up to four fronts) and lateral cell morale, merged off; d... | A | remove (dead parts) | seg_fear_k, seg_diffuse, seg_breach_shock and second_front_k all at 0. |  |
| 3c13ce6 | Perf: per-body friend list for flank-cover checks, centre-only grid query for morale surve... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 6bf6d3c | Perf: 5.5x on Waterloo, bit-identical results; phase + sampling profilers | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| **90ce76b** | Add BSIM_DEBUG_MOR morale-term trace; held-out run 4 results | A | sound | Diagnostic. |  |
| **bdb55ea** | Merge cells phase 1 (depth bands) with neutral defaults: bit-identical results; bands-on v... | A | suspect (process) | Adoption deferred to "held-out judgement". |  |
| ab44102 | Merge origin/main (fire-masking perf fix, pursuit and ground-given changes) into depth ban... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 09a84b0 | Perf: fire masking prefilters friends near the line of fire and skips samples outside a fr... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 44ae06f | Perf: cache each element's oriented box once per tick for perceive and fire masking (sin/c... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| bbababc | Perf: read BSIM_DEBUG_* env switches once (were read per pair in inner loops); identical r... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 579c158 | Sim: rear dissolution reaches the front and the army; charges met by the front band | A | sound | General engine change (message-level check). |  |
| **bfd4e90** | Sim: depth bands inside each close-order element (subunits phase 1) | A | remove (dead parts) | Depth bands; band_step_s and band_relief_s at 0. |  |
| e2b90c9 | Pursuit temptation uses veteran experience and the commander's obedience (both set in scen... | A | sound | General engine change (message-level check). |  |
| **697a2f2** | WIP: script-time audit edits in progress (scenario fallbacks per the owner's rule) | B | suspect (process) | "WIP" script-time edits to ten scenarios with no per-change sources in the message. |  |
| aa47ccb | Ground given emerges: total pressure per front, hold position moves when driven back, cohe... | A | sound | General engine change (message-level check). |  |
| **161b076** | Principle: outcomes emergent, not scripted; army_break logged as a knob to remove | A | sound | States the principle; army_break logged as a knob to remove. |  |
| **d98e9b8** | Research: Greek melee accounts; melee killed share 0.30 -> 0.11 (Caesar BC 1.46, Ilerda) | A | sound | Sourced kill share. |  |
| 2a4aac3 | Flat-trajectory fire (musketry, roundshot, canister) is masked by friendly bodies; fire-ma... | A | sound | General engine change (message-level check). |  |
| 046de98 | Bouts: no step back without room behind (formed friends pressing up close: the Agincourt c... | A | sound | General engine change (message-level check). |  |
| aec5739 | PROVISIONAL: infantry bouts end in a step back (Sabin JRS 2000); skirmishers no flank/rear... | A | sound | General engine change (message-level check). |  |
| 41b1bc5 | Cavalry repulsed by formed foot re-forms (~5 min) and resumes its order; contagion capped ... | A | sound | General engine change (message-level check). |  |
| **e6af7e8** | Cross-check batch 2: fix band/grade/time mismatches for Agincourt, Zama, Pydna, Waterloo | B | suspect (process) | Main-loop edits to heldout/*.json (Adrianople, Bannockburn, Rocroi). |  |
| **6439264** | Doctrine presets: sourced, reusable era/civilisation tactics in the libraries | B | suspect (process) | Touches heldout/ scenarios in the main loop. |  |
| d031617 | Apply Wikipedia cross-check fixes to band/description mismatches (Hastings, Gaugamela, Can... | B | sound | Scenario data with cited sources (message-level check). |  |
| **9a10bd0** | Fugitives cannot run through formed close-order friends (the press: Hdt 7.223, Ammianus 31... | A | sound | Fugitives blocked by close-order friends (sourced). Later partly duplicated by fug_solid_k and router_pass_k. |  |
| a73a6d0 | Gaugamela: Persian army faced away from the Macedonians (facing 0 -> 180) | B | sound | Scenario data with cited sources (message-level check). |  |
| **d2f7638** | Grading applied to Marathon, Gaugamela, Hydaspes, Cynoscephalae | D | sound | Grading introduced. |  |
| **5fc32a0** | Grading applied to Pydna, Zama, Leuctra, Waterloo (aims-weighted, positions, killed/captur... | D | sound | Grading introduced. |  |
| **d994618** | Per-battle grading (aims-weighted) with position and killed/captured checks for Thermopyla... | D | sound | Grading introduced. |  |
| **60ae3df** | Continuous scoring: closeness (2^-error) per checkpoint, aspect-weighted battle fidelity w... | D | sound | A scoring design change. |  |
| **4831d36** | Loss checkpoints count casualties (killed+wounded+captured), not escaped fugitives | D | sound | Loss checks count casualties, not fugitives (a definition fix). |  |
| 3a7b0fd | Thermopylae: Leonidas cannot disobey his own plan; fire debug per shooter (BSIM_DEBUG_FIRE... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 60d98eb | Flank fear no longer doubled when also engaged in front (unsourced; contradicted by Cannae... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 59cbc8a | Map edge is an exit for leaving/fleeing bodies; Thermopylae Hydarnes target inside the tri... | A | sound | General engine change (message-level check). |  |
| 2236403 | Holding bodies pursue only their own beaten foe; shared line_aspect for contact, charge ne... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| dc4ae39 | Line dressing: no oblique or wheel in line/press, rank dressing, front targets ahead only;... | A | sound | General engine change (message-level check). |  |
| ef9b7c8 | Sub-commands deploy Line on their share under a line parent; crush research notes | A | sound | General engine change (message-level check). |  |
| ed4e104 | Rear aspect only behind the rear rank; threat weighted by fighting order; Hydaspes scenari... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| dd66a3b | Effort-based speed; pre-contact nerve test skipped for bodies already in melee; depth push... | A | sound | General engine change (message-level check). |  |
| bdad584 | Physiology model (energy cost, endurance, heat balance) replaces per-pace fatigue constant... | A | sound | General engine change (message-level check). |  |
| 1c8a3ed | Leuctra (371 BC) scenario and conduct research; Theban/Sacred Band/perioikoi hoplite types... | A | sound | General engine change (message-level check). |  |
| ed0bc7d | Plumbing for a physiology model: endurance/heat/water state per element, limb-borne load a... | A | sound | General engine change (message-level check). |  |
| **343d229** | Being driven back by an intact pike hedge disorders far less than being crushed: the point... | A | suspect | Unsourced asymmetry in disorder (hedge vs crush); later superseded by the push_order_k family. |  |
| **93121e0** | Terrain disorder level derived from Polybius (phalanx on broken ground ~0.3 cohesion, line... | A | sound | Derived from Polybius. |  |
| 8629746 | Formations that cannot charge (pike phalanx, shield wall) close at a steady pace and fight... | A | sound | General engine change (message-level check). |  |
| **2855ec8** | March fatigue rates to the research model (~0.04/h normal, ~0.10/h quick; were ~6x too hig... | A | sound | Rates to the research model. |  |
| 84f5514 | Melee contacts share a body's front: total engaged share per tick capped at the whole fron... | A | sound | General engine change (message-level check). |  |
| 4f82b54 | Melee: being driven back is a direct morale drain (push fear was wrongly diluted as casual... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| dcabe0a | Attackers with nobody in reach resume the advance on the ordered objective (goal was left ... | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| 85359f6 | Surrender only when escape is impossible (way barred by a real body across the line of fli... | A | sound | General engine change (message-level check). |  |
| cd04d30 | Melee fatigue per engaged share; envelopment wrap uses x's files beyond y (formula was inv... | A | sound | General engine change (message-level check). |  |
| 2c78338 | Strongpoints: garrisons behind walls resist being shoved out, defend all round, are shield... | A | sound | General engine change (message-level check). |  |
| cc70f3b | Routers stop once safe and broken units re-form slowly; surrender needs a locally superior... | A | sound | General engine change (message-level check). |  |
| 835a7b6 | Contagion = distance-weighted fleeing fraction of visible friendly men (independent of ele... | A | sound | General engine change (message-level check). |  |
| 67b9c53 | Add Cannae (216 BC) and Zama (202 BC) scenarios: real geography, strengths, per-command or... | A | sound | General engine change (message-level check). |  |
| c3ad091 | Melee push acts on the engaged share of the front (multiple contacts no longer multiply wh... | A | sound | General engine change (message-level check). |  |
| e64cd39 | Add Cynoscephalae (197 BC) and Pydna (168 BC) legion-vs-phalanx scenarios | B | sound | Scenario data with cited sources (message-level check). |  |
| 892a830 | Micro test hoplites vs sparabara; Marathon: Persian front equal to the Greek front (Hdt 6.... | B | sound | Scenario data with cited sources (message-level check). |  |
| 64cb163 | Aspect judged at the touching point not body centre; fleeing contacts are no flank threat;... | A | sound | General engine change (message-level check). |  |
| 2685dde | Add Hydaspes scenario; refine Gaugamela orders | B | sound | Scenario data with cited sources (message-level check). |  |
| 60d36b8 | Pursuers return to their command's standing order (shared rejoin_order) | A | sound | General engine change (message-level check). |  |
| cecad8a | Breach = files' order disintegrating while driven in (cohesion), not mere bending of a pus... | A | sound | General engine change (message-level check). |  |
| ad04238 | Contagion scaled by routing men vs witness and distance; suppression scaled by harm; leade... | A | sound | General engine change (message-level check). |  |
| 3acf332 | Add Gaugamela scenario (331 BC) | B | sound | Scenario data with cited sources (message-level check). |  |
| 894fd8b | Add Hastings (1066) and Agincourt (1415) historical scenarios | B | sound | Scenario data with cited sources (message-level check). |  |
| 64cca4c | Marathon/Thermopylae: drilled pre-planned orders issued immediately (no random courier los... | B | sound | Scenario data with cited sources (message-level check). |  |
| b9bab75 | Thermopylae scenario (day 3): Leonidas' sortie, Hydarnes' flank column, dismissed allies, ... | B | sound | Scenario data with cited sources (message-level check). |  |
| 61015e6 | WIP scenario drafts (Cynoscephalae, Gaugamela, Hastings) in progress | B | sound | Scenario data with cited sources (message-level check). |  |
| 4577be3 | Cowpens OOB to sourced strengths (Babits): Americans ~1,930, 1/71st 334 | B | sound | Scenario data with cited sources (message-level check). |  |
| b1a0b51 | Running speed draws on a fatigue-depleted reserve; fleeing men overtaken by pursuers surre... | A | sound | General engine change (message-level check). |  |
| fa0682f | Marathon scenario: Athenian/Plataean advance and run vs 25,000 Persians, thinned centre, w... | B | sound | Scenario data with cited sources (message-level check). |  |
| 5ce275d | Army break weighs bodies by military value and the C-in-C's resolve (levies running is not... | A | sound | General engine change (message-level check). |  |
| c75549b | Fire control (word-of-command volleys degenerating into fire at will, era defaults, doctri... | A | sound | General engine change (message-level check). |  |
| b48096f | Cowpens: fix Virginia company flank labels; env-gated contact debug | A | sound | Infrastructure, diagnostics or restore; no behaviour change claimed. |  |
| ee64f17 | Company officer/NCO cadre: disproportionate officer losses (marksmen target them), degradi... | A | sound | General engine change (message-level check). |  |
| 871678c | Surrender as a decision of trapped, spent men (blocked retreat, enemy horse at hand, exhau... | A | sound | General engine change (message-level check). |  |
| d62f126 | Rallied units rejoin their command's standing order instead of idling in Hold | A | sound | General engine change (message-level check). |  |
| 08ad885 | Hold-fire order lifts once the halted enemy's fire is costing men; flank threat requires a... | A | sound | General engine change (message-level check). |  |
| 045c860 | Data audit + per-battle conduct research; physical fixes: ordinary step 0.95 m/s and quick... | A | sound | General engine change (message-level check). |  |
| b6b247c | Root-cause fixes: lines advance along their axis instead of converging on nearest enemy; t... | A | sound | General engine change (message-level check). |  |
| 97e3a04 | Calibration pass: morale drain, rally timing, fire discipline, nerve-contest infantry char... | A | sound | General engine change (message-level check). |  |
| c1edbc3 | Soldier-dot particle layer, envelopment wrap, WASM bridge, PixiJS viewer (LOD, dots w/ wea... | A | sound | General engine change (message-level check). |  |
| 71cf3b0 | Core engine: command & leaders, tactics AI, fire/charge/melee combat, morale & rout, movem... | A | sound | General engine change (message-level check). |  |
| d0edee6 | Add era libraries, terrain, scenario schema, tuning; more battle research (Marathon, Hydas... | A | sound | General engine change (message-level check). |  |
| beb9d77 | Add historical and mechanics research docs, workspace skeleton | B | sound | Scenario data with cited sources (message-level check). |  |
