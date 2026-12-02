
## Sixth landing: P2 Hougoumont's missing walls (data)

**Trace (seed 1, before).** The garden was French from 13:10. The 100e Ligne went from (2898,2615) to (2866,2613) at
13:08-13:09, straight across the line of the garden's east wall (x 2890), then met the Nassau battalion inside.

**Root cause.**
- `Terrain::build` paints a 10 m cell when the cell's centre lies inside a feature.
- A 4 m `line` drawn on a cell boundary (x a multiple of 10 ending in 0, here x 2890, 2630 and 3090, and y 2540)
  has no cell centre within 2 m, so it paints nothing.
- Checked by sampling every thin line against the cell centres around it. These were 0% painted:
  - the garden's east wall;
  - the buildings' west wall;
  - the Great Orchard's east hedge;
  - the hollow way.

**Fix (data).**
- The four lines are moved 5 m onto cell centres (x 2885, 2635 and 3085; y 2545), within the accuracy of the plan
  (Siborne 1848 p. 341 [V]: the garden "inclosed on the south and east sides by a high brick wall, and on the north
  side, facing the British Line, by a hedge").
- A `raster_note` on the east wall records why.

**Results** (16 seeds on 3dac841).
- hougoumont_held 25% -> 31% (closeness 0.62 -> 0.66).
- k_hougoumont_day 0.14 -> 0.09.
- Fidelity 78.1 -> 77.7, within noise.
- inv 0 on seeds 1-4.

**Next divergence (seed 1, after).**
- The French now come in over the garden's north hedge from the Great Orchard's north corner (the 100e Ligne at
  (2884,2560) at 13:15, in the garden at 13:28). They hold it from 17:53.
- They reach the orchard before Hepburn's 3rd Guards are sent there at 14:00.

**Still partial.** Two thin lines elsewhere at Waterloo, the hedge d'Erlon crosses (48%) and the Ohain road (61%),
are only partly painted. A supercover rasterisation of thin lines would fix this on every map, but it is an engine
change for another pass.
