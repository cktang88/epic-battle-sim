# Austerlitz re-map on the real ground (2026-12-01)

Scope: `scenarios/austerlitz.json`. Its research and grading docs were updated with it: `docs/research/battles/agincourt_austerlitz.md` (B3, Part C) and `docs/research/grading/austerlitz.md` (section 9, which holds the full derivation). No engine code changed.

This fixes the two map items in `austerlitz_review.md`:

- The map north of Sokolnitz was compressed about 0.6x, and the Santon sat west of Sokolnitz.
- Murat faced north.

Tags: [V] read in the primary or drill source this session; [S] secondary source or dataset read this session; [U] unverified or a placement choice.

## Method

- **Frame.** Origin 49.202N 16.680E; x east and y south, in metres. The scale is 111,212 m per degree of latitude and 72,967 m per degree of longitude. The map is 13,200 x 13,800 m with 10 m cells, as before.
- **Places.** Coordinates come from Nominatim/OpenStreetMap village nodes and the OSM API [S]:
  - Pratzeberg summit and Stare Vinohrady (Staré Vinohrady) from OSM peak nodes.
  - Santon (Santon chapel) and the Posoritz post-house (Stará pošta) from OSM.
- **Lines.** These were taken from OSM ways [S]:
  - the Goldbach (Říčka), the Roketnice and the Pracký potok;
  - the Bosenitz brook (Tvarožnický potok) and the Littawa;
  - the Brno–Olomouc road (II/430, the old Olmützer Straße).
- **Ponds.** The Satschan and Menitz ponds (drained in the 19th century) were traced from the USMA map 22 [S]. That map was georeferenced on 11 villages; the residual is about 200 m rms, so the outlines are [U].
- **Relief.** The SRTM 30 m DEM (OpenTopoData) was sampled on a 200 m grid [S].
  - It was fitted with a plane plus 70 Gaussian hills (core rms 5.9 m), then given summit corrections for the Santon, Pratzeberg, Stare Vinohrady and Zuran.
  - Modern earthworks (the D1 motorway and quarries) are smoothed out [U].
- **Armies.**
  - USMA West Point maps 22 (1 Dec, 18:00) and 23 (2 Dec, 09:00), from Wikimedia Commons [S], were georeferenced as above.
  - Text sources: Sigler (napoleon.org 2011), Wikipedia, historyofwar, austerlitz.org and frenchempire.net [S].
  - Intervals come from `docs/research/params/drill_manuals_1791_1792.md`:
    - battalion interval of 8 toises, which is 15.6 m [V];
    - 300 paces, which is 228.6 m, between lines [V];
    - 30 m between cavalry regiments [U].

## Key places: old map vs new (real) position, in metres

| place | old | new | source |
|---|---|---|---|
| Telnitz | 4650,8800 | 2758,11132 | Nominatim [S] |
| Sokolnitz | 4450,7200 | 2999,9820 | Nominatim [S] |
| Sokolnitz castle / pheasantry | 4330,6950 | 3400,9208 / woods 3300-3600, 9350-9900 | OSM, USMA 22 [S]; extent [U] |
| Kobelnitz | 4350,5500 | 3780,7118 | Nominatim [S] |
| Puntowitz | (none) | 4546,5538 | Nominatim [S] |
| Girzikowitz | (none) | 5728,3881 | Nominatim [S] |
| Pratze | (hill 6500,5700) | 6217,6751 | Nominatim [S] |
| Pratzeberg (324 m) | (hill 6500,5700) | 6093,8241 | OSM peak [S] |
| Stare Vinohrady | 6900,4900 | 7727,5983 | OSM peak [S] |
| Blasowitz | (none) | 7720,4037 | Nominatim [S] |
| Krug / Holubice | (none) | 8719,1935 / 9639,2725 | Nominatim, OSM [S] |
| Santon | 3900,2500 | 6122,1501 | OSM [S] |
| Bosenitz (Tvarozna) | (none) | 6676,1134 | Nominatim [S] |
| Zuran | (none) | 4261,2469 | OSM [S] |
| Augezd | 5600,9400 | 5648,10865 | Nominatim [S] |
| Krzenowitz | (none) | 10894,6651 | Nominatim [S] |
| Austerlitz (Slavkov) | (off map) | 14331,5383, off map to the east | Nominatim [S] |
| Satschan ponds | 5000,10100 | centre 4170,12280 | USMA 22 trace [S/U] |
| Brno–Olomouc road | y about 3400-3500 | y about 1870-2200 (II/430) | OSM [S] |
| Goldbach | straight N–S | the Říčka course from OSM | OSM [S] |

Distances now come out right. Sokolnitz to the Pratzeberg is 3.5 km. The Santon is 3.1 km east and 8.3 km north of Sokolnitz, not west of it.

## Relief check ("about 100 m")

Map heights, with SRTM values in brackets:

- Pratzeberg: 321 m on the map (SRTM 323; survey 324).
- Goldbach below it: 196-211 m.
- Relief: 110-125 m [S]. "About 100 m" holds as a round figure, slightly understated.
- Stare Vinohrady: 291 m, about 75 m above the Puntowitz brook (218 m).
- Santon: about 270 m, roughly 40 m above the road.

## Armies

Positions for the evening of 1 Dec and 06:30 on 2 Dec are tabulated in grading section 9; the centres are listed here.

| command | centre | facing | source |
|---|---|---|---|
| St-Hilaire | 4610,6370 | 108 | Sigler [S] |
| Vandamme | east of Girzikowitz | 112 | Sigler [S] |
| Lannes | Suchet 6130,1610; Caffarelli 6040,2680 | 100 | USMA 22 [S] |
| Murat | 5285,3065, four lines | 80 (was north) | USMA 23 [S]; order of lines [U] |
| Legrand | Telnitz and Sokolnitz garrisons | about 90 | Wikipedia, Sigler [S] |
| Columns 1–3 | on the heights above Augezd and Pratze | about 250 | USMA 22 [S] |
| Column 4 | 9160,6210 | 262 | USMA 22 [S] |
| Liechtenstein | 7820,7000 | 270 | USMA 22 [S] |
| Bagration | 9360,1880 | 270 | austerlitz.org, USMA 23 [S] |
| Russian Guard | 11450,6110 | 270 | USMA 22 [S] |

Script changes, all sourced:

- The order for Column 3 now comes at 07:00 instead of 08:05.
- Liechtenstein now goes through the Blasowitz gap, (8250,5250) then (7550,3250), instead of through Column 4.
- Lannes now targets (7400,2050).
- The Russian Guard now moves forward at 07:00 toward Blasowitz.

Allied column batteries start limbered. The Column 4 reserve battery stays in battery at the rear. As a first attempt they started unlimbered; stranded as a gun line, they shot Vandamme to pieces, and 5 of 8 runs were French losses.

Seventeen disposition keyframes and the zones (Pratzen, Telnitz, Sokolnitz, Stare Vinohrady, ponds) were moved to the new frame. Their old and new values are in grading section 9.

## Results

### Local 8-seed evaluation (`BSIM_DEBUG_DISP=1`)

| | before | after |
|---|---|---|
| Battle fidelity | 83.9% | 83.0% (within the noise of about ±5; intermediate variants scored 77-87) |
| Historical fidelity score | 64.4% | 64.9% |
| French wins | 8/8 | 8/8 |
| French loss, median (p50) | 18.8% | 16.4% |
| Allied loss, median (p50) | 31.8% | 32.4% |
| pratzen_taken / pratzen_held | 37.5% / 62.5% | 100% / 100% |
| col4_counter | (n/a) | 87.5% |
| telnitz_french | 62.5% | 0% |
| sokolnitz_french | 0% | 12.5% |

Keyframes still failing after the re-map:

| keyframe | result |
|---|---|
| dp_rguard_counter | z 2.05 |
| dp_col4_counter | z 1.4 |
| dp_sth_pratzeberg | 25% |
| dp_telnitz_held | 50% |

### Realism audit

`realism_audit.py SNAP --every=300`, mean per snap:

| | overlap | xcross | face_pct | rout_thru | drift | enemy_in | blob |
|---|---|---|---|---|---|---|---|
| before, seeds 1–4 | 0.73 | 0.11 | 34.7 | 0.41 | 1.09 | 0.03 | 0 |
| after, seeds 1–4 | 0.81 | 0.17 | 41.0 | 0.41 | 0.78 | 0.01 | 0.04 |
| before, 8 seeds | 0.59 | 0.11 | 35.5 | 0.39 | 0.99 | 0.02 | 0 |
| after, 8 seeds | 0.75 | 0.12 | 41.6 | 0.44 | 0.92 | 0.01 | 0.04 |

- **face_pct.** The absolute count of badly facing bodies is about the same. Fewer bodies are now within 400 m of an enemy, so the percentage rises. The village fights at Telnitz and Sokolnitz dominate it: columns 1–3, Kister and Legrand's Sokolnitz garrison.
- **Overlap.** It now comes from limbered batteries closing on their columns and from idle cavalry after charges. The old stacking of Nansouty and d'Hautpoul in Murat's command is gone.

### Pod

The pod queue was busy (26 jobs pending), so the 4-seed pod run (`podab.sh`, prefix `map_`) was not run.

## Screenshots

| time | before | after |
|---|---|---|
| 07:00 | ![](../../img/review/austerlitz_remap_0700_before.png) | ![](../../img/review/austerlitz_remap_0700_after.png) |
| 10:30 | ![](../../img/review/austerlitz_remap_1030_before.png) | ![](../../img/review/austerlitz_remap_1030_after.png) |

Shots were also taken at 09:00, 12:00 and 14:00 and checked, but they are not committed. At 10:30 St-Hilaire and Vandamme hold the plateau. Lannes and Murat are pushing east along the road against Bagration. The Allied left is stuck in front of Telnitz and Sokolnitz.

## Remaining issues

- **Telnitz.** Column 1 takes Telnitz at about 08:00, and Friant cannot retake it by 12:00 (telnitz_french is 0%). Historically Telnitz changed hands; this needs a Davout timing or strength look.
- **Engine, not touched here.**
  - Batteries do not limber on a move order.
  - Columns converge on a single attack point, which produces battery/column overlaps.
  - Davout's arrival layout overlaps on entry. This was already the case before the re-map.
- **Unverified extents [U].** These rest on the USMA trace, about 200 m rms, and are placement choices:
  - the pond outlines;
  - village extents;
  - the extent of the pheasantry wood.
- **Cavalry interval.** The 30 m between cavalry regiments is [U].
- **Russian Guard counter-attack.** It arrives late and in the wrong place (dp_rguard_counter z 2.05). The 11:30 vs 13:00 timing remains disputed [U].
