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

## 3. Fire and ground

Setup: main at 0f5c4bc + the change (binary bs_e), against the same tree without it (bs_e0); 15 x seeds 1-2.

### rev_slope_k merged into graze_k (0f5c4bc)

graze.rs section 5. The old rev_slope_k cut the files struck by a free factor k x reverse slope / an arc-height
descent, and capped a plunging ball at 2 m / descent, which contradicted graze's own finding that on firm ground a
grazing ball bounds on through the body. Now one law: incidence = descent (the drag table, plus dz / r for a gun
above its target) + slope at the target. When it is negative the ground falls away faster than the ball comes
down: the bounds from short grazes on the crest's face go over the men (B_SHORT's share lost) and the ball is
under head height for h / tan(-incidence) of the body only. Unit test graze::reverse_slope_passes_over_... (6-pdr
at 600 m, 1:10 reverse slope, 40 m deep body: files 0.72 of flat, p 0.7-0.85 of flat; forward or gentle slopes
unchanged on firm ground).

Debugging graze_k: in scenarios/tests/reverse_slope.json (12-pdr battery 700 m before a 12 m crest, British
line 25 m behind it) graze_k changed nothing before the merge: the line is 2 deep, so the only reverse-slope
effect, the short-graze bounds passing over, was missing. After it: line loss in 30 min 0.210 -> 0.183 (seed 1).
The doc comment's "realism audit worse" (idle_off, holes, face3) cannot come from this code, which only scales
roundshot casualties; it was the noise of a 2-seed audit.

### eff_range_k merged with the half-hit range: one range law

World::half_hit_range is now the weapon's effective range everywhere: the data's sourced `eff_range` where it
has one (rifles 230-250 m: Haythornthwaite 1979; Hughes, Firepower p. 31), else the range where its p_hit table
halves (the guns' husbanding range of art_husband_k, as before). Troops without an ordered fire_range open at it
(tactics.rs effective_range), replacing the unsourced "half the maximum range" for direct fire; riflemen are not
held inside their range by the line's doctrine fire_range. eff_range_k deleted. Opening ranges that move: musket
125 -> 64 m, matchlock 150 -> 64, Baker rifle 150 -> 250, bows 110 -> 100, crossbow 125 -> 100, javelin 18 -> 22,
pilum 12 -> 18 (the p_hit tables' own halving points). Micro (scenarios/tests/rifles_vs_muskets.json): the line's
loss to rifles at 200 m 0.000 (old default) -> 0.122 (band 0.02-0.2); muskets still harmless at that range.

15 x 2: mean 79.1 -> 78.0 (-1.2). Over 5: Cynoscephalae -6.1. Traced: seed 1 same outcome (Macedonians break);
seed 2 a knife edge, the two armies break two minutes apart (Macedonians at 10:12 without, Romans at 10:14
with). Waterloo -4.5: the French foot, with no doctrine fire_range, now opens at ~64-75 m instead of ~125 m,
against a British line opening at its doctrine's 120 m.

### graze_k and prone_k flipped

graze_k (merged law) on the three battles with roundshot of known ball weight (Austerlitz, Cowpens, Waterloo; no
other battle fires roundshot, so the rest are unchanged by construction): 76.1 -> 76.9 (+0.9): Austerlitz +1.2,
Cowpens 0.0, Waterloo +1.4.
prone_k 1 (1/(1+3k) = 1/4, a prone man ~1/4 of a standing target): Waterloo only (the one `reverse_slope`
doctrine): 77.9 -> 80.5 (+2.6), Allied loss 0.171 -> 0.135. Micro (reverse_slope.json, with graze): 0.183 -> 0.158.
inv 15 x seeds 1-2 with eff merge + graze + prone: 0 violations.

Open: the reverse_slope micro still loses 16% in 30 minutes behind a crest (expected a few %); half of it is the
howitzer shell, which neither graze nor prone touches. Handed on (BATTLE_TODO).

### relief_pass_k: flipped (a bug fix with no number)

R, the relieving body, was counted as an obstacle in F's way back, though F is not counted in R's way forward
(Livy 8.8.9-10; Polybius 18.30.6-8). 15 x 2: every battle identical (no relief decision turned on it at seeds
1-2). On.

### elite_rally_k (step 4): flipped

With elite_cap_mode 1 (on) the elite cap is for horse only, and an elite foot body adds the "La Garde recule"
shock on every rout. elite_rally_k counts it once while the body is out and withdraws it when it rallies: a
double count removed. 15 x 2: 78.8 -> 79.1; only Austerlitz (+1.0) and Waterloo (+3.4) move. inv 0.

### Inv and the dress_abreast_k hold

inv 15 x 1-2: foot_pursuit_k + line_face_k + line_charge_k 0 violations; eff merge + graze_k + prone_k 0;
elite_rally_k (Austerlitz, Waterloo) 0. Adding dress_abreast_k to the first set gives one: Gaugamela s1, Indian
elephants (15) and Immortals/Guard 2 overlapping 1.3-1.5 m for 248 ticks from t 4570 (onset reshape; the
elephants locked in melee). Each of dress_abreast_k and line_face/line_charge alone is clean there. Since the
overlap is a reshaping body not kept off a locked beast body (phys.rs, not this switch's code), dress_abreast_k
waits on that fix (BATTLE_TODO handoff) and stays 0.

### fire_ranks_k: correct in form, held on a bug it exposes (arrow lethality)

Level 2: foot in loose order and lobbed missiles shoot from every rank (Hdt 7.61, 9.61-62; Strategikon II.6), and
a thrown weapon is the thrower's own (Polybius 6.23.8-11). 15 x 2: 78.8 -> 75.4 (-3.4). Over 5: Marathon -32.7,
Zama -13.7, Thermopylae -9.8, Hastings -6.0, Agincourt +8.0.
Marathon traced (seed 1): Greek dead and wounded to arrows 337 -> 2,455 and the Athenian army breaks at 07:28
before contact (Persians win). Herodotus 6.117 gives 192 Athenian dead for the whole day. Shooting from every rank
is what the sources say the Persian shield-and-bow block did; what cannot be right is ~2,500 hoplite casualties to
arrows in the advance. The per-arrow effect against hoplites (p_hit x lethality x armour defeat) was calibrated on
the old firing count (front ranks only, 1/5-1/10 of the archers), so restricting the count was compensating for it.
Not flipped: the arrow lethality against armoured, shielded foot has to be re-derived first (BATTLE_TODO handoff).

### slot_width_k

An order that draws bodies up in line spaces them by the frontage they will have in the formation the order
gives them, not the one they arrive in (Austerlitz: battalions arriving 4 m wide in march column given 34 m slots
for 36 m columns). 15 x 2: 78.8 -> 78.9 (+0.1): Austerlitz -1.0, Cynoscephalae -0.9, Waterloo +3.2, the rest
identical.

### Follow-up (coordinator): Leuctra fell 81.4 -> 77.5 at 4 seeds on main; bisection blamed the eff merge (-1.8) and line_face/line_charge (-3.8)

- line_face_k + line_charge_k, main 480c4e6, Leuctra x 4: 79.8 off -> 77.5 on. Seed 1 traced: with them the
  Spartan right holds face to face until 14:21-14:44, the polemarch Deinon falls at 13:29 and Cleombrotus at 14:44
  in the fight (Xen. Hell. 6.4.13: the king fell fighting; Diod. 15.55.5), the army breaks at 14:47 instead of
  13:51 (Spartiates without them rout at 13:25, before any fight about the king). The shorter pursuit gives fewer
  Spartan dead (pursuit 6,747 -> 1,387) and the late checkpoints (no fight at the camp, the allies' positions at
  the end) are missed. Behaviour closer to the sources; the loss is in the late phase. But on the same main the
  pair also makes the cells of two bodies cross by 4.7 m in tests/lattice.rs (interp_cannae_crush, lattice_k 3)
  and breaks tests/unwilling_stick.rs (added on main at 11:03; with both at 0 by BSIM_TUNE both pass, every other
  C6 flip at 0 changes nothing). With the Cowpens break-off stall and the Gaugamela beast overlap that is the
  third interaction found, and a cell crossing is a hard invariant: turned back off (ec8d90e) until the squaring
  is checked against the lattice. Open, unowned: why a body squaring to an enemy face in the Cannae crush micro
  lets cells cross (the squaring turn is applied without the lattice's room check?).
- eff merge: on main ec8d90e (lines off), Leuctra x 4 with the merge reverted 75.8 -> with it 77.1 (+1.3). Seeds
  1-3 run identically (Spartan army breaks 6360 / 6420 / 7290 s either way); only seed 4 differs (8400 -> 7470 s).
  On the older main (0f5c4bc) Leuctra x 4 was byte-identical with and without it. Leuctra feels the change only
  through its few missile troops' opening range; the bisection's -1.8 was that one seed's trajectory on that day's
  main, not a mechanism. Kept.

### Not finished: cof_k, pursuit_anchor_k (left at 0)

- cof_k (command-level change of front, 1791 Règlement art. 619-620; Polybius 3.115.9): 15 x 2 on main 9f904aa
  78.8 -> 78.4 (-0.4), no battle over 5 (Pydna -4.8, Waterloo +4.1). Not yet checked: inv, and the earlier
  finding that it costs scenarios/tests/front_reform_after_fight.json and adds Idle drift
  (adoption_sweep_report.md 4). Next: that micro test and inv, then flip.
- pursuit_anchor_k: its first half (no fresh chase from the end of a run out to the limit) is redundant with
  pursuit_gate_k (on), which gates every fleeing temptation once pursue_spent is set; the second half (a fleeing
  body within 80 m is not an enemy "upon" an attacking body unless in contact) is new. 15 x 2: 78.8 -> 78.4,
  Leuctra -6.5 (Spartan loss 0.83 -> 0.07) untraced. Next: delete the redundant half, trace Leuctra seed 1.
- dress_abreast_k and fire_ranks_k: held, see above.
