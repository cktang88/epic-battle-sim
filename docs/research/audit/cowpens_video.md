# Cowpens on video · Howard’s line, seed 2

The first video follows Howard from 07:18 to 07:31 on 17 January 1781.
The two panels ask which company can trigger Howard’s countercharge.
Both use a line deployment and require half the command’s strength to
reach its assigned positions. Only the proximity check changes. Panel A
(`LINE`) accepts any fighting company. Panel B (`REVISED`) considers only
companies that have arrived. See the [officers’ accounts and order
conditions](cowpens_source_check.md). The [second video](#the-return-from-pursuit)
follows a British company from 07:24 to 07:55:14 and shows why a successful
contact check can still leave Howard's countercharge in doubt.

## Reproduce the comparison

From the repository root, use Bash, Git with this project's history, the Rust toolchain, Python 3 with
Pillow and NumPy, DejaVu Sans, Sans Mono and Serif fonts, and FFmpeg
with the `libx264` encoder on your path.

```bash
bash scripts/analysis/record_cowpens.sh
```

The [recording script](../../../scripts/analysis/record_cowpens.sh)
uses the [reference build](../../../scripts/analysis/replay_cli.sh) at
`3792731`, cached in `target/replay`. The recent change to evasion
alters Rifle Company 2 at 07:15:54, before the comparison starts.
The films and scores below describe the archived experiment. To use an
existing build of that revision, set `BSIM` to its executable.
The script prints the directory it keeps under `TMPDIR` or `/tmp`. It retains three
recordings and two videos. Open `OUT.mp4` first, then `ROUTE.mp4`. Both
render the simulated companies from the CLI snapshots on the scenario
terrain. The [first renderer](../../../scripts/analysis/cowpens_replay.py) checks
that the recordings agree before the decision and that the orders and
rally match the captions. Each advancing frame shows two simulated
seconds at 40× speed. Pauses hold a single frame. Trails cover up to
70 seconds. The films use the recorded cells and live skirmisher dots.
See the [geometry checks and remaining rank overlap](movement_review.md#cowpens).

## Follow one company

At **07:22:58**, four companies have re-formed near y = 740. Their nearest
enemy gap is about 189 m. [Virginia left](virginia_pursuit.md) is still
returning from pursuit. Its fitted rectangle is just 2.6 m from that of
British Legion infantry 2. The 5× inset shows the cells inside these
rectangles at the same physical proportions as the overview. Only
panel A counts that gap toward the 27 m threshold. At 07:23 A orders an
attack while B waits.

Maryland/Delaware Continentals 2 (ID 10) covers about 113 m during the
withdrawal in both panels. From 07:22:58 to 07:31 its recorded path in A
totals 413 m, from y = 742.4 to y = 1152.5. In B it stays in place.
Across the full clip its longest two-second step is 2.62 m in both panels.
The revised rule prevents the early attack in this run.
The coordinated countercharge remains absent when the clip ends.

## Check the jump at 07:29:10

Use the retained directory printed above in place of the example.
The [centroid audit](../../../scripts/analysis/centroid_audit.py) needs
only Python’s standard library and the adjacent `position_trace.py`.

```bash
work=/tmp/cowpens-replay.XXXXXXXX
for tag in LINE REVISED; do
  python3 -B scripts/analysis/centroid_audit.py "$work/$tag.json" \
    --snap "$work/$tag.snap" --cmd howard --top 5
done
```

From 07:29:08 to 07:29:10 Virginia right 1 (ID 12) changes from
`Routing` to `Rallying` well outside the view. Its 78 men count toward
Howard’s centre again. Both snapshots still list all six companies.

| Panel | Centre shift | Largest company movement | Entered |
|---|---:|---:|---:|
| A · LINE | 121.32 m | 1.94 m | 12 |
| B · REVISED | 70.85 m | 0.00 m | 12 |

The audit ranks consecutive samples by centre movement minus the largest
displacement of any company present at both times, including fugitives.
`Entered` and `Left` track membership in the fighting force. Changes in
strength and rounding can also move the centre. When no fighters remain,
the recorded centre can follow fugitives. Their departures do not count as
fighters leaving. Add `--json` for elapsed seconds and unrounded distances.

## The return from pursuit

In `ROUTE.mp4` the left panel is the previous video's right panel
(`REVISED`). On the right, `TRIAL` changes only `route_march_k` from
1 to 2. The [renderer](../../../scripts/analysis/cowpens_route.py) verifies
the divergence, orders, contact, rout, group movement and final losses.
The trail marks company 3 of the 1/71st (ID 27). Playback speeds up from
40× to 200× between 07:35 and 07:50. Each fast frame spans ten simulated
seconds. The underlying snapshots remain two seconds apart.

| Clock | What the company records establish |
|---|---|
| 07:25:42 | Pursuit ends. The paths first diverge. The default restores the approach waypoint even though the company has already gone past its objective. |
| 07:28:30 | In the trial Howard orders an attack. Six seconds later ID 27 makes contact with Virginia right 2 (ID 13). |
| 07:33:12 | The default company has travelled 483 m back to within 2 m of the waypoint. The trial company is still in contact at the line. |
| 07:35 and 07:50 | All four re-formed companies identify ID 27 on the flank. IDs 9, 10 and 11 are idle with friendly companies between them and that foe. |
| 07:50:58 | ID 27 starts to rout in the trial. No further attack order arrives. |
| 07:51:32 | Three of the four companies are first more than 10 m south of their own positions at the attack order, a delay of 23 min 2 s. IDs 9, 10 and 13 are pursuing. ID 11 is moving. |
| 07:55:14 | Virginia right 2 briefly catches the fleeing British company. They touch for a single two-second tick. |

The 10 m threshold merely distinguishes motion from small adjustments.
It is an unscored diagnostic. [Morgan and Howard](cowpens_source_check.md)
describe re-forming, firing and charging. They supply no such distance
test or exact clock for this particular British company's flight.

Between the order and the rout, IDs 10 and 11 are idle in 672 and 645
of 675 samples respectively. In the two snapshots above, the path to ID 27
runs along the American rank. ID 13 screens 9, 9 screens 10 and 10 screens
11. This matches the [obstruction check](../../../crates/sim/src/tactics.rs)
in `decide_attack`. The recording lacks the exact branch taken. A controlled
fixture should separate choosing an obstructed opponent on the flank from
waiting behind a friend directly ahead. Keep the protection against
crossing friendly ranks.

### Why the contact score passed

The last frame compares the complete 07:50–08:00 window with the
[`engaged` calculation](../../../crates/sim/src/fidelity.rs). All 31
matching two-second samples in the trial are a single pair (13 and 27).
The first 30 samples run from 07:50:00 through 07:50:58. The final one
is at 07:55:14. The judge credits the entire minute containing each
contact and allows a lull up to 180 s from the last touch.

| Observed | Credited interval | Seconds |
|---|---|---:|
| Fight already underway at the start | 07:50:00–07:53:58 | 238 |
| One tick against a fleeing opponent | 07:55:00–07:58:14 | 194 |

That is 7.2 minutes of engagement credit. With an eight-minute uncertainty,
the timing error is (10 − 7.2) / 8 = 0.35 and the check passes. This is an
allowance for gaps in a fight. Using it as evidence of a coordinated advance
would reward a pursuit too. Track the participants and their actions
separately before changing either the global lull rule or the source weights.

### Comparing complete runs

The [experimental rule](../../../crates/sim/src/command.rs) applies when a
fresh enemy is nearby at the end of pursuit. It considers only an existing,
delivered attack to a fixed location via one waypoint. The pursuer must be
past the objective along the final leg, within one leg length of it, with
passable ground to its own slot. Siblings keep their routes. The
[small tests](../../../crates/sim/tests/pursuit_waypoint.rs) exercise the
decision independently of the battle.

| Cowpens, seeds 1–4 | Default | Trial |
|---|---:|---:|
| Mean historical-v3.1 score | 73.48 | 73.08 |
| American wins | 4 | 4 |
| Every-tick violations | 0 | 0 |
| Bayonet-window contact passes | 2 | 3 |
| Howard position passes at 07:55 | 2 | 3 |
| Washington flank observations available | 4 | 3 |
| Seed 2 US losses at battle end | 10.5% | 21.4% |
| Seed 2 British break | 08:00:30 | 08:11:00 |

The seed 2 score fell from 74.94 to 73.34, accounting for the entire
four-seed mean change to rounding. Loss estimates cost 0.671 points on
average. Contact recovered 0.230 points, physical checks 0.024 and
disposition 0.016. The separate cavalry sequence remains missing on all
four seeds. The rule stays **off by default**. Nine of 240 scripted attacks
have a single waypoint and a fixed destination across Austerlitz, Cowpens,
Gaugamela and Waterloo. Only Cowpens has been replayed with this option.
An approach can encode a required crossing or a flanking route.

To repeat the original comparison with the reference CLI, use a fresh directory
for output and keep both reports on the same scoring version.

```bash
work=$(mktemp -d)
cli=$(bash scripts/analysis/replay_cli.sh)
unset BSIM_TUNE
export RAYON_NUM_THREADS=1 BSIM_EVAL_INV=1
"$cli" eval scenarios/cowpens.json --runs 4 --json > "$work/default.json"
BSIM_TUNE='{"route_march_k":2}' "$cli" eval scenarios/cowpens.json --runs 4 --json > "$work/trial.json"
python3 scripts/analysis/fidelity_report.py "$work/trial.json" --vs "$work/default.json" --real-only
```
