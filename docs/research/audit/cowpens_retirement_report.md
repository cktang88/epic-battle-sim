# Cowpens rifle companies retiring onto one point

The [fidelity log](fidelity_log.md) records 77.7 → 69.2 across seeds 1–4 between
`89a99a5` and `08b5798`. The largest step is the introduction of `skirm_retire_k`
in `f6ce672`. It exposes a pre-existing order-distribution error. The first three
rifle companies to finish their ordered withdrawal stand on the same ground and
respond to the same opening in Pickens' line.

## Paired runs

The replay used the unmodified `492e49d` release CLI, `scenarios/cowpens.json`, and the
`fidelity` field of `eval --runs 1 --seed0 N --json` with N from 0 through 3. The
scenario and simulator match `08b5798`. Restoring the earlier switch settings
reproduces both logged means at the published precision. This is a switch replay.
It retains the later direct fixes to the defile flag, rally hold and weather
interpolation. Cowpens has no weather series.

| Cumulative settings | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Mean | US wins |
|---|---:|---:|---:|---:|---:|---:|
| Earlier defaults | 78.66 | 78.06 | 79.88 | 74.26 | 77.72 | 4 |
| Through `turn_commit_k` | 79.29 | 80.94 | 79.64 | 76.92 | 79.20 | 4 |
| Add `obj_next_k` | 79.29 | 80.94 | 79.64 | 76.92 | 79.20 | 4 |
| Add `skirm_retire_k` | 76.49 | 72.87 | 53.03 | 75.29 | 69.42 | 3 |
| Add `wedge_depth_k` | 76.54 | 72.87 | 53.95 | 75.29 | 69.66 | 3 |
| Add `flee_clear_k` and `map_edge_k` (later defaults) | 73.08 | 70.28 | 60.31 | 73.30 | 69.24 | 3 |
| Later defaults with just `skirm_retire_k` off | 74.63 | 77.77 | 70.45 | 76.23 | 74.77 | 4 |

To reproduce the earlier settings, set `BSIM_TUNE` to the following JSON. Remove
keys from the left to restore the later settings in order. The second row removes
the first four keys together.

```json
{"strike_room_k":0,"router_geo_k":1,"sup_pass_k":0,"turn_commit_k":0,"obj_next_k":0,"skirm_retire_k":0,"wedge_depth_k":0,"flee_clear_k":0,"map_edge_k":0}
```

The last two rows isolate a 5.53-point difference at the final settings. The
9.77-point difference when the rule landed depends on the other switches.
Four seeds diagnose this sample and give limited evidence about other seeds.

## First divergence on seed 3

Run the unmodified `492e49d` CLI with time in seconds from 06:45. The same initial
divergence appears at the final settings when toggling only `skirm_retire_k`.

```sh
for k in 0 1
do
  BSIM_TUNE="{\"skirm_retire_k\":$k,\"wedge_depth_k\":0,\"flee_clear_k\":0,\"map_edge_k\":0}" \
    battlesim run scenarios/cowpens.json --seed 3 --events --snap "cowpens-$k.jsonl" --snap-every 10
done
```

* At 706–714 s all four rifle companies complete their ordered volley and retire.
  At 962 s the first three are back on Hold and firing. Their centres are at
  x 1197.7, 1199.5 and 1200.6, y 961–962. Each company has a 153 m frontage.
  All received the same destination (1200, 960). The two central militia
  battalions at y 990 leave a gap from x 1170 to 1230 directly ahead of them.
* At 972 s, the first differing snapshot, the old rule still has those three
  companies firing. With the new rule all three evade towards x 1128, y 865–866.
  British Legion infantry 3 switches from Rifle coy 3 to Militia bn 3. By
  1202 s the three companies are stacked again around (1089, 718).
  Both `k_rifles_fire` and `k_militia_volleys` pass in both runs. The changes
  for spent skirmishers and interrupted withdrawals do not address this case.
  The companies still have ammunition and have completed their withdrawal.
* Militia bn 2 breaks at 1146 s with the old rule. With the new rule it holds
  through a clash at 1246 s and breaks at 1336 s. Two Maryland/Delaware companies
  break by 1488 s instead of one. The American army breaks at 2460 s, where
  previously the British broke at 4620 s. The change in `br_breaks`, `us_win`,
  `rise_held` and `howard_holds` costs 14.73 points on this seed. With the later
  defaults the American break moves to 3450 s.

## Fix and evidence

[NPS Unit 6 and the conduct review](../conduct/cowpens.md) §§3.2, 4.2–4.3 place
the screen's withdrawal on Pickens' line after firing. The sources give no exact
lateral intervals on arrival. Those come from the deployment already ordered.
In `command.rs`, translate each assigned slot by the distance and direction
from the order target to the command's second station. Apply the same rule to
subcommands as the order passes down the tree. A single body's destination,
waypoints, volley count and the skirmisher rule are unchanged. The only training
orders using `retire_to` are the rifle and militia lines at Cowpens.

`crates/sim/tests/retire_slots.rs` exercises a pair of rifle companies, a single
company, and the order delegated to both subcommands together. Before the fix the
first company received x 750 instead of 700 in the pair and 750 instead of 650
under the parent order. The single-company control passed. After the change all
three tests pass, including arrival with a clear interval and returning to the
original slot after moving away.

## Validation in the shared workspace

The paired builds at `c786402` and `62f8523` include the same changes to routing,
skirmisher withdrawal, fugitive clearance, cavalry recall, cell occupancy and
order delivery. Only the second adds the retirement slots. These builds therefore
have a different baseline from the switch replay above. The first used the release
profile and the second used `fastrel`. Both ran the same four seeds with
`BSIM_EVAL_INV=1 BSIM_EVAL_RUNS=1`.

| Seed | Fidelity before | After | Skirmisher overlap before (body-min) | After |
|---|---:|---:|---:|---:|
| 1 | 71.46 | 73.24 | 14 | 6 |
| 2 | 70.11 | 72.42 | 86 | 15 |
| 3 | 79.70 | 71.82 | 21 | 28 |
| 4 | 76.45 | 75.39 | 18 | 17 |
| Mean | 74.43 | 73.22 | 34.75 | 16.50 |

All eight runs have zero invariant violations and an American win. The
`skirm_own` counter measures overlap with formed friends. The direct check
for rifle companies piling onto *each other* is the seed 3 snapshot. By 882 s
all four companies are on Hold at x 952.5, 1117.5, 1282.5, 1447.5 and y
960.8–962.8. They retain their original 165 m centre spacing at 972 s. The
militia battalions later receive x 1205, 1375, 1545 and 1715 at y 690,
preserving the ordered centre (1460, 690).

The largest remaining score change is on seed 3. Howard's centre is at
(1110, 1074) at 07:35 and (962, 1531) at 07:55. The two Howard position
checks cost an additional 4.17 points combined and `howard_holds` loses 2.86. The 17th
Light Dragoons break before contact with McCall at 07:17 (1940 s). The
prior run's melee at 07:19 disappears, losing another 2.67. Meanwhile
`k_line_howard` improves from 0 to 8 of 18 minutes and `k_bayonet` from
0 to 6 of 11. The four-seed comparison establishes the spacing correction
and leaves the long-run score effect uncertain.

## Why the 08:00 rout check fails on seed 3

Reproduce at `62f8523` with the order log and a minute trace.

```sh
BSIM_ORDLOG=1 battlesim run scenarios/cowpens.json --seed 3 --events \
  --trace howard --every 60 --snap late.jsonl --snap-every 30
```

Howard's formation has already split before the order to withdraw. While
holding, Maryland/Delaware 3 breaks ranks to pursue at 1456 s and the Virginia
left follows at 1566 s. At 2372 s both are beyond y 1370 and a rallied company
is back at y 220. The order at 2380 s preserves this spread. The attack on
`brline` at 2530 s tracks its centre at (994, 1291), even though the company
engaged locally is at (1173, 716). When that company routs, the next retarget
at 2620 s follows the rallied 7th Foot at (849, 1753). This accounts for the
displacement before the British army breaks at 3480 s.

The later `howard_holds` failure is a measurement problem. At 4360 s Maryland/
Delaware 2 pursues the left Legion dragoons. At 4472 s the company is steady
with 92 men out of 97. Its quarry is at y 2396 on the 2400 m map. The company
goes off the map in pursuit and is back by 4862 s, still steady with 92 men.
No Howard company routs at 08:00. All three present at the check are steady.

`CheckTest::Routs` reads the first minute where `cmd_routing_frac` reaches
0.5. This measure divides the men still fighting by the starting strength
represented on the field, then subtracts that ratio from one. It includes the
two earlier broken companies now marked Gone, but temporarily removes a
pursuer from both sums (`movement.rs::flee_off_pursuit`, `world.rs::cmd_routing_frac`).
Using rounded snapshot counts, the share jumps from 1 − 337/591 ≈ 43% to
1 − 246/494 ≈ 50.2%. A temporary absence can therefore fail a permanent
“never routs” checkpoint.

### Correcting command strength during a pursuit

A standalone assertion using the two equal companies from the `screen()`
fixture in `retire_slots.rs` reproduced the same jump without stepping the
simulation. Mark the first company Broken and leave the second Steady.
Measure `cmd_routing_frac`, `cmd_fled_frac` and `cmd_beaten_frac` at each step.
All three gave the same values.

| Second company | `present` | `off_until` | Before | After |
|---|---|---:|---:|---:|
| On the field | true | 0 | 0.5 | 0.5 |
| Unarrived control | false | 0 | 1 | 1 |
| Temporarily pursuing off the field | false | 600 | 1 | 0.5 |
| Returned | true | 0 | 0.5 | 0.5 |

The correction uses the pending return set by `flee_off_pursuit`. A company
with `present = false` and `off_until > 0` that is neither fleeing nor out
remains part of command strength. Its surviving men still contribute, so its
earlier losses also remain visible. An unarrived company starts with no return
time. Fugitives that escape, units that leave by order and troops that embark
keep their existing Gone accounting.

The history used by `Routs` and `RearShed` and the scripted peak beaten share
now use the corrected counts. `StrengthBelow`, leader flight, recall and
pursuit gates read those same measures. The separate army count already kept
pursuers until their due time. Under `army_count_k` it now keeps them while
waiting for clear ground to return. On-field strength, contact, command
position and reserve availability still require physical presence.

The five tests in `crates/sim/tests/pursuit_strength.rs` cover losses among
pursuers, all four `routed_k` settings, the peak and history, permanent
departures, the old army count and a blocked return. An additional standalone
check tracked a scheduled reinforcement at 60 s. It stayed out of the count
while queued for entry and joined on the next tick when the ground was clear.

### Seed 3 after the correction

Run the default configuration with the seed offset set to 2 for seed 3.

```sh
BSIM_EVAL_INV=1 BSIM_EVAL_RUNS=1 RAYON_NUM_THREADS=1 \
  battlesim eval scenarios/cowpens.json --runs 1 --seed0 2 --json
```

| Build | `howard_holds` | Points lost | Fidelity |
|---|---|---:|---:|
| `62f8523` | at 08:00 (expected not in start-end) | 2.857143 | 71.818016 |
| `42b9bed` | never (expected not in start-end) | 0 | 74.675163 |

The other 39 checkpoint records matched exactly. The Americans won both
runs, the British broke at 3480 s, and neither run recorded a hard violation
or invariant failure. The later release combines the pursuit correction
(`9b1d8b7`), the fugitive crossing check and an opt-in charge cooldown.
This single-seed comparison verifies the checkpoint on the combined build.
The focused tests isolate the change in command strength.

## Why two of Howard's companies stayed away before the withdrawal

The same seed 3 trace at `62f8523` shows a separate movement problem. The
initial pursuits at 1456 and 1566 s are explicit breaks of discipline in
`World::decide`. Each company then comes back under its standing Hold order.
The order times change to 1756 and 1922 s respectively. The table uses
every 30-second snapshot from the first observed return to Hold through
the last sample before the order to withdraw.

| Company | Samples (s) | Position (m) | Goal (m) | Short of goal | Gap to target | Ammo shown |
|---|---|---|---|---:|---:|---:|
| Maryland/Delaware 3 | 21 from 1772–2372 | (1321.8, 1376.7) | (1253, 850) | 531 m | 92–94 m | 0.9 |
| Virginia left | 16 from 1922–2372 | (1363.2, 1403.9) | (1294, 789) | 619 m | 89–92 m | 1.0 |

Neither position changes. Both report `Firing` at British element 24
throughout. The ammunition field rounds to tenths. The stronger evidence
is the distance. Both companies use `continental_line`, with orders to
hold fire until 60 m. Even the effective range used to reply under losses
is below these gaps. Perception can select a target farther away.
`decide` treated that selection alone as cause to halt, movement stopped
a firing body, and `compute_fire` withheld the shot.

The fix lets a company continue its march to a Hold station when the same
fire discipline check bars the shot. It applies to infantry of a
non-skirmisher unit type under a Hold order with `hold_march_k` enabled.
It preserves close defensive fire, including the exception for a nearby
mounted threat. Run `cargo test -p battlesim --test hold_return` for the
six cases in [the fixture](../../../crates/sim/tests/hold_return.rs).
The returning company was stuck 530 m from its station before the fix.
It now closes the distance over 40 s. The controls cover a company already
at its station, a close opponent and a mounted opponent.

[The conduct review](../conduct/cowpens.md) §4.6 describes an orderly
withdrawal. A further replay should check the spread at 2380 s before
changing how the withdrawal is distributed. In the old trace the order
translates the existing arrangement, sending the rallied Virginia right
company from around y 220 toward y 72 while the two pursuers receive goals
at y 1242 and 1273. The fixture establishes the return behavior only.
The effect on the later deployment and fidelity remains unmeasured.

### While a replacement order is being processed

The earlier seed 3 trace at `492e49d` with its default switches shows
why the company's own order matters. Pickens received an Attack order
at 3034 s. Its processing delay lasted until 3214 s. In the 38 samples
before receipt (2662–3032 s) and the 18 during processing (3042–3212 s),
Militia bn 3 still had the Hold goal assigned at 2656 s. It stood at
(1389.1, 1399.4), about 424 m from that goal at (1284, 989). Its target
was element 24 at a gap of 90 m, outside even its extended reply range.
At 3222 s its local order was Attack and the company was moving.

`set_order` immediately replaces the command's order record.
`execute_orders` distributes the new instructions once they are ready.
Checking the command's new order kind during that interval would stop
a company still returning under its previous Hold. While distribution
is pending, the return check therefore requires local Hold mode with
the assigned slot as the current goal. The final two tests cover movement
during processing, handover at the ready time and a local Rally control.
These archived samples establish the handover timing on the old build.
The corrected return can change the company's path well before 3034 s.
