
## Eleventh landing: Hougoumont's loopholed garden walls (engine, `loophole_k`, adopted)

**Problem.**
- `high_wall` blocks sight completely (`los_atten` 1.0), and the line-of-sight test ignores only the shooter's and
  the target's own cells.
- So the garrison inside Hougoumont's garden could not fire out through the walls, and the flanking fire into the
  Great Orchard from the garden's east wall did not exist.
- The Guards in the orchard fought alone, hand to hand, against several battalions (seed 5).

**Sources.** Siborne 1848 [V]:
- p. 344: "the Garden Walls were pierced with numerous loopholes; and, in order to enable the men to fire down from
  the tops of the Walls upon their assailants, platforms ... were raised ... especially on the eastern side, the
  ground formed embankments against the wall".
- p. 380: "A deadly fire bursting forth from the loop holes and platforms along the Garden Wall".
- p. 343: "the different flanking fires which were offered by the relative situations of the Garden Walls, and the
  fences of the Orchards".
- p. 434: French forcing the defenders "from the front to the rear hedge of the Orchard" had "their Left Flank ...
  exposed to a severe fire from the troops lining the eastern Garden Wall".

**Engine.**
- Code:
  - data.rs `TerrainDef::loopholed`;
  - terrain.rs `loophole_reach`, `los` and `loophole_cover`;
  - combat.rs, where the target's cover is applied;
  - world.rs.
- At 1, a body's centre within 15 m of a loopholed wall fires through it. Line of sight skips loopholed cells within
  15 m of either end, so the enemy can fire back at the loopholes.
- A target within that reach behind the wall takes the wall's own cover against fire and artillery (`cover_fire`
  0.2, `cover_art` 0.35, the minimum with its own ground). The intervening wall gives cover in the same change.
- The 15 m (1.5 cells; a line's centre a few metres behind the masonry) is [U].
- At 0, the old behaviour.

**Data (same landing).**
- New terrain `loopholed_wall`: as `high_wall`, plus the flag.
- Hougoumont's garden south and east walls are now `loopholed_wall`. The buildings' own outer walls stay `high_wall`.
- The first Nassau battalion lines the east wall at (2878,2650), facing the orchard (pp. 343, 434). It was in the
  middle of the garden.

**Gate.**
- Pod A/B: -1.4, -0.2, +0.1 and -0.1 at 4, 8, 16 and 24 seeds (neutral). Only Waterloo has the terrain; every other
  battle is +0.0.
- Waterloo, local 16 seeds (k 0 -> 1):
  - fidelity 79.7 -> 79.8;
  - k_hougoumont_day 0.07 -> 0.42 (in band 0% -> 31%): the afternoon-long fight for the post now happens;
  - hougoumont_held 0.81 -> 0.75 (62.5% -> 50%).
- inv 0 on Waterloo seeds 1-4 with the switch on.
- Audit (seed 1):
  - face3 14.2 -> 13.8;
  - holes 4.4 -> 3.8;
  - idle_off 0.70 -> 0.23;
  - shape 5.7 -> 7.5 (the garrison lining walls).
