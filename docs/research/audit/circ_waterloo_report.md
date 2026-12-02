# Waterloo: battle circumstances as sourced inputs (cw_, 2026-12-02)

Base: origin/main eba7846. Before: battle fidelity 75.5 at 16 seeds, Allied wins 16 of 16. Data only (scenarios/waterloo.json); no engine change.

Sources read in this session ([V]):
- Wellington's despatch to Bathurst, 19 June 1815 (clausewitzstudies.org/readings/1815/two.htm).
- W. Siborne, *The Waterloo Campaign, 1815* (1848; archive.org `waterloocampaign00sibouoft`).
- H. Houssaye, *1815 Waterloo* (tr. Willis 1900; archive.org `1815waterloo00hous`). Houssaye is a secondary
  work, written from the French archives and memoirs. Quotes from it are [V] as read, but the authority behind
  them is [S].
- Project Gutenberg was down for maintenance, so Cotton's *A Voice from Waterloo* was not read.

## Circumstances found

| # | Circumstance | Source | Was it encoded? | Now |
|---|---|---|---|---|
| 1 | Night of 17-18 June: heavy rain, the ground sodden, the start delayed | Siborne ch. IX: "It rained incessantly during the night of the 17th, occasionally in torrents" [V]. Houssaye bk II ch. V.iv [V] | Yes: `ground_wet` 0.8, start 11:00. Mud already cuts roundshot ricochet (`ricochet_wet_k`), buries shells, and slows horses and wheels through terrain `mud_sens` | unchanged |
| 2 | The French bivouac: no shelter, fires that would not burn, the bread gone, hungry, the Guard lost in the fields | Houssaye bk II ch. V.iv pp. 142-143 [V]: "broken with fatigue, streaming with water"; "Of the four days' bread ... all was consumed. The men suffered greatly from hunger"; a night "under the rain, without bread and without fire". Siborne ch. IX [V]: "fitful slumber ... chill and comfortless bivouac" | Partly: rest 0.4-0.5, [K] (conduct doc proposed 0.3) | **rest 0.3 for every French corps**, the Grand Battery included. This is the scale's hungry, sleepless-night anchor, the value used at Agincourt, Cowpens and Zama |
| 3 | The Allied bivouac: the infantry in position before the storm, straw beds of bent rye, fires, "the service of food being well assured"; only Uxbridge's cavalry suffered | Houssaye bk II ch. V.iv p. 143 [V]; Siborne ch. IX [V] (the same rain for both armies) | rest 0.5 (design) | 0.5 kept, now derived: fed but not slept, one of the scale's two halves |
| 4 | Tall rye over the field, "more than three feet high"; it swept the horses' chests and hid squares from cavalry until close | Houssaye bk III ch. II.i p. 160 [V]: "The summits of the plateaux, the hillsides, and the valleys, were everywhere covered with tall rye". Houssaye bk III ch. IV.i [V]: the cuirassiers "impeded by the tall rye which swept their chests ... mounted at a slow trot". Siborne ch. V [V] has the same rye hiding the squares at Quatre Bras two days earlier | **No**: base and valley were `grass` | **base and valley `crops`**. The library type sets block_h 1.5 m, attenuates sight below it, foot 1.2, horse 1.15, mud_sens 0.8 (wet rye ground). Departure: the engine has no trampling, so the crop stands all day |
| 5 | Bülow's march: from daybreak at Dion-le-Mont through Wavre (where a fire broke out) and the miry St Lambert defile, the guns "sinking axle deep", the "exhausted soldiers ... already worn down by fatigue" | Siborne ch. IX, ch. XIII pp. 491-492 [V] | Yes: rest 0.25, giving starting fatigue 0.26 | kept, note added |
| 6 | Where and when the Prussians came onto the field. The 15th and 16th Brigades, the reserve cavalry and the guns reached the Wood of Paris "by four o'clock". They stood on each side of the Lasne-Plancenoit road and debouched "at half past four". The 13th, 14th and Pirch's brigades followed "along the same line" | Siborne ch. XIII pp. 492-493 [V] | **No**: entry was at the map edge (x 8950), 1.9 km east of the wood, at an unsourced timetable (15:50-16:20). That march had been timed over grass | **entry at the wood's east edge** (same depth, all units shifted 1,900 m west). The 15th and 16th Brigades, cavalry and guns arrive at 16:00 and are ordered forward at 16:30. The 13th, 14th and Pirch's brigades keep their times |
| 7 | La Haye Sainte's KGL garrison ran out of ammunition | Wellington's despatch [V]: "had expended all its ammunition" | Yes: `ammo` 0.2 | unchanged |
| 8 | Allied mix: Hanoverian landwehr, Dutch-Belgian militia, Brunswickers, KGL veterans | Wellington's despatch [V] praises the "battalion of Hanoverians" with the 28th, 42nd, 79th and 92nd | Yes: landwehr experience 0.3-0.35, militia 0.15, KGL quality 0.8 / experience 0.7 | unchanged (no new value derivable) |
| 9 | Ney's cavalry charged without infantry support | Houssaye bk III ch. IV [V] | This is a command decision, already scripted as orders. It is not an input | unchanged |

Rye and the Prussian entry go together. With the rye alone, 16 seeds gave 73.3, French wins 2 of 16, and
`prussians_arrive` dropped from 0.96 to 0.13 (Bülow in contact at 18:40). The cause was the unsourced
map-edge entry: it made Bülow cross 2 km of wet rye that, historically, he had already crossed by 16:00.
Siborne also says that plateau between the Lasne and the Smohain was "comparatively dry and firm" (p. 492).
The engine's one field-wide wetness cannot say that.

## Results (Waterloo, `battlesim eval`, 16 seeds)

| | fidelity | winners | Fr loss p50 | Al loss p50 | prussians_arrive | dp_bulow_plancenoit | plancenoit_pruss | dp_donzelot_ridge | k_derlon_ridge | guard_repulsed |
|---|---|---|---|---|---|---|---|---|---|---|
| before | 75.5 | al 16 | 39.9% | 20.4% | 0.96 (16:45) | 0.37 | 0.72 | 0.13 | 0.63 | 0.94 |
| rest + rye only | 73.3 | al 14, fr 2 | 38.7% | 20.2% | 0.13 (18:40) | | 0.50 | 0.68 | 0.78 | 0.80 |
| **landed (rest + rye + entry)** | **76.2** | al 16 | 37.6% | 19.8% | 0.26 (17:51) | 0.92 | 0.91 | 0.68 | 0.78 | 0.93 |
| after rebase on 9e98861 (breach_once_k, wall_walk_k): before | 74.4 | al 15, fr 1 | 38.3% | 20.8% | 0.83 | 0.37 | 0.66 | | | |
| after rebase: landed | **75.9** | al 15, fr 1 | 38.3% | 20.4% | 0.26 | 0.92 | 0.88 | | | |

At 8 seeds, the French rest change alone gave 75.4 -> 75.3 (noise).

Aspects, before -> after:

| aspect | before | after |
|---|---|---|
| contact | 57.4 | 56.4 |
| disposition | 46.8 | 51.8 |
| event | 94.8 | 89.8 |
| objective | 86.1 | 89.5 |
| losses | 90.9 | 90.2 |
| physical | 91.3 | 91.5 |

- **Gains.** d'Erlon's columns arrive on the ridge in the sourced place: Donzelot's column 0.13 -> 0.68. Bülow
  is out of the Wood of Paris toward Plancenoit (0.37 -> 0.92). Plancenoit is Prussian by 20:30 (0.72 -> 0.91).
- **Losses.** Bülow's first contact is now 17:51, after the 16:15-17:15 window (0.96 -> 0.26). His 16:30
  advance over wet rye is slow. Siborne says that ground was dry, but the engine has one wetness for the whole
  field (see below). Union Brigade and Ney's cavalry timings are within noise.
- **Unchanged.** Hougoumont still falls (0.50).

## Gate (data only)

- `battlesim inv` on Waterloo seeds 1-4: 0 on every count (before and after the rebase).
- Realism audit (snapshots every 300 s), Waterloo seeds 1-4, mean before -> after:

  | metric | before | after |
  |---|---|---|
  | drift_idle | 0 | 0 |
  | holes | 4.09 | 4.03 |
  | idle_off | 0.83 | 0.64 |
  | face3 | 6.82 | 8.14 |
  | shape | 5.0 | 5.6 |

  The eval's own phys_facing moved the other way (19.1% -> 17.8%), so face3 is reported, not judged.
- No other battle reads waterloo.json.

## Still missing

- **Ground wetness by place.** Siborne p. 492: the Lasne-Smohain plateau was "comparatively dry and firm"; the
  valley bottoms were "miry and rain-drenched", where horses "sometimes sank up to their knees" (Houssaye).
  `ground_wet` is one number for the whole field. A per-zone wetness (or wetness that follows the terrain
  heightmap: hollows hold water) would let Bülow cross dry ground and the cuirassiers wade the bottoms. That
  would be an engine change, not attempted here.
- **Trampled crop.** The rye was beaten flat where the armies lay and fought. Houssaye has the English bending
  it for beds, and by afternoon the charges had trampled the slopes. A general mechanism would lower a crop
  cell's block_h and cost by the men and horses who have crossed it. Not attempted.
- **Hougoumont still falls** in the median run. Its reinforcement through the day (the rest of the 2nd Coldstream
  and 2/3rd Guards) is a command matter, not an input.
- **The Prussian entry timetable** for the 13th and 14th Brigades and Pirch's II Corps keeps its design times;
  Siborne gives only "in a short time". Zieten's I Corps (Ohain road) is unchanged.

## Phase-by-phase pass (cw_, second landing)

Each sim value is the checkpoint's closeness at 16 seeds. Base is main 746cd04 after the first landing (75.9, al 15
fr 1). "After" adds Hougoumont's perimeter (76.0, al 16).

| P | Time | History | Sim before | Sim after | Status |
|---|---|---|---|---|---|
| P1 | 11:30 | Reille's attack on Hougoumont opens; the wood is lost (Siborne ch. X pp. 377-378 [V]) | attack 1.00, wood 0.98 | 1.00, 0.98 | matches |
| P2 | 11:30-20:00 | Hougoumont held all day. The garden's "high brick wall" on the south and east is loopholed with firing platforms; the outer gates are "closed up" except the farm-yard gate facing the British line, which the French force once and Macdonell shuts; the flanks are fed from Byng's brigade, Hepburn's 2/3rd Guards at 14:00 (Siborne pp. 341-343, 380-383, 434-435 [V]) | **first divergence**: the French walk into the compound through its passable 1.3 m "wall" cells; fight 0.31; held 0.50 (French at 20:00 in every seed) | **high_wall** (impassable, loopholed: the library building's cover) on the south, east and west faces and on the buildings' north face except a 30 m gate; the garden's north hedge. Fight 0.55. Seed 1: the zone holds to 16:36 (it fell in the early afternoon before) | **partly**. The French still get in through the garden's north hedge from the north-east, round the Great Orchard. Historically Saltoun's light companies, two 3rd Guards companies and Hepburn's battalion held that hollow way and orchard; the sim's garrison holds its places inside instead (Saltoun's 1st Guards companies are placed in the buildings, not the Great Orchard; the map's orchard is south of the compound, not east as Siborne has it). Next input: the garrison's places and the Great Orchard's geometry |
| P3 | 13:30-14:00 | d'Erlon's columns cross the valley and reach Picton's hedge | ridge 0.77, Donzelot 0.68, Marcognet 0.31, Quiot at La Haye Sainte 0.28 | 0.77, 0.66, 0.32, 0.31 | Donzelot matches. Marcognet faces 290 deg, not north (an echelon geometry issue) |
| P4 | 14:00-14:15 | Picton killed; the Union and Household Brigades charge | heavies 0.26 (14:54); Picton 0.20 (15:23-15:35) | 0.21, 0.20 | **diverges**: the charge waits on the `engaged kempt/pack` trigger, which comes about 40 min late |
| P5 | 14:15-15:00 | Milhaud's and Jacquinot's counter-charge | 0.62 | 0.75 | matches. But Delort's division is broken by 15:00 and does not rally (P6) |
| P6 | 15:45-17:00 | Ney's cavalry among the squares between Hougoumont and La Haye Sainte. The divisions "in position" in the low ground cross the Brussels road "close by La Belle Alliance" and are formed "in the valley, to the left of the route of Brussels" (Houssaye bk III ch. IV.i pp. 188-189 [V]) | first contact 0.60; Milhaud's position 0.06 (at 4363,2490, east of the road); squares hold 0.53 | 0.46, 0.06, 0.66 | **diverges**. Milhaud's two divisions are spent in the P5 counter-charge (seed 1: Delort broken at 15:00 and still fleeing at 17:00). The 15:40 order sends them diagonally past La Haye Sainte, not by La Belle Alliance and the valley west of the road. Needs both the rally of beaten horse (the pursuit and rally owner's mechanism) and the sourced route |
| P7 | 16:30 | Bülow debouches from the Wood of Paris; Domon's chasseurs charge the Prussian column and are driven back by the Silesian hussars; batteries engage (Siborne ch. XIII p. 494 [V]); Smohain at 17:30 (p. 495) | contact 0.26 (17:51) | 0.31 (18:04) | **diverges**. The Prussians fire from 17:00 but neither horse charges. The cavalry's decision to charge is another agent's area. The wet rye on Siborne's dry plateau is the per-place wetness item |
| P8 | 18:00-18:30 | La Haye Sainte falls when the KGL's ammunition is gone | 1.00 | 0.94 | matches |
| P9 | 18:00-19:30 | The Young Guard holds Plancenoit, which changes hands five times | engaged 0.07; Prussian at 20:30 0.88 | 0.07, 0.97 | **diverges**. The Young Guard's window contact never comes in the median run |
| P10 | 19:30-20:30 | The Middle Guard's attack is repulsed and the army breaks | 0.95, 0.86, 0.95 | 0.95, 0.87, 1.00 | matches |

### Landed in this pass

- The library terrain `high_wall` (common.json). Only Waterloo uses it.
- Hougoumont's perimeter lines (Siborne ch. IX pp. 340-343 [V]).
- 16 seeds 75.9 -> 76.0 (noise); al 15 -> 16; k_hougoumont_day 0.31 -> 0.55.
- `inv` on Waterloo seeds 1-4: 0 on every count.

### Still open (in phase order)

| P | What | Owner or blocker |
|---|---|---|
| P2 | The garrison's places: Saltoun in the Great Orchard and the hollow way; the orchard east of the garden | input, next |
| P4 | The heavies' trigger timing | input |
| P6 | The beaten horse does not rally | pursuit and rally mechanism (another agent) |
| P6 | Milhaud's route by La Belle Alliance (Houssaye pp. 188-189) | input, after the rally |
| P7 | The cavalry charge decision | cavalry decision (another agent) |
| P7 | Per-place wetness | engine-wide item |
| P9 | The Young Guard and Plancenoit contact | input, not yet traced |

## Third landing: Hougoumont to Siborne's plan, the walls held by the footprint, the heavies' sourced trigger

### Map and garrison (data)

Hougoumont is redrawn to Siborne's plan (ch. IX pp. 340-342 [V]).

**Ground**
- Buildings: the west 100 m of the compound.
- Garden: east of the buildings, 160 x 150 m. A high brick wall on the south and east, a hedge on the north.
- Buildings' north face: now closed. The farm-yard gate was forced once and shut again, and the intruders "fell a
  sacrifice" (pp. 380-381). A cart gate a few metres wide admits no formed body, and the map's cell is 10 m.
- Great Orchard: east of the garden, 200 x 200 m ("considerably wider and longer"), inside hedges.
- Small orchard: along the garden's north side.
- Hollow way: north of the orchards (pp. 382, 435).
- Wood: south of the garden, 260 x 320 m (280 x 350 yd).
- Before: the wood lay south-west, the only orchard was south of the farm, and the building filled the whole
  compound.

**Garrison** (p. 342: "the Light Companies of the Second Brigade, under ... Macdonell, should occupy the Buildings
and the Gardens: and those of the First Brigade, under ... Saltoun, should hold the Great Orchard and the Wood; in
which latter the Hanoverians and Nassauers were principally stationed")
- Macdonell's two bodies: in the buildings.
- Saltoun's two: in the Great Orchard.
- One Nassau battalion: in the garden.
- The other Nassau battalion, the Lüneburg landwehr and the Hanoverian jägers: in the wood.

### Engine: `edge_ground_k` (adopted)

**Root cause.** `ground_len` tested only a body's centre against impassable ground.
- A 30-40 m column could stand half inside the garden wall.
- It counted inside the farm zone and walked its centre through gaps narrower than its frontage.
- With the north gate closed, the French were still being counted in the zone at 13:14 in seed 1. Their centres
  were 5-15 m inside the wall line.

**Fix.** For a formed body, the four corners and four edge midpoints may not step onto a wall: masonry, impassable
and closed to horse. Points already on such ground are free to move out. Water and cliff edges keep the centre test.

**Why it is limited to masonry.**
- The first version applied the footprint rule to all ground at cost 99 or more.
- Pod A/B at 4 seeds: -15.3 (Thermopylae -13.3 against its cliff and sea, Cannae -3.8 against the Aufidus).
- So the rule is limited to walls. Only Waterloo has such ground, so the suite cannot change elsewhere.

### The heavies (P4)

- **Old trigger:** Kempt's or Pack's brigade engaged, a proxy.
- **New trigger:** Uxbridge's single decision "on perceiving ... the approach of the Infantry Columns", with Ponsonby
  timing it as the leading brigades "crowned the crest ... crossing the Wavre road and the straggling hedge"
  (Siborne ch. X pp. 406-412 [V]).
- **Encoding:** d'Erlon's foot within 250 m of the Union Brigade, which is the scenario's own distance from the
  Union's line to the hedge. One condition serves both brigades.
- **Result in seed 1:** both brigades get the order at 13:42-13:44. Historically the charge went in at about 14:00.

The Union still does not reach the columns in most seeds. It is held behind Kempt's and Pack's lines: the cavalry
cannot pass through the infantry's intervals. That is the passage-of-lines mechanism (BATTLE_TODO engine-wide),
not the trigger.

### Results

16 seeds on main 863e298, which includes screen_k, router_pass_k and breach_coh_k landed by others:

| | fidelity | winners | hougoumont_held | k_hougoumont_day | k_heavies | k_cav_squares | picton_killed | prussians_arrive |
|---|---|---|---|---|---|---|---|---|
| main | 76.5 | al 16 | 0.53 (1 of 16) | 0.54 | 0.31 | 0.47 | 0.22 | 0.40 |
| this landing | 75.9 | al 16 | 0.50 (0 of 16) | 0.24 | 0.38 | 0.58 | 0.19 | 0.40 |

Before the rebase, on main 7c2d258, the same change gave 76.0 -> 76.9 at 16 seeds and Hougoumont held in 3 of 8 at
8 seeds. After the rebase it is within noise (-0.6; threshold 20 for a single battle's share).

It is adopted as sourced geometry and placement, not for the score. The garrison now fights in the wood and the
orchard as Siborne has it. That is why `k_hougoumont_day` (Reille engaged with the garrison through the afternoon)
falls: the wood's Nassauers and Hanoverians are beaten early, as historically. Historically, though, the wood was
re-fed from the ridge all day.

- inv on Waterloo seeds 1-4: 0 on every count.

### Hougoumont: what still fails

The French reach the north side of the compound round the Great Orchard and the small orchard. They then outnumber
the garrison inside the zone. Historically the hollow way and the north were held by detachments from Byng's
brigade, sent repeatedly. Woodford's four Coldstream companies, Hepburn's 2/3rd Guards at 14:00 and the Brunswickers
fed the post (Siborne pp. 380-383, 434-435). The sim's Byng goes in once.

**Reinforcements (data, this landing).** Byng's brigade is split into its two battalions, as separate commands,
because Siborne sends them separately:

- Woodford's Coldstream go to "the inclosures between the Chateau and the Nivelles road" on the farm's west side
  (pp. 381-382). They go at 12:00, the design time; Siborne gives none.
- Hepburn's 2/3rd Guards go at "about two o'clock", by the hollow way, into the Great Orchard (pp. 434-435).
- Before, the whole brigade was ordered at 12:00 into the walled garden.
- Du Plat's KGL target moves from inside the garden to the hollow way its own note names.

In seed 1 Hougoumont now holds until 19:16, against 13:14 before the edge rule and 15:23 with it. French foot and
Ney's horse then fill the zone during the Guard's attack, and the Dutch retake it at 20:49.

With the reinforcements, 16 seeds on main 863e298:

| | fidelity | winners | hougoumont_held | k_hougoumont_day | k_heavies | k_cav_squares |
|---|---|---|---|---|---|---|
| main | 76.5 | al 16 | 0.53 (1 of 16) | 0.54 | 0.31 | 0.47 |
| this landing | 76.4 | al 16 | 0.53 (1 of 16) | 0.16 | 0.29 | 0.52 |

Neutral. inv 0 on seeds 1-4.

## Fourth landing: P9 Plancenoit (data)

**Trace (seed 1, before).**
- Bülow's four brigades all fought Lobau's line in a fire duel at x ≈ 6100 from 17:00. Hiller's order went straight
  at Plancenoit through Lobau's front, Hacke's "against Plancenoit" likewise, and Ryssel's "extends the attack on
  Lobau".
- By 18:30-19:00 they were broken there.
- The Young Guard, ordered at 16:40, stood idle in an empty Plancenoit from 17:00. So the 18:00-19:30 fight for the
  village never happened (k_plancenoit 0.06).

**Sources** (Siborne ch. XIII pp. 495-499 [V]):
- Blücher "made the Sixteenth Brigade take ground to its left, and brought up the Fourteenth Brigade in its rear, as
  a Support; whilst ... posting the Thirteenth Brigade on the left of the Fifteenth".
- "the principal force ... was advancing from the Prussian Left, in the direction of Planchenoit, which then lay in
  [Lobau's] right rear, unoccupied by any French troops".
- Lobau withdrew "towards the Charleroi road ... en echiquier".
- "It was about six o'clock" when Napoleon sent Duhesme with the eight Young Guard battalions, "posted on the
  plateau on the right of the chaussee close to Rossomme", to Plancenoit.

**Encoded.**
- Hiller's 16th and Ryssel's 14th go on Plancenoit round Lobau's right, by a waypoint south of it at (6050,4600) [U].
- Hacke's 13th takes the 16th's place against Lobau.
- The Young Guard's order moves from 16:40 (unsourced) to 18:00.

**Results.** 16 seeds on main c0ce90b (after af83986 and halt_feed_k):

| | fidelity | winners | k_plancenoit | plancenoit_pruss | Prussian casualties | dp_youngguard_plancenoit | hougoumont_held |
|---|---|---|---|---|---|---|---|
| main | 76.9 | al 16 | 0.06 | 0.84 | 0.88 (0 of 16 in band) | 0.93 | 0.62 |
| this landing | **78.0** | al 16 | **0.66** | **0.97** | 0.97 (11 of 16 in band) | 0.59 | 0.66 |

- The Young Guard's position check falls because it now marches at 18:00 and is still coming up at the check's
  18:15.
- inv 0 on seeds 1-4.
