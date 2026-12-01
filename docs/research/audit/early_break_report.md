# Early army breaks and leaders who never fall: report

Base: origin/main ba82759. The pod was down, so every A/B here is local, paired seeds, `battlesim eval`
(fidelity per battle). The noise threshold on the summed real-battle delta is ±40 at 4 seeds and ±28 at 8.
The local host had 4 cores shared with three other agents (load 20-30), so runs were kept to single traces,
5-battle probes and one full suite per variant.

**Adopted:** the leader set `leader_risk_k 1.4, leader_stay_k 1, leader_kill_k 1` plus a new switch,
`leader_ride_k 1`. Full suite, seeds 1-4: **-3.2** (neutral). `battlesim inv` on 15 battles × seeds 1-4: 0 in
every count. The realism audit is below.

**Not landed (finding for the facing owner):** blocks in a held shield wall turn toward an enemy that is
fighting their neighbour. This is the largest single cause of the early Hastings break; see item 1.

## Where the points go (current main, 8 seeds)

| Points | Battle | Checkpoint | Cause found |
|---|---|---|---|
| 6.6 | Hastings | `en_breaks` 10:54 | fyrd blocks rout with almost no losses: flank/rear terms after they turn off the line (1a), archery (1b), open flank after an end block goes (1c) |
| 3.8 | Hastings | `k_long_assault` | a consequence: the English army has already broken by about 11:00, so there is no wall to assault (item 2) |
| 3.3 | Cannae | `rom_army_breaks` 07:48 | maniples routing after 0.2% losses: push → cramped → cohesion → pressure runaway (1d), contagion shocks (1e) |
| 4.0 | Cynoscephalae | `mac_breaks` 10:04 | the same shove/flank terms; the army-break rule itself counts correctly (1f) |
| 4.8 | Leuctra | `cleombrotus_falls` | the Spartans win in the sim (Thebans break 13:34 at seed 1): the Leuctra mechanism owner's battle |
| 4.3 | Thermopylae | `leonidas_killed` | the old leader model left him outside his own body's losses; fixed (item 3) |
| 3.1 | Hastings | `harold_killed` | now killed (11:10-11:17 median), but at the early break, not at dusk |

## 1. Why whole armies break so fast

**The army-break rule is not the cause.** `BSIM_DEBUG_ARMY=cmd` over Hastings, Cannae, Cynoscephalae,
Pharsalus and Zama (seed 1) shows:
- Demoralization stays at 0.000 until the break, so the standing `m_army_drain × demor` drain plays no part
  before it. The "army" share in the run summary's drain table is drain taken after the break.
- The threshold falls to theta × resolve (0.39-0.45) once every command has a body in the fight
  (`army_commit_k`). That is the sourced 25-40% of the committed line (morale_cohesion.md 8).
- The lost-or-fleeing share then climbs because dozens of bodies rout one after another.

So the army breaks early because its **bodies** rout early, and they rout with almost no losses.
Losses at rout, p50 (seed 2):

| Battle | Side | Losses at rout | Melee before rout, p50 |
|---|---|---|---|
| Hastings | English | 2.5% | 3.6 min |
| Cannae | Romans | 0.2% | 8.2 min |
| Cynoscephalae | Macedonians | 1.6% | 11.8 min |

Sabin (JRS 90, 2000, p. 15) has lines breaking from loss and fatigue accumulated over hours. The drains that
do this are the ones not tied to losses: the flank term, the push term, contagion and fatigue.

**1a. Hastings: a shield-wall block turns off the line and is struck in the rear.** Trace: seed 1,
`Fyrd (western shires) 5`.
- 09:56: Norman infantry 1 is fighting the neighbouring Fyrd 4. Fyrd 5 is on a Hold order, and its facing
  swings from -180 to -110..-130 toward that enemy. The cause is `front_threat` (tactics.rs, under
  `front_k`): any enemy within charge reach and less than 90° off the standing front counts as a threat,
  even one that stands across the front of an abutting friend in the same line.
- 09:57: the Norman body then charges Fyrd 5. `BSIM_DEBUG_MELEE` classes the contact as **Rear** for the
  whole fight.
- Morale falls 0.90 → 0.24 in 6 minutes, with F (flank/rear) 0.13/min and X (push) 0.04/min, and **not one
  man lost** (475 → 475). The block routs at 10:05.

Experiment (switch `eb_line_k`, not landed; diff kept at /tmp/claude-0/eb_res/with_line.diff): `front_threat`
ignores an enemy met on the front of a formed friend whose flank abuts this body (gap < 5 m) and who faces the
same way, so the neighbour in line meets it.

| Battle | Base | eb_line_k |
|---|---|---|
| Hastings | 61.4 | 62.0 |
| Cannae | 67.3 | 72.0 |
| Cynoscephalae | 71.1 | 70.3 |
| Thermopylae | 66.4 | 66.4 |
| Leuctra | 55.6 | 55.0 |
| **Sum** | | **+3.9** |

Under `eb_line_k` at Hastings:
- `en_breaks` moves from 10:52 to 11:19 and `k_long_assault` from 0 to 29 of 241 minutes.
- At seed 1 the west wing holds and the Breton division is the one that flees, as in William of Poitiers.

This is in tactics.rs facing, another agent's area, so it is handed over, not landed.

**1b. Hastings: archery.** `Fyrd (eastern shires) 6` routs at 09:28, before any foot contact.
- Two Franco-Flemish archer bodies (about 290 bows and 73 crossbows) shoot at it from 160 m and take about
  1%/min (475 → 398 men in 15 minutes).
- Morale drains at L 0.03 + U 0.03 + S 0.01 against recovery 0.03.
- The break follows from the loss rate. Whether 1%/min against a shield wall uphill is right belongs to the
  fire-lethality owner (`shots × cas` per tick: shortbow 0.16%, crossbow 1.25% per missile).

**1c. Hastings: open flank.** Under `eb_line_k`, `Fyrd (eastern shires) 5` loses its neighbour (E6, routed by
the archery). From 10:11 it takes the flat flank term at 0.14/min from horse wheeling round the open end, and
routs at 10:15 with 1% losses.
- The flat flank drain (`m_flank` 0.10, `m_rear` 0.18 per min × weight × sens, unsourced as a rate) is the
  largest term before routs: Hastings 25-29%, Thermopylae 35%, Cannae 18%.
- The sourced alternative `flank_harm` (morale_cohesion.md 3: flank ×2, rear ×3 on the harm rate) was probed
  alone: +3.0 on the five battles (Hastings 61.4 → 61.3, Leuctra +4.8, Cynoscephalae -1.7). That is not enough
  to justify reopening it; it was rejected with support_push_k in the adoption sweep.

**1d. Cannae: the shove runaway.** Trace: seed 1, `Hastati L 10`, 520 men, against `Libyans E 5`.
- Contact at 07:15. Pressure is 46 against 87, so the push magnitude s is 0.31, growing to 0.98.
- The maniple stands about 60 m ahead of its line. Hastati L 11 is closing behind it on an Attack order, so
  `room_behind` is false and the body is "cramped" every tick.
- The push cohesion loss (`push_coh` 0.3/min × mag × share × cramped) takes cohesion from 1.00 to 0.00 in
  6 minutes.
- Pressure carries cohesion twice: `fighting_order(coh)` and `files_intact(coh)` in the depth law. Pressure
  therefore falls with cohesion (46 → 0.2), the magnitude rises, and the loop runs away.
- Morale drains through `m_push × push_tick` (0.03-0.057/min), which recovery cannot offset in contact
  (`contact_rec_k` 3).
- Result: rout at 07:21 with 12 men lost (2.3%).

Two notes:
- `m_push` is flagged unsourced in rates_audit M25 and morale_audit [8]. The sourced replacement, a cost per
  metre of ground given (`push_ground_k`), was A/B'd in push_depth_report.md (sum -12.8 to +0.4) and not
  adopted.
- The cohesion-in-pressure double count is a combat.rs `melee_power` question.

Both are reported here, not changed, because they touch the shove and pike work of other agents.

**1e. Contagion shocks are invisible in the drain accounting.** The one-time shock to witnesses of a new
rout (`m_contagion_shock`, up to 0.07 × 2 × (1.3 - 0.6q)) is subtracted from morale directly and never added
to `mdrain_acc`.
- Seed 1 `Hastati L 10`: steps of 0.13 at t = 3010 s and 3070 s, as neighbours routed.
- So the "by cause" table under-reports contagion. It is the propagation path from a broken wing.

**1f. Do broken wings over-propagate?** Not through the army rule. The rule counts a routing body at half its
men plus its losses, and only committed commands. It propagates through:
- the local contagion shock and drain (1e);
- open flanks (1c);
- `army_commit_k`, which puts an engaged command's idle supports in the committed line. This lowers the
  threshold from about 2.7 to 0.39 at Cannae when the infantry engages (t = 1,800 → 2,400 s). That is the
  rule's sourced design (Clausewitz IV.4), not a fault.

## 2. Why the attackers at Hastings disengage (`k_long_assault`)

It is not the attack cycle, recall or feigned flight:
- In every base seed the English army breaks between 10:36 and 11:01. The army-wide withdrawal follows,
  and the Normans take the crest at about 10:37 (seed 1 events).
- The feigned flights are still ordered at 12:32 and 14:35, but there is no wall left to feign before.
- With the wall holding longer (`eb_line_k`) the long assault partly returns: 29 of 241 minutes.

The fix is the English break: items 1a-1c.

## 3. Why leaders in the fighting line never die

The leader report's model (leader_risk_report.md, 7e3465c) had never been adopted, and the old model was
still the default:
- it double counts the body's mean loss over every body within 25 m;
- a front leader is re-placed each tick on whichever body of his command is nearest the enemy, so he leaves
  a body the moment it routs or is cut down.

Trace: Thermopylae, seed 1, old model. Leonidas' summed hit probability over the day was 0.28, from 652
debug hits. The Spartiates lost 66% of their men, but he was "with" them for only about 9% of those losses.

The leader set (in the code since 7e3465c):
- `leader_risk_k 1.4`: per hit on the one body he is with, the hazard of his post (the front band in melee),
  × his armour (the engine's own penetration law) × his mount × 1.4, the officer-to-men hazard ratio (Fox;
  Dumas & Vedel-Petersen; Agincourt lords; params/leader_risk.md).
- `leader_stay_k 1`: he cannot leave a body he leads in melee, or a broken body with the enemy within 30 m.
- `leader_kill_k 1`: a hit kills with the cause's own kill fraction, and a second wound puts him out.

New here, **`leader_ride_k 1`** (command.rs). It answers the report's open item: Philip, Labienus and Porus
died caught in broken bodies.
- A mounted leader (with a mounted body, or one not fighting on foot in the front rank) is held in a broken
  body only while that body is cut off (`World::cut_off`, the same test as surrender).
- Otherwise he rides clear ahead of the fugitives: Philip with a few horse and foot (Polybius 18.26.4-5);
  Pompey to his camp (Caesar BC 3.94.5-96.3).
- A man on foot in the front rank (Leonidas, Paullus, Cleombrotus) still goes where his men go.
- A variant releasing foot leaders as well (`leader_ride_k 2`) changed nothing measurable (Cynoscephalae
  67.2). Philip is killed by crush casualties while his phalanx is still locked in melee, which the stay rule
  rightly covers. It is not adopted.

**A/B, full suite, seeds 1-4, paired (base = main defaults).**

| Battle | Base | Leader set + ride | Δ |
|---|---|---|---|
| Agincourt | 84.7 | 83.8 | -0.9 |
| Austerlitz | 73.6 | 73.6 | 0.0 |
| Cannae | 67.3 | 69.0 | +1.7 |
| Cowpens | 72.0 | 72.0 | 0.0 |
| Cynoscephalae | 71.1 | 67.1 | -4.0 |
| Gaugamela | 81.6 | 81.7 | +0.1 |
| Hastings | 61.4 | 61.3 | -0.1 |
| Hydaspes | 59.4 | 60.6 | +1.2 |
| Leuctra | 55.6 | 54.8 | -0.8 |
| Marathon | 81.0 | 79.3 | -1.7 |
| Pharsalus | 75.6 | 75.6 | 0.0 |
| Pydna | 80.0 | 80.0 | 0.0 |
| Thermopylae | 66.4 | 68.3 | +1.9 |
| Waterloo | 73.7 | 72.9 | -0.8 |
| Zama | 71.7 | 71.7 | 0.0 |
| **Sum** | | | **-3.2** (neutral, threshold ±40) |

Effects on the leader checkpoints:
- `leonidas_killed`: never → median 09:30 (window 09:15-12:00).
- `harold_killed`: never → median 11:10-11:17. He now falls at the early English break, not at dusk; that is
  item 1, not the leader model.
- `cleombrotus_falls`: still never, because the Spartans win Leuctra in the sim.

Cynoscephalae -4.0:
- `philip_lives` costs 0.5 points: Philip is killed in 2 of 4 seeds by crush losses while his phalanx is
  locked.
- `rom_win` costs 1.1 points: seed 1 flips to a Macedonian win with no leader death, a butterfly of the
  changed RNG draws.

## Gates

- `battlesim inv`, 15 battles × seeds 1-4 under the adopted set, also re-run on the tree rebased onto adf0b04 (cavalry decision, path_k): 60 runs, cap_viol 0, enemy_in 0, friend_ovl
  0, friend_ovl90 0, friend_stuck 0, friend_xcross 0, leader_viol 0.
- Realism audit, 15 battles × seeds 1-4 (snapshots every 300 s), judged by drift_idle: **level.**

| Measure | Base | Adopted | Note |
|---|---|---|---|
| drift_idle | 0.03 | 0.03 | the gate measure |
| holes | 19.31 | 17.67 | |
| rout_thru | 2.25 | 2.21 | |
| overlap | 2.84 | 3.55 | spread over Hydaspes +0.38, Cynoscephalae +0.22, Hastings +0.17, Austerlitz +0.15 and Waterloo -0.22; changed courses of battle, since the leader rules move no body (the noise reported in 474cc8b is ±0.67) |
| xcross | 0.92 | 1.66 | Hastings +0.59, Hydaspes +0.21 |
| face3_pct (sum) | 249.1 | 251.8 | |
| drift | 3.01 | 2.92 | |
- A/B: -3.2 at 4 seeds (neutral).

## What remains

1. The facing fix (1a), for the facing owner. Experimental code: /tmp/claude-0/eb_res/with_line.diff
   (`neighbour_fronts` in `front_threat`). +3.9 on five battles, Hastings break +27 min, Cannae +4.7.
2. Fire lethality against a shield wall (1b): 1%/min from about 360 bows at 160 m.
3. The flat flank/rear drain and `m_push` are unsourced rates that break bodies with no losses (1c, 1d).
   Their sourced replacements (`flank_harm`, `push_ground_k`) exist but are neutral to negative as
   measured. The pressure law also counts cohesion twice (`fighting_order` and `files_intact`).
4. Log the contagion shock in `mdrain_acc` (1e), so that the drain tables show it.
5. Harold dies at the early break, not at dusk. The Hastings break has to move before his death can.
