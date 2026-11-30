# Deployment, formation choice and facing: Austerlitz 09:30 deep dive

Patch: `/tmp/claude-0/deploy.diff`, against main c95e3c8. It is not committed and the worktrees are removed. It adds six Tuning switches, all defaulting to 0. With `{}` the output is byte-identical to c95e3c8: I checked the Austerlitz seed-1 `--snap` with `cmp`.

The patch also contains:
- doctrine fields `fire_formation` and `assault_formation`, set on the three Napoleonic presets;
- a new preset `french_1805`, which no scenario uses unless chosen.

A/B ran on the pod with `podab.sh`: whole suite, 4 seeds, extended only when unclear. Fidelity numbers are closeness points; "sum" is the sum over the 15 real battles.

## Recommendation

| switch | what | verdict | adopt? |
|---|---|---|---|
| `arrive_inside_k` | keep arriving commands on the map | +5.4 at 24 seeds (Austerlitz +4.2, Waterloo +1.1, rest 0); unclear but positive at every stage (+1.5, +4.6, +5.2, +5.4). It is a bug fix. | **yes** |
| `deploy_k` | doctrine-driven column / line / assault formation | **+4.3 at 24 seeds**, unclear (Austerlitz +4.7, Waterloo −0.4, all others 0; stages −4.1, −2.7, then +4.3 at 24) | **yes, can be adopted.** Neutral to positive on score, more realistic (below); it only acts where a doctrine sets the fields. |
| `slot_width_k` | space line slots by the frontage of the ordered formation | −5.4 at 24 seeds, unclear (Cynoscephalae −4.0, Waterloo −1.8, Austerlitz +0.4) | not yet. It is correct geometry; the Cynoscephalae phalanx loses its stacking. |
| `face_k` | change of front to a threat | **WORSE**, −24.0 at 8 seeds (Cannae −9.6, Leuctra −5.9, Waterloo −4.4, Cowpens −3.3) | no; see 4 |
| `spawn_fit_k` | fit frontage to the slot at t=0 (deepen) | **WORSE**, −18.7 at 8 seeds (Thermopylae −11, Leuctra −6.1, Hydaspes −5) | no; fix the scenarios instead |
| combo deploy+face+arrive | | **WORSE**, −21.6 at 8 seeds (Cannae −9.6, Leuctra −5.9, Cowpens −3.3, Gaugamela −3.2) | no, because of face_k |

**Flip `arrive_inside_k` and `deploy_k` to 1.** Keep `face_k`, `spawn_fit_k` and `slot_width_k` off until the follow-ups below are done.

## 1. "Never deploys to line": root cause

Measured at Austerlitz 09:30, seed 1, base: 200 of 209 infantry bodies are in column. Every Melee (42), Firing (5) and Charging (6) body is in column; only 5 are in line3.

There are two causes.

**(a) Formation is never chosen by situation.** It changes only by an order (`apply_to_element`) or by the auto-square reaction (tactics.rs:1013). Nothing deploys a column to fire, and nothing re-forms it to move.

**(b) Both armies have the `shock` doctrine.** The presets are `french_column_assault` and `russian_1805`, so neither army ever chooses to fire. The 5 Firing columns are only charges that faltered ("they halt and open fire", combat.rs:1229) and Wavering bodies.

The sources say the French did not fight this way at Austerlitz:
- Sigler (*Napoleonic Scholarship* 4, 2011, pp. 55-63): "General Morand's 10th Léger, deployed in line"; "Thiébault's brigade marched up ... in a line of battalion attack columns".
- warhistory.org (2019), after Thiébault and the Austrian official account: the Austrian battalions "engaged the 36ème in a firefight, halting an enemy advance with volley fire"; Saint-Hilaire "ordered the French line forward, in what turned out to be the decisive charge".
- Waterloo-period general practice (march_and_deployment.md S9): "it was more common to halt, deploy into line and decide the contest with firepower".

### Fix `deploy_k` (tactics.rs `deploy_choice`)

Two doctrine fields drive it:
- `fire_formation`: line3 for French and Russian, line2 for British 1815;
- `assault_formation`: column. A body ordered into a deep column of its own (d'Erlon's mass_column) assaults in that column.

The rules:
- **Firing → fire formation.** The exception is inside `inf_charge_dist`, where a halted column fires as it stands. Dundas 1788 (D4): "if once the operation is begun, the line must be completely formed before any other movement can commence".
- **Attack, Moving or Idle within deploying distance:**
  - Shock style → assault formation;
  - Fire or FireThenCharge style → fire formation.
- **Hold, Bombard or Rally with foot within deploying distance → fire formation.** Not against horse: the square reaction is unchanged and has priority, and nothing deploys while `threat_cav` < 400 m.
- **Deploying distance (formula):** d ≤ max(own fire range, enemy foot's effective range) + v_close × t_change. Here t_change is the existing formation-change time, now `World::form_change_s`.
- **Back to the ordered (manoeuvre) column only when re-forming twice pays for itself (formula):** (d − reach)(1/v_line − 1/v_column) > 2 t_change, using the formations' `speed`. This removed a column↔line oscillation in the first version (209 changes per Waterloo run fell to 54).
- **Room to deploy.** A column deploys only if the line it would become does not overlap a friend abreast. The 1791 interval is "huit toises" (15.6 m) between battalions (drill_manuals_1791_1792.md F1, Titre I). The deploying distance is the precondition. Without room the column stays a column beside the deployed battalions, so the ordre mixte arises from the ground rather than from a script. This check removed the overlap that an earlier version created: Austerlitz overlap went 34.7 → 42.1 without the check and 33.6 with it.

### The doctrine itself

Doctrine data is not a Tuning switch, so I did not change the scenario. The new preset `french_1805` (fire_then_charge, sourced above) is a one-line proposal: Austerlitz side `fr` doctrine `{"preset":"french_1805"}`. Pod results at 4 seeds, Austerlitz:

| variant | fidelity |
|---|---|
| base | 84.7 |
| french_1805, switches off | 83.9-84.4 |
| french_1805 + deploy_k | 77.9 |

Checkpoints, base → french_1805 + deploy:

| checkpoint | pass rate | closeness |
|---|---|---|
| pratzen_taken | 0 → 50% | |
| pratzen_held | 50 → 75% | |
| col4_counter | 75 → 100% | |
| guard_cav_routed | 75 → 100% | |
| loss_french | | 0.77 → 0.59 |
| ratio | 50 → 0% | |
| allies_break | 100 → 75% | |

So the Pratzen fight becomes right, but a firefight costs the French more than a bayonet rush does in this engine. The missing piece is the fire-lethality and morale balance of a line-versus-line firefight, not formation choice. I do not recommend adopting `french_1805` until that is looked at.

### Formation counts by action

Infantry bodies at Austerlitz 09:30, seed 1:

| action | base | all switches | french_1805 + all switches |
|---|---|---|---|
| Melee | 42 column | 45 column, 1 line3 | 22 column, **10 line3** |
| Firing | 5 column | 3 column, 1 square | 8 column, **7 line3**, 1 square |
| Charging | 6 column | 5 column | 6 column, 1 line3 |
| Idle | 54 column, 3 line3, 3 skirmish | 66 column, 3 line3 | 70 column, 3 line3 |
| Moving | 88 column, 1 square | 74 column | 66 column, 1 line3 |
| **Total** | 200 column / 5 line3 | 198 / 7 | 178 / **25** |

Waterloo 15:00, seed 1:

| action | base | all switches |
|---|---|---|
| Firing | 3 column, 2 line3, 4 square | **0 column, 5 line3**, 0 square |
| Melee | 1 column, 2 mass_column, 1 line3, 4 line2, 1 square | 3 column |
| Idle | 40 column, 46 line3, 28 line2 | 29 column, 45 line3, 33 line2, 1 square |
| Moving | 5 column, 2 mass_column, 1 line2 | 10 column, 1 line3, 1 square |
| **Total** | 55 column, 51 line3, 34 line2, 8 square, 6 mass_column | 52 column, 55 line3, 35 line2, 5 square, 2 mass_column |

### Waterloo cost of deploy_k

Waterloo moved −6.2 and −5.2 at 4 seeds, but only −0.4 at 24 seeds (final version), so it is mostly noise. Checkpoints at 4 seeds:

| checkpoint | pass rate |
|---|---|
| derlon_mid_slope | 25 → 0% |
| picton_killed | 25 → 0% |
| hougoumont_held | 25 → 0% |
| lhs_holds_midday | 25 → 50% |
| loss_prussians | 75 → 100% |

French battalions that falter deploy, fire, then re-form the assault column, and the cycle costs them minutes. Deployment time is unsourced: neither the 1791 text nor Dundas gives one (drill_manuals_1791_1792.md, gap). So the cost rests on the old `change_s` (line3 180 s), which is an unsourced prior and the first thing to revisit.

## 2. Stray battalions (33e Ligne 2/2, 111e Ligne 2/2)

This is a bug, not march order or a jam. `arrivals()` (command.rs) shifts the arriving command so that its centroid sits on `entry` (y = 11450). The march-column layout put each brigade's 4th battalion at y = 11555, beyond the 11500 m map. Off the map `move_cost` = 999, so every step is refused and the body stands "Moving" with v = 0 all day. A `--trace` shows pos (3300, 11555), v 0.00 from 07:20 on.

**Fix `arrive_inside_k`:** shift the whole arriving layout back inside the map by its overshoot. With it, all 8 battalions reach x = 4150 by 09:30.

The exact 33 m stacking has a second bug. Kister's and Lochet's line-of-columns slots were computed from their width in *march* formation (4 m) at the moment the order arrived, plus `gap` 30. That gives 34 m centres for 36 m columns, so the columns stood inside each other.

**Fix `slot_width_k`:** slots use the frontage of the formation the order gives (`World::width_in`). Spacing becomes 66 m.

## 3. "Too regular"

The uniformity is scenario-authored:
- St-Hilaire's battalions are placed by hand at x = 3550, 3640, 3730 and so on, exactly 90 m apart;
- arriving brigades get `deploy: line, gap: 30`;
- slots are exact.

Regulation intervals were exact on the drill ground. The 1791 interval is 8 toises (15.6 m) between battalions in line, and battalion columns stand at deploying distance. Irregularity should emerge from ground and fighting, not from noise. I add no jitter: that would be a constant standing in for terrain.

Sourced deployment proposed for St-Hilaire, not applied:
- **Morand's 10e Léger** in line, with battalion centres 104 m (line3 frontage of 520 men) + 15.6 m ≈ 120 m apart.
- **Thiébault's brigade** in a line of battalion columns at the same 120 m deploying intervals, about 150 m behind (Sigler: "the first regiment ... in line; the second in closed battalion column, behind the first"; regimental column battalions about 50 m apart).

With the present 90 m spacing a line3 battalion (104 m) cannot deploy beside a neighbour. The room rule then keeps alternate battalions in column, which is an ordre mixte.

## 4. Column footprint

Sim column (520 men): 58 files × 0.65 m = 37.6 m wide, 9 ranks × 1.0 m = 9 m deep.

1791 Règlement closed column of divisions (art. 80-83; drill_manuals_1791_1792.md F1): 3 ranks per division and divisions "séparées entre elles par un intervalle de trois pas" (1.95 m).

| organisation | divisions | frontage | depth |
|---|---|---|---|
| 1808, 6 companies | 3 | 37.6 m | ≈ 9.3 m |
| 1805, 9 companies (Sigler) | 4 | ≈ 28 m | 12 ranks ≈ 13.7 m |

- The sim footprint matches the 1808 column. For 1805 it is about 25% too wide and too shallow. Sigler's "approximately fifty by twenty-five meters" block includes officers and file-closers.
- **A column of divisions *is* wider than deep.** The realism audit's `shape` flag (column wider than deep) is wrong for `column`. It is right only for `march`, the column of route by files. Austerlitz shape 161 → 160, Waterloo 69 → 65.
- Austrian and Russian 1805 column dimensions: not found [U]. Duffy and Goetz were not read.

Not changed. The proposal is a 12-rank `column_1805` formation for the 9-company French battalion.

## 5. "So spread out"

The positions at 09:30 (seed 1, base, command centroids) match the sources:

| command | sim at 09:30 | source |
|---|---|---|
| St-Hilaire | (5095, 5984), in contact on the Pratzen with Kollowrath (5295, 5956) and Miloradovich | checkpoint soult_contact 08:50-10:00 |
| Vandamme | (5658, 5180), engaged | |
| Legrand | (4098, 7821), at Telnitz / Sokolnitz, idle | |
| Allied columns 1-3 | x 4378-4600, in the Goldbach valley | |
| Friant | (3950, 9338), engaged | Davout arriving |
| Bagration, Lannes | north, moving | |
| Guard | idle at (3324, 5376) | in reserve until about 11:30-13:00 |

The front really ran some 9 km, from the Santon to Telnitz, so 57% of men within 500 m of an enemy is plausible. The impression of "spread out, not near the front" came from:
- the 2 stuck battalions (fixed);
- reserves correctly standing in column 1-3 km back.

## 6. Facing ("turned at random angles")

Root cause: an Idle body keeps the `goal_facing` of its last order (movement.rs stationary branch). Only a Hold body wheels toward an enemy, and only one within 250 m and within 1.6 rad of its order.

**`face_k`** (tactics.rs `change_front`) is the changement de front: 1791 Titre IV 5e partie art. 11 and Titre V art. 10 (perpendicular and oblique, on a wing or the centre); Dundas 1788 refusing a wing; Xenophon Lak. Pol. 11; Caesar BG 1.25.

**Threat test (formula):** gap < reach + v_close × t_turn, where t_turn = angle / existing wheeling rate.
- An enemy standing off is a threat only by its fire, and only to men who can reply. That rule keeps the enfilade test at 98.4.
- Its charge counts only once it is observably closing (> 0.3 m/s).

**No turn when:**
- the enemy is already across the body's own frontage (that is the line's to fight);
- a neighbour in line covers that side (interval ≤ own width);
- a threat across the frontage pins the body (Polybius 18.26.4; second_front_phalanx stays at 100).

A body on a Move order halts and forms front only against an enemy closing on it or within charge distance. Bodies attacking press on.

**Effect** (seed 1, all snapshots, median facing error and % of bodies more than 45° off the bearing to the nearest enemy):

| battle | Idle <200 m | Idle 200-500 m | Firing <200 m |
|---|---|---|---|
| Austerlitz | 61° / 56% → **16° / 26%** | 35° / 39% → 37° / 41% | 2° / 10% → 4° / 8% |
| Waterloo | 30° / 48% → **6° / 21%** | 22° / 29% → 21° / 26% | 1° / 17% → 1° / 12% |
| Cannae | 4° / 16% → 4° / 17% | 10° / 22% → 18° / 27% | |
| Hastings | 7° / 11% → 8° / 17% | | Moving 200-500 m: 9° / 34% → 6° / 19% |

- Moving <200 m is unchanged (Austerlitz 81° → 75-77°). These are Attack-mode bodies marching on their own objective, which by design are not turned.
- Realism audit `face_pct` (formed bodies within 400 m facing more than 60° away), base → all: Austerlitz 31.5 → 24.4, Waterloo 24.1 → 19.2, Cannae 12.5 → 12.8, Hastings 15.2 → 15.3.

**Why it scores worse.** At Cannae (−9.6 at 8 seeds) the end bodies of Hannibal's Iberian and Gallic crescent change front toward the Roman/Allied horse fighting on the wing. That horse is 250-360 m away and drifting toward them at 1.5-6 m/s, so the threat test fires (2,647 front events in seed 1, mostly on Iberians E and Gauls E at 20-65 min). Physically defensible, but the infantry centre then no longer meets the Romans square.

Proposed refinement, not tested: a horse threat to foot needs v_close above a trot, the formed approach of a charge (a sourced horse gait, horses.md). Cavalry milling in a cavalry fight would then not count.

## 7. Overlap at t = 0 (`spawn_fit_k`) and realism audit

`spawn_fit_k`: bodies placed abreast closer than their frontages need each take a proportional share of the spacing and stand deeper.
- t = 0 friendly overlaps: Waterloo 19 → 3 (the 3 left are limbered French batteries among d'Erlon's columns); Zama 28 → 19 (elephant lines, whose footprint is per beast and not deepened).
- It is WORSE: −18.7 at 8 seeds. The ancient battles (Thermopylae, Leuctra) rely on stacked bodies for depth, as the line_room_k report found.
- Recommendation: re-space the Waterloo Guard and cavalry lines in the scenario with sourced intervals, rather than an engine rule.

Realism audit (seed 1, `--every=60`), base → all switches:

| battle | overlap | xcross | shape | face_pct |
|---|---|---|---|---|
| Austerlitz | 34.7 → 33.6 | 12.8 → 13.4 | 161 → 160 | 31.5 → 24.4 |
| Waterloo | 22.9 → 24.0 | 5.4 → 8.1 | 69 → 65 | 24.1 → 19.2 |
| Cannae | 224 → 231 | 61 → 58 | | 12.5 → 12.8 |
| Hastings | 12.4 → 18.9 | 2.1 → 8.1 | | 15.2 → 15.3 |

The Cannae and Hastings rows are from the run before the room check; the room check does not affect their eras. The Hastings rise is from face_k wheels into neighbours, which `friend_turn_clear` does not stop when line_room_k is off.

## 8. Columns, roads and paces (scope added mid-task)

**Roads.** Road `foot` cost is 0.8 (common.json), so a body *on* a road moves 1.25× faster. But no movement code routes bodies onto roads: paths are straight lines or `via` points. Road use exists only where a scenario's `via` follows a road.

**Route column.** The `march` formation speed of 1.15 matches the Règlement's route step against the ordinary step: art. 174, 85-90/min against 76/min, a ratio of 1.12-1.18 [D]. There is no automatic column of route far from the enemy. `deploy_k` returns to the *ordered* formation; an order may say `march`.

**Pace and distance to the enemy.** The order fixes the pace (0 ordinary, 1 quick) until `inf_charge_dist` (70 m), where foot runs (pace 2).

| pace | sim | French 1791 | Dundas |
|---|---|---|---|
| ordinary (`walk`) | 0.95 m/s | 76 × 0.65 m = 0.82 m/s (art. 20) | 75 × 0.762 m = 0.95 m/s (1792) |
| quick (pace 1 = 1.44 × walk) | 108/75 (Dundas 1792 quick) | pas accéléré 100/76 = 1.32 × ordinary (art. 206) | |
| final assault (pace 2) | `run` 2.7 m/s | pas de charge 120/min = 1.3 m/s (art. 108) | |

So the sim's walk is the British ordinary step and its quick step is Dundas's. The final assault is twice the regulation charge pace.

Proposals, not applied:
- per-army paces from the doctrine;
- the charge at the pas de charge rather than a run;
- road-following for `march` columns beyond deploying distance.

Unsourced, and to be treated as wide priors: deployment distance and time, change-of-front time, and square-forming time (drill_manuals_1791_1792.md gaps).

## Switches and files

`tuning.rs`: `deploy_k`, `face_k`, `arrive_inside_k`, `spawn_fit_k`, `slot_width_k`, all default 0.

Code:

| file | change |
|---|---|
| tactics.rs | `deploy_choice`, `change_front` |
| command.rs | arrival shift; `width_in`, `width_in_k`, `natural_width_in` |
| movement.rs | `form_change_s`, `front_hold` arm, `turn_rate` made pub(crate) |
| world.rs | `fit_spawn_frontage`; Element `front_hold`, `face_saved` |
| scenario.rs | Doctrine `fire_formation`, `assault_formation` |
| napoleonic.json | the two fields on 3 presets; new `french_1805` preset |

The test scenario `austerlitz_f1805.json` is not in the patch; it is the one-line doctrine change above.

Analysis tools: `/tmp/claude-0/deploy_tools/{fstat,facing,ckdiff}.py`.
