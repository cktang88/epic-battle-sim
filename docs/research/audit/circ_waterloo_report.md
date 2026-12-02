
## Ninth landing: P2 Woodford's Coldstream into the farm and the west enclosures (data)

**Trace (seed 5, main 11c84fb).**
- Byng's 2/Coldstream (849 men) went down at 12:00 in column to (2580,2618), outside the buildings' west wall.
- From 12:20 it stood `Firing` at the 3e Ligne, 71 m away, and was down to 357 men with cohesion 0.01 by 12:40.
- It routed at 13:00, rallied, came back at 14:06 and routed again at 15:06. With it went the west side of
  Hougoumont.

**Source.** Siborne 1848 pp. 381-382 [V]:
- The French skirmishers "checked by the advance of four Companies of the Coldstream Regiment of Guards, under
  Lieutenant Colonel Woodford ... Colonel Woodford charged them ... which afforded Colonel Woodford an opportunity of
  entering the Farm with a part of the reinforcement by the side door in the Lane. The remainder of the detached force
  occupied the inclosures between the Chateau and the Nivelles road."
- p. 341: "There were two inclosures on the west side, of which one served as a Kitchen Garden."

**Encoded.**
- 2/Coldstream is split into two commands:
  - the four companies, 378 men (4 of the 9 companies besides the light company already in the post, x 850);
  - the remainder, 472 men.
- The four companies go by the lane north of the farm and in over the garden's north hedge, into the buildings at
  (2680,2620). The farm yard's north face is a closed wall on the map (ebbaca4), and the "side door in the Lane" is
  not drawn [U].
- The remainder lines the west enclosures at (2595,2650), facing 240, in line. These are a new hedge enclosure
  (2560-2630, 2595-2705) whose size is [U].
- The hour stays 12:00 (the design's; Siborne gives none).

**Results.**

| Waterloo | fidelity | hougoumont_held | k_cav_squares |
|---|---|---|---|
| 32 seeds, main | 79.2 | 0.70 (40.6%) | 0.55 |
| 32 seeds, this landing | **79.6** | **0.83 (65.6%)** | 0.44 |

- At 16 seeds the scores were 79.4 -> 78.6 (hougoumont_held 37.5% -> 62.5%), so it was run to 32.
- inv 0 on seeds 1-4.
- Seed 5 now holds Hougoumont.

**Next.** Hepburn's battalion still fights hand to hand in the open Great Orchard until it routs (seed 5, 15:24),
then the loopholed walls (loophole_k).
