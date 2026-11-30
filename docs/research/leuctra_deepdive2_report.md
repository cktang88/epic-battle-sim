# leuc2: Leuctra goal re-aim + killing at the collapse

Patch: /tmp/claude-0/leuc2.diff (against fcd7613). All switches default off; with defaults the code paths are unchanged.

## 1. Goal re-aim (root cause found, fixed behind `order_stick`)
- **Where:** `tactics.rs decide_attack`. Foot pick their target as `front_enemy`, or else `nearest_enemy`, and the `pick` filter also accepts a *fleeing* body within 80 m. `advance_goal(i, opos)` then obliques up to 1:3 toward that body's centre. Only horse had an ordered-target override (`ordered_target_el`, Arrian 3.14).
- **Trace (seed 1, BSIM_DEBUG_EL):** at t=84-96 s the column's front_enemy becomes Lacedaemonian horse 1 (@235 m), and its goal goes from (1614,1900) to (1560,1583). The column charges the horse at t=294 and follows it as it gives way. It ends at x 1553, between the inner mora and the Spartiates. The Sacred Band charges horse 1 and is drawn onto the inner mora at x 1569. Its order targets lac_right.
- **Fix (`order_stick` m, `order_stick_mode` bits, default mode 1).** Foot under an attack order are not drawn off by enemy horse that is not within `order_stick` m, or by a fleeing body not in contact. On a point order they keep marching on the point without charging. On a named order they seek out the nearest body of the ordered command. Bit 2 (ignore any off-path enemy) and bit 4 (foot always seek a named target) are wider variants. Cited: Xen. Hell. 6.4.12-13, Plut. Pel. 23.1-2.
- **Result with order_stick 5 (seed 1 trace):** the column keeps its goal at (1614,1900) and meets the Spartiates at x 1608. The Sacred Band hits the outer right mora at (1732,1698) on the column's shoulder (Plut. Pel. 23.2). The mechanism works, but fidelity did not improve. Squarely engaged, the column usually loses the frontal fight under the current push law: boeotian_win drops from 0-50% to 0-25%. Leuctra's earlier "win" partly came from mis-aimed bodies ending up on Spartan flanks and rear. An early, wider version (mode 3, 30 m) scored Leuctra +11, but that came from the Band chasing horse 2 into the Spartan rear, an artefact.

## 2. Killing at the collapse (`collapse_k`, combat.rs `collapse_hit`, called on each new rout)
- **Sources:**
  - Sabin, JRS 2000: losses of 5% or less before one side broke.
  - Krentz, GRBS 1985: hoplite victors lose about 5%, losers about 14% (via docs/research/params/rout_pursuit.md).
  - du Picq: "the conquered alone loses men".
  - Polyb. 3.116.5: the encircled Romans were "killed where they stood".
  - Xen. Hell. 6.4.13-15 and Diod. 15.55.5-56.2: the Spartans fought over the king, "a mound of corpses" piled up, and the line broke once the leaders fell.
  - docs/research/params/melee_dynamics.md: collapse lethality is about 10x stable melee.
  - The research was done directly with web fetches, because no subagent tool was available. Sabin and Krentz are scans, so those figures are second-hand.
- **Mechanism:** when a body breaks with an unbroken enemy within 5 m, it takes Poisson(collapse_k * trap * share * men) casualties as Pursuit (45% of them killed).
  - trap = 1, +1 if it is in contact on 2 or more faces, +1 if there is no room behind (`room_behind`).
  - Horse take x0.3.
  - Casualties are capped at 0.6 of the men.
  - The leader-risk code then applies to these casualties.
- **Trace:** each collapse of a Lacedaemonian mora costs about 100-120 men, roughly 45-55 dead. trap reached 2 once (lac_right outflanked, 262 casualties). With order_stick on and E, Cleombrotus was killed in 1 of 4 local seeds (none at the pod level). The Spartiates sometimes break during a lull with no enemy within 5 m, and then take nothing. 400 Spartiate dead remains out of reach: the gap is the long, almost bloodless stand (10 men lost in an hour face to face), not only the break.

## A/B (pod, real battles, mean of seeds 1-8; podab-style staging done by hand because concurrent podab uploads failed)
| scn | base | E | stick5 | collapse.15 | both | both+E |
|---|---|---|---|---|---|---|
| agincourt | 81.9 | 80.6 | 81.9 | 78.0 | 73.2 | 78.8 |
| austerlitz | 85.8 | 85.0 | 78.3 | 82.0 | 79.8 | 77.2 |
| cannae | 73.8 | 71.7 | 68.5 | 70.5 | 75.7 | 79.2 |
| cowpens | 79.5 | 78.3 | 79.3 | 78.8 | 77.1 | 80.0 |
| cynoscephalae | 83.1 | 73.3 | 79.2 | 76.7 | 74.0 | 80.5 |
| gaugamela | 75.4 | 76.5 | 67.3 | 79.5 | 74.0 | 76.5 |
| hastings | 70.3 | 71.2 | 70.1 | 70.4 | 66.4 | 69.4 |
| hydaspes | 64.3 | 64.2 | 74.3 | 62.1 | 67.4 | 66.5 |
| leuctra | 54.0 | 56.7 | 47.8 | 53.8 | 49.5 | 56.9 |
| marathon | 73.0 | 72.6 | 72.2 | 71.7 | 71.8 | 74.2 |
| pharsalus | 54.7 | 57.7 | 53.7 | 54.5 | 55.5 | 54.5 |
| pydna | 76.0 | 74.7 | 74.2 | 79.8 | 76.7 | 68.1 |
| thermopylae | 79.1 | 67.3 | 78.0 | 72.5 | 73.2 | 70.2 |
| waterloo | 70.8 | 68.5 | 71.1 | 70.7 | 71.7 | 70.2 |
| zama | 83.9 | 83.2 | 86.2 | 83.0 | 85.2 | 82.8 |
| **sum d vs base** | | -24.1 | **-23.5** | **-21.6** | **-34.4** | -20.6 (vs E +3.5) |

The 8-seed threshold is ±17. stick5, collapse and both are WORSE. both+E against E is UNCLEAR (+3.5).
- stick costs Austerlitz about 7 at 8 seeds in every variant tried, and Gaugamela about 8.
- collapse costs Thermopylae and Cynoscephalae, and Cannae is mixed.

## Recommendation
Do not turn on either switch. Keep them as instruments:
- order_stick is the right behaviour for Leuctra by the sources, but it exposes the real Leuctra problem: the column cannot beat the Spartiates face to face.
- Next steps: the push/depth law (E), and a lethality term for a *losing stand*, for example casualties rising with ground or push received, or a fight over a fallen leader. A one-shot pulse at the break cannot reach 400 of 700.
- Check why Austerlitz loses with order_stick, which needs a trace of which foot ignore horse there.
