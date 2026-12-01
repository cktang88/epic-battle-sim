# Engine realism: stale facing, fugitives at the edge, gaps, command fronts, scattered charges

New switches (crates/sim/src/tuning.rs). Adopted (default 1): `front_k`, `close_k`, `flee_off_k`,
`army_pursuit_k`, `limber_k`, `hold_march_k`, `retire_k`, `seize_k`, `aim_k` (bit 1), `remnant_k`, `via_reach_k`,
`form_ground_k`; `plan_waits` 2. Kept off (default 0): `pursuit_anchor_k`. New order kind `shadow`. One
unconditional fix: the battle history is recorded at t = 0.
New checkpoint kind `on_field` (fraction of a command's men still on the map). Audit script
`scripts/analysis/realism_audit.py` gains `spread` (per-command facing spread), `idle_off`, `holes`, `edge`
and `face2`. With the four default-0 switches off, output is byte-identical to main apart from the t = 0
history record, which changes only checkpoint evaluation (checked: Hastings, Zama seed 1 `--snap` identical).

## Recommendation
Round 3 (main ae7c45c, after libm and the Austerlitz re-map; `BSIM_TUNE` A/B on the pod, real-battle sums):

| switch | what | A/B | verdict |
|---|---|---|---|
| `front_k` | idle bodies stand on their order's front; real-threat layer | +14.6 at 4, +7.7 at 8, **-1.3 at 16 seeds** (thr 12) | **adopted**: neutral; audit xcross 5.9 -> 0.8, idle_off halved |
| `close_k` (fixed) | lines close intervals left by broken bodies | **+2.4 at 4, -0.8 at 8** (old code -12.9: Agincourt bug, below) | **adopted** |
| `flee_off_k` + `army_pursuit_k` | fugitives leave the map; the victor's horse and light foot pursue a broken army until dark | **-2.8 at 4** (flee_off_k alone was -14.5 at 8) | **adopted**: edge 211 -> 0.6, loss checkpoints now from the pursuit |
| `limber_k` | guns limber to cross ground, unlimber on arrival | +3.2 at 4, **+3.6 at 8** (Austerlitz +3.4) | **adopted** |
| `hold_march_k` | a hold body short of its station is Moving, not Idle | +0.3 at 4, **-1.6 at 8** | **adopted** (drift 2.67 -> 0.02 at Cynoscephalae s1; movement unchanged) |
| `retire_k` (narrowed) | a body falling back as ordered does not turn to pursue | **+12.4 at 4** | **adopted** |
| `seize_k` | an attacker on its objective goes on at unseen enemy still within reach | **+8.8 at 4** | **adopted** (overlap 7 runs 5.6 -> 4.7, xcross 0.80 -> 0.83) |
| `aim_k` bit 1 | an attack on a named command closes on the stretch of its front opposite | **+10.6 at 4** | **adopted** (Zama+Cannae s1-2 overlap 1.39 -> 1.13) |
| `aim_k` bit 2 | keep-deploy attack puts the arrangement's head, not centroid, on the objective | +8.3 at 4 | **rejected**: Austerlitz s1 overlap 0.33 -> 3.04 |
| front+close+limber+hold_march together | | **+3.0 at 4** | consistent with the singles |

Rounds 1-2 (older mains, 4 seeds, threshold 24), kept for the record:

| switch | what | A/B real-battle sum | verdict |
|---|---|---|---|
| `plan_waits` 2 | a commander waits while orders for commands under him are still to come | **+3.1** | **adopted (default 2)** |
| `remnant_k` + `via_reach_k` | a body held only by fugitives obeys a withdrawal; a route waypoint is passed under the footprint | **-2.3** | **adopted (default 1)** |
| `front_k` | | -52.0 (f71344b), -29.6 (b9d954d) | superseded by round 3 |
| `close_k` | | -15.4 / -12.9 (bug) | superseded by round 3 |
| `flee_off_k` alone | | -14.6 at 4, -14.5 at 8 | superseded by flee_off_k + army_pursuit_k |
| `form_ground_k` | formation change time divided by the target formation's ground cap | **+0.7** | **adopted (default 1)** |
| `line_face_k` | (existing) square to the face of the target | -19.4 | UNCLEAR |
| `line_charge_k` | (existing) charge square at the face before it | **-37.7** | WORSE |
| `line_face_k`+`line_charge_k` | | **-30.2** | WORSE |
| `order_stick` 5, mode 1 / mode 5 | foot keep to the ordered objective | -22.2 / **-42.6** | WORSE |

Bases: lfk/lck/lflc/flee/front/close vs `eng_lfk_b4` (main f71344b); rv/order_stick vs `eng2_b4` (main b9d954d + t0 record).
All at 4 seeds, threshold 24.

## Realism audit, seed 1, `--every=300` (main bce745d+, all new switches on vs off)
Per-snapshot sums (overlap, xcross, idle_off, holes, edge); means over battles (face_pct, face2, spread).

| metric | off | front+close+flee+remnant+via |
|---|---|---|
| overlap | 21.6 | 17.9 |
| xcross | 5.9 | **0.5** |
| face_pct | 21.2 | 23.3 |
| face2_pct | 27.4 | 30.3 |
| spread (deg) | 23.0 | **15.0** |
| idle_off | 25.6 | **11.1** |
| holes | 16.2 | 14.2 |
| edge (fugitives parked at the edge) | 211 | **0.6** |
| rout_thru | 3.6 | 3.2 |
| drift | 8.1 | 9.4 |

Per switch (seed 1, old main): front_k alone: xcross 5.9 -> 0.8, idle_off 26.9 -> 13.6, spread 24.1 -> 21.1,
drift 8.7 -> 5.6, face_pct 22.2 -> 22.8. close_k alone: holes 15.8 -> 12.6, overlap 22.1 -> 17.1.
flee_off_k alone: edge 204 -> 0.6. line_face_k+line_charge_k: spread 24.1 -> 23.3, face_pct 22.2 -> 27.8.

face_pct does not improve, and should not be read as a target for these switches: it measures the bearing to the
nearest enemy's centre. A body standing on its line's front, with the enemy beside it fighting its neighbour, counts
as "facing away" (Hastings 10:00: four Housecarl bodies facing south, the nearest enemy 60-120 m east locked with
Fyrd E1). `face2` (nearest enemy not in melee) removes part of that. line_face_k turns bodies square to a face, not
onto a centre, which the metric also counts against. Single-seed outcomes diverge (Hastings seed 1: the Normans
collapse at 12:00 off, hold on under front_k), so the per-battle audit rows carry outcome noise.

## 1. Stale facing (`front_k`)
**Mechanism found.** An idle formed body faces `goal_facing`, and several writers overwrite it and never restore it:
the Hold wheel (tactics.rs: turn to the nearest enemy within 250 m and within 1.6 rad *of the current goal facing*,
a ratchet that walks the front round with every enemy that passes), the fire facing, flank approach, the hedge
stand-off. Hastings seed 0: Fyrd W4 goes -180 -> -101 -> 151 -> 18 -> 102 between 09:55 and 15:00, all Idle, tg none.
A hemmed-in block that has been turned cannot wheel back (friend_turn_clear), so it keeps the last facing.

**Fix.** The standing front is the order's `axis` (the order's facing, or its home front). Hold: goal_facing = the
most urgent real threat (`front_threat`) or the axis. A real threat is an enemy within charge distance, one able to
reach the body while it turns (gap < reach + v_close x t_turn), or fire it can answer; within 250 m and 1.6 rad *of
the standing front*; not across its own front (met there); not screened by a formed friend standing on the line
between them (`screened`). Horse is a threat only above its own walk (walk-trot transition, Hoyt & Taylor 1981,
horses.md); the same gate is applied inside face_k's change_front (the Cannae failure of face_k). An Attack body
with no enemy in reach, and change_front's "threat gone", go back to the axis. Foot more than 1.9 rad (the existing
marching about-face threshold) off its wanted facing faces about man by man (Asclepiodotus 10.1 metabole; Caesar BG
1.25): the footprint does not move, so no room is needed; not a sarissa phalanx (Polybius 18.26.4, 18.30.4), not horse,
not in contact. A hemmed-in block more than a right angle off but less than 1.9 rad still cannot wheel.

Repros: Hastings seed 0, 14:45, the English survivors face -180 (were 147, 38, 8, 66, -138). Agincourt eng_ma_c 11:15
facing spread 2-47 -> 11-26 over 4 runs. Hastings Leofwine 10:00 -125..-130 -> -162..-180. Leuctra allies at the camp
14:30 z 6.4 -> 0.59. Waterloo seed 0 d'Erlon spread 42-57 -> 28-35 (with line_charge_k 10-15).

Micro tests: `front_horse_walks_past` (horse walking past the line's flank; old 0%, front_k 100%),
`front_reform_after_fight` (end block turned by a flank attack re-forms after the raiders draw off; old 0%, 100%).

**Why it scores worse** (Gaugamela -11.4, Hydaspes -7.7, Cannae -6.9 on the old main): not traced. At 4 seeds
Gaugamela also moved -9.2 under the near-null remnant/via switch, so part is noise; Gaugamela's loss under front_k
was in `alexander_survives` (25%) and the Macedonian loss band. Candidates: foot no longer wheeling toward horse at a
walk lets it be taken in flank; Hold bodies no longer turn toward enemies that are not yet threats, so fire is
delivered later. The run on the main with the new disposition keyframes (eng2_front_v4) is queued; facing keyframes
should favour it. Not adopted then (round 3: neutral at 16 seeds, adopted).

## 2. Fugitives at the map edge (`flee_off_k`)
**Mechanism.** movement.rs makes off-map ground impassable for fugitives (cost 99), so they slide along the edge and
stand there. The edge then acts as a wall: fugitives pinned there are packed (press_k: killed "in the press"), trapped
(cohesion 0) and surrender. Seed 1 end losses, off -> on: Pydna Mac 19,954 -> 8,368 (killed 12,658 -> 4,995; 56 -> 17
bodies surrendered), Zama Car 12,588 -> 5,035, Gaugamela Per 22,969 -> 8,426, Cannae Rom 40,767 -> 30,873, Leuctra
Boe 1,630 -> 368. **The loss checkpoints did depend on the parked bodies**: the edge killed and captured the men the
pursuit model did not.

**Fix.** Fugitives may cross the edge; they leave the field (dispersed, not casualties). `flee_off_pursuit`: every
enemy body pursuing or charging them at that moment follows them off for the rest of its pursuit limit (500 m ordered,
1800 m free or disobedient, tactics.rs; `pursuit_limit` now a function), cutting them down at its present
`pursuit_cas` rate for rest / v_fugitive seconds; it is then away (not present) for that time plus the ride back at
its walk, and returns where it left to its command's order. `pursuit_hit` is split into `pursuit_cas` + `pursuit_kill`
(same rng stream; byte-identical off).

Edge audit 211 -> 0.6. Micro test `flee_off_map` (new checkpoint `on_field`): old 0%, flee_off_k 100%.

**What is missing.** In most battles no pursuer is on the fugitives when they reach the edge (Pydna seed 1: none),
so the off-map pursuit adds little. The historical killing after Pydna, Zama and Gaugamela was the victor's horse
pursuing the beaten army to nightfall (Plutarch Aem. 21-22; Polybius 15.14), far beyond the engine's 500/1800 m
per-body pursuit limit; an army-level pursuit (cavalry released to pursue once the enemy army breaks, limited by
light and horse endurance) is the mechanism to build. Not adopted until that exists; the extension to 8 seeds runs as
`eng_fleeab`. (Round 3: built as `army_pursuit_k`; both adopted.)

## 3. Gaps never close (`close_k`)
**Fix.** A formed body standing on its order (Hold, idle, no target, not in contact) whose neighbour toward the
standard has gone side-steps toward it, along its front, without wheeling (`closing`: the movement keeps
goal_facing as the wanted facing), until it is at the interval it was drawn up at. The standard is the middle body of
the abreast line of its army (same root command, formed, facing within 45 deg). The interval is recorded per element
when the order's slots are made (`interval`: gap to the nearest slot abreast). Only a gap a body has left closes: a
body of the side whose order slot lies in the gap is routed, gone or off its slot; a deliberate interval (the
quincunx, a gap between wings) is not touched. Tolerance 3 m = the dressing tolerance (line_dressing.md). Sources:
Asclepiodotus xii.5, xii.8; Hastings, the line contracting on the standard (hastings_deepdive_report.md); 1791
Règlement 8-toise intervals; Steuben. Holes 15.8 -> 12.6 (seed 1); Hastings 1.0 -> 0.2, Pharsalus 2.0 -> 1.2.
Micro test `close_interval` (a levy block breaks out of a 5-block line; old: front 265 m, 0%; close_k: 212 m, 100%).
A/B -15.4, unclear; not adopted then (round 3: a slot-march bug fixed, adopted).

## 4. Fragmented command fronts
Most of the spread came from bug 1 (idle bodies left on scattered fronts): spread 23.0 -> 15.0 and idle_off
25.6 -> 11.1 with front_k. A command-level change of front (re-slotting the line on a new front through a pivot, with
the platoon-wheel time of the 1791 Règlement Titre IV) is **not built**: the changement de front has no sourced
time (drill_manuals_1791_1792.md 2.4: [G]), and the per-body threat layer, with screening by neighbours, already keeps
inner blocks on the line's front and lets only open ends refuse. Hemmed-in blocks still cannot pivot alone
(line_room_k), so a block caught facing wrong keeps that vulnerability (Cynoscephalae).

## 5. Divisions charging on scattered bearings
`line_charge_k` does what is asked: Waterloo seed 0, d'Erlon's moving/charging battalions at 13:30-14:30 have a facing
spread of 10-30 deg (base 42-57), and with line_face_k 11-15 deg on one axis. It is WORSE on score (-37.7; with
line_face_k -30.2, Hydaspes -23.7). Not adopted; the Hydaspes and Cynoscephalae losses need a trace (both lean on
bodies converging on single enemy bodies).

## Review items (Greek, medieval, Roman)
- **t = 0 history record (adopted, unconditional).** `World::record` now runs before the first step, so start-time
  keyframes measure the armies as drawn up.
- **Thermopylae melee lock with a remnant (`remnant_k`, adopted).** A body under Withdraw/Move/Leave whose only
  contacts are fugitives is not "in melee". Seed 1: the Spartiates leave (930,411) at 09:54 and reach the hillock by
  10:30 (old: in Melee until after 11:00). Test `remnant_withdraw` (remnant hemmed between three blocks): old 0%, 75-100%.
- **Shared via deadlock (`via_reach_k`, adopted).** A waypoint is passed once under the footprint, or once the body,
  held up, stands within its half-diagonal. Test `via_shared_waypoint` (4 blocks converging on one gate): old 0%,
  100%. Thermopylae seed 2: the Immortal jam at (2580,414) no longer forms.
- **Thermopylae West Gate pile-up, per-command line of retreat, path-finding round cliffs**: not done (fugitives run
  on the side's bearing into the defile; needs per-command retreat and a route search).
- **order_stick**: A/B above (mode 1 -22.2, mode 5 -42.6). Not adopted.
- **Withdrawn bodies' stale facing (Leuctra allies at the camp)**: front_k (z 6.4 -> 0.59 seed 1).
- **Agincourt pursuit runs to the corners (`pursuit_anchor_k`, default 0, not A/B tested).** Two causes found:
  archers under an attack order with pursue false kept "charging" a routed body because decide_attack treats any
  enemy within 80 m as upon it, fleeing or not, so the chase never became a pursuit; and a body that pursued to its
  limit restarted a fresh chase from where it stopped. The switch makes a fleeing body beyond hand contact a pursuit
  (pursuit rules) and a body that ran out its limit go back to its station before it may pursue again. Seed 1 still
  shows bodies at the corners: they are disobedient pursuers inside the existing 1800 m limit, a doctrine question.
- **Viewer vs CLI divergence (Pydna).** Not settings: the viewer's default seed is 1 (app.js), it loads the same
  scenario JSON, has no BSIM_TUNE, steps with the same `World::step`, and the dots are read-only. Built fresh from the
  same source, the wasm engine (run headless in node: scripts in /tmp) and the native CLI agree on the first impact
  (2376 s) and first rout (2508 s) at Pydna seed 1 and then diverge: army broken 9420 s vs 7980 s, Macedonian losses
  16,439 vs 19,954. That is float nondeterminism between targets: f32 transcendentals (sin, cos, exp, powf, ln, atan2)
  come from the platform libm natively and from Rust's own libm on wasm32, and differ in the last bit; the sim is
  chaotic. Fix (not done here, it shifts every native result by float noise): route all f32 transcendentals through
  one portable implementation (the `libm` crate) on every target, or take screenshots from a CLI `--snap` replay. A
  stale `web/battlesim.wasm` would add a second, larger difference: rebuild it with scripts/build_web.sh before
  screenshots.
- Not addressed (other owners or out of time): Marathon's centre, Cannae horse chasing Numidians into the Libyans,
  Pydna legions exploiting gaps, commands converging on a target centroid under deploy keep (closest to item 5:
  line_charge_k squares the charge but the advance goal is still the target's centroid).

## Later review items
- **Waterloo: Ney's initiative before the planned orders (`plan_waits` 2, adopted).** The coordinator's patch: a
  leader counts as planned while any unfired script entry targets his command, a parent, or (new) a descendant.
  Seed 1: no 12:04 initiative; the Union Brigade's order comes at 14:17 after d'Erlon's attack. Caveat: an unfired
  conditional (`when`) entry for a subordinate also holds the parent's initiative for as long as it stays unfired.
- **Cynoscephalae b1 (`form_ground_k`, adopted).** Change time / ground cap of the target formation (the cap the
  march already uses; Polybius 18.25.7, 18.31). Seed 1: at 08:45 33 of Nicanor's 38 bodies are still in march order
  (old: all 38 formed). The halt while changing formation is the existing rule. A/B +0.7 at 4 seeds.

## Round 3 (main ae7c45c)
**front_k re-run and traces.** 16 seeds: -1.3 (neutral). The one battle below -5 is Thermopylae (-7.7). Traced, not a
front_k bug: in both variants the Persian army breaks under the 55% lost-or-fleeing rule (seed 2: 10:48 off, 10:29
on; seed 1: both), because the frontal divisions are already fleeing when Hydarnes' ten Immortal bodies, in contact
with the Thespians, all rout within 15 minutes. front_k moves that break earlier, before the hillock fight kills the
Spartans (seed 2 at 11:00: 119 Spartans left off, 293 on). **Masked mechanism**: the army-break cascade that breaks
the Persian host (`persian_army_holds` fails in both). Repro: `BSIM_TUNE='{"front_k":0|1}' battlesim run
scenarios/thermopylae.json --seed 2`, events `army_broken`. A second masked item at seed 3: Hydarnes' keep-deploy
move down the Anopaia path stalls on the coast road (two bodies Idle on keep slots across the road at (2600,550),
the rest queued behind; front_k=1, 10:00-11:15); a `deploy: column` order does not cure it.

**close_k bug (fixed).** Bodies still marching to their slots counted as departed, so lines closed before anything
had left (Agincourt keyframes at 10:50 failed; Agincourt 69.8 with the old code, 81.6 fixed, base 82.4). A body now
counts as departed only when out of the fight, or off its slot while not on its way to it; a closer must itself be
standing on its goal.

**Army pursuit (`army_pursuit_k`).** When an army breaks (`sides[s].broken`), the victor's horse, chariots and
skirmishing light foot that are not held (not in contact, not under a never-pursue doctrine) pursue the nearest
fugitive of that army within sight (`env.vis_range`) with no distance limit, until dark (`Env::dark_in`: end of
evening twilight) or until spent (the existing fatigue/blown limits), or recalled by an order. Horse in army pursuit
canters while more than 150 m behind. Off the map (`flee_off_pursuit`) the pursuit runs to dark; the kill is
`pursuit_cas` x time x catch, where catch = 1 - v_fugitive / v_pursuer at the paces each can hold for hours (foot at
its walk, horse at 1.6 walks: the blown-horse pace already in `pursuit_catch`), not at the instant's sprint. Sources:
Livy 44.42 and Plutarch Aem. 21-22 (Pydna, pursuit to nightfall), Polybius 15.14 (Zama), Arrian 3.15 (Gaugamela,
pursuit to the Lycus), Polybius 3.116-117 (Cannae). Remaining gaps: horse chasing horse catches little (as it
should); at Gaugamela seed 1 the Persian army never breaks, so there is nothing to pursue.

**Austerlitz (new ground).**
- *Guns never limber* -> `limber_k`: a battery limbers when d/walk (1/v_battery - 1/v_limbered) exceeds the two
  formation changes, unlimbers on arrival. Test `limber_move` (old 0%, 100%). The Allied batteries' start-limbered
  workaround can now go.
- *Columns converge on one attack point.* Keep deploy places the arrangement's centroid on the point, so a column
  ordered at Telnitz sends its head half its depth beyond the village and its rear onto the stalled head.
  `aim_k` bit 2 (head on the objective) fixes that geometry and raises `telnitz_french` 0% -> 50% (4 runs), but
  overlap at seed 1 rises 0.33 -> 3.04 (milo_b), so it is not adopted. For a named enemy command, `aim_k` bit 1
  (adopted) aims at the stretch of its front opposite the attacker, fixed at the first issue so a retarget does not
  swing round with a wheeling enemy (Zama: the principes and triarii "on either wing", Polybius 15.14). Test
  `attack_opposite` (old 0%, 100%).
- *Friant never retakes Telnitz.* Two causes. (1) The convergence above: the 1st Column and Kienmayer's foot, 14
  battalions, stand idle on keep slots inside the 340 x 260 m zone. (2) Kister's brigade reaches its slot 230 m
  south-west of the village and stands idle in Attack mode: the Russians behind the houses are out of sight, so no
  target is picked. `seize_k` (adopted): a body on its objective with nobody in sight goes on at the nearest enemy
  within its engagement reach. telnitz_french 0% -> 25% (seize), 50% (seize + aim bit 2); score 69.3 -> 75.9.
- *Davout's units overlap as they arrive.* Seed 1 base overlap sources: milo_arty, gudin_b and gudin_a (Idle, facing
  90, 10:30-11:10), col3; not traced further.

**Cowpens (`retire_k`, narrowed).** Falling back as soon as the enemy comes within charge distance was built and
dropped: a line that turns its back on a shock column at 70 m is caught (micro test 25% -> 0%; Cowpens -11.2 at 4
seeds). The source (conduct/cowpens.md 4.3: fire until 30 yd or two volleys, then retire in order) supports the old
trigger. Kept: a body falling back as ordered does not turn to pursue (Militia bn 1, seed 1). Test
`withdraw_no_pursuit` (old 75%, 100%). Militia contact ticks with the early trigger: 19/17/15 -> 12/10/10 (seeds 1-3).

**Rallied bodies sliding / Cynoscephalae b3 (`hold_march_k`).** The motion was already right (the body wheels to its
line of march and back to its front); the label was not: a Hold body walking to a far goal was Idle, which is what the
drift metric and the viewer showed. On current main the closed-up Macedonian right does not drift (2 flagged snaps);
the drift is leg2's Hold bodies walking to their goals. hold_march_k: drift 2.67 -> 0.02 at seed 1, other metrics
identical. No micro test (no checkpoint reads the act).

**Guard cavalry deadlock.** Not reproduced on main 1edd723 (bodies Idle by 13:00); not re-checked on the new ground.

**Shadow order (`kind: "shadow"`).** Keeps station `distance` (default cav_charge_dist) from the target command, on
its own side, facing it, retargeted every 90 s; never attacks. Hydaspes: Coenus (Arrian 5.16.3-4, 5.17.1). Test
`shadow_order` 100%.

Not done: Davout's arrival overlaps (traced to commands only), Gaugamela taxeis facing spread on the oblique march,
the Thermopylae army-break cascade (morale; for the combat agent), web/scenarios.json not rebuilt for the 4 new tests.

## Files
- tuning.rs: front_k, remnant_k, via_reach_k, pursuit_anchor_k, flee_off_k, close_k; round 3: army_pursuit_k,
  limber_k, hold_march_k, retire_k, seize_k, aim_k.
- round 3: tactics.rs army pursuit start/stop, limber_choice, hold_march, seize in decide_attack, retire; command.rs
  aim_point / aim_off, Shadow distribution, from_parent; movement.rs pursuit_canter, off-map pursuit to dark with
  sustained-pace catch; env.rs dark_in; morale.rs Side.pursuing; scenario.rs OrderKind::Shadow, OrderSpec.from_parent;
  tests attack_opposite, limber_move, withdraw_no_pursuit, shadow_order.
- tactics.rs: front_threat, screened, close_interval, pursuit_limit; Hold branch; change_front horse gate; remnant;
  pursuit_anchor (pick, pursue_spent).
- movement.rs: about_face_ok, flee_off_pursuit, fugitives exiting, closing side-step, via reach, off-map return.
- combat.rs: pursuit_cas / pursuit_kill split.
- command.rs: per-element `interval` from the order's slots.
- world.rs: Element off_until, interval, closing, pursue_spent; hist.cmd_on_field.
- sim.rs: record at t = 0; on_field checkpoint. scenario.rs: CheckTest::OnField.
- scenarios/tests: front_horse_walks_past, front_reform_after_fight, close_interval, flee_off_map, remnant_withdraw,
  via_shared_waypoint.
- scripts/analysis/realism_audit.py: spread, idle_off, holes, edge, face2.
