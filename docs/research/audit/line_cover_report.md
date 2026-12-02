# Map lines painted cell by cell (`line_cover_k`)

## Problem
- `Terrain::build` paints a feature into a grid cell when the cell's centre lies inside the feature.
- A `line` feature (wall, hedge, road, stream, trench) narrower than a cell therefore:
  - paints nothing where it runs along a cell boundary;
  - leaves gaps on a slant, wherever no cell centre falls within half its width.
- Found at Hougoumont (circ_waterloo_report.md, sixth landing). The 4 m garden east wall at x 2890 on the 10 m
  Waterloo grid painted no cells, and French columns walked through it.

## Engine: `line_cover_k`
- Code: terrain.rs `Terrain::build_with` and `Terrain::traverse`; world.rs passes the switch.
- At 1, every segment of a line also paints every cell its centreline passes through, by the grid traversal of
  Amanatides & Woo (1987, "A Fast Voxel Traversal Algorithm for Ray Tracing", Eurographics '87).
- The traversal is 4-connected: on a corner crossing it takes the x neighbour first. So a wall or hedge on a slant
  leaves no diagonal gap between two cells.
- The centre test still runs, so lines wider than a cell paint as before.
- The paint order of features is unchanged: a later feature still overwrites an earlier one.
- Unit test `line_cover_tests`: a boundary line paints one unbroken column, and a slant steps only to 4-neighbours.
- At 0, the old centre test alone.

## How much of each thin line is painted
- Lines narrower than 1.5 cells, sampled every quarter cell along the centreline; a sample counts when the cell
  under it is painted by that feature.
- The script is /tmp/claude-0/cw_tools/cover.py.

```
agincourt.json cell 10: no thin lines
austerlitz.json cell 10: 9 thin lines, mean painted 84% -> 100%; under 100% before: 9
   #35 road w8: 80% -> 100%
   #37 road w8: 80% -> 100%
   #40 road w8: 81% -> 100%
   #38 road w8: 81% -> 100%
   #36 road w8: 81% -> 100%
   #39 road w8: 82% -> 100%
   #3 stream w8: 82% -> 100%
   #2 stream w10: 94% -> 100%
cannae.json cell 10: 1 thin lines, mean painted 100% -> 100%; under 100% before: 1
   #1 stream w12: 100% -> 100%
cowpens.json cell 10: 2 thin lines, mean painted 71% -> 100%; under 100% before: 2
   #2 road w6: 60% -> 100%
   #4 stream w8: 82% -> 100%
cynoscephalae.json cell 10: no thin lines
gaugamela.json cell 20: no thin lines
hastings.json cell 10: no thin lines
hydaspes.json cell 20: no thin lines
leuctra.json cell 10: 3 thin lines, mean painted 53% -> 100%; under 100% before: 3
   #0 trench w4: 0% -> 100%
   #1 stream w8: 80% -> 100%
   #2 stream w8: 80% -> 100%
marathon.json cell 10: 1 thin lines, mean painted 86% -> 100%; under 100% before: 1
   #4 stream w8: 86% -> 100%
pharsalus.json cell 10: no thin lines
pydna.json cell 10: 1 thin lines, mean painted 100% -> 100%; under 100% before: 0
thermopylae.json cell 10: 1 thin lines, mean painted 79% -> 100%; under 100% before: 1
   #4 road w8: 79% -> 100%
waterloo.json cell 10: 15 thin lines, mean painted 66% -> 100%; under 100% before: 15
   #10 high_wall w4: 0% -> 100%
   #11 high_wall w4: 0% -> 100%
   #17 sunken_road w8: 0% -> 100%
   #23 hedge w4: 38% -> 100%
   #3 road w6: 60% -> 100%
   #14 hedge w4: 66% -> 100%
   #18 sunken_road w8: 77% -> 99%
   #2 road w8: 80% -> 100%
zama.json cell 10: no thin lines
```

- After the switch, every thin line on every map is 99-100% painted.
- Before, the worst lines were:
  - Leuctra's trench: 0%.
  - Hougoumont's walls and the hollow way: 0%.
  - The Waterloo hedge d'Erlon crosses: 38%.
  - The Cowpens road: 60%.
  - Waterloo's Ohain road: 60%.
  - Most 8 m roads and streams: about 80%.

## Hougoumont nudges reverted
- baea041 had moved four Hougoumont lines 5 m onto cell centres: the garden's east wall, the buildings' west wall,
  the Great Orchard's east hedge and the hollow way.
- With the switch they paint where Siborne's plan puts them, so they are back at x 2890, 2630 and 3090 and y 2540.
- The east wall's `raster_note` now explains this.

## Gate
- Pod A/B, whole suite:
  - 4 seeds: -7.4, with Cowpens -8.0 and Thermopylae -4.0, Leuctra +4.0 and Austerlitz +1.7.
  - 8 seeds: -2.5.
  - 16 seeds: +2.6.
  - 24 seeds: +2.1 (threshold 16): neutral. Per battle: Austerlitz +1.9, Leuctra +0.8, Thermopylae +0.6,
    Cowpens -1.1, Waterloo -0.0; the rest +0.0.
  - Adopted (default 1).
  - Austerlitz is up at every stage (+1.7, +3.6, +2.9 in the 4-, 8- and 16-seed stages). Its roads and streams were
    about 80% painted.
  - Cowpens' early -8.0 was seed noise: +1.8 in seeds 9-16.
- inv 0 on all 15 battles x seeds 1-4 with the switch on.
- Realism audit, seed 1:
  - Waterloo: drift_idle 0.01 -> 0, face3 11.3 -> 13.6, holes 3.2 -> 2.8.
  - Cowpens: face3 2.21 -> 2.15, holes 0.65 -> 0.36.
  - Mixed, no clear worsening.
