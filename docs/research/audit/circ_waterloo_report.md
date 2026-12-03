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

## Fifth landing: P7 and P4, the horse charges (engine, `horse_doctrine_k`)

**Trace (seed 1, before).**
- P7: Prince William's Prussian cavalry, ordered to attack Domon at 16:30, came within ~150 m of his line at 16:40
  and then sat there until 17:40 with its bodies `Firing`. Domon's chasseurs did the same. No charge was made.
- P4: the Union and Household Brigades rode up to d'Erlon's columns at a walk and closed by `Moving`, never
  `Charging`, so there was no impact and no break before contact.

**Root cause (general).**
- The Allied side's doctrine preset `british_line_1815` carries `attack_style: fire`. Its own note describes the
  infantry ("two-deep line sheltered behind the crest, a close volley then the bayonet, squares against
  cavalry").
- `command.rs::apply_to_element` gives every body of the side that doctrine's style, horse included.
- At Waterloo that is all 32 Anglo-Allied and Prussian bodies of horse (12,910 men).
  - Horse with carbines (light_cav, dragoon) halted at fire range and shot.
  - Horse with no missiles (br_heavy_cav) took the `Fire` branch's fallback: they walked up to the enemy and never
    charged.
- A survey of all scenarios, including tests/, finds no other battle where formed horse inherits a `fire`
  doctrine. Cowpens, Cynoscephalae and Pydna give their horse `fire_then_charge`, which still charges, so they are
  left alone.

**Sources** (Siborne, The Waterloo Campaign, 1848 [V, archive.org waterloocampaign00sibouoft]):
- Carbines belong to skirmishers and to the side receiving a charge:
  - "a cloud of Skirmishers ... did considerable mischief to the Gunners with their carbines and pistols"
    (p. 466).
  - The Guard Dragoons "received them with a tolerably effective carbine fire from their rear ranks; but the former
    charged home" (p. 551).
  - The French dragoons "met it with a volley from their carbines, but were overthrown" (p. 637).
- P7 (p. 494): "Domon now sent forward a Regiment of Chasseurs a Cheval to attack the Prussian Column ... Hereupon
  the 2nd Silesian Hussars and the 2nd Neumark Landwehr Cavalry moved through the intervals of the Infantry, and
  formed up in front ... They then advanced ... and drove back the French Chasseurs; but becoming menaced in flank,
  and observing Domon's whole Line advancing, they were, in their turn, compelled to retire."

**Engine: `horse_doctrine_k`** (tuning.rs; command.rs `apply_to_element`).
- At 1, a command doctrine's `fire` style does not apply to a formed body of horse (Kind::Cavalry that is not a
  skirmisher). It keeps its type's shock style and charges.
- An order's explicit `style` still applies. So do `skirmish` and `fire_then_charge` doctrines.
- At 0, the old behaviour.

**Seed 1 with the switch on.**
- Prince William's regiments charge at 16:40 and are thrown back by 17:00. That is Siborne's p. 494: they charge,
  then "were, in their turn, compelled to retire".
- The Union Brigade is `Charging` at 14:40.

**Results.**

| Waterloo, 16 seeds on d2054e7 | fidelity | prussians_arrive | k_heavies | k_cav_squares | k_plancenoit | blucher_casualties | hougoumont_held |
|---|---|---|---|---|---|---|---|
| k = 0 | 77.6 | 0.39 (0%) | 0.23 | 0.59 | 0.81 | 0.95 (44%) | 0.56 |
| k = 1 | **78.3** | **1.00 (100%)** | **0.33** | 0.51 | 0.67 | 0.98 (75%) | 0.56 |

- Pod A/B, whole suite: +1.9 at 4 seeds and +1.2 at 8 seeds (thresholds 40 and 28, neutral). Every battle but
  Waterloo is +0.0 to the decimal, so the switch changes nothing elsewhere. The A/B was stopped at 8 seeds and the
  16 local Waterloo seeds above stand for the rest. Adopted (default 1).
- inv 0 on Waterloo seeds 1-4 with the switch on (the only scenario it changes).
- Realism audit on Waterloo, seeds 1 and 2, k 0 -> 1:
  - drift_idle 0.0 -> 0.0 and 0.01 -> 0.0.
  - face3 11.46 -> 10.44 and 10.26 -> 10.92.
  - holes 2.66 -> 3.40 and 3.10 -> 2.74.
  - Mixed, no worse overall.

**Still open.**
- P4: the heavies now charge, but they still meet Kempt's and Pack's foot in the way (passage of lines), and
  k_heavies stays low.
- k_plancenoit falls from 0.81 to 0.67 and k_cav_squares from 0.59 to 0.51 (both above 0.5). The Prussian horse is
  now spent against Domon early instead of standing in reserve.

## Austerlitz P7 (Rapp) and P8 (ice): findings, not landed

- **Rapp's trigger is sourced.** Rapp, Memoirs (1823) pp. 61-62 [V, archive.org memoirsofgeneral00rapp]:
  - The Russian Guard advanced "without the movement being perceived by Napoleon ... A discharge of musketry was
    soon heard: a brigade, commanded by General Schinner, had been penetrated by the Russians. Napoleon ordered me
    to take the Mamelukes, two squadrons of chasseurs, and one of grenadiers".
  - When he arrived, "the enemy's cavalry was in the midst of our square".
  - Stutterheim pp. 110-111 agrees: the Horse Guards took the eagle of a battalion of the 4th before Rapp's
    grenadiers arrived.
- **Trial.** `routed {schiner, 0.16}` (one battalion of six) in place of `any {vandamme 0.2 routed, rguard_cav
  engaged}`.
  - 8 seeds: 73.9 -> 73.8, k_rapp 0.41 -> 0.25.
  - Not adopted. In the sim, Schiner's brigade has gone east to x 8400-9500 by 12:00, past the Russian Guard, and
    is never broken, so Rapp is not sent.
  - The earlier phase, where Vandamme's left stands when the Guard attacks, has to be fixed first. The trigger
    patch is kept for then.
- **The Satschan ice.**
  - Stutterheim p. 122 [V]: "Many of the fugitives betook themselves to the lake, which was frozen over, but not
    sufficiently so to prevent many from perishing in it. The enemy, who in the mean time had received his
    artillery, vigorously plied the fugitives with it".
  - So the source has ice that does not bear a crowd, with artillery firing on the fugitives. It does not say that
    roundshot broke the ice.
  - The map has no Satschan pond: the ponds are drawn as marsh lines. The grading has no check on it.
  - Needed: a pond feature, an ice terrain that bears a body only up to a load, and drowning losses. Recorded as
    open.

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

## Seventh landing: P4, the foot opens lanes for its own horse (engine, `horse_lane_k`)

**Trace (seed 1, after horse_doctrine_k).**
- The Union Brigade charges at 14:05. From 14:09 the 1st Royals stand `Charging` at (4713,1934) with their step
  blocked by a friend (`byfr=true`): the 200 m front is against Bylandt's 8th Militia line and Kempt's battalions.
- The 6th Inniskillings are held the same way at (4825,1952). They never reach d'Erlon's columns.

**Source.** Siborne 1848 [V]:
- p. 414: "Upon Ponsonby's Brigade coming up with the Infantry, it passed through the latter as well, and as quickly
  as it could: in some instances intervals were made for the Dragoons by the wheeling of companies; in others, by
  that of subdivisions or of sections: but generally the passage was effected in rather an irregular manner".
- p. 414: "As the Scots Greys passed through, and mingled with, the Highlanders ... 'Scotland for ever!' was their
  war shout."
- p. 494: the Prussian hussars "moved through the intervals of the Infantry, and formed up in front".

**Engine: `horse_lane_k`** (movement.rs `horse_lanes`, `passing_base`; tactics.rs charge screen; world.rs
`lane_pass`).
- At 1, a formed body of horse in an attack with shock style, moving or charging and not in hand contact, passes
  through formed friendly foot (a passage of lines, `passing_base`) when it is in the foot's ground and moving, or
  within 2 m of it with the foot ahead of its front.
- The foot must not itself be in hand contact: men in a melee cannot wheel out by sections.
- A horse body brought to a stand inside the foot's ground (speed 0.5 m/s or less) is not passing. It walks out by
  the tail of the passage (`phs.tail`).
- The charge screen (`charge_screen_k`) no longer holds horse behind its own foot; it still holds it behind horse.
- At 0, the old behaviour: friendly formed foot is solid to its horse.

**Results.**

| Waterloo, 16 seeds | fidelity | k_heavies | union_destroyed | k_cav_squares | dp_union_charge |
|---|---|---|---|---|---|
| k = 0 | 78.5 | 0.41 | 0.84 | 0.66 | 0.19 |
| k = 1 | 78.5 | **0.61** | **0.93** | 0.41 | 0.11 |

- Pod A/B, whole suite: -11.0, -8.2, -4.7 and -3.7 at 4, 8, 16 and 24 seeds (threshold 16 at 24). Neutral.
- Per battle at 24 seeds: Austerlitz -1.4, Hydaspes -1.1, Cannae +0.7, Waterloo -0.1, the rest within ±0.6.
- inv 0 on all 15 battles x seeds 1-4 with the switch on.
- Realism audit (Waterloo seeds 1-2): drift_idle 0 -> 0, face3 13.5/14.9 -> 10.9/12.6.
- The audit's `relief` count (friends on each other's ground in a passage, counted apart from overlap) rises from
  0.01 to 0.32/0.09 a snapshot, which is the passage itself.

**Still open.**
- k_cav_squares falls. After the lanes, Kempt's brigade follows the beaten columns down into the valley and is
  there, at y ~2860, when Milhaud's cuirassiers come at 16:10 (seed 3). So Ney's first charge meets Kempt, not the
  squares on the ridge.
- Siborne has Kempt and Pack back in their places; that return belongs to the pursuit and return owner.

## Eighth landing: P4, Kempt and Pack go back to the ridge (data)

**Trace (seed 2, after horse_lane_k).**
- Picton's two brigades kept the 13:30 order to attack d'Erlon all afternoon.
- Pack's brigade followed the beaten columns down to y ~3100 by 15:30, on the French side of the valley.
- Kempt's brigade stood at y 2200-2860 when Milhaud's cuirassiers came at 16:10, so Ney's horse fought Kempt instead
  of the squares on the ridge.

**Source.** Siborne 1848 pp. 426-427 [V]:
- After d'Erlon's attack, "the French ... had disappeared behind the foremost ridge of their position, to collect
  and re-form their scattered remnants".
- "Pack's and Best's Brigades closed to their right upon Kempt's, so as to fill up the interval occasioned by the
  retreat of Bylandt's Dutch-Belgian Brigade; and the Knoll in front of Kempt's Brigade was again occupied by three
  Companies of the 95th Regiment."

**Encoded.**
- Kempt and Pack move back to the centre of their own starting line, (4610,1935) and (5130,1935), facing 180, in
  line.
- The trigger needs both: the brigade has itself fought (`fought`), and d'Erlon's corps is half in flight. The half
  is [U].
- A first version with d'Erlon 30% routed alone fired at 13:56, before Pack had charged, so it was not used.

**Results** (16 seeds on 122a381).

| | fidelity | k_cav_squares | union_destroyed | hougoumont_held | k_heavies |
|---|---|---|---|---|---|
| main | 77.7 | 0.57 | 0.84 | 0.66 | 0.19 |
| this landing | **77.9** | **0.78** | 0.91 | 0.69 | 0.16 |

- inv 0 on seeds 1-4.

## Austerlitz: the Russian Guard by Blasowitz (tried, not landed)

**Encoded for the trial.**
- A Blasowitz zone.
- Bernadotte's 09:00 attack aimed at the village, not 700 m short of it.
- The Guard infantry's attack aimed at Bernadotte once Blasowitz is French. Stutterheim pp. 109-110: "Blasowitz ...
  was attacked, and carried by the corps under Marshal Bernadotte. The Grand Duke ... advanced in line upon the
  enemy's columns".

**Result.** 8 seeds 74.5 -> 72.1. dp_rguard_counter fell from 0.55 to 0.09: the Guard now fights Bernadotte's
divisions east of Blasowitz from 11:30 and never comes to the Stare Vinohrady.

**Why not landed.** The grading's counter-attack (historyofwar) and Rapp's memoir both put the Guard on Vandamme's
brigades, so the sources disagree on the axis. The patch is kept.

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

## Tenth landing: P2 Hepburn's battalion on the Great Orchard's front hedge (data)

**Before.** At 14:00 the 2/3rd Guards moved by the hollow way to the middle of the Great Orchard, (2990,2655). There
they stood in the open, in hand-to-hand with three or four French battalions, and routed at 15:24 (seed 5).

**Source.** Siborne 1848 p. 435 [V]: Hepburn, "on reaching the hollow way found it occupied by Lord Saltoun ...
After a short time, Hepburn and his Battalion made a sudden and vigorous rush into the Great Orchard from the hollow
way in its rear. The French Skirmishers gave way; ... the Guards ... quickly established themselves along the front
hedge of the Orchard."

**Encoded.** The 14:00 order now ends on the front (south) hedge, (2990,2742), facing 180, in line. It still goes by
the hollow way, (2990,2545).

**Results.**
- 16 seeds on f30ee67: 78.6 -> 79.2. hougoumont_held is unchanged at 62.5%.
- inv 0 on seeds 1-4.
- In seed 5 the French hold the orchard before Hepburn arrives. He meets them at the hollow way at 14:20 and routs
  at 14:40. In Siborne the orchard was held only by skirmishers, who gave way.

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

## Ney's cavalry on the squares (16:00-18:00): trace and Milhaud's form-up

**Historical.** The charges lasted about two hours and were renewed about a dozen times. The squares held, and the
gunners ran into the squares and back out to their guns between charges. The cuirassiers rallied in the dip and came
again, and the French horse was ruined (Siborne pp. 443-470; Houssaye; Adkin; Gronow; Mercer).

**Trace (seed 1, main).** The charge-and-recoil cycle itself works: `charge_refused` events run from 16:35 to 19:46.
The phase is short and wrong for these reasons:
- Milhaud was late and too far east. After supporting d'Erlon, Wathier stayed east of the Charleroi road, and Delort
  was 1 km back after the counter-charge. The first wave reached the squares at about 16:35, not "a little before
  16:00" (Siborne p. 443).
- The 1er Cuirassiers broke at the guns of Lloyd's battery (15:53-15:58). Of the 1,890 fire events on that body, most
  were canister and roundshot from Sandham, Krahmer and Cleeves, whose gunners stood at their pieces as the horse came
  in. In Siborne the gunners fired a last round at forty yards and ran into the squares (p. 444). That is the
  gunners' refuge; it is in a separate engine change, `gun_refuge_k`.
- The Guard light cavalry stood Idle behind Kellermann's 11e Cuirassiers (15:55-16:35, friendly horse in the way),
  and the Guard heavy cavalry barely moved. Open.
- Broken horse rallies very slowly (rally_base 0.03 x 0.08), where Siborne has them "instantly reformed" (p. 447)
  and rallying short of the foot of the slope (p. 466). Open.

**Data fix.** Three 15:10 orders from Ney send Wathier, Delort and the Guard light cavalry to form in the hollow west
of La Haye Sainte. Siborne pp. 443-444: "formed in successive Lines of Columns in the hollow space on the immediate
left of La Haye Sainte". The points ((3650,2600), (3850,2600), (3750,2800)) and the hour are [U]; the text gives the
place and "a little before four o'clock" for the charge.

**Gate (16 seeds, local).**
- Fidelity 79.4 -> 80.0.
- dp_milhaud_squares 0.06 -> 0.13.
- k_cav_squares 0.42 -> 0.65 (in band 31% -> 62.5%).
- squares_hold_all 0.66 -> 0.69.
- wellington_casualties 0.59 -> 0.64.
- Seed 1: contact with the squares at about 15:55.
- inv 0 on Waterloo seeds 1-4.

## Ney's cavalry, continued: the Guard heavy cavalry's station, renewed charges, the gunners' refuge

**Guard heavy cavalry (landed).** In seed 1 Guyot's 17:00 attack order moved only one of its four bodies. The
division stood at y 4150 across the high road, directly behind the Old Guard's battalions. The other three bodies
closed up behind the standing Guard foot (sup_hold, a formed friend across the way) and stood there until dark.
Siborne p. 363 [V]: "The Left Wing of the Third Line, or Reserve, consisted of the Heavy Cavalry of the Imperial
Guard ... It was stationed in rear of the Third Cavalry Corps, and deployed in two Lines, the second at a distance of
sixty yards in rear of the first."
- The division now stands behind Kellermann's corps (x 2900-3550): two lines of two bodies at y 4033 and 4088.
- The distance behind Kellermann is not given. 183 m is taken from the light wing's "about two hundred yards" [U].
- Seed 1: all four bodies march at 17:00 and are among the squares by 17:45.
- 16 seeds (base main at c9bbfa2):
  - fidelity 80.0 -> 79.8 (neutral);
  - squares_hold_all 0.69 -> 0.78;
  - dp_middleguard_attack 0.45 -> 0.57;
  - k_cav_squares 0.65 -> 0.53;
  - dp_milhaud_squares 0.13 -> 0.15.
- inv 0 on Waterloo seeds 1-4.

**Guard light cavalry (tried, not landed).** Siborne p. 362 [V]: "posted at a distance of about two hundred yards in
rear of the Fourth Cavalry Corps [Milhaud] and deployed in two Lines". The scenario has it on the high road in front
of the Guard foot.
- Moving it there together with Guyot scored 79.4 at 16 seeds, with k_cav_squares 0.47.
- It starts 1 km further east and reaches the hollow later. The hour of the 15:10 form-up is [U], so the station
  and the hour have to be fixed together.

**Renewed charges (tried, not landed).** Rallied horse holds where it re-formed until a fresh order reaches its
command (rally_recharge). In seed 1, Wathier's 4e and 12e and Delort's 5e Cuirassiers rallied at 16:07-16:54 and stood
Idle to dark.
- Siborne has the re-formed cuirassiers come again: p. 466, "re-formed for another attack ... had not retired so far
  down the hill"; p. 469, "having rallied, renewed their charge".
- He also has Kellermann's and Guyot's 37 squadrons "combined with the force which had already attacked" (p. 452).
- A 16:30 renewal order to Milhaud's two divisions and the Guard light cavalry, given with Kellermann's, scored 79.4
  against 79.8 at 16 seeds. dp_milhaud_squares was unchanged (0.14). Not landed.
- The sources describe the renewal without a new order. That is a question for rally_recharge (an engine switch),
  not for the data.

**Gunners' refuge (`gun_refuge_k`, parked until the pod is back).** Siborne p. 444 [V]: the gunners fired a last
round at about forty yards and "sought shelter either beside, or in rear of, the Infantry Squares".
- A battery of a command whose doctrine has `gun_refuge` (the Allied 1815 doctrine only) leaves its guns when formed
  enemy horse comes within 36.6 m and a friendly square is within 150 m [U].
- It returns when no formed enemy horse is within charging distance and its ground is clear.
- Local gate (pod down):
  - 16 seeds with the form-up: fidelity 80.0 -> 80.1, squares_hold_all 0.69 -> 0.75, dp_milhaud_squares
    0.13 -> 0.14, k_cav_squares 0.65 -> 0.59, wellington_casualties 0.64 -> 0.60;
  - inv 0 on Waterloo seeds 1-4;
  - Austerlitz 2 seeds identical;
  - audit seed 1: face3 14.35 -> 13.66, holes 3.91 -> 4.56, idle_off 0.86 -> 0.73, shape 6.84 -> 6.52.
- Patch: /tmp/claude-0/dpm/cw_gun_refuge.patch (default 1.0, for one adopted landing after the pod A/B).
