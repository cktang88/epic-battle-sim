# Land cover: the battlefield's surface and its physical effects

Scope: `map.features` (what covers each cell), the ground types in `crates/sim/data/common.json` (`terrain`), the
new `map.ground` zones (local wetness), and how the engine reads them: movement, walking energy, formation order,
cover from missiles, line of sight, footing. Elevation is not covered here: it is in terrain_sources.md (another
agent's area). The web viewer's drawing is also another agent's.

Tags: **[V]** the passage was read for this file (edition and page or chapter given); **[S]** taken from a secondary
source or a quotation of the primary in one; **[U]** a design value or an extrapolation with no direct source.

## 1. Audit (December 2026, main ac37f89)

### 1.1 What a cell carries

Each 10 m cell (20 m at Gaugamela and Hydaspes) has one ground type. The type sets these values:

| property | engine use | read by |
|---|---|---|
| `foot`, `horse`, `wheeled`, `tracked` | speed divisor by kind; 99 = impassable | terrain.rs move_cost; path.rs |
| `mud_sens` | how far the weather's wetness turns it to mud: horse x(1 + 0.9 wet mud_sens), wheels x(1 + 1.4 ...) | move_cost |
| `eta`, `sink` | Pandolf terrain factor and yielding-ground cost for the walking energy (soft ground tends to bog, eta 1.8, as it wets) | movement.rs ground_energetics -> physio |
| `disorder` | the order a moving body can keep (cap = 1 - disorder x rough_sens x 20 x (1.3 - 0.5 drill)); also caps re-dressing at rest and slows formation changes | movement.rs, morale.rs |
| `cover_fire`, `cover_art` | hit-probability factor for a target standing in the cell | combat.rs |
| `block_h`, `los_atten` | sight-line obstruction height and attenuation per 10 m | terrain.rs los (perception, targeting) |
| `melee_def`, `blocks_cav`, `barrier`, `loopholed` | strongpoints, horse-proof ground, stakes, loopholed walls | combat.rs |
| `water` | rivers and sea | movement |

Weather: `ground_wet` (0..1) at the start, rain raising it and FAO-56 evaporation drying it through the day
(env.rs, dry_et_k). Before this work it was one number for the whole field.

### 1.2 The questions asked, answered for the engine as it stood

| question | before | now |
|---|---|---|
| Does a standing crop hide a lying or kneeling man but not a standing one? | **No.** The crop has one height (1.5 m) for every field. The sight test ignores cover of the same type as the cell the observer or target stands in, so where the crop is the base type (Waterloo) it never counts. The target is tested at the eye height of its unit type (2.5-2.6 m, the mounted officers), not at the height of its men. Lying down (prone_k) is off. | open (section 4) |
| Do woods have a canopy height for sight? | One height per type: forest 15 m, light woods 10 m, orchard 5 m. No per-wood height. | open |
| Is a ditch a negative-height line that costs movement, breaks order and gives cover? | Only the modern `at_ditch` (impassable to horse). No field ditch. No feature carves the height grid. | open |
| Are villages built-up cells with walls and buildings? | Yes where drawn: `town` (cover 0.4, melee 1.4), `building` (0.2, 2.2, horse-proof), `wall`, `high_wall`, `loopholed_wall`. Waterloo's farms are walled and built. Most ancient maps have none. | per battle (section 3) |
| Hedges, sunken lanes, marsh, streams, fords? | Hedge: 2.5 m, sight attenuation 0.4 per 10 m, foot 1.8, horse 3.0, cover 0.65. Sunken road: no depth (cover 0.45 stands in for it). Marsh: foot 2.5, horse 4, wheels impassable. Stream: 1.8 for foot and horse. Ford: `shallows`. | unchanged |
| Footing: does wet ground affect speed, fatigue, impetus and order? | Speed: horses and wheels by mud_sens, men by the energy of walking (eta to 1.8, sinkage). Fatigue: the same energy. Charge impetus follows the speed actually reached, so it falls on mud. **Order: no.** Wet ground never disordered a body. **Depth: no.** Knee-deep mud cost the same as a bog. **Place: no.** One wetness for the whole field. | order and place: footing_k (section 2); depth: open (section 4) |
| Does wetness change over the day? | Yes: rain in, FAO-56 evaporation out (dry_et_k). | unchanged; now also varies by place |

### 1.3 Sourcing of the library values

Most per-type numbers come from the design table in terrain_movement.md section A, which marks them [E] (estimates,
Dupuy's daily-scale terrain multipliers rescaled). Here they are [U] until replaced. The sourced ones:

| type | value | tag | source |
|---|---|---|---|
| all | eta (Pandolf terrain factor) road 1.0, dirt 1.1, light brush 1.2, heavy brush 1.5, swamp 1.8, loose sand 2.1 | [S] | Soule & Goldman 1972; Pandolf et al. 1977 (data.rs) |
| beach | sink 1.30 J/kg/m | [S] | Zamparo et al. 1992 (physio.rs) |
| firm_sand | open-ground costs, mud_sens 0.1 | [V] | Arrian 5.15.4 (Hydaspes) |
| high_wall, loopholed_wall | impassable to formed foot, 2.5 m, loopholed | [V] / [U] height | Siborne 1848 pp. 341-344 |
| all others | foot/horse/wheeled costs, cover_fire, cover_art, block_h, los_atten, disorder | [U] | terrain_movement.md table A [E] |

## 2. Footing (footing_k: gated, parked)

Gated (local A/B 15 x 24 seeds +3.1, threshold 16; inv 0 on 15 x 1-4; audit seeds 1-2 holes, face3 and
idle_off better, spread 18.0 -> 19.1) but not yet landed: the landing guard reads the two test-helper `Terrain`
literals the new fields extend as a revert of loophole_k (8aefbf5) until that commit is three days old. The patch
is parked at /tmp/claude-0/dpm/lc_footing_k.patch. Two effects, one switch. Standing still on wet ground costs no order: the re-dressing cap is unchanged.

**(a) Wetness by place.** `map.ground` lists zones, each with a factor on the weather's wetness (capped at 1). A zone
may be limited to hollows with `below_m`: cells lying that many metres below the mean ground within `radius_m`
(default 300 m). That is where water collects and soil stays saturated. The local wetness feeds movement cost,
walking energy, the ricochet of roundshot and the burial of shells.

- Siborne 1848 p. 492 [V]: the ridge between the Lasne and the Smohain 'presented a comparatively dry and firm soil
  favourable for the further operations of the Prussian forces'.
- Houssaye 1900 (Waterloo 1815, Eng. tr.) bk III ch. IV.i [V]: the cuirassiers, 'passing through the miry and
  rain-drenched bottoms, in which they sometimes sank up to their knees, and impeded by the tall rye which swept
  their chests ... mounted at a slow trot the steep slopes'. Siborne p. 492 [V]: 'the deep and miry valley of the
  Lasne'.

**(b) Soft ground disorders a moving body.** The disorder rate of soft ground rises toward the library bog's (marsh,
0.02 a minute) as wetness x mud_sens rises, the same way its walking cost rises toward the bog's 1.8. Feet and
hooves sink to different depths, men stumble and lose the step, and the files open.

- Houssaye, above: the cuirassiers came up 'at a slow trot'.
- Monstrelet ch. CXLVI [V]: 'horses and riders were tumbling on the ground'.
- The bog's rate (0.02) is itself [U] (table A).

footing_k = 0 gives the old footing (bit-identical, checked on Agincourt and Waterloo).

**Invariant fix found on the way (unconditional).** With footing on, Zama seed 3 broke the fug_in invariant
(167 ticks): a routed body of hastati rallied while a body of fleeing Libyans was running through it, and stood
re-formed round them. The rally test (morale.rs `no_room`) already refused to re-form on ground a friend held, but
did not check for enemy fugitives inside the body. It now does (phys.rs `enemy_fugitives_in`, the fug_in test's
own boxes). On base seeds 5-20 at Zama and Cannae there were no fug_in counts before or after; the case is rare and
the change only delays such a rally.

## 3. Per battle

| battle | land cover now | change, sources | 16 seeds before -> after |
|---|---|---|---|
| Cowpens | base `open_woods` (new type) on the real (3DEP) ground; light woods on both flanks; marsh; stream; road | Base was grass (unsourced). 'The land was thickly covered with red oak and hickory, with little if any underbrush' (1781 accounts, collected by the NPS, Cowpens National Battlefield pages on its plants and battlefield restoration [S]); grazed by the cattle of the cow pens [S]. `open_woods`: men see and move under the canopy between the trunks. Trunk shadow n d = 100 trees/ha x 0.5 m = 0.05 per 10 m of sight line [U: density and diameter]; cover 0.9 [U]; foot 1.05, horse 1.2, wheels 1.5 [U]. | 32 seeds 68.4 -> 69.5 (Americans win 27/32 -> 25/32) |
| Pydna | sea (Thermaic Gulf), Kitros lagoon (shallows), the low shore round both (marsh, ground <= 0.5 m), a 30 m wadable band on the sea's edge; the light woods stay only on dry ground | On the real ground (783bbfd) about 15% of the map was sea or lagoon at <= 0.5 m with no water on it, and the light woods (y 0-900) lay partly on the water. Traced from the DEM's contours (sea = its 0 m surface, lagoon = -0.2 m and below, shore = 0.5 m and below), simplified to 15 m, painted over the woods. Livy 44.42 [S, via grading/pydna.md]: the beaten foot 'threw away their arms and fled to the shore', some into the water, seeking the fleet. The 168 BC shoreline is taken as the modern one, and whether the lagoon was a lagoon or an open bay then is not known [U]. | 87.5 -> 87.8 |

| Marathon | rocky hills (west), the Great Marsh with an open lagoon inside its fringe (new), the beach barrier, sea, stream | Lagoon added: the Great Marsh's mud was laid in 'a shallow lagoon behind a beach barrier' (Baeteman 1985) and that lagoon phase ended about 2400 cal BP, after 490 BC (Pavlopoulos et al. 2006, J. Coastal Research [S]; dating disputed by Jusseret & Baeteman 2011 [S]); Pausanias 1.32.7 [V]: 'a lake which for the most part is marshy. Into this ignorance of the roads made the foreigners fall in their flight'. Fringe width 100 m and wadable depth [U]. On main's 3 km map; the true-scale map is another agent's parked patch. | 84.4 -> 84.3 (noise); inv 0; audit seeds 1-4 unchanged except spread 13.8 -> 13.4 |
Still to land (stacked on footing_k: section 5): Waterloo, Hydaspes. Thermopylae's marsh and shore landed 2026-12-06 (section 5).

## 4. Still missing

- Per-feature vegetation height (a crop's or wood's own height in metres) and posture-aware sight: the target
  seen at the height of its men (1.7 m standing, about 1.2 m kneeling, 0.5 m lying; firegeo.rs), with low field
  cover (crops, reeds, scrub) counted in the cell a man stands in. Then the Waterloo rye (Houssaye: 'more than three
  feet high', bk II ch. V [V]; Siborne at Quatre Bras: 'remarkably tall rye concealed [the square] in a great
  measure ... until [the cavalry] came quite close', p. 167 [V]) would hide kneeling or lying men and skirmishers
  ('Skirmishers who lay concealed in the high corn', Siborne p. 222, Ligny [V]) but not a
  standing line.
- Trampling: the rye was beaten down where the armies lay and charged.
- Ditches and sunken lanes as cuts in the height grid. A 2 m ditch is narrower than a cell, so it needs sub-cell
  line features.
- **Mire depth (tried, not landed).** A ground type's depth of sinking when saturated, costed by Pandolf's depth
  relation for yielding ground (eta = 1.3 + 0.08 z; measured in snow at 15-35 cm, Pandolf et al. 1977 [S]), with
  plough at 48 cm: at Agincourt the French marched 'through the middle of the mud where they sank up to their knees'
  (Chronique du Religieux de Saint-Denys, quoted in Curry, Agincourt: Sources and Interpretations [S]) on 'lands that
  had been just sown with corn' (Monstrelet ch. CXLVI, Johnes tr. [V]); before Waterloo 'in the ploughed lands, the
  horses sank up to their knees' (Houssaye bk II ch. V [V]); knee height 0.285 of stature (Drillis & Contini 1966
  [S]). On the flat Agincourt map it raised the battle 86.0 -> 87.9 (16 seeds). On the real ground (48f4bab) it took
  the battle 84.4 -> 74.9 with the French winning 12 of 16: the English, standing and shifting on the same plough,
  sank as deep as the armoured French, and lost 45%. The depth a man sinks depends on his ground pressure (weight and
  load over the foot: Bekker's pressure-sinkage relation), and the knee-deep reports are of men-at-arms in 25-30 kg
  of harness. A sinkage that scales with each man's load is the missing input; until it exists the depth is not
  applied to anyone.

Checked against the sources and left unchanged:

- **Cynoscephalae, the mist.** Polybius 18.20.7 (Shuckburgh tr. p. 219 [V]): after a night of rain and thunder 'the
  whole atmosphere descended from the clouds to the earth about the time of the morning watch', too dark to see
  'even those who were quite close'; 18.22.2 [V]: Philip reinforces his covering force 'the mist at the same time
  beginning to lift', and the main battle follows. Livy 33.7.9 (via circ_cynoscephalae_report.md [V]): the fog had
  cleared before Philip decided on battle. The scenario starts at 08:30 with the main battle, so `fog: []` is right;
  the night's rain stays as ground_wet 0.5.
- **Hastings, the slope.** No primary account read here (William of Poitiers, Carmen, Wace, the Chronicle's 'grey
  apple-tree') puts scrub on the slope; the flanks' wet ground and woods (Bennett p. 40 [S], conduct 3.1) are on
  the map. The Malfosse (Orderic) lies on the flight route behind the English and its place is not known: not drawn.
- **Hedge, orchard and sunken-lane values.** No sourced figures were found for hedge height, orchard density or the
  Ohain lane's depth beyond Siborne's 'high and compact hedges' (p. 341 [V]); the library values stay [U].

## 5. Parked patches and their gates (December 2026)

The landing guard refuses any patch that adds a field to `Terrain` until loophole_k (8aefbf5, landed 2 Dec 22:46)
is three days old, because the two terrain.rs test helpers that build a `Terrain` literal must list the new
fields. These are parked in /tmp/claude-0/dpm/:

| patch | what | gate |
|---|---|---|
| lc_footing_k.patch | footing_k (section 2) + the rally fix | A/B 15 x 24 +3.1 (thr 16); inv 0; audit holes/face3/idle_off better, spread 18.0 -> 19.1 |
| lc_veg_k_on_footing.patch | veg_k: a feature's own cover height `h`; field cover (crops, reeds: a ground type's `field` flag) counted where men stand in it; a loose swarm seen at the height of its men (kneeling 1.2 m halted with firearms: Siborne p. 222 'Skirmishers who lay concealed in the high corn' [V]); field cover trodden down by passing men and horses (25 passes halve it: Cole 1995, J. Appl. Ecol. 32 [S]); crops sight attenuation 0.3 per 10 m [U] | A/B vs footing 15 x 24 +0.7 (Waterloo +0.5, Cowpens +0.1, rest unchanged); inv 0; Waterloo audit seeds 1-6 holes 3.34 -> 3.65, face3 13.29 -> 13.32 (mixed) |
| lc_waterloo_ground_on_footing.patch | Waterloo `map.ground`: the hollows (3 m below the 300 m mean) 1.25 x the field's wetness, the Lasne-Smohain plateau 0.5 x | 16 seeds 77.3 -> 77.0 (noise); inv 0 |
| lc_hydaspes_clay.patch | `clay` ground type (grassland wetting like plough, mud_sens 1.0) as Hydaspes' base: Arrian 5.15.2 'useless ... on account of the clayey ground', 5.15.4 'no clay' [V]; Curtius 8.14.4 [V] | with footing 16 seeds 75.6 -> 77.7; on main alone +0.1 and audit seeds 1-2 worse (spread 12-16 -> 22-24): held to go with footing |
| lc_thermopylae_marsh.patch | marsh between the road and the sea through the pass, 'to the east of the road there is nought but marshes and sea' (Hdt. 7.176, Godley's Loeb p. 493 [V]); a 30 m wadable shore on the sea's edge (7.223: 'thrust into the sea') | 32 seeds 79.35 -> 79.6; inv 0; audit seeds 1-2 mixed (idle_off 0.01/0.15 -> 0.23/0.30, holes s2 0.78 -> 0.15): held. **Landed** (2026-12-06) at the lattice default: 8 seeds 86.13 -> 87.99; inv 0 on 15 x 1-4; audit --cells seeds 1-2 holes 0.155 -> 0.04, spread 8.35 -> 7.15, face3 5.70 -> 5.75 |

The Phocians' watercourse ('they then turned the stream from the hot springs into the pass, that it might be a
watercourse', Hdt. 7.176, p. 495 [V]) was tried as a 50 m marsh band before the wall and left out: Herodotus gives
it as the Phocians' old work, beside a wall that 'time had by now laid ... in ruins', so there is no source that it
ran in 480 [U], and with it Leonidas' death time moved off its window (16 seeds 80.1 -> 78.3).

## 6. Sinkage by each man's load (open)

The knee-deep plough (section 4) needs a sinkage that differs between an archer (~80 kg with kit) and a man-at-arms
(~107 kg with 25-30 kg of harness). Findings so far:

- Bekker's pressure-sinkage law z = (p / (k_c/b + k_phi))^(1/n) with the published soil values (Wong, Theory of
  Ground Vehicles, table of Bekker parameters: clayey soil at 38% moisture n 0.5, k_c 13.2, k_phi 692; heavy clay
  at 40% n 0.11 [S]) gives millimetres for a foot at 30-40 kPa: those values are for vehicle-bearing soils, not
  puddled mud.
- Undrained bearing (q = N_c s_u, N_c ~ 6 for a footing at the surface, Skempton 1951 [S]) makes the depth follow
  the pressure through the soft layer's strength profile; no measured s_u profile for a saturated, freshly sown
  medieval plough layer was found.
- With either law the depth ratio between the two men is only 0.6-0.8, and both still sink deep. On Agincourt's
  real ground the English lost because they moved and fought in the same mire (fight effort reads the ground's
  eta: physio.rs). What separates the two armies in the chronicles is traffic: the French crossed ground churned
  by their own horse and leading ranks; the English stood on ground they had not trodden. A clay's strength falls
  by its sensitivity (2-4 for ordinary clays, Skempton & Northey 1952 [S]) as it is remoulded, and veg_k's
  per-cell passes counter already records the traffic. The proposed mechanism is depth from the man's ground
  pressure against s_u(passes) = s_u0 x (1/S_t + (1 - 1/S_t) exp(-passes/P)), with s_u0 and P still unsourced.
  Not implemented.


## 7. Real outlines from period maps (December 2026)

The maps drew most woods, villages and enclosures as rectangles or four-point quadrilaterals placed by eye. Their
outlines now come from period or near-period surveys, read in the scenario's own map frame:

1. **Georeference.** `scripts/terrain/map_frame.py <battle>` is the DEM's frame both ways (map <-> lon/lat): the
   rigid fit or anchor-and-bearing of `sites/<battle>.json`, plus the thin-plate residual warp where the site has one
   (Waterloo), exactly as make_dem.py builds the ground. `outlines FILE` turns lon/lat outlines into `poly` features.
   Any battle with a site entry can use it.
2. **Period maps in the frame.** `scripts/terrain/period_map.py render` resamples a georeferenced historical map
   into the map frame: an ArcGIS service (Wallonia's Ferraris 1777 and Vandermaelen 1846-54), a WMS layer (IGN's
   Etat-major 1:40,000, 1820-66, and Cassini) or a scan with a WGS84 world file (archive.org's Digital Map Project).
3. **Tracing.** `period_map.py woods` masks an engraved plan's tree stamps (dark, brown-grey, textured, at density;
   saturated troop blocks excluded); `trace` takes the mask components under seed points chosen by eye on the plan,
   closes them 15 m and simplifies the ring to 6 m, and writes lon/lat. Villages are digitised by hand round the
   houses (about 15 m out for yards and gardens [U]). The outlines and their sources are kept in
   `scripts/terrain/outlines/<battle>.json` (the trace seeds in `<battle>_trace.json`).
4. **Applying.** `scripts/terrain/apply_outlines.py` replaces, deletes or inserts features, keeping each replaced
   feature's ground kind and other keys (the outline's source goes in `outline_note`) and every other feature's text.
   Woods go before roads and farms, because a later feature paints over an earlier one.

ESA WorldCover 2021 and OpenStreetMap are modern: they are used only to check a place, never for an outline. Which
features existed in the battle's year is decided from the sources; a feature with no period source is not drawn.

### 7.1 Waterloo

Source: W. B. Craan, *Plan du champ de bataille de Waterloo dit de la Belle Alliance* (Brussels 1816), surveyed
after the battle by the verifier of the South Brabant land survey; archive.org `planduchampdebat00craa`, 16,253 x
13,145 px at 600 dpi with a WGS84 world file [V: the plan read, south at the top]. Plan-to-ground error, measured on
the overlay at the surveyed landmarks: Hougoumont ~20 m, Plancenoit church 22 m, Papelotte ~95 m [V]. Cross-checks:
Ferraris' Carte de cabinet (1777) and Vandermaelen (1846-54), both SPW WMS [V]. Between 1777 and 1850 most of the
woods east and south of the field were cleared, so neither bracket is used for an outline; Craan's is the year's.

| feature | was | now | tag |
|---|---|---|---|
| Hougoumont wood (light_woods) | 260 x 320 m rectangle | Craan's wood south of the garden/orchard hedge (y 2755 kept), 10.6 ha; Siborne p. 341 gives 280 x 350 yd (8.2 ha). The wood with its star of rides is on Ferraris too. | [V] |
| Bois de Paris (forest) | quadrilateral at x 6300-6800, y 3650-4250 | Craan's 'Bois de Paris', 92 ha, x 7400-8400, y 2500-4000. The old place is Craan's 'Landes' (heath): not drawn, there is no heath ground type [U]. Ferraris has the same wood, larger, as 'B. de Clocq'. | [V] |
| Plancenoit (town) | 300 x 240 m rectangle | round Craan's houses, about 15 m out | [V] outline, [U] margin |
| Plancenoit churchyard (wall) | 70 x 50 m rectangle 75 m east of the church | Craan's oval churchyard, ~70 x 50 m, 22 m from the surveyed landmark | [V] |
| Smohain (town) | 110 x 80 m rectangle, 120 m south of the houses | round Craan's 'Smohain H.' houses | [V] outline, [U] margin |
| ten woods (forest) | absent | Craan's woods inside the plan's sheet: Bois du Ranson (named), the wood south of Smohain by Frischermont (the chateau's walled garden and the hamlet's houses, which the stamp mask also caught, cut out by hand), south of the Smohain brook, west and south-west of Ohain (three), north of and on the Lasne east of Plancenoit, south-west of Rossomme, west of the Ranson. Density not on the plan: forest [U]. | [V] |
| crops rectangle (1500-6500, 2150-3350) | crops over a crops base | removed: it painted the base's own type (no effect on any cell) | - |

Kept as they are: the farm compounds (Hougoumont's walls, hedges and orchards to Siborne's plan, La Haye Sainte,
Papelotte, La Haye), which are rectangular yards and were placed from Siborne. Not drawn: woods Craan cuts at the
sheet's edge or title (south-west of Braine-l'Alleud, south of Plancenoit), the Landes, Frischermont chateau and its
walled garden (a new strongpoint, for the Waterloo owner), the meadows of the Smohain valley.

Results: section 7.6.

### 7.2 Agincourt (not changed)

Read in the frame (sites/agincourt.json: the traditional site, map north = true north): the Etat-major 1:40,000
(IGN WMS GEOGRAPHICALGRIDSYSTEMS.ETATMAJOR40, surveyed in the 1830s) [V], the Cassini sheet (18th c., IGN WMS) [V]
and WorldCover 2021 (modern check). The Etat-major shows no wood on the Azincourt side and one strip of wood
(olive) north-west of Tramecourt (x ~1250-1450, y ~320-1000); the rest of the wooded ground round both villages is
hedged closes planted with trees (blue-green with tree dots and hedge borders), from x ~700 (Azincourt) and x ~1150
(Tramecourt), which would leave 450-600 m of open field at y 1200-1500 against Sumption's 750 yd (690 m) between the
woods, which the scenario and its grading use. Cassini is schematic (two wood symbols). No survey of the woods of 1415
was found: the chronicles name the woods but give no outline, and the closes of the 1830s are not the woods of 1415.
The schematic woods stay. Open: the battlefield surveys (Sutherland 2005, the Azincourt 1415 centre) were not
read here.

### 7.3 Hastings (not changed)

The scenario has no georeference (sites.json `hastings` is an empty stub; no map.dem), so no outline can be placed.
Open: a site file (Battle Abbey's high altar, the traditional place of Harold's standard, as anchor) first; then the
Ordnance Survey's first 6-inch sheets (1870s) as the near-period survey, with the marsh and woods judged against
the sources in conduct/hastings.md.

### 7.4 Cowpens (not changed)

No period survey of the field's woods was found. The flank `light_woods`, the marsh circle and the stream are
unsourced in shape and place [U] (the base `open_woods` is the sourced cover, section 3). Open: Babits (1998) maps
the ravines and wet ground on the flanks; with it, the drainage heads of the 3DEP ground could place them.

### 7.5 Austerlitz (not changed)

The 23 villages are rectangles at the surveyed village centres (sites/austerlitz.json). The near-period surveys
that would give their outlines, the Franciscan stable cadastre (Moravia 1824-1836) and the Second Military Survey
(1836-1852), were not reachable from here (CUZK's archive WMS and mapire/Arcanum refused or need an account); the
period battle plans found (David Rumsey: Alison's atlas 1848, a German atlas 'Schlacht bei Austerlitz') draw
villages as symbols. Not changed; the ponds are already traced polygons.

### 7.6 Waterloo gate

Measured on main 4cc964f (los_own_k on), fastrel binary, seeds 1-16: fidelity 81.75 -> 81.13, Allies 16/16 both
(single-battle noise at 16 seeds is of order 1 point; the same comparison with the old sight rule, 81.79 -> 80.72).
inv 0 on seeds 1-4. Realism audit seeds 1-4 (base sd in brackets):

| metric | base | outlines | diff (base sd) |
|---|---|---|---|
| face3_pct | 27.62 | 29.25 | +1.62 (4.05) |
| face2_pct | 34.57 | 37.25 | +2.68 (4.72) |
| idle_off | 0.24 | 0.19 | -0.04 (0.08) |
| holes | 3.19 | 2.96 | -0.23 (0.21) |
| spread | 10.77 | 11.22 | +0.45 (1.16) |
| drift | 0.16 | 0.19 | +0.03 (0.03) |

All within the seed spread.

Drops traced (counterfactual evals, seeds 1-16, same binary):

- **k_bulow_lobau 0.99 -> 0.61** (first contact 16:34 -> 16:00 in every seed). Bulow's 15th Brigade, cavalry and guns
  arrive at 16:00 at x 6750-7080 (entry_note: 'the east edge of the Wood of Paris', placed on the old quadrilateral).
  On Craan's map that ground is open Landes west of the Bois de Paris, with the Bois du Ranson round some arrival
  points, and Domon's and Subervie's screens stand 500-800 m west at x 6250: the guns open on them at once. On the old
  sight rule, restoring the old quadrilateral alone (16:00) or removing the woods under the arrival points alone
  (16:00) did not bring it back; both together did (16:34, 0.99), because a gun standing in any forest saw through
  every other forest (fixed in 4cc964f, los_own_report.md). With the sight rule fixed the drop is the same (16:00):
  it is the arrival points, which stand on open heath in sight of the French screen. They are re-placed on Craan's
  road through the real wood in the next landing (section 7.7).
- **dp_zieten_left 0.45 -> 0.20** (Zieten's corps at 19:45 at x 6334 -> 6806). Without the two Craan woods on its
  path from x 8950 (south-west of Ohain, south of the Smohain brook) 0.34: about half. The rest is Vivian's hussars:
  in the trace (section 7.7, seed 1) the head of Steinmetz's column halts at x 6717 behind the 1st KGL Hussars, who
  stand on the Allied left all evening; Siborne (p. 508-509 [V]) has Vivian's brigade leave for the centre when his
  patrols report the Prussians on the Ohain road. Not in the scenario (Waterloo owner).
- The rest are within two standard errors (derlon_repulsed 0.91 -> 0.78; guard_repulsed 0.89 -> 0.77;
  dp_donzelot_ridge 0.64 -> 0.81 and dp_marcognet_ridge 0.75 -> 0.90 the other way).

### 7.7 Waterloo: the Prussian arrivals on Craan's roads

Craan's plan also has the roads and the Prussian columns. Two roads were added to `map.features` (lines in
outlines/waterloo.json `lines`, read in the frame on the warped plan, about +-20 m):

- the road from Lasne and St Lambert through the Bois de Paris to its north-west exit and the crossroads by the Bois
  du Ranson, on which Craan draws the IV Corps in column: 'Arrivee du 4me Corps Pruss. a 4 heures venant de St
  Lambert' [V]. Siborne p. 492 [V]: 'As the troops reached the Wood of Paris, they were disposed, with a considerable
  front, and in a close compact order, on each side of the road leading from Lasne towards Planchenoit. The Artillery
  kept the road itself; and the Cavalry was drawn up in rear of the Wood'; p. 493: 'the Fifteenth and Sixteenth
  Brigades debouched from the Wood of Paris; the former on the right, the latter on the left'.
- the 'Chemin de Wavre par Ohain' from Ohain along the north edge of the Bois d'Ohain to Craan's 'Arrivee du 1er
  Corps Pruss. a 8 hs du soir' crossroads and south-west to the ridge on the Allied left [V]. Siborne p. 312 [V]:
  Zieten 'was to commence its march by Fromont and Ohain to join the Left Wing of Wellington's Army near La Haye';
  p. 508 [V]: Vivian's patrols found the Prussians 'advancing in force along the road from Ohain'. This is the road
  the Ohain-Smohain item in BATTLE_TODO meant: Craan's lane down the Smohain brook from Ohain has no source for Zieten.

Re-placed (each group's `entry_note_craan`; the old `entry_note` is kept, superseded):

- the 15th Brigade 55 m north of the road, the 16th 55 m south, heads 40 m inside the wood's west edge, 75 m apart
  [U: spacing]; the guns on the road behind them; the cavalry across the road 150-250 m east of the wood [U];
- Zieten's 1st and 2nd Brigades and cavalry in column on the road through Ohain (were x 8650-9025, y 1800-2400, a
  design place [U]). Arrival times unchanged.

Gate on main e4017b6 (los_own_k on), seeds 1-16: 81.13 -> 81.67, Allies 16/16; inv 0 seeds 1-4; audit seeds 1-4:
face3_pct 29.25 -> 26.40, face2_pct 37.25 -> 33.90 (better, about 1 sd), idle_off 0.19 -> 0.24 (sd 0.03), blob one
body in one seed (seed 3, the Silesian Hussars reduced to a 2 m-wide remnant), relief 0.12 -> 0.30 (friend bodies
passing each other's lines on the road, counted apart from overlap as `inv` does).

Phases (history: Siborne 5th ed. 1900; sim: closeness at 16 seeds, outlines -> this landing):

| phase | history | sim before | sim after |
|---|---|---|---|
| P7a 16:00 | 15th, 16th, guns, cavalry in the Bois de Paris astride the road (p. 492; Craan) | on the open Landes 1.1 km west of the wood | in the wood, on the road |
| P7b 16:30 | debouch; Blucher's cannonade on Domon 'at a considerable distance', Domon's chasseurs charge (pp. 493-494) | first contact 16:00, at arrival (k_bulow_lobau 0.61) | 16:52 (0.72) |
| P8 ~17:30 | Prussian line from the Frischermont heights to the Lasne ravine; the 13th and 14th come up (pp. 495-496) | prussians_arrive 16:37 (1.00) | 17:20 (0.88) |
| P9 ~18:00 | 16th and 14th on Plancenoit (p. 499: 'about six o'clock') | dp_bulow_plancenoit 0.87, k_plancenoit 0.67 | 0.74, 0.57 |
| P10 19:00-19:45 | Zieten on the Ohain road, Vivian leaves the left for the centre (pp. 508-509); the advanced guard on 'the Height above Smohain' (p. 538) | dp_zieten_left 0.20 | 0.13 |

First divergence now: P7b, 22 min late (the brigades leave the wood at forest pace, 16:40-16:50, and meet Domon's
screen 1.5 km west).

Counterfactuals (seeds 1-16; the first set on the old sight rule, same binary within each set):

- Zieten's place and road alone (v2 80.72 -> 81.17): dp_zieten_left 0.21 -> 0.12. The column from Ohain halts at
  x 6717 (seed 1, 19:10) behind the 1st KGL Hussars of Vivian's brigade, who stand on the left all evening; the
  brigades behind it close up and halt (march_hold_k). With Vivian and Vandeleur given Siborne's move to the centre at
  19:00 (counterfactual only, not landed: no source gives the clock time, and the trigger is Vivian's sight of the
  Prussians): dp_zieten_left 0.13 -> 0.28 (16 seeds; the score 81.67 -> 81.11, the other moves under two se). So the
  remaining Zieten drop is the missing Vivian movement, a Waterloo-owner item.
- The 15th/16th re-placement alone moves k_bulow_lobau 16:00 -> 16:52 and is the cause of the P8-P9 delay listed
  above (cfc -> outlines+Zieten: 81.06 vs 81.17).
- **Parked:** the 13th and 14th Brigades and Pirch's corps on the same road ('Pirch's Corps was following along the
  same line', p. 492) with their design arrival times (16:45, 17:15, 17:45-18:15 [U], made for the old place 1.1 km
  west): 81.06 -> 77.97 (dp_bulow_plancenoit 0.74 -> 0.22, k_plancenoit 0.58 -> 0.26, plancenoit_pruss 0.97 -> 0.72,
  fr_breaks 1.00 -> 0.81). Siborne gives no clock time for their arrival at the wood ('expected to join in a short
  time'; they 'came up' after Lobau's cannonade, p. 496), so the place is sourced and the times are not: the pair is
  not landed until a source times them (Lettow-Vorbeck 1904, the Prussian General Staff account, Hofschroer 1999 not
  read). The checkpoint dp_bulow_plancenoit also measures the corps' mean, which includes brigades still on the march.
  Patch: /tmp/claude-0/dpm/wl_bulow_followers_road.patch.
- Heath for the Landes: not added. No source gives a footing or sight effect for Craan's 'Landes'; Siborne p. 492
  has the whole Lasne-Smohain plateau 'comparatively dry and firm'.
