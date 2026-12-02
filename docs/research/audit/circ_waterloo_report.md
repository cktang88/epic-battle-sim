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
