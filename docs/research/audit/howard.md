# Cowpens orders and the 07:55 position check

**Howard can pass the position check by staying on the crest.** On seeds 1–12 the
[earlier comparison](engine_scenario_effects.md) lost two passes while the number
of counterattack orders doubled. Both earlier passes (4 and 11) and both combined
trial passes (8 and 10) came without either order. The starting centre is about
30 m from the expected position, inside the 80 m tolerance.

## Orders distributed on seeds 1–12

Each cell gives the count and median time among observed orders. The two local
responses and Howard’s withdrawal take effect immediately. The last row uses
the first distribution against the British line after courier and staff delays.

| Order | Earlier | Before this trial | Combined trial | Final revision |
|---|---:|---:|---:|---:|
| Howard withdraws | 8 at 07:30:30 | 12 at 07:32:15 | 10 at 07:27:25 | 11 at 07:37:30 |
| Howard counterattacks | 6 at 07:34:40 | 12 at 07:37:00 | 9 at 07:32:00 | 10 at 07:41:35 |
| Washington moves against the 17th | 8 at 07:19:00 | 7 at 07:19:30 | 11 at 07:18:50 | 9 at 07:19:30 |
| Washington moves against the line | 12 at 07:35:18 | 12 at 07:33:44 | 12 at 07:35:06 | 12 at 07:35:03 |

Before the trial, McCall caused the 17th to break before contact on seeds 5–7.
None recorded hand contact between Washington’s command and the 17th. In the
combined trial the 17th first gave way in a horse fight nine times, broke before
contact once and routed once without a named opponent. Seed 1 recorded none of
these events. Seed 5 recorded both contact with Washington’s command and a break
before a specific charge. A command can have several encounters.

**Intermediate revision (`dc922ceadb7e`), seeds 1–12.** Compared with the combined trial,
Howard still withdrew 10 times and counterattacked 8 times, down from 9. The sole
07:55 pass, seed 4, followed a withdrawal at 07:31 and an attack at 07:34:30.
The 71st reached Howard in 10 runs, up from 9. Washington ordered 10 interceptions,
down from 11. Hand contact with the 17th held at 10 runs, including seed 7 after
the order against the British line. The 17th first gave way in a horse fight seven
times, broke before McCall’s charge once and routed twice without a named opponent.
Two runs recorded none of these events.

**Final revision, seeds 1–12.** Nine of ten counterattacks came by 07:55.
Seed 9’s order came at 08:00:40. The only position pass was seed 11, where Howard
withdrew at 07:43:40 and never counterattacked. At 07:55 the reformed companies
were still 96 m from the nearest enemy. The 71st reached Howard in 11 runs.
Washington made hand contact with the 17th in eight. The 17th first gave way in
seven horse fights, broke before McCall’s charge once and routed three times
without attribution. Seed 1 recorded none of these events.

## Keeping a place in the line

In combined seed 5 Howard withdrew at 07:26:40. At 07:30:38 five companies stood
within 3 m of their withdrawal goals. Company 9 was pursuing at (1162, 1286),
about 548 m from its post at (1120, 740). Two seconds later Howard counterattacked.
Reusing that live separation as formation depth would give the company a post
hundreds of metres ahead of the line.

The [command change](../../../crates/sim/src/command.rs) in `37a0ce4` carries the
assigned posts into a Keep attack when only part of a formed infantry line has
reached its withdrawal destination. A moving target can turn the line. Actual
positions, pursuit and morale remain independent. The [regression test](../../../crates/sim/tests/reached_proximity.rs)
checks a late company, a routed company, a replacement deployment and a fresh order.

In combined seed 4 all six companies had reformed by 07:47. The nearest enemy
gap measured 59 m at each half-minute sample from 07:43 to 07:55. Howard did
not issue the attack. The [documented trigger](cowpens_source_check.md) requires
less than 27 m to a company that has arrived.

## Matched seeds 1–80

| Observation | Earlier | Before this trial | Combined trial | Final revision |
|---|---:|---:|---:|---:|
| 71st contacts Howard by fire or hand | 54 | 74 | 69 | 71 |
| 71st contact passes timing check | 25 | 43 | 33 | 44 |
| Washington contacts the 17th by hand | 48 | 39 | 56 | 54 |
| 07:50–08:00 hand engagement passes | 44 | 62 | 62 | 61 |
| Howard passes 07:55 position and facing | 18 | 6 | 17 | 6 |
| British prisoners from surrender, mean | 56.3 | 66.1 | 91.2 | 72.4 |
| Other British prisoners, mean | 25.8 | 13.3 | 14.3 | 18.9 |

The final revision returned to six position passes, five on seeds 1–40 and one
on 41–80. The 71st made three fewer contacts than before the trial, with one
more timely contact. Washington made 15 more contacts. The 12 traces cannot
establish how often the other 68 counterattacked. Combat and movement changed
alongside command, so these comparisons cannot isolate the effect of preserving posts.

## Reproduction

The archived CLI SHA-256 prefixes in column order were `34ef13b37c56` (earlier
baseline), `1df408e8dc54` (`aba6061`), `bac1247573b6` (combined trial) and
`688ab3676605` (final revision).
All used the same [Cowpens scenario](../../../scenarios/cowpens.json) and historical-v3.7.
Run the following in Bash for each build. The [reader](../../../scripts/analysis/howard.py)
uses seconds from 06:45 for orders and contacts. Printed event times have minute
precision. Keep each seed’s three files together.

```bash
bin=target/fastrel/battlesim
out=$(mktemp -d)
export BSIM_EVAL_INV=1 RAYON_NUM_THREADS=1
for seed in {1..12}; do
  BSIM_ORDLOG=1 BSIM_DEBUG_NEAR=1 "$bin" run scenarios/cowpens.json --seed "$seed" \
    --events --eval-json "$out/$seed.json" >"$out/$seed.log" 2>"$out/$seed.ord"
done
python3 -B scripts/analysis/howard.py --traces "$out"/{1..12}.json
"$bin" eval scenarios/cowpens.json --runs 80 --json >"$out/all.json"
python3 -B scripts/analysis/howard.py "$out/all.json"
python3 -B -m unittest scripts.analysis.test_howard
```

For the combined trial’s company positions add `--snap "$out/$seed.snap" --snap-every 2` to the run.
In seed 5 inspect `x,y` and `gx,gy` at 2738 seconds. In seed 4 inspect the second
`rect` measure on `NEAR` lines for `idx=7`, which uses only companies at their posts.
