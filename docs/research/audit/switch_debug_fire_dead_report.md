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

## 2. The old geometry fixes, re-tested on the cell lattice

Setup: main at 9f904aa (lattice_k 3), binary built there; each switch by BSIM_TUNE against the same binary at
defaults; 15 battles x seeds 1-2 (`eval --runs 2`). Machine shared (load 20-37), so each suite took 35-50 min.

### line_face_k + line_charge_k (one commit, 4e6a906: line engagement)

What they do: a formed body turns, shoots and charges square to the face of the enemy body across its own
frontage, not at that body's centre (Polybius 18.29; Hdt 6.111-112; Polybius 15.13-14). On the lattice the cells
are laid out on the body's facing, so a corner-on meeting is still a corner-on meeting: nothing in the lattice
makes these redundant.

15 x 2 (h1_base -> lf): mean 78.8 -> 78.0 (-0.9). Over 5 points: Cowpens -8.5, Leuctra +5.7.
- Cowpens (traced, seeds 1-2): the British line now meets the militia square on at 07:04. Without the switches the
  contact is a corner and breaks at once, and the militia, already under its Withdraw order, walks off; with them
  the contact holds the whole front, the militia stays locked in Melee/Lull under the Withdraw order, takes
  cohesion loss from being moved in contact (US "move" share of cohesion lost 7-9% -> 63-64%) and breaks, and the
  army follows (seed 1: Americans break 07:43). The mechanism does what it says; what it exposes is that a body
  ordered off while in hand contact cannot break off (tactics.rs: melee_any keeps it fighting unless remnant_k's
  fugitive-only case applies), and that the militia is still there at contact at all (Morgan's militia fired two
  volleys and retired before the British closed). Both belong elsewhere (handoff below).
- Leuctra (seed 1): the Spartan right holds an hour longer (Spartiates rout 14:24 against 13:25) because the
  Theban column and the Spartan line meet face to face along their overlap; Boeotian losses lower.

### dress_abreast_k

What it does: a body dresses its pace only on friends abreast of it, not on bodies of its own file or column
(lateral overlap > 25% of the narrower width). The traced case (Thermopylae, Hydarnes' column crawling on the
Anopaia path) no longer depends on it: seed 1 traced every 10 min, the column's positions and speeds are identical
with and without it (dress_line_k, on, already drops bodies deployed ahead or behind). It still acts where bodies
come to overlap after deployment (supports moving up), where dressing on them is wrong for the same reason.
15 x 2: mean 78.8 -> 79.6 (+0.8). Over 5: Agincourt +8.1 (seed 2 is a knife edge: without it the English army
breaks at 12:40, with it the French at 12:41; seed 1 the French break either way, 11:39 / 11:37).

### foot_pursuit_k (step 4)

Pursuing foot runs at the fugitives' pace (0.85 run, the flight speed of the engine), not the full run: men in
full kit do not overtake men who have thrown theirs away; the killing in a rout is the horsemen's (du Picq, Battle
Studies; Thuc. 5.73.4, the Spartans pursued "not far"; Thuc. 4.96.8, Delium's killing done by the horse). Also
read by pursuit_catch (off-map catch share). 15 x 2: 78.8 -> 79.1 (+0.3), no battle over 5 (largest Cynoscephalae
+2.5, Waterloo +2.2, Hastings -1.9).

### offmap_pursuit_k: deleted

It sent every enemy body already pursuing fugitives of a side off the map after any fugitive body of that side
that left it, if it could close the gap before dark. Since then `offmap_pool_k` (on, 58766c1) puts every fugitive
that leaves the map into its side's off-map stream and lets the bodies that follow it off ride the whole stream
down until their pursuit limit or dark: "leaving the map is not leaving the pursuit" is that law's. What
offmap_pursuit_k added on top was wrong: a body cutting down fugitives on the map was taken off it (present =
false) at the first exit anywhere, abandoning the fugitives in front of it. Deleted (default 0; unchanged at
defaults by construction).
