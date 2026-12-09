# Army break before an untouched last line (Zama) — `last_line_k`, `elite_src_k` (2026-12-09)

**Question.** At Zama (seed 1, defaults) Hannibal's army breaks at 09:05, once the mercenaries and the second
line are beaten, while the veterans of Italy have lost 0-13 men. The army rule's committed-line share reaches
0.40 against a threshold of 0.403. Polybius 15.13.9-15.14.6 has the veterans hold and fight a long, even fight
with Scipio's re-formed line; that fight gave most of the ~1,500 Roman dead (15.14.9), the sim gives a median
of 768 over 8 seeds. Can a general, sourced hold-while-a-fresh-line-stands rule fix this without stopping the
breaks at Pharsalus, Gaugamela and Austerlitz? Then: remove the second line's unsourced elite rating and
re-test `strike_room_k` 2.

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

Pending: Zama 8-seed variants and the Pharsalus, Gaugamela, Austerlitz break checks are running.

## Checks

- eval 15 x 4 --json at defaults byte-identical to 70fa4d7 (cmp). cargo test: all pass but `fmath_guard`, the known failure on main (hypot in command.rs/tactics.rs, not these lines).
