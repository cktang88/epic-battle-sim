# Hastings and the disputed Breton wing

Both narratives place the duke in the centre. William of Poitiers, *Gesta
Guillelmi* II.17, describes the Breton retreat on the left. The *Carmen de
Hastingae Proelio*, lines 413–420, says “the French attacked the left, the Bretons
the right”. The [grading notes, §8](../grading/hastings.md#81-sources-read-in-this-pass)
read these directions from the Norman perspective. “Attacked the right” could
also refer to the opposing wing. This comparison tests the two readings recorded
in the project. It cannot settle which perspective the poet meant.

## Run the comparison

Use a Hastings recording from the CLI. The first command below makes an example
recording if needed. Keep its seed and engine revision with the file.

```sh
./target/release/battlesim run scenarios/hastings.json --seed 1 --snap hastings.jsonl --snap-every 60
python3 scripts/analysis/source_sensitivity.py --snap hastings.jsonl
python3 scripts/analysis/source_sensitivity.py --snap hastings.jsonl --json
```

The scenario faces the Normans north, so west is their left. The diagnostic
subtracts the Norman centre's east coordinate from each wing's. It uses the
centroids of fighting men in the divisions as proxies for wing locations.
The texts supply no distances between those centroids.

| Claim | West to east |
|---|---|
| Shared | The centre lies strictly between the two wings |
| William of Poitiers | Breton, centre, Franco-Flemish |
| Carmen reading | Franco-Flemish, centre, Breton |

The comparison uses all three post-deployment clocks with positions for all
three divisions. The 09:00 setup already encodes William's order. The sources
give no exact time for the initial assault represented by 10:15. The 12:00 and
15:30 rows test whether that order persisted, an additional assumption. A row
after an army broke may describe a different phase. The report flags these
rows when the recording includes the final break times.

Each column keeps one interpretation throughout. “All clocks combined” requires
agreement at every clock. A contrary observation rules out persistence. An
incomplete series with no contrary observation stays unknown. Missing, fugitive-only
or unidentified centroids and ties with the centre cannot establish wing order.
Interpolation requires fighting centres on both sides of the clock. Older records
may approximate centres from rounded element data. Inspect small offsets directly.
This diagnostic assigns no points and changes no simulation settings.
