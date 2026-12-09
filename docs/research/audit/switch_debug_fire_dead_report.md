# C6: fire, ground and the dead switches

Workstream C6 (WORKSTREAMS.md). Rules: the adoption rule of 2026-12-09 (a switch goes on when it is right, not
when it scores) and the speed rule (micro tests and 1-2 seed traces; the suite only as a 15 x 2 smoke check).

## 1. Superseded and half-built switches deleted

All twenty had default 0 and no scenario, candidate file or test set them. Deleted with every code path they
guarded, and the parameters only they read:

| Switch | Also removed |
|---|---|
| melee_kill_k | melee_kill_bare, melee_kill_arm |
| push_coh_k | (push_rank_min kept: press_k reads it) |
| melee_class_k | World::melee_class and its class table |
| flight_physio_k | flight_shed |
| pursuit_enc_k | pursuit_blows, World::pursuer_speed |
| pursuit_armour_k, pursuit_catch_k | (pursuit_catch kept: the off-map pursuit reads it) |
| impact_once_k, push_once_k | |
| collapse_k | collapse_trap_min (collapse_hit now only dispatches collapse_file_k) |
| crush_k | World::pressed_from_behind |
| support_push_k | (press_friend kept: press_k reads it) |
| leth_k, leth_lead_k | leth_ground, leth_dis, leth_dis_mode, leth_trap, leth_cap, leth_free, leth_kill, leth_lead_s, leth_lead_mode, leth_mult, lead_fight |
| contact_face_k | contact_widths, the per-pair width argument of melee_pair, the pursuer-share argument of pursuit_hit/pursuit_cas |
| flank_once_k | |
| seg_fear_k | |
| bow_empty_k | |
| hold_line_k | World::line_holds |
| army_break_k | |

Check: battlesim built before and after, `battlesim eval scenarios/*.json --runs 2 --json`, outputs `cmp` equal.
`cargo test --release` passes.

## 4. The five undecided switches (field_wounded_k, foot_pursuit_k, unans_harm_k, bout_shock_k, elite_rally_k)

Deleted (each was 0; no scenario set it; defaults unchanged by construction):
- `field_wounded_k`: share of the beaten side's wounded counted dead at the end. params/loser_wounded.md looked
  for the fraction and found none ("NOT found in any source I could read"; its 20-50% is labelled the author's
  own reasoning). With no sourced number it cannot go on. The sourced special case stays: `last_wounded_k`
  (Thermopylae, Hdt 7.225, 7.229-232: none at the pass lived).
- `unans_harm_k`: scaled the unanswered-fire drain by the loss rate (k in 0..1, no source for k). The harm the
  fire does is already the loss-rate drain `m_loss_k` (per m_loss_ref); scaling m_unanswered by the same rate
  counts the losses twice, and k = 1 would remove the helplessness term (du Picq) whenever fire misses.
- `bout_shock_k`: a morale blow to the loser of each bout, x mag x sensitivity, k unsourced. The bout's step
  back is ground given (`give_ground` with bout_step_m), and `push_ground_k` (on, 0.005) already takes morale
  for ground given (Thuc. 4.96; du Picq). Two terms for one cause; the sourced one stays.
