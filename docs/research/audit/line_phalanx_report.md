# Line against phalanx: giving ground before the pikes, clefts in the hedge (Cynoscephalae, Pydna)

Round 2, tag `mx_`. Base: origin/main 855a8c7, rebased to efdb87d (the adoption sweep's relief_line_k, falter_once_k,
retreat_off_k) and every gate re-run there. The pod was down, so every A/B is local
(`battlesim eval`, the 15 real battles, `--seed0` offsets), thresholds ±40 at 4 seeds and ±28 at 8.
Code: `combat.rs` (`pedem_can`, `pedem_referre`, `pedem_hedge`, `cleft`, a `BSIM_DEBUG_GIVE` trace),
`tactics.rs` (`pedem_hold`), `tuning.rs` (`pedem_k`, `cleft_k`), `world.rs` (`Element::pedem`).
At the defaults every run is identical to main (checked on Cynoscephalae, Pydna and Gaugamela, seed 2: only
the wall-clock line differs).

## Summary

| Item | Switch | A/B (real battles) | Invariants | Audit | Adopted |
|---|---|---|---|---|---|
| Fighting withdrawal before a hedge | `pedem_k` | -8.3 at 4 seeds on efdb87d (neutral, thr 40); -9.6 on 855a8c7 | 0 (15 battles x seeds 1-4, rebased tree) | level (15 x seeds 1-2) | **yes, default 1** |
| Clefts between syntagmata | `cleft_k` | Cynoscephalae 75.3 -> 68.4-69.1, Pydna 81.0 -> 78.9-79.2 (2 battles, 4 seeds) | not run | not run | no |

## 1. Cynoscephalae: the Roman left dissolves

### What happens (main, seed 1, traced with snapshots and `BSIM_DEBUG_MOR` / `BSIM_DEBUG_MELEE`)

On 855a8c7 the Romans already won 4 of 4 locally (not 1 of 4), but Legio II still dissolved: its formed men
fell from 4,200 to 1,350 by 09:24 while the phalanx moved only from y 2500 to 2700 (seed 1), and Roman dead
were 0.115 of the army against 0.026.

- Legio II meets Philip's right at 08:41-08:45. Its maniples do not lose men in the fight (120 -> 118 in 14 min
  against a syntagma), and they do give the ground the shove asks for: the push code's want and made
  displacements match (`BSIM_DEBUG_GIVE`, seed 1: against the sarissa syntagmata 299 m asked, 283 m made over
  2,000 body-ticks; cramped in 18% of the ticks). They are not pinned. What breaks them is their morale, in
  about 12-15 minutes, while they stand at the points:
  - **m_push x push_tick** (being shoved back) is 0.3-0.5 of morale per maniple over the fight
    (`BSIM_DEBUG_MOR` integrated over every tick, hastati 7, 9, 10, principes 9). This is the larger term
    against the sarissa syntagmata.
  - **The flank term** (m_flank 0.10 x sens) from a syntagma whose front touches the maniple's side: 0.54 for
    hastati 8, 0.44 for principes 6. Bodies turned toward their own targets (maniples at -38 to +50 deg,
    syntagmata at 118-161 deg against a 180 deg front) touch each other corner to side.
  - Contagion from the hastati broken before contact by the peltasts' charge (hastati 6 at 08:40).
- The maniple, sent to attack, walks back into the points after every step it is pushed or every bout it
  loses, so it stays in contact and keeps paying those terms. Livy 8.8.9 and Polybius 18.25.3 have it giving
  ground step by step instead.
- About half of Legio II's front is against the **peltasts** (`hypaspist`, reach 2.4 m against 1.0: under
  `reach_gap_m` 2, so not a hedge in the engine). There the shove is 100 against 24 (16-deep doubled
  hoplite_phalanx against an 18 m-deep maniple), both sides' melee lethality is 0.0/min on the contact
  (`BSIM_DEBUG_MELEE`: p=(0.0, 101) against p=(0.0, 24)), and the maniple's morale falls about 0.03/min from
  the push alone (hastati 7 against Peltasts 8: 0.82 -> 0.37 in 14 min, no man lost).

### Fix: `pedem_k` ("pedem referre", combat.rs `pedem_referre`, tactics.rs `pedem_hold`)

- **When.** A formed foot body in close order (not all-round, file_w < 2 m, not fleeing, not breached or
  flank-hit) loses the shove on its front to an enemy that holds it off at its points (`held_off` > 0: an
  intact longer-reach front, reach gap > `reach_gap_m`), with room behind (`room_behind`).
- **What.** It is not shoved: it steps back from the points at its walk, still facing the enemy, under
  displace's cap and only as far as its supports leave room (`room_step`). The walk is ut.walk x formation
  speed x (1 - fatigue/2) on its ground's move cost: the march step's terms without the quick step's 1.44
  (drill_paces.md; phys.rs `speed_cap`). Its `push_tick` (the m_push drain) takes the shove's share x
  (1 - held), as `give_ground`'s cost and the push disorder already do.
- **Then.** While that hedge still holds it off (not breached, half or more of its files whole by
  `files_intact`, facing it) and stands within its reach plus one tick at the quick step, a body sent to attack
  waits at the points' length, faced to the hedge, instead of walking back into them. It closes again when
  the hedge is breached, falls apart, turns away or falls back (Plut. Aem. 20.7-9: the Romans went in where the
  phalanx opened). A holding body already stands.
- **Sources.** Livy 8.8.9: the hastati, if they could not win, "pedem referentes in intervalla ordinum
  principum recipiebantur"; Caesar BG 1.25: the Helvetii "pedem referre et ... coeperunt", giving ground a
  mile and fighting on; Polybius 18.25.3 (Cynoscephalae): the Roman left "losing ground, some having already
  fallen and the rest slowly retiring" [V, Paton]; Livy 44.40.8 (Pydna): the Paelignians "retreated towards
  the mountain ... though not yet in open flight" [V]; Polybius 18.29-30: a Roman faces ten points and can
  neither cut them away nor force his way through, so he does not stand in them.
- **Not changed.** displace() and movement.rs are untouched; the step goes through `displace`, so its cap
  and collision rules hold.

### Result

Local A/B, the 15 real battles, seeds 1-4 (on the rebased tree, efdb87d):

| battle | main | pedem_k 1 | delta |
|---|---|---|---|
| Cynoscephalae | 70.7 | 71.1 | +0.4 |
| Pydna | 81.7 | 80.0 | -1.7 |
| Gaugamela | 82.4 | 81.6 | -0.8 |
| Hydaspes | 65.5 | 59.4 | -6.1 |
| the other 11 | | | 0.0 (no long-reach hedge against short-armed foot) |
| **sum** | | | **-8.3** (threshold +-40: neutral) |

On 855a8c7 before the rebase: -9.6 (Hydaspes -5.6, Cynoscephalae -2.4, Pydna -0.8, Gaugamela -0.8).

- **Pydna**: Roman losses p50 9.6% -> 2.6% (pyd_rom_killed closeness 0.10 -> 0.48, loss ratio 0.52 -> 1.00).
  The legions fall back toward the foothills in order and the gaps open there; on 855a8c7 the first gap
  came 25-28 min after the phalanx's order to advance (about 8-10 min after contact; seeds 1-4) and the army
  broke 16:14-16:38. Lost: the agema's last-stand position
  (pd1615_mac_agema 0.98 -> 0.63: it presses on after the retiring Romans) and cav_never (0.62 -> 0.50).
- **Cynoscephalae**: the maniples against the sarissa syntagmata now stand off and keep their morale
  (seed 1: hastati 8 and 9 Steady at 0.80-0.85 after 14 min, where on main they broke at 08:56). The
  tribune's rear attack lands more often (k_tribune_rear 0.06 -> 0.29, tribune_rear 0.25 -> 0.62). Roman
  losses do not fall (p50 19.4% -> 23.2%, noise-level at 4 seeds): Legio II's front against the peltasts
  still breaks (below), and the Romans still win 4 of 4 on both trees.
- **Invariants** (`battlesim inv`, 15 battles x seeds 1-4, rebased): 0 in every count (cap, displacement,
  leaders, friend overlap/90 s/stuck/X-cross, enemy interpenetration, initial). Exempt relief passages 207
  over the 60 runs.
- **Realism audit** (15 battles x seeds 1-2, snaps 60 s, mean per run, main -> pedem_k): overlap 0.21 ->
  0.19, xcross 0.08 -> 0.06, rout_thru 0.15 -> 0.14, face3_pct 17.2 -> 16.9, holes 1.23 -> 1.31 (+0.08 +-
  0.09), spread 15.1 -> 14.7, idle_off 0.30 -> 0.37 (+0.07 +- 0.07), drift_idle 0.00 -> 0.00, edge 0.07 ->
  0.13 (+0.06 +- 0.08), melee_far 0, blob 2.57 -> 2.71 (+0.14 +- 0.25). Level: every change is within one
  standard error.

### What remains at Cynoscephalae

- The peltasts' contact (hypaspist, reach 2.4 m) is a plain shove contest with zero lethality on both sides,
  and the shove's morale drain breaks the maniples. That is combat calibration (melee lethality at a doubled
  16-deep hoplite front; whether Philip's peltasts carried the sarissa, Polybius 18.24.8-9), not this
  mechanism. Handed on.
- The flank term from bodies that touch corner to side because each turned to its own target (facing).
- Roman dead remain about 4x the sources (cyn_rom_killed 0.12-0.14 against 0.026). Most of the Roman men
  lost are the Aetolians and Athamanians to the Thessalian horse (cavalry, cv_) and Legio II's fugitives.

## 2. Pydna: late gaps, high Roman losses

### Why the gaps open late (main, seed 1)

- **Advance speed is not the cause.** The phalanx covers 880 m in 16 min (15:50-16:06, 0.9 m/s; walk 1.1 x
  sarissa_phalanx speed 0.85 = 0.94 m/s) and meets the legions at about 16:07.
- **The ground model is the cause of the timing.** On the flat plain the moving phalanx keeps cohesion 0.99-1.0
  (the plain's rocky circles were removed by pl_). `pike_gap`'s opening is (1 - files_intact(c)) x w, and
  files_intact = smoothstep(0.3, 0.8, c) is 1 for any c >= 0.8, so no gap can open until the phalanx has
  driven the Romans 60-100 m back into the foothill band (y >= 2860) and lost order there. Base seed 1: the
  agema opens at 16:16, the Chalkaspides at 16:26, the Leukaspides at 16:46.
- **The engine already has the clefts Plutarch describes, but does not use them.** Measured on the snapshots
  (`clefts.py`): from 16:08 the fronts of neighbouring syntagmata are 5-50 m apart along the line's front, some
  held by the legions and some pressing on (Plut. Aem. 20.4). No mechanism treats such a step as an opening.

### Why Roman losses are high

- Before the gaps open, the front cohorts stand in the hedge and break: in base seed 1 the legions' formed
  men fall from 5,250 to about 2,500 by 16:50 and their cohesion from 0.99 to 0.3, the routs costing the
  dead in pursuit. The same morale terms as at Cynoscephalae (push drain 60% of the Roman drain before routs,
  the run's own summary line).
- The hedge itself is not what kills them: with the Romans stepping back from it (pedem_k) Roman losses fall
  from 6.8% to 2.5% (p50, 4 seeds) and dead from 0.036 to 0.014 of the army.
- Inside the points: when the hedge is entered (breach state), `held_off` is 0 and the long weapon is penalised
  in `melee_power` for the 60 s of the breach; pike_gap re-opens it while the opening persists. I found no
  pike fighting through a breach.

### `cleft_k` (combat.rs `cleft`; not adopted)

- A pike body x at grips with a short-armed enemy y on its front is also entered where its front stands
  ahead of a neighbour's in the line by more than the neighbour's points reach (its reach), on the side where
  y's frontage reaches x's corner: the uncovered stretch of x's flank must be as long as pike_gap's room (y's
  file width). The step is measured along the command's order facing, so a saw-tooth of bodies each turned a
  little is one front; a neighbour must be held in hand contact (one still coming up is closing the step);
  with no neighbour within its reach of x's edge it is the line's end, a flank.
- Sources: Plut. Aem. 20.4 (the clefts from the ground and the line's length, parts pushed back while others
  press on), Livy 44.41.6-7, Polybius 18.31.5-7.
- Pydna (4 seeds, local): the first gap opens at contact (15:40-16:07, against 15:49-16:16 with pedem and
  16:16 on main, seed 1), all three divisions within a minute (seed 1: agema 16:06, Chalkaspides 16:07,
  Leukaspides 16:07); Roman dead 0.036 -> 0.006 of the army (in the 59-148 band in 2 of 4 seeds).
- **Not adopted**: at Cynoscephalae it breaks Philip's victorious right at first contact (08:42-08:50, seed
  1), because that phalanx arrives with its syntagmata 9-35 m out of line (measured at 08:42-08:46): the
  downhill attack does not keep its dressing. right_unhurt 0.60 -> 0.13-0.25, right_routs 1.00 -> 0.38,
  k_tribune_rear 0.47 -> 0.06 (nothing left to take in the rear). Cynoscephalae 75.3 -> 68.4-69.1, Pydna
  81.0 -> 79.2 (4 seeds). The masked mechanism is the phalanx keeping its line on the advance (movement and
  dressing); with that in place the step at Cynoscephalae would form only where the Romans give way.

## Relief crossings

Not a cause here. With `pedem_k` the retiring maniples stop at their supports (`room_step`); I found no
maniple passing through a friend in the traced runs, and the invariant counts are above.

## Remaining

- Peltast front at Cynoscephalae: zero lethality on a frontal foot contact, and the shove's morale drain
  (combat/morale calibration).
- Phalanx dressing on the advance (Cynoscephalae: 9-35 m steps between syntagmata at contact), which is what
  keeps `cleft_k` off.
- Hydaspes: `pedem_k` costs 5.6-6.1 here (both bases). The Indian foot (reach 1.2 m) now steps back from
  the phalanx instead of routing in it; in seed 3 one body that routed at 09:02 survives, the hypaspists rout
  at 09:22 and the Macedonian army breaks at 09:27 (Indians win 2 of 4 instead of 1 of 4; Macedonian losses
  p50 25% -> 55%). Arrian (5.17.3-7) has the Indian foot destroyed hemmed in by its own elephants and the
  cavalry closing round it, not by standing in the points: that encirclement is the masked mechanism.
- Pydna's pd1610 legion keyframes miss on position (the legions meet the phalanx about 150-200 m south of
  the keyframe's y 2650), not on timing; unchanged by either switch.
