# Disposition audit: every facing or position miss beyond 2 sigma (2026-12-09)

**Question (coordinator, from where_points_go.md A):** disposition is 37% of the points lost. For every
disposition check where the run has a facing z > 2 or a position z > 2, what is the cause?
- (a) **Sampling:** fugitives or remnants scored as the command.
- (b) **Engine facing:** a halted body keeps its march facing, or faces away from the enemy out of contact.
- (c) **Grading frame or clock.**
- (d) **A real manoeuvre error.**

Fix (a)-(c) generally.

## Setup

- Engine: main at 6896fba (defaults = group 1 + footing, 70fa4d7).
- List: `battlesim eval scenarios/*.json --runs 4 --seed0 0 --top 300`, all 15 battles x seeds 1-4. The z of each
  component is the eval's mean over the four runs.
- Trace: `battlesim run --seed S --snap --snap-every 60` with `BSIM_DEBUG_DISP=1`, seeds 1-4, for each battle with
  a flagged check outside Hastings, Zama and Cannae. Those three belong to S2, S3 and S4 and are listed for them
  at the end.
- For each check and seed, from the snapshot at the check's time:
  - the share of the command's men still formed;
  - their share in melee or under a withdraw order;
  - the command's order;
  - when the army broke.

  Scripts: per-seed z from the `BSIM_DEBUG_DISP` lines; formed share, order and facing from the snapshots.

41 checks pass the z > 2 cut; 25 are outside the three handed-off battles.

## How the scorer samples a command (checked first)

`Sim::cmd_disposition` and the position history (`hist.cmd_pos`) already count only fighting, unrouted bodies,
men-weighted. They fall back to the fugitives' centroid (position only) when nothing is formed. So fugitives are
never scored as the command's facing or shape. The remaining sampling question is the **remnant**: one or two
formed bodies left of a command that has mostly fled. That happens in 3 of the 25 checks, on some seeds:

- Pydna agema at 16:15: 11-12% of its men formed on seeds 1-2.
- Austerlitz Russian Guard at 12:45: 18% on seed 1.
- Cowpens British line at 07:35: 36-44% on seeds 2-4.

In each the source says the command stood formed (Plutarch Aem. 21.6: the agema 'remained in order and kept on
fighting'), and the run has it mostly in flight. The check should fail, and it does. Moving the remnant's score
to the fugitives' position would make it pass more easily for a real miss. **No scorer change for (a).**

## Classification

Per-seed values are for seeds 1-4. "Army broke" is the first army_broken event.

| Battle | Check | Miss (seeds 1-4) | Cause | Class | Owner |
|---|---|---|---|---|---|
| Agincourt | disp_rear_1145 | facing 180/270/0/86 vs 180; pos at the north edge on s2, s4 | army breaks 11:34-11:44 on s2-4; the rear marches off under the army's withdraw order before 11:45 | d (army-break time) | S3 |
| Agincourt | disp_main_1145 | facing 192/359/172/0 | same: withdraw on s2-4 | d (army-break time) | S3 |
| Austerlitz | dp_rguard_counter | pos 9.2/2.1/2.5/fugitives | guard mostly in flight (18% formed s1, 0% s4) or withdrawing | a remnant (real miss) / d | S6 |
| Austerlitz | dp_vandamme_vinohrady | facing 203 vs 90 on s1, s3, s4 | Vandamme formed, out of contact, marching SSW to the scripted turn south (order target 5648,10865), facing its march | d (scripted 12:00 turn vs 12:45-13:30 checks) | S6 |
| Austerlitz | dp_guard_cav_rapp | pos 1.5-5.3 | Rapp's horse not yet arrived or past the place | d (timing) | S6 |
| Austerlitz | dp_lannes_advance | facing 176/106/156/141 vs 90 | Lannes reaches his road objective at 09:35; obj_taken_k sends the corps on 'against Russian cavalry (Uvarov)', which lies south, so half the battalions march 1-3 km south (goals y 3300-5200) | d (re-targeting after an objective, `obj_taken_k`) | S6 (+ whoever owns obj_taken) |
| Cowpens | dp_brline_on_howard | pos 2.4-15, facing 63-168 vs 0 | army breaks 07:30-07:48; on s2-4 the British line is 36-44% formed and its order is Withdraw or Attack elsewhere | a remnant (real miss) / d | S5 |
| Cowpens | dp_71st_on_right | facing 213/180/180/135 vs 20 | army breaks 07:30-07:45; the 71st withdraws (100% under withdraw order s1-3) | d (army break early) | S5 |
| Cowpens | dp_militia_br_left | pos 8.0/3.8/1.9/1.5 | militia not where it reformed | d | S5 |
| Cowpens | dp_howard_charges | pos 7.8/0.5/1.8/9.0 | Howard's line on the wrong ground on s1, s4 | d | S5 |
| Cynoscephalae | cyn_d1015_tribune | pos 3.7-4.0, facing ~315 vs 180 | the tribune's order comes at 10:01; at 10:15 the 20 maniples are still 1 km east, marching NW at the phalanx (facing = march) | d (detached manoeuvre tempo) | S5 (detached manoeuvres) |
| Cynoscephalae | cyn_d1015_mac_right | facing 1/72/12/108 vs 180 | army breaks 10:10-10:29 (withdraw on s1, s3). Before that, from ~10:00, the phalanx is tangled with overrun Roman-left maniples that ended up behind it (alaS hastati at y 2590-2700 facing south), so its bodies face every way | d (army-break time; melee geometry when a line is overrun) | S3 / unowned |
| Gaugamela | gau_d0745_mac_comp | pos 3.8/1.7/1.6/1.9 | Companions 400-1100 m from the sourced place | d | unowned |
| Hydaspes | hyd_d0915_mac_coenus | pos ~3.7 every seed | Coenus 2.6 km east of the place | d (or frame: S6 found two frame errors here) | S6 |
| Marathon | mar_d3_right / mar_d3_left | facing ~0 vs 250 / ~10 vs 110, every seed | at 08:05 both wings are still 75-100% in melee with the Persian wings, which have not broken; the wheel order arrives 07:58 (left) and 08:11 (right). The engine's facing (toward the foe in contact) is right; the wings win too late | d (wing fight lasts too long) | unowned |
| Pharsalus | ph0800_cae_fourth | facing 84/328/85/332 vs 210 | the six cohorts split and go after archers and slingers one cohort each, spread over 2 km, instead of striking Pompey's horse together | d (target choice of a detached line) | S5 |
| Pydna | pd1615_mac_agema | facing ~0 vs 180, all seeds | army breaks 16:10-16:14 (in its window); the agema withdraws with it (89% routed on s1-2). Plutarch has it stand and die | a remnant (real miss) / d (a formed elite does not stand when the army breaks) | S3 |
| Pydna | pd1610_leg1 / leg2 | pos ~2.3 every seed (2155,2948 vs 1786,2650) | legions 370-470 m south-east of the sourced place | d or c (to check against grading/pydna.md) | unowned |
| Waterloo | dp_milhaud_squares | pos 3.5-5.8 | Milhaud charges at 16:00 (y ~2020, on the place), is thrown back by 16:15 and does not charge again; see the order-facing fix below | d (no repeated charges) + b | unowned |
| Waterloo | dp_kellermann_squares | pos ~4 every seed | Kellermann ordered 16:34; still at y 3100 at 16:50 | d (tempo) | unowned |
| Waterloo | dp_union_charge | pos 3.1 every seed, same place | the Union Brigade's order comes at 14:18 (its trigger: d'Erlon's foot within 250 m); at 14:15 it has not moved | d or c (one tick before its own trigger; check the clock) | unowned |
| Waterloo | dp_middleguard_attack | s3 only: facing 180 | army breaks 19:44 on s3 | d (army-break time) | S3 |
| Waterloo | dp_zieten_left | pos 1.9-2.6 | Zieten 800-1000 m east of the place | d (tempo) | unowned |

### What it shows

1. **The largest single cause is the army breaking before the checkpoint.** It accounts for 9 of the 25 checks on
   at least one seed: Agincourt x2, Cowpens 71st, Cynoscephalae phalanx, Pydna agema, Waterloo Middle Guard, and
   partly the Cowpens line and the Austerlitz guard. Once the army breaks, every formed body gets the general
   withdraw order and faces its line of march, so a facing error near 180 deg follows. The engine's facing is
   consistent with the order; the clock of the break is the error. That is S3's army-break rule. Pydna's agema
   adds a second point: a formed elite that the source has standing to the end withdraws with the rest.
2. **Most of the rest are manoeuvre tempo and targeting (class d):**
   - detached strokes late or unformed (the Cynoscephalae tribune, Caesar's fourth line);
   - wings that do not win in time (Marathon);
   - cavalry that charge once and never again (Waterloo);
   - re-targeting after an objective that sends a corps the wrong way (Austerlitz Lannes).
3. **No fugitive sampling (a) error:** the scorer already excludes fugitives. Remnant cases are real misses.
4. **One engine facing error (b), found in tracing Waterloo:** below.
5. **Grading frame or clock (c):** none confirmed in the battles traced. Two suspects to check against the
   grading docs: Pydna's legion positions (same 400 m offset on every seed) and Waterloo's dp_union_charge at 14:15
   against an order that comes at 14:18.

## Fix (b): a command's facing counts its formed bodies only (`order_face_k`)

**Trace:** Waterloo s1, 16:15. Wathier 'halts the costly attack' (the caution halt, command.rs) with two of his
four cuirassier regiments in flight, facing 180. An order with no facing of its own takes the command's
`mean_facing`. That was an unweighted mean over every active body, fugitives included: 103 deg (east). The two
formed regiments faced 8 and 31 deg, men-weighted 19 deg. The routed regiments rallied at 16:19-16:22, walked back
to the hold point, and from 16:29 stood **side-on to the Allied line 620 m north** for the rest of the afternoon.

**Fix:** `order_face_k` 1. `mean_facing` is the men-weighted mean over the command's fighting, unrouted bodies:
the same bodies its centroid (`World::cmd_centroid`) and the scorer's disposition already use. All active bodies
count only when none is formed. No new number: it makes the order's front agree with the centroid it is issued at.
Default 0.

Status: landed at 0. Byte-identical at defaults (eval waterloo, marathon, cowpens x 2 runs --json, `cmp`
equal; the code is behind the switch). One trace with it on (Waterloo s1) diverged early: Wathier's whole division
is in flight by 16:30, so the switch falls back to all bodies and the trace neither shows nor refutes the fix. Not
screened further: the coordinator re-aimed this session (fudges) before the 15 x 4 run finished.
**Handed to S5 (movement, facing):** write a micro test (a command of two formed bodies facing north and one routed
body facing south; a Hold with no facing should face north), then flip it under the new adoption rule. Open
question for the fallback: with no formed body, the fugitives' mean facing is still the order's front; the nearest
enemy's bearing may be the better default.

## Stopped

Re-aimed by the coordinator to the fudge inventory (fudge_inventory.md) before any (b) fix was flipped. The
classification above is complete for the 25 checks outside Hastings, Zama and Cannae. Handoffs are in
WORKSTREAMS.md.
