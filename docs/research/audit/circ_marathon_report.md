# Marathon: phase-by-phase history match (dpm_, 2026-12-02)

Base: origin/main 746cd04 (gate), rebased on 4c36dd1 for landing. Sources: Herodotus 6.102-117 in Godley's Loeb text, as verified in this repo
(docs/research/grading/marathon.md section 8, docs/research/review/marathon_review.md) **[V]**; Hdt. 9.62-63 for
the Persian foot against hoplites at Plataea **[V]** (as quoted in combat.rs `close_fire_m`). No clock time is in
any source: the times are the scenario's frame (grading section 8).

## Troops' state, ground and arrival (the Waterloo checklist)

| Item | Source | Encoded | Change |
|---|---|---|---|
| Greek night before: camped in the precinct of Heracles for several days, fed, on their own ground | Hdt. 6.108, 6.116 [V] | rest 0.85 | none |
| Persian night before: nothing in Herodotus | - | rest 0.8 | none (no source) |
| Persian cavalry absent from the action | Hdt. 6.112 names none; Suda "choris hippeis" [S] | no cavalry on the map | none |
| Ground: a plain "most suitable for cavalry", the Great Marsh by the shore | Hdt. 6.102 [V]; Paus. 1.32.7 [S] | grass plain, marsh polygon NE | none |
| Approach: 8 stades at a run | Hdt. 6.112 [V] | quick pace, run over the last bowshot | none |
| Arrival and contact: the whole line closes together and fights | Hdt. 6.112-113 [V] ("when they had closed with the barbarians all together they fought memorably") | **engine**: most taxeis faltered short of the Persian blocks (see P2) | `nerve_once_k` |
| Persian centre: the Persians themselves and the Sacae | Hdt. 6.113 [V] | persian_sparabara 15 deep, quality 0.62, experience 0.7 | none: Hdt. 9.63 has the Persians "unarmoured against hoplites"; no sourced value is better |
| Greek centre: "a few ranks deep" | Hdt. 6.111 [V]; 4 ranks [S] | 4 ranks | none |

## Phases: history against the sim

Sim columns: 8-seed eval medians and the seed-1 trace (`battlesim run --seed 1 --snap`, 60 s snapshots).

| Phase | History (source) | Sim before | Sim after (`nerve_once_k`) | Match |
|---|---|---|---|---|
| P1 07:00 deployment | Callimachus right, tribes in order, Plataeans left; line as long as the Persian; centre thin, wings strong (6.111) | all d0 keyframes pass (0.99-1.00) | same | yes / yes |
| P2 07:00-07:20 the run and contact | the whole line runs the 8 stades and closes all together (6.112-113) | contact 07:20 (k_centre_first 0.82). But 11 taxeis took 125-203 nerve tests in a run-in (about 7 per taxis), and 18-40 charges per seed **faltered short** (23 in seed 1): the hoplites stood 3-8 m off the Persian blocks, Charging or "Firing" with no missiles, for up to an hour | the same contact time; one nerve test per charge run, 7 falters in seed 1 | **no** / partly |
| P3 07:20-~08:00 the long fight; wings win; centre broken | "for a long time they fought"; the wings win and let the routed flee; the Persians and Sacae break the centre and pursue inland (6.113) | wings win (west routs 08:09-08:27, east 08:29-08:49). The centre is **never broken**: 4-deep taxeis stand on the Persian line, lose 14-34 of 1,800 men in an hour | wings win earlier (west 08:04-08:25, east 08:19-08:44); centre still never broken | partly / partly (**first divergence**) |
| P4 ~08:05 wings close on the centre | both wings drawn together on those who had broken the centre (6.113) | the wings turn on the centre where it stands, on its own line (mar_d3_left 0.17, mar_d3_right 0.13) | same | no (follows P3) |
| P5 08:30-09:30 pursuit to the ships | to the sea, seven ships taken; Callimachus killed there (6.113-115) | army centre (2221,1013) at 09:30 vs the beach (2550,950) (0.47); Callimachus never falls | same | partly |
| Losses | 6,400 Persian dead, 192 Athenian (6.117) | Persian dead 10.7%, Greek dead 0.2% | Persian dead 13.6%, Greek dead 0.2% | no |

### Why P2 diverged (fixed)
`BSIM_DEBUG_CHARGE`, seeds 1-3: each Greek taxis is 101 m wide against Persian blocks 54 m wide, so its nearest
enemy flips between two blocks every few seconds of the run-in. Every flip reset `charge_decided`
(tactics.rs, Shock and FireThenCharge), and the infantry nerve test at 25 m (combat.rs `resolve_charges`) was
rolled again: 74-82 tests before 07:25 for 11 bodies, p_falter 0.13-0.22 each, so most taxeis halted short
although the first test had passed. A charge is one rush and one moment of decision (charge_nerve.md 1, du Picq);
Herodotus has the whole line close (6.112-113).

**Fix, `nerve_once_k` (engine, general):** a body already Charging that passed its test keeps the decision when
its nearest enemy changes to another body; it goes in on whichever is before it. No battle name, no new constant.

### Why P3 still diverges (not fixed: owned mechanisms)
- The 4-deep taxeis out-push the 15-deep Persian blocks and out-kill them about 13:1 per engaged man-minute
  (Greek melee loss 0.0017/man/min, Persian 0.022). The deep body driving back a shallow line is the open
  "deep-column push" item (Leuctra P4, BATTLE_TODO engine-wide), owned elsewhere. The Greek dead at 0.2% against
  1.9% is the same cause (no killing of a broken thin line).
- The Persian centre blocks stand "Firing" at 3 m: their bows are barred inside `close_fire_m` and the Fire style
  has no other branch. A switch letting them close hand to hand (Hdt. 9.62) was tried (`close_melee_k`, 8 seeds,
  81.7 -> 81.6, centre still unbroken) and not kept: it does not move this phase.
- No missing sourced input was found for the Persian centre (Hdt. 6.113 names only "Persians and Sacae").

## Results

Marathon, 8 seeds (local): fidelity 80.3 -> 81.7, Greek wins 8 -> 8, Persian loss p50 25.8% -> 26.5%,
persian_e_routs close 0.80 -> 0.89, mar_pers_killed 0.43 -> 0.56; centre_broken 0.25 -> 0.25.

## Gate (engine switch `nerve_once_k`, adopted: default 1)

- **Pod A/B** (`podab.sh dpm_nerve`, base 746cd04, 15 battles): 4 seeds +25.3, 8 seeds +21.5, 16 seeds +13.4,
  24 seeds **+10.9** (threshold 16): not WORSE. 24 seeds per battle: Agincourt 86.1 -> 86.1, Austerlitz 71.3 -> 71.3,
  Cannae 75.4 -> 75.0, Cowpens 72.1 -> 73.1, Cynoscephalae 78.0 -> 76.7, Gaugamela 82.0 -> 82.2, Hastings 64.1 -> 66.7,
  Hydaspes 74.6 -> 75.2, Leuctra 67.2 -> 67.5, Marathon 81.2 -> 81.4, Pharsalus 71.0 -> 74.5, Pydna 86.2 -> 86.7,
  Thermopylae 78.6 -> 80.2, Waterloo 76.0 -> 77.0, Zama 78.9 -> 80.2. Micro tests: knights_vs_shield_wall -2.3,
  interp_cannae_crush -0.3 at 4 seeds, the rest unchanged.
- **inv**, 15 battles x seeds 1-4 with the switch on: 0 on every count (cap, enemy_in, friend_ovl, friend_stuck,
  friend_xcross, fug_in, leader).
- **Realism audit** (snapshots every 300 s, 15 battles x seeds 1-4, summed per-battle means, on the rebased tree
  4c36dd1): drift_idle 0.04 -> 0.01, holes 20.37 -> 18.07, overlap 0 -> 0, xcross 0 -> 0, rout_thru 0.05 -> 0.08,
  face3_pct 286.7 -> 289.0 (+0.8%), idle_off 5.99 -> 7.12. Judged by drift_idle (round-2 rule): not worse.
- Marathon 8 seeds on 4c36dd1: 80.3 -> 81.7.
- **Re-gated on b6692aa** (after the cohesion change `push_order_k` landed), `podab dpm_nerve2`, base
  `nerve_once_k` 0: seeds 1-4 +1.7, seeds 5-8 +16.6 (8-seed mean +9.2, threshold 28): not WORSE. Seeds 5-8 per
  battle: Agincourt +1.1, Austerlitz +3.3, Cannae -0.3, Cowpens +0.5, Cynoscephalae +1.5, Gaugamela +0.6,
  Hastings +4.2, Hydaspes 0.0, Leuctra +1.7, Marathon -0.8, Pharsalus +0.4, Pydna +0.8, Thermopylae +4.9,
  Waterloo +0.5, Zama -1.8. Local 8 seeds on b6692aa: Marathon 81.5 -> 81.2 (noise; falters still cut).

## Still open
- P3: the thin centre broken by the deep Persian blocks (deep-column push owner; cohesion owner for the break).
- Greek dead 0.2% against 1.9% (follows P3).
- Callimachus' death at the ships (6.114): leader risk in the pursuit.

## The hoplite-against-light-foot kill ratio (dm_, 2026-12-02)

Centre pair, seed 1, t 1170-1240 s (`BSIM_DEBUG_MTERMS`). The Athenian taxis's blows on the Persian and Sakae block
against theirs on it, factor by factor:

| factor | Athenians on the Persians | Persians on the Athenians | ratio |
|---|---|---|---|
| engaged men | 65.6 | 48.9 | 1.34 |
| blow (`melee`) | 0.014 | 0.008 | 1.75 |
| quality term | 1.15 | 1.06 | 1.09 |
| formation melee_mult | 1.10 (hoplite phalanx) | 0.80 (deep_mass) | 1.38 |
| penetration, defeat_prob | 0.87 (pen 0.55 against 0.20 + 0.5 x 0.15) | 0.18 (pen 0.40 against 0.55 + 0.5 x 0.25) | 4.9 |

Product about 17: armour against weapon is most of it. The sources do not contradict that asymmetry. At Plataea the
Persians 'in courage and in strength ... were not inferior to the others, but they were without defensive armour',
'unversed in war and unequal to their opponents in skill', 'contending light-armed against hoplites' (Hdt. 9.62-63,
Macaulay translation, Wikisource [V]). Overall Marathon dead were 6,400 to 192,
33:1 (6.117 [V]).

The quantitative misses are elsewhere. Greek dead 0.2% against 1.9%, Persian dead 5.9% against 25.6%, and a sim ratio
of 85:1 all follow the unbroken Greek centre. Herodotus' centre was broken and pursued inland (6.113), which is where
Greeks die. The Persians in turn die in the pursuit to the ships, which needs the wings' envelopment of a centre that
has gone forward. The centre holds because the push is even (87 against 78-83 per pair; depth 1.78/1.35 against
armour 0.88/1.28 and quality) and it loses 14-34 men an hour. Thermopylae's low Greek dead is the same shape: Hdt.
7.225 has the last stand 'overwhelmed with missiles', not cut down in melee.

No change to the kill ratio. What remains for P3 is the thin centre's break (the depth law, and the Persian rear ranks
shooting over the shield wall: `close_fire_m`, off).
