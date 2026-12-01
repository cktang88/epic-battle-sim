# Bodies that rout with almost no losses: report

Base: origin/main fd71802 (rebased from 65dd5d6). The pod was down, so every A/B here is local, paired seeds,
`battlesim eval` (fidelity per battle). The noise threshold on the summed real-battle delta is ±40 at 4 seeds and
±28 at 8. The host's 4 cores were shared with other agents (load 15-26), so each probe was one full suite at
seeds 1-4.

**Adopted (one bundle, defaults flipped):**

| Item | Switch | Default now |
|---|---|---|
| 1. Facing in a held line | `line_keep_k` (new) | 1 |
| 2. Cohesion counted twice in the push | `press_once_k` (new) | 1 |
| 3a. Push drain | `m_push` 0.12 → 0, with `push_ground_k` 0.005, `push_ground_m` 100, `push_ground_regain` 1, `push_ground_room` 1 (existing) | as listed |
| 3b. Flat flank drain | `flank_harm` (existing) | 1 |
| 4. Rout-contagion shock | `rout_shock_k` (new); the shock is now logged in the drain tables | 1 |
| 5. Archery against the shield wall | `resupply` (existing) | 1 |

- A/B, full suite, seeds 1-4, on the rebased tree: **-4.5** (neutral, threshold ±40). Before the rebase, on
  65dd5d6: **+0.6**.
- `battlesim inv`, 15 battles × seeds 1-4: **0** in every count, `fug_in` included.
- Realism audit, 15 battles × seeds 1-4: **drift_idle 0.07 → 0.04** (better); the table is under Gates.

## Losses at rout, before and after

The engine's own measure is `battlesim run`'s "losses at rout p50", taken over the bodies that had been in melee
when they routed. It mixes two kinds of rout: a body that breaks while its army still stands (what this work is
about), and a body that runs once its army has broken. A diagnostic line now gives the first kind alone ("losses
at rout before the army break", main.rs). Below is the median of the per-seed p50s over seeds 1-4. The per-seed
values are in brackets.

| Battle | Side | p50, all routs after melee: base → adopted | p50, routs before the army break: base → adopted |
|---|---|---|---|
| Hastings | English | 4.9% (5.1, 10.1, 4.7, 3.6) → 3.5% (1.7, 2.7, 7.4, 4.2) | 5.8% (6.1, 9.9, 5.5, 3.6) → 6.6% (4.2, 8.0, 7.4, 5.7) |
| Hastings | Normans | 0.8% → 0.9% | 0.8% → 0.9% |
| Cannae | Romans | 0.2% (0.2, 0.2, 0.2, 0.2) → 0.4% (0.4, 0.4, 0.2, 0.8) | 0.3% (0.4, 0.2, 0.4, 0.2) → 0.6% (0.8, 0.4, 0.2, 1.2) |
| Cannae | Carthaginians | 0.7% → 2.7% | 0.7% → 2.7% |
| Cynoscephalae | Macedonians | 0.9% (1.0, 0.8, 1.2, 0.8) → 1.4% (1.2, 1.6, 1.2, 1.6) | 0.9% (1.2, 0.8, 1.0, 0.8) → 1.2% (1.2, 1.6, 0.4, 1.2) |
| Cynoscephalae | Romans | 0.0% → 0.8% | 0.0% → 0.8% |
| Pydna | Macedonians | 3.1% → 3.7% | 3.7% (3.1, 3.9, 5.1, 3.5) → 6.2% (6.6, 8.2, 4.0, 5.9) |
| Pydna | Romans | 0.7% → 0.7% | 0.7% → 0.7% |

eb_'s seed-2 figures on 65dd5d6 were Hastings 2.5%, Cannae 0.2%, Cynoscephalae 1.6%. On the rebased base the
measure moves from seed to seed by more than that.

Army break, median over seeds 1-4 (eval checkpoints):

| Battle | Checkpoint | Base | Adopted | History |
|---|---|---|---|---|
| Hastings | `en_breaks` | 10:44 | 11:48 | 16:00-18:30 |
| Hastings | `k_long_assault` | 0 of 241 min | 76 of 241 min | |
| Cannae | `rom_army_breaks` | 07:58 | 08:06 | 08:30-13:00 |
| Cynoscephalae | `mac_breaks` | 09:48 | 10:00 | 10:30-12:30 |
| Pydna | `mac_breaks` | 16:11 | 17:28 | 16:00-18:00 |

On 65dd5d6, before the rebase, the same bundle moved Hastings from 10:38 to 12:25 and `k_long_assault` from 0 to
190 of 241 minutes.

**The losses at rout rose only a little (before the army break: Hastings 5.8% → 6.6%, Cannae Romans 0.3% → 0.6%,
Cynoscephalae Macedonians 0.9% → 1.2%, Pydna Macedonians 3.7% → 6.2%), and that is the main finding.** Taking
out the flat drains moved the breaks later, but bodies still rout at a few percent. The reason is the melee itself: formed bodies in contact kill
almost nobody. `battlesim run` (seed 2, adopted defaults):

| Battle | Engaged man-minutes (side 1 / side 2) | Melee casualties | Rate per engaged man-minute |
|---|---|---|---|
| Hastings | 84,117 / 77,894 | 44 / 41 | 0.00052 / 0.00053 |
| Cannae | 25,738 / 41,670 | 26 / 20 | 0.00101 / 0.00048 |
| Cynoscephalae | 42,324 / 23,296 | 26 / 44 | 0.00061 / 0.00189 |

- casualty_report.md derives the sourced rate for formed foot that keeps the safety distance: 0.0041 dead per
  engaged man-minute × `safety_duty` 0.35 ≈ 0.0014. That gives victors about 5% dead over two hours (Krentz,
  Vegetius 3.9, Sabin JRS 2000).
- The engine runs at about a third of that.
- Example: `Fyrd (eastern shires) 5`, Hastings seed 1, was in melee from 10:00 to 10:17 and lost 0 men (lr 0.000).
- So whatever drains a body's morale, it cannot have lost much when it goes. With the flat drains gone, the
  table of drains before routs is now led by fatigue (Hastings 43%/54%), the army term and contagion, not the
  flank term (27% → 6%).
- This belongs to the casualty owner (melee lethality, `melee_mult`, `safety_k`), not to the drains. It is the
  largest open item for "losses at rout".

## 1. Facing in a held line (`line_keep_k`)

**Root cause.** `front_threat` (tactics.rs) turns a holding body toward any enemy within charge reach and less
than 90° off its standing front. That includes an enemy standing across the front of an abutting friend in the
same line. Hastings seed 1 (early_break_report.md 1a): Fyrd W5 turned 50-70° toward the Norman body fighting
Fyrd W4, was then charged by it in the rear, and fell from morale 0.90 to 0.24 in 6 minutes with no man lost.

**Fix.** An enemy is ignored when it stands across the front of a formed, unbroken friend that:
- abuts the body (gap under 5 m: a man's interval plus the slack of the dressing);
- faces within 0.8 rad of the body's standing front (`home`, not the current facing, so a block that has begun
  to turn does not lose the rule).

The neighbour meets that enemy on its own front. The rule reviews the eb_ experiment (`eb_line_k`) with one
change: it compares the friend with the body's standing front, not with its current facing.

**Sources.**
- Thucydides 5.71.1: each man draws close to the shield of the man on his right; the line relies on the
  neighbour to cover its open side.
- Asclepiodotus 10.1-4 and Arrian, Tactica 21: facing movements (klisis, epistrophe) are words of command executed
  by the whole unit, not by one part of a line on its own.
- Maurice, Strategikon 12.B.16: the line's orders before contact, "ordinem servate", every man keeps his place.
- William of Poitiers, Gesta Guillelmi 2.21-22: the English stood so close the dead could hardly fall.

**A/B alone (65dd5d6, 4 seeds): -3.9** (neutral; Pharsalus +4.5, Leuctra -3.8). The eb_ figure (+3.9 on five
battles, Hastings break +27 min) was on an older base. Alone it no longer moves the Hastings break (10:38 →
10:40) because the next block in turn then breaks under the flat flank drain (item 3b). In the bundle it is part
of the move to 11:48-12:25.

## 2. Cohesion counted twice in the push (`press_once_k`)

**Root cause.** `melee_power` takes the push pressure as `push_men × coh × depth_f × …`, where
- `coh = fighting_order(cohesion)`;
- `depth_f = 1 + depth_k ln(1 + ranks/n0) × files_intact(cohesion)`.

So the rear ranks' weight is multiplied by both measures of the same order. Pressure falls with roughly the square
of a disordered body's cohesion. The push magnitude then rises, which feeds `push_coh` and lowers cohesion again
(early_break_report.md 1d: a cramped maniple ran from cohesion 1 to 0 in 6 minutes and routed at 2.3% losses).

**Fix.** The two parts of the weight are added, each with its own measure:
- the front band's own shove, by `fighting_order` (as its blows are);
- the rear ranks' weight, by `files_intact` (already in `depth_f`; Polybius 18.30.4, 18.31: rear ranks add their
  bodily weight through closed files; a broken-up phalanx loses it).

At full order the pressure is unchanged (1 + depth). The default path's floating-point order is kept exactly.

**A/B alone: -17.9** (neutral). Leuctra -16.0 and Hydaspes -9.6. See Masked mechanisms.

## 3a. The push drain (`m_push`)

**Root cause.** `m_push × push_tick` (0.12/min at full shove) is a flat rate on the instantaneous shove, with no
source (rates_audit M25, morale_audit [8]). line_phalanx_report.md has it as the largest Roman drain at
Cynoscephalae (0.3-0.5 of morale per maniple) and 60% of the Roman drain at Pydna.

**Fix.** `m_push` is set to 0. The existing sourced mechanism takes its place: ground actually given costs
morale, escalating with the ground already given (push_depth_report.md):
- `push_ground_k` 0.005 per metre × sens × min(G/G0, 3);
- `push_ground_m` (G0) 100 m;
- `push_ground_regain` 1: ground taken back by coming on again is subtracted;
- `push_ground_room` 1: a body pinned by its own pressing ranks pays nothing.

Sources: Thucydides 4.96.3-6 (Delium, "step by step" and then flight); Xenophon, Hellenica 6.4.14; du Picq ("if
the withdrawal has a certain duration, terror comes"); Sabin JRS 2000 p. 14 (sway in bouts costs nothing net).
This is push_depth_report.md's variant E plus regain and room, the one that was neutral on the pod (+0.4).

**A/B:**
- `m_push` 0 alone: **-32.0** (neutral, close). Marathon -22.7: the Persians are no longer broken; Persian dead
  fall from 0.36 to 0.04 of their army.
- With `push_ground_*`: **-18.8** (Leuctra -11.2, Hastings -3.9).

**pedem_k.** A body stepping back from an intact hedge gives its ground at 0.2 (`give_ground`'s held factor), so
the pike fight at Pydna is not charged as a rout. Pydna with the bundle:
- Roman losses 0.004 → 0.023 of the army (band < 0.05);
- `mac_breaks` 16:11 → 17:28 (window 16:00-18:00);
- score +1.7.

Roman losses at rout are in the table above.

## 3b. The flat flank drain (`flank_harm`)

**Root cause.** `m_flank` 0.10 and `m_rear` 0.18 per minute × the threat's weight drain a threatened body whatever
happens to it.
- It was the largest term before routs: Hastings 27% of the English drain, Cannae 41% of the Carthaginian drain.
- Hastings seed 1, `Fyrd (eastern shires) 5` under `line_keep_k`: F 0.07-0.16/min for 7 minutes in melee with
  0 men lost; rout at 10:17.

**Fix.** The existing `flank_harm` (morale_cohesion.md 3: flank threat ×2, rear ×3 on the morale-loss rate; du
Picq's turned flank). The threat multiplies the harm the body suffers: losses, suppression, the push and shock
terms. A threat that harms nobody costs nothing by itself. The real cost of a flank attack is the casualties and
disorder it inflicts, through `flank_mult` and `rear_mult` in melee and `flank_hit`.

**A/B alone: +14.3** (Hydaspes +8.9, Zama +4.1, Leuctra -7.7). The adoption sweep had rejected it only inside a
five-switch set that failed on holes. Here holes are level (see Gates).

## 4. The rout-contagion shock (`rout_shock_k`)

**Root cause, two parts.**
- **Not logged.** The one-time shock to witnesses of a new rout (morale.rs, `m_contagion_shock` ×
  min(4 × share, 2) × (1.3 - 0.6q), up to 0.14 × that factor) was subtracted from morale directly and never
  entered `mdrain_acc`. The drain tables under-reported contagion.
- **Summed over neighbours.** Each rout gave a full fresh shock, so a line breaking piece by piece cost a witness
  several times what the same men breaking at once would. morale_cohesion.md 5 gives a one-time hit of
  0.05-0.10, and `army_news` and `reserve_shock` already cap it at f(S) = min(4S, 2). This is a per-pair effect
  summed over neighbours without sharing (modelling_principles.md 3). It is not double-counted with the
  continuing contagion drain (`m_contagion`, 0.02/min while neighbours run, morale_cohesion.md 5, a separate
  sourced term), with `contag_gap` (only how the distance is measured), or with `cascade_k` (orders, not morale).

**Fix.** A witness keeps S, the share of what it sees of its own side that it has seen break (the routers' men ×
(1 - d/r) over `friend_seen`). S fades over `demor_decay_s`. The witness takes only the increment
f(S1) - f(S0): the form of `reserve_shock` and `army_news`. The shock, old or new, is now added to `mdrain_acc`[4]
(contagion), so "morale drained before routs" shows it. Cannae seed 2: contagion is 18% of the Roman drain in the
base and 40% under the bundle, most of it the shock now being counted.

**A/B alone: -8.3** (neutral; Hydaspes -5.8).

## 5. Archery against the shield wall (`resupply`)

**Root cause.** Hastings seed 1: `Fyrd (eastern shires) 6` routed at 09:28 before any foot contact.
- Two Franco-Flemish archer bodies shoot at it from 160 m. Per 2 s tick, the 147 bows give 0.046 casualties and
  the 37 crossbows 0.030 (`BSIM_DEBUG_FIRE`).
- It goes from 475 to 374 men in 19 minutes, about 1.1% a minute.
- The cause is volume, not per-arrow lethality. The scenario gives each archer `ammo` 3.0 (120 arrows a man, no
  source; compensation_inventory.md 3). The archers shoot at 6 a minute without pause from 09:09 to 09:29.

**Against the sources.**
- William of Poitiers (Gesta 2.21-22) has the archers open and wound, but the wall holds. Archery comes back at
  the end of the day.
- Henry of Huntingdon (Historia Anglorum 6.30) and Wace (Roman de Rou, part III) have the high-angle shooting late
  in the day as what told.
- Neither has an archery phase at 09:00 that breaks a shield-wall block in 20 minutes.

**Against shield cover (cover_canopy_report.md).** I ran the sourced fire geometry (`fire_geo`, `fire_cover`,
`fire_canopy`, `fire_mdef`) on the same contact.
- At 162 m the shortbow comes down at 29°, and 73% of the hits fall into the ranks behind the front.
- Raised shields cover 91% of those (round 0.88 m shields on 0.75 m files), but a man with his shield raised has
  only his body armour in front. The multiplier on hits is 0.42 against the geometry's ×1.93 presented target.
- Net: the geometric model hits the wall about as hard as the old ×0.85/1.6 (0.074 against 0.046 per tick), and
  the block still routs at 09:24.
- So shield cover does not explain the ineffective early archery. The sources' answer is the supply of arrows.

**Fix.** The existing `resupply` (combat_realism_report.md 3). Each man carries one quiver of 24 arrows (the war
sheaf, conduct/agincourt.md 5.2) and walks back to the carts behind the knights for the next. The sources are the
Bayeux Tapestry's arms cart and the full quivers in the last-phase border, WP 2.21-22, and Plutarch, Crassus 25.1.
This retires the `ammo` 3.0 compensation. With it, E6 no longer routs to archery: seed 1, it routs at 10:11
after contact. The cycle gives the day's fire as quiver over cycle, not a magazine shot off at 6 a minute.

**A/B alone: +0.2.** Hastings is the only battle with a supply point. Its break moved 10:38 → 11:06 and
`k_long_assault` 0 → 10 minutes.

**Not adopted: `fire_harm`** (unanswered fire multiplies the harm it does, instead of the flat `m_unanswered`
0.03/min). It is the sourced form, but combat_realism_report.md has it WORSE at 16 seeds (-15.4). Here:
- with `resupply`: -2.5;
- in the bundle: +1.4, but Hastings -4.3, and the English army never breaks (seed median), the opposite error.

It needs the per-arrow lethality anchor below before it can be judged.

## Masked mechanisms (the score drops)

- **Leuctra, -8.2 (-10.2 before the rebase).** `spartan_army_breaks` never happens (rebased), or the right
  never routs (65dd5d6). The Theban column won through the flat push drain and the squared loss of pressure of a
  disordered body (`press_once_k` alone -16.0, `m_push` 0 alone -12.2). The 50-deep column's sourced weight (depth
  law, Xen. Hell. 6.4.12-14) and the ground it takes (`push_ground_k`) do not yet break the Spartan right
  alone. The missing mechanism is the killing at the collapse round the king (push_depth_report.md 4: Spartiates'
  dead about 0.3%), which is melee lethality again.
- **Marathon, -3.3 (-3.9).** The Persian wings break later (08:30 → 08:51) and their dead fall. The Greek wings
  won through the flat push drain.
- **Hastings `breton_rout`** never happens (-4 points of the -4.9). The Bretons broke at 10:37 through the flat
  flank drain. Against them the English wall now holds and the long assault is fought (+1.0 and +1.6 points),
  but nothing yet routs the Bretons from loss.
- **Cowpens -5.5 and Pharsalus -5.3 (rebased)** were +1.2 and +10.9 before the rebase. That is the seed noise of
  the suite (per-seed sd 7-47, adoption_sweep_report.md).

## Gates

- **A/B** (rebased on fd71802, seeds 1-4, paired; base = main defaults):

  | Battle | Base | Adopted | Δ |
  |---|---|---|---|
  | Agincourt | 84.5 | 84.8 | +0.3 |
  | Austerlitz | 71.9 | 72.2 | +0.3 |
  | Cannae | 67.3 | 68.6 | +1.3 |
  | Cowpens | 72.8 | 67.3 | -5.5 |
  | Cynoscephalae | 74.5 | 75.0 | +0.5 |
  | Gaugamela | 80.5 | 81.7 | +1.2 |
  | Hastings | 64.4 | 59.5 | -4.9 |
  | Hydaspes | 63.8 | 70.1 | +6.3 |
  | Leuctra | 71.2 | 63.0 | -8.2 |
  | Marathon | 79.9 | 76.6 | -3.3 |
  | Pharsalus | 83.1 | 77.8 | -5.3 |
  | Pydna | 82.7 | 84.4 | +1.7 |
  | Thermopylae | 72.9 | 78.2 | +5.3 |
  | Waterloo | 72.5 | 73.2 | +0.7 |
  | Zama | 74.8 | 79.9 | +5.1 |
  | **Sum** | | | **-4.5** (neutral, ±40) |

  Per-switch probes on 65dd5d6, seeds 1-4 (threshold ±40): `line_keep_k` -3.9; `press_once_k` -17.9;
  `rout_shock_k` -8.3; `flank_harm` +14.3; `m_push` 0 + `push_ground_*` -18.8; `m_push` 0 alone -32.0;
  `resupply` +0.2; `resupply` + `fire_harm` -2.5; the bundle +0.6; the bundle + `fire_harm` +1.4. None needed the
  8-seed extension: the bundle is far inside ±40, and the one probe near the threshold (`m_push` 0 alone) is not
  adopted on its own.

- **Invariants** (`battlesim inv`, 15 battles × seeds 1-4, adopted defaults): 60 runs, cap_viol 0, enemy_in 0, friend_ovl 0, friend_ovl90 0, friend_stuck 0, friend_xcross 0,
  leader_viol 0, fug_in 0 (the base also 0). Also 0 on 65dd5d6 before the rebase.
- **Realism audit** (15 battles × seeds 1-4, snapshots every 300 s):

  | Measure | Base | Adopted | Before the rebase (65dd5d6): base → adopted |
  |---|---|---|---|
  | **drift_idle** (the gate) | 0.07 | **0.04** | 0.20 → 0.09 |
  | overlap | 3.79 | 4.42 | 3.49 → 3.91 (Austerlitz +0.5-0.6 both times; reported noise ±0.67) |
  | xcross | 1.06 | 1.37 | 1.71 → 1.17 |
  | rout_thru | 0.20 | 0.12 | 2.09 → 2.11 |
  | holes | 18.67 | 19.66 | 17.14 → 17.24 |
  | face3_pct (sum) | 257.3 | 266.1 | 264.8 → 271.9 |
  | drift | 3.15 | 3.49 | 3.08 → 3.07 |
  | idle_off | 7.46 | 6.16 | 7.21 → 6.18 |

  drift_idle is better in both runs. xcross and holes change sign between the two runs (noise). Overlap and
  face3 rise both times. face3 is spread over battles whose sign flips between runs (Leuctra -4.4 then +6.6),
  apart from Hastings (+9.6, +2.8). There the wall now stands for hours with Normans across the front of the
  neighbouring blocks, which `line_keep_k` keeps facing their own front: the samples taken there are the rule
  working, not bodies looking away from a body that threatens them.

- **cargo test -p battlesim** (release): all pass.

## Files

- tactics.rs: `neighbour_fronts`, used in `front_threat` (`line_keep_k`).
- combat.rs: the pressure in `melee_power` (`press_once_k`).
- morale.rs: the rout shock (`rout_shock_k`, `rout_seen`/`rout_seen_t` on the element), logged in `mdrain_acc`[4];
  `rout_melee` now records whether the side was unbroken.
- tuning.rs: the three new switches, and the new defaults for `m_push`, `push_ground_*`, `flank_harm`,
  `resupply`.
- cli main.rs: the "losses at rout before the army break" line.

## What remains

1. **Melee lethality of formed bodies** is about a third of casualty_report.md's own sourced rate (0.0005 against
   0.0014 per engaged man-minute). Until it rises, bodies cannot carry losses into their rout, whatever the
   drains. This is for the casualty owner.
2. **Fatigue drain** (`m_fatigue` × fatigue, a flat rate on a state) is now the largest English and Norman term
   before routs at Hastings (43-54%). `fat_target` (morale_mechanisms_report.md 2) is its sourced form but needs
   `mor_relax`.
3. **The flat `m_unanswered`** stays until per-arrow lethality against shields has an anchor. No source in
   docs/research gives one (combat_realism_report.md 1).
4. **Leuctra and Marathon** lost the flat push drain that decided them (Masked mechanisms). Hastings' Breton
   rout lost the flank drain.
5. **Hastings still breaks at 11:48** (median) against 16:00-18:30. Items 1 and 2 are the next causes.
