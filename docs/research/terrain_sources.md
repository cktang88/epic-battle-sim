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

### Waterloo (18 June 1815)

**Frame.** The scenario's map is a "fair frame" (docs/research/grading/waterloo.md sec. 8): straight east-west
ridges, Plancenoit 2.66 km from La Haye Sainte (surveyed 2.29 km), Hougoumont 1.27 km (surveyed 1.51 km). Six
landmarks (en.wikipedia "List of Waterloo Battlefield locations" [S]): the Mont-Saint-Jean crossroads (the Waterloo
Elm, anchor), La Haye Sainte, Hougoumont, Papelotte with La Haye, La Belle Alliance (where the Charleroi road crosses
the scenario's "La Belle Alliance ridge y ~3400") and Plancenoit. The rigid fit puts map north at true bearing 353.3
and leaves residuals of 54-398 m, so a thin-plate warp carries each landmark onto its surveyed ground; the frame's
local stretch is 0.79-1.20 (slopes are true to within that factor). Checked on the result: the Lion's Mound, which is
in the survey and not in the scenario, lands on the scenario's Allied ridge line west of the crossroads (map
3485,2045), where it stands; the crest runs along the scenario's Ohain road; La Haye Sainte lies in the hollow below
it and Papelotte in the Smohain valley.

**Ground.** 59% of the DEM pixels in the crop are woods or built-up today (Waterloo, Braine-l'Alleud, Plancenoit,
Lasne, the Bois de Paris and the Lasne valley woods) and are replaced by the harmonic surface; the fought-over field
between the ridges is open farmland and stays as surveyed.

**Corrections.**
- [S] `fill` the Lion's Mound (1823-26, 43 m, 169 m across, 300,000 m3: en.wikipedia Lion's Mound) inside r 140 m of
  its peak in the data (its skirt widened by the 30 m data, the smoothing and the warp).
- [U] `shift` +4.8 m over the fields between the sunken lane's south bank and La Haye Sainte, from the mound's foot
  to the Brussels road (365 x 170 m), faded in over 80 m: the mound's 300,000 m3 put back where it was dug. The
  earth was "taken from the ridge at the centre of the British line ... effectively removing the fields between La
  Haye Sainte farm and the southern bank of Wellington's sunken lane" (en.wikipedia Lion's Mound [S], uncited
  there). Hugo, Les Miserables II.i.7 [V]: the hillock "descended in an easy slope towards the Nivelles road, but
  was almost an escarpment on the side of the highway to Genappe"; its height is still shown by the knolls of the
  two monuments by the road; "By taking from this mournful field the wherewithal to make a monument to it, its real
  relief has been taken away"; Wellington's "They have altered my field of battle!" is undocumented. How far west
  and how deep the cut ran is not sourced, hence [U].
- The three primitives this replaces (two straight 14 m Gaussian ridges at y 2000 and 3400 and an 8 m hill by
  Frischermont) are kept in `map.heights_note` for the record.

**Results** (16 seeds, same binary): fidelity 79.6 -> 77.0, Allies win 16/16 both; inv 0 on seeds 1-4; audit seeds
1-4 mixed within seed noise (face3 27.1 -> 28.9, holes 4.5 -> 3.9, idle_off 0.57 -> 0.64; seeds 1-2 and 3-4 move
face3 in opposite directions). Cause of the drop, traced on seed 2: d'Erlon's columns waiting at y 3300 now stand
on the real forward slope of the La Belle Alliance ridge, ~1,250 m from the Allied batteries; Charlet's tirailleurs
in front of them break under that fire at 11:34 (on the primitives they screened the column), the batteries shift
to the 54e/55e column, which loses 1,000 of 1,950 men standing before 13:00, and Quiot's attack on La Haye Sainte
halts short (Charlet 'halts the costly attack'); with no French foot within 250 m of the Union Brigade, Uxbridge's
charge trigger never fires (k_heavies 0.62 -> 0.19, k_quiot_lhs 0.51 -> 0.08). The ground is sourced; the masked
mechanism is the lethality of roundshot at 1,250 m against a deep column (and where exactly d'Erlon's corps waited
before 13:30, which the scenario does not source). Not tuned.

### Agincourt (25 October 1415)

**Frame.** "The precise location of the battle is not known"; the traditional site is "the narrow strip of open land
formed between the woods of Tramecourt and Azincourt" (en.wikipedia Battle of Agincourt [S]). The scenario's field
is schematic (straight-edged woods 690 m apart). Anchor: the battle's coordinates (50.46361 N, 2.14167 E) on the
scenario's `field` zone centre (1000,1150); map north = true north [U] (the field runs north-south between the
Azincourt wood, west, and the Tramecourt wood, east; the English face north toward Ruisseauville).

**Ground.** GLO-30, woods and built-up (36% of the crop) replaced by the harmonic surface. The field lies on the
plateau, 125-135 m, falling ~10 m to the south behind the English line; the relief over the map is ~30 m. It
replaces an unsourced uniform tilt (grade 0.0006 to the north). No correction.

**Results** (16 seeds, same binary): fidelity 86.0 -> 84.4, English 14/16 both; inv 0 on seeds 1-4; audit seeds 1-2
no worse (face3 8.4 -> 6.5, holes 0.72 -> 0.57, idle_off 0.10 both, edge 0.02 -> 0.04).

### Cowpens (17 January 1781)

**Ground: USGS 3DEP.** In the United States make_dem.py takes the 3D Elevation Program's bare-earth DTM (lidar where
flown; public domain) from the national 3DEPElevation ImageServer (`dtm_3dep` in sites/<battle>.json: a lat/lon
raster at ~3 m over the crop, Gaussian pre-filter cell/2, sampled at the cell, Gaussian `smooth_m`). Bare earth, so no
woods/built-up mask. GLO-30 is not usable here: 81% of the crop is wooded today and its harmonic fill leaves only
scattered field pixels.

**Frame.** Anchor: 'a low hill as the center of his position' for the Continentals (en.wikipedia Battle of Cowpens
[S]) on the scenario's `rise` and Howard's line (1200,840). The low hill is located in the lidar [U] as the summit of
the field's spine nearest the article's battle coordinates (35.136833 N, 81.816 W): 35.133222 N 81.814283 W, 430 m
SSE of them (what the coordinates mark on the field is not stated; within 1 km the spine is a 3 m plateau with this
one rise). Bearing: map north = true 340 [U]: the scenario's Green River road (x ~1220) runs map north-south along the
spine, and the crest of the interfluve between the ravine west of the field and the creek east of it ('a ravine on
their right flank and a creek on their left flank', ibid. [S]) runs at 340 +- 5 deg through the battle coordinates
for 1.1 km; roads of the period kept to such crests [U]. Babits' maps (A Devil of a Whipping, 1998), which would
place the lines on the ground, were not read. Checked on the result: the British start line (y 1460) is 6-15 m below
Howard's rise (y 850, 296-298 m), the swale behind it (y ~700) and the second rise (y 470-520, ~297 m) where
Washington waits are in the data, and the American left (x > 1400) falls toward the creek.

**Corrections.** None. Replaces two unsourced 7-8 m ridges and a tilt (kept in `map.heights_note`). The modern SC 11
embankment and park roads (a metre or two) are in the data and not removed.

**Results** (16 seeds, same binary): fidelity 68.5 -> 69.5, Americans win 12/16 -> 13/16; inv 0 on seeds 1-4; audit
seeds 1-4 within noise (face3 1.77 -> 1.81, holes 0.42 -> 0.43, idle_off 0.09 -> 0.01, spread 18.0 -> 16.3, edge
0.02 -> 0.07). A first build anchored on the battle coordinates themselves (Howard's line 430 m NNW of the rise, the
British then on the highest ground) gave 68.5 -> 65.8 (10/16).

### Leuctra (371 BC)

**Frame.** Anchor: the Theban trophy (Pleiades 680601466 'Leuctra Tropaion', 38.26468 N 23.17432 E [S]; en.wikipedia
Lefktra gives the same point for the base of the trophy tower, identified 'with some probability' [S]; the monument
there is a 20th-century reconstruction on that base). A trophy stood where the enemy turned, and the Spartan king's
wing broke first (Xen. Hell. 6.4.13-14 [V]), so it goes on the scenario's `spartan_right_ground` (1613.8,1900) [U].
Map north = true north [U]: the Thebans on the hill opposite the Spartan camp across the plain (Xen. 6.4.4); the
scenario has them north and south. Checked on the result: the valley floor runs east-west across the map (279-291 m
along y 1600-2000) under the Spartan line (y 1906); the Boeotians stand on the foot of the northern slope (295-305 m),
the trench (y 2230) lies at the foot of the southern slope and the Spartan camp (y 2450) on it (320-335 m); both
slopes rise to 340-370 m at the map's north and south edges, where the scenario had two 30 m ridges.

**Ground.** GLO-30, woods and built-up (16.5%) masked. No correction. Replaces the two unsourced ridges (kept in
`map.heights_note`).

**Results** (16 seeds, same binary): fidelity 68.7 -> 68.5 (within noise), Boeotians 9/16 -> 8/16; inv 0 on seeds 1-4;
audit seeds 1-4 mixed within noise (face3 0.68 -> 0.74, holes 0.04 -> 0.00, idle_off 0.05 -> 0.07, spread 10.4 -> 7.9).

### Thermopylae (480 BC, day 3) - built, parked

**Frame.** Anchor: Kolonos, the epitaph hill of the last stand (vici.org 26072, 38.795853 N 22.537041 E [S]), on the
scenario's `kolonos` zone (1950,355.75). Bearing: map north = true 359.4, the bearing that puts Anthela's Demeter
temple (vici.org 26074 [S]; the West Gate is the cart-way 'at the river Phoenix near the town of Anthela', Hdt 7.176
[V]) on the scenario's pass axis (y ~355) west of Kolonos; the coast road runs east-west there. Anthela's residual
along the pass is 1,166 m: the scenario compresses the pass west of the wall (West Gate at map x 800, 1.15 km from
Kolonos; Anthela is 2.31 km), so it is reported, not warped (a 2x stretch would halve every slope). Checked on the
result: the foot of Kallidromo (the scenario's cliff band, y 385-520) lands on the break of slope in the data
(x 1700-1950: the rise starts at y 450-500; x 1300: y ~600), and the Kolonos spur shows ~6 m over the road.

**Ground.** GLO-30, built-up masked (10% of pixels). Tree cover is NOT masked here (`mask_classes [50]`): 94% of the
crop is wooded mountain, and a harmonic fill over it would erase a 790 m mountain; the canopy (maquis and oak, a few
metres) stays in the surface [U]. Relief over the map 8-797 m (the schematic primitives had 160 m).

**Corrections.**
- [S]/[U] `shift` -20 m over the coastal strip north of the cliff (the pass and the 480 BC sea), its 60 m edge along
  the middle of the cliff band: the battlefield 'is now buried under 20 metres (66 ft) of soil' (en.wikipedia
  Thermopylae [S], uncited there); the shoreline has advanced 'by as much as 9 km' since 480 BC (ibid.; Kraft, Rapp,
  Szemler, Tziavos and Kase, J. Field Archaeology 14 (1987) 181-198 [S], not read). Uniform depth [U].
- [S] `blend` to 0 m (sea level) over the scenario's sea polygon, edge 20 m: the 480 BC shore ran along the foot of the
  mountain at the pass (en.wikipedia shoreline map after Rapp and Hill, Geoarchaeology (2006) fig. 3.19 [S]); 'On the
  north side of the roadway was the Malian Gulf' (en.wikipedia Battle of Thermopylae [S]). The water itself (sea,
  and the hot-spring marsh the Phocians made, Hdt 7.176) is the land-cover features' business, not set here.
- The three primitives this replaces (a 160 m ridge at y ~1500, a 14 m hill on Kolonos, a 50 m hill at the Phocian
  post) are kept in `map.heights_note`.

**Path.** The scenario's mountain path road (and Hydarnes' `via`) ran straight from the ridge (1850,1480) to the coast;
on the real ground its first leg drops 150 m in 200 m (a 75% scarp, x 1700-1850). Its on-map descent is re-drawn as
the least-walking-time line (Tobler, 16-neighbour Dijkstra on the DEM) from the plateau at (1450,1500) to the East Gate
(2860,420) [D]: the Anopaia ends 'by the town of Alpenos ... where is the very narrowest part' (Hdt 7.216 [V]); the
Phocian post was the hill near Nevropolis (Pritchett 1958, 209-210; MacKay 1963, 254-255; Wallace 1980, 18 n. 22, via
Rop, Historia 68 (2019) 413-435 n. 26 [S]), off this map; the line of the descent is disputed (Wallace, AJA 84 (1980)
15-23, the spacious Vardates route; Pritchett's Chalkomata variant [S]; 'what route they took to descend' is still
debated, St Andrews Mountains of Greece, Kallidromos [S]). No surveyed descent line was found, so the on-map leg is
the walkable line, not a surveyed one. Grades on it: 40% for 160 m at the plateau edge (x 1590-1750), 10-25% below;
a lone walker takes 37 min from the plateau to the East Gate (the primitives: ~10 min).

**Results** (16 seeds, same binary). First build (old straight path): fidelity 80.1 -> 75.7. With the re-drawn path:
80.1 -> 75.1, Persians 16/16 -> 15/16; inv 0 on seeds 1-4; audit seeds 1-4 face3 0.34 -> 0.52, holes 0.27 -> 0.33,
idle_off 0.09 both, spread 14.2 -> 16.4. **Parked** (/tmp/claude-0/dpm/terrain_thermopylae.patch: the scenario, its .u16 and sites/thermopylae.json; this section is on main). Cause, traced on
seed 2: Hydarnes leaves at 09:00 (the scenario's [D] departure, 'with Xerxes' attack') and needs the real descent of
~430 m. His ten 1,000-man deep_mass bodies (16 x 45 m; `deploy: column` leaves them in deep_mass) crowd each other on
the 40% plateau edge at 0.02-0.15 m/s (09:25: all ten Moving within 250 m of (1700,1430)), so the column is still at
(1915,1271) at the th_d3 time (th_d3_hydarnes 0.16 -> 0.08), the hillock is never surrounded and Leonidas survives in
most runs (leonidas_killed 0.77 -> 0.58), Phocians and Thebans scatter (th_d1_phocians 0.94 -> 0.26,
thebans_captured 0.97 -> 0.65), phys_facing 5.7% -> 18.8% (the column on the slope). Two inputs the real ground
exposes, neither tuned here: (1) the departure time: Hdt 7.223.1 [V] has Xerxes wait until market-filling 'for so
Ephialtes had instructed him, as the descent from the mountain is more direct and much shorter than the circuit and
the ascent', i.e. the descent was under way before the attack, not started with it; (2) a 10,000-man column on a
mountain path in deep_mass blocks rather than a file column (movement).

First build (the old straight path): fidelity 80.1 -> 75.7 (face3 0.34 -> 0.60): the straight line from the ridge
(1850,1480) to the coast first drops 150 m in 200 m (a 75% scarp, x 1700-1850), which no path takes; the Immortals
crossed it at 0.05-0.17 m/s and reached the rear after 11:00, and Leonidas survived in 7 of 16 runs. That is what led to
the re-drawn path above.

### Hastings (14 October 1066)

**Frame.** One landmark: Battle Abbey's high altar, which "reportedly stood on the spot where Harold died"
(en.wikipedia Battle Abbey, 50.915 N 0.4858 E, 3 decimals, +-50 m [S]), on the scenario's crest zone centre
(1000,500); map north = true north (the English face south, the Normans come up from the south; Historic England
Battlefield Report 1995 [S]).

**Ground.** Not GLO-30: the town of Battle and the abbey cover the ridge, and with them masked 55-82% of the crop was
interpolation, while unmasked roofs left a 10 m knob at the altar. England has a bare-earth survey: the Environment
Agency LIDAR Composite DTM 1 m (Open Government Licence v3.0, WCS), whose processing already removes buildings and
vegetation. Pre-filtered to 5 m, sampled at 10 m, Gaussian 10 m. The hilltop terracing the monks made for the abbey
is in the survey and is not removed (its extent is not sourced). It replaces a straight 32 m Gaussian ridge cut at
the line's ends and two hills.

**Results** (measured on a087603, before the lattice and the current defaults; 16 seeds, same binary): fidelity 62.2
-> 63.5, Normans 10/16 -> 12/16; inv 0 on seeds 1-4; audit: seeds 1-2 face3 17.7 -> 31.4 and blob 0 -> 0.12 (worse),
idle_off 2.33 -> 1.41 and spread 32.9 -> 24.0 (better); seeds 3-4 face3 25.2 -> 24.9, blob 0 both, idle_off 0.61 ->
1.00. Over the four seeds face3 21.4 -> 28.1: open.

**On the current defaults** (6abc4ae, seeds 1-2): inv 0 on both; battle fidelity 70.6 -> 70.0; the winner flips from
the Normans (2/2) to the English (2/2), the Norman army breaking at 17:57 and 18:04 where on the flat ground the English
broke at 14:05 (s1). Landed as a sourced data correction (WORKFLOW adoption rule of 2026-12-09); why the wall holds on
the surveyed slope is open (BATTLE_TODO, Hastings).

### Left on primitives (site or frame too uncertain to place real ground)

- **Marathon.** The site is known (the Soros, Pleiades 38.117935 N 23.978343 E; the Vrana tumulus 38.12349 N
  23.94903 E [S]), but the scenario's map is a 3 x 3 km schematic of a plain ~9 km long: the camp spur (map 450,2750),
  the Soros (not in the scenario) and the Great Marsh (map x 1950-2600, y 150-1000) would need 1-3 km residuals or a
  ~0.5x warp (slopes doubled), and the scenario's orientation (sea on the Greek right, the marsh ahead right) fixes the
  bearing only to within ~40 deg. The fought ground itself is a gentle seaward slope (GLO-30 along the Vrana-sea
  line: 38 m at the valley mouth, 17 m at 1 km, 10 m at 2 km, 4 m at 3.5 km, the 490 BC shore further inland than
  today's [not quantified]), close to the scenario's flat plain. Needs the scenario re-sited on the plain first.
- **Pharsalus.** The site itself is disputed: south of the Enipeus near Pharsalus (Appian 2.75; Kromayer, Gwatkin) or
  north of it near Palaepharsalus (Holmes, Lucas, Pelling, Morgan) (docs/research/conduct/pharsalus.md).
- **Cynoscephalae.** Hammond (JHS 108, 1988) identifies the hills but was not read; the site is disputed
  (conduct/cynoscephalae.md 3); the scenario's 7 km straight ridge has no landmark to place on the real range.
- **Zama.** The battlefield's location is unknown (several candidate plains in Tunisia).

### Pydna (168 BC)

**Site and frame.** Hammond's site (JHS 104 (1984) 31-47), the plain below Kitros, is confirmed by Morelli (Klio 103
(2021), 'La battaglia di Pidna. Aspetti topografici e strategici' [S, read]), who puts the battle between the
Alkovitsa (the Leucus) to the north and the Agios Dimitrios (the Aeson) to the south, the fronts running north-south,
'the Roman army to the west and the Macedonian to the east', a front of ~3.5 km. The scenario's frame fits that
reading turned through 116.6 deg: its front runs along map x for 3.7 km (rom_cav x 940 to the Roman river guard x
4850), the Macedonians face map south (true west, toward the Romans on the slopes below Kitros), the fight begins at
the stream on the Macedonian left (map x 4950: the Agios Dimitrios-Aeson, by the Roman camp, Morelli), and the
Olocrus foothills lie behind the Romans. Landmarks: the two ends of Hammond's 'initial front of the battle' (Hammond
1984, 40 fig. 3, as redrawn by Morelli 2021 fig. 7), digitised from the figure and registered on Kitros (Pleiades
491704) and Pydna (Pleiades 491703) at 76 px/km (the figure's scale bar: 78) with a 2.9 deg rotation: north end
40.38392 N 22.61838 E by Alyki, south end 40.35306 N 22.59814 E by the Agios Dimitrios, 3.83 km apart at true 26.6 deg.
They go on the scenario's front ends (x 940 and 4730) at the middle of the gap between the lines (y 2300) [U]. Map
north = true 116.6, the anchor pinned on the north end; the south end's residual is 44 m.

**Ground.** GLO-30, woods and built-up masked below 60 m (the Kitros heights' wooded ravines keep their relief [U]).
The Macedonian line stands on the plain at 7-34 m, the Romans 900 m west on the foothills at 16-45 m: the phalanx
advances 10-15 m uphill over ground cut by the spurs and ravines that run down from Kitros toward the sea, which the
scenario's rocky band behind the Roman front stood for. Replaces an unsourced tilt and two hills (kept in
`map.heights_note`). **Land cover not set here:** 15% of the map (its north-west, true north-east: the sea and the
Kitros lagoon by the saltpans) is at or below 0.5 m and carries no sea or marsh feature; the scenario's light woods
(y 0-900) lie partly on it.

**Results** (16 seeds, same binary): fidelity 87.2 -> 87.5, Romans 16/16 both; inv 0 on seeds 1-4; audit seeds 1-4
mixed (face3 6.33 -> 7.38, idle_off 1.15 -> 1.59 worse; holes 2.40 -> 2.28, edge 0.09 -> 0.06 better).

### Cannae (216 BC)

**Site [S].** The right (south-east) bank of the Aufidus (Ofanto), downstream of the hill of Cannae, Kromayer's site
(Kromayer and Veith, Schlachten-Atlas zur antiken Kriegsgeschichte (1922) Roem. Abt. Blatt 6, text pp. 21-22 [V];
Antike Schlachtfelder III (1912) 278 ff., not read). It reads Polybius as written: Hannibal's camp on the same bank as
the larger Roman camp (3.111.11 [V]), the Romans crossing from it with the troops of the larger camp to the bank of the
smaller camp (east of the ford, 3.110.10 [V]) and forming 'the whole army facing south', the Roman horse 'close to the
river on the right wing' (3.113.1-3 [V]); Hannibal crosses too and faces north (3.113.6, 3.114.8 [V]). Kromayer's map
has both camps on the north bank, the battle on the south bank between the hill and the Cas.e Vecchie, the Romans
facing south-south-west, their right 'not on the river, but on the slope that leads down to the river', their left
unsupported (p. 22). It 'gained more and more ground, eventually becoming generally accepted' (The Thirsty Gargoyle,
'Armageddon on the Aufidus: locating the battle of Cannae' (2013), a survey of the theories [S]). Alternatives,
listed there: the traditional site on the south-east bank near Barletta; Hesselbarth and Arnold south-west of the
hill; Dodge, Lehmann and Delbrueck, and De Sanctis on the left (north) bank (De Sanctis with the Romans facing
north-east); Connolly (1981) and Goldsworthy (Cannae, 2001) between the hill and a river that then ran further north,
on a ~2 km front. The 216 BC course of the river is not known: no geomorphological study of the Ofanto's old
channels has been made ('until we know exactly what course it took in 216 BC we can never be fully sure where the
battle was fought', ibid.). Mahaney (Studia Quaternaria 41 (2024) 37-42 [S, read]) puts the field north of the
escarpment by the museum, the Romans facing west-south-west; not adopted (no lines placed).

**Frame.** Kromayer's sheet (1:50,000; printed scale bar 1 km = 163.5 px of the Heidelberg scan, 6.12 m a pixel) is
registered on the citadel of Cannae (41.29661 N 16.15128 E, OSM) and turned -0.8 deg by the best rigid fit of its
Aufidus to the modern Ofanto (OSM; median 190 m off: the river has moved). The north-west end of his lines (midway
between the Roman horse and Hasdrubal's heavy horse, by the R. del Carcere) goes on the scenario's Roman right
between the lines (map 1665,1670) [U]; his lines run at true 111.8, so map north = true 21.8 and the Romans face
true 201.8. The scenario's front (2.1 km, Goldsworthy's) is kept: it covers the north-western half of Kromayer's
4.4 km line, the Roman left ending near the middle of his. Checked on the result: the citadel lands 1.3 km behind
the Carthaginian left (map 486,2942) on its 60 m hill, the escarpment runs down from the Roman right to the
floodplain (map x < 1300 at the lines), and the ground rises gently toward the Carthaginians (Roman line 31-33 m,
Carthaginian line 39-42 m; Kromayer's spot heights 31 behind the Romans and 38 between the lines).

**Ground.** GLO-30, woods and built-up masked (60% of the DEM pixels are WorldCover tree cover or built-up: the
terrace is planted with trees, olive groves in Mahaney's description); harmonic fill. Replaces an unsourced uniform tilt (kept in `map.heights_note`).

**River [S]/[U].** Decision (2026-12-04): follow the ancient sources, the Aufidus against the Roman right. Polybius
puts the Roman horse 'close to the river' on the right (3.113.3 [V]) and Livy has them shut in between the river and
their own foot, 'hinc amnis, hinc peditum acies claudebant' (22.47.3 [V]); Kromayer instead reads both as the slope
down to the river (p. 22 [V]). On this ground a river on the Roman right flank is physically impossible. Elevations
(GLO-30 as built, map frame):

| point | elevation |
|---|---|
| Roman right at deployment (map 1665, 1390) | 33.2 m |
| cavalry ground before it (x 1600-1950, y 1390-2100) | 33-42 m (36.5 m at the 07:00 clash point 1810, 1750) |
| the flank line further south (x 1650, y 2200 / 3000 / 3600) | 44 / 62 / 72 m |
| Kromayer's 1912 channel (18 digitised points) | 9.3-13.9 m on the floodplain, 15-16 m on four points of the lower slope |
| nearest ground at or below 12.5 m to the Roman right | 555-570 m off, at map (1250-1270, 1000) |

A channel along the flank would run 20-30 m above the river's own floodplain on both sides of the field and would have
to climb 11 m (to y 2200) and then 40 m (to the south map edge) on its way; the escarpment between flank and floodplain
falls 33 -> 11 m over 700 m at the lines. So the channel is fitted to the lowest ground nearest the Roman right that the
sources allow (on the Romans' right, not across the field): 40 m inside the 12.5 m contour scanned west from the Roman
right, row by row (the cut bank at the foot of the escarpment, including the meander scallop at x 1430-1650,
y 400-700 under the Roman right's rear, 9.4-10 m), and upstream it joins Kromayer's channel at map (330, 2100). At the
lines it runs 700-800 m west of the Roman right; nearest approach ~600 m at y 1000. That is no nearer than Kromayer's
channel (500-600 m, partly on the 15-16 m lower slope, i.e. ~100-150 m of registration error). The sources' river at
the flank cannot be had on Kromayer's site as registered: what would give it is a different site or a different
placing of the lines on it (the anchor of the Roman right is [U]; Kromayer's own text puts the Roman right 'on the
slope', and the registered point is on the terrace top 250-700 m from the slope's foot). Not changed here (a site
decision). The original terrain update left a speculative 12 m stream (x 1500–1550, y 0–1800) in place.

**Correction after the combat audit.** The legacy stream intersected the revised Aufidus in several places.
Feature order painted a traversable strip into the river, including the 10 m cell centred on (1545, 195).
Cannae seed 3 left a fleeing mounted unit along the edge of that strip for over 50 minutes. The map now omits
the unsourced stream. The river course, elevation grid, orders and starting positions are unchanged. The results
immediately below describe the earlier map. See [the new review](audit/combat_review.md) for the paired test.

**Results** (same binary, origin/main dffeaa5 + this data; 24 seeds = 16 + 8 more). Decomposition, 16 seeds:
flat ground + old river (base) 78.1; real ground + old river 77.6; real ground + Kromayer's channel 77.8; real ground +
the fitted channel 77.8 (24 seeds: 77.93 -> 77.63, -0.3, noise; re-checked after rebasing on 86b19ed, 16 seeds 77.5 -> 77.8). Carthaginians 16/16 (24/24) in all. inv 0 on seeds
1-4. Audit seeds 1-4 within the seed spread (holes 3.38 -> 2.43, face3 2.48 -> 2.15, spread 20.8 -> 19.5 better;
idle_off 0.49 -> 0.57, sd 0.24-0.49). Per phase (16-seed medians, base -> ground+old river -> ground+fitted):
- P2, the horse fight by the river: Roman right horse broken 38 -> 37 -> 33 min after the start; d0700_rom_cav_r
  0.92 -> 0.96 -> 0.85 (2 of 16 runs out of band). Cause: the river. With the river 700 m off, the Roman squadron on
  the flank has free ground beside it as wide as its front, so `wheel_room_k` no longer holds it and cav_decide's
  quick rule turns it at the first shock: seeds 1, 2, 3, equites 1 'gives way ... and turns' at 06:55-06:58 with 0-5
  men lost (seed 2: routs at 06:56 at 479 of 480 without a melee), while with the old river on the same ground it
  fights in melee to 06:58, 07:04 and 07:14. Counterfactual: the old river put back on the real ground (variant
  ground+old river) restores the fight. This is the sources' box-in lost with the river, not a ground effect.
- P3-P5, the Libyan wheel and the Roman collapse: Libyans (west) in contact 47.5 -> 43 -> 42 min, Roman army broken
  152 -> 138 -> 140 min, Carthaginian loss 0.044 -> 0.030 -> 0.038 (history 0.116-0.162: both too low),
  k_libyan_w_flank 0.27 -> 0.13 -> 0.21. Cause: the ground's grade. The real field rises 1.2% toward the Carthaginians
  (plane fit over the lines: dz/dy +0.0121, Roman line 31-33 m, Carthaginian 39-42 m; Kromayer's spot heights 31 and
  38, p. 22 [V]) against the flat map's 0.2%, so the Romans close uphill (melee `slope` 1 + 2 dz/dist, movement
  slope factor). Counterfactual: the same DEM with the fitted plane removed (old river): Libyans 45 min, army broken
  153 min, Carthaginian loss 0.051, k_libyan_w_flank 0.25, d0930_car_lib_w 0.44, i.e. back to base. It is the
  sourced ground acting through general mechanisms; kept.

### Gaugamela (331 BC)

**Site [S].** The plain west of Tell Gomel (Gir-e Gomel) on the Navkur plain, the 'northern hypothesis': Tell Gomel is
the only site north of Jebel Maqlub associated with the battle, and the scholars who take a side follow it more often
than the Karamleis region (fifteen works against five in the count of Marciak, Sobiech et al., 'Potentialities and
limitations of research on VHRS data: Alexander the Great's military camp at Gaugamela on the Navkur Plain', Remote
Sensing 13 (2021) 904, p. 3 [S, read]); a GIS viewshed study finds it consistent with the sources' visibility (hills
hiding the armies from each other at ~12 km, full view from hills ~5.5 km off: Arrian 3.9.3-4, Curtius 4.12.15-24),
the Karamleis and Qaraqosh sites not (Marciak, Szypula, Sobiech and Pirowski, Iraq 83 (2021), abstract [S]).
Alternatives: Karamleis (Karamlesh), Qaraqosh, Tell Aswad and a mound south of Wardak, all south of Jebel Maqlub
(ibid.). Note: the brief's 'Stein's identification' is not borne out: 'on the authority of A. Stein, Karamleis, in
particular, has become the most well-known identification of Gaugamela, south of Jebel Maqlub' (Marciak et al. 2021,
p. 3); Stein did not propose Tell Gomel.

**Frame [S]/[U].** Marciak et al. put Alexander's final camp on the hills west of Mahad, 'about 5-6 km distant from the
Al-Khazir River (which must have marked the contour of the Persian line)', overlooking the plain toward Tell Gomel
(p. 4, fig. 2). The stream in GLO-30 and OSM 5.5-6 km east of the hills' foot (the Gomel, a Khazir tributary) runs true
north-south at 43.475 E from 36.60 to 36.67 N. The scenario's Persian line runs along map x with the Persians facing
map south, so map north = true 90 (the Persians face west, toward the hills and the Macedonian approach) and the
anchor puts the rear of the Persian centre (map 3400,1150, 130 m behind the levy reserve) on the stream at the
latitude of the middle of the camp hills (36.615 N, fig. 2) [U]. Which way along the stream the lines lay is not in
any source read. Tell Gomel (Pleiades 874478, Barrington 89 F4 [S]) lies 4.7 km south-south-east of the anchor,
behind the Persian left. The Macedonian line (y 3000) lands 4.0 km east of the hills' foot; the scenario's baggage
camp zone (y 4450) 2.5 km from it, on the plain (not the fortified camp on the hills).

**Ground.** GLO-30, woods and built-up masked (2.9%). The plain falls 26 m over the map's 7 km from true north to south
(map x, 0.4%) and rises 5-20 m westward toward the hills behind the Macedonians: the 'levelled' ground of Arrian 3.13
is in fact an even plain. Replaces an unsourced 4 m ridge behind the Macedonians (kept in `map.heights_note`). The
stream itself is not drawn as a feature (no historical channel sourced); it shows in the ground as a 1-5 m dip behind
the Persian reserve.

**Results** (16 seeds, same binary, origin/main 86b19ed engine; identical on 70405d2). Decomposition: unsourced 4 m ridge (base) 81.0;
no relief at all (the DEM flattened, ridge gone) 80.5; real ground 81.9. Macedonians 16/16 in all; inv 0 on seeds
1-4; audit seeds 1-4: holes 2.25 -> 1.20 and idle_off 0.24 -> 0.10 better beyond the seed spread, face3 2.05 -> 2.10
within it, face3_pct 34.3 -> 38.7 worse (sd 2.2). Gains: k_phalanx_centre 0.84 -> 0.98, gau_d0715_per_left 0.73 ->
0.84, k_wedge_darius 0.62 -> 0.70, k_flank_fight 0.66 -> 0.73. One drop traced: `gap` (Simmias' taxis first in
contact 07:15-09:00, Arrian 3.14.4) 0.75 -> 0.58, pass 8/16 -> 1/16. Most of it is the unsourced ridge going
(flattened counterfactual: pass 3/16, mostly no contact at all); the rest is the real ground: the
centre scythed chariots, refused by Polyperchon's taxis at 06:52 (seeds 1-3, 5, 6 of 1-6), fall back 300 m and
re-charge; in seeds 1-3 and 6 they rout at 07:03-07:05. Seed 1 traced: re-charge at 06:59 into the interval at the
right end of Simmias' taxis (contact at x 3910 against its right end at x 3815), melee 07:01-07:03, rout; so the taxis' first contact is a chariot at 07:00, before the window (base: the same chariots broke at 06:54 or
kept refusing). Chariots running through the phalanx's intervals are Arrian's (3.13.6), so this is the checkpoint
taking any first contact, not a wrong halt; not tuned. The refusal draw itself (`refuse_k` x target steadiness x
aspect) is unchanged: Simmias stands Steady, morale 1, cohesion 1 at 07:00 in both.

### Hydaspes (326 BC)

**Site [S].** Stein's: Alexander's camp near Haranpur, the crossing 17 miles upstream from Jalalpur (the headland, the
Kandar Kas ravine for Curtius' 'praealta fossa', the island of Admana), the landing on the left bank by Nurpur, and the
battle on 'this absolutely open and flat ground stretching south of the left bank of the river'; 'it is quite
impossible to determine the exact position of the battlefield' (Stein, 'The site of Alexander's passage of the
Hydaspes and the battle with Poros', Geographical Journal 80 (1932) 31-46, pp. 41-43 [V]). Alternatives (ibid. and
docs/research/conduct/hydaspes.md): Cunningham, camp at Jalalpur and crossing at Dilawar; V. Smith, crossing at Bhuna
10 miles above Jhelum town; Lendering (Livius), the crossing near the Mangla dam and
the battle south of Jhelum town, the river then far from Jalalpur and Haranpur [S].

**Frame [U].** The scenario's Hydaspes runs along its west edge with the Macedonians upstream (map north) and the
Indians downstream facing them; the Jhelum's channel (OSM) runs at 59.4/239.4 deg over 12 km about the anchor, so map
north = true 59.4 and the river lies true north-north-west of the field, on the Macedonian right, as on Stein's left
bank. Along the river the lines are placed midway between the landing by Nurpur (Noorpur Peeran, OSM) and Porus' camp,
'some point near the present towns of Malakwal and Miani' (p. 43) [U]: the scenario's river centre line abreast of
the Indian line (map 382,2690) on the nearest point of the OSM channel (32.5774 N 73.2701 E, 490 m from the midpoint).

**Ground.** GLO-30, woods and built-up masked (33%: orchards and villages). The plain lies at 207-218 m over the whole
map: flat within 10 m over 7 km, with 1-3 m palaeochannel scars, the river bed's low ground along the west edge, and a
gentle rise away from the river. The scenario had no relief; its river, shallows, firm sand and woods are unchanged.

**Results** (16 seeds, same binary, origin/main 86b19ed engine; identical on 70405d2). Base (no relief) 76.5 -> real ground 77.2;
Macedonians 16/16 both; inv 0 on seeds 1-4; audit seeds 1-4 no worse (idle_off 0.73 -> 0.24, face3_pct 40.3 -> 35.5,
spread 24.2 -> 18.6, edge 0.08 -> 0.02 better; face3 0.77 -> 0.82 and holes 0.20 -> 0.25 within the seed spread).
Counterfactual: the same DEM flattened to one height gives runs bit-identical to base (76.5, every checkpoint
equal), so the absolute height (207-218 m) does nothing and every change is the 1-3 m relief. Gains:
hyd_d1000_mac_phalanx 0.63 -> 0.77, hyd_cavl_at_elephants 0.67 -> 0.81, k_coenus_rear 0.59 -> 0.71. One drop traced:
hyd_mac_killed 0.68 -> 0.52 (median 0.008 -> 0.004 of 14,800, i.e. ~120 -> ~60 dead; pass 5/16 -> 4/16; both under
Arrian's partial 300). Not a slope edge in the fight: in melee the phalanx and light troops stand within 0.2 m of
the height of the Indian body they fight (mean 1 + 2 dz/dist 0.98-1.02, seeds 1-4). Macedonian casualties by cause,
seeds 1-4 flat -> real: 1036/226/436/677 -> 545/275/623/250, two seeds up and two down; the 4-seed sum's fall is
one flat-ground press (seed 1: 412 crushed, `press_k`) that does not recur. On the relief the elephants rout and
rally more often (rout events 31 -> 52 over seeds 1-4) and the Indian army breaks later in seeds 1-2 (09:09/09:19
-> 09:46/09:30), toward Arrian's longer elephant fight (BATTLE_TODO). Seed noise on a count that is low before and
after (the open 'Macedonian dead' item), not a mechanism; not tuned.
