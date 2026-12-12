# The 4th Column at Pratzen, 2 December 1805

Both [counterattack orders](../../../scenarios/austerlitz.json) sent their
commands to (6600, 7200). The accounts distinguish two parts of the French
front, with the Russian and Austrian attacks on different axes.

## Evidence

- [Karl von Stutterheim, *A Detailed Account of the Battle of Austerlitz*](https://archive.org/details/detailedaccounto00stut/page/100/mode/2up),
  English translation, London, 1807, pp. 98–101 and 105. The Russian
  advance guard occupied Pratzen village and the bridge. The Russian
  infantry went to the right of the village, and Miloradovich “advanced
  upon the right”. On pp. 101–104 he places the French left at the church
  and the right on the highest point. Kollowrath sent Jurczeck and
  Rottermund against the crest on the Allied left. Stutterheim served
  with Kienmayer farther south. His account of the centre is a participant’s
  reconstruction.
- [Jack Sigler, “The Battle of Austerlitz and the Principles of War”](https://www.napoleon.org/en/history-of-the-two-empires/articles/the-battle-of-austerlitz-and-the-principles-of-war/),
  *Napoleonic Scholarship* 4 (November 2011), pp. 55–63. “The Principle
  of Surprise” places Miloradovich’s forward battalions around the village
  and ravine. “Principle of Maneuver” puts the Austrian brigades approaching
  the Pratzeberg from the east. Sigler draws on Stutterheim as well as
  Thiébault’s memoirs (notes 13, 15–18).

## Map checks

The [landmarks](../../../scripts/terrain/sites/austerlitz.json) use the
[north-up grid in §9](../grading/austerlitz.md). For a westward advance,
the Allied right is north, toward smaller y. The objectives are 1,495 m
apart. They represent sectors. The village centre approximates the ground
around the church and ravine, and the summit represents the crest.

| Command | Landmark | Latitude, longitude | Map x, y (m) | Elevation (m) | Surface |
|---|---|---|---|---:|---|
| Miloradovich | Pratze (Prace) | 49.1413, 16.7652 | 6217, 6751 | 254 | Road in town |
| Kollowrath | Pratzeberg | 49.1279, 16.7635 | 6093, 8241 | 321 | Grass |

The scenario stores a fitted SRTM surface in `map.heights`. I evaluated
its base, tilt and 74 hills at the four surrounding 10 m cell centres and
interpolated as in [Terrain::elev_at](../../../crates/sim/src/terrain.rs).
The old point was at 258 m, 590 m from the village and 1,158 m from the
summit. Both new targets are inside the existing Pratzen zone. Roads
overlay the village at its centre. [Road, town and grass](../../../crates/sim/data/common.json)
all permit foot and wheeled movement. This checks the destinations only.

## Conditions and limits

Script entries 27 and 28 keep their original 09:00 lower bound and shared
`enemy_near` condition. By default, [the script](../../../crates/sim/src/command.rs)
issues both orders once any fighting enemy comes within 390 m of any
fighting element of `col4`, measured between formation edges. With
`near_gap` off, the older test uses 700 m from the command centroid.
No qualifying approach means neither order fires. Delivery can be delayed
or lost. No source fixes the precise target points, shared trigger or
arrival times. The checkpoints and scoring are unchanged.
