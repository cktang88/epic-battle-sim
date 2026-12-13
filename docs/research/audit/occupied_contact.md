# Occupied files at Leuctra

The [earlier audit](combat_review.md#leuctra) found an oblique corner that could hold a line for nearly twenty minutes. In four full replays at `aba6061`, the engine credited **17,099 of 24,184 frontal exchanges** across a gap larger than 2.75 m between the nearest occupied cells. In the combined trial at `37a0ce4`, that count fell to **0 of 18,566**. The trial also left the formations waiting for long stretches without exchanging blows. At `44949d6` there were **0 of 25,075** such distant exchanges and the longest uninterrupted wait fell from 2,808 s to 16 s.

These are development seeds 1–4 on the same Leuctra scenario, from deployment at 13:00 through 16:00. The trial includes the occupied contact change in `7c40c66` alongside changes to fear, approach, charge memory and orders. The comparison alone cannot attribute a change in the outcome to any one of them.

## What the fronts did

The [audit script](../../../scripts/analysis/occupied_contact.py) follows the column against the guard and inner mora, and the Sacred Band against the outer mora. It counts one observation per pair per two-second tick when both sides record a frontal contact in `k`. The column can face two enemies at once. The table counts those contacts separately. An exchange has positive recorded width in `kw`.

| Seed | Distant / exchanges before | Distant / exchanges in trial | Trial nominal contacts | Timed pauses | No exchange or pause | Longest uninterrupted wait |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 1,897 / 3,889 | 0 / 4,735 | 11,998 | 2,026 | 5,237 | 158 s |
| 2 | 6,047 / 8,471 | 0 / 4,220 | 9,274 | 847 | 4,207 | 150 s |
| 3 | 6,479 / 7,285 | 0 / 5,471 | 13,969 | 2,191 | 6,307 | 156 s |
| 4 | 2,676 / 4,539 | 0 / 4,140 | 12,916 | 823 | 7,953 | 2,808 s |

Positions in a snapshot already include the movement that followed that tick's combat. For each contact the script takes both sets of rectangles `cl` from the **preceding** snapshot, computes the signed separating-axis gap for each cell pair and keeps the minimum. A cell represents a group of files. The CLI rounds lengths to 0.1 m and bearings to 0.1°. The distant check uses a 0.25 m reporting margin above the engine's 2.5 m contact limit. No run showed a nominal box penetration deeper than 0.2 m in these observations.

At 14:20 in seed 2, the column and guard faced −175.2° and −28.3° in the reference. Their boxes were 2.31 m apart. Column cell 0 and guard cell 3 were the closest occupied pair at **14.61 m**, yet the next exchange received 30.1 m of frontage. In the trial the headings were 165.1° and −1.9°, the box gap 0.31 m and the closest cells 3 and 0 at 2.44 m. The assigned width was 48.8 m. Once a pair is within reach, the engine still divides the projected front between opponents. The presence of one touching file does not establish the full width.

## Why the trial stalled

The preceding morale trace records the remaining pause **after** combat. The next decision decrements that timer by one step. The script counts a pause on a zero-width tick if either previous timer exceeded two seconds. It counts a wait when both opponents were standing, neither timer blocked the exchange and no width was credited.

The trial had **23,704** waiting observations, up from 51. Of those, 15,923 measured 2.5–3 m and 6,377 measured below 2.5 m at snapshot precision. The guard in seed 2 spent 3,890 s exchanging blows, 1,072 s in pauses and 5,370 s waiting. On its waiting ticks the median occupied gap was 2.523 m and the median box gap 2.361 m. The boxes still halt a march. Displaced files dress forward with a 45 s time constant, so a small residual bend can prevent blows when the boxes are just inside hand range.

The other **1,404** waiting observations all came from seed 4. From the tick ending at 7,994 s through 10,800 s the Band and the outer mora remained in contact without a blow. At 7,992 s the box gap was 0.01 m and the nearest cells, 4 and 8, were 4.91 m apart. The outer mora's cell centres averaged 27.02 m ahead of its frame. Its entire 12 m depth stood forward by the legacy wing curl limit of depth plus 15 m. The positive bends could relax while the negative curl remained. This is a separate failure from a slow return near 2.5 m.

## After free files returned at walking pace

In `44949d6` a free segment can return from either direction by up to one walking step while a contact is out of reach. Occupied segments stay in place. Only an open wing curls forward, and the reach check tests the cells even when their bounding circles are apart. This build also includes a change to infantry charge targeting.

| Seed | Nominal contacts | Distant / exchanges | Timed pauses | No exchange or pause | Longest uninterrupted wait |
|---|---:|---:|---:|---:|---:|
| 1 | 4,455 | 0 / 3,316 | 1,066 | 73 | 2 s |
| 2 | 10,522 | 0 / 6,448 | 3,576 | 498 | 2 s |
| 3 | 11,649 | 0 / 7,020 | 4,032 | 597 | 16 s |
| 4 | 12,050 | 0 / 8,291 | 3,274 | 485 | 14 s |

The share of contacts waiting without a timed pause fell from 49.2% to **4.3%** (1,653 of 38,676). Of the remaining waits, 1,231 measured 2.5–3 m and 17 exceeded 3 m. The longest was between the column and guard in seed 3 from 4,868 to 4,884 s. At 7,992 s in seed 4 the Band and outer mora were now 0.46 m apart and the next exchange had 15.3 m of width. The outer mora's average offset was 8.45 m. The three selected pairs describe a corner of the battle. The results alone cannot establish how often the army should break.

## Pressure and controls

`BSIM_DEBUG_GIVE` reports the step left after clearance and the distance actually displaced. The totals below sum only pushes by the column against the guard on the selected frontal ticks. A zero step can already reflect a blockage. Totals include repeated losses of the same ground and exclude separate steps after a bout.

| Seed | Requested / moved before (m) | In trial (m) | After repair (m) | Stationary pushes before / trial / repair |
|---|---:|---:|---:|---:|
| 1 | 75.61 / 61.07 | 124.39 / 124.07 | 105.37 / 104.23 | 391 / 0 / 10 |
| 2 | 109.05 / 106.36 | 68.60 / 63.16 | 146.00 / 144.96 | 0 / 0 / 0 |
| 3 | 95.91 / 95.06 | 127.99 / 126.79 | 87.20 / 86.38 | 0 / 0 / 2 |
| 4 | 16.31 / 16.30 | 18.29 / 18.28 | 49.20 / 48.53 | 0 / 0 / 0 |

The mirrored bend test recovers a real exchange without overlapping the boxes. The open-ground and narrow-pass lapping tests and the screened relief tests passed. The second-front test **failed** in both the trial and `44949d6`. With re-facing disabled the legion never broke. In the trial at 1,200 s its flank attacker registered a rear contact across a 1.75 m box gap, but the nearest occupied cells were 27.47 m apart. The attacker had 1,366 nominal contact ticks and no exchanges.

## Reproduction

Build the CLIs at `aba6061`, `37a0ce4` and `44949d6`, setting `base`, `trial` and `repair` to the respective paths. Run from the checkout containing the analysis script. The commands produce about 2.6 GB of temporary traces. Each output line is one replay. Check `partial` before comparing totals.

```sh
records=$(mktemp -d)
for build in base trial repair; do
  case "$build" in
    base) sim=$base ;;
    trial) sim=$trial ;;
    repair) sim=$repair ;;
  esac
  for seed in 1 2 3 4; do
    file="$records/$build$seed"
    BSIM_SNAP_OUTLINE=1 BSIM_DEBUG_GIVE='' BSIM_DEBUG_LULL='' \
      "$sim" run scenarios/leuctra.json --seed "$seed" --inv \
      --snap "$file.snap" --snap-every 2 > "$file.log" 2> "$file.debug"
  done
done
python3 -B scripts/analysis/occupied_contact.py --debug --at 4800 "$records"/*.snap
python3 -B scripts/analysis/occupied_contact.py --debug --at 7992 "$records/trial4.snap" "$records/repair4.snap"
python3 -B -m unittest scripts.analysis.test_occupied_contact
```
