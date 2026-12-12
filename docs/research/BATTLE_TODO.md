# Battle-by-battle TODO

This is the running list of what still diverges from history in each battle. The target is fidelity ≥ 85 for every
battle, with every input sourced and no hardcoded outcomes. Scores are the last full-suite numbers (README fidelity
table); update them when the table is refreshed.

**Owners:** the agent or person working on an item puts its name and the date next to it. Agents append to this file
when they land work. Keep entries short and link to the audit report.

**Status tags:**
- [open, S4 push and melee] depth_phys_k (Fruin, flat beyond 8.75 ranks) is to replace depth_k (unsourced log law), but on its own it flips Leuctra (2 seeds: Spartans win 1 of 2, 81.8 -> 73.6): the 50-deep column gets no more push than 12 ranks. Depth's staying power beyond the push ceiling (rear ranks filling the front band; a file that cannot run) is not modelled; depth_k's log is standing in for it. Model that, then flip depth_phys_k and delete depth_k. cannae_exchange_report.md 9.
- `[open]`: not started.
- `[wip]`: someone owns it.
- `[done <commit>]`: landed.
- `[blocked <dep>]`: waiting on another item.

## Engine-wide items that more than one battle depends on
- [open, from W12 2026-12-11] lap_wheel_k: the wheel is rigid, so files beyond the enemy's depth carry on past its rear
  corner instead of turning round the rear. Also, oblique opposed pairs (> 30 deg off) do not count as overhang.
  audit/lap_overlap_report.md.
- [open, from C6 2026-12-09] Arrow lethality against armoured, shielded foot is calibrated on the old firing count.
  fire_ranks_k 2 (every rank of loose or lobbing archers shoots: Hdt 7.61, 9.61-62) turns Marathon seed 1 into a
  Persian win: Greek casualties to arrows 337 -> 2,455, the Athenians break at 07:28 before contact (Hdt 6.117: 192
  dead all day); 15 x 2 -3.4 (Zama -13.7, Thermopylae -9.8). Re-derive p_hit x lethality x defeat for arrows on
  hoplite armour and aspis from a source, then flip fire_ranks_k. audit/switch_debug_fire_dead_report.md 2.
- [open, from C6 2026-12-09, unowned] A body under a Withdraw/Move order caught in full hand contact cannot break off:
  tactics.rs keeps any body with melee_any fighting (only remnant_k's all-fugitive case lets it go). Exposed by
  line_face_k + line_charge_k at Cowpens (seeds 1-2): the British line now meets the militia square on at 07:04,
  the militia stays in Melee/Lull under its Withdraw order and breaks, and the Americans lose seed 1. Also: the
  militia should not still be there at contact (Morgan's militia fired two volleys at ~50 yd and retired).
  audit/switch_debug_fire_dead_report.md 2.
- [open, from C6 2026-12-09, unowned] Gaugamela seed 1 with dress_abreast_k + line_face_k + line_charge_k (either
  alone is clean): Indian elephants (15) (Move, Melee, locked) and Immortals/Guard 2 (Move, Moving, reshaping to
  deep_mass) overlap 1.3-1.5 m for 248 ticks from t 4570 (friend_cls beast, onset reshape). A reshaping formed body
  is not kept off a locked beast body. Holds dress_abreast_k at 0. `battlesim inv scenarios/gaugamela.json --seed
  1 --examples` with BSIM_TUNE='{"dress_abreast_k":1,"line_face_k":1,"line_charge_k":1}'.
- [open, from C6 2026-12-09] scenarios/tests/reverse_slope.json: a British line behind a 12 m crest loses 16% in
  30 min to a 16-gun battery at 700 m with graze_k and prone_k on (expected a few %; 21% before them) and breaks at
  10:16. About half is the howitzer shell, which neither law touches (prone men are not spared shell splinters in
  the engine; no source in hand for how much they are).
- [wip lull_ 2026-12-06; respite_k (7ff0bc5) and lull_hold_k (7bd87ce) at 0. Gate on 2493b17 respite_k 1 + lull_hold_k 1: 15 x 24 -1.7 (pass), inv 0, formation audit no worse, realism mixed (box overlap +10 at Cannae, holes +1.4; face3, rout_thru better); Agincourt -6.4, Cowpens +5.2, Hastings -0.2: NOT flipped, parked dpm/lull_flip_respite_lullhold.patch; next: no respite for packed men (Sabin p. 16)] Recovery between bouts (audit/respite_report.md): under contact_rec_k 3 a body "at close" (contact, a bout's lull, or a formed enemy within 16 m) never recovered the blow terms, so a line got nothing back in the pauses (Hastings s1: fyrd lulls are 25-40% of contact time and morale falls in them as in the blows, W1 -0.19 over 21 min of lulls). Sabin p. 16 [V]: recovery is at the safety distance, i.e. when the blows stop; du Picq I.3 [V]: mutual breathing spells; Sabin p. 7 [V]: rotation is the attacker's advantage, no rest for the defender. `respite_k` 1: the share of a tick with no blows (blow_duty; standoff_duty under safety_k) gets the ordinary recovery, not while pushed. 8 seeds: Hastings 63.2 -> 62.7, Cowpens +1.8, Leuctra -1.7, Waterloo -1.0, Pharsalus +1.7, Marathon +0.1. The bout-end rate in an even fight is right in form (push-driven step back + mutual exhaustion pulse); the lulls happen, they gave nothing back. Open: Hastings then breaks on the side's army drain, knights' charges and William's hazard, not attrition; the lull stand-off is 1.5-2.5 m, not bout_step_m 8 m.
- [open phr_ 2026-12-06, traced] Agincourt under respite_k 1 + lull_hold_k 1: the French win eval seeds 3, 5, 8 (base: English in all three, French break 11:31-11:37). Common to all three: French vanguard+main mean morale bottoms at 0.61-0.64 at 11:40 and climbs to 0.79-0.86 by 12:40 with 10-14 of 20 bodies still in melee/lull (respite recovers only the side not pushed back, push_tick <= 0: the deep French columns recover face to face, the pushed English wedge archers do not, s5 0.75 -> 0.44); English break 12:35-13:13 at 44-45%. lull_lock_k covers only s3's break-before-contact route. Next: no respite for packed men (Sabin p. 16). circ_agincourt_report.md 'Respite: the three French-win seeds'.
- [lull_ 2026-12-06: re-tested on the lattice with obj_taken_k 2 (6cca774): 15 x 24 -0.5, inv 0, realism better, FAR 0.124 -> 0.130 (Marathon, Cynoscephalae sup_hold; Hastings Hold bodies; Thermopylae fixed); flip parked dpm/lull_flip_collapse_objtaken.patch] [done 067735b at 0, flip parked; mc_ 2026-12-05] Killing at the collapse (melee_collapse_report.md): a foot body that broke in hand contact lost no men at the break (collapse_k 0), so the losers' dead came only from horse pursuit and were short where there was none. Krentz 1985 read (OCR of the scan): winners ~5%, losers ~14% dead, little pursuit -> `collapse_file_k`: 0.72 dead per file in contact with formed foot (0.09 x 8 deep). Gate 15 x 24 +2.5 (thr 16), inv 0; Spartiates dead 0.375 -> 0.456, Marathon Persians 0.065 -> 0.121, Hastings English 0.157 -> 0.223. Not flipped: realism holes 15.3 -> 16.3 and formation FAR 0.141 -> 0.168 (Waterloo/Austerlitz, musket-era lumps of 2-11 men) and the 3-day guard; flip parked in /tmp/claude-0/dpm/melee_collapse_flip.patch. Open: the musket-era holes rise; Cannae/Thermopylae/Agincourt losers die where they stand without routing (press_k owners).
- [wip formations; audit 5d781bf; sup_line_k/obj_taken_k in at 0 (aface62), both gated 15 x 24 (+0.4, -0.7), flips parked on the landing guard] Formation audit (scripts/analysis/formation_audit.py, formation_audit_report.md): of formed men
  out of the fight, faults (far from the fight, queued behind friends, facing off the enemy front) 0.27 of men x
  minutes at main, 15 x 4. Causes: (1) sup_hold behind any friend for good (Austerlitz Perm Musketeers 08:02-13:16
  behind Kienmayer's hussars) -> `sup_line_k`; (2) an attack on an empty place never ends (Austerlitz Valhubert and
  Beker idle 09:32-14:00) -> `obj_taken_k`. Open: Cannae Libyan wheel (was 18 deg: both wings averaged, they cancel; per
  wing 34.5 deg, 0.51 of contacts on the Roman flank; held by the friend-held advance with a target -- its own
  second line and crescent end -- lattice owner, formation_audit_report.md 5.2); [wip lattice: turn cap measured = friend_turn_clear on 16 x 36 m columns at ~45 deg; `klisis_k` (quarter turn by files, Asclepiodotus 10.2) in at 0, inward 28.8 -> 39.5 at 1; left: the legions never pass between the Libyan blocks, lattice.md 6] [done] Leuctra refusal 6 m at t=0
  is right (formed in the advance: Diod. 15.55.2, Plut. Pel. 23.1 [V]; test changed, 5.1); Austerlitz fronts 44/37 deg off parallel at t=0; Hastings fyrd closing behind a pushed neighbour
  (lattice); Waterloo 1er Leger behind Pire's lancers drawn up 50 m before it (layout/passage of lines).
- [wip lattice, phase 1 done 8ef9741; README screenshots retaken on the lattice viewer] The body model: every element was one rigid box plus 8 cosmetic segments; the viewer drew
  the box with its front set back by `seg` (folds: the "X's in lines", audit `xself` 0.04-4.02 a snapshot), and the
  rigid footprints are behind the stuck/friend-held faults (stuck_report.md). Replacing it with a cell lattice as the
  physical model (docs/design/lattice.md). Phase 1 (`lattice_k` 1, engine default 0, viewer always on): cells,
  bonds, contact, ground; the viewer draws men by cells, no boxes; audit `xcell`/`xself`; the sim reads nothing back
  (15 x 4 identical). Next: phase 2 (frame follows the cells, box collision replaced), phase 3 (contacts, push,
  covered flanks per cell), phase 4 (per-cell facing and morale: the Pydna about-face in contact, refused flanks),
  phase 5 (formations as slot layouts; delete seg/turned/box collision). Acceptance cases: Pydna s1 phalanx about-face
  in contact, Cynoscephalae tribune's maniples straggling, friend-held marches, Cannae's Roman centre pressing and
  contracting (acceptance: mass_contact.py Roman mass share 0.482 at 86d537e). Viewer second pass landed (figures, ragged ranks,
  loose screens apart, legend). Phase 2a (fit the box to the cells afterwards) parked: audit spread/idle_off/holes worse
  (tug of war with the march); phase 2 must move the march onto the cells. 2c prototype (friends not solid to boxes) parked at 15 x 4 -85; the plan is the
  inversion in lattice.md 5a (displace moves cells synchronously, the box is their fit). lattice_report.md
  5a step 1 [done, 'single move path'] every position change goes through displace / move_undo / move_reshape / move_unplaced (byte-identical).
  5a steps 2-4 [wip, landed at lattice_k 3 default 0] cells are the body (displace moves cells, box = fit); 15 x 24 -2.2 (not worse) but Pydna -5.9, Thermopylae -6.8 untraced; inv 0 on 13/15 (Cannae loose-room on boxes, Pydna lat pair ending with boxes overlapped, Waterloo); audit --cells not run. lattice.md 6.
  5a second pass [wip, lattice_k 3 default 0]: Thermopylae -6.8 -> +6.9 (allies stuck at the 50 m sea-cliff pass; defile_deepen/restore + oblique step); body pairs re-found before the hard pass; loose men read formed friends' cells. 15 x 24 +12.6. Open: drift_idle 0.24 -> 0.70 (fit moves idle frames), inv Cannae loose velites 6-21 a seed + 1-7 formed on 5 battle-seeds, Pydna -5.6 (river fight drifts onto the Macedonian cavalry), Zama -3.1. lattice.md 6.
  5a third pass [wip, lattice_k 3 default 0]: drift_idle 0.24 -> 0.005 (body give-way judged lat pairs by boxes; now by cells, to touching); 15 x 24 +7.5; inv 60 left (Cannae s3 29 evading velites, Waterloo s2 11, Thermopylae s4 7, Hastings, Austerlitz); audit spread/holes/xcell_e worse. lattice.md 6.
  obj_done_k 2 [in at 0]: an attack on an enemy command with no body left in the field ends as a place taken (sent on within 1500 m, else holds its ground). Pydna s1-4 with footing_k: fires every seed 16:35-17:48; FAR .115 -> .093, idle_off .825 -> .598; 8 seeds 77.0 -> 76.5. obj_done_k 1 gate 15 x 24 -1.0, inv 0, audit mixed (face/idle_off/pooled FAR worse): not flipped.
  obj_done_k [in at 0, gate next]: obj_taken_k 2's place-taken test after the enemy broke: a body gone off from the place (pursuing, or fighting/charging beyond its engagement reach from its slot) neither vetoes nor counts; an Idle sup_hold body with no enemy in reach counts as on its goal; a leaderless grouping parent (Pydna rom_main) is commanded by the nearest command above with a leader. Pydna s1-4 with footing: rule fires in every seed (alaD/alaS/leg1/leg2 sent on 16:25-16:45), FAR .162 -> .115. 15 x 4 byte-identical at 0. Post-break tail (winners standing on attack-on-place points facing stale).
  realism_audit idle_off [done, script]: all-round bodies (squares) no longer counted as idle_off (their nominal facing means nothing; fid_sample skips all_round). Austerlitz s1-4 sq_rect_k 1 idle_off .64 -> .61, base .47 -> .47.
  sq_rect_k [wip, in at 0]: a square's cells on the perimeter of its own w x d box (were on a square of side = width: forming squares' cells stood tens of metres off the box under lat_mixed_k, Waterloo xcell_f). Gate at 1 next. lattice.md 6.
  5a inv residues [wip, k3]: squeezes (more hard-pass rounds), lat body vs square judged by cells, cells moving onto loose friends = transit; formed residues 0 except Waterloo 1-3; Cannae velites inside the three lines s2 170 / s4 69 open; Pydna -2.9 traced (hastati give 50 m more ground through the principes' intervals, agema onto rough ground, cohesion cap). lattice.md 6.
  5a Cannae velites [wip, k3]: a cell bent by the seg stretch at its centre drew a maniple's cells 41 m behind its box, through the principes and onto the velites' way back; now the mean bend over the cell's front. Cannae inv s1-4 2/0/6/2 (was -/170/4/69). lattice.md 6.
  5a loose cells [wip, k3]: loose men (velites, skirmishers, open-order horse) against formed friends stand on their men's own ground in each cell (`loose_core`, men x elem_w x elem_d), walk round the friends' cells (no tunnelling), the friends' ranks do not give way, and inv judges the loose cells against the friend's cells (no room/transit allowance). inv k3 15 x 1-4: 13 -> 1 (Cannae 10 -> 0; Waterloo s3 1 reshape). 15 x 8 vs main k3 +6.0. lattice.md 6.
  5a inv to 0 [wip, k3]: a cell wedged between two held cells of a friend stepped out of one into the other every hard-pass round (Waterloo s3 Life Guards): now the nearest free ground (`lattice_hard_free`); body pairs missed when a body's cells stood far from its frame (`lattice_bpairs_more`); the free-ground searches avoid unpaired friends too. inv k3 15 x 1-4: 1 -> 0. lattice.md 6.
  5a enemy cells [wip, k3]: formed enemies' cells no longer stand in each other in the press (realism audit xcell_e 0.22 -> 0.02 a run, seeds 1-4; k0 0): the enemy pairs' contact projected again past 0.25 m, and the hard pass holds enemy cells apart as friends'; the loose men's free-ground search goes on to three times its reach before standing in a squeeze. inv k3 15 x 1-4 0. 15 x 8 +13.7. lattice.md 6.
  5a standing friends [wip, k3]: a body coming up to its place no longer shoves a standing friend (it gives way in the contact and hard passes), and a body held short of its place by friends' cells halts there instead of treading facing about (Gaugamela s1 allied hoplites 06:45-end). Audit spread 276 -> 251 (k0 237), idle_off 6.43 -> 5.48; 15 x 8 -6.8 (thr 28). lattice.md 6.
  5a DEFAULT [done, lattice_k 3 on by default]: 15 x 24 k3 vs k0 +9.0 (thr 16; Thermopylae +8.4, Cynoscephalae +2.6, Austerlitz +1.8; Pydna -3.8, Cowpens -3.6, Cannae -1.5); inv k3 15 x 1-4 0; audit better face/drift_idle/idle_off/xcell_f/xself/rout_thru, slightly worse spread 237 -> 251, holes 17.7 -> 18.0, xcell_e 0 -> 0.005. Open: Pydna/Cowpens deficits, spread residue, phase 3. lattice.md 6.
  5a cost [wip, k3]: profiled (resolve_friend_overlaps 12% of Waterloo, lattice_gap trig per cell pair); lattice_gap without trig and with a circle early-out, k3 identical, -8.5% on 4 battles. lattice.md 6.
  Phase 3 [wip]: mass_contact.py --cells judges 'closed up behind an engaged friend' by the cells (k3 boxes are fits that stand apart): Cannae Roman mass share 07:00-09:00 s1-4 k0 0.518, k3 0.457 by boxes -> 0.626 by cells. Next: rear cells' lean through the depth bonds moves a friend in a press. lattice.md 6.
  Phase 3 push [in at 0, not adopted]: lat_push_k (a body driving on whose march step a friend's cells hold up leans on it through its files, Fruin's 8.75 ranks; the friend ahead in the same file gives way when the lean exceeds its own). 15 x 4 -10.9 (Leuctra +6.5, Cowpens -8.9); Cannae mass (cells) 0.616 -> 0.585. The Cannae rear lines out of the mass are held by the support rule (sup_hold, sup_gap), not the bonds. Micro tests: deep column vs shallow line, covered flank, column through an interval. lattice.md 6.
  5a cost [done, exact]: lattice_step's contact-only sweeps stop once settled, all-cell-pair loops skip cells outside the other body's cell box, bpairs_more reuses bpairs' search: Waterloo s1 lattice 29.9 -> 23.9 s; 15 x 4 eval identical, wall 351 -> 344 s. Next: cell_resolve / give-way (movement 29 s at k3). lattice.md 6.
  5a cost (d) [done, exact]: resolve_friend_overlaps asks only whether two formed friends' cells overlap past CELL_SETTLE (lattice_gap_below, first pair answers): rfo pair search was 8.1 s of Waterloo s1; run 92.3 -> 85.9 s with a-d; 15 x 4 identical. Next: cell_resolve (10 s, 1.4M calls). lattice.md 6.
  5a cost (g) [done, exact]: cell_resolve's solve skips the bond sweeps after one in which no bond pulled and no contact moved a cell (Waterloo s1: 711,369 of 1,483,322 solves go quiet, 501,053 of them with no friend cell in reach); 15 x 4 identical; cr_solve 5.72 -> 5.44 s, run 89.3 -> 88.2 s (-1.2%). The solve's cost is its contact loop over friend cells. lattice.md 6.
  Phase 3 lean [in at 0, gate next]: lat_lean_k (a formed foot friend on the attack whose cells stand within one rank interval of a fighting body's rear cells adds its ranks x cohesion x touched share to the depth law; replaces press_friend's box probe). 15 x 4 -2.9 (Cannae +1.6, Pharsalus +1.4; Thermopylae -3.0, Marathon -2.6). lattice.md 6.
  5a mixed pairs [in at 0, gate next]: lat_mixed_k (a lat body and a square judged by cells in the march step and in a change of footprint, as inv judges them): footing_k's Waterloo s1 friend_ovl 3 (1st Life Guards / Brunswick Leib Bn square, t 18390) -> 0. Unblocks footing, veg, Waterloo ground, Hydaspes clay once flipped. lattice.md 6.
- [open, bn_] The beaten army's losses after its break come from the undecaying army drain (m_army_drain x the side's demoralization, +0.8 at the break, at any distance), not from the press or the pursuit (circ_leuctra_report.md 12). With it off (break_news_k 1, landed at 0) pursuit casualties fall Pydna s1 10,245 -> 1,358, Cynoscephalae 11,182 -> 1,549, Gaugamela 25,980 -> 2,288, Cannae 35,915 -> 9,486; beaten-side losses roughly halve; Pydna -3.3, Austerlitz -2.2 (left_wing_routs 100 -> 0%), Cynoscephalae -1.5 (right_routs 75 -> 17%), Hydaspes -1.4 at 24 seeds. Missing underneath: (1) what breaks a formed body struck in rear or flank while engaged, or ordered to withdraw from hand contact; (2) the general retreat turns formed bodies' backs to an enemy within 400 m (audit face3); (3) pursuit takes only fugitives, so a beaten body that stays formed is never ridden down; (4) an attack order still drives a body after an enemy that withdraws formed once its army has broken. Owners: morale/pursuit; adopting break_news_k waits on (1)-(3).
- [done footing_k] Land cover, footing (docs/research/land_cover.md, adopted): `map.ground` zones set the local
  wetness (the weather's x a factor; `below_m` limits a zone to the hollows of the height grid: Siborne p. 492 'the
  deep and miry valley of the Lasne', the plateau 'comparatively dry and firm'; Houssaye's 'miry and rain-drenched
  bottoms'), and wet soft ground disorders a moving body, its rate rising to the bog's as wetness x mud_sens rises.
  Local A/B 15 x 24 seeds +3.1 (thr 16; Cynoscephalae +2.0, Austerlitz +1.2, Marathon +0.9, Agincourt +0.6, Zama
  -0.8, Pydna -0.8, Waterloo -0.7); inv 0 on 15 x 1-4; audit seeds 1-2 holes 1.49 -> 1.40, face3 3.71 -> 3.52,
  idle_off 0.57 -> 0.54, spread 18.0 -> 19.1. Also (unconditional) no rally while enemy fugitives run through the
  body: Zama s3 fug_in 167 -> 0.
- [open land cover] Mire depth by load: knee-deep plough (Religieux de Saint-Denys) costed by Pandolf's depth
  relation sank the standing English as deep as the armoured French on Agincourt's real ground (84.4 -> 74.9, French
  12/16): sinkage must scale with each man's ground pressure (land_cover.md 4).
- [wip terrain] Real elevation (map.dem, scripts/terrain/make_dem.py, docs/research/terrain_sources.md): battles on
  the real ground so far: Waterloo, Agincourt, Cowpens (USGS 3DEP lidar), Leuctra, Pydna, Cannae (Kromayer's site), Gaugamela (Tell Gomel),
  Hydaspes (Stein's plain). Thermopylae built and parked (see
  its section). Left on primitives, site or frame too uncertain: Marathon (3 km schematic of a 9 km plain), Pharsalus
  (site disputed), Cynoscephalae (Hammond 1988 not read; frame derived from the deployments), Zama. Pydna on Hammond's site (Morelli 2021). Austerlitz built and parked (16 seeds 77.8 -> 72.3, 2/16 Allied wins; a
  sup_hold ring deadlock found on it, sup_cycle_k).
- [done first_care_k, fv_] `first_volley` 2.0 (musket, musket_1750) stacked with the controlled-volley accuracy 1.3 to 2.6x `p_at` on the opening volley. Root cause: `first_volley` ('loaded, aimed, clear air') counted the aim under command (`acc_ctl`) and the clear air (the smoke field) a second time; the hit table is average battle practice (Hughes's 3-5 per 100). Fix: `first_care_k` 1 (adopted) drops the factor, so the premium is what the modelled causes give (1.3 / (0.75 + 0.25 d) = 1.3-1.5x before smoke). Hughes, Nosworthy, Muir, Haythornthwaite: no first-to-later ratio, searched, not found (musket_fire.md 1b). Pod A/B 24 seeds -5.4 (threshold 16, not WORSE): Cowpens 72.0 -> 68.2, Austerlitz 77.6 -> 76.5, Waterloo 79.2 -> 78.7, rest 0; inv 0 on 15 x 1-4; audit no worse. Cowpens militia casualties per shot at 20-60 m 11.2% -> 7.5% (seed 1).
- [done, cleanup] No weapon-id string matches in the engine: the weapon data fields `rifled` (firegeo::sigma_of's rifled dispersion) and `marksman` (officer-picking aimed fire) replace `id.contains("rifle"/"breech")` and `contains("rifle") && !contains("musket")` (hillclimb_review.md finding 8). Bit-identical: 15 battles x seeds 1-4, eval --json, cmp.
- [done march_hold_k, cav_about_k] Bodies turned away after a charge or a rally (audit idle_off; facing_report.md 8, class B there). Two general faults. (1) A march held up by a formed friend, with the oblique and side-step shut, stood 'Moving' at 0 m/s for hours (a recoil facing the rear; a company led back to its station). sup_hold_k's halt behind a standing friend now covers move, withdraw and hold marches after 30 s held, and a halted recoil re-forms as on arrival. (2) Horse at the halt could not face about (front_k was foot only), and friends at its flanks barred the wheel. Ranked horse now goes 'threes about' (British cavalry Instructions and Regulations 1796, 3rd ed. 1799 pp. 3, 38, 52 [V]; Cooper's fours [S] kept as secondary; French an XIII not read [U]). Waterloo s6 idle_off 1.11 -> 0.26 (Blues and 3e Cuirassiers 87 -> 0 rows); Austerlitz s2 0.94 -> 0.35 (Walther's dragoons 50 -> 0, from cav_about_k alone). Gate on rebased main (after 64dd90b, d98e0a7, 4af4476): 15 x 24 seeds +3.1 (thr 16, not WORSE; Waterloo 81.3 -> 81.3, Austerlitz 77.3 -> 76.8); inv 0 on 15 x 1-4; audit seeds 1-8 within the seed spread (Waterloo face3 -2.3 pts, idle_off 0.39 -> 0.23; holes +0.4 at Waterloo and Austerlitz, within sd ~0.5, watch). Adversarial re-check on current main confirmed both causes (held-march body-s Waterloo s6 153k -> 36k, Austerlitz s2 81k -> 1.4k; Walther's dragoons 11 -> 0 idle_off rows); facing_report.md 8. The march_hold code repeats sup_hold_k's standing and ring test (insert-only landing); fold the two into one function later.
- [done los_own_k] Line of sight skipped the viewer's (and target's) ground *type* along the whole line (terrain.rs los()), so a man in any wood saw through every other wood of that type, and a body in a village through every village. Now only the run of his own feature next to each end is skipped; a second patch of the same type screens. Found in the Waterloo outline work (land_cover.md 7.6, Bulow's guns in a wood seeing Lobau through the Bois du Ranson). 15 x 24 seeds -0.3 (thr 16; Austerlitz 77.13 -> 76.89, Waterloo 81.52 -> 81.42, 13 battles bit-identical); inv 0 on 15 x 1-4; audit seeds 1-4 within the seed spread (Waterloo face3 +2.6 pts, sd 2.5; Austerlitz holes 2.3 -> 1.1). los_own_report.md.
- [done step_room_k] A march stopped by phys displace() while clear_step reports the way clear (was open, from facing_report.md 8). Root cause: the march's checks (the centre look-ahead for walls, clear_step at the step's END footprint) are not the step's own (displace: collide_len swept along the path, ground_len at the footprint's corners, edge_ground_k), so none of the blocked-step rules ran and the zero step repeated for hours (Waterloo s6 9e Cuirassiers 3.6 h at La Haye Sainte's buildings: ground 0.00 every tick; Austerlitz s1 5e Chasseurs 3.6 h, a 13.9 m gallop stride cutting the corner of Walther's dragoons behind it). Fix: a body whose last step made no way asks the step's own test (phys.rs step_room); stopped by a friend it is held up by it (oblique, side-step, march_hold/sup_hold, barred_k); stopped by a wall it slides round with the centre's turns; every candidate way round is cut to that test (step_room_min, a len() for free_step). 15 battles x seeds 1-4: wall + swept-contact stuck body-s 493k -> 7k. stuck_report.md
- [done barred_hold_k] Charges held up by a formed friend that never stand down (was open). Root cause: barred_k (b)'s two exemptions never lapsed: 'a friend before its front, which it presses on' counted a friend not in any fight (press_friend only weighs behind a friend in hand contact), and 'a face before its front to close on' was the path it was already held on; held was reset tick by tick (side-step out and back); horse was left out, and none of its own rules ends a gallop held short of the enemy. Fix: friend_ahead_in (only a friend in hand contact, close-order foot in attack), held = way made toward the enemy body over the whole hold under a tenth of pace, horse included. Waterloo s6 2e Ligne 2/2 3.7 h 'Charging' -> stands down; 15 x seeds 1-4 held-charge body-s 241k -> 3k. stuck_report.md
- [gate step_room_k + barred_hold_k] Local 15 x 24 seeds -0.6 (thr 16, not WORSE; Waterloo 81.0 -> 79.8, Agincourt 84.1 -> 81.7, Cowpens 69.7 -> 71.6); inv 0 on 15 x 1-4; audit seeds 1-8 within about one seed sd except Cannae holes 2.08 -> 3.71 (sd 0.99): traced to the post-battle standing of the victors after 09:00 (rows 453 -> 1,076; in the fight 303 -> 344); Waterloo holes +0.35 (sd 0.63), face3 -3.6. stuck_report.md
- [open] An advance on a target held up by its own side has no halt (sup_hold_k halts only an advance with no enemy in reach): Attack 'Moving' side-stepping on the spot, Austerlitz s2 d'Hautpoul cuirassiers 3 2.25 h, Waterloo s1 72e/93e Ligne 2.5 h; 850k body-s on 15 x 1-4. Also march_hold_k counts held tick by tick (side-step out and back resets it): measure over the hold as barred_hold_k does. stuck_report.md
- [open, fire] The two first-volley causes the engine does not model: the careful first load and the clean piece (no fouling; `misfire` is constant per shot). Each needs a sourced rate (a misfire rise per round, a fouling interval) before it is added; the 'clean every 8-10 shots' figure is a forum attribution (musket_fire.md 2).
- [done 9c0deca] Cohesion collapses from 1 to 0 within 2-5 min at under 1% loss. It feeds early routs at Cannae,
  Pharsalus and Cynoscephalae. Root cause 1 of 2 fixed: the shove's flat 0.3/min disorder (`push_coh`, unsourced)
  double-counted the compression `packed` already carries; foot no longer pays it (cohesion_report.md). Cannae
  maniples reaching cohesion < 0.35: 87/101 -> 49/99 of the routed.
- [done 36b67cd] Router passage disorder (movement.rs `separate`): was 0.3/min of cohesion per overlapping
  fugitive body per tick, summed over routers, unsourced. Now a state: the files the fugitives stand among are out of
  order while they are there (lane x penetration x crowd), once per passage (Polybius 15.13.9, Xen. Hell. 6.4.13,
  Froissart, Livy 8.8; cohesion_report.md 6). Also breach_coh_k: the breach's -0.2 is now the share of files broken
  through, once per breach. Cannae Romans' loss at rout before the break 10.4% -> 21.1%.
- [done bb2ebed] Fugitives enter formed friends instead of seeking the intervals (Livy 8.8) or being refused with levelled
  spears (Polybius 15.13.9): routing paths (movement).
- [open] Casualty disorder 1.2 x share lost (morale.rs) has no source; du Picq's rank relay argues it should be small
  while ranks remain (cohesion_report.md 6).
- [done 8998a9b] Cowpens: since nobay_k (b686ce8) the British companies broke at low loss before reaching Howard.
  Root cause: a company drawn west by its melee foe counted the Continental line AHEAD of the British advance as a rear
  threat at full weight against one company (flank_harm x3). line_threat_k: an enemy ahead of the side's front is a
  flank, not a rear, threat; threats weigh against the line, not one company (du Picq; Tarleton 1787). Cowpens 24
  seeds +2.3, howard_contact 12.5% -> 62.5% at 8 seeds (cohesion_report.md 7).
- [done 4e38d34] (re-checked on c7feaf5: with retire_face_k and nobay_k 2 the British company stays on its axis and reaches Howard; axis_keep_k not needed) An attacker follows a melee foe that gives ground obliquely off its ordered axis (Cowpens, British Legion
  infantry 2: -5 -> -92 deg). axis_keep_k (drop the charge, re-align on the axis when the giving foe is >45 deg off
  it) is in the engine at 0, NOT adopted: neutral (16 seeds -0.5) but Cowpens face3 20 -> 25% and Howard reached
  too early (cohesion_report.md 8). Root is on the militia side: fire and retire by order (nobay_k 2 without the
  face-about in contact), not stand and give ground step by step.
- [done 045b533] Passage of lines: formed light troops before their own line fall back through it when it comes
  up behind them to close (Vegetius 2.17, Polybius 15.9.9-10, WP II.17); Hastings knights stuck 59-64% -> 8-9%
  (passage_report.md).
- [done b3c4142] `halt_feed_k` adopted: the audit's idle_off rise is 80% idle bodies after an army break (traced
  example by example); pod A/B +14.7 at 16 seeds, inv 0 on 15 x 4 (rally_report.md). The face3 rise is untraced.
- [open] Commander's rally of his own fugitives (`chief_rally_k`, landed at 0 in b3c4142): sourced (WP II.17, Plut.
  Sulla 21.2, BG 2.25) and working, but negative (Cynoscephalae -8.3, Leuctra -3.9 at 8 seeds); the rally gate's
  300 s minimum run is longer than the army break's 180 s persistence. Re-tested with the C-in-C exposure items
  (leader_post_report.md): still the whole of Cynoscephalae's loss (-9.3 at 8 seeds; alone 76.0 -> 70.7, Macedonian
  wins 4 -> 7 of 16): Philip restores his broken bodies, where Polybius 18.26.7-8 [V] has him
  withdraw to watch and then flee, rallying survivors only at Gonni after the battle (18.27.2). Needs a sourced limit on a C-in-C rallying a beaten wing.
- [open] A loose body that halts on ground its formed friends leave too small for its men is counted until `uncrowd`
  walks it out; fix at the halt (fire stand-off) if it reappears (passage_report.md section 2).
- [wip] Ground drying is a flat 1/24 per hour (env.rs). Replace it with a sourced evaporation formula from temperature,
  wind and daylight. It matters for Waterloo's ricochet and movement.
- [wip] Cohesion collapses from 1 to 0 within 2-5 min at under 1% loss. It feeds early routs at Cannae, Pharsalus and
  Cynoscephalae.
- [done 396cad3] Ground drying: FAO-56 hourly Penman-Monteith ET0 x the wet-soil Ke over a silt loam's TEW, from
  temp_c, humidity, the wind and the physio sun (`dry_et_k` 1, drying_report.md). Pod A/B 8 seeds +3.6/+2.3 (neutral);
  Waterloo +2.5/+1.7.
- [open] Wetness is a single value for the whole field. Ground that differs across the field cannot be expressed:
  Siborne's dry Lasne plateau against the wet valley at Waterloo, and riverbanks.
- [blocked recall target] Zama's commanded pursuit and return of the horse. dh_ re-gated the patch on main
  (8 seeds; base 81.9): order_pursuit_k 78.7, + chased_flee_k 79.1, + wing_pursuit_k 76.6, + recall_rear_k 78.3.
  A fix to the recall (it fired while the horse was still cutting down the last of its quarry) gives
  80.6 / 77.9 / 78.8 / 76.3, and wing+recall_rear alone gives 76.0. All are worse, so the patch was not landed
  (improved version: /tmp/claude-0/cp_s/cp_commanded_pursuit_v2.patch; circ_zama_report.md).

## Per battle (weakest first)

### Leuctra (73.8; 0a27861 24 seeds, B 20/24)
- [open, S6 traced] Cleombrotus falls in 7/12 seeds on the new defaults, always in the window. 3 of the misses: a Lacedaemonian body breaks before contact at 13:06 (s7 the Spartiates, cohesion 0.29 after their own horse ran through them, p_break 0.09), the allies' sourced_when (routed 0.2) fires and the army breaks at 13:09-13:18 with 8-15% lost. Break-before-contact for heavy foot disordered by friends (combat.rs era_k) is the lever (austerlitz_hydaspes_leuctra_report.md 3).
- [done this landing, lx_] Deep phase pass on 97dd4d8 (circ_leuctra_report.md 9): P1 half matches (the Spartan horse runs through its own foot, but the victorious Boeotian horse is broken by the Spartiates in 3/8 and flees through its own Band in 2/8, zeroing the Band's cohesion before its charge); P4 is no longer 'never pushed back' (Spartiates rout in 7/8) but the army never breaks, the routed Spartiates rally and return, and the killing is low. Root cause 1 fixed: the column's and Band's orders carried an unsourced `pursue: false`, binding since no_pursue_k (88d704b); removed, so the side's `limited` doctrine applies (Diod. 15.56.3 [V] 'Epameinondas' corps pursued the fugitives'). 24 seeds 68.8 -> 69.6, B 12 -> 14; inv 0; audit within the seed spread.
- [done this landing, lx_] P1 (circ_leuctra_report.md 10.2): the Boeotian horse rode on after the beaten Lacedaemonian horse because its scripted re-form (move) order, unlike a hold, licensed the `limited` doctrine's follow-up; it was charged by the Spartiates and fled through its own Sacred Band (s1, s4). move_follow_k (a body under a move order follows up only its own foe) adopted: horse broken by foot 3/8 -> 0/8, Band zeroed 2/8 -> 0/8; 15 x 16 -3.0 (thr 20), Leuctra -0.4, B wins 88 -> 69% (masked: the horse's sacrifice had drawn the Spartiates out of line); inv 0. Parked: no_pursue_bb_k (Cannae loose overlap on inv) and horse_outrun_k (dpm/leuctra_paused_bb_outrun.patch). [done this landing, arv_] Adversarial review (circ_leuctra_report.md 11.3): the switch tested the body's Move mode, which relieving lines under an attack order also have, so it took the sourced follow-up of the broken phalanx from the Roman triarii/principes at Pydna and Cynoscephalae; now keyed on the command's move order. 13 battles bit-identical at 8 seeds, Cynoscephalae + Pydna 24 seeds +0.25; Leuctra P1 unchanged. reserve_order_k and army_rout_k confirmed (11.1, 11.2).
- [open, lx_] After 86b19ed + dffeaa5 the allies are ridden down after the army break in most runs (spartan_allies_dead pass 25% at 16 seeds; 44% with move_follow_k): see the pursuit item below.
- [done this landing, lx_] P4/P5 army break (circ_leuctra_report.md 10.1): the allies under their sourced withdraw order (Xen. 6.4.14) still counted as army_rule's intact reserve, so the beaten wing never broke the army. reserve_order_k (a body under a withdraw order is no reserve), the parked reserve_will_k (a reserve counts by its will to fight, Xen. 6.4.15) and army_rout_k (a routing body counts whole, the rule's own 'lost or fleeing') adopted. 15 x 24: +1.1 for the first two (Leuctra 69.6 -> 70.6, 13 battles bit-identical), -4.7 for army_rout_k (Agincourt -1.9, Cynoscephalae -1.1: breaks 1-15 min earlier), -3.6 together (thr 16); spartan_army_breaks 21 -> 38%; inv 0 on 15 x 1-4; audit within the seed spread.
- [done off, bn_ (break_news_k landed at 0, circ_leuctra_report.md 12); open] Pursuit after the army break: the standing army drain routs the withdrawing allies in ~5 min and offmap_pursuit cuts them down (allies dead 0.28-0.46 in 3/8 base seeds, 24-seed pass 62 -> 58%; Paus. 9.13.11: none fell). A camp `refuge` (Xen. 6.4.14 [V]) made it worse (fugitives ridden down at the camp, 6/8): the refuge has no defended camp. Root narrowed by the adversarial review (circ_leuctra_report.md 11.4): the army break's permanent, undecaying +0.8 demoralization x m_army_drain (-0.048/min on every body, out of contact too); removing only that +0.8 leaves all 16 break times identical and cuts allies dead 0.274 -> 0.047 (median); keeping the allies' camp order instead of the general retreat does not help. Fix belongs in the one-time news shock form (news_shock, demor_decay_s), suite-gated by the morale owners; it exposes k_no_camp_fight and a low Lacedaemonian wing toll. bn_: the break as news (break_news_k 1: one-time news_shock m_contagion_shock x min(4 S, 2) by sight and word, the side's kept level fading over demor_decay_s from the break on, which also stops the chief's and the elite's undecaying shares draining the allies after the break: s9/s15 traces) leaves every break time identical; 15 x 24 -8.5 (thr 16, not WORSE), winners unchanged, Leuctra 72.05 -> 72.47, allies_light 38 -> 46%; but the audit is worse (face3 > 1 sd on Agincourt, Austerlitz, Cannae, Cowpens: the beaten army's formed bodies march off under the general retreat with their backs to an enemy within 400 m), so not adopted. Exposed at Leuctra: the Theban column under its attack order chases the formed allies to the map edge (s2), and the Lacedaemonian wing's toll falls (lacedaemonian_wing_dead 38 -> 25%).
- [open, lx_] A routed Spartiate body rallies in 10-20 min and comes back (seed 2); Spartan melee casualties 270-375 a run.
- [done off, lv_ (keep_arr_k landed at 0, circ_leuctra_report.md 13.3)] A 'keep' attack on a named enemy re-read its arrangement from where its bodies stood at each 90 s retarget, so a free body's station ran on by the centroid's lag without bound (s1: allied hoplites 1, 13:30-13:46, 450 m beyond the refused wing). Fixed arrangement at first issue: byte-identical at 0; 15 x 4 -8.1 (thr 40) but Leuctra -6.9 (the runaway had kept an allied body out of the fight; the allies press an attack they had no heart for, Xen. 6.4.15), not adopted.
- [open, lv_] (circ_leuctra_report.md 13.1) Spartan side lost 69-90% (8 seeds), ~8,300 of it off the map (s1): the allies, standing at their camp, are routed by the standing +0.8 drain 8 min after the army break and ridden down by the two Boeotian horse squadrons until dark (offmap_pool). A camp refuge (Xen. 6.4.14) tested as data makes it worse (75.7): men at their own camp count as cut off and surrender (surrender_phase), and pursuit does not stop at a camp held by formed friends. Needs: a refuge that protects (no surrender, pursuit halts at it), and break_news_k. [done off, lv_] refuge_safe_k landed at 0 (circ_leuctra_report.md 13.4): with the camp refuge + refuge_safe_k (+ break_news_k) the Spartan side lost 81% -> 21% (12%), allies dead 0.37 -> 0.10 (0.01), but the Lacedaemonian wing 0.375 -> 0.20 and the score 76.6 -> 75.1 (75.3): the base's Lacedaemonian dead were the pursuit's, not P4's fight. Camp refuge data not landed.
- [open, lv_; mc_ collapse_file_k (at 0) gives Spartiates dead 0.375 -> 0.456 at 24 seeds, band 0.50-0.65] P4 killing in numbers (circ_leuctra_report.md 13.5): the column's blows give the Spartiates ~1-1.5 casualties a minute (engaged 86-132 x hoplite melee 0.014 x q 1.33 x melee_mult 1.95 x pen 0.27-0.38; duty 1, crowd ~1), 51 in the whole s1 fight against Xenophon's ~400 dead: the global melee rate/penetration and the collapse killing (press_k/collapse_k), owners elsewhere. It is under the leader, losses and lc_d4 checks.
- [tested, not landed, lv_] no_pursue_bb_k / horse_outrun_k re-applied on 0a27861: Leuctra 76.6 -> 76.3 / 76.6 (8 seeds); the horse fault is gone since move_follow_k (13.6).
- [open, lv_] Cleombrotus' summed hit chance 0.05-0.50 (BSIM_DEBUG_LEADER s1-8) follows the Spartiates' front-band losses (68-155 melee casualties a run): the P4 killing, not the leader model (13.2).
- [done terrain] Real ground (Copernicus GLO-30 anchored on the Theban trophy at the Spartan right, map north = true
  north [U]; terrain_sources.md): 16 seeds 68.7 -> 68.5 (noise), Boeotians 9/16 -> 8/16. The Boeotians now come down
  the foot of the northern slope (295-305 m) onto the Spartans on the valley floor (285-290 m).
- [blocked deep-column push] (push_order_k landed: foot no longer loses order for losing the shove; the Spartiates' cohesion 0 not re-checked; 24 seeds 67.2 -> 64.9, noise) P4, the fight round the king, is the first divergence (phase pass 2475a16: P1-P3 match; no missing sourced input found; 8 seeds 62.7, B 4 / S 4). The fronts lock and the 12-deep Spartiates are never
  pushed back. The Theban Sacred Band routs against the outer mora alone in 7 of 8 seeds. The eastern allies wheel
  onto the column's flank in 8 of 8, where historically they stood idle (circ_leuctra_report.md).
- [open] The mechanism by which a deep column drives back a shallower line (Xen. Hell. 6.4.12-14).
- [open, dh_ derived, landed at 0] depth_phys_k: the shove as summed leaning force down the file (Fruin 1993:
  1,370 N for three men) capped at a chest's tolerance (~4,000 N; Kroll 2017), so it saturates at 8.8 ranks:
  50 vs 12 deep push equally, and 4 ranks push half what 8 do. 8 seeds: Leuctra 71.2 -> 70.7, Marathon 85.2 ->
  84.5, Pydna 86.9 -> 87.4, Cynoscephalae 76.6 -> 76.5 (neutral). Pod gate not run (pod down). Physics says depth
  beyond ~9 ranks must act through staying power or Polybius 18.30.4's "impossible for the first ranks to face
  about", not the shove. Cleombrotus: exposure follows his front-rank post. He is hit in ~1/3 of runs, and a
  hit is a wound 89% of the time, because the Spartiates' front takes few blows (circ_leuctra_report.md 8).
- [open, dh_ traced] Phase pass on a3cbcfa (8 seeds 71.2, B 5 / S 3; 16 seeds 68.4, 8 / 8): P1-P3 match, P4
  diverges. In seeds 1 and 3 most of the column's losses come from the allies wheeling onto its west flank
  (seed 1: 430 of the column's casualties against 54 from the Spartiates). Their sourced attack (Diod. 15.55.3,
  "both wings ... in crescent formation") is aimed at the refused wing, which withdraws, and foot takes up the
  nearest enemy. unwilling_stick_k (unwilling bodies fight only the enemy they were sent against unless it is
  upon them; Hdt. 9.67, Xen. 6.4.15, Paus. 9.13.9) landed at 0. The allies then stay off the column, but the
  moras take over (seed 1: Spartiates -> column 54 -> 271), and 16 seeds go 68.4 -> 67.0. The root is still the
  deep column's fight (item above); cleombrotus_falls is 0% (leader hazard) (circ_leuctra_report.md 7).
- [done bend_k + press_wall_k, dm_] A line bends where a neighbour beside it blocks the step back, and only a friend behind pins it. The Zama blocker's root: a loose body (the Numidian horse) marched onto friends locked in melee and stopped there (press_wall_k: no passage through ranks in the press; Polybius 15.9.9, 15.13.1; Livy 8.8.5-9). Pod 24 seeds -8.4 (neutral); inv 0 on 15 x 4. Left open: press_wall_k alone exposes a give_way/bout overlap in Pydna seed 1 (principes 5/6), root not found.
- [done loose_gw_k, dh_] A loose body stepping out of a crowd of formed friends (phys.rs uncrowd) took the
  full walk·dt (21 m a tick for Numidian horse) on a way that only freed ground, past the point where its
  room shrank again, and could end on a fresh formed friend's ranks (Zama seed 2 under eleph_crew_k:
  Masinissa's Numidians onto Hastati W 10, 2 ticks). Now it steps only as far as it frees the most ground,
  and not onto a formed friend it is not already among unless its men have room where the step ends
  (clear_step path, friends solid as with press_wall_k). Pod 24 seeds -0.7 (neutral); inv 0 on 15 x 1-4.
- [done sweep_k, dm_] The Pydna seed 1 overlap under press_wall_k alone (principes 5/6) had a geometric cause. A step is checked against the bodies on its path at samples a quarter of the thinner footprint apart (about 5 m), so a 3.7 m bout step sliding obliquely across a friend's corner (0.9 m deep at 1.2 m along, clear again by 3 m) was not seen, and a shorter stop set by another body left the body 0.7 m inside. Between two boxes, the separating-axis gap along a straight path is convex in the distance moved, so `collide_len` now finds its lowest point exactly (golden section) and bisects to the first contact. Pod 24 seeds +1.1 (neutral); inv 0 on 15 x 4; audit holes and idle_off down.
- [done helpless_k, dm_] A packed body that cannot strike loses morale (du Picq): pod 24 seeds +0.5, Leuctra +1.8, Cannae -2.3; inv 0.
- [open, dm_ traced] Why the column gains no ground (circ_leuctra_report.md section 6): the depth law gives only ~1.25x the Spartiates' shove; when it wins, the Spartiates' step back is blocked by friends abreast (inner/outer mora, allied block 7) and `room_behind` reads them as pinned, so they pay no ground cost and sit packed at cohesion 0 with morale > 0.8. `pin_behind_k` (only a friend behind pins) landed off: 24-seed pod neutral (-1.1) but Leuctra 66.1 -> 62.3. depth 1.5/16: Leuctra 61, Pydna 86 (8 seeds). Needs: the line bending at a blocked junction (movement), the column's staying power, Spartiate killing at the collapse (melee).

### Hydaspes (77.2; eb95df5 16 seeds)
- [open, S6 proposal] hyd_d0900_ind_inf's point (3100,2750) is ~225 m west of the grading's own 07:00 line (3320,2690) although it says 'where it stood'; the sim's foot does not move. k_alex_left's 08:50 is a reconstruction; the sim's son-to-attack interval is 63 min v 80. Arrian 5.16.1's rest would need a fatigue_below trigger and the foot's pre-rest fatigue (austerlitz_hydaspes_leuctra_report.md 2).
- [done (Hydaspes real-ground commit)] Real ground (GLO-30 on Stein's open plain south of the left bank between
  Nurpur and Malakwal, GJ 80 (1932) 31-46; terrain_sources.md Hydaspes): flat within 10 m, 1-3 m palaeochannels.
  16 seeds 76.5 -> 77.2, Macedon 16/16; inv 0; audit no worse. Flattened DEM = base bit for bit (relief only).
  hyd_mac_killed 0.68 -> 0.52 traced to seed noise on a low count (casualties by cause two seeds up, two down).
- [done 0c37253] P5: the Indian foot left its line on an unsourced 'attack mac_phalanx' and fought 300-1,300 m out;
  it now holds behind the elephants (Arrian 5.15.6, 5.17.3/7; Curtius 8.14.22). mac 14 -> 16 of 16, Mac loss p50
  12.7% -> 2.9% (circ_hydaspes_report.md, deep phase table).
- [done dc800a4] P4: the beaten Indian left horse now makes for its own elephants (command refuge at the west end
  of the elephant line; Arrian 5.17.2 "driven to the elephants, as to a friendly wall"), not 2.7 km south to the
  map edge. 16 seeds 75.2 -> 75.8, hyd_cavl_at_elephants 0.23 -> 0.72, Indian loss p50 73% -> 80%; inv 0 (dh_).
  A general shelter-seeking rout rule was not built, because the sources disagree: at Zama the veterans turned
  their own fugitives away (Pol. 15.13.9-10).
- [open] P4: Coenus is still not behind the Indian horse (route disputed).
- [open, dh_ tried] P6: the rallied Indian horse's second charge (Arrian 5.17.4 "seeing that the infantry were
  engaged ... rallied again"). Its bodies pile onto the refuge point and `no_room` blocks the rally.
  refuge_rally_k (rally at a refuge with the enemy in sight) plus a charge order on `mac_phalanx` engaged
  reproduce 5.17.4-5, but the horse rallies at once (08:08), not when the phalanx engages: 16 seeds 78.0 -> 75.0.
  Not adopted; code on branch dh_hyd_code. Needs a cause for the rally itself.
- [open, dh_ tried] P7: the penning (Arrian 5.17.6-7). A sourced ring order (Alexander round the west end to the
  rear once 40% of the beasts give ground) fires at 09:00, because the elephants are beaten in ~15 min. The army
  breaks at ~09:30 either way, before the penning window (k_phalanx_elephants 09:30-10:30); 16 seeds 77.3 -> 76.9.
  The divergence is the elephants' staying power against the phalanx (5.17.3-6), an elephant-model item.
- [open] Macedonian dead now ~0.6% (about 90), under Arrian's partial ~300.
- [open, dh_ landed at 0] The elephant fight lasts ~15 min against Arrian 5.17.3-6 and Curtius 8.14.23-30. Root:
  every telling hit on beast or rider counted as a rider down (a body lost 40% of its riders a minute to one
  archer unit), plus an unsourced whole-body amok hazard. eleph_crew_k (riders hit by presented area; amok
  when most beasts have lost their riders): Hydaspes 16 seeds 76.1 -> 77.5, but pod 24 seeds -0.1 (Zama -0.6),
  and a 2-tick loose give-way overlap on Zama seed 2. Left: the elephant body's cohesion collapse in melee
  (cohesion owner) and beast deaths from wounds (no per-wound measure) (circ_hydaspes_report.md).
  The Zama seed 2 overlap is fixed by loose_gw_k (engine item above); with it, eleph_crew_k is inv 0 on Zama seeds 1-8,
  ready to adopt once the revert-guard question on flipping its default is settled.
- [open] The elephant count: 85 kept here, against the 130-200 the conduct rule gives; recorded as a departure.

### Hastings (70.0; 1bbe65d 24 seeds local, Normans 17/24, William lives 24/24, English break median ~13:20)
- [done terrain, landed under the 2026-12-09 adoption rule] Real ground (EA lidar DTM 1 m, anchored on Battle Abbey;
  terrain_sources.md). On a087603 16 seeds 62.2 -> 63.5. On the current defaults, seeds 1-2: inv 0; battle fidelity
  70.6 -> 70.0, but the winner flips: the English hold both seeds and the Norman army breaks ~18:00 (flat ground: the
  English break 14:05 in s1). [open] Trace why the wall holds on the surveyed slope (8+ seeds), and audit face3.
- [done h3_ 2026-12-06, 131599e + flip 1bbe65d] Deep pass 3 (circ_hastings_report.md, Deep pass 3): on the lattice
  the three English wins of seeds 1-8 were the three William deaths; the Norman army broke 3-35 min after each
  (resolve 1.13 -> 0.6). A front leader was moved every tick to the body of his post nearest the enemy, so William
  (12 knight bodies) summed every front band's losses: shielded hazard 0.70 by 10:47 in s1 against the chief_shield
  law's per-file battle value 0.31. `post_stay_k` 1: he stays with his body while it fights. Hastings 66.8 -> 70.0;
  gate 15 x 24 +2.9 (thr 16), inv 0, realism inside 2 se, formation FAR/MISFACED equal, CLUTTERED +0.003. Flipped.
- [open h3_] The English still break early (2/24 in 16:00-18:30): east wing first, `broke_before_contact` before the
  Flemish knights (frontal p 0.107 at steadiness 0.56 after 25 min of contact, and on the flank); cav_era_k 0.35 no
  help (8 seeds 71.1 vs 71.5). Norman foot lose the exchange ~2.2:1 per engaged man-min (deep_mass melee_mult 0.8,
  packed crowd 0.80, cohesion/morale; wall casualty mult 0.72): check the Norman foot formation against a source.
  Gyrth/Leofwine die in the morning; Harold never in his window.
- [h3_ note] hold_station_k + helpless_geo_k on the lattice: 8 seeds 63.5 vs base 68.8 -- do not flip the parked patch.
- [open h4_ 2026-12-07] Deep pass 4 (circ_hastings_report.md, Deep pass 4). Nothing landed. Break-before is the last
  straw, not the cause: frontal tests at s >= .7 give about 1% a test, and most English break-befores fall on worn
  bodies or on interior bodies taken in flank through gaps. Seed 4 cascade: E5 walks 49 m east along the line
  (barred_act `dir = to` off the front), Leofwine's 0.15 shock, then E5's rout puts E6's cohesion from 0.96 to 0.58
  in one tick (router_pass_k). Drafts with ps, 24 seeds: charge_lock_k 69.9, hold_fwd_k 68.1, close_reply_k 69.9,
  fug_room_k 69.1 (ps 70.0). Diagnostic sensitivities: router_pass_k 0 72.8, m_unanswered 0.015 72.5. A no-overlap Norman
  deployment gives 68.8, with the English winning 14/24. Next: what lets a
  sim wall endure for hours (the unanswered-fire drain's inputs; the 0.15 leader shock), not the break-before test.
- [open h5_ 2026-12-07] Deep pass 5 (circ_hastings_report.md, Deep pass 5). The English drain before routs is loss
  32% and unanswered fire 28%. The unanswered term is archery at range: 81% of it with the nearest enemy 20 m or more
  off, and only 3% in lulls. `can_reply` is right for that fire (the English throw axes, javelins and stones at men
  who come close; they have no bows). Bug: router_pass_k's share divided the lateral overlap of a body routing beside
  its neighbour by the neighbour's depth, 5-20x too much (seeds 1-8: 56.7 vs 4.0 cohesion units). Fixed as
  `router_geo_k`. The 0.15 subordinate shock was given its source as `lead_size_k` (morale_cohesion.md 9.1: 0.05
  morale, 0.10 cohesion). Both landed at 0 (9b71e33). Neither lifts Hastings beyond noise (24 seeds, with
  post_stay_k: 70.0 / 69.6 / 68.8 / both 70.4). Endurance is the loss drain at close (contact_rec_k 3): a fyrd body in
  one continuous contact breaks at about a fifth down, so the English break at a tenth of the army dead. Next:
  measure the contact duty and the quiet spells per English body.
- [open h6_ 2026-12-09] Deep pass 6 (circ_hastings_report.md, Deep pass 6). Bug: the leader-risk armour factor
  never applied to hand-to-hand losses (only apply_hit sets hit_pen), and a leader's armour was his own command's
  best, not his army's (Hastings' earls armoured as unmailed fyrd): `lead_harness_k` 1/2 landed at 0 (3182683),
  Hastings 68.6 -> 68.9 / 69.2 (noise). Gate of `router_geo_k` 1 + `lead_size_k` 1 on the new defaults: 15 x 24
  -5.6 (Hastings +2.6, Cowpens +2.0, Pharsalus +2.0; Leuctra -5.2, Agincourt -3.3), inv 0, realism `xself` +1.9
  (2se 1.5; Austerlitz, Leuctra) and face counts beyond noise (longer battles; shares flat): not flipped. Screens
  (unans_harm_k, fire_harm, respite_k 1/2) inside noise. Open: the wall still breaks ~14:30 at best; the
  brothers die before 13:00; the contact duty per English body is still unmeasured.
- [done hs_ 2026-12-05] Deep pass 2 (circ_hastings_report.md, Deep pass 2): the front-rank fatigue (0.17 -> 0.7-0.85
  in ~20 min, melee_burst_k, sourced) is NOT what breaks the wall: with melee_burst_k 0 the English break earlier
  (10:52 vs 11:17, 8 seeds). The unrecovered loss drain at close (~0.03 morale per 1% lost; contact_rec_k 3) over
  60-90 min of near-continuous contact with Norman bodies taking turns is. The flat Gaussian crest gives the wall no
  slope factor where it fights (1.015/0.985). hold_station_k and helpless_geo_k landed at 0 (byte-identical); 24 seeds
  hold_station_k + helpless_geo_k 63.9 (break 11:46); flip waits for the full gate and the 3-day guard.
- [open] With safety_k the wall holds but William dies in 3 of 4 seeds (chief_shield_k is a per-battle law; an
  all-day fight accumulates past it). Fix this before flipping safety_k for Hastings.
- [open] The lidar ground (dpm/terrain_hastings.patch) puts the summit south of the line (y 500) at x 1050-1300:
  the Normans would fight downhill. Re-place the line on the brow from a source first.
- [wip lull_ 2026-12-05] No pause long enough for the wall to recover: the pauses exist (lulls 25-40% of a fyrd body's contact time, seed 1) but gave nothing back; `respite_k` (engine-wide item above). With it the wall bodies hold at their cap to ~11:20 with safety_k, then break on the side's standing army drain (m_army_drain x demoralization), the loss of their leader's aura and the Flemish knights' charges (broke_before_contact): Hastings 8 seeds 63.2 -> 62.7 (respite_k 1), 63.5 (+ safety_k), 62.0-63.6 in combination with hold_station_k/helpless_geo_k. Assault waves still draw off only by repulse/rout of each body.
- [done h3_ 1bbe65d: post_stay_k, the sum over bodies was the fault] [was open lull_] William's hazard over the long fight (seed 1, respite_k + hold_station_k + helpless_geo_k: killed 12:18, summed hazard 1.17): per unit loss share of his body 0.5-0.85, below the law's 1.43, so not a calibration fault; he rides with six knight bodies in turn, each losing 25-39% against the wall by noon. 24 seeds with those three switches: English break median 14:57, William lives 41.7% (respite_report.md).
- [done 045b533] The archer-block jam (see the passage-of-lines item above).
- [done c2ad4f6] William's hazard: `chief_shield_k` now by the state of the press (household lets
  s = 0.23 of the blows through while the body holds, rising to 0.47 as it is overwhelmed, by morale band and push
  balance; both from the same law on winners' 4/58 and losers' 24/58 C-in-C deaths), `chief_post_k` (William
  `mounted`, posted among the knights, rides clear of a rout; a blow the household takes kills his horse under him and
  starts the rumour, WP II.18) and `chief_rumour_k` with the correction undoing the shock when he shows himself
  (WP II.17). Hastings 24 seeds: william_lives 29% -> 79%, Norman wins 10 -> 12, 64.6 -> 66.0. Pod A/B -0.8/-0.8/-0.9
  at 4/8/16 seeds (neutral), inv 0 on 15 x 4, audit drift_idle 0 -> 0. Adopted (all three 1; rally stays 0).
- [done 90ae6fb] `repulse_k` adopted: foot whose assault is beaten off, at under a quarter lost, not
  flanked, against an enemy holding its ground, falls back under control to the rally distance, re-forms and comes again
  (WP II.21 'sallies and different movements'; Hdt. 7.210-211). If it is caught, the recoil is a rout. Pod +0.2 at
  16 seeds, inv 0 on 15 x 4, audit unchanged. Hastings seed 1: routs (both sides) 75 -> 24.
- [done e6da88e] The drain-by-cause tables (`battlesim run` summary: "morale drained while engaged
  before routs") now count the per-minute terms only in ticks the body is in hand contact, shot at or hit. Before,
  they summed every idle minute: a body waiting on the Hastings crest drained its march fatigue (0.18 x 0.02/min) for
  hours, cancelled by recovery, and fatigue read as 37% of the English drain before routs (seed 1). It is now 6%.
  Losses, unanswered fire and the press are what break the fyrd. Diagnostic only; earlier tables in reports overstate
  fatigue and fear terms for bodies that stood idle.
- [done 1d362f6] The one-tick morale shocks are now in the drain tables: a leader's loss and the news of
  it (column "army"), and the reserve/elite-broken shock (column "contag"). W1's -0.15 at Hastings 10:15 was Gyrth's
  death: under army_news 0 every body of his command, at any distance, loses 0.15 x (1.3 - 0.6q). The sizes (0.3
  chief or leader killed, 0.15 subordinate, 0.25 fled, 0.05 wounded) are unsourced; noted in command.rs.
- [done 36acda3] `leader_news_k` adopted: a leader's loss reaches his men by sight and by word, not in
  one tick at any distance. Full to bodies that see where he fell within his aura radius, r/d beyond, and only when
  the word reaches them (d / courier) for bodies that cannot see it (Xen. Anab. 1.9.31: Ariaeus fled the moment he saw
  Cyrus fall; 1.10, 2.1.2-3: the Greeks on the other wing knew nothing until daybreak). Sizes unchanged. Pod
  -3.7/-2.2/-1.7 at 4/8/16 seeds, inv 0, audit no worse.
- [open] The leader-loss shock sizes (0.3 chief or killed, 0.15 subordinate, 0.25 fled, 0.05 wounded, x (1.3 - 0.6q))
  are unsourced. The sources speak against the 0.15 for a subordinate (Hastings: the brothers' wings fought on until
  the king fell; Leuctra: the Spartans fought to carry off Cleombrotus) but give no number. `army_news` (0.05 x
  standing) was WORSE alone (-53.4).
- [open] a1, the loss-rate morale coefficient (`m_loss_k` 0.03), is unsourced. morale_cohesion.md's 0.10 is its own
  suggestion, and its rate law is "my inference, not a published result". The sourced data are cumulative break
  points (ancient line 15-25%, Napoleonic 25-40%, Clark 40% mean). Hastings losses at rout p50 12-32% per seed. Marked
  in tuning.rs and morale_cohesion.md; no rate law to put behind a switch.
- [done 155b1e0] `mail_k` adopted: arrows against the housecarls' hauberks and kite-shield wall by energy and
  coverage (arrow_energy.md 5). Mail over padding is defeated at 80-120 J (Williams via Devereaux), the Norman self bow
  delivers 30-60 J [D], so an arrow defeats a housecarl only on the bare parts. The hauberk covers 0.66 and the wall's
  shields 0.79 from the front (Tapestry [S]). Front defeat 0.08 -> 0.16, rear 0.29 -> 0.34. Pod -0.6 at 16 seeds
  (Hastings only), inv 0, audit no worse.
- [done b99afd1] The shire fyrd's equipment is sourced in a Hastings-local type `fyrd_shire`
  (arrow_energy.md 6): Domesday Berkshire's one man from five hides at 20s for two months; Abels: mail only for 'men
  of substance', the typical fyrdman 'armed only with a spear and a shield'. No mail; round shields in the wall cover
  0.71 from the front. Arrow defeat front 0.27 -> 0.29, rear 0.50 -> 1.0. Hastings 16 seeds 63.3 -> 62.8 (noise),
  inv 0 seeds 1-4.
- [open] The English morale inputs are unsourced: fyrd quality 0.5 and discipline 0.3 (medieval.json), army
  experience 0.35 and motivation 0.85 (hastings.json). Hollister's select-fyrd argument (a better-armed five-hide man)
  was not read.
- [open] The Norman crossbow has no release energy (no 11th-century figure).
- [open] The adopted bronze rule (arrow_energy_k) takes a shield with no `shield_j` as pierced (`through` = 1), but
  arrow_energy.md 3 says the aspis stops the arrow. Check the Thermopylae/Marathon hoplites.
- [open] Hastings ends by about 14:50 in 15 of 16 seeds (repulse_report.md section 1). With the repulse, the English
  now break at about noon: the fyrd's front-rank fatigue goes 0.18 -> 0.84 in 20 min of melee and breaks blocks at
  about 12% loss. Correction: fatigue is not the cause (about 0.06 of W1's 0.71 fall; see the drain-table item);
  losses, the press and direct melee hits are. The fyrd surrenders follow those
  routs (horse near foot fugitives, the east end hemmed); a wall struck only in front is not counted cut off.
- [open] Hastings fidelity barely moves (+0.3 at 16 seeds on the pod) with William alive: the Norman win still needs
  the English collapse at dusk; Harold, Gyrth and Leofwine are killed in 0-8% of runs.
- [open] Hastings face3 16.4 -> 25.1% and Agincourt 8.3 -> 11.6% with the leader switches (audit 4 seeds, 300 s
  snaps): the Normans stand longer on the slope; not traced body by body.
- [open] Phase pass (circ_hastings_report.md, phase section): the first divergence is P2, 09:50-10:30. An east-wing
  fyrd body in Hold steps ~25 m down the slope and wheels (facing 180 -> 88-92, seed 1), is taken in the rear by
  the Flemish knights, packs (`packed` 1.0) and routs at 10:11-10:17 (seeds 1, 3); the line rolls up westward and
  the army breaks at 10:58-11:41 against 16:00-18:30. Drain shares over 8 routs: L 28%, U 26% (all `helpless_k`,
  not arrows: fire 0, can_reply true), X 16%, F 9%, S 8%, C 6%, A 4%, T 4%. Owners: facing/change of front (the
  wheel), the press (helpless_k on a wall still fighting back), a1 (unsourced; needs an engagement-duration
  breakpoint source). No fix landed.
- [parked: pod down] Two switches from the phase pass, both default 0, patches in /tmp/claude-0/dpm/pl_hold_station.patch
  and pl_helpless_geo.patch, waiting for the pod gate. (1) `hold_station_k`: the code path was barred_k/throw_close_k
  (tactics.rs bows_barred -> barred_act). The fyrd's thrown axes are barred within close_fire_m, and the closing
  rule walks a Hold body out of its slot onto the attacker (E5 left at 09:53, 22 m, then front_threat wheeled it,
  its neighbours no longer screening). With the switch, a Hold body of thrown-weapon foot receives an enemy in
  Attack mode at its station (WP sine procursu). Hastings seed 1: Hold bodies walking off their slot by 11:00, 13
  -> 2; Hastings 8 seeds local 63.1 -> 63.3, army break median 9810 -> 11370 s. (2) `helpless_geo_k`: helpless_k on
  the share of men within reach of blows (contact faces x melee_ranks over files x ranks). Hastings local 4 seeds
  62.5 (base 63.1 at 8; noise); seed 1 first rout E5 10:12 -> E3 10:41, seed 3 unchanged.
- [open] a1 against the breakpoint data: a1_breakpoint_report.md. The rate law integrates to a cumulative
  breakpoint of 21% from the loss term alone, inside the defender data (10-25%). The early Hastings breaks come
  from the other terms stacking on top and from the casualty rate (0.6-1%/min), not from a1. Helmbold R-772 full
  text not reachable (DTIC 403).
- [open] The feigned flights and the late-afternoon collapse after Harold's death. Check the timing against the
  WP Gesta and the Carmen.

### Cannae (77.8; eb95df5 16 seeds)
- [open, Codex 2026-12-12] Cannae seed 2 at `da8426a`, `skirm_advance_k=1`. At 2522 s Balearic slingers 6
  still list Hastati C 13 and 14 in contact with a 36.24 m minimum cell gap after movement. Check the
  gap at perception, before movement and after fitting. Use Velites 5 as the close-contact control.
  [Paired replay](audit/skirmisher_advance_report.md#cannae-after-the-velocity-correction)
- [open, cannae deep pass 2026-12-07; `near_level_k` landed at 0] QUEUE 18. The Libyan wheel's trigger had no bearing
  (`enemy_near` 200 m fired while the legions stood short of the Libyan front: s1 07:13, inner Roman lead edge 40 m
  short). `enemy_level` (new condition, read with near_level_k): Roman foot within 200 m AND level with or past the
  Libyan front, measured along the command's mean facing (Polybius 3.115.8 [V] 'had the Libyans on both flanks'; Livy
  22.47.7 [V]). Cannae's sourced_when uses it; at 0 it reads as the old enemy_near (eval --json Cannae s1-4 and three
  other battles byte-identical). 24 seeds fidelity / pass: base 76.2 / 64.9; near_level_k 1 76.4 / 64.2; klisis_k 1
  75.3 / 63.6; both 76.6 / 65.2: within noise, not flipped. With it k_libyan_w .28 -> .38, k_libyan_e .19 -> .34, but
  d0815_car_lib_w/e .44 -> .26/.32 (the wheel waits for a pocket that does not form). Root cause of the missing pocket
  is the frontal fight, not the geometry: s1 07:10-07:20 (BSIM_DEBUG_MTERMS) Hastati C 6 takes ~5x the casualty rate it
  gives (engaged strikers on the same contact width: Gauls 2.5/m in deep_mass at 0.8 m a file, Iberians 2.0/m, hastati
  1.1/m at the manipular 1.8 m file), front-band fatigue 0.10 -> 0.86 in 7 min (Gauls -> 0.58); it routs at 19% loss
  at 07:21 and the crescent centroid moves 170 m TOWARD the Romans by 08:13 instead of giving. Crescent depth and the
  Libyan set-back: no source gives either in metres (params/ground_given.md; Livy 22.47.7 'a little'), left unchanged.
- [open, frontage workstream 2026-12-07; `strike_room_k` landed at 0 (721116d), NOT flipped] The men who can strike
  along a metre of contact are limited by the room their weapon needs, not only by the file: striking files = width /
  max(file_w, strike_w) (UnitTypeDef::strike_w; formations_spacing.md 'Room to strike'). strike_w 1.8 m: sword and
  scutum (Polybius 18.30.6-8 [V]), the Spanish sword (3.114.2-3 [V]), the Gallic slashing sword 'requiring a long
  sweep' (3.114.3, 2.33.5 [V]; lower bound), the Libyans in Roman arms (3.114.1 [V]); spears keep their file (18.29.2;
  Vegetius 3.14-15 [V] 3 ft). Fatigue was checked: physio charges the fighting work per man in the front band
  (engaged_share x duty), not per striker; the Roman front tires faster than the Gauls through the load (28 kg vs 12 kg
  naked). Gate (15 x 24 paired): sum -3.3 (thr 16); Cannae 76.2 -> 76.8 (pass 64.9 -> 67.6: car_losses .042 -> .075,
  disposition 38 -> 47%, d0815_car_centre .66 -> .76; but Romans win 4/24, crescent_holds 1.00 -> .93, rom_losses .82 -> .61); Zama
  80.4 -> 76.5 (Roman losses 6.2% -> 2.7%, k_vets_fight .57 -> .28: every Carthaginian foot type at Zama is a sword type
  drawn at sword_order 1.0 m and now strikes with 1/1.8 of its files); the other 13 battles identical (no strike_w
  type); Hastings unchanged (no Hastings type has a sourced room; its 2.2:1 is per engaged man, not frontage).
  inv 0 on 15 x seeds 1-4. Realism --cells (Cannae, Zama s1-4, 120 s): overlap WORSE, Cannae 23.8 -> 36.7, Zama 20.9 ->
  26.1 (sum +18.1, 2se 8.6); face3, holes, xcross within noise; formation audit faults FAR .015 -> .020, MISFACED
  .037 -> .032. Three checks fail (Zama, the overlap audit, Hastings not up): not flipped.
  Sensitivity only (Polybius gives the Libyans Roman arms, so not a candidate): Libyans without strike_w, Cannae 78.2,
  Zama 79.0. Next: the packing half of the law. A sword body drawn closer than its room wastes men; Polybius 18.30.8
  says the Roman stands 3 ft from the next man 'if they are to be of proper use', and 15.14.6 has Hannibal's veterans
  'equal ... in arms' to Scipio's: draw sword_order at the strike room (1.8 m) so these bodies keep their strikers by
  a wider front (moves deployments: Cannae, Zama).
- [open, frontage workstream 2026-12-07 pass 2; `strike_room_k` 2 and 3 landed at 0 (390461c), NOT flipped] The packing
  half of the room law: 2 = a strike_w type takes each formed close-order formation at file = max(file_w, strike_w)
  (Registry::pack_strike_room; Polybius 18.30.8 [V] 'at least three feet from the man next him ... if they are to be of
  proper use'); spawn_fit_k deepens a body where its ground is shorter. t = 0: Zama's three Carthaginian lines close
  their intervals (veterans 33 -> 53 m bodies, 12 -> 13.5 ranks), Cannae's crescent keeps its ~1,010 m chord and stands
  ~48 deep (Gauls 45 m, Iberians 54 m deep on 18 m fronts); no t = 0 overlap. Gate (15 x 24 paired vs defaults): sum
  -0.0 (thr 16), Cannae 76.2 -> 78.3, Zama 80.4 -> 78.3, 13 identical; inv 0 (15 x s1-4); Cannae+Zama s1-4 realism
  --cells: overlap 22.4 -> 26.7 a battle (sum +8.7, 2se 7.5), blob at Cannae 27.1 -> 57.0 (500-man bodies 10 files by
  ~48 ranks), others noise; formation audit MISFACED .037 -> .025, FAR .015 -> .016. Not flipped: Zama down, overlap
  and blob worse. 3 = also one striking rank for those types (18.30.10 [V] 'the rear ranks can be of no help to the
  front rank ... in the use of the sword'); 24 seeds: Cannae 79.4, Pydna 85.4 (+2.1), Pharsalus 83.4 (+2.2),
  Cynoscephalae 74.0 (-4.3: Macedonians win 11/24), Zama 78.2; not flipped. Overlap rise found to be the Roman
  support lines' own pairs (Hastati-Principes, Principes-Triarii at Cannae; Principes/Triarii W-W, E-E at Zama, flat
  after the fight), exposed when the Carthaginian front strikes less, not the room law's geometry
  (formations_spacing.md 'Room to strike'). Next: (a) Zama's Roman dead (sourced ~1,500, Polybius 15.14.9; base 634,
  room+packing 403): the frontal sword exchange's lethality against sourced rates, not the frontage; (b) the Roman
  support lines closing onto the line in contact (Cannae) and the wing lines standing overlapped after the fight
  (Zama); (c) the blob test on a continuous crescent split into 500-man bodies.
- [open, frontage workstream 2026-12-07 pass 3; `reserve_foe_k` landed at 0 (90da1f7); no level flipped] The four
  blockers of pass 2, traced. (1) The support-line overlap was a harness artefact: snapshots without
  BSIM_SNAP_OUTLINE=1 left `realism_audit.py --cells` on box fits. With cells, Cannae+Zama s1-4, defaults vs level 2:
  overlap 0 -> 0, xcross 0 -> 0 (boxes 22.4 -> 26.7); inv agrees (friend_ovl 0). At Cannae the principes stand ~2 m
  behind the hastati, halted by them (no relief station by design: intervals closed, Polybius 3.113.3). (2) Zama's
  Roman dead (p50 634 at defaults, 403 at level 2, sourced ~1,500, Polybius 15.14.9) are short because the
  veterans' fight with the principes and triarii (15.14.5-6, 'for long doubtful') mostly does not happen:
  s1 at defaults, principes and triarii lose 0-13 men, the army rule breaks Hannibal's army at 09:05 (bad_frac .40,
  threshold .403) with the mercenaries and second line beaten, and the veterans rout with it; the principes' order
  waits on car_second 50% routed and fires at 09:08 (zd0830 principes/triarii positions 0/24 seeds). Also found: 15
  veterans trampled by their own elephants 07:12-07:22 committed the whole third line and zeroed the army rule's
  reserve; `reserve_foe_k` 1 (engaged by the enemy only) keeps it to 08:20, but Zama 24 seeds is identical to
  defaults (80.4). Polybius 15.13.7 [V]: when the second line threw the hastati into confusion 'the officers of the
  principes ... brought up their ranks to assist'; the principes are separate commands holding a move station, and
  the existing sibling relief (`relief_line_k` 2) gives Zama 81.1 (k_vets_clash .43 -> .64) but Roman dead 526,
  Cannae 76.2; with level 2: Zama 78.3, Cannae 78.3 (= level 2); with level 1: Zama 75.9 (dead 202), Cannae 76.8. The per-exchange inputs are not the gap: Roman
  casualties ~3x the dead (melee_kill with armour), so ~1,500 dead needs the veterans' fight. (3) Cynoscephalae
  under level 3: the Roman manipular copy strikes with one rank (2 at base) while the phalanx keeps its ranks, in
  every fight including the tribune's rear attack (18.26), where 18.30.10's reason (ten pike points in front) does
  not hold: Macedonian loss p50 78.9% -> 59.6%, Roman 13.7% -> 16.2%, wins 4 -> 11/24. (4) The Cannae blob at level 2
  is real (the ~48-deep packed crescent against Livy 22.47.5's thin centre), not an audit artefact. Next: the army
  rule's break of an army whose beaten lines stood before an intact, unengaged third line (Zama, Polybius
  15.13.9-15.14.6; morale workstream 2b), then re-gate level 2.
- [done this landing, cnw_] User: 'maniples lined up front to back, not in contact' (07:30 s1). Root cause found:
  the dressing window (half-depths + 10 m) took the line behind as line-mates for 58 m-deep maniples 62 m apart, so
  the hastati crept at the 15% floor (0.17 m/s) for 50 min and the principes/triarii walked into their backs; also
  Hasdrubal's first line of horse (0.2 -> 1.3 m/s). dress_line_k (default 1): dress only on the body's own drawn-up
  line (deployed_ahead). Exposed: the legions' 06:40 advance was [U]; now they close when the Roman horse is routed
  (Polybius 3.115.5, Livy 22.47.4 [V]). 15 x 16 -5.9 (thr 20), Cannae 78.8 -> 76.9 (d0700 horse clocks; battle
  ~20 min earlier), inv 0, audit holes better. Roman foot in contact 07:00-09:00 (s1-8) 0.219 -> 0.246; the
  contact-or-closed-behind 'mass' 0.476 -> 0.482. cannae_closeup_report.md
- [blocked lattice] The rest of the user's report is the rigid box: 54% of Roman foot samples 07:00-08:00 (s1) are
  marching/charging held by a friend > 30 s (median 378 s), maniples queued nose to tail behind the engaged ones;
  a 29 x 58 m box can neither compress (Polybius 3.113.3) nor merge into the mass the wings crowd into (3.115.7).
  Handed to the cell lattice with an acceptance measure (scripts/analysis/mass_contact.py; cannae_closeup_report.md 5).
- [open, cohesion owners] With the approach fixed the hastati are 'repulsed' at low loss minutes after contact
  (s1: 8 centre maniples 07:03-07:19) where Polybius has the crescent give way; this now sets how long the front
  stays in contact.
- [done (Cannae real-ground commit)] Real ground (GLO-30 on Kromayer's site, Schlachten-Atlas 1922 Blatt 6; terrain_sources.md
  Cannae). The Aufidus on the Roman right (Polybius 3.113.3, Livy 22.47.3) is physically impossible on this ground: the
  flank stands at 33 m, the cavalry ground at 33-42 m, the floodplain at 9-12 m, nearest river-level ground 555 m off.
  The channel is fitted to the 12.5 m contour nearest the Roman right (700-800 m off at the lines). 24 seeds 77.9 ->
  77.6 (noise; on 86b19ed 16 seeds 77.5 -> 77.8), Carthage 24/24; inv 0; audit no worse. Decomposition (16 seeds): flat+old river 78.1, real+old river
  77.6, real+Kromayer channel 77.8, real+fitted 77.8.
- [open, from the real ground] P2: without the river at the flank, `wheel_room_k` no longer holds the Roman flank
  squadron, which gives way at the first shock (06:55-06:58, seeds 1-3) instead of fighting it out (Livy 22.47.1-3);
  d0700_rom_cav_r 0.96 -> 0.85. The sources' box-in needs a site/lines placing where the river is at the flank
  (the Roman-right anchor is [U]; Kromayer puts it 'on the slope', the registered point is on the terrace top).
- [open] P3-P5: the real 1.2% rise toward the Carthaginians brings the Libyan wheel ~5 min and the Roman collapse
  ~13 min earlier and Carthaginian loss 0.044 -> 0.038 (history 0.116-0.162); counterfactual with the plane removed
  restores base. The low Carthaginian loss predates this (P4 item below).
- [done this commit] P2, the horse fight by the river ended in a minute (cav_decide's quick rule). `wheel_room_k`: a
  horse body with no free ground beside it as wide as its own front (Polybius 12.18.3) does not turn under the quick
  rule; the fight is fought out (Polybius 3.115.2-3, Livy 22.47.3 "hinc amnis, hinc peditum acies claudebant"). Roman
  equites 18 -> 8 deep (Polybius 12.18.3, 6.25), which leaves them ~3 m intervals by the river. Cannae 16 seeds
  63.6 -> 66.8, d0700_rom_cav_r 0.06 -> 0.91; pod A/B 24 seeds +0.1; inv 0. Hasdrubal's rear charge still early
  (z 2.5): the steps after the river fight fire off rout triggers; the Roman horse still lose by 07:10 at 2.5 to 1.
- [open] Deployment geometry (dh_ tested, not landed): the Roman foot narrowed to the gap between the Libyan
  blocks (1,012 m, 37 ranks at the Polybian 1.8 m file; Polybius 3.115.7-9, Livy 22.47.7) is neutral (16 seeds
  75.1 -> 74.8) and does not move the Libyan timings: the geometry is not what makes them early. It also falls
  below Goldsworthy's 1,050-1,500 m band. Note that Libyans E (x 3100-3230) overlap the Numidians' ground (x 3205+).
- [done (Cannae P3 trigger commit)] P3 trigger: `enemy_near` takes an optional arm filter (`kind`: foot, horse,
  chariot, elephant or artillery). The Libyan wheel now waits for Roman foot (Pol. 3.115.8; Livy 22.47.7), not for
  the allied horse that set it off at 06:57. 16 seeds 74.1 -> 75.7, Carthage 15 -> 16, Carthaginian loss p50
  8.7% -> 10.1%. The wheel still comes at 07:03-07:17, from the Roman end maniples that stand before the Libyan
  blocks (geometry item above).
- [blocked router passage] (push_order_k landed: maniples below cohesion 0.35 87/101 -> 49/99 of routs; the rest is fugitives standing inside the maniples, 68% of their order lost) P4: the Roman maniples rout at low loss before the crescent yields, so there is no pocket,
  the Libyan flank contacts come late or from the wrong side, and Hasdrubal's rear charge is late
  (k_hasdrubal_rear 0.06). Carthaginian loss is 3.7-8% against 11.6-16%.

### Austerlitz (77.5; eb95df5 16 seeds)
- [done a816a73, S6] The turn south (St-Hilaire, and Vandamme, who had no order) fires when the Russian Guard horse is beaten (Stutterheim pp. 111-112, 121, 124), not 'after 12:00': 24 seeds 74.6 -> 75.6, k_turn_south 0.33 -> 0.50 (austerlitz_hydaspes_leuctra_report.md 1).
- [open, S3 owns] The Allied left (columns 1-3) is routed within 5-15 min of the army break (11:33 on the new defaults) by the standing army drain (m_army_drain x demoralization ~1.0-1.8, every body at any distance), not by the French turn; Stutterheim p. 118 / Buxhowden's report: the left learned late and fought until ~14:00-15:00. break_word_k (the break by sight or the chief's courier) landed at 0: +0.4 at 8 seeds.
- [open terrain] Real ground built (GLO-30 on the scenario's own geographic frame, residuals 0-3 m; patch parked in
  /tmp/claude-0/dpm/terrain_austerlitz.patch): 16 seeds 77.8 -> 72.3, Allies win 2/16. Cause 1 (fixed behind sup_cycle_k):
  three of Przybyszewski's battalions stood in a sup_hold ring at the via point 08:10-09:05 and the column was caught on
  the slope (przybyszewski_late 1.00 -> 0.06); with sup_cycle_k 1, 8 seeds 74.8, 2/8 Allied wins. Remaining cause not
  found (French losses up: loss_french 0.97 -> 0.84; k_friant, dp_vandamme_climbing down).
- [done 746cd04] Valley fog to 09:00 (Stutterheim pp. 86-87); the 4th Column marches at 08:00 over the 3rd Column's
  night ground and through Pratze (pp. 97-99). Vandamme now meets Miloradovich at about 09:15-09:45 (k_vandamme
  0.18 -> 0.82), the counter-attack fails by 11:13, and the Pratzen is held (circ_austerlitz_report.md).
- [done this landing] P6: Vandamme holds the Stare Vinohrady once the 4th Column is beaten (Stutterheim p. 107: "did
  not disturb this retreat, and remained near Pratzen"). Before, Schiner's and Ferey's brigades followed the beaten
  column east to x 8600-9300 by 12:00. Rapp is sent when one battalion of Schiner's brigade is broken (Rapp, Memoirs
  pp. 61-62: "a brigade, commanded by General Schinner, had been penetrated"). 16 seeds 74.5 -> 74.9.
- [open] P6/P7 timing: the Russian Guard now strikes Vandamme at about 12:00 against 13:00 (k_rguard 0.16 -> 0.11), so
  Rapp's charge also comes early (k_rapp 0.31 -> 0.17). Stutterheim pp. 109-110 has the Guard first engaged with
  Bernadotte's columns at Blasowitz. The sim's Guard marches straight at Vandamme instead (order: attack vandamme
  at 11:20). Next: the Guard's axis by Blasowitz.
- [done this landing] P2: Friant's brigades arrive one hour later, so the head reaches Telnitz "towards nine o'clock"
  (Stutterheim pp. 86-87). k_friant 0.20 -> 0.57.
- [done this landing] P1: the 1st Column marches at seven "from the heights of Hostieradeck, by Aujest, upon Tellnitz"
  (Stutterheim pp. 74, 80): in column to Augezd, then on Telnitz once 30% of the column is there (the 30% is [U]).
  Its head now reaches Telnitz at 08:30-08:40, "above an hour" after Kienmayer's attack began (p. 85). Before, it went
  straight across the slope and arrived at 08:00. 16 seeds 76.0 -> 77.6; dp_col1_telnitz 0.49 -> 0.92,
  dp_telnitz_held 0.37 -> 0.88.
- [open, sources disagree] k_telnitz: the first contact is Kienmayer's Grenz infantry at about 07:30. Stutterheim
  (pp. 81-85) has his hussars reconnoitre "between seven and eight o'clock" before the attack on the hill and has the
  fight last "above an hour" before the column came, which fits 07:30. The grading's 08:00 is Wikipedia's. Left as
  is.
- [open] dp_col4_plateau: the grading's USMA-map position disagrees with Stutterheim by about 1 km; reconcile it.
- [blocked mechanism + map] The Satschan ice (p. 122: "frozen over, but not sufficiently so to prevent many from
  perishing in it"; the French artillery "vigorously plied the fugitives"). The source does not say roundshot broke
  the ice. The map has no pond, only marsh lines. Needed: a pond feature, ice that bears a body only up to a load,
  and drowning losses.

### Cynoscephalae (77.0; eb95df5 16 seeds)
- [done 402b61d] A 670 m gap between the wings: the head of Nicanor's column now forms beside the right as Livy's idle centre (33.9.4); the mercenaries are on the right wing (Polyb. 18.24.8). 16 seeds 68.8 -> 69.9, mac_breaks in window 6% -> 31%.
- [done 1d3d704] The Aetolian infantry was 7,000; now 6,000. Livy 33.3.9 reads *sex milia* in the Latin and Plut. *Flam.* 7.2 has 6,000; the 600 is a slip in the Roberts English (dp_, circ_cynoscephalae_report.md).
- [blocked router passage] (push_order_k landed; Macedonian order now lost to fugitives, 57%, and the breach, 30%) The early collapse now has a median of 10:25 (was 10:16; history 10:30-12:30). The remaining driver is P2: the Roman left routs maniple by maniple (08:56-09:48) instead of 'slowly retiring' (Polyb. 18.25.3), and Roman dead are 0.068 against 0.019-0.032.
- [open] The tribune's rear attack fires late or is declined (`k_tribune_rear` 19%); the Roman elephants rout against the left column (seed 1, 09:24).

### Waterloo (81.6; eb95df5 16 seeds)
- [done land cover outlines] Woods, villages and the Plancenoit churchyard traced from Craan's 1816 plan (archive.org scan with
  a WGS84 world file [V]) and placed by the DEM's own georeference (map_frame.py, outlines/waterloo.json): Hougoumont
  wood, the Bois de Paris (moved 1.1 km east: the old quadrilateral stood on Craan's 'Landes', heath), ten woods new,
  Plancenoit, Smohain; the no-op crops rectangle removed. On main 4cc964f seeds 1-16 81.75 -> 81.13 (Allies 16/16
  both); inv 0 seeds 1-4; audit seeds 1-4 within the spread (land_cover.md 7.6). Drops traced there: k_bulow_lobau
  16:34 -> 16:00 (Bulow's arrival points on the open Landes in sight of Domon) and dp_zieten_left 0.45 -> 0.20 (two
  Craan woods on his path, and Vivian's hussars standing in his way).
  [done 4cc964f] terrain.rs los(): cover of the viewer's ground type was skipped along the whole sight line (los_own_k).
  [open] heath ground type for the Landes: no sourced footing or sight effect found (Siborne p. 492 has the
  Lasne-Smohain plateau 'comparatively dry and firm', which is the ground, not the heath); not added. Frischermont
  chateau and garden (a strongpoint, Siborne p. 496: Hacke's detachment 'occupied Frischermont').
- [done Prussian arrivals] Bulow's 15th and 16th Brigades, guns and cavalry re-placed on Craan's road through the real Bois de
  Paris (Siborne p. 492 [V]: 'on each side of the road leading from Lasne towards Planchenoit ... the Artillery kept the
  road ... the Cavalry ... in rear of the Wood'; Craan 'Arrivee du 4me Corps Pruss. a 4 heures'); Zieten's corps on the
  road at Ohain (Siborne pp. 312, 508 [V]; Craan's 'Chemin de Wavre par Ohain'); both roads added. 16 seeds 81.13 ->
  81.67; inv 0; audit no worse (land_cover.md 7.7). k_bulow_lobau 16:00 -> 16:52 (history ~16:30).
  [open, Waterloo owner] Vivian's and Vandeleur's move to the centre when the Prussians came along the Ohain road
  (Siborne pp. 508-509) is not in the scenario: Zieten's column halts behind the 1st KGL Hussars (counterfactual with
  the move: dp_zieten_left 0.13 -> 0.28). [blocked source] The 13th and 14th Brigades and Pirch's corps on the same road
  need sourced arrival times (their 16:45-18:15 were made for the old place 1.1 km west; with them on the road 81.1 ->
  78.0): parked, dpm/wl_bulow_followers_road.patch. [open] P7b: the brigades leave the wood at forest pace and meet
  Domon 22 min late.
- [done terrain] Real ground (Copernicus GLO-30 warped onto the scenario's frame by six surveyed landmarks; Lion's
  Mound removed, the ridge soil cut for it restored [U]; terrain_sources.md). 16 seeds 79.6 -> 77.0. [open] The drop:
  d'Erlon's columns waiting at y 3300 stand on the real forward slope ~1,250 m from the Allied guns; once Charlet's
  tirailleurs break (11:34, seed 2) the 54e/55e column loses ~1,000 men standing before 13:00, Quiot halts short of La
  Haye Sainte and the heavies' trigger never fires. Check where d'Erlon's corps waited before 13:30 (Siborne,
  Houssaye) and roundshot lethality at 1,200+ m against a deep column; do not move it to recover the score.
  - [done graze_k, default 0] Roundshot per ball traced (graze_report.md): 3,024 balls on the 54e/55e at 1,000-1,600
    m in 86 min, 0.31 casualties a ball; von Decker's 1823 trial gives 0.4 a ball on a line on hard ground at
    1,130 m, so per-ball lethality is not the excess. `graze_k` (descent angle from the ball's flight with drag,
    von Decker's first-graze scatter, incidence + slope, burial on soft ground beyond the 9.4 deg ricochet angle)
    replaces the unsourced ricochet_wet_k 0.6 and gives the same 0.31 here. 15 x 24 -1.5 (not WORSE), inv 0, audit
    worse (idle_off, holes, face3): not adopted.
  - [open] The excess is volume: ten batteries (~74 guns) fire 1.5 rounds a minute at the one column from the moment
    it is inside max range (0.47 rounds per gun-minute on this target; the day's ~42,000 rounds by ~540 guns is ~0.16
    per gun-minute [S, unverified]). Needs sourced long-range rate (deliberate laying on the observed graze), sector
    fire / target distribution, and Wellington's orders on ammunition.
  - [done art_husband_k, adopted] Wellington's order "not to engage with artillery, but to fire only when bodies of
    troops came under their fire" and to economise ammunition (Duncan II App. A pp. 452-461 [V]) as doctrine
    `guns_on_troops` (british_line_1815): no counter-battery, and beyond effective range on troops not coming on
    the guns fire no faster than rounds left / daylight left. 54e/55e long-range losses 925 -> 27 (seed 1); Quiot
    reaches La Haye Sainte (k_quiot_lhs 0.07 -> 0.66); 24 seeds 77.5 -> 76.7 (not WORSE); art_fire_report.md.
  - [open] With d'Erlon arriving in order the heavies' trigger fires less (k_heavies 0.33 -> 0.08,
    union_destroyed 0.68 -> 0.27) and Wellington's losses fall (loss_wellington 0.70 -> 0.50): the trigger and the
    French grand battery's bombardment (no reserve-park resupply for guns in the engine) are next.
  - [done art_resupply_k, adopted] Royal Artillery reserve: a shot-out battery is resupplied by the reserve waggons
    coming up from Mont-Saint-Jean (Duncan II pp. 343-344, 435-438; Mercer I p. 265). 24 seeds 76.7 -> 76.3 (not
    WORSE), inv 0, audit better (holes 15.5 -> 12.1, face3 51.6 -> 45.4). French park: no source read (open).
  - [open, not re-keyed] Heavies trigger is on the sourced event (columns at the Wavre road hedge, Siborne ch. X):
    the columns stall and rout 40-80 m short of the road against the 1/95th skirmish bodies at y 2060 (seed 1,
    13:50-14:08). Check the 95th's posting against Siborne (sandpit and knoll by La Haye Sainte, not along Kempt's
    whole front). art_fire_report.md 7.
  - [done, landed after 8-seed audit: holes +0.07 +- 0.20 a seed, noise] 1/95th re-posted to Siborne's sand pit and knoll hedge: 24 seeds 76.30 ->
    76.25, k_derlon_ridge 0.65 -> 0.84, inv 0, audit worse (holes 12.09 -> 12.55, idle_off 1.14 -> 1.48). The
    columns then stop at Bylandt's brigade (exterior slope, y 2085), which stays Steady; in Siborne it gives way
    (pp. 396-400). [open] Bylandt's state / the low-loss break (owned elsewhere). art_fire_report.md 8.
  - [done, no data] Resupply for KGL, Hanoverian, Dutch-Belgian, Prussian and French batteries: the readable sources
    show none on the field (Rettberg shot out and withdrew, Siborne p. 542; the Guard battery shot out, Houssaye
    p. 234; French Grand Park behind Charleroi; Prussian park at Wavre). Aide-Memoire, Lachouque, Adkin unreachable.
    art_fire_report.md 9.
  - [done, data] Bylandt's brigade at its post-Quatre Bras strength, per battalion (De Bas & T'Serclaes de Wommersom III
    p. 96 [S]): 2,850 -> 2,696. 24 seeds 76.25 -> 75.65 (not WORSE), inv 0, audit seeds 1-8 within noise. It still
    holds: the columns lose ~1,720 to artillery vs ~2 in melee, and the grand battery fires elsewhere. [open] the
    Allied battery posts (evenly spaced at y 2020, unsourced) against Siborne pp. 351-352 [V]. art_fire_report.md 10.
  - [done, data] Allied batteries re-posted per Siborne pp. 351-352 (and pp. 377-378, 424; Mercer I pp. 296-297); Bijleveld
    split into its two 4-gun halves. 24 seeds 75.65 -> 79.47; k_heavies 0.06 -> 0.76, union_destroyed 0.28 -> 0.94;
    inv 0; audit: facing rates -5 pts, shape +1.81 (French cav_column at full strength, more exposure). [open] the
    battery list against Siborne (Stevenart, Hawker; Kuhlmann, Beane, Sinclair missing; guns per battery).
    art_fire_report.md 11.
  - [done, data] French grand battery moved to Siborne's intervening ridge, 600-800 yards from the Allied line, left on the
    Charleroi road (Siborne p. 384; Houssaye pp. 189-190): 24 seeds 79.47 -> 76.08 (not WORSE), inv 0, audit within
    noise. lhs_holds_midday 1.00 -> 0.41: the guns choose the nearest body and pound La Haye Sainte at 500 m (see
    the fire_on order, section 13). art_fire_report.md 12.
  - [done, adopted] art_objective_k + bombard order `fire_on`: the grand battery fires on the troops between it and
    Mont-Saint-Jean, per Napoleon's 11:00 order ("These twenty-four guns will fire on the troops at Mont-Saint-Jean",
    Houssaye p. 185). An order field, not doctrine: no general French target-choice rule found (Aide-Memoire, Adkin
    unreadable). 24 seeds 76.08 -> 79.12; lhs_holds_midday 0.41 -> 1.00; others identical; inv 0; audit within
    noise. art_fire_report.md 13.
  - [done, data] Grand battery re-timed: the corps 12-pdrs open at 11:50; the Guard 12-pdrs and the I Corps 8-pdrs open at
    13:30 (Houssaye pp. 189-193; Siborne pp. 391-392 has the 74 guns opening with the advance). 24 seeds 79.12 ->
    81.07; inv 0; audit within noise. Bylandt now gives way as the columns arrive (Shaken 13:55-14:05). [open]
    d'Erlon's attack at 13:00 against Siborne 13:30-13:45 and Houssaye ~14:00. art_fire_report.md 14.
  - [done, adopted sq_gap_k] cav_column drawn with the 12 m between squadrons (French ordonnance 1829 art. 811-818; the 1804
    text not found; British 1799 close column one horse's length, recorded): the Napoleonic library overrides
    cav_column with sub_ranks 2 and sub_gap 12. 15 x 24 sum -0.3; inv 0; audit shape Waterloo 5.66 -> 0.00, Austerlitz
    3.39 -> 0.01. The audit's 1.2 threshold matches the drill book and is kept. art_fire_report.md 15.
  - [done, data] d'Erlon's advance re-timed 13:00 -> 13:45 (Siborne pp. 391-392 ~13:30-13:45; Houssaye p. 193 ~14:00;
    Wikipedia ~13:30). 24 seeds 80.92 -> 77.12 (not WORSE), inv 0, audit better or within noise. The loss is in the
    Wikipedia-timed checks (dp_*_ridge at 13:55, derlon_repulsed by 14:45). [open, grading owner] reconcile those
    windows with Siborne and Houssaye. art_fire_report.md 16.
  - [done, adopted hollow_sq_k] Roundshot through a hollow square counts the two faces crossed (2n x lane / file_w), not
    the men spread over the hollow (about 2x for 4 deep). squares_hold_all 0.58 -> 0.81; 15 x 24 sum +0.5; inv 0; audit
    within noise. dp_donzelot_ridge 0.06 is the Wikipedia 13:55 timing against the sourced 13:45 start (grading owner).
    [open] a British close column (no British body uses cav_column; no per-army override). art_fire_report.md 17.
  - [done, grading] d'Erlon windows re-sourced from Siborne and Houssaye with the 1791 pace (65-78 m/min):
    dp_donzelot 14:01, dp_marcognet 14:04, dp_kempt 14:01, k_derlon_ridge 14:01 sd 25, k_quiot_lhs 13:33-14:17,
    picton_killed 13:36-14:26, derlon_repulsed 13:33-15:00. Waterloo 77.50 -> 78.07. [open, scenario] Siborne has the
    columns at the inner brow of the intervening ridge when the order came (p. 385); the scenario starts them 1,300 m
    out. grading/waterloo.md 9.
  - [done, data] d'Erlon's divisions move up at 12:45 to the inner brow behind the Grand Battery (Siborne pp. 385,
    391-392; Houssaye pp. 190, 193 agree on the place). 24 seeds 78.07 -> 79.63; inv 0; audit idle_off +0.30 (se 0.10)
    from post-charge cavalry and the LHS garrison facing away, not the moved columns [open]. art_fire_report.md 18.
  - [done, grading; adversarial review of 69d4d7a/97dd4d8] 69d4d7a's windows were start + distance / pace, the march
    model graded against itself, and credited Wikipedia's 1,300-1,400 m start to Houssaye. Regraded on attested events
    only: the advance ~13:30 (Uxbridge, Waterloo Letters No. 5 p. 8; Siborne pp. 391-392; Houssaye) to the repulse ~14:30
    (Siborne p. 435): k_derlon_ridge 14:00 sd 30, picton_killed 13:30-14:30, derlon_repulsed 13:30-14:45, k_quiot_lhs
    14:00-14:30; the four d'Erlon dispositions reported, not scored (no attested clock time). Same 24 sims graded three
    ways: 97dd4d8 is +1.53 (Wikipedia windows), +1.58 (69d4d7a), +0.94 (attested): not circular. Main 79.65 -> 81.09 from
    the unscored dispositions. [open] picton_killed 0.34 (killed in 1 of 24 runs), derlon_repulsed 0.77 (rout at 14:51),
    k_counter_charge 0.11, dp_union_charge 0.09. grading/waterloo.md 10.
  - [done, data; adversarial review of 6996cae] The corps 12-pdrs open at 13:30 with the rest of the grand battery: Houssaye
    (ch. III.iii) and Siborne (pp. 391-392) agree on ~13:30 for the whole battery; 11:50 is Lord Hill's time for the
    battle's first gun (Hougoumont), misattached by Wikipedia. 24 seeds 81.09 -> 81.31 (noise; adopted on the sources);
    squares_hold_all 0.69 -> 0.81. art_fire_report.md 19.
  - [verdict, adversarial review] art_objective_k (115d126) is compensating: its lhs_holds_midday 0.41 -> 1.00 was the order
    diverting the corps 12-pdrs from the farm in the hours they were wrongly in action (11:50); with the 13:30 opening
    the garrison holds at k 0 / 0.25 / 1 / 4 and with fire_on at the Allied crest (16 seeds 80.4 / 81.6 / 81.2 / 79.1 /
    82.1). [open] the guns still put ~120-145 casualties on the garrison by 16:00 (seed 1), unsourced; A/B k 0 vs 1 at 24
    seeds. art_fire_report.md 20.
  - [parked /tmp/claude-0/dpm/hv_art_*.patch, revert guard] art_husband_k split: ammo_econ_k (all guns, 0) + guns_on_troops
    as the no-counter-battery filter only; effective_range() merged. 24 seeds with it on: Waterloo 81.31 -> 81.29,
    Austerlitz 77.15 -> 76.86, Cowpens 69.90 -> 69.09; the French battery fires into 16:00-18:00 instead of falling
    silent at ~16:00. Not adopted ([U] for non-British armies; daylight horizon wrong for short battles). art_fire_report.md 21.
  - [parked, revert guard] art_resupply_k: one refill path (refill_wait), early return gated, a round trip, and a battery
    counts as shot out when its roundshot and shell are spent (with case left it never sent for the reserve: the switch
    was nearly inert). Consolidation bit-identical; round trip Waterloo 24 seeds 81.31 -> 81.14. Micro test
    battery_resupply.json in the patch. art_fire_report.md 22.
- [done efe031d] French rest; the rye crops; Bülow's entry through the Wood of Paris.
- [done 4c36dd1] Hougoumont's perimeter: the high brick wall and closed gates (Siborne pp.
  340-343). The French no longer walk into the compound (k_hougoumont_day 0.31 -> 0.55), but it still falls late in
  the day.
- [done this landing] P2 Hougoumont redrawn to Siborne's plan (Great Orchard east, wood south, hollow way north,
  buildings' north face closed), garrison in Siborne's places, Byng's battalions sent separately (Woodford west,
  Hepburn at 14:00 into the Great Orchard), and `edge_ground_k` (a wall holds a body's whole footprint). Neutral at
  16 seeds (76.5 -> 76.4). Seed 1 now holds to 19:16.
- [done this landing] P2: three of Hougoumont's walls and hedges were never on the map. The map paints a 10 m cell
  when the cell's centre is inside a feature, and a 4 m line on a cell boundary paints none. The lines affected were
  the garden's east wall, the buildings' west wall, the Great Orchard's east hedge and the hollow way. In seed 1 the
  100e Ligne walked into the garden through its east wall at 13:09. The lines are moved 5 m onto cell centres.
  hougoumont_held 25% -> 31%; 16 seeds 78.1 -> 77.7 (noise).
- [open] P2: with the walls in, the French get into the garden over its north hedge from the Great Orchard's north
  corner (seed 1, the 100e Ligne at 13:27). They reach the orchard before Hepburn's 3rd Guards are sent there at
  14:00, and the garrison is worn down by 17:53. Next: when the 1st Guards' light companies and Hepburn held the
  orchard (Siborne pp. 376-381).
- [done this landing] Thin map lines: `line_cover_k` paints every cell a line's centreline passes through (Amanatides &
  Woo 1987), so a wall, hedge, road or trench narrower than a cell paints whatever its offset. Every thin line on the
  15 maps is now 99-100% painted, up from 0% for Leuctra's trench and Hougoumont's walls, 38% for the hedge d'Erlon
  crosses, 60% for the Cowpens and Ohain roads and about 80% for most roads and streams. baea041's 5 m Hougoumont
  nudges are reverted. Pod 24 seeds +2.1 (neutral; Austerlitz +1.9). line_cover_report.md.
- [done this landing] P4 trigger: Uxbridge's sourced cause (Siborne pp. 406-412): d'Erlon's foot within 250 m of
  the Union Brigade, i.e. at the hedge. The order now comes at 13:42-13:44.
- [done this landing] P4 passage of lines: `horse_lane_k`. Formed foot opens lanes for its own horse going in to the
  charge (Siborne p. 414: "intervals were made for the Dragoons by the wheeling of companies; in others, by that of
  subdivisions or of sections"; p. 494). Waterloo k_heavies 0.41 -> 0.61 at 16 seeds. Pod 24 seeds -3.7 (neutral;
  Austerlitz -1.4, Hydaspes -1.1).
- [done this landing] P4 return: Kempt's and Pack's brigades go back to their line on the ridge once they have fought
  and d'Erlon's corps is half in flight (Siborne pp. 426-427: "Pack's and Best's Brigades closed to their right upon
  Kempt's ... the Knoll in front of Kempt's Brigade was again occupied by three Companies of the 95th"). Before, the
  13:30 attack order stood all afternoon and Pack's brigade followed the columns down to y ~3100. 16 seeds
  77.7 -> 77.9, k_cav_squares 0.57 -> 0.78 (Ney's horse meets the squares again).
  The trigger's "half of d'Erlon in flight" is UNSOURCED [U]: Siborne pp. 426-427 gives the return after the attack
  is beaten but no share. I found no source for the figure.
- [done this landing] P2 Woodford: only "four Companies of the Coldstream Guards" went down (378 men, 4 of the 9
  companies besides the light company already inside). They enter the farm over the garden's north hedge, and the
  rest of the battalion (472) lines new hedged west enclosures ("two inclosures on the west side, of which one served
  as a Kitchen Garden", p. 341; size [U]). Siborne pp. 381-382. Before, the whole battalion stood in column in the open
  west of the walls and lost 490 men in 20 min. 32 seeds 79.2 -> 79.6, hougoumont_held 40.6% -> 65.6%; k_cav_squares
  0.55 -> 0.44.
- [done this landing] P2 Hepburn's station: the 2/3rd Guards go by the hollow way to the Great Orchard's front
  (south) hedge (Siborne p. 435: "quickly established themselves along the front hedge of the Orchard"). Before, they
  stood in the middle of the orchard. 16 seeds 78.6 -> 79.2.
- [open] P2 Hepburn: in seed 5 the French already hold the orchard when he arrives at 14:20, so the battalion meets
  them at the hollow way and routs at 14:40. In Siborne (p. 435) the orchard was held only by French skirmishers, who
  "gave way". Next: the loopholed garden wall (loophole_k), which brings the east-wall flanking fire into the
  orchard.
- [done this landing] P2 loopholed garden walls: `loophole_k`. Hougoumont's garden south and east walls are
  `loopholed_wall`. A body within 15 m of one fires through it and takes its cover; the 15 m is [U]. The first Nassau
  battalion lines the east wall (Siborne pp. 343, 344, 380, 434). 16 seeds: k_hougoumont_day 0.07 -> 0.42 (the
  afternoon-long fight), hougoumont_held 62.5% -> 50%, fidelity 79.7 -> 79.8. Pod 24 seeds -0.1 (only Waterloo
  changes).
- [tried, not landed] Quiot at La Haye Sainte. Siborne p. 393 has one brigade of d'Erlon's left division attack the
  farm while the other "continued its advance on the right of the Charleroi road". The grading (Wikipedia) puts both
  brigades round the farm. Splitting Charlet (farm) from Bourgeois (on east of the road) scored 78.8 -> 78.7 at
  16 seeds: dp_quiot_lhs 0.30 -> 0.34, k_quiot_lhs 0.48 -> 0.49, k_heavies 0.75 -> 0.54. Neutral, and the sources
  disagree, so not landed (/tmp/claude-0/cw_quiot_split.patch).
- [open, pursuit owner] dp_union_charge 0.17-0.21 and dp_household_charge 0.30: the heavies now charge through the
  foot (horse_lane_k), but they do not ride on into the valley toward the Grand Battery. That is the pursuit after
  the charge.
- [open, possibly downstream] Casualty bands: Wellington's army 13.6% against 22-34%, and French captured 3.9%
  against 10-14% (0% of 16 seeds in band). Likely downstream of fights that are still too short: Hougoumont all
  afternoon (k_hougoumont_day was 0.07, now 0.42), Ney's charges on the squares (dp_milhaud_squares 0.06), and the
  pursuit, where most prisoners were taken. Not tuned.
- [done, re-checked] P9: at 16 seeds on 9e4da9a the Young Guard engages at Plancenoit in 87.5% of seeds
  (k_plancenoit 0.80, dp_youngguard_plancenoit 0.63, plancenoit_pruss 0.97). The fix was d179b0e together with the
  later horse_doctrine_k (the Prussian horse now charges Domon).
- [open] P6/P7 the Russian Guard's axis. Encoding Stutterheim pp. 109-110 (Bernadotte carries Blasowitz, then the
  Guard advances on his columns) scored 74.5 -> 72.1 at 8 seeds: dp_rguard_counter 0.55 -> 0.09, because the grading
  puts the Guard's counter-attack on Vandamme at the Stare Vinohrady (historyofwar) and Rapp's memoir has it fall on
  Schinner's brigade. The sources disagree on the axis. Not landed (/tmp/claude-0/cw_guard_blasowitz.patch).
- [done c9bbfa2] P6 Milhaud's form-up: Wathier, Delort and the Guard light cavalry are ordered at 15:10 to form
  in the hollow west of La Haye Sainte (Siborne pp. 443-444: "formed in successive Lines of Columns in the hollow
  space on the immediate left of La Haye Sainte"; points and hour [U]). Before, Wathier stayed east of the road and
  Delort 1 km back, so the first wave met the squares at 16:35. 16 seeds 79.4 -> 80.0, dp_milhaud_squares
  0.06 -> 0.13, k_cav_squares 0.42 -> 0.65, squares_hold_all 0.66 -> 0.69.
- [done this landing] P6 Guyot's station: the Guard heavy cavalry stood across the high road behind the Old Guard's
  battalions, so after its 17:00 attack order three of its four bodies closed up behind the standing Guard foot
  (sup_hold) and stood there for the rest of the day. Siborne p. 363: it "was stationed in rear of the Third Cavalry
  Corps" (Kellermann), in two lines sixty yards apart; the distance behind Kellermann is not given (183 m, as for
  the light wing [U]). 16 seeds 80.0 -> 79.8 (neutral), squares_hold_all 0.69 -> 0.78, dp_middleguard_attack
  0.45 -> 0.57, k_cav_squares 0.65 -> 0.53.
- [tried, not landed] P6 the Guard light cavalry's station: Siborne p. 362 puts it "about two hundred yards in rear of
  the Fourth Cavalry Corps" (Milhaud, east of the road); the scenario has it on the road in front of the Guard foot.
  Moving it (with Guyot) scored 80.0 -> 79.4 at 16 seeds, k_cav_squares 0.65 -> 0.47: it starts 1 km further east and
  reaches the hollow later. The 15:10 form-up time is [U], so the start and the hour must be fixed together.
- [tried, not landed] P6 renewed charges: rallied horse holds where it re-forms until a fresh order (rally_recharge),
  so Milhaud's rallied regiments stood from 16:50 to dark. A 16:30 renewal order with Kellermann's (Siborne p. 452:
  the 37 squadrons "combined with the force which had already attacked") scored 79.8 -> 79.4 at 16 seeds,
  dp_milhaud_squares unchanged (0.14). Siborne pp. 466, 469 have re-formed cuirassiers renew the charge with no
  order mentioned ("re-formed for another attack"; "having rallied, renewed their charge"): an engine question for
  rally_recharge (horse that re-forms near the enemy under an officer present), not data.
- [open] P6 Ney's charges, still short (dp_milhaud_squares 0.13). Trace in circ_waterloo_report.md.
  - Gunners: they stand at their guns, and the 1er Cuirassiers break there under canister. Siborne p. 444 has them run
    into the squares at forty yards. `gun_refuge_k` is parked until the pod is back (/tmp/claude-0/dpm/cw_gun_refuge.patch).
    Local gate: 16 seeds 80.0 -> 80.1, squares_hold_all 0.69 -> 0.75, k_cav_squares 0.65 -> 0.59; inv 0 on Waterloo
    1-4; Austerlitz identical (only Waterloo has the doctrine flag); audit seed 1 face3 14.35 -> 13.66, holes
    3.91 -> 4.56, idle_off 0.86 -> 0.73.
  - The Guard light cavalry is no longer held behind Kellermann since the 15:10 form-up (seed 1: in the hollow at 16:00
    while Kellermann still stands at y 3720).
  - Rallied horse holds until a fresh order (rally_recharge; see the renewal entry above).
- [done this landing] P7 root cause: the Allied doctrine's infantry `fire` style was given to all 32 bodies of
  Allied and Prussian horse, so the hussars sat at 150 m firing carbines and the heavies walked up without charging.
  `horse_doctrine_k`: formed horse keeps its charge (Siborne pp. 466, 494, 551, 637). prussians_arrive 0% -> 100%
  and 76.9 -> 78.2 at 8 seeds. Prince William's charge is now thrown back by Domon, as on p. 494.
- [open] Per-place ground wetness: the design is TOPMODEL eq. 87 (Tarboton 2003 ch. 6, after Beven & Kirkby 1979),
  local deficit = mean deficit - m (ln(a/S) - lambda), applied through `Terrain::move_cost`. Flat maps are
  unchanged because every cell sits at lambda. Not built: no measured m for the loess silt loam (Tarboton's
  m = 0.04 m is "synthetic, for illustration").
- [done this landing] P9 Plancenoit: Hiller's 16th and Ryssel's 14th go round Lobau's right on Plancenoit, Hacke takes
  the 16th's place against Lobau, and the Young Guard is sent at "about six o'clock" (Siborne pp. 495-499).
  k_plancenoit 0.06 -> 0.66; Prussian casualties into their band; 16 seeds 76.9 -> 78.0.
### Cowpens (71.7; 4e9700b 24 seeds)
- [tested, opt-in, Codex 2026-12-12] Seed 3 through battle end at `e17ea63`. With `withdraw_slot_k=1` the
  five companies in line initially withdrew correctly. Maryland/Delaware 1 then broke before contact at
  2422 s with 97 men, and two more companies later left. US wins both, fidelity 70.49 → 67.49. Trace
  the turn and morale drop at 2420–2422 s. [Full replay](audit/cowpens_retirement_report.md#seed-3-through-battle-end)
- [in at 0, cow3_] Deep pass 3 (circ_cowpens_report.md): the British companies break at 16-31% loss in hand contact with a militia that gives way before them; under contact_rec_k 3 a body at close recovers none of the loss drain even as the winner (s1 7th Foot coy 1: -0.035/min with the recovery withheld, never pushed back), so the at-close break point is (m0 - th)/(m_loss_k/m_loss_ref x sens) ~ 18%, against the sourced musket-era 25-40% and Babits (the British line went on with ~20% of its infantry down). `win_rec_k` 1 (only a body driven back loses the blows beyond recovery): Cowpens old defaults 67.2 -> 69.6, new defaults 69.9 -> 67.2 (British reach Howard 0.17 -> 0.75, but the American army breaks 5 -> 8 of 24 at 20% loss in contact); Waterloo -2.2, Austerlitz +1.0 at 8 seeds. Open: the company's oblique after the retiring militia across Howard's front (shot in flank by the right Virginians at 70-80 m, axis_keep_k's case); the American side's break at 20% in contact; then re-test win_rec_k.
- [gated, not flipped, cow2_] Deep pass 2 on the lattice (circ_cowpens_report.md, Deep pass 2): 24 seeds 67.1 on 4d200dd. First divergence 07:03-07:14 (s1): militia bn 2 retiring on its point behind Howard's left marches straight at Howard's line, its cells bend through the 17 m interval between Continentals 3 and the left Virginians (front 88-110 m) with a British company 1 m off it, and it routs at 07:14; bn 3 routs at 07:11 in contact. Drill (Reglement 1791 art. 583-594, 548-554; Dundas 1788 p. 134): a line is passed only through openings it makes. `retire_round_k`: an ordered withdrawal goes round the end of a standing friendly line without an interval as wide as its front. Alone neutral (24 seeds 67.2): the company re-charges the retiring battalion at the run every time the gap opens (charge loop, recharge_k). Gate retire_round_k + recharge_k + impact_rel_k (local 15 x 24, 9fd925a code on 4d200dd): +2.7 (thr 16), Cowpens 67.2 -> 71.4, Hastings -3.0; inv 0; realism --cells better on holes/rout_thru/spread/drift_idle/xcell but idle_off 4.12 -> 5.44, formation FAR 0.106 -> 0.121: audit not no-worse, so NOT flipped (flip patch dpm/cow2_flip_rci_parked.patch). Open: British companies still rout 07:06-07:20 on the loss drain at 16-30% loss (cohesion owner); bn 1 goes round Howard's right (the shorter way) where Morgan's plan says left.
- [done 5536105, switches at 0] Deep pass 2026-12-05 (circ_cowpens_report.md, Deep pass): 24 seeds 71.7 on 4e9700b; the British army breaks at 07:19-07:54 (median 07:28, history ~07:50-08:00), so every keyframe after 07:35 fails. First divergence: British companies rout 07:06-07:12. Charge loop found: a company crashes 25 times in 4 min into a militia battalion stepping back facing it (38-120 impacts a run). `recharge_k` (no new charge at the run on the body just struck within bout_lull_s; impacts 38-120 -> 6-14) and `impact_rel_k` (impact by closing speed) landed at 0; Cowpens neutral at 48 seeds. Open: the company still follows the militia east across Howard's front and is shot in flank (axis_keep_k's case). Gate recharge_k 15 x 24 local +2.6 (thr 16), inv 0, but Cowpens 71.7 -> 70.4 and the audit mixed (holes 1.02 -> 1.20): not flipped.
- [wip cow2_, cav_overlap_k at 0] Source for the overlap found: Warnery, Remarks on Cavalry (1798) [V], outflanking by extending the front beyond the enemy's ('outflanked them ... by half a squadron; fronted, charged, and dispersed them'). cav_overlap_k: in cav_decide the wider line's files beyond the other's front, up to its depth, add their weight. Cowpens 24 seeds 67.1 -> 70.0 alone, 72.7 with retire_round_k + recharge_k + impact_rel_k. Not gated.
- [open cd_] Washington's horse gives way to the 17th Light Dragoons in 6 of 24 seeds (s8: the British then win): `cav_decide` weighs only the men in the contact width, so 81 Continental dragoons on 41 m lose to 47 on 24 m (P 44 vs 47); the wider line's overlap onto the flank is missing (no rule found in Nolan 1853). Babits' 182 horse (vs 157) and a charge keyed to the 17th being engaged both tested, not adopted (circ_cowpens_report.md, Deep pass).
- [parked cd_] repulse_wd_k (/tmp/claude-0/dpm/cowpens_repulse_wd_parked.patch): seldom fires; British companies break with a flank threat or past 25% loss.
- [done land cover] Base open_woods (was grass): the field was open oak-hickory woods with little underbrush (NPS [S]); 32 seeds 68.4 -> 69.5; inv 0; land_cover.md 3.
- [done terrain] Real ground (USGS 3DEP bare-earth lidar on the low hill of Howard's line, map north = true 340 along
  the field's spine [U]; terrain_sources.md): 16 seeds 68.5 -> 69.5, Americans 12/16 -> 13/16; the British now
  advance 6-15 m uphill to Howard, the swale and Washington's second rise are in the data.
- [done a7d89e5] Every Continental rout came at cohesion 0.00 at 9-37% loss: militia fugitives running through Howard's 2-rank line zero its order (router_pass_k) and it never re-dressed, because cohesion regenerated only with no incoming fire. redress_fire_k: a halted body out of hand contact re-dresses under fire too (sergeants' work in action, Spring via warhistory.org [S]); local 24 seeds +0.6; Continental routs at cohesion 0 7/7 -> 3/8. circ_cowpens_report.md.
- [done d8e4571] The militia is pinned 20-25 m before Howard's front for 10-20 min (step-back 0 against his abutting bodies), routs or surrenders there and its losses break the American army (militia 138-161 of 177 lost or fleeing at 07:35; Howard 18 of 278). Howard's misread retreat itself is handled correctly. pedem_oblique_k: the 45 deg oblique step toward the retirement point when the way back is shut by a friend; local 24 seeds +1.7, `dp_militia_retired_left` 0.62 -> 0.77 (16 seeds). The westmost battalion still cannot cross 300 m of front: Howard's bodies abut (no battalion intervals), against the grading note's 'open files plus battalion intervals' (unsourced frontage). circ_cowpens_report.md.
- [done first_care_k, fv_] Engine: the opening-volley double count removed (engine-wide item above). Phase effect, pod 24 seeds: the British line now reaches Howard more often (`howard_contact` 0.81 -> 0.95, `k_line_howard` 0.42 -> 0.47, `k_71st_right` 0.44 -> 0.56, `k_bayonet` 0.44 -> 0.50), but the score falls 72.0 -> 68.2 and the British win 5 of 24 (was 2): once the lines meet, Howard's line sometimes collapses after the misread retreat (seed 1: Americans break 07:43). That is a masked mechanism (the cohesion collapse at low loss, co_ owner), not a reason to keep the unsourced factor. circ_cowpens_report.md.
- [done dcw_] Fresh phase pass on 11c84fb: the first divergence is the British companies routing one by one at 07:06-07:18 (p50 31-34% loss) before the Howard firefight; about 2/3 of their losses come from militia fire at 12-15% per shot (`first_volley` 2.0 x controlled 1.3, see the engine-wide item). Data: the rifle screen fires once, then withdraws (JAR [S]); 48 seeds 68.2 -> 70.4, us 38 -> 42 of 48; `k_line_howard` 0.29 -> 0.23 (circ_cowpens_report.md).
- [done retire_face_k + nobay_k 2, dm_] Fire-and-retire battalions reached by the bayonets retire as ordered, stepping back facing them until clear (Morgan: 'a Fire by Regiments retreating'). Pod 24 seeds -2.2 (Cowpens 73.2 -> 71.3, rest identical); 16 seeds on 2ece3be 71.3 -> 71.1; k_line_howard 0.31 -> 0.42; inv 0; audit better.
- [open, blocked cohesion at low loss] Next divergence after nobay_k: British companies rout one by one under the militia and rifle fire at low loss, so the line breaks before it reaches Howard (k_line_howard 0.62 -> 0.19). A fire-and-retire body stepping back facing while still in contact (nobay_k 2 faces about and is caught) needs a movement change.
- [done 9e98861] The British stripped of their packs; the 71st 150 yd behind the line.
- [done, docs only] Phase-by-phase pass (dp_, circ_cowpens_report.md; 16 seeds 67.0, us 16). P1 (the Legion dragoons drive in the screen, Tarleton p. 215) is missing, but an `attack` order destroys the riflemen (63.4), so it is not adopted.
- [done nobay_k, dm_] Men without bayonets do not stand in a bayonet fight: militia-British contact 17-184 -> 9-58 body-min (seeds 1-8); 16 seeds 72.2 -> 72.5, us 16 of 16 (circ_cowpens_report.md). Was: P3 is the first divergence that matters. The British charge the militia at 07:03, and battalions that have not yet fired both volleys are held in a bayonet melee for up to 20 min (60-250 body-minutes in 7 of 8 seeds) instead of Tarleton's 'after a short contest, were dislodged'. Needs: fire-and-fall-back bodies giving way before a charge, and foot without bayonets not standing in a bayonet fight.

### Thermopylae (80.1), Pharsalus (85.1) (eb95df5 16 seeds)
- [open, Codex 2026-12-12] Thermopylae seed 1, 07:20–08:59. Trace Immortals 6 and 7 each tick. Compare
  requested and final displacement with target gap, firing cone, ammunition and `idle_fire_s`. In separate
  fixtures unit 6 spent 542 s labelled Firing without shooting and 474 s Moving under 1 cm per tick.
  Check units 1 and 2 separately because their goals lay off-map. [Queue and controls](audit/thermopylae_queue_report.md#synthetic-check)
- [open mpa_ 2026-12-06, diagnosis] Pharsalus -3.1 under collapse_file_k (cgot gate): first divergence is the frontal fight at 07:36-07:38 in every seed (s1-4, dpm/mpa/ph): Caesar's FIRST-LINE cohorts that rout in hand contact lose more at the break (s1 Centre 1st line 16: 219 -> 202 men). 8-12 of Caesar's 32 first-line cohorts rout before 08:30 in both arms (cae losses at rout p50 25.5%); BC 3.93.1-3, 3.94.1: the first line sustained the fight and the third line relieved it, no Caesarian foot line broke. Points lost: pom_army_breaks +0.75, cae_wins +0.50, pom_killed +0.28; cae loss p50 0.19 -> 0.30. collapse_file_k bills correctly for a wrong rout: the fault is the frontal fight / line relief (circ_pharsalus_report.md 1), not the switch.
- [open phr_ 2026-12-06, traced; for the frontal-exchange/casualty owners] Pharsalus first-line routs (circ_pharsalus_report.md 'Why Caesar's first line routs unrelieved'): the relief never reaches them (s1: 626/650 checks 'no reliever behind' -- each Caesarian line is its own command; the third line's ordered relief finds no interval, cohorts deployed with interval = front 29.1 m). They break on the loss drain of the unrelieved frontal fight (Centre 1st 16: morale 0.86 -> 0.35 in 20 min, loss 0.012-0.018/min against rec 0.005-0.009). Counterfactuals, seeds 1-8, first-line routs before 08:30: base 56 (86.1, 8/8); relief_line_k 2 + relief_cover_k 1 (relieved body covered by the sibling line) 53 (79.5, 6/8); sup_quincunx_k 1 (second line in the intervals counts as support) 56 (85.5): relief cannot fix it; parked /tmp/claude-0/dpm/phr/relief_cover_sup_quincunx_parked.patch. Next: the exchange rate (Caesar's dead p50 1,215 vs BC 3.99's 200) and Pompey's closed 10-deep front.
- [done marsh] Thermopylae land cover: the marsh between the road and the sea through the pass ('to the east of the road
  there is nought but marshes and sea', Hdt. 7.176, Godley's Loeb p. 493 [V]) and a 30 m wadable shore on the sea's edge
  (7.223: 'thrust into the sea'). Re-gated at the lattice default (main 2e50635): 8 seeds 86.13 -> 87.99 (Persians
  win 7/8 -> 8/8); inv 0 on 15 x 1-4; realism audit --cells seeds 1-2 Thermopylae no worse (holes 0.155 -> 0.04,
  spread 8.35 -> 7.15, xself 0.47 -> 0.41, face3 5.70 -> 5.75 within the seed spread 4.9-6.6). land_cover.md 5.
- [done eecdf21] Pharsalus circumstances: Pompey's horse raw (experience 0.06; Plut. Pomp. 71.5, Caes. 45.3, Appian
  2.76); the 600 horse by the Enipeus cited to Frontinus 2.3.22. 32 seeds 74.0 -> 72.3 (noise). circ_pharsalus_report.md.
- [open terrain] Real ground built and parked (/tmp/claude-0/dpm/terrain_thermopylae.patch; terrain_sources.md):
  GLO-30 on Kolonos, the pass and the 480 BC sea lowered 20 m, sea at 0 m, the on-map Anopaia descent re-drawn as the
  walkable line to Alpenoi. 16 seeds 80.1 -> 75.1: Hydarnes leaves at the [D] 09:00 and his ten deep_mass bodies jam on
  the real 40% plateau edge, so he misses the rear and Leonidas survives. Open: the departure (Hdt 7.223.1: the descent
  was under way before Xerxes' attack) and a file column on mountain paths (movement).
- [done e03814a] Thermopylae circumstances: the whip-driven assault divisions (motivation -0.5; Hdt. 7.223.3, 7.103.4)
  with `driven_k` (the lash gives the will to close, so they go in and break sooner instead of standing off). 32 seeds
  78.6 -> 78.2 (noise). circ_thermopylae_report.md.
- [open] (push_order_k landed: Caesarian cohorts below cohesion 0.35 26/67 -> 1/63 of routs; they now rout on loss, 82% of their order lost to casualties; 24 seeds 71.0 -> 77.3) Pharsalus: the frontal exchange. Pompeian pila outnumber Caesar's 550 to 254
  (900 against 518 files on the same front), and Caesar's cohorts rout at about 21% loss in 20-40 min. The six cohorts'
  lines are broken through in melee with the horse (they hold in 19-25% of runs). Breach_once_k 0 gives 82 at 8 seeds.
- [open] Pharsalus: Frontinus' ten-deep lines (verified) and Plutarch's 'close array' (Caes. 44.7, verified) left
  unencoded. A close formation would double Pompey's files per metre; the frame or the depth stays open.
- [done 6a94009] Pharsalus: the routed horse rallied on the field and came back (no pursuit by the cohorts, rally after
  300 s). It 'made for the highest hills' (BC 3.93.5): command-level `refuge` for pom_cav. 32 seeds 72.3 -> 81.0,
  Caesar 14 -> 24 of 32.
- [done 547cc8f] Pharsalus: concealment behind a screen (`screen_k`: sight line blocked by the target's own bodies as
  high as the line; surprise x1.75 for 150 s, morale_cohesion.md 3). Pod 15 x 24 seeds -0.9 (neutral); Pharsalus
  81.0 -> 81.1, fourth_line_holds 38 -> 50%.
- [closed] Pharsalus: the pilum thrust. It gives no reach over the horse (2 against 2.5), and the refusals already emerge.
- [closed] Pharsalus: experience already feeds melee power (q += 0.2 x) and aim. No source gives a larger effect.
- [closed: sourced] Thermopylae: the low Persian melee lethality matches the sources (Hdt. 9.62.3, 9.63.2: unarmoured,
  unskilled, 'naked against men fully armed'). The Greek dead come from the hillock phase (7.225.3), which waits on
  Hydarnes' arrival (movement) and on Greek bodies routing instead of fighting to the end.
- [was: blocked engine] Thermopylae: the Greek dead are too low (median about 650
  against 1,700-3,300; Spartans 27-50% killed). Persian foot kill almost no hoplites in melee, so Leonidas' fall in
  the sortie (7.224) is rare (31-44%).
- [open, no source for a rate] Thermopylae: spears broken, fighting with swords (Hdt. 7.224.1).
- [done af83986] Thermopylae: Hydarnes' column reaches the rear. The attack is keyed on half the column arrived (7.225.1),
  not the first company; the via follows the path road to its end; pace quick (7.218.3). 32 seeds 77.7 -> 80.55,
  th_d3_hydarnes 19 -> 69%.
- [done a34abf0+40bdab3, switch off] Thermopylae: `last_stand_k` (doctrine flag, no rout, no surrender; Hdt. 7.220-225) is
  implemented and the scenario sets it on the Spartiates and Thespians. With it on, the archers reach the hillock
  (k_hill_shot 75-88%), but the Spartans survive (4-17% killed): arrows (protection 0.8 + shield) and Persian melee
  barely hurt standing hoplites.
- [in at 0, flip is a gate candidate] Thermopylae: `last_wounded_k` (acts only under last_stand_k): the wounded of a
  last-stand body that is gone at the end on a field the enemy holds are counted dead (Hdt. 7.225.3, 7.229-232 [V]).
  Both on: 15 x 24 +7.0 on 32bffa4 (Thermopylae 79.2 -> 86.2, spartans_killed 0.40 -> 0.88), but Thermopylae 8 seeds
  -3.2 on 3e0a4f1 (marsh: the last-stand bodies survive). Gate on current defaults; trace who kills the Spartiates.
  circ_thermopylae_report.md 14.
- [done shield_hand_k] Thermopylae: arrows into the flanks of a body with a shield side meet the shield only from that
  side (0.7), none from the unarmed side (Thuc. 5.71.1 [V]); the mean flank share is unchanged. Pod 15 x 24 seeds
  -2.4 (neutral), adopted. circ_thermopylae_report.md 9.
- [closed: no source] Thermopylae: exhaustion lowering the defence. Dunn et al. 2017 (PLoS ONE e0188675, boxing): the
  guard drops more under fatigue (24 -> 34 s a round), but defensive actions and the opponents' %Hit do not change
  significantly. Spear breakage: no rate in any source (7.224.1, 9.62.2).
- [closed: noise] Thermopylae: sweep +4.5 with nerve_once_k off and +4.0 with driven_k off (8 seeds). At 32 seeds
  nerve_once off is +0.45; driven off is -0.5 at 16 seeds. The latch cuts faltered charges (93 -> 83, seeds 1-6), so
  the driven waves go in (7.223.3). Both stay on.
- [open data] Thermopylae: last_stand_k stays off. Standing hoplites lose only 4-7% with all sourced mechanisms on
  (16 seeds, fidelity 77-76 against 80). What is left is the hoplite missile protection (Spartiate 0.8, allied 0.75,
  no source, above melee_armor.md 7.2: bronze 0.6, linothorax 0.4) and the archers' 167 m stand-off on the rear.
  Neither is sourced yet; 0.6 alone gives 8% killed.
- [done route_march_k] Thermopylae real ground: Hydarnes' jam on the plateau edge was a countermarch to the route's
  first waypoint and column slots laid off the road, not the frontage (16 m bodies, 34 m path). Bodies now join a route
  at its nearest leg and a column halts strung back along it. Local 15 x 24 +0.2, inv 0, audit mixed within noise;
  real-ground Thermopylae 75.5 -> 78.4 (main's ground 80.7: terrain patch still parked). circ_thermopylae_report.md 13.
- [open] Thermopylae: Hydarnes' departure from the sources (after the Phocians flee, ~06:45; Hdt 7.217-218, 7.223.1)
  scores 78.4 -> 68.6 on the real ground: the 550 m column arrives ~07:40. Needs the column's real length (a file
  column at the Anopaia's width; 10,000 men in file make a 3.5-9 h column), which needs a sourced path width.
- [done own_melee_k] Thermopylae: Persian archers 170-185 m back lobbed over their own engaged divisions and did
  300-600 of the Greek casualties before 10:00. Archers now hold when, by the engine's scatter, more of their arrows
  would fall among their own men locked with the target than strike it (friends ahead, across the line of fire).
  Local 15 x 24 +0.3 (Thermopylae +2.6, Agincourt -0.8), inv 0, audit no worse. circ_thermopylae_report.md 12.
- [done shield_stop_k] Bug in arrow_energy_k (found by the Hastings agent): a unit with no shield_j had its shield
  counted as pierced, so the aspis gave nothing against arrows. Fixed additively; pod 15 x 24 seeds -1.2, neutral
  (Marathon -1.4, Thermopylae +0.2). circ_thermopylae_report.md 11.
- [done arrow_energy_k; last_stand_k default flip pending] Thermopylae: hoplite missile protection derived, no longer guessed. Bronze is
  Williams' law x 0.67 (Matthew 38/72 J at 1/1.5 mm, Blyth 31-41 J) on a rounded plate, 0.8-1.5 mm thick. Persian
  arrows are 24-52 J at release, falling as exp(-r/340) (Blyth via White 2019, Krentz). Armour covers 0.42 of the
  man, the aspis 0.53 from the front. params/arrow_energy.md. Pod: arrows +2.4 (Marathon +4.6), last_stand on top
  +5.7 (Thermopylae 78.2 -> 83.9). Both adopted. Leonidas killed 94%; Spartans killed still 0.23
  (the 167 m stand-off and the hillock phase in 6% of runs).

### Zama (80.6; eb95df5 16 seeds)
- [open, dh_ searched] Laelius and Masinissa's return (pursuit ended by rallying the scattered horse): no quantifiable source found. Xenophon's
  Hipparchicus could not be fetched (Gutenberg 503, Perseus 500). Nolan (1853) gives pursuit distances of 5 to 75
  miles but no rally time. rout_pursuit.md already finds no hour-level rally time. Not attempted. The pursuit-return switches (wing/recall_rear/offmap/return_seen, fatigue_pursuit_k)
  are on branch dh_pursuit, all at 0, not adopted (wind too short, stamina too long).
- [open] P3, the first divergence: Masinissa beats the Numidian allies at 07:12 and is recalled at once to the
  nearest fight (k_cav_away 0.06: in contact with the Carthaginian foot for 57 min from 07:29). The beaten wing
  rallies 600-1,000 m back instead of being driven off the field (Pol. 15.12.5-6). Laelius never comes back
  on the rear at 09:30 (zd0930_rom_cav_l z 5). Every pursuit switch tried makes this worse (engine item above).
  The missing piece is the return's timing and target: the horse comes back "at the proper moment" after a
  long time (Pol. 15.14.7), which needs a rule for when the pursuit ends.
- [open] P6: Scipio's re-forming. The principes and triarii are still at y 1388 at 08:30 (zd0830 z 1.9), because
  the re-form order fires at 09:38, only after the second line is beaten.

### Marathon (84.3; eb95df5 16 seeds)
- [done land cover] The Great Marsh holds an open lagoon behind the beach barrier in 490 BC (Baeteman 1985, Pavlopoulos et al. 2006 [S]; Pausanias 1.32.7 [V]); 16 seeds 84.4 -> 84.3, inv 0; land_cover.md 3.
- [done 8bf1192] P2: the whole line closes (Hdt. 6.112-113). Each flip of a taxis' nearest enemy between two Persian
- [gated mpa_ 2026-12-06; keep_dress_k and sup_mutual_k at 0 (fb10286, d131853); with sup_cycle_k: 15 x 24 +4.6, inv 0, formation FAR 0.130 -> 0.112, realism holes 18.46 -> 20.01 (mixed): NOT flipped, patches parked /tmp/claude-0/dpm/mpa/flip_*.patch] The FAR rise under collapse_file_k (0.031 -> 0.162) is not the wheel: no Greek body is held while any Persian fights. It is the march to the ships: the "keep" order carries the pile the wheel made (athens_left slots within 27 m), then sup_hold rings (left 2 behind left 1 behind left 2; the centre taxis routed round the marsh blocked by bodies held behind it). s1-4 FAR/CLUT 0.194/0.117 -> 0.102/0.063 with all three. formation_audit_report.md 6.
- [open phr_ 2026-12-06, not flipped; supersedes the next phr_ line (below): its 's1-3 keep_dress_k is the hole-opener' and its idle_off lead did not hold at 4 seeds -- the Cannae examples are fugitives rallying under a general withdrawal] Realism audit at 4 seeds (--cells, d131853), base / sup_mutual_k + sup_cycle_k / all three: holes 20.32 / 20.48 / 19.94 (seed noise: s4 21.89 / 22.45 / 17.30, so the 2-seed holes rise did not hold and keep_dress_k is not shown to open holes); idle_off 4.14 / 5.01 / 5.21 (pair up in 4/4 seeds); drift_idle 16.57 / 17.37 / 16.50; spread 243.7 / 250.4 / 245.6 (noise); face3 301.0 / 300.8 / 305.9; formation FAR 0.127 / 0.103 / 0.113, CLUTTERED 0.055 / 0.044 / 0.045. The pair is not no-worse (idle_off, drift_idle): no gate, no flip. The open audit items for all three are idle_off and face3, not holes. formation_audit_report.md 6.
- [open phr_ 2026-12-06, not flipped] Realism audit 4 seeds (--cells, d131853), base -> sup_mutual_k 1 + sup_cycle_k 1: holes 20.32 -> 20.48 (neutral), idle_off 4.14 -> 5.01 (up in 4/4 seeds), drift_idle 16.57 -> 17.37, spread 243.7 -> 250.4 (seed noise +-30), face3 and rout_thru equal. Seeds 1-3 with keep_dress_k too: holes 19.73 / 19.82 / 20.81, so keep_dress_k is the hole-opener and the pair is hole-neutral. The pair is not no-worse (idle_off): no gate, no flip. Lead: s3 idle_off body-snaps Cannae 24 -> 114 (Hastati L 13, Principes L 10 Idle at -179 deg to their command 09:06-09:10), Hastings 48 -> 263 (Boulogne/Picard/Flemish knights 145-170 deg off at 10:03-10:05): bodies the halt rule held now go on and stand turned. formation_audit_report.md 6.
- [done, dm_, docs] Kill ratio checked (circ_marathon_report.md): the ~17:1 blow ratio is mostly armour against weapon (penetration 0.87 vs 0.18) and agrees with Hdt. 9.62-63 ('light-armed against hoplites'). The low Greek and Persian dead follow from the unbroken centre, not from the exchange.
- [done barred_k, dm_] Stuck states at a lunge's distance (circ_marathon_report.md P3). Persian blocks stood 'Firing' 3-8 m off with their bows barred (`close_fire_m`), and a taxis stood 25 min 'Charging' 8 m short beside its neighbour. Now line foot with barred bows closes to hand contact (Hdt. 7.61, 9.62; Agincourt archers, Curry [S]), and skirmishers step back to shoot again. Foot whose charge is held up by a neighbour runs at the enemy face before its own front, or stands down for a minute; a friend before its front is pressed on, not shifted from. Pod 24 seeds +0.4; inv 0; Marathon stuck body-minutes 568 -> 110.
- [done throw_close_k, dm_] barred_k (a) extended to thrown weapons. Line foot with javelins or pila standing a few paces from a formed enemy facing it (Cannae's Gallic companies 'Firing' at 4-5 m for most of the fight) now throws as it comes and closes with the sword: Caesar BG 1.25.2-3 [V, Latin] 'pilis missis ... gladiis destrictis in eos impetum fecerunt'; Polybius 3.114.2-3 [V, Paton] the Celts' and Iberians' swords. Skirmishers keep their stand-off. Pod 24 seeds -5.4 (neutral; Cynoscephalae -3.1); inv 0; stuck body-minutes Cannae 1715 -> 385, Pharsalus 1732 -> 628, Zama 743 -> 302. Open: Cannae audit holes 1.35 -> 2.32 and idle_off 0.49 -> 1.09 (seeds 1-4), not yet traced.
- [open, dm_] throw_close_k leaves Cannae's audit worse than throw_close_k 0 (whole-run holes 1.54 -> 2.42, idle_off 0.83 -> 1.14, 8 seeds). The Gallic and Iberian companies go in one by one, so the line ends the battle disordered: along the axis (a company up to 90 m ahead) and sideways (companies in each other's places, one 270 m off). The line then stands still from about 09:30 to 13:30. Tried, in /tmp/claude-0/dpm/dm_throwline_reform_wip.patch, none passing the audit: throw_line_k (throwers close as a line), and reform_k (foot on hold re-forms on its station after a minute out of contact, Polybius 15.14.1-3 [V]) both along the axis and to the slot. Re-forming to the slot deadlocks where companies have swapped places. Guard decision pending: throw_close_k back to 0. Done with this entry: a surrendered, gone or off-field body's contact list is now cleared (runs bit-identical; snapshots no longer show such bodies 'in contact').
- [open, dm_] Marathon centre, the depth question (Hdt. 6.111, 'few ranks ... weakest'; 6.113). The data matches the sources: 4 ranks, Persians and Sacae at quality 0.62, spara shields, the Persians' armour conflicting between 7.61 and 9.63, no sourced value for the sagaris. On those inputs the 4-deep hoplite line out-pushes (about 1.4:1, armour 1.275 vs 0.875 outweighing depth 1.78 vs 1.35) and out-kills (about 17:1) the 15-deep blocks, and its morale stays at 0.94-0.99. With barred_k the centre breaks in 25% of seeds. A sourced depth law is still needed (circ_leuctra_report.md 6-7).
- [done nerve_once_k, circ_marathon_report.md] P2: the whole line closes (Hdt. 6.112-113). Each flip of a taxis' nearest enemy between two Persian
  blocks re-rolled the charge nerve test (~7 tests per run-in, most taxeis faltered short); `nerve_once_k` keeps one
  test per charge run (circ_marathon_report.md).
- [blocked deep-column push; cohesion] P3, the first divergence: the Persians and Sacae never break the 4-deep
  centre (6.113). The 4-deep taxeis out-push and out-kill the 15-deep blocks (~13:1 per engaged man-minute); no
  missing sourced input. Greek dead 0.2% against 1.9% follows from it.
- [open] P4 (wings close on a centre that has gone inland) follows P3. Callimachus' death at the ships (6.114).
- [open] Persian foot bowmen under an attack order stand "Firing" at 3 m where `close_fire_m` bars their bows; a
  close-to-melee switch (Hdt. 9.62) was tried, did not move P3, and was not kept.

### Gaugamela (81.9; eb95df5 16 seeds)
- [done (Gaugamela real-ground commit)] Real ground (GLO-30 on the plain west of Tell Gomel, the northern hypothesis,
  Marciak et al., Remote Sensing 13 (2021) 904; terrain_sources.md Gaugamela). An even plain (26 m fall over 7 km,
  5-20 m rise toward the hills), replacing an unsourced 4 m ridge. 16 seeds 81.0 -> 81.9 (flattened counterfactual
  80.5), Macedon 16/16; inv 0; audit holes and idle_off better, face3_pct 34 -> 39 worse (sd 2.2).
- [open] `gap` 0.75 -> 0.58: mostly the ridge's removal; on the real ground the centre chariots re-charge through the
  interval at Simmias' right end at ~07:00, so the taxis' first contact falls before 07:15. The checkpoint takes any
  first contact; it should exclude chariots (grading item, not a sim fault).
- [done docs] Phase pass (circ_gaugamela_report.md): P1-P2 match; P3 chariots before the cavalry fight is
  Diodorus 17.58.2's order (Arrian has the reverse), so not a divergence; chariot attrition low (chariots_l 0.36),
  the javelin-men evade instead of meeting them (Arrian 3.13.5-6).
- [done 7a78a84] P4 root cause found in the orders, not target selection: the 07:00 "engage the Persian left
  as it rides round" order went to the whole right wing, so the Companions attacked a point 1.1 km east of Darius
  and were in the Persian left foot before the wedge order came. Arrian 3.13.3-4 sends Menidas, then Aristo's
  Paeonians and Cleander's mercenaries; the order now goes to those three. 32 seeds 81.9 -> 81.6 (noise),
  gau_d0745_mac_comp 0.42 -> 0.53, k_flank_guard 0.64 -> 0.65; inv 0 seeds 1-4.
- [done 178209e] P4 source pass (Arrian 3.11.3-7, 3.14.2 [V]): the centre's screen (elephants and chariots
  before the royal squadron, the Guard, Indians and Greeks around Darius) stands where Arrian puts it; the gap was
  where the Persian left's horse rode out. The wedge order now goes via the gap's inner end (4550, 1720) and then at
  Darius. 32 seeds 77.1 -> 76.6 (noise); k_wedge_darius 0.63 -> 0.67; inv 0 seeds 1-4.
- [open] P4: an ile is still turned by the Guard's deep foot beside Darius (horses refuse a deep mass); Arrian has
  the Companions and the Persian horse at close quarters (3.14.3).
- [open] P4: Mazaeus stops 600-1,000 m short of Parmenion's flank (cavalry envelopment).
- [open] P4b: the second line never faces about on the raiders (Arrian 3.14.5); an order was tried in the realism
  review and reverted.

### Pydna (88.1; eb95df5 16 seeds)
- [done land cover] Sea, Kitros lagoon, low shore and a wadable sea edge traced from the real ground's contours (Livy 44.42 [S]: the beaten foot fled to the shore and into the water); light woods only on dry ground. 16 seeds 87.5 -> 87.8; inv 0; land_cover.md 3.
- [done terrain] Real ground (Copernicus GLO-30 placed by Hammond's 1984 initial front as redrawn by Morelli 2021 fig. 7:
  Romans west on the slopes below Kitros, Macedonians east, between the Alkovitsa and the Agios Dimitrios; map north =
  true 116.6; terrain_sources.md): 16 seeds 87.2 -> 87.5, Romans 16/16. [open land cover] the sea and the Kitros
  lagoon (15% of the map, its north-west) carry no feature.
- [done (Pydna fought commit)] The phalanx's advance waited on `engaged rom_guard` after 15:20, a moment-to-moment
  melee state. Once the Thracians evaded and closed again it fired at 15:56, so the 15:50 positions failed. The
  sources' cause is that the river fight has been joined and has spread (Plut. Aem. 18.1-2, 18.5-8; Livy 44.40.9).
  This is now the new latched condition `fought` (the guard has been in hand contact). 15:20 is kept as the design
  earliest time. 16 seeds 83.6 -> 87.2, pd1550_mac_* 0.76 -> 0.95, k_phalanx_pael 0.85 -> 1.00; inv 0 (dh_).
- [done docs] Phase pass (circ_pydna_report.md): the win, the collapse after the gaps and the picked men's end
  hold for the sourced reasons.
- [open] P3, the first divergence: the Paelignians lose under 1% against the sarissae and do not fall back toward
  Olocrus (Livy 44.40.7-8; Plut. Aem. 20.1-5). Cause: `standoff_k` scales the hedge's blows by the shorter
  weapon's reach factor from the first moment of contact, so a body that rushes in is treated as one standing off
  at the points. Tried `rush_k` (standoff only after the body has given ground before the hedge, `pedem`): 16
  seeds Paelignian dead 0.4% -> 1.1%, but Roman dead 1.0% -> 3.7% (the legions are speared too) and Pydna 87.6 ->
  86.5; not kept (patch /tmp/claude-0/dpm/rush.patch). The rush with Salvius' standard needs to be told from the
  legions' approach (an impetus or charge measure), and Roman dead are already 3x Livy's from elsewhere.
  Second try (rush only for a body that came onto the hedge at the charge, latched until it gives ground; and the
  Paelignians' order at the run, Plut. Aem. 20.2 "rushed upon the spot"): no effect, 8 seeds pael_hurt 0.011 ->
  0.005. The Paelignians' charges at the Agema falter at the hedge (resolve_charges: hedge 2.5, p_falter 0.66-0.87),
  so they never come in at the charge; they reach the phalanx ~16:10, not 15:50. Not kept (/tmp/claude-0/dpm/rush2.patch).
- [blocked pursuit/casualties] Roman dead 1.9% against 0.3% (Roman maniples rout inside the gaps); Macedonian dead
  half of Livy's.

- [done this commit] P3 charge on the thrown standard: `standard_k` (Frontinus Strat. 2.8.1-5, Plut. Aem. 20.1-2):
  a charge under an order with `standard_thrown` does not falter; the Paelignians' order carries it, at the run.
  Pydna 16 seeds 88.2 -> 87.7 (noise); inv 0. Paelignian dead unchanged (0.4-1.6% against 4-10%): the hedge's kill
  rate on men inside its points (blow 0.015, pen 0.33) is 5-10x short; `rush_k` (latched on a pressed-home charge)
  left off.
### Agincourt (82.6; eb95df5 16 seeds)
- [done terrain] Real ground (Copernicus GLO-30 on the traditional site; terrain_sources.md): 16 seeds 86.0 -> 84.4,
  English 14/16 both; inv 0; audit no worse.
### Agincourt (86.4; a087603 16 seeds)
- [open mpa_ 2026-12-06; lull_lock_k tried, parked /tmp/claude-0/dpm/mpa/lull_lock_parked.patch] Agincourt -2.2 under collapse_file_k and -6.4 under respite_k + lull_hold_k. The outcome is bimodal by seed: French break ~11:35 -> English losses 0.07-0.10, ~12:20 -> 0.20-0.28 with the flank archers routing; collapse_file_k moves seeds between the modes (fr_breaks +0.68, en_win +0.39 points). The respite drop traced (s3: French win, English 0.89 lost): the King's battle (centre) 1, out of contact in a lull 11:04-11:12 2-9 m from the Constable's vanguard with its lull timer run out, is charged by Alencon's main battle 3 and breaks before contact at morale 1.00 (asp Rear, p_break 0.08, roll 0.07); the base keeps it in melee. Pre-contact tests on English bodies s3: 50 -> 101. combat.rs 'locked' judged the lull by the timer; lull_lock_k (judge the lull by the ground: formed enemy foot within bout_step_m of foot that has fought) does not stop the French wins, seeds 0-7: base 82.1 (en 7/8), respite+lull_hold 78.6 (en 5/8), + lull_lock 79.8 (en 5/8); lull_lock alone 81.5. The s3 path is one of several; the rest of the respite drop is open.
- [done this commit] plate_mm and blow_j moved from the generic men-at-arms types to dated `_1415` types (full
  harness complete by about 1420: Met essay, Blair [S]); Agincourt uses them; runs byte-identical (eval --json, 15 battles x seeds 1-4 at the lattice default, vs ac9e27d);
  generic types (tests/archers_behind_foot) fall back to the protection table.
- [done docs] Phase pass (circ_agincourt_report.md): P1-P4 and P6 match; mud, stakes and the press carry it.
- [done 1efc607] P8: the English hold the field once the van and main battle are beaten (Gesta ch. 13;
  Monstrelet): the archers walk back to the line of the press instead of following the fugitives 450 m out
  (disp_en_1230 0.15 -> 0.65).
- [done no_pursue_k] The engine cause: `"pursue": false` meant the same as no word, so the army's 'limited'
  doctrine sent the archers after the routed, and an attack by name kept re-aiming at the beaten command's rallied
  remnant 800 m off. `no_pursue_k` makes an explicit no-pursuit order bind as 'never' and keeps the last stations
  once the named enemy is half fled. Without the P8 orders disp_en_1230 0.17 -> 0.41; with them 0.77: the orders
  stay (the archers still go out at the main battle and Marle's charge, legitimately, and return to their own
  stations, not to the press line). A/B +5.2 at 24 seeds (Pydna +4.4).
- [open] P5: the wedge archers are in contact from the van's arrival (10:57), not after their arrows are spent; a
  reading of where the wedges stood.
- [blocked cohesion/army break] P7: Marle's 600 break on the way in and never make contact.
- [done bfff2ee] Removed the longbowman's `bonus_vs {"exhausted": 1.8}`: dead data (no unit has an
  "exhausted" tag and no state maps to it) and an unsourced constant; behaviour unchanged.
- [open] French dead 14% against 30-50%. Seeds 1-3 on 7a78a84: French killed 1,550-3,273 (12-25%), by cause fire
  1,400-1,490, crush 800-1,500, pursuit 270-740, melee only 130-210; dispersed 6,100-9,900 (leave the field). In
  the press the English lose more per engaged man-minute (0.010-0.011) than the French (0.004-0.007), though the
  French came on exhausted through the mud. Leads: melee kill rate against exhausted, packed men-at-arms (the
  archers' mallets on men who could not raise their arms, Monstrelet); the killing of the prisoners (not modelled);
  the main and rear battles dispersing before they are cut down. Not started.
- [done 0df96fd] `plate_blow_k`: hand blows against plate follow Williams' energy rule (55/110/175 J to defeat
  1/1.5/2 mm, E = 55 t^1.67; sword or axe blow 60-130 J, two-hander to ~200 J): a sword or axe defeats a 1.5-2 mm
  harness 5% of the time (design table 0.19-0.26), men-at-arms with two-handers 42% (0.51). Pod 24 seeds +0.7
  (Agincourt 86.3 -> 87.0, nothing else uses plate). 16 seeds: French dead median 14.8 -> 16.2%, losses p50
  26.1 -> 28.2%, English 4.2 -> 4.0%. melee_armor.md 7.2a.
- [done ff1e25c] `blow_fatigue_k`: fatigue now takes at most 5% of a man's killing power (1 - 0.05 x fatigue, was
  the design 1 - 0.6 x fatigue): punch force -4.26% in boxers brought to RPE >= 18 (Bioengineering 12:1355, 2025),
  no decrement over bouts (Finlay et al. 2023 meta-analysis). Pod 24 seeds +12.1 (thr 16): Pharsalus +6.6, Leuctra
  +6.7, Hastings +1.3, Agincourt -2.0, Cynoscephalae -2.0, Hydaspes -1.4; inv 0 on 15 x 1-4; audit drift_idle 0.00 ->
  0.01. Agincourt: the French, coming on spent through the mud, now strike nearly as hard as fresh men; the
  sources' "could scarcely lift their weapons" is left to the lulls and the duty cycle. melee_armor.md 7.5a.
- [done docs] Harness weight: Williams' "seldom more than 15 kg" is below every weighed original field harness
  (16-26 kg + helmet 2-4: Met, Blair c. 1450 25.9 kg, Savage and Hall 26-32); Askew's 30-50 kg is replica armour with
  its arming doublet. With doublet and weapons 27-36 kg: `load_kg` 30/32/34 kept. melee_armor.md 7.2b.
- [open] French dead, sources read (Gesta c. 13, Southampton translation [V]): "as soon as they were laid low on the
  ground, [they] were instantly consigned to death, either by those who laid them low or by those that followed
  them"; the living fell on the dead and "those falling upon the living were killed"; after the fight the English
  separated the living from the dead in the heaps "to keep them ... as slaves" (then the prisoners' killing). Seed 1
  by cause (French): fire 1,471 casualties of which 368 killed (kill share 0.25), crush 1,433 (all killed), melee 157
  (0.44), pursuit 554 (0.45). The mechanism the Gesta names (men laid low are finished off where they lie; the
  heaps) is in the engine as press_k's kill share and the crush; what has no measured rate is a knock-down through
  undefeated plate, and the share of the arrow-wounded left lying in front of the line who are then killed. Not
  modelled.

## Held-out battles
These are agent-run only; the main session never reads the held-out files. Scores at a087603 (8 runs each, mean
68.4; was 74.2): Adrianople 89.6, Carrhae 73.7, Leuthen 71.1, Rocroi 56.2, Bannockburn 51.5. Do not tune to them; they check generalisation.

## Local gate results, 2026-12-03 (pod down; 15 battles x 24 seeds, inv 15 x 1-4, realism audit)
- [parked] gun_refuge_k (cw_gun_refuge.patch): Waterloo 24 seeds 79.9 -> 79.6 (-0.2, neutral); inv 0; audit worse on Waterloo seeds 1-4: face3 12.23 -> 13.68, idle_off 0.56 -> 0.81 (holes 4.53 -> 4.48). Fails "audit no worse".
- [parked] hold_station_k (pl_hold_station.patch): 15 x 24 +0.5 (Hastings +0.6, Zama -0.8); inv 0; audit worse on Pydna seeds 1-4: holes 2.31 -> 2.95, face3 5.97 -> 6.51, idle_off 1.17 -> 1.44. Fails "audit no worse". The Hastings walk-off it fixes comes from throw_close_k; setting throw_close_k to 0 is the simpler root fix.
- [parked] helpless_geo_k (pl_helpless_geo.patch): 15 x 24 -5.9 (Leuctra -1.7, Zama -1.7, Agincourt -1.3, Thermopylae -1.2); inv fails on Zama seed 1; audit face3 51.7 -> 59.1. Fails.
- [parked] depth_phys_k (on main at 0): 15 x 24 -7.7, Agincourt collapses 86.6 -> 76.9; spread 272 -> 299. Fails.
- [parked] rear_hold_k (rear_hold_k.patch), alone and with depth_phys_k: audit face3 51.7 -> 70.3 / 72.6 on seeds 1-2; A/B stopped early on that. Fails.
- [deleted 2026-12-09, C6: superseded by lat_lean_k + pack_push_k] support_push_k (on main at 0; default flip, rebased by hand, in /tmp/claude-0/dpm/held/support_push_k.patch),
  re-gated on 32bffa4: 15 x 8 -11.9, x 16 -5.7, x 24 -1.1 (thr 16). Cannae 78.2 -> 79.1 (+0.8; was +2.2 on the pod at
  60bb85a), Hydaspes +1.3, Cynoscephalae +1.0, Marathon +1.0; Leuctra -2.8, Cowpens -1.4, Pharsalus -1.2. inv 0 on
  15 x 1-4. Audit seeds 1-2 summed: face3 292.8 -> 288.5, idle_off 7.50 -> 6.95, drift_idle 0 -> 0, but holes 21.40 ->
  22.42 (Pydna s2 1.72 -> 4.05, Austerlitz s1 1.65 -> 3.23) and rout_thru 0.03 -> 0.09 (the pod gate also saw
  rout_thru 0.00 -> 0.23). Fails "audit no worse" on holes and rout_thru.
- [parked] eleph_crew_k (on main at 0; default flip in /tmp/claude-0/dpm/held/eleph_crew_k.patch), re-gated on 32bffa4 with
  loose_gw_k on: 15 x 24 +1.4 (8 seeds -1.0; Cynoscephalae +0.6, Hydaspes +0.5, Zama +0.3, Gaugamela +0.1, rest 0); inv 0
  on 15 x 1-4; audit seeds 1-2 summed: face3 292.8 -> 284.2, drift_idle 0 -> 0, overlap 0, but holes 21.40 -> 22.21
  (Gaugamela s2 2.03 -> 3.29, Zama s2 0.54 -> 1.69) and idle_off 7.50 -> 8.93. Most of the idle_off rise is Hydaspes s2
  (0.28 -> 1.69): the elephants hold, the fight runs to 16:00 instead of ending about 09:35, and the Hypaspists and
  Companion ile 7 stand idle facing away from their command's mean facing for six hours after it (73 and 67 of 184
  samples). Fails "audit no worse", as gun_refuge_k did. Next: why the Macedonian bodies stand stale-faced once the
  Indian army is gone, and why the fight runs on to 16:00 in s2.
- [kept at 1] throw_close_k -> 0 re-tested on 7070e87+ (local): 15 x 8 seeds -1.4 (Zama -1.5, Pydna +0.7); audit seeds 1-2 mixed: holes 21.38 -> 19.96 (Cannae -1.35, as expected) but face3 51.72 -> 54.22 and idle_off 7.48 -> 9.54 (Pydna +2.80/+1.93: throwers stand idle again). Neither state passes "audit no worse" against the other, so the default stays 1. The real fix is still a thrower rule that closes as a line and re-forms after the fight (parked dm_redress_wip.patch) and Hold bodies receiving the attack in place (hold_station_k, parked: audit worse on Pydna).

## Adversarial re-gate of hillclimb_review.md items 2, 4, 5, 8, 9 (av_, 2026-12-04; pod down, local one.sh)
Report: docs/research/audit/adversarial_regate_report.md.
- [done] Held-out contamination noted in heldout/README.md, heldout/results.md and README: Carrhae, Adrianople,
  Leuthen and Bannockburn were used to adopt or design changes or edited in the main loop (9371813, 938d577, 1f99e92,
  bb2180c, e6af7e8, 6439264). Their scores are no longer clean held-out measures.
- [done] Austerlitz: Vandamme holds the Stare Vinohrady on Stutterheim's condition (the French in possession of the
  heights, zone staro_vinohrady), not 'col4 30% routed' [U] (3dac841). Sweep of the old threshold at 16 seeds:
  0.1/0.3/0.5/0.9 -> 77.06/77.14/77.27/75.23. Zone condition 77.80, fr 16/16; inv 0 on 1-4.
- [done] Horse-archer set C (9371813) and loose_max_w 250 (938d577) re-gated on the 15 training battles only, 24
  seeds, one binary: set C off -> +1.7 (threshold 16; Gaugamela +1.3, Cynoscephalae -1.2), loose_max_w 0 -> -0.6.
  Neither default is worse on training: both kept. Their held-out gains no longer count as evidence.
- [parked dpm/av_first_break_k0.patch, guard until Dec 5] first_break_k 1 -> 0 (b923a46). 15 x 24: 21 runs end with
  both armies broken, none at Hydaspes; the old zone/loss rule gives the same victor in 20; in the other (Hastings
  s19: Normans broke first, held the field) first-break names the English. The 9 unhistorical double-break victors
  (Agincourt 3, Cynoscephalae 3, Pharsalus 2, Cowpens 1) are sim divergences, not a verdict-rule question.
- [parked dpm/av_redress_fire_k0.patch, guard until Dec 6] redress_fire_k 1 -> 0 (a7d89e5): compensating and now
  obsolete. Cowpens 16 seeds 68.3 -> 72.2 with it off (us 12 -> 16 of 16), 15 x 24 +8.4 (threshold 16). Open: the
  router-pass share zeroes a 2-rank line in one passage (penetration / depth), and no source for a dressing rate
  under fire was found; needs inv 15 x 1-4 and the audit before landing.
- [parked dpm/av_own_melee_k2.patch, guard until Dec 6] own_melee_k (6901e55): the inequality never decided
  (holds in 59,241 of 59,248 tests, f/p > 2 in 97%); the claimed Thermopylae gain is +0.15 at 16 seeds on today's
  main (table model) and +2.2 under fire_geo + fire_sigma. own_melee_k 2 puts both sides in firegeo (flat shots
  through the friend's backs counted; enemy share = absolute p_geo of the shots that cleared them): 15 x 24 +0.6 on the 8
  battles it touches; long-range lobs now sit at the margin and hold about half the time. Adopt with default 2.
- [open] Unsourced trigger thresholds, sweep 0.1/0.3/0.5/0.9 at 16 seeds (fidelity): Austerlitz col1 at Augezd
  (a88a630) 77.0/77.1/77.3/77.2, dp_telnitz_held 0.68 at 0.1 else 0.86-0.88; Waterloo Kempt/Pack return (ebe7c9c)
  79.6/79.3/79.5/79.4, k_cav_squares 0.69-0.76 flat; Thermopylae Hydarnes attack (af83986) 79.2/80.1/80.1/79.5,
  th_d3_hydarnes 0.26 -> 0.49 monotonic. None sets the score; each is still [U]. Hydarnes' sourced ~06:45
  departure (b070084) stays open until the column's length on the Anopaia (path width) is sourced.
- [open, army-break workstream S3 2026-12-09; `last_line_k` 1-3 and `elite_src_k` landed at 0 (709b503), NOT
  flipped; audit/army_break_report.md] Zama's 09:05 break is the veterans routing body by body under the elite
  second line's rout shock, not the army rule. The fresh-reserves hold (Clausewitz IV.9) keeps Pharsalus,
  Gaugamela and Austerlitz identical but costs Cynoscephalae -11.1 (15 x 8 sum -14.2): the "spectatrix" head of
  Nicanor's column (Livy 33.9.4) stands fresh and holds Philip's army in the field. Elite off (Polybius 15.13.3,
  15.16.4): Roman dead 1,138 (~1,500 sourced) but the army breaks 1/8, Zama 81.5 -> 71.2. Next, in order:
  (a) Zama's horse: Laelius gives way to the Carthaginian horse 07:10-07:15 (Polybius 15.12.5 has him drive it
  off) and Masinissa is recalled at 07:17 onto the mercenaries (15.14.7 'a long time'); k_cav_rear 3/8 at
  defaults, 0/8 elite off. (b) Scipio's re-form waits on `routed car_second 0.5`, not reached once the second
  line no longer runs from the elite shock. (c) a hold that includes the commander's own position (Philip with
  his destroyed right; IV.9 'the danger of retreat'), then re-test with Cynoscephalae. (d) elite off +
  strike_room_k 2 (Zama 80.1 at 8 seeds; Cannae -1.2 at level 2 on the new defaults).
