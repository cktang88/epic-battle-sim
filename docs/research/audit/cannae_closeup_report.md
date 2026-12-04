# Cannae close-up: maniples lined up front to back, out of contact

User report (2026-12-04, docs/img/cannae_closeup.png, 07:30, seed 1): "tons of Roman maniples just lined up front
to back, and they're not even in contact with the Carthaginians." The hastati front touched the crescent along
part of its length; the principes and triarii stood as rows of separate 32-deep boxes behind; some hastati drifted
out of the line.

What the sources imply. Polybius 3.113.3 [V, Shuckburgh]: the maniples closer together than usual and many times
deeper than their front. 3.115.5-8 [V]: once the Roman horse was beaten "the legionaries took the place of the
light-armed and closed with the enemy"; the Iberians and Celts, "overpowered by the weight of the heavy-armed
lines, gave way"; "the Romans had closed up from the wings towards the centre and the point of danger" and,
"hastily closing in towards the centre and the part of the enemy which was giving ground, advanced so far" that
the Libyans got on both flanks. Livy 22.47.4-8 [V]: "about the conclusion of the contest between the cavalry, the
battle between the infantry commenced"; the Romans "with their even front and closely compacted line" drove in the
wedge and pushed on into the hollow. So the whole infantry should be one dense mass pressing on: the first line in
contact, the lines behind closed up on it.

## 1. Measurement

`scripts/analysis/mass_contact.py F.jsonl --cmd=rom_inf` (new, analysis only) puts each formed, non-fleeing Roman
foot body of each snapshot in one class: in contact with an enemy; closed up (<= 3 m) behind a friend that is in
contact or itself closed up behind one (the rear of a fighting mass); behind a friend whose file does not reach the
fight; or nothing of its own ahead. Shares are of men, 07:00-09:00. Seed 1 at 30 s snapshots, main 1fbe879:

| class | men share |
|---|---|
| in contact | 0.218 |
| closed up behind an engaged friend | 0.244 |
| closed up behind a friend not in the fight | 0.234 |
| 3-80 m behind a friend | 0.088 |
| nothing ahead, standing | 0.146 |
| nothing ahead, moving | 0.039 |

Mass (contact + closed behind engaged) 0.462. By line: hastati 0.31 in contact (median gap to the nearest
enemy 50 m), principes 0.20, triarii 0.12. Of the bodies labelled 'Moving' out of contact, 87% made under
0.2 m/s (seed 1, 07:00-09:00).

## 2. Root cause: the first line dressed on the second (dress_line_k)

A scratch trace of every Roman foot body's decision (tools/instr.py in /tmp/claude-0/dpm/cnw, not landed) shows
the legions on their attack order from 06:41, the target before them, no relief station held (covering_friend
finds no interval: Cannae's closed intervals make the lines one mass, as intended), and yet every hastati maniple
advancing 20 m every 120 s, 0.17 m/s, from 06:42 until it met the crescent at 07:10-07:40. 0.17 m/s is the
dressing rule's 15% floor (movement.rs: a body more than 3 m ahead of its line checks its pace,
`(1 - (lead - 3)/20).clamp(0.15, 1)`).

The line in `World::dressing` (tactics.rs) is every friend of the same kind within 40 m laterally and within the
two half-depths + 10 m along the front. Cannae's maniples are 32 deep (57.6 m) and the lines are drawn up 62 m
apart (centre to centre), so the principes diagonally behind each hastati maniple (lateral offset one maniple,
30 m, gap 0.7 m) fall inside the window (62 < 57.6 + 10) and count as line-mates 62 m back. The hastati's lead
is ~31 m and they creep; the principes and triarii, who see the line ahead as negative lead, walk at full pace
into the hastati's backs. The earlier switch `dress_abreast_k` (0, not adopted) filters a body's own file but not
the diagonal ones. The same window slowed Hasdrubal's two lines of horse (cav_line 18 deep, line_gap 60 m): every
squadron at 0.2 m/s from 06:49 to 06:52 in seed 1, 1.3-1.4 m/s with the fix.

Fix, `dress_line_k` (Tuning, default 1 after this gate): a body dresses its pace only on bodies drawn up in its own
line, i.e. neither drawn up ahead of the other (`Element::deployed_ahead`, the relief's own test of which line a
body stood in, from its deployment position). One added condition in `dressing`; insert-only.

Counterfactual (seed 1, 06:44-06:56, median speed of Roman foot marching out of contact): switch 0 hastati 0.17,
principes 0.16, triarii 0.17 m/s; switch 1 0.67 / 0.64 / 0.61 m/s.

## 3. Exposed: the legions' advance time was [U] and leaned on the creep

With the legions walking at their pace from the scenario's 06:40 order they reach the crescent at about 06:52,
before the horse fight by the river is decided, and Cannae falls 78.8 -> 73.6 at 8 seeds (k_inf_first 0.56 ->
0.13; the Roman army breaks at 08:20 instead of 09:40 in seed 1). The 06:40 time has no source. Polybius 3.115.5
[V] and Livy 22.47.4 [V] give the sequence: the legions closed when the Roman horse was beaten and being chased
along the river. The three legion orders now keep 06:40 as the earliest time and wait for `routed rom_cav_r 0.5`,
the same condition the scenario already uses for Hasdrubal's next move. Data only; the note cites both passages.

Decomposition, Cannae fidelity at 8 seeds: main 78.8; switch only 73.6; trigger only 77.7; both 78.2.

## 4. Results (dress_line_k 1 + the trigger, against main 1fbe879; lattice_k 0 changes no sim result)

Suite, local (pod unreachable), 15 battles x seeds 1-16: -5.9 summed (threshold 20, not WORSE); winners unchanged.

| battle | main | new | delta |
|---|---|---|---|
| Agincourt | 79.3 | 80.6 | +1.4 |
| Austerlitz | 77.0 | 76.1 | -0.9 |
| Cannae | 78.8 | 76.9 | -1.8 |
| Cowpens | 72.2 | 72.4 | +0.1 |
| Cynoscephalae | 79.2 | 77.6 | -1.5 |
| Gaugamela | 81.6 | 81.4 | -0.1 |
| Hastings | 63.3 | 62.6 | -0.7 |
| Hydaspes | 76.2 | 75.1 | -1.1 |
| Leuctra | 74.7 | 74.7 | 0.0 |
| Marathon | 84.3 | 84.3 | 0.0 |
| Pharsalus | 81.4 | 81.9 | +0.5 |
| Pydna | 87.2 | 87.1 | -0.1 |
| Thermopylae | 80.0 | 78.5 | -1.5 |
| Waterloo | 80.1 | 80.5 | +0.4 |
| Zama | 80.5 | 80.1 | -0.4 |

Cannae's drop (16 seeds, closeness): d0700_rom_cav_r 0.88 -> 0.60, d0700_car_cav_l 0.88 -> 0.68,
k_hasdrubal_allied 0.57 -> 0.34, d0930_car_lib_e/w and d0930_rom_inf_* down 0.1-0.24 (the battle runs ~20 min
earlier); up: d0815_car_lib_w 0.36 -> 0.53, k_libyan_e_flank 0.19 -> 0.34, k_libyan_w_flank 0.26 -> 0.37,
d0730_rom_inf_c 0.70 -> 0.79, car_killed 0.41 -> 0.46. The river fight is the creep's other casualty: Hasdrubal's
first line no longer waits at 0.2 m/s for its second, so the horse meet nearer the Roman start line and the Roman
horse is in flight by 07:00 (Livy 22.47.3 [V]: "more violent than lasting"); the 07:00 clock is design.

Contact, Cannae seeds 1-8 (60 s snapshots, 07:00-09:00, men shares, mean (sd)):

| measure | main | new |
|---|---|---|
| Roman foot in contact | 0.219 (0.017) | 0.246 (0.021) |
| hastati in contact | 0.348 (0.040) | 0.379 (0.039) |
| principes in contact | 0.202 (0.024) | 0.226 (0.026) |
| triarii in contact | 0.073 (0.033) | 0.107 (0.033) |
| closed up behind an engaged friend | 0.257 (0.050) | 0.235 (0.053) |
| mass (contact + closed up behind engaged) | 0.476 (0.046) | 0.482 (0.066) |
| queued behind a friend not in the fight | 0.350 (0.022) | 0.310 (0.036) |
| nothing ahead, standing | 0.133 (0.025) | 0.135 (0.042) |

First Roman contact over 10% of the foot: main 07:10-07:40, new 07:10-07:20; half the Roman foot in flight:
main 08:40-09:50, new 08:30-09:20 (seeds 1-8). The sources' picture (the whole infantry one pressing mass) is
still far off: the contact share rises 2.7 points, the mass share does not move. What holds the rest is section 5.

Physical invariants: `battlesim inv` 15 battles x seeds 1-4 all zero. Realism audit, 15 battles x seeds 1-4
(sums over battles of the per-battle means): holes 19.32 -> 17.70, spread 242.9 -> 237.0, drift_idle 0.23 ->
0.24, rout_thru 0.12 -> 0.15, idle_off 5.54 -> 6.31, face3_pct 276.5 -> 282.1. face3 is Thermopylae seed 4
(1.9 -> 22.3): five of Hydarnes' bodies friend-held round the Phocian peak from 07:24 (Immortals 1 'Moving',
march_byfr 5,754 s at 09:00) and standing with their backs to the Phocians to the end, after an early divergence
(Phocians rout 06:44 instead of 06:50). The same pile-up happens on main at seed 8 (face3 18.2); Thermopylae seeds
1-8 mean 5.5 -> 7.8, seed sd 5-7. Other per-battle moves are within one seed sd (Pydna face3 +1.7, sd 2.9; Waterloo
+1.8, sd 2.0; Pydna idle_off +0.54, sd 0.76).

## 5. What remains, and who owns it

1. The rigid box (handed to the cell-lattice body model, docs/design/lattice.md; notes in /tmp/claude-0/dpm/cannae_for_lattice.md). With the fix,
   54% of the non-fleeing Roman foot body-samples 07:00-08:00 (seed 1) are marching or charging and held by a
   formed friend for over 30 s (median 378 s): bodies closed up 0-1 m behind or beside the maniple ahead, which is
   in melee. The sources' dense mass (rear ranks leaning on the front, the wings' files crowding into the centre)
   cannot form from 29 x 58 m boxes that neither compress nor merge, so it is drawn as maniples lined up front to
   back. Not patched here.
2. The hastati are beaten off ('repulsed') within minutes of contact at low loss (seed 1 with the fix: Hastati C 6
   at 07:03, then C 4, 5, 14, 12, 3, 8, 7 by 07:19), where Polybius has the crescent give way. That is the
   cohesion collapse at low loss, owned by another workstream; it, not the approach, now decides how long the
   Roman front stays in contact.
3. Clock-design checkpoints that the creep had been holding up: d0700_rom_cav_r / d0700_car_cav_l (Hasdrubal's
   horse now meets the Roman horse earlier and nearer the Roman start line; the Roman horse is in flight by 07:00,
   Livy 22.47.3 [V, Roberts]: "more violent than lasting"), k_hasdrubal_allied, d0930_*. Their 07:00 / 09:30 clocks are design.
4. Target choice: on the Roman right some principes turned on Hasdrubal's horse behind the line (s1 07:30,
   Principes R 2-7 targeting Spanish & Gallic horse 12 at 32-117 m). Not traced further.
