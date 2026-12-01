# JB bundle: adoption attempt

Outcome: **not adopted.** The defaults are unchanged. The fixes below land behind switches, all off by default.

The bundle failed the suite gate:
- Final bundle against the old defaults on the pod: **-35.4** summed over the 15 real battles at 16 seeds.
- The noise threshold at 16 seeds is +-12.
- At 4 seeds the same comparison gave -9.8.

The other gates:
- Dispositions improved by +5.9 (pod seeds 1-4).
- The in-battle realism audit is about level.
- The full-run realism audit is worse.

JB is the bundle as briefed: `contact_face_k 3, flank_once_k 1, melee_mult 6, melee_kill_k 1, standoff_k 1, steel_k 0.05, cav_cav_k 0.4, melee_class_k 1, flight_physio_k 1, pursuit_enc_k 1, impact_once_k 1, push_once_k 1, mor_cap_fix 1, mor_relax 1, army_news 1, x_chief 2, reserve_shock 1, fire_harm 1, fat_target 1, army_rule 1, news_vis 1, line_face_k 1, line_charge_k 1`.

The **final bundle** is JB plus the following switches. To reproduce it, set this `BSIM_TUNE`:
- the new switches `relief_line_k 1, falter_once_k 1, support_push_k 1, flank_harm 1, reserve_cmd_k 1, retreat_off_k 1`;
- `victor_holds 1`;
- `resupply 1`;
- the leader set `leader_risk_k 1.4, leader_stay_k 1, leader_kill_k 1`;
- `mask_missile 1`.

```
{"melee_mult":6.0,"mask_missile":1,"x_chief":2,"leader_risk_k":1.4,"leader_stay_k":1,"leader_kill_k":1,"mor_cap_fix":1,"contact_face_k":3,"flank_once_k":1,"mor_relax":1,"army_news":1,"steel_k":0.05,"melee_kill_k":1,"standoff_k":1,"cav_cav_k":0.4,"melee_class_k":1,"flight_physio_k":1,"pursuit_enc_k":1,"impact_once_k":1,"push_once_k":1,"line_face_k":1,"line_charge_k":1,"reserve_shock":1,"fire_harm":1,"fat_target":1,"army_rule":1,"news_vis":1,"victor_holds":1,"retreat_off_k":1,"resupply":1,"relief_line_k":1,"falter_once_k":1,"support_push_k":1,"flank_harm":1,"reserve_cmd_k":1}
```

## Per-battle fidelity

The JB column comes from its own 4-seed A/B on main 32be81f. The default and final columns come from the 16-seed A/B `jb6_final`, which used the same binary, with base = the old defaults and variant = the final bundle.

| battle | default (4) | JB (4) | default (16) | final (16) | final - default |
|---|---|---|---|---|---|
| agincourt | 85.3 | 73.6 | 87.5 | 80.9 | -6.6 |
| austerlitz | 90.1 | 79.1 | 89.1 | 80.0 | -9.1 |
| cannae | 83.6 | 70.7 | 82.3 | 84.3 | +2.0 |
| cowpens | 85.1 | 80.7 | 81.7 | 81.4 | -0.3 |
| cynoscephalae | 71.2 | 73.4 | 71.5 | 63.8 | -7.7 |
| gaugamela | 86.2 | 91.7 | 88.3 | 90.3 | +2.0 |
| hastings | 64.6 | 52.8 | 61.4 | 62.8 | +1.4 |
| hydaspes | 69.5 | 73.2 | 75.1 | 76.1 | +1.1 |
| leuctra | 67.6 | 69.4 | 73.6 | 65.3 | -8.2 |
| marathon | 77.5 | 74.3 | 77.5 | 76.1 | -1.4 |
| pharsalus | 84.5 | 75.0 | 90.8 | 82.3 | -8.5 |
| pydna | 91.0 | 82.1 | 90.2 | 87.8 | -2.4 |
| thermopylae | 70.3 | 64.0 | 73.2 | 72.7 | -0.5 |
| waterloo | 72.6 | 71.6 | 73.5 | 71.1 | -2.4 |
| zama | 80.0 | 81.8 | 78.8 | 84.1 | +5.3 |
| **sum delta** | | **-65.7** | | | **-35.4** |

## Dispositions

Disposition closeness on the pod, seeds 1-4, default against final:

| battle | default | final |
|---|---|---|
| agincourt | 89.0 | 92.7 |
| austerlitz | 85.6 | 92.9 |
| cannae | 68.9 | 69.1 |
| cowpens | 72.3 | 67.6 |
| cynoscephalae | 75.5 | 74.3 |
| gaugamela | 88.0 | 91.4 |
| hastings | 52.5 | 60.7 |
| hydaspes | 84.4 | 74.5 |
| leuctra | 76.4 | 80.2 |
| marathon | 90.7 | 80.7 |
| pharsalus | 91.4 | 88.7 |
| pydna | 87.6 | 84.6 |
| thermopylae | 68.2 | 82.4 |
| waterloo | 64.9 | 65.2 |
| zama | 68.6 | 64.9 |
| **sum** | | **+5.9** |

Under raw JB, measured on the earlier main e0bf152, dispositions fell in 9 of the 10 battles measured. For example, Hastings fell from 70.3 to 48.3 and Thermopylae from 73.3 to 55.4.

The final bundle's losses come from the event, losses and objective aspects, not from dispositions. The 4-seed per-aspect breakdown is below.

| battle | aspect | default | final |
|---|---|---|---|
| Austerlitz | event | 97 | 79 |
| Austerlitz | losses | 82 | 62 |
| Austerlitz | objective | 95 | 79 |
| Cynoscephalae | event | 85 | 69 |
| Cynoscephalae | objective | 68 | 46 |
| Pharsalus | objective | 84 | 68 |
| Pharsalus | losses | 62 | 55 |
| Agincourt | losses | 78 | 54 |

Agincourt's leaders and objective aspects improved.

## What the losses were

- **Pharsalus** has two JB faults and one engine gap.
  - **JB fault: relief bug.** `relieve_lines` let a neighbour of the same line "relieve" a body. The relieved body faced about 7 m back and stood with its back to the enemy. This is a fix to JB-era code. `relief_line_k 1` fixes it.
  - **JB fault: repeated falter.** A charge that faltered repeatedly at the same target paid -0.05 morale each time, three times a minute. `falter_once_k` fixes it.
  - **JB fault: phantom flank drain.** A flat flank drain came from an idle horse body 64 m away. `flank_harm` fixes it.
  - **JB fault: push zeroed.** The supporting ranks zeroed the push, which caused the default's 4-minute cohesion collapse. `support_push_k` fixes it.
  - **Engine gap: winner flips.** Under army_rule, Caesar's committed line passes 0.40 x resolve x (1 + R/C) at 07:45-08:20 in every seed. Caesar loses 2,800-4,300 killed, against a source figure of 200-1,200, and Pompey loses 1,100-2,000, against 6,000-15,000. Caesar's veteran front line loses the frontal exchange against Pompey's 10-deep blocks. The old 30% `army_break` on Pompey's side used to hide this.
  - **Winner checks** (Caesar wins, out of 8 seeds):

    | setting | Caesar wins |
    |---|---|
    | default | 7 |
    | JB-based Z | 0 |
    | + `victor_holds` | 5 |
    | `melee_class_k 0` | 4 of 4 |

    `victor_holds` means no army breaks after the enemy army has broken. With `melee_class_k 0`, Pharsalus gains +14.1 but Agincourt loses -12.5, so the suite is neutral. The fourth line's wheel onto Pompey's left rear is still not reproduced, which is an engine gap.
- **Austerlitz**:
  - **Fixed: the Allies could never break.** Under army_rule the reserve counted every idle battalion, so the threshold was above 1 and the Allies could never break. `reserve_cmd_k` fixes it: idle bodies of a command already engaged are its second echelon, not a reserve.
  - **Still open:** the event and objective timing still lose about 9 points.
- **Agincourt**:
  - **Cause:** under the lethal melee, the French men-at-arms kill the archer wedges. The archers' melee power is 0.1 against 1.3-3.0 for the men-at-arms, and archers cannot hurt plate. The wedges' rout spreads into the King's battle.
  - **Partial recovery:** the leader set gives +8.7 and the fire set gives +8.3. The fire set was rejected for the suite: the bundle plus the fire set scored -40.6 against default.
- **Hastings**: under `fire_harm` the fyrd breaks under archery. `resupply` gives +11.4.
- **Thermopylae**: this is a scenario-data issue, now fixed with citations.
  - **What went wrong:** under army_rule the Greek army broke because the Spartiates routed from the flat flank drain. The Persian army broke at 10:03 as Hydarnes' Immortals routed one body after another.
  - **Greek side:** now has `no_retreat` (Hdt 7.220-223, 7.225).
  - **Persian side:** now has `reserve_men 74000`, because only about 26,000 of a field army of 100,000-150,000 are on the map (docs/research/conduct/thermopylae.md; Hdt 7.223).
  - **Result:** with `flank_harm`, dispositions rose from 63 to 83.
- **Cannae**: JB made the lines brittle. `flank_harm` and `support_push_k` turn this into a gain of +2.0.
- **Cynoscephalae and Leuctra**: wrong winners appear in some seeds.

  | battle | default wrong winners | final wrong winners |
  |---|---|---|
  | Cynoscephalae (Macedonians win) | 1 of 4 | 3 of 4 |
  | Leuctra | 2 of 4 | 1 of 4 |

  Leuctra still loses 8 points. Neither was traced to a single switch.

Wrong winners over all 15 battles x 4 seeds:

| bundle | wrong winners |
|---|---|
| default | 11 |
| JB-based Z | 12 |
| final | 9 |

## Built or fixed (all switches, default 0 = old)

- `relief_line_k`:
  - 1 = a relief is made only by a body that stands behind the one it relieves. This is the neighbour-relief bug fix.
  - 2 or more also brings up a sibling command's line behind the engaged one, and lets the passage run without waiting for a lull. Livy 8.8.9-10.
  - This switch is neutral on score.
- `falter_once_k`: a charge that falters pays its morale cost once per face-off. A repeat at the same target within 1,800 s costs nothing.
- `support_push_k`: the ranks of supporting bodies close behind count toward push weight, and packing no longer zeroes the push.
- `flank_harm`: a threat to the flank or rear multiplies the harm the body actually takes: losses, suppression, push and shock. A flat drain no longer applies to bodies that are not being hit. The rear counts double, and fortification reduces it. Leave-one-out on the pod shows -24.3 when this switch is removed.
- `reserve_cmd_k`: under army_rule, idle bodies of an engaged command are not counted as reserve.
- `retreat_off_k`: a body of a broken army that reaches the map edge during the general retreat leaves the field in order. Before, it stood against the edge in march order for hours. Clausewitz, On War IV.10-11.
- Scenario fields `no_retreat` and `reserve_men` on SideSpec. They act only under army_rule. Thermopylae data is set as described above.
- Not built: `army_break` stays in the scenarios. It is still live while `army_rule` is 0.

Pod leave-one-out on the X base:

| switch removed | delta |
|---|---|
| flank_harm | -24.3 |
| falter_once_k | -8.7 |
| support_push_k | -7.2 |
| relief_line_k | +0.9 |

`victor_holds` plus `retreat_off_k` on Z: +7.6 at 4 seeds.

Candidates on X, 4 seeds:

| candidate | delta |
|---|---|
| resupply | +11.4 |
| leader set | +6.7 |
| mask_missile | +3.3 |
| fire set | +0.3 |
| refuse set | -2.2 |

## Realism audit

The audit was run on seeds 1-4 of all 15 battles, every 300 s, and averaged over the seeds.

| metric | default | final |
|---|---|---|
| face_pct | 23.8 | 30.0 |
| face2_pct | 28.7 | 32.3 |
| spread | 17.0 | 22.2 |
| overlap | 17.6 | 21.4 |
| xcross | 1.25 | 2.27 |
| shape | 9.4 | 13.2 |
| idle_off | 9.5 | 11.3 |
| holes | 18.0 | 17.6 |
| edge | 0.80 | 1.20 |
| rout_thru | 3.27 | 2.54 |

With the snapshots cut at the first army break plus 30 minutes, the in-battle audit is roughly level:

| metric | default | final |
|---|---|---|
| face_pct | 23.7 | 26.9 |
| face2_pct | 28.6 | 29.9 |
| spread | 16.0 | 14.7 |
| overlap | 26.3 | 28.1 |
| xcross | 1.37 | 1.30 |
| shape | 10.7 | 13.0 |
| holes | 18.5 | 18.1 |
| rout_thru | 4.95 | 4.36 |

Bodies with their backs turned (more than 120 degrees from the nearest enemy) went from 8.0% to 9.5%.

Most of the full-run increase comes after the decision, for three reasons:
- Under army_rule a beaten army withdraws in order instead of dissolving, and the audit flags its marching bodies, which face away within 400 m of the enemy.
- The wrong-winner seeds (Pharsalus) leave formed armies on the field for hours.
- Battles last longer, so the summed counts grow.

`retreat_off_k` removes the edge parking.

## Held-out

Held-out scores only, 4 seeds:

| bundle | held-out mean |
|---|---|
| default | 65.6 |
| raw JB | 57.1 |
| final | 61.1 |

Per battle, default to final:

| battle | default | final |
|---|---|---|
| Adrianople | 64.6 | 78.2 |
| Bannockburn | 63.1 | 46.7 |
| Carrhae | 83.4 | 71.1 |
| Leuthen | 66.6 | 60.9 |
| Rocroi | 50.4 | 48.7 |

Group leave-one-out on Bannockburn and Carrhae. A positive number means removing the group raises the held-out score.

| group removed | Bannockburn | Carrhae |
|---|---|---|
| JB morale base (mor_relax, army_news, fat_target, mor_cap_fix, x_chief) | +6.8 | +6.6 |
| army_rule group | +4.4 | +5.3 |
| flank_harm | -4.9 | -6.9 |

So the held-out loss sits in JB's own morale and army-break core. The additions recover about 4 of its 8.5 points.

## Next

- Pharsalus: the frontal exchange of veteran six-deep cohorts against ten-deep blocks under the lethal melee. Look at the q weighting in melee_power and at how depth enters it.
- Austerlitz: events and timing under army_rule.
- Cynoscephalae and Leuctra: wrong-winner seeds.
- Remove `army_break` only once army_rule is adopted.
