# Army break before an untouched last line (Zama) — `last_line_k`, `elite_src_k` (2026-12-09)

**Question.** At Zama (seed 1, defaults) Hannibal's army breaks at 09:05, once the mercenaries and the second
line are beaten, while the veterans of Italy have lost 0-13 men. The army rule's committed-line share reaches
0.40 against a threshold of 0.403. Polybius 15.13.9-15.14.6 has the veterans hold and fight a long, even fight
with Scipio's re-formed line; that fight gave most of the ~1,500 Roman dead (15.14.9), the sim gives a median
of 768 over 8 seeds. Can a general, sourced hold-while-a-fresh-line-stands rule fix this without stopping the
breaks at Pharsalus, Gaugamela and Austerlitz? Then: remove the second line's unsourced elite rating and
re-test `strike_room_k` 2.

**Answer.** Not yet; nothing flipped. (1) A Clausewitz fresh-reserves hold (`last_line_k`) is in at 0. It
leaves the Pharsalus, Gaugamela and Austerlitz breaks exactly as they are, but does not move Zama, and it costs
Cynoscephalae -11 because a fresh formed body that historically only looked on keeps Philip's army in the
field. (2) Zama's 09:05 break is not the army rule judging standing veterans: the veterans rout body by body
from the elite second line's rout shock. (3) Removing that unsourced elite rating (`elite_src_k` + `not_elite`)
gives Polybius' Roman dead (1,140-1,350) but Hannibal's army no longer breaks (-10 to -12). The missing piece is
the decisive blow, Masinissa and Laelius returning on the rear (0/8 runs with the rating off); at defaults the
elite shock stands in for it. (4) `strike_room_k` 2 is nearly neutral at Zama once the rating is off (80.1 vs
81.5), but Cannae now loses 1.2 at level 2 on the new defaults; not gated.

## Sources

- Clausewitz, *On War* IV.9 ("The Battle: its decision"), Graham translation, Project Gutenberg #1946 [V]:
  "the final decision is ruled mostly by the relative number of the fresh reserves remaining at the last";
  "From the moment that his reserves begin to become weaker than his enemy's, the decision may be regarded as
  settled"; a commander who "still retains a superiority in reserve force, he will not give up the day". The
  burnt-out battalions ("the cinders of the battered, knocked-about battalions, already burnt out") "must not be
  placed on a level with" fresh ones. So: fresh troops are counted by condition, and the comparison is with the
  enemy's fresh troops.
- Polybius 15.11.1 [V, Paton, LacusCurtius]: "Behind these he placed the native Libyans and Carthaginians, and
  last of all the troops he had brought over from Italy". 15.13.3: "the Carthaginians behaved like cowards,
  never coming near their mercenaries nor attempting to back them up". 15.16.3-4: the Carthaginians were placed
  between the mercenaries and the veterans "to compel the Carthaginians thus hemmed in on both sides to stand
  fast and fight"; "The most efficient and steadiest of his troops he had placed behind at a certain distance".
  No source rates the second line an elite.

## What the engine did (traces, seed 1)

- The army rule (`army_rule` 1): thr = theta x resolve x (1 + R/C), R the uncommitted reserve. The veterans
  count as committed from 07:20 (their command touched by their own elephants; `reserve_foe_k` would hold that
  to 08:20), so R = 0 and thr ~ 0.40 for the rest of the day.
- The elite rating is the unit type's tag: `libyan_heavy` (ancient.json) carries `elite`, and Zama uses that
  type for both the second line and the western veterans. An elite body's rout gives twice the contagion shock
  and an army-wide demoralization step ("La Garde recule", morale.rs).
- **The break at 09:05 is not the army rule acting on standing veterans.** With the hold on (below), seed 1
  logged every 30 s: the veterans' fresh strength falls 12,963 -> 3,581 (value-weighted) between 09:00 and
  09:07 with almost no losses, and the committed lost-or-fleeing share jumps .40 -> .80. The veterans rout body
  by body under the second line's elite rout shock (demoralization .47 at 08:20, .95 at 09:00). The hold lifts
  at 09:04:30, when the Carthaginian fresh strength drops under the Roman one, and the army breaks at 09:08.

## Changes (all default 0; byte-identical at defaults, see Checks)

1. `last_line_k` (tuning.rs, morale.rs `army_phase`). Each side's fresh strength = sum over formed bodies with
   under `last_line_fresh` (0.10) of their men gone, men x quality^1.5 (the army rule's weighting). While the
   chief stands (alive, not fled, not believed dead) and the side's fresh strength is >= the enemy's and
   >= a quarter of its committed line, the army rule's break does not build. Levels:
   1 = steady bodies only; 2 = shaken too (fresh = men not used up, whatever news they heard);
   3 = as 2, close-order foot and horse only (skirmishers screen; they hold no line).
   `BSIM_DEBUG_ARMY=ll` logs every 30 s, `BSIM_DEBUG_ARMY=fresh` lists the fresh bodies every 10 min.
2. `elite_src_k` + scenario group field `not_elite` (scenario.rs, world.rs, morale.rs): the type's elite/guard
   tag does not apply to that group. Zama's two second-line groups carry `not_elite: true` with the citation
   above (`elite_note`).

## Results

Setup: engine 709b503 (main 70fa4d7 + a17d062 + these switches), `battlesim eval --runs 8` (seeds 1-8). "New
defaults" = main after 70fa4d7 (group 1 + footing on, = scripts/gate/candidate_g1ft.json); "old defaults" = the
same binary with those nine switches set back to 0. `hold` = `last_line_k` 3, `elite off` = `elite_src_k` 1. `car_breaks passes` = runs where the Carthaginian army breaks
inside the check's window (around the cavalry return); the others are the checks of the same names.

**Zama, new defaults**

| Variant | Fidelity | Roman dead p50 | Carth. loss% p50 | car_breaks passes | k_cav_rear | k_vets_fight |
|---|---|---|---|---|---|---|
| defaults | 81.5 | 470 | 94.6 | 8/8 | 3/8 | 7/8 |
| hold | 82.0 | 470 | 93.3 | 8/8 | 3/8 | 7/8 |
| elite off | 71.2 | 1,138 | 24.6 | 1/8 | 0/8 | 6/8 |
| elite off + hold level 1 | 70.6 | 1,353 | 24.6 | 0/8 | 0/8 | 6/8 |
| elite off + hold | 69.7 | 1,353 | 24.6 | 0/8 | 0/8 | 6/8 |
| elite off + hold + `relief_line_k` 2 | 73.6 | 1,624 | 44.4 | 0/8 | 0/8 | 4/8 |

**Zama, old defaults**

| Variant | Fidelity | Roman dead p50 | Carth. loss% p50 | car_breaks passes | k_cav_rear |
|---|---|---|---|---|---|
| defaults | 80.3 | 768 | 93.5 | 8/8 | 2/8 |
| hold (first run, before the flank test was added to level 3) | 79.9 | 767 | 90.6 | 7/8 | 3/8 |
| elite off | 68.1 | 1,299 | 24.7 | 0/8 | 0/8 |
| elite off + hold | 68.1 | 1,299 | 24.7 | 0/8 | 0/8 |

**The breaks the hold must not stop (new defaults, 8 seeds, hold vs defaults):** Pharsalus 85.9 = 85.9
(pom_army_breaks p50 5880 s both), Gaugamela 83.0 = 83.0 (per_breaks 7530 s both, darius_flees 7560 s),
Austerlitz 74.7 = 74.7 (allies_break 7/8, p50 21750 s both). Identical on every check: at the moment each of
these armies breaks its fresh strength is below the enemy's, or its chief has fled (Darius).

**What it shows.**
- The hold is safe and general but does not move Zama (+0.5 new defaults, -0.4 old, inside noise). The break at
  09:05 is not the army rule judging standing veterans beaten: the veterans rout body by body from the elite
  second line's rout shock first, and the hold lifts because they stop being fresh (seed-1 trace above).
- Removing the elite rating does what Polybius describes for the infantry fight: the veterans stand, and Roman
  dead reach 1,140-1,350 (sourced ~1,500, 15.14.9). But Hannibal's army then never breaks (Carthaginian loss
  ~25% against ~95% and Polybius' 20,000 dead and nearly as many taken): -10 to -12 points.
- With the elite rating off the hold makes no difference either way (the army is never near its threshold:
  the committed lost share stalls at ~.35 against ~.40). So the hold is not what stops the break.
- **What is missing is the decisive blow, not the army rule.** Polybius 15.14.7-9: the fight with the veterans
  was decided when Masinissa and Laelius returned and fell on the rear. In the sim that blow happens in 3/8 runs
  at defaults and 0/8 with the elite rating off. Seed 1 events: Masinissa routs the Numidian allies by 07:20
  and is recalled at 07:17 onto the mercenaries (Polybius has the horse away "a long time", 15.14.7;
  `k_cav_away` fails in 7/8 at defaults), and Laelius' Italian horse gives way in the horse fight 07:10-07:15
  (Polybius 15.12.5 has Laelius drive the Carthaginian horse off). Scipio's re-formed attack also waits on
  `routed car_second 0.5`, which the second line does not reach once it no longer runs from the elite shock.
- So at defaults the elite rating's rout shock stands in for the missing cavalry return. Removing it is right
  by the sources but cannot be adopted until the horse fight and the return on the rear work.

**strike_room_k 2 (sword room), new defaults, 8 seeds.**

| Variant | Zama | Roman dead p50 | car_breaks passes | k_vets_fight |
|---|---|---|---|---|
| defaults | 81.5 | 470 | 8/8 | 7/8 |
| strike_room_k 2 | 79.1 | 429 | 8/8 | 3/8 |
| elite off | 71.2 | 1,138 | 1/8 | 6/8 |
| elite off + strike_room_k 2 | 80.1 | 776 | 6/8 | 8/8 |
| elite off + hold + strike_room_k 2 | 76.8 | 1,258 | 2/8 | 8/8 |

15 battles x 8 seeds, strike_room_k 2 against the new defaults: Cannae 75.0 -> 73.8 (-1.2), Zama 81.5 -> 79.1
(-2.4), the other 13 identical; sum -3.6. (Under the old defaults Cannae gained +2.1 at level 2; on the new
defaults it loses 1.2. Pydna is unchanged at level 2.) Removing the elite rating makes level 2 nearly neutral at Zama
(80.1 vs 81.5) and the veterans fight in 8/8, but the sum would still be negative (Cannae -1.2, Zama -1.4), and
the elite removal is not adoptable on its own (above). Not gated.

**Hold, 15 battles x 8 seeds against the new defaults:** sum -14.2. Cynoscephalae 78.2 -> 67.1 (-11.1), Cowpens
-2.3, Agincourt -0.9, Hydaspes -0.5, Hastings -0.4, Leuctra +0.5, Zama +0.5, the other eight identical.
Cynoscephalae s1: with the hold the Macedonian army never breaks (defaults: broke 10:12) and the Romans break at
10:59. From ~10:00 the Macedonian committed lost share is .41-.49 against a threshold of .39, but its fresh
strength (6,000-8,000, value) stays above the Roman (~4,000): the fresh line is `mac_left_a`, the head of
Nicanor's column, "formed and looking on" (Livy 33.9.4 'media acies ... spectatrix', Polybius 18.25.3), 15
bodies, 3,165 value, never engaged. Historically that body did not hold the battle: Philip's right was cut down
from the rear by the tribune's twenty maniples and the army fled (Polybius 18.26). **So the sources themselves
give a counter-case to a pure fresh-strength hold:** a fresh formed line stood at Cynoscephalae and the army
still broke. Fresh/foe-fresh is ~1.6 at both Cynoscephalae and Zama, fresh/committed .33-.44 against .36, so no
threshold on these numbers separates them. What does differ is where the commander was and what happened to his
own wing: Philip was with the right, destroyed round him; Clausewitz's rule is the commander's judgement, and
IV.9 also names "the danger of retreat" as a cause to give up.

## Decisions

- `last_line_k`: kept at 0, not gated. It leaves Pharsalus, Gaugamela and Austerlitz identical, but costs
  Cynoscephalae -11.1 (15 x 8 sum -14.2) and does not move Zama: the Zama break is not an army-rule judgement on
  standing veterans. A form that survives Cynoscephalae needs the commander's own position in it (the fresh line
  holds the battle only where the chief stands with it or it is under his hand, not while his own wing is
  being destroyed); that is a guess until traced, so it is left as the next step, not built.
- `elite_src_k`: kept at 0; the not_elite fields stay in zama.json, read only with the switch.
- `strike_room_k` 2: not gated (15 x 8 -3.6; Zama -1.4 even with the elite rating off).
- Next for this workstream: Zama's horse fight and the return on the rear (Laelius losing to the Carthaginian
  horse; Masinissa's recall at 07:17 rather than after a long pursuit), then Scipio's re-form trigger on the
  second line beaten rather than half routed, then elite off + hold + strike_room_k 2 together.

## Checks

- eval 15 x 4 --json at defaults byte-identical to 70fa4d7 (cmp). cargo test: all pass but `fmath_guard`, the known failure on main (hypot in command.rs/tactics.rs, not these lines).

Also queued (handed over by S6): Austerlitz `break_word_k` (a863293, at 0), the standing army drain routing
the Allied left out of contact (austerlitz_hydaspes_leuctra_report.md 1.4).

Raw outputs (not in the repo): /tmp/claude-0/s/517288468461/scratchpad/r/*.txt (eval --runs 8 per variant),
z8/ (old-defaults first runs).
