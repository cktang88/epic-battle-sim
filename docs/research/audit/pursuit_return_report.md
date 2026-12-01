# Pursuit and return of victorious horse (round 2, tag `zp_`)

Area: pursuit and recall of victorious horse (command.rs `recall_pursuit`, tactics.rs `pursuit_limit` and the
pursuit stop, movement.rs off-map pursuit), and the decision logic of a bolting elephant's direction. The pod was
down, so every A/B is local (`battlesim eval`, 15 battles, seeds 1-4, threshold ±40). Developed on main fd71802,
rebased and gated again on main 1ae33f3 (the rout-attrition set landed meanwhile), and the adopted switch once more on
main 286f39f (occ_k, the elephants' occupied ground).
Invariants: `battlesim inv`, 15 battles x seeds 1-4. Audit: `realism_audit.py`, 300 s snapshots, `--scen`, sums
over the 15 battles of the per-battle seed mean.

| Switch | Item | What it changes | Default |
|---|---|---|---|
| `wing_pursuit_k` | 1 | horse ordered to pursue (`pursue: true`) that has beaten the enemy horse pursues it as far as its horses last, not 500 m; the recall waits until the beaten wing is off the field | 0 (not adopted: audit face3 at Gaugamela; Zama return still too early) |
| `recall_rear_k` | 2 | horse led back from a pursuit goes against the rear of the main fight, not the nearest enemy still fighting | 0 (not adopted: audit face3) |
| `eleph_open_k` | 3 | a broken or maddened elephant bolts away from the pain onto open ground (round the line, onto the wings), and a bolting beast frightens any horse it bears down on, its own side's too | **1** |

| Gate | Result |
|---|---|
| A/B seeds 1-4, all three, main fd71802 | -5.8, neutral (threshold 40): Pharsalus -2.9, Zama -1.9, Austerlitz -0.9, Hydaspes -0.8, Cynoscephalae -0.7; Gaugamela +0.9, Waterloo +0.9 |
| A/B seeds 1-4, all three, rebased on 1ae33f3 | +2.5, neutral: Pharsalus +7.0, Hastings +2.0, Cynoscephalae +0.8, Waterloo +0.8; Zama -5.0, Hydaspes -2.3, Gaugamela -1.7 |
| A/B seeds 1-4, `wing_pursuit_k` + `eleph_open_k`, 1ae33f3 | -5.2, neutral: Zama -4.5, Hydaspes -2.0, Gaugamela -1.4; Cannae +0.8, Cynoscephalae +0.8, Waterloo +0.8 |
| A/B seeds 1-4, `eleph_open_k` alone, 1ae33f3 | -0.7, neutral: Cynoscephalae +0.8, Zama +0.7, Hydaspes -2.2, Gaugamela 0.0 |
| **A/B seeds 1-4, `eleph_open_k` alone (adopted), rebased on 286f39f (occ_k)** | **+3.1**, neutral: Hydaspes +3.1, Gaugamela +0.2, Cynoscephalae -0.1, Zama -0.1. The four battles with elephants; in the other eleven no code path of the switch can run. |
| Invariants, 15 battles x seeds 1-4 | 0 in every count (cap, enemy_in, friend_ovl, ovl90, stuck, xcross, fug_in, leader) for all three on fd71802, all three on 1ae33f3, and the pair on 1ae33f3; `eleph_open_k` alone: 0 on the 4 elephant battles x seeds 1-4, on 1ae33f3 and again on 286f39f (with occ_k's occupied-ground counts) |
| Audit, 4 seeds | all three on fd71802: level. On 1ae33f3: all three face3 +13.4 (Zama, from `recall_rear_k`); the pair face3 +8.4 (Gaugamela 34.6 -> 39.5 in all four seeds, from `wing_pursuit_k`); `eleph_open_k` alone level on 1ae33f3 and better on 286f39f (face3 -4.8; table in "Audit") |

**Adopted:** `eleph_open_k` 1. **Landed at 0:** `wing_pursuit_k`, `recall_rear_k` (each raises the audit's face3 on the
current main and moves Zama's horse back too early; see sections 1, 2 and "On the rebased main").

No arm is close at 4 seeds, so none was extended to 8.

## What blocked the return (Zama, seed 1 at the defaults)

- **The recall fires at once.** Masinissa's Numidians break the allied horse at 07:12. One body pursues for a
  moment, so the command is marked as having pursued; at 07:13 none is pursuing, the quarry is "beaten"
  (`cmd_beaten_frac` 0.875), and `recall_k` re-forms Masinissa and sends him at the nearest enemy still fighting:
  the Carthaginian horse on the other wing (07:13), then the elephants (07:14), the mercenaries (07:16), the second
  line (07:32). The allies are left alone, rally 800 m back at 07:17-07:23, and fight on until the army breaks.
- **The beaten horse is never driven off the field.** An ordered pursuit stops at 500 m (`pursuit_limit`), and
  fugitives stop running once no enemy is within 450-900 m (movement.rs). So the Carthaginian horse halts at
  y 2600-3000, 600-1000 m short of the map edge, and re-forms. Nobody follows anyone off the map.
- **A free pursuit (1,800 m) does not help** because the pursuers gallop: `gallop_blow_s` 150 s blows them in
  about 1.6 km, and the pursuit stops at `blown` 0.95. The canter that the army pursuit already uses (a quarter of
  the gallop's wind) was not used for a wing pursuit.
- **The recall's target is the nearest fight,** which is the wrong flank or the front of the mercenaries, not the
  rear of the main fight.

## 1. A pursuit that runs as far as the horses last (`wing_pursuit_k`, not adopted)

**Mechanism.**
- **Which pursuit.** A mounted body pursuing under its command's own order to pursue (`pursue: true`, not a
  doctrine's follow-up), whose quarry is a fleeing mounted body of a beaten command (half its men in flight or
  gone, the recall's measure). `wing_pursuit` in tactics.rs.
- **No ordered distance.** `pursuit_limit` is infinite for it. It ends by the engine's own stops: the quarry gone
  (rallied, destroyed, off the field), the horses blown (0.95) or spent (fatigue 0.85), a fresh formed enemy
  ahead, or dark.
- **The gait.** It keeps the army pursuit's canter between gallops (movement.rs `pursuit_canter`), so the horses
  wind at a quarter of the gallop's rate (Hoyt & Taylor 1981, already the engine's canter rule).
- **Off the map.** A body that follows the beaten horse off the map (`flee_off_pursuit`) rides the stream for the
  wind its horses have left at the canter, (0.95 - blown) x `gallop_blow_s` / 0.25, at most until dark, and then
  walks back the distance it rode, getting its wind back on the way (`blown_recover_s`). Before, its time off was
  the rest of its 500 m at the fugitives' speed: under a minute.
- **The recall waits** (command.rs) while any of the beaten quarry is still on the field, in flight or rallied:
  under an ordered pursuit the standing order (attack it, pursue) holds until the wing is driven off.

**Sources.**
- Xenophon, *Hellenica* 5.3.1-2 [V] (Brownson, Perseus): Derdas' horse, having turned the Olynthian horse, "did
  not stop pursuing and killing for ninety stadia, until he had chased them to the very wall of the Olynthians".
  A beaten horse body is pursued to its refuge, not for a fixed distance.
- Polybius 15.12.5-6 [V]: Laelius charged the Carthaginian horse and drove it off the field; 15.14.7 [V]:
  "Massanissa and Laelius, returning from the pursuit of the cavalry, arrived providentially at the proper
  moment". Livy 30.35.1.
- Maurice, *Strategikon* XI.2 (Dennis 1984 pp. 117-118, via Wright, Acta Orient. Hung. 58, 2005 [S]): the
  cursores "should not get more than three or four bowshots away from the formation of defenders". This is the
  controlled pursuit of a doctrine; the scenario's Limited doctrine keeps the 500 m follow-up, and only a
  commander's order to pursue lifts it.

**Effect at Zama** (main fd71802, seeds 1-4, all three switches):
- Masinissa now rides the allies down across the field (07:13-08:03): they rally near the map edge, he breaks them
  again and they leave the map. He is re-formed and sent back at 07:38-08:03 (was 07:13-07:16 in every seed).
- `k_cav_away` (no contact with the Carthaginian foot 07:30-09:10): median timing z 4.0 -> 1.7, closeness 0.06 ->
  0.29. `car_cav_r_routed` 0.84 -> 1.00.
- `k_cav_rear` still fails 4/4: see "What remains".

**Pharsalus.** The first version took the pursuit order from `pursue_ok`, which the Limited doctrine also sets.
Pompey's horse then rode down Caesar's beaten horse instead of turning Caesar's flank, and Pompey won 3 of 4
(Pharsalus -10.4). Keyed on the command's explicit order to pursue, Pharsalus scores the same with the switch on (83.1, Caesar 4 of 4).

**Why it is not adopted.** On main 1ae33f3, with `eleph_open_k`, it raises the audit's face3 at Gaugamela from 34.6 to
39.5 per run, in all four seeds (with it off Gaugamela is identical to the base): a changed course there (the Persian
left-wing horse, ordered to pursue, rides down the beaten Macedonian horse and the bodies that stand idle near it
change), with no single class of body to blame (seed 3: the Immortals idle facing away from Perdiccas' taxis; seed 1:
the Thessalians idle beside the Parthian horse archers). And at Zama it is -4.8 alone (75.1 against 79.9): the horse
is back at 07:40 because the beaten wing never draws it off the map ("On the rebased main"). The A/B is neutral and
the invariants are 0, but by the adoption rule the audit decides.

## 2. Back to the main fight, in its rear (`recall_rear_k`, not adopted)

**Mechanism** (`main_fight_rear`, command.rs). When `recall_k` leads a mounted command back from its pursuit:
- the target is the enemy command (not the beaten quarry) with the most men in hand contact (in melee or a lull),
  not the nearest one still fighting;
- the order carries waypoints: round the end of that command's line on the side the horse comes from, to a point
  a charge distance (`cav_charge_dist`) behind its rear rank. A horse body already behind the line goes straight
  at it. The line's front is the men-weighted mean facing of its formed bodies; its extent is taken from their
  footprints.
- The re-forming delay is the existing one (`recall_k`: the leader's processing time over his control, skill x
  discipline x (1 - fatigue); Masinissa about 3 min). No new time constant is added; the wind the horses must
  have back is the existing condition (not blown, not spent).

**Sources.** Polybius 15.14.7-8 [V]: they "fell on Hannibal's army from the rear"; Livy 30.35.1; Polybius
3.116.7-8 (Hasdrubal at Cannae, from the beaten horse onto the Roman rear).

**Effect.** At Zama the returning horse now goes for the rear of whichever Carthaginian line is locked with the
legions (seed 1: the mercenaries at 07:40; seeds 3-4: the second line). Pharsalus alone: -2.9 (Caesar wins 2 of
4 with the switch alone, 4 of 4 without). In seeds 2 and 3 Labienus' horse survives the six cohorts, is recalled,
and is sent round to the rear of Caesar's centre instead of against the six cohorts, and the Caesarian army breaks.
That is the counterfactual of a Pompeian horse that BC 3.93 has routed: the masked mechanism is the cohorts'
failure to rout it (cavalry_decision_report.md, "Pharsalus").

**Why it is not adopted.** On main 1ae33f3 the three switches raise the audit's face3 by 13.4, and almost all of
it is Zama (7.5 -> 12.5 per run with `recall_rear_k`, 7.5 with it off): the veterans of Italy stand Idle on their
ground, facing the Roman foot, while Masinissa's horse rides round behind them to the line it is sent against
(seed 1: 228 body-snapshots of "Veterans of Italy, Idle, nearest free enemy Numidians (Masinissa)"). A line
holding its ground does not turn on enemy horse in its rear that is not coming at it (tactics.rs `front_threat`
turns only for a threat within charge reach or closing). Whether the veterans should face about there, or the
horse should not ride round a fresh line to reach a locked one, is the facing owner's (mr_) question; the switch
waits on it. The Zama score is also lower with it on 1ae33f3 (72.0 against 79.9 alone), for the reason in
"On the rebased main".

## 3. Where a bolting elephant goes (`eleph_open_k`, adopted)

**Root cause.** `rampage_away` sends a maddened beast straight away from the nearest enemy (±60°). A broken beast
that does not rampage flees with the fugitives' rule, toward its own side's retreat bearing. Either way the
Zama elephants run back through their own mercenaries and second line. No horse is frightened by its own side's
beasts (`horse_fear_k` skips them), and a bolting beast is not counted at all (the list holds only formed beasts).

**Mechanism** (decision logic only, tactics.rs `eleph_open_bearing`, and morale.rs `horse_fear`):
- **Direction.** Of the bearings within a right angle of "away from the pain", in 15° steps, the beast takes the
  nearest to it along which its own width of ground is clear of every formed body for the 100 m of a rampage step.
  With no clear way it goes straight back through whatever stands there.
- **A broken elephant bolts.** It takes that direction as a rampage (the existing trampling, friend or foe), instead
  of making for the rear like a crowd of men.
- **Horses.** A bolting beast frightens any horse it bears down on, its own side's too (the existing `horse_fear`
  rule: within 200 m and closing, or touching).
- The footprint and the collision of the beasts (movement.rs) are not touched (el_ agent's area).

**Sources.**
- Polybius 15.12.2 [V]: at the Roman trumpets "some of the animals took fright and at once turned tail and rushed
  back upon the Numidians", the Carthaginian left-wing horse; 15.12.3-4 [V]: others went down the lanes or out to
  the flank.
- Livy 30.33.13-16: the beasts on the left turned on the Moors and Numidians; others, driven out of the lanes, fell
  on the Carthaginian horse of the right wing.
- Arrian 5.17.5-7: at the Hydaspes, hemmed in all round by the horse, with no open ground, they trampled their own
  men.

**Effect.** Zama seed 2: by 07:10 the beasts have fanned out round both ends of the line (x 800-1500 on the west,
4050-4650 on the east), not back through the mercenaries. They pass behind the Carthaginian horse, which has
already ridden forward, so Laelius still loses the horse fight in seeds 2 and 4: the stampede comes before the
horse fight is joined, while in Polybius it is the trumpets at the moment of the charge.

## Audit

**Adopted switch, `eleph_open_k` alone, main 286f39f** (the final gate; sums over the four elephant battles of the
per-battle mean of seeds 1-4, 300 s snapshots, `--scen`): overlap 0 -> 0, xcross 0 -> 0, rout_thru 0.09 -> 0.08,
face3_pct 93.2 -> 88.4 (-4.8), holes 7.86 -> 6.63, drift_idle 0 -> 0, idle_off 2.59 -> 2.39, edge 0.54 -> 0.59,
teleport and enemy_in 0. Better or level.

**The same on main 1ae33f3** (sums over the four elephant battles of the per-battle
mean of seeds 1-4, 300 s snapshots, `--scen`; the other battles cannot change):

| metric | base | eleph_open_k | delta |
|---|---|---|---|
| overlap | 1.31 | 1.10 | -0.21 |
| xcross | 0.61 | 0.62 | +0.01 |
| rout_thru | 0.05 | 0.02 | -0.03 |
| face3_pct | 84.0 | 85.7 | +1.7 (Hydaspes 28.9 -> 31.2 on three seeds, Gaugamela identical) |
| holes | 5.78 | 6.04 | +0.26 |
| drift_idle | 0.00 | 0.00 | 0 |
| idle_off | 2.19 | 2.62 | +0.43 |
| edge | 0.99 | 0.71 | -0.28 |
| teleport, enemy_in | 0 | 0 | 0 |

Level: every move is inside the seed spread of the base (Hydaspes face3 25.0-32.0 across seeds).

**All three, main 1ae33f3, 15 battles:** overlap 4.35 -> 4.22, xcross 1.29 -> 1.19, face3_pct 258.9 -> 272.2
(+13.4, Zama), holes 19.65 -> 19.43, drift_idle 0.01 -> 0.03, idle_off 6.05 -> 7.53, edge 1.74 -> 0.96.
**The pair (`wing_pursuit_k` + `eleph_open_k`), 1ae33f3:** face3_pct 258.9 -> 267.2 (+8.4: Gaugamela +4.9 in all four
seeds, from `wing_pursuit_k`, since with it off Gaugamela is identical to the base), idle_off +0.63, drift_idle 0.01
-> 0.01, edge -0.26, overlap -0.46.

**All three, main fd71802, 15 battles** (the first gate):

| metric | base | all three | delta |
|---|---|---|---|
| overlap | 3.58 | 2.92 | -0.66 |
| xcross | 0.93 | 0.86 | -0.07 |
| rout_thru | 0.06 | 0.03 | -0.03 |
| enemy_in | 0 | 0 | 0 |
| face3_pct | 250.2 | 247.8 | -2.4 |
| holes | 18.65 | 17.52 | -1.13 |
| drift_idle | 0.04 | 0.08 | +0.04 |
| idle_off | 7.25 | 6.32 | -0.93 |
| edge | 1.89 | 1.47 | -0.42 (Zama 0.46 -> 0.10; Gaugamela 0.03 -> 0.26) |
| teleport | 0 | 0 | 0 |
| drift (old, informational) | 3.11 | 2.90 | -0.21 |

- **drift_idle +0.04** is one run: Pharsalus s2, 0.03 -> 0.16 (the rest is level; Zama s3 0.02). In that run Pompey's
  horse is recalled at 07:42 and marches to its waypoints behind Caesar's centre. An attack order with waypoints
  labels a body Idle while it marches to a waypoint once it is near its goal (tactics.rs, the "nobody within
  reach" branch takes `act` from the distance to `goal`, not to the next waypoint), so the audit counts the
  march as idle metres. The scripted Pompeian horse order with a waypoint (06:58) shows the same label at the
  base (`BSIM_DEBUG_MV`: `mode=Attack act=Idle ... via=1 speed=2.43`). It is the label, not a slide; the base's own
  block-to-block spread of drift_idle is 0.03-0.13 (cavalry_decision_report.md).
- **Gaugamela edge 0.03 -> 0.26** (seeds 2 and 4, Persian right-wing horse standing at the map edge from 09:15).
  It moves with `wing_pursuit_k` or `eleph_open_k` turned off alone (seed 4: 0.60 -> 0.12 and 0.01), so it is a
  changed course, not one switch. The fugitives stop because no enemy is within 900 m (movement.rs fugitive rule)
  after the army pursuit has passed them by.
- Everything else is level or better.

## Cannae and Gaugamela

Cannae and Gaugamela with all three switches on main fd71802 (with the adopted `eleph_open_k` alone neither
changes: Cannae has no elephants, Gaugamela scores 81.7 at both arms on 1ae33f3):

- **Cannae** +0.1. Hasdrubal's first order (`pursue: true` against the Roman horse by the river) is replaced by
  the scripted order to sweep behind the Roman line (`pursue: false`), which ends the wing pursuit, as in Polybius
  3.116.6-8. `rear_taken` median unchanged (1.0), closeness 1.00 -> 0.88 (one run).
- **Gaugamela** +0.9. Recalls unchanged in kind (Aretes' horse at 08:35). Fugitives at the map edge: at the base
  the audit's `edge` is 0.03 per run (seeds 1-4), down from the 1.70 / 8 runs of command2_report.md (flee_round_k and
  fug_solid_k landed since). With the three switches it is 0.26 (above). The cause is the fugitive rule that stops
  a fugitive once no enemy is within 900 m, wherever it stands, including at the edge of the field; the recall is not
  involved (`recall_rear_k` off alone leaves it unchanged). That rule is the fugitive movement's (the flee/pursuit
  owner's), so it is not changed here: a fugitive at the edge of the field should go on off it.

## On the rebased main (1ae33f3)

The rout-attrition set slows the infantry fight: at the base the Carthaginian army now breaks at 08:47-09:30, and
in seed 2 Masinissa, sent by the old recall first at the Carthaginian horse of the other wing and then from one
target to the next, reaches the veterans' rear at 09:28 (`k_cav_rear` passes 1 of 4, closeness 0.40). With the
three switches Zama is -5.0 (79.9 -> 74.9), each of the two pursuit switches alone costs it (`wing_pursuit_k`
75.1, `recall_rear_k` 72.0; `eleph_open_k` alone 80.6):
- Masinissa now rides the allies off the field and is back at 07:39-07:44, and Laelius at 07:28-07:32; both go for
  the rear of the main fight, which at that hour is the mercenaries. The mercenaries go sooner, the veterans are
  engaged at 07:47 instead of about 09:00 (`k_vets_waited` 0.99 -> 0.45, `k_vets_clash` 0.58 -> 0.38), and the horse
  is in the infantry fight from 07:40 (`k_cav_rear` 0.40 -> 0.07).
- **Masked mechanism: the off-field time.** The horse comes back when the last beaten body has left the map, because
  a horse body that is not in the `Pursuing` act (Masinissa's javelin horse rides the fugitives down under its
  attack order, firing and charging) never follows fugitives off the map, and fugitives on the map stop running once
  no enemy is within 900 m, so the beaten wing re-forms near the edge and is broken again there. In the sources the
  wing is pursued off the field and comes back after the veterans' fight has begun (Polybius 15.14.7). What is
  missing is a commanded pursuit that leaves the field with its quarry and comes back after the ride out and back
  (Hell. 5.3.2: 90 stadia to the refuge). The base reaches the veterans' rear later only because the old recall
  sends the horse first against the other wing's horse.

## What remains

- **`k_cav_rear`.** On fd71802 it failed 4/4 in every arm: the Carthaginian army broke at 07:57-08:18 (47-57% lost
  or fleeing), an hour before the veterans' clash expected at about 09:00. On 1ae33f3 the army breaks at 08:47-09:30
  and the base passes it in 1 of 4 seeds by the old recall's detour (see "On the rebased main"). The horse comes back
  at 07:40-08:05 and goes for the line that is then locked, the mercenaries or the second line. The rear charge
  on the veterans needs the infantry timeline (army break and the veterans' engagement), which is not this area.
- **A commanded pursuit that leaves the field with its quarry**, so that `wing_pursuit_k` takes the horse away for the
  ride out and back instead of to the map edge (the javelin horse at Zama rides the fugitives down under its attack
  order and never enters the `Pursuing` act that `flee_off_pursuit` follows off the map).
- **The off-field time** is set by the horses' wind at the canter and the walk back (a few kilometres). No source
  gives the hours of a wing pursuit; Hell. 5.3.2 gives 90 stadia to a refuge. The scenarios have no refuge for
  a beaten horse wing beyond the map edge, and fugitives on the map still stop once no enemy is within 450-900 m.
- **The stampede's timing at Zama**: the beasts break before the horse fight, so they rarely reach the
  Carthaginian horse while it stands. The elephant charge order and the horses' advance are scenario timing.
- **Pharsalus**: the six cohorts must rout Pompey's horse (BC 3.93); while they do not, the returning horse is
  dangerous wherever it is sent.
- **Fugitives at the edge of the field** stop there once no enemy is within 900 m (Gaugamela 0.26 per run). For the
  flee/pursuit owner: a fugitive at the edge goes on off it.
- **The Idle label of an attack march to a waypoint** (tactics.rs "nobody within reach": `act` from the distance to
  `goal`, not to the next waypoint) puts such marches in drift_idle.

**Adopted:** `eleph_open_k` 1. `wing_pursuit_k` and `recall_rear_k` are in the engine at 0, ready to retest once the
horse can follow its quarry off the map (above) and the facing question of section 2 is settled.

## Files

- tuning.rs: `wing_pursuit_k`, `recall_rear_k`, `eleph_open_k` (new).
- tactics.rs: `wing_pursuit`, `pursuit_limit`, `eleph_open_bearing`, the broken elephant's bolt; a
  `BSIM_DEBUG_RECALL` line at each mounted pursuit's end with its cause.
- movement.rs: `pursuit_canter` for a wing pursuit; `flee_off_pursuit` time off for a wing pursuit.
- command.rs: `recall_pursuit` waits while the quarry is on the field (ordered pursuit); `main_fight_rear`.
- morale.rs: `horse_fear` counts bolting beasts of either side.
