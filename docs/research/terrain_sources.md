# Terrain: real elevation and its sources

Movement (Tobler slope factor), line of sight, fire (height advantage, reverse-slope roundshot) and the
viewer's hillshade all read the engine's height grid. Until December 2026 every map's relief was a short list of
analytic primitives: Gaussian hills and ridges cut off at 3 sigma, linear tilts and `set` polygons that made flat
steps with straight cliff edges. They were unsourced shapes, and they looked it ("a bunch of straight line dents and
hills"). This file records, battle by battle, where each map's ground now comes from.

## Method (all battles)

**Base surface: Copernicus DEM GLO-30.** `map.dem` in a scenario names a small binary file of quantised heights next
to it (`scenarios/terrain/<battle>.u16`: little-endian u16 row-major from the map's north-west corner, sample (i, j)
at map point (i x cell, j x cell), elevation = offset + scale x q). `scripts/terrain/make_dem.py <battle>` builds it
from `scripts/terrain/sites.json` (landmarks, their sources, processing parameters):

1. **Georeference.** The map frame (x east, y south, metres) is placed on the earth from sourced landmarks: each has
   its map coordinates in the scenario (where the scenario puts that farm, village or road junction) and its surveyed
   latitude/longitude (cited per landmark). A rigid fit (rotation + translation, no scale) in an azimuthal
   equidistant projection centred on the anchor gives the bearing of map north. When the scenario's frame is a
   schematic "fair frame" whose distances do not match the survey, a thin-plate spline through the rigid fit's
   residuals carries each landmark exactly onto its surveyed ground (`warp` in sites.json). The anchor, the bearing,
   each landmark's rigid residual and the warp's local stretch are recorded in `map.dem.georef`. A warp keeps the
   scripted, sourced deployments on the right ground relative to the landmarks; its cost is the stretch it records
   (slopes scale by the inverse of the local stretch). Re-siting a scenario onto true coordinates would remove the
   warp; that is a larger change to every coordinate in the file and is not done here.
2. **Elevation.** Copernicus DEM GLO-30 (produced using Copernicus WorldDEM-30 (c) DLR e.V. 2010-2014 and (c) Airbus
   2014-2018, provided under COPERNICUS by the European Union and ESA; public tiles on AWS Open Data,
   `copernicus-dem-30m`): 1 arc-second posting (1.5" in longitude at 50-60 deg N), pixel-is-point, EGM2008 heights.
3. **Ground, not canopy and roofs.** GLO-30 is a surface model: woods and buildings stand on it. Pixels more than 30%
   covered by ESA WorldCover 2021 v200 (10 m) tree cover (class 10) or built-up (class 50), dilated one pixel for
   mixed edge pixels, are replaced by the harmonic (Laplace) surface over the surrounding open ground. Modern woods and
   villages are not the battle's: the scenarios' own `features` carry the period woods, farms and towns.
4. **Resample and smooth.** Cubic-spline resampling to the map frame at `dem_cell` (15 m), then a Gaussian of
   `smooth_m` (20 m) for the data's pixel-level noise (GLO-30 relative vertical accuracy ~2 m (90%) for slopes under
   20%: Copernicus DEM Product Handbook v5.0 sec. 2.3).
5. **Engine.** `Terrain::build` samples the file at each cell centre with Catmull-Rom bicubic interpolation
   (interpolating, C1, plain arithmetic, so CLI and WASM agree bit for bit), then applies the scenario's `heights`
   ops on top as historical corrections. The CLI reads the file with `Scenario::load`; the web viewer fetches it next
   to the scenario and hands it to `dem_alloc` before `sim_load`, so its hillshade is drawn from the same grid.

**Correction primitives (no hard steps).** `blend` (go to height h inside a shape through a C2 quintic edge `edge` m
wide, centred on the shape's edge: a `set` without the cliff), `shift` (raise or lower the ground inside a shape by
dh with the same edge), `fill` (erase a post-battle earthwork: the ground inside the shape becomes the harmonic
membrane spanning its rim). Every correction carries a `note` with its source and a tag: [V] read in the source,
[S] from a secondary source, [U] an estimate with its derivation.

**Engine precision with 10 m cells.** `elev_at` is bilinear between cell centres (C0; its slope is piecewise
constant over a cell). `slope_along` takes a central difference over +-max(cell, 5 m) = +-10 m, i.e. over the
two neighbouring cells: the slope of the bicubic surface at the 20 m scale, which is finer than the data's own
resolution (30 m, smoothed 20 m). Line of sight samples every max(cell, 8 m) = 10 m, every cell. Both resolve the
data; neither needs a finer step.

## Battles

(One section per battle, added as each is converted.)
