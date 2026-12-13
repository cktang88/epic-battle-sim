# Status history (archived from the README)

These are the README's dated status notes from 2026-12-07 to 2026-12-11, moved here on 2026-12-13 when the
README was brought up to date. They are kept as a record of what was tried and why. **They are not the current
state.** Two things changed after they were written:

- **Scoring.** The scores below use the scoring rules before `historical-v2` (the 79.5 table) or the
  `historical-v2`/`v3` rules of 2026-12-11 (the 76.1 run). The current judge is `historical-v3.7`, which scores
  no declared winner and caps each run by its weakest defining outcome; its numbers are not comparable with
  these. See [the v3.7 review](audit/judging_review.md).
- **Switch defaults.** Several switches listed below as off are now on by default, among them `strike_room_k`,
  `klisis_k`, `near_level_k`, `lat_lean_k`, `face_k`, `graze_k`, `refuge_safe_k`, `sq_rect_k`, `lat_mixed_k`,
  `post_stay_k` and `router_geo_k` (level 2). `crates/sim/src/tuning.rs` (`impl Default for Tuning`) is the
  authority; the README lists the switches that are off today.

Paths written as `docs/...` are relative to the repository root.

## Archived scores before historical-v2

The [earlier breakdown](audit/fidelity_breakdown.md) and the following 24-seed
measurements used the earlier scoring rules. At `70fa4d7` the mean was 79.5, up from 78.6.
The [combined switch report](audit/combined_switches_report.md) describes that comparison.

| Battle | Fidelity | Change | | Battle | Fidelity | Change |
|---|---|---|---|---|---|---|
| Thermopylae | 89.1 | +0.9 | | Cynoscephalae | 79.5 | +1.1 |
| Marathon | 86.0 | +0.8 | | Leuctra | 79.1 | +2.9 |
| Agincourt | 84.4 | +3.3 | | Cannae | 75.5 | -0.7 |
| Gaugamela | 83.5 | +1.2 | | Hydaspes | 75.5 | +0.7 |
| Pydna | 82.8 | -0.5 | | Austerlitz | 74.6 | -2.5 |
| Waterloo | 81.5 | +0.4 | | Cowpens | 69.9 | +2.7 |
| Pharsalus | 81.1 | -0.1 | | Hastings | 68.6 | +1.8 |
| Zama | 80.9 | +0.5 | | **Mean** | **79.5** | **+0.9** |

Under the previous defaults (3427178, the same seeds): By aspect (suite means): setup 97.0, event 93.1, physical 92.5, objective 92.1, losses 77.0, position 75.3,
leaders 74.9, contact 67.1, disposition 59.8. The worst single checkpoints are Hastings' English break (never in its
16:00-18:30 window: 5.4 points of that battle), Cleombrotus falling at Leuctra (3.4), Hydaspes' Indian foot at 09:00
(3.2), Hastings' long assault (3.2) and the tribune's position at Cynoscephalae (3.0).

Held-out mean was 68.4 at a087603 (8 runs each; not re-run for this table; Adrianople 89.6, Carrhae 73.7, Leuthen 71.1,
Rocroi 56.2, Bannockburn 51.5), down from 74.2 in the previous table (4 runs each). The held-out battles were meant never
to be tuned on, but Carrhae, Adrianople, Leuthen and Bannockburn are contaminated: engine changes were adopted or
designed on their scores (9371813, 938d577, 1f99e92, bb2180c) and their scenarios were edited in the main loop
(e6af7e8, 6439264). Read their scores as training-adjacent; see heldout/README.md.

## Status notes, 2026-12-07 to 2026-12-11

### 2026-12-11

**Done on 2026-12-11 (all on by default unless marked off):**

- **Invariants:** 0 violations in 60 runs. `cmarch_room_k`: a countermarch no longer turns into a formed body.
- **Fugitives:**
  - `router_geo_k` 2: fugitives disorder only the files they stand among, swept at their speed relative to them.
  - `flee_clear_k`: fugitives take the clearest bearing instead of running onto the enemy.
  - `map_edge_k`: beaten armies leave the field, and formed bodies stay on the map (0 off the map in 30 runs).
- **Army break:**
  - `chief_wing_k`: no general retreat while the chief's own division holds.
  - Zama horse fixes; the horse-return test is un-ignored (it fails again on main: on the TODO list).
- **Facing:** `turn_commit_k` (wiggling units): turn reversals 26.8 -> 8.5 per body-hour.
- **Cannae centre:**
  - `strike_room_k`: the Cannae crescent yields and turns concave.
  - `abreast_room_k` and `exchange_give_k` (bend without breaking): built but OFF, waiting on traces.
- **Flank lapping:** `lap_wheel_k`: built but OFF; tests/second_front.rs must pass first.
- **Idle units:**
  - `sup_pass_k`: an attack march passes a friend holding its post.
  - `obj_next_k`: a command that took its objective marches to the fighting (idle on objectives -75%).
- **Skirmishers:** `skirm_retire_k`: skirmishers retire through the intervals and re-form behind.
- **Thin bodies:** `wedge_depth_k` and a formation-change bug fix (no more 271 x 1 m lines at Waterloo).
- **Bugs fixed:**
  - Weather tables read 0 past their end, so Austerlitz saw 30 m all day.
  - A rally hold never lifted.
  - Stale labels in the viewer.
- **Silence in the sources is not an order** (WORKFLOW.md): 195 scenario holds audited.

**Defect counters to hillclimb on:**
- in `battlesim eval`:
  - idle and targeting minutes;
  - facing reversals, rotation and line discordance;
  - enemy overlap and flank lap;
- in `scripts/analysis/realism_audit.py`: detached, flee_into, offmap, thin and rally_near.

Ranked visual defects: [docs/research/audit/visual_defects.md](audit/visual_defects.md).

**Fidelity at 4 seeds** (fidelity_log.md): 77.4 at 04:34, then **76.1** at 06:11 (08b5798), after all of the above.

| Battle | Change |
|---|---|
| Cowpens | -8.5 |
| Hastings | -7.9 |
| Cynoscephalae | -5.2 |
| Pharsalus | -4.2 |
| Leuctra | +3.2 |
| Pydna | +2.4 |

These drops are not traced yet and are first on the TODO list. Per the adoption rule the switches went on because
they are correct and tested, and score is information only. The visible behaviour is much closer to the sources,
but the score has not caught up.

### Course correction (2026-12-09): where the points actually go

Mean fidelity rose only +1.2 in the week to 2026-12-09 (78.3 -> 79.5), against a lot of combat-engine work. The
eval's own breakdown shows why (docs/research/audit/where_points_go.md): of the points lost per battle,
**disposition is 37% and contact timing 29%** (where armies stand and face, who meets whom and when). Losses
are 12%, objective 6% and leaders 6%. Push, crush, recovery and army-break work only moves that last quarter. The
largest single errors:
- first contact 25-90 min early (approach runs too fast);
- reserve and flank strokes that never land (Coenus at Hydaspes, the fourth line at Pharsalus, the Russian Guard at
  Austerlitz, Agincourt's rear charge);
- facings near 180 deg wrong at disposition checks.

**New program (user, 2026-12-09): build it right, accept a temporary fidelity loss.** Score gates no longer
decide adoption (docs/research/WORKFLOW.md):
- Every off switch that is a correct, sourced mechanism is debugged and switched on: it does what it says, every
  battle it moves is traced, inv is 0 and tests pass.
- Wrong and dead switches are deleted.
- Unsourced multipliers, per-unit and per-scenario compensations and timing crutches are removed
  (docs/research/audit/fudge_inventory.md).
- A mechanism that really applies only to some armies is scoped by a sourced era, culture, troop or weapon
  attribute in the data, never by battle.

The six sessions split the switches between them (docs/research/WORKSTREAMS.md):

| Session | Area |
|---|---|
| S1 | fudges |
| S2 | holding and fugitives |
| S3 | morale and the army break |
| S4 | push and melee |
| S5 | movement and facing |
| S6 | fire, ground and dead switches |

Expect the fidelity table to dip before it rises. It is re-measured as the program lands.

**Switched on under the new rule:**
- `pack_push_k` (S4, 7b0cd9a): packing takes a foot body's blows, not its weight in the shove (Fruin; Polybius
  3.115.5). At Cannae the hastati's push had fallen 46 -> 2 in 7 minutes under the packing its own loss caused.
  Smoke 15 x 2 mean 81.0 -> 79.9 (Thermopylae -7.1, traced). docs/research/audit/cannae_exchange_report.md 7.
- Bug fix with it (7008baa): a change of formation reads an elephant or chariot body by its beasts, as inv does.
- `near_level_k` (S4, bc22195): Cannae's Libyans wheel only once the Roman foot stand level with them (Polybius
  3.115.8); only Cannae reads it.
- `klisis_k` (S4, 5d4421e): a deep block standing in its order faces to the flank man by man on its own ground
  (Asclepiodotus 10.2); its scope bug (it fired on columns on the march and at the charge) fixed first (56a9944).

### Where things stand (2026-12-07)

Mean battle fidelity 79.5 over 15 battles x 24 seeds (table above). Three battles are at 85 or above
(Thermopylae 89.1, Marathon 86.0, and Agincourt is close at 84.4); the goal is all fifteen. The lowest are Hastings
(68.6), Cowpens (69.9), Austerlitz (74.6), Cannae (75.5) and Hydaspes (75.5).

**Switched on 2026-12-09 (70fa4d7).** The sets that had passed the score gate alone but were held by the audit
rule, together with footing, were gated as one set: +12.5 over 15 x 24, zero invariant violations, formation
faults down (FAR .052 -> .034), and no realism counter worse beyond its noise
(docs/research/audit/combined_switches_report.md). They are now defaults:
- `post_stay_k` (a front-fighting leader stays with his own body: William no longer dies riding between
  twelve knight bodies).
- `retire_round_k`, `recharge_k`, `impact_rel_k` (Cowpens' militia go round the end of Howard's line; a body
  giving ground is followed, not re-charged at the run; a charge's impact uses the closing speed).
- `obj_done_k` 6, `sup_mutual_k` 2, `sup_cycle_k` 2, `line_change_k` 1 (winners stop standing on a taken place
  or before a fled enemy; halted bodies take their neighbour's front; lines change front by subdivisions and the
  phalanx countermarches).
- `footing_k` (the footing of wet, soft ground).
Turning on every off switch at once was also tried and is clearly worse (-41 at four seeds; the same report).

**Six parallel sessions** now work on separate machines (docs/research/WORKFLOW.md has the shared rules and
the gate script): forward selection of the remaining off switches on top of the new defaults; Hastings' wall;
Zama's army break; Cannae's frontal exchange; Cowpens' low-loss British collapse; Austerlitz's timing with
Hydaspes and Leuctra.

**Found this round, not yet scoring:**
- **Room to strike** (`strike_room_k` 1-3, Polybius 18.30, 3.114): the men who can strike along a metre of front are
  limited by their weapon's room, sword bodies deploy at it, and only a sword line's front rank fights. Cannae up
  (76.2 -> 78.3 at level 2, 79.4 at 3), Pydna 85.4 and Pharsalus 83.4 at level 3, but Zama down at every level and
  Cynoscephalae down at level 3. The overlap rise first blamed on it was a harness artefact (snapshots without cell
  outlines).
- **Zama's army break:** the second line's unsourced 'elite' rating is gone (its `not_elite` data applies; the
  switch `elite_src_k` is deleted), the fresh-reserves hold (`last_line_k`, Clausewitz IV.9, counting only reserves
  at hand) and the horse's ride-off and return on the rear (`wing_pursuit_k`, `recall_rear_k`) are on. The veterans
  now fight as Polybius has them, but Hannibal's army rarely breaks: the horse comes back too early (07:41, the
  beaten Numidian allies destroyed on the field, not driven off) and Laelius loses the horse fight, so nothing falls
  on the veterans' rear (army_break_report.md, Build-it-right pass).
- **Hastings' wall:** it breaks early from gaps opening inside it (a holding body creeps toward foes off its front),
  fugitives passing through formed friends, and the unanswered-fire drain (81% of it archery at range). Fugitives'
  route (`router_geo_k`) and a leader-death shock scaled by his following (`lead_size_k`) are in at 0, gate pending.
- **Cannae:** the Romans lose the frontal exchange against the crescent, so no pocket forms; a wheel trigger that
  waits until the Romans are level with the Libyans (`near_level_k`) is in at 0.
- **Audit fixes:** realism_audit's idle-drift rates were divided by about zero (863f215); the formation audit
  counts winners standing on their ground after the enemy army broke as 'won' (e398fd3).

### Switches that are off, and why

The original review covered 72 switches introduced with a default of 0 in `crates/sim/src/tuning.rs`
since 70fa4d7. It grouped them into five categories. Adoption required a 15 × 24 score difference
within ±16, zero invariant failures, no regression in realism or formation audits, and improvement
in the target battle.

**Switched on together (2026-12-09, docs/research/audit/combined_switches_report.md):** groups 1, 2, 4 and 5 all on
at once score clearly worse than the defaults (-41 summed over 15 battles at seeds 1-4: Leuctra -14, Agincourt
-11), and `lat_push_k` breaks a friend-overlap invariant. Group 2's losses add up rather than cancel (-33 and -45
for its two halves on top of group 1). Group 1 + footing reads +4.6 at 4 seeds, the only positive combination;
its 24-seed run is next.

**1. Passed the score gate; held only by the audit rule.** All of this group, with footing, is now on by
default (70fa4d7, see above).

**2. Tested and worse, or the target battle went down.** Kept for the trace they record; most name what would
have to change first.

| Switch | What it does | Why it is off |
|---|---|---|
| `strike_room_k` 1-3 | men who can strike limited by their weapon's room; sword bodies deploy at it; one striking rank | Zama down at every level (Hannibal's sword lines no longer out-strike the Romans, too few Roman dead); level 3 costs Cynoscephalae (-4.3: it also halves the Roman rear attack on the phalanx). Cannae +2 to +3, Pydna 85.4 at 3 (old defaults). On the new defaults, 15 x 8 at level 2: Cannae -1.2, Zama -2.4 (80.1 with the elite rating off). Waits on Zama's cavalry return |
| `lap_wheel_k` | a wider foot line's overhanging files wheel about the enemy's front corner onto its flank, where the strip beside it is passable and free (Thuc. 5.71, Hdt. 7.176); new eval diagnostics `enemy_ovl`, `flank_lap` | 15 x 2 smoke 69.8 -> 71.5, inv 0, micro test lap 0/76 -> 64/76; but tests/second_front.rs fails at 1 (the frontal mass laps the legion). audit/lap_overlap_report.md |
| `near_level_k` | Cannae's Libyan wheel fires only when the Romans are level with them | Cannae 76.2 -> 76.4, inside noise: the pocket fails on the frontal exchange, not the trigger |
| `klisis_k` | deep blocks face to the flank man by man (the Libyans at Cannae) | fixes the turn (29 -> 40 deg) but Cannae 75.3; the legions never get between the Libyans |
| `lat_push_k` | a body driving on leans its weight on the friend ahead | 15 x 4 -10.9; does not raise Cannae's pressing mass |
| `lat_lean_k` | a friend's ranks behind add to the push, found by cells | 15 x 4 -2.9; its 24-seed gate never ran; stale sideways facings at Pydna |
| `router_geo_k`, `lead_size_k` | fugitives disorder only the files they stand on; a subordinate leader's death shock from morale_cohesion.md 9.1 | together, gate on the 70fa4d7 defaults: 15 x 24 -5.6 (Hastings 68.6 -> 71.2; Leuctra -5.2, Agincourt -3.3, where the French then win 4/8), inv 0, but realism `xself` and the facing counts worse beyond noise (circ_hastings_report.md, Deep pass 6) |
| `hold_station_k`, `helpless_geo_k` | shield-wall foot receives the attack in place; only men in reach of blows feel helpless | on the cell lattice Hastings 63.5 against 68.8; Pydna audit worse |
| `respite_k`, `lull_hold_k`, `safety_k` | recovery in the lulls of a fight; stand-off at the safety distance | no gain at Hastings on the lattice (68.2, 67.3 against 68.8); respite gives recovery to the side winning the shove, so the French recover face to face at Agincourt |
| `graze_k` | roundshot grazing on the real ground (von Decker) | gate -1.5, not worse, but realism idle_off, holes and face3 worse |
| `chief_rally_k` | the C-in-C rides to his fugitives and rallies them where they run | -50 at 4 seeds before limits; still Cynoscephalae -8.3, Leuctra -3.9 |
| `face_k` | a formed body changes front to a threat | gate WORSE, -24 |
| `second_front_k` | cells re-face to meet flank and rear threats | hands Cannae to the Romans; with a turning cost Pharsalus and Leuctra fail |
| `cleft_k` | a pike front is entered where its line has clefts | breaks Philip's winning right at Cynoscephalae (its syntagmata arrive 9-35 m out of line) |
| `rush_k` | shorter weapons that rushed the pikes are struck at the full rate | no effect at Pydna; the hedge's kill rate is the limit |
| `last_stand_k` | Leonidas' men neither rout nor surrender | its note records +5.7 at Thermopylae (78.2 -> 83.9) "to be adopted", but it was never flipped; needs re-gating on the lattice |
| `keep_dress_k`, `keep_arr_k` | a 'keep' order re-dresses a pile into line / keeps its arrangement; a camp refuge protects | keep_dress opens holes (with keep_arr the pair is hole-neutral); not gated as a set |
| `unwilling_stick_k`, `eleph_crew_k` | reluctant troops go only where sent; elephant riders hit by presented area | not adopted; their own commits put the cause elsewhere |

**3. Superseded or dead.** An adversarial review (docs/research/audit/hillclimb_review.md) recommends deleting
them; at 0 they change nothing.
- Deleted 2026-12-09 (C6, audit/switch_debug_fire_dead_report.md 1): the superseded `melee_kill_k`, `push_coh_k`,
  `melee_class_k`, `flight_physio_k`, `pursuit_enc_k`, `pursuit_armour_k`, `pursuit_catch_k`, `impact_once_k`,
  `push_once_k`, `collapse_k`, `crush_k`, `support_push_k`; the half-built `leth_k`, `leth_lead_k`, `contact_face_k`,
  `flank_once_k`, `seg_fear_k`; the duplicates and probes `bow_empty_k`, `hold_line_k`, `army_break_k`.
- Deleted 2026-12-09 (C2): `router_mor_k`, the old direct morale write of fugitives passing through a friend (its
  default 0 was already the corrected form, cohesion only; the fear is the contagion term's).
- Deleted 2026-12-09 (C6, report 4): `field_wounded_k` (no sourced fraction), `unans_harm_k` (the harm is
  m_loss_k's), `bout_shock_k` (the bout's step back is ground given, push_ground_k's). On since 2026-12-09
  (C6): `foot_pursuit_k`, `elite_rally_k`.
- Older geometry and movement fixes, re-tested on the cell lattice 2026-12-09 (C6, report 2): on `line_face_k`,
  `line_charge_k`, `relief_pass_k`; deleted `offmap_pursuit_k`; held `dress_abreast_k` (a Gaugamela inv overlap
  with line_face/line_charge, handed off); `cof_k`, `fire_ranks_k`, `slot_width_k`, `pursuit_anchor_k` see the
  report.

**4. Sourced physics waiting for one decision.**
- `depth_phys_k`: the depth law of the shove from Fruin's measured pushes. It would replace `depth_k`, and two
  depth laws must not both survive.
- Done 2026-12-09 (C6): `rev_slope_k` merged into `graze_k`; `eff_range_k` merged with the half-hit range
  (World::half_hit_range, one effective-range law); `graze_k` and `prone_k` on (audit/switch_debug_fire_dead_report.md 3).

**5. Footing** (`footing_k`) is on main and, since 70fa4d7, on by default.

**Next, in order:**
1. Done 2026-12-09: the three ready sets and footing are on (70fa4d7). Items 2-7 are now each a parallel session.
2. Zama: an army-break rule that holds while a formed, fresh line stands (with Pharsalus, Gaugamela and
   Austerlitz still breaking), then remove the second line's unsourced elite rating; then re-gate room to strike.
3. Hastings: the wall's endurance (gap creep, fugitives' route, what counts as answering fire), the brothers'
   and Harold's deaths in their windows.
4. Cowpens: British companies breaking one by one at low loss (07:06-07:20).
5. Cannae: the frontal exchange and the crescent's give; room to strike at level 2 with Zama fixed.
6. Austerlitz: the scripted 12:00 turn against the 13:30-14:15 contact checkpoint (scenario timing).
7. Hydaspes and Leuctra deep passes; Cleombrotus' death; elephants' cells inside infantry in melee.
8. Held-out re-run, and the performance of the cell lattice (about 2x the box).
9. Land the `.dhypot` fix: six lines of the now-default switches call the platform `hypot`, which can differ
   between the native and WASM builds (`fmath_guard` test fails on main).


**Recently adopted** (all now defaults; reports in `docs/research/audit/` unless noted, open items in
`docs/research/BATTLE_TODO.md`):
- **Cell lattice and killing at the break (2026-12-06):** formed bodies move as cells with bonds (`lattice_k` 3,
  15 x 24 +9.0); a foot body breaking in hand contact with formed foot loses 0.72 dead per file in contact
  (`collapse_file_k`; Krentz, GRBS 1985: winners ~5% dead, losers ~14%; Thuc. 5.68.3), and the commander who gave an
  attack order on a place sends it on once the place is taken, though he holds himself (`obj_taken_k` 2; Hdt.
  7.212). Together 15 x 24 -0.5 (not worse): Leuctra 74.0 -> 76.3, Thermopylae 86.0 -> 88.2, Marathon 84.3 -> 85.2;
  Pharsalus 84.4 -> 81.2 and Agincourt -2.2 (open). Formation fixes `sup_line_k` and `obj_taken_k` also on
  (melee_collapse_report.md, formation_audit_report.md).
- **Order in the press:** foot losing the shove loses order through its compression alone (`push_order_k`);
  fugitives inside a friend disorder only the files they stand among, once per passage (`router_pass_k`), and a
  breach costs the share of files broken through (`breach_coh_k`); packed men who cannot strike lose heart
  (`helpless_k`) (cohesion_report.md, circ_leuctra_report.md).
- **Threats and sight:** an enemy ahead of the army's front is a flank threat, not a rear one (`line_threat_k`,
  cohesion_report.md); a body screened by its own side is not seen, and first sight inside 60 m is a surprise
  (`screen_k`, circ_pharsalus_report.md).
- **Fugitives and passage of lines:** fugitives head for the intervals of a formed friend (`fug_interval_k`,
  cohesion_report.md) and run for the open ground round a formed enemy across their rear (`flee_clear_k`,
  flee_offmap_report.md); formed bodies are held at the map edge and a broken army's general retreat leaves
  the field there (`map_edge_k`, flee_offmap_report.md); light troops fall back through their own line as it closes (`screen_pass_k`,
  passage_report.md); formed foot opens lanes for its own horse going in to the charge (`horse_lane_k`,
  circ_waterloo_report.md).
- **Movement and line keeping:** a line bends where a neighbour blocks its step back and nobody marches onto
  friends locked in the press (`bend_k`, `press_wall_k`, circ_leuctra_report.md); steps stop at the first contact
  along their path, found exactly (`sweep_k`, BATTLE_TODO); horse with no room to wheel fights it out
  (`wheel_room_k`, circ_cannae_report.md).
- **Retreat and repulse:** militia without bayonets cannot lean on a bayonet front and retire by order facing the
  enemy (`nobay_k` 2, `retire_face_k`, circ_cowpens_report.md); foot beaten off at low loss falls back, re-forms and
  comes again (`repulse_k`, repulse_report.md); an order with `"pursue": false` binds (`no_pursue_k`,
  circ_agincourt_report.md).
- **Weapons and armour:** hand blows against plate by their energy (`plate_blow_k`) and fatigue taking at most 5% of
  a blow's power (`blow_fatigue_k`) (melee_armor.md, circ_agincourt_report.md); arrows by their energy against the
  bronze panoply (`arrow_energy_k`, params/arrow_energy.md); a shield covers only its own side against missiles
  from the flank (`shield_hand_k`, circ_thermopylae_report.md).
- **Charges:** one contest of nerve per charge run (`nerve_once_k`, circ_marathon_report.md); a charge after a thrown
  standard does not falter (`standard_k`, circ_pydna_report.md); troops driven with the lash go in instead of
  standing off (`driven_k`, circ_thermopylae_report.md); formed horse keeps its charge under an infantry fire
  doctrine (`horse_doctrine_k`, circ_waterloo_report.md).
- **Commanders:** the C-in-C's household shields him according to the state of the press, he rides clear of a rout,
  and the rumour of his death spreads until he shows himself (`chief_shield_k`, `chief_post_k`, `chief_rumour_k`,
  leader_post_report.md).
- **Ground and physiology:** ground dries by FAO-56 evaporation (`dry_et_k`, drying_report.md); a halt with the
  enemy close recovers at the unfed rate (`halt_feed_k`, rally_report.md); dust in the face blinds (`dust_k`,
  circ_cannae_report.md).
- **Real ground:** eight battles on surveyed elevation, most recently Cannae on Kromayer's site (with the Aufidus
  fitted to where the ground lets it run), Gaugamela west of Tell Gomel and Hydaspes on Stein's plain; Waterloo's
  woods, villages and the Prussian arrival roads traced from Craan's 1816 plan (terrain_sources.md, land_cover.md 7).
  A wood or village screens sight except the patch the viewer or target stands in (`los_own_k`, los_own_report.md).
- **Marches and the army break:** a march held up by a formed friend halts behind it instead of standing 'Moving'
  for hours, and ranked horse faces about by threes (`march_hold_k`, `cav_about_k`, facing_report.md); a body
  under a withdraw order is no reserve and a routing body counts whole in the army break (`reserve_order_k`,
  `army_rout_k`), and a body under a move order follows up only its own foe (`move_follow_k`)
  (circ_leuctra_report.md 10-11).
- **Review:** an adversarial review of a week of hillclimbing classified every sim commit and found a circular
  Waterloo grading chain, held-out battles used to adopt changes and unsourced trigger thresholds
  (hillclimb_review.md). Since then Waterloo's d'Erlon checks are graded on attested clock times (64dd90b), the
  held-out battles concerned are marked contaminated, Austerlitz's Vandamme holds the Stare Vinohrady on
  Stutterheim's words instead of a threshold (4af4476), and the switches it questioned were re-gated
  (adversarial_regate_report.md).
- **Sourced circumstances, battle by battle:** the troops' rest, food and wet, the ground, arrival routes and
  strongpoints re-read from the sources with page numbers, among them Hougoumont's walls and Plancenoit at
  Waterloo, the fog and Friant's arrival at Austerlitz, Hydarnes' route at Thermopylae, the routed horse's refuge at
  Pharsalus and Hydaspes, and Cynoscephalae's deployment (`circ_<battle>_report.md`).
- **Stuck bodies and the Roman approach:** a body whose step makes no way asks the step's own test and slides round
  a wall or waits on the friend it meets (`step_room_k`); a charge held by a friend that is not itself fighting
  stands down (`barred_hold_k`), together cutting the time bodies stood still while 'Moving' or 'Charging' by about
  98% (stuck_report.md); a body dresses its pace only on its own line, not the line behind it, so Cannae's first
  line no longer creeps at 0.17 m/s, and the legions advance once the Roman horse is beaten (Polybius 3.115.5)
  (`dress_line_k`, cannae_closeup_report.md).
- **Earlier:** the physical invariants (every move through `World::displace`; `battlesim inv` is zero on all 15
  battles at seeds 1-4), the scoring breakdown, melee at the sourced rate, script triggers as events.

**In progress, in order** (one workstream at a time; BATTLE_TODO has the detail):
1. Cell lattice (above): `lattice_k` 3 is on by default (15 x 24 +9.0 against the box; Thermopylae +8.4, Pydna -3.8,
   Cowpens -3.6). Light troops are cells of men too (the velites go back through the maniples' intervals, Polybius
   3.113, Livy 30.33); invariant failures 13 -> 0 over 15 battles x 4 seeds; enemy cells no longer stand in each other
   in the press; a body coming up behind a standing friend no longer shoves it. Left: Pydna and Cowpens deficits, the
   realism audit's facing spread (237 -> 251) and holes (17.7 -> 18.0), and its cost (about 2x the box; exact cuts
   to the cells' pair loops and the friends' overlap search took a Waterloo run from 92 to 86 s, results unchanged).
   A body whose cells are its body and a square beside it are now judged by cells in the march step and in a change of
   footprint as well (`lat_mixed_k`, in at 0): a horse remnant whose cells stood metres before its box walked them into
   a square at Waterloo while the boxes stood apart, an invariant failure that blocked four ground patches.
   A square's cells can stand on its own box while it forms from line (`sq_rect_k`, in at 0): Waterloo's friend-cell
   crossings go to 0, but Austerlitz's facing audit gets a little worse, so it stays off for now.
   The cells' resolve now stops its bond sweeps once a sweep changes nothing (results unchanged; about half the
   solves go quiet on Waterloo, but the run is only about 1% faster: the cost is the contact loop against friends'
   cells).
2. Lattice phase 3: push through the bonds, covered flanks and breakthrough; the test is Cannae's Roman mass (the
   foot in contact or closed up behind an engaged friend, where the sources have nearly all of it pressing). Measured
   by the cells it is 0.63 at k3 against 0.52 for the box (the box test had read 0.46). A first push law (`lat_push_k`,
   in at 0: a body driving on leans its files' weight on the friend ahead in its file) does not raise it (0.62 -> 0.59;
   15 x 4 -10.9, Leuctra +6.5): the rear lines outside the mass are stood in support by the tactics rule before they
   take a step. Micro tests at k3: a deep column drives a shallow line back, a column striking the joint of two blocks
   meets fronts only, a column passes an interval between the blocks' cells.
   A second law (`lat_lean_k`, in at 0) puts the lean where the push is fought: a formed friend on the attack whose
   cells stand within one rank interval of a fighting body's rear cells adds its ranks to that body's weight in the
   push, found by the cells instead of the old box probe (15 x 4 -2.9: Cannae +1.6, Pharsalus +1.4, Thermopylae -3.0;
   the 24-seed gate is next).
   The Libyans at Cannae turned only about 45 degrees after the order to wheel (the sources give 90): each deep block
   pivoted about its own centre, and its corners would have cut into the next block, so the turn was refused. The men
   actually faced to the flank where they stood (Polybius 3.115.10; Asclepiodotus 10.2). That is now a quarter turn
   by files (`klisis_k`, in at 0), which needs no room. The wing's facing goes from 29 to 40 degrees. The rest of the
   gap is that the legions never get in between the Libyan blocks. Not landed yet: a second level of the same turn
   that lets near-square maniples turn back to their front. In two Pydna runs it removed the stale sideways facings
   that `lat_lean_k` showed.
   The common blocker for these switches is what happens after a side breaks: the winners stand where their last
   order put them, facing whatever they last faced. A fix for orders on a place (`obj_done_k`, in at 0) sends a
   command on once its place is taken even while some of its bodies are off pursuing, and lets a leaderless
   grouping (Pydna's main line under Paullus) be sent on by the commander above it. It fires at Pydna in every run.
   It is not worse over 24 seeds (-1.0), but it does not shorten the tail on its own: at Pydna the Romans are
   then sent against phalanx commands that have already all fled, and they stand there until dark. The realism
   audit no longer counts squares as stale facings.
   Level 2 of the same switch ends an attack on an enemy command with no body left in the field (the command is
   sent on, or holds its ground). Tried together with the two support-halt fixes (`sup_mutual_k`, `sup_cycle_k`):
   24 seeds -0.9, invariants clean, the formation audit better (bodies out of the fight 0.106 -> 0.084 of formed
   men, crowded 0.050 -> 0.038), but the realism audit is mixed (facing 101 -> 104, stale fronts 4.12 -> 4.56)
   and Pydna (-0.4) and Cynoscephalae (-1.5) go down, so it stays off. At Pydna the Romans stand on a place they
   were sent to after the enemy is gone: the place-taken test is held back by a few bodies standing just off
   their goals, and an attack on a place has no 'hold' when no enemy is left.
   Level 3 (in at 0) closes that: an attack on a place with no enemy still fighting within the commander's
   1500 m look ends with the command holding the ground it took. What held the test back was not distance but
   the surrendered and fleeing Macedonians standing within each maniple's reach; at level 3 they no longer
   count, and a body is on its goal within its own footprint's diagonal rather than a fixed 60 m. At Pydna the
   Romans now hold their ground from 16:31. The formation audit now counts winners standing idle under a hold
   or attack order after the enemy army has broken as 'won', not as out of the fight (bodies out of the fight:
   0.106 -> 0.054 on the current engine). With the two support-halt fixes: 24 seeds -0.9, formation better
   (0.054 -> 0.034, crowded 0.050 -> 0.040), but the realism audit is still worse (facing 101 -> 104, stale
   fronts 4.12 -> 4.40, gaps 20.8 -> 21.8) and Pydna (-0.5) and Cynoscephalae (-1.5) go down, so it stays off.
   Level 3 alone worsens facing more (101 -> 108, at Austerlitz and Waterloo), while the support-halt fixes own
   the extra gaps (Cannae) and Cynoscephalae's loss.
   Level 4 (in at 0) traces the facing rise to commands sent on that marched to the centre of a scattered
   enemy command, past fights that were not theirs (Austerlitz: two French brigades sent at Liechtenstein's
   cuirassiers marched past one regiment's melee toward a centre the others, a kilometre or two off, made).
   At level 4 an attack on an enemy command goes at the part of it nearest the attacker, a command sent on
   picks an enemy no friend is already fighting, and with the place clear a body halted behind a friend
   counts as arrived (this ended the extra gaps at Cannae, where one such body kept a whole Gallic command
   on its attack all day). Facing at Austerlitz and Waterloo falls back near the base, but going at the
   nearest part of a phalanx that stands together costs Cynoscephalae badly (81.5 -> 68 over four seeds).
   With the support-halt fixes (the second now also turns a body halted beside its place to its
   neighbour's front): 24 seeds -1.4, gaps 20.8 -> 19.2, but facing (101 -> 106) and stale fronts
   (4.12 -> 4.90) are still worse, Cynoscephalae -6.0, so it stays off. The remaining stale fronts are
   wide lines that a melee turned about and that have no room to wheel back to their front.
   Level 5 (in at 0) keeps that near-part aim only for a command its commander sent on after it took its
   objective: at level 4 it had also re-aimed the attacks the script orders on a whole command (at
   Cynoscephalae Philip's phalanx on the Roman left, by about 300 m from the start, and the tribune's circuit
   onto the phalanx's rear, by about 600 m; the Roman army broke in three of four seeds). Two more fixes, both
   in at 0: a battalion that deployed out of its column to fire and then stands, with the fight over, on a
   station laid out for the column, with no room to wheel to its front among its neighbours, folds back
   into its column (the 1791 Reglement's "ployer en colonne"; Austerlitz: three battalions of the 28e Ligne
   stood half-turned from their front all afternoon), and a pike phalanx, whose men cannot face about one
   by one, reverses its front by the countermarch (Asclepiodotus 10; Hydaspes: one taxis faced away from its
   line all day). And a body queued behind friends short of a waypoint that friends already stand on now
   passes it (Thermopylae: two Immortal columns stood 550 m from their places facing away from their line).
   All four together over 24 seeds: -0.4 (Cynoscephalae -0.5 instead of -6.0, Austerlitz -2.2, Leuctra
   +3.0), no physical violations, formation faults down (far .054 -> .036, cluttered .050 -> .036, misfaced
   flat), facing 101 -> 96, stale fronts 4.12 -> 3.85, gaps 20.8 -> 20.3, spread 240 -> 236. It stays off:
   two realism counters are still up (idle bodies drifting 29.7 -> 30.0, enemy bodies standing on each
   other .0075 -> .015, at Hydaspes) and Austerlitz and Cynoscephalae go down. Austerlitz loses the French
   turn south (.60 -> .24).
   A later look: most of the drifting count was the audit's own error (it measured some idle bodies' speed
   over no time at all); fixed, it is 3 bodies against 3. The French turn south does happen with the four
   switches on, at 12:00-12:40, and the Allied columns break by 13:00 with or without them. The
   checkpoint wants a first contact after 13:30, and without the switches that comes only from bodies that
   keep charging the broken columns' fugitives (every contact after 13:25 in four seeds). With the switches
   the brigades are told to hold as soon as no enemy stands near them. A further level (in at 0) makes a
   command take the fugitives within 120 m of it before it holds: Austerlitz 75.0 -> 75.5 against 77.1
   without the switches. Each switch alone costs Austerlitz 0 to 0.7; together they cost more. At Hastings
   the switches do not put William in more danger (his summed risk in the melee is the same over 24 seeds);
   the runs part and his death draws fall differently (8 to 14 of 24). A last fix (in at 0) times a held
   march by the ground it really made, and lets a body halted just behind a friend on its own place take
   its station there (Agincourt: two archer wedges stood "Moving" into a third one until dark). It raised
   stale fronts at Gaugamela, Pydna, Zama and Pharsalus, so it is left out of the candidate.
   The candidate with the fugitives level instead of level 5: 24 seeds +0.4 (Austerlitz -1.6, Hastings -1.7,
   Leuctra +3.0), no physical violations, formation faults down as before, but gaps 20.8 -> 21.1 and the two
   small counters (3 against 3 drifting bodies, elephants inside the phalanx at Hydaspes) are up. It stays off.
3. Then per-cell facing and morale (a body in hand contact cannot simply face about and walk off, as at Pydna),
   formations as cell layouts, and deletion of the eight segments and box collision.
4. The army break as news (`break_news_k` with `break_word_k`, on since 2026-12-09): each body hears the army's
   demoralization by sight or by the chief's courier and it fades, so a wing 4-6 km off is no longer routed by the
   standing drain (army_break_report.md, Build-it-right pass). Beaten formed bodies now march off under the general
   retreat instead of dissolving, which the facing audit counts within 400 m of an enemy.
6. Formation fixes `sup_line_k` and `obj_taken_k`: on by default (formation faults 0.273 -> 0.218 of formed men out of the fight, Pydna far-from-the-fight 0.091 -> 0.009).
6a. Recovery between bouts (`respite_k`, landed at 0): a line face to face with the enemy now gets back nerve in
   the share of the time no blows reach it (Sabin JRS 2000 p. 16: recovery at the safety distance; du Picq's
   breathing spells), not only once the enemy is 16 m off; an enemy body taking over without a pause gives none.
   15 x 24 -5.6 (not worse; Zama -5.0, Leuctra -1.9, Pharsalus +1.5). With `lull_hold_k` (foot keeps the safety
   distance through its lull instead of charging straight back in) being gated. Flip parked on the revert guard
   (respite_report.md).
6b. The march after a won fight (`keep_dress_k`, `sup_mutual_k`, with `sup_cycle_k`; landed at 0, gated, not yet
   on): an order that keeps the bodies' arrangement no longer keeps a pile (bodies converged on one enemy are dressed
   out side by side when the order is given, Hdt 6.113), and a body no longer halts behind a friend that is itself
   held up by it. Marathon's taxeis had queued for an hour on the march to the ships. 15 x 24 +4.6 (Pharsalus 81.2 ->
   84.2, Leuctra +2.5; Austerlitz -1.7, Hastings -1.5), inv 0, formation faults far-from-the-fight 0.130 -> 0.112
   (Marathon 0.162 -> 0.087); waiting on the realism audit's holes (18.5 -> 20.0, mixed by battle)
   (formation_audit_report.md 6).
6c. Traced, open: Pharsalus loses points under `collapse_file_k` because Caesar's first-line cohorts rout in the
   frontal fight (8-12 of 32 before 08:30; none did, BC 3.93-94) and now pay for it at the break; Agincourt's outcome
   is bimodal by seed, and under `respite_k` the King's battle can break before a charge in a lull whose timer has run
   out (circ_pharsalus_report.md, circ_agincourt_report.md).
6d. Followed up: the 4-seed audit puts the holes rise of 6b down to seed noise (base / pair / all three 20.3 / 20.5 /
   19.9). What stays worse is idle bodies facing away from their command (idle_off 4.1 / 5.0 / 5.2, the pair up in all
   four seeds), so none of the three is on yet (formation_audit_report.md 6). Caesar's first line at Pharsalus is
   never relieved: each of his lines is its own command, so the line behind is not a reliever, and the cohorts break
   on the loss drain of the frontal fight. Letting the sibling line relieve (and cover the relieved body), or
   counting a line in the intervals as a support, leaves the number of routs unchanged (56 / 53 / 56 in 8 seeds), so
   the open question is the exchange rate itself. Under `respite_k`, the French win at Agincourt (3 of 8 seeds)
   because their deep columns recover face to face while the English archers they push back do not
   (circ_pharsalus_report.md, circ_agincourt_report.md).
7. Queued battle work: Hastings, Hydaspes, Cynoscephalae and Cannae deep passes; Leuctra's Spartiate rally; the
   Cannae line resting on the river; Gaugamela's gap check; Waterloo's Vivian/Vandeleur move and Prussian timings;
   Agincourt's vanguard in the press.

**Known problems** (current open items per battle from `docs/research/BATTLE_TODO.md`; scores from the table above):
- **Hastings (62.6; 70.0 at 24 seeds with post_stay_k on):** on the lattice the Norman army broke after
  Duke William's death (the English wins were the seeds where he died). He was moved every tick to whichever of his 12
  knight bodies stood nearest the enemy, so he took the summed front-band losses of all of them, against a hazard law
  calibrated on one front-rank file. `post_stay_k` (passed its gate, +2.9; held at 0 pending a call on the audit rule) keeps a leader with his own body while it fights:
  William lives in 24/24 runs, Normans win 17/24. The English still break too early (2/24 in 16:00-18:30, median
  about 13:20). Deep pass 4 found the knights' break-before charges are the last straw, not the cause: they fall
  on bodies already worn, or on interior bodies taken in flank through gaps that open when a wall body walks along
  the line toward a foe off its front. A leader's death shock (0.15, unsourced) and fugitives passing through
  their neighbours spread the break. Four drafts gave no gain (69.1-69.9 against 70.0), and a deployment with no
  Norman overlap gave 68.8. Nothing landed (circ_hastings_report.md, Deep passes 3-4).
- **Cowpens (67.1 at 24 seeds on 4d200dd, lattice):** the militia's ordered retirement ran straight at Howard's line
  and its cells bent through a 17 m interval with a British company 1 m off it (seed 1, routing 07:14); the drill
  passes a line only through openings it makes (Reglement 1791, Dundas 1788). `retire_round_k` (round the end of a
  standing friendly line) and `cav_overlap_k` (the wider horse line's overlapping files count in the horse fight,
  Warnery 1798) are in at 0. With `recharge_k` and `impact_rel_k` the three gate +2.7 (15 x 24) and lift Cowpens to
  71.4, inv 0, but idle_off and the formation FAR share rise, so they are not flipped. The British companies still
  rout one by one at 07:06-07:20 on the loss drain, so the army breaks at ~07:36-07:40 against ~07:50-08:00
  (circ_cowpens_report.md, Deep pass 2).
- **Leuctra (73.8 at 24 seeds):** the fight round the king kills too few: the column's blows give the Spartiates
  about 1-1.5 casualties a minute (51 in the whole fight against Xenophon's ~400), so Cleombrotus is rarely struck
  and the Lacedaemonian toll comes from the allies' rout at their camp and the horse's pursuit off the map until
  dark. A camp that protects (`refuge_safe_k`) and a keep attack that holds its arrangement (`keep_arr_k`) are in
  the engine at 0: both are right but lower Leuctra until that killing is modelled (circ_leuctra_report.md 13).
- **Austerlitz (77.5):** the Russian Guard strikes Vandamme at about 12:00 against 13:00, so Rapp's charge is early;
  Telnitz contact at 07:33 against 08:00; the Satschan ice is not modelled (circ_austerlitz_report.md).
- **Hydaspes (77.2):** the elephants are beaten in about 15 min, so neither the rallied Indian horse's second charge
  nor the penning is reproduced; Macedonian dead about 90 against Arrian's partial 300 (circ_hydaspes_report.md).
- **Cynoscephalae (77.0):** the Roman left routs maniple by maniple instead of slowly retiring, and the tribune's
  rear attack is late or declined (circ_cynoscephalae_report.md).
- **Thermopylae (80.1):** `last_stand_k` is still off; the Spartans lose about a quarter killed, because the archers
  stand off at 167 m and the hillock phase occurs in few runs (circ_thermopylae_report.md).
- **Cannae (77.8):** the Roman foot stands queued nose to tail behind maniples in melee instead of pressing as one
  mass (a rigid box cannot compress; waits on the lattice), and the maniples rout at low loss before the crescent
  yields, so the pocket never closes;
  Hasdrubal's rear charge is mistimed and Carthaginian losses are 4-8% against 12-16%. On the real ground the river
  cannot reach the Roman right, so the flank squadron gives way at the first shock instead of fighting it out
  (circ_cannae_report.md, terrain_sources.md).
- **Waterloo (81.6):** Milhaud's cuirassiers are spent in the counter-charge and do not rally for Ney's later
  charges; the French get into Hougoumont's garden over the north hedge before Hepburn reaches the orchard
  (circ_waterloo_report.md). Bülow's attack on Lobau comes at about 16:50 against ~16:30, and Zieten's column halts
  behind Vivian's hussars, whose sourced move to the centre is not in the scenario (land_cover.md 7.7).
- **Gaugamela (81.9):** Mazaeus stops short of Parmenion's flank, and the second line never faces about on the
  raiders (circ_gaugamela_report.md).
- **Zama (80.6):** Masinissa is recalled at once to the nearest fight instead of pursuing, so the horse never
  returns on the Carthaginian rear; every commanded-pursuit switch tried scored worse (circ_zama_report.md).
- **Pharsalus (85.1):** Caesar's cohorts rout at about 21% loss in 20-40 min of the frontal exchange
  (circ_pharsalus_report.md).
- **Marathon (84.3), Agincourt (82.6), Pydna (88.1):** the Persians never break the 4-deep Greek centre; French dead
  14% against 30-50%, and the French win 3 runs in 16 since the real ground and `army_rout_k`; the Paelignians lose
  under 1% against the sarissae (circ_marathon, circ_agincourt and circ_pydna reports).
- **Engine-wide:** an advance on a target that a friend holds up never halts, about 850k body-seconds over 15 battles x 4 seeds (stuck_report.md; the lattice should remove it); wetness is one value for the whole field; thin map lines on cell boundaries paint nothing; the
  casualty disorder (1.2 x share lost) is unsourced; the C-in-C's rally of his own fugitives (`chief_rally_k`) is off
  pending a sourced limit.
