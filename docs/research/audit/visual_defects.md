# Visual defects: what a viewer sees that the score does not (2026-12-11)

Question (coordinator): the fidelity score moves a point or two per change, but a few seconds in the viewer
show glaring wrongness. List every such defect, rank them, and make each one measurable so that hill-climbing
can target it.

## Method

- **Records:** the 15 battles at seed 1, current main (a66cc47). Each was run with
  `BSIM_SNAP_OUTLINE=1 battlesim run S.json --seed 1 --snap F --snap-every 60`.
- **Renders:** a 3x2 grid per battle at deployment, approach, first contact, main fight, break and pursuit.
  - Each grid was drawn from the snapshot cells (`cl`), with a facing tick per body and command labels, at
    1500x1000. The scratch script is not committed.
  - First contact is the first `impact` event. Break is the first snapshot after contact in which one side
    has less than 60% of its starting men formed. Pursuit is 60% of the way from break to the end.
  - Grids were looked at for 10 battles: Agincourt, Austerlitz, Cannae, Gaugamela, Hastings, Hydaspes,
    Pharsalus, Pydna, Waterloo and Zama.
- **Counting:** each candidate defect was counted on all 15 records every 60 s with a probe. The top three are
  now counters in `scripts/analysis/realism_audit.py` (`detached`, `flee_into`, `offmap`), with `thin` as a fourth.
- **Scope:** facing jitter and line sawtooth (bodies rotated in a zigzag) are owned by another worker. They are
  listed here but not measured. The most visible cases are Hastings' shield wall at 09:54, Hydaspes `ind_inf`
  at 09:01-09:06 (bodies at 30-90 deg to one another), and the Pydna and Zama second lines.

## Ranked table

Battles: in how many of the 15 the defect appears at seed 1. Severity: how glaring it is at a glance
(3 = a historian stops watching, 1 = a close look finds it).

| # | Defect class | Battles | Severity | Reproduction (seed 1) | Likely code area | Objective metric (per tick or snapshot) |
|---|---|---|---|---|---|---|
| 0 | **Viewer: unit and command labels from the previous battle** (the user's Cannae screenshot showed "Crossbowmen (east) 2" and "mounted men-at-arms" beside Hastati) | every battle opened after another one | 3 | Open Agincourt, zoom in to unit labels, then switch to Cannae. Body i shows Agincourt's body-i label. | `web/app.js:622-626`. `labelPool` is keyed `'u'+i` / `'c'+c` and never cleared in `loadScenario`. `labelText()` reuses a pooled `PIXI.Text` without setting `.text` or `.style`. | Not a sim metric. Fix: clear the pool on load, or set `t.text`/`t.style` when they differ. A viewer test: after `loadScenario(B)`, every visible label's text equals `elShort[i]` / `cmdShort[c]` of B. |
| 1 | **Detached bodies**: a lone regiment, squadron or block kilometres from every other body of its command | 10 of 15 | 3 | Austerlitz `nansouty` Nansouty cuirassier regt 3, 6.3 km from its division at 11:02-11:13. Waterloo `union` 1st (Royal) Dragoons, 2.7 km away at 20:41+. Pharsalus `pom_light` Archers 6, 3.3 km away at 12:03-12:30. Hydaspes `mac_bact` Bactrian/Sogdian horse 4, 3.5 km away at 11:09+. Cannae `car_cav_l` Spanish & Gallic horse 7, 2.6 km away at 09:34. Hastings `fla_arch` Franco-Flemish archers 1, 1 km away at 13:36+. | Pursuit not returning, or returning to its own spot rather than to the command (`command.rs` `rejoin_order` 1410, `movement.rs` `flee_off_pursuit` 1086, pursuit_return_report.md). Bodies given a per-body target that the command never recalls. | **`detached`** (implemented): formed bodies more than 1 km, edge to edge, from every other formed body of their command (commands of 3 or more formed bodies, guns not counted). Body-snapshots per snapshot, and `detached_pct` as a share. |
| 2 | **Fugitives running into the enemy**: a routed body runs toward the nearest formed enemy instead of away | 14 of 15 | 2-3 | Marathon Persian hazarabam (west wing) 2 and 7, and (centre) 6, run onto Athenian tribal taxis (left) 4 at 09:12-09:32. 14% of Marathon's moving fugitive-minutes. Austerlitz Smolensk Musketeers 2/2 onto 55e Ligne 1/3 at 11:05. Cannae Hastati C 12 onto Iberians E front 3 at 08:25. Waterloo 2e Ligne 1/2 onto the Coldstream light companies 2 at 20:30. | Flight heading (`movement.rs` `fugitive_turn` 1982 and its caller): the heading away from the threat, against the heading to the side's rear or the map edge, when the enemy stands in the way. Also an enveloped body that has no way out. | **`flee_into`** (implemented): fugitives (Routing or Broken in two snapshots, moved more than 5 m) whose displacement is within 60 deg of the bearing to the nearest formed enemy within 300 m. Count, and `flee_into_pct` of moving fugitive body-snapshots. |
| 3 | **Formed bodies off the map**: Steady, Shaken or Wavering bodies backing or marching past the map edge and staying there, so they vanish from view | 8 of 15 | 2 | Pharsalus: Centre (Scipio: Syrian legions) 1st line 10, Wavering at y = -6 to -22 from 09:13. About 6 bodies per snapshot. Cannae Principes R 11, Shaken/Wavering at y = -7 to -11 from 09:55. Pydna Ala dextra principes 3, Steady at y = -15 from 17:17. Cynoscephalae Ala sinistra principes 9 at 11:30. Zama Carthaginian horse 6 at 10:06. Austerlitz Guard Hussars at x = 13206 (map 13200) from 15:00. | `movement.rs` ~919. Only a fleeing, leaving or broken-army body is taken off when it leaves the bounds. A formed body giving ground (push, recoil, withdraw) is not stopped at the edge. | **`offmap`** (implemented, needs `--scen`): formed bodies with their centre more than 5 m outside the map. Per snapshot, and `offmap_pct`. |
| 4 | **Holes in lines** that should be solid (already measured) | 14 of 15 | 2 | Waterloo 4.2 holes per snapshot, Cannae 3.5, Pharsalus 2.9, Zama 2.3, Pydna 2.1 | Line keeping and lattice packing | Existing `holes` in realism_audit.py |
| 5 | **Paper-thin ribbons**: close-order bodies stretched to 100-700 m wide in fewer than half their formation's ranks; "columns" 130 m wide and 3.5 m deep | 4 of 15 | 3 when present | Thermopylae Allied hazarabam 2 `deep_mass` 50 x 14 m becomes 709 x 1.0 m at 11:24. Waterloo 3e Ligne 2/2 `column` 160 x 2.5 m at 19:46, and 1er Leger 2/2, 3e Ligne 1/2 and 1er Ligne 1/2 and 2/2 `column` 127-133 x 3.4-3.7 m at 11:04. Hastings Boulogne / Picard / Flemish knights 5 `cav_line` 107-111 x 2.5 m at 10:06-10:12, and Breton knights 3 132 x 2.1 m at 13:00. (The wide Napoleonic cavalry lines, such as the Chevalier Guards 620 x 2.8 m at Austerlitz 12:35, are 2 ranks by their own `rank_d` and are not counted.) | Width changes in contact and in the reshape (`phys.rs` `reshape_to` 1632, and the width steps at 1130/1157/1590): the extension to overlap or to cover a frontage takes ranks away below the formation's own depth. `movement.rs` 130-150 runs the change of formation by footprint. | **`thin`** (implemented, a fourth counter): close-order bodies over 100 m wide in fewer than half their formation's `ranks` (`d / rank_d < ranks / 2`). Per snapshot, and `thin_pct`. |
| 6 | **Rallying inside the enemy**: a fugitive turns and re-forms within 150 m of a formed enemy | 4 of 15 | 2 | Austerlitz: 43 of 190 rallies. Guard Uhlans re-formed 48 m inside an enemy at 10:57, 26e Legere 3/3 at 5 m at 10:12, and 111e Ligne 1/2 at 17-41 m at 12:56-13:07. Zama Hastati E 12 at 48 m at 10:09. Hydaspes Indian cavalry (left) 1 at 6 m at 09:41. Cannae Hastati C 1 at 103 m at 08:05. | `morale.rs` 761 / 937 (the transition to Rallying), which has no test for a formed enemy close by | A body that leaves Routing/Broken for a formed state within 150 m (gap) of a formed enemy, as a share of rallies (probe: Austerlitz 23%, Hydaspes 4/15, Zama 2/33, Cannae 1/44) |
| 7 | **Skirmishers engulfed** by formed foot instead of falling back; formed bodies standing inside the enemy in melee (owned by a separate worker, not built here) | 12 of 15 | 2 | Cannae Hastati L 5 and 6 inside Balearic slingers 7 at 07:03. Zama Hastati E 12 inside Balearic slingers 4 at 10:17-10:19. Pharsalus Pompeian horse 3 inside the Antesignani 2 at 07:17. | Skirmisher evade and screen pass, and melee contact geometry | Melee pairs whose cells overlap by more than 3 m. Probe: under 2% of melee body-minutes (Cannae 145 of 7,459, Pharsalus 79 of 7,588). |
| 8 | **Ordered to move, standing still**: a body Moving in two snapshots, displaced less than 3 m in 60 s, with no contact (traffic jams behind friends; limbered batteries) | 15 of 15 | 1-2 | Austerlitz 1st Column position battery (limbered) 07:25-07:28. Hastings Breton infantry 3 at 10:02. Cannae Spanish & Gallic horse 10 at 06:56-06:58. | `sup_hold` behind a friend; path blocked | Share of Moving body-minutes stationary (probe: 1-54%, mostly halted behind friends). Noisy: it needs `sh` and the mode split out before it can be a target. |
| 9 | **Facing jitter and line sawtooth**: bodies rotated in a zigzag, or lines dissolved into strips at random angles (owned by another worker) | most | 3 | Hydaspes `ind_inf` 09:01-09:06. Hastings shield wall 09:54. Pydna, Zama and Agincourt second lines. | Facing and wheel | Existing `spread`, `face3_pct`; the other worker's metrics |

Looked for and not found at seed 1:
- **Friends standing on each other:** `overlap` and `xcross` are 0 in every battle on cells.
- **Teleports:** 0.01 per snapshot, Gaugamela only.
- **Route columns within 200 m of the enemy:** Waterloo 1.2 per snapshot, Austerlitz 0.45, Cynoscephalae 0.26.
  Low, and partly the Napoleonic attack column.
- **Reserves that never move:** no command at seed 1 both stayed within 100 m of its start and never engaged,
  except 2.7% of the Allied men at Waterloo.
- **Remnant bodies still formed under 10% strength:** at most 0.3 per snapshot.

## The implemented counters, per battle (seed 1, 60 s snapshots, `--cells`)

`realism_audit.py F.jsonl --every=60 --cells --scen=S.json` prints them in its JSON line:
- `detached`, `flee_into`, `offmap`, `thin`: body-snapshots per snapshot;
- `detached_pct`, `flee_into_pct`, `offmap_pct`, `thin_pct`: the share of the denominator.

The denominators are: formed bodies in commands of 3 or more; moving fugitives; formed bodies; and close-order
bodies of formations with 2 or more ranks.

`--detail` lists examples with the clock and unit names.

| Battle | detached | detached_pct | flee_into | flee_into_pct | offmap | offmap_pct | thin | thin_pct |
|---|---|---|---|---|---|---|---|---|
| Agincourt | 0.09 | 0.3 | 0.05 | 1.55 | 0 | 0.0 | 0 | 0.0 |
| Austerlitz | 9.36 | 4.44 | 0.1 | 1.87 | 0.19 | 0.08 | 0.02 | 0.01 |
| Cannae | 0.94 | 0.81 | 0.19 | 4.92 | 1.61 | 1.38 | 0 | 0.0 |
| Cowpens | 0 | 0.0 | 0 | 0.0 | 0 | 0.0 | 0 | 0.0 |
| Cynoscephalae | 1.99 | 1.35 | 0.23 | 2.36 | 0.27 | 0.18 | 0 | 0.0 |
| Gaugamela | 0.58 | 1.67 | 0.06 | 2.08 | 0.03 | 0.06 | 0 | 0.0 |
| Hastings | 0 | 0.0 | 0.01 | 1.09 | 0 | 0.0 | 0.07 | 0.14 |
| Hydaspes | 1.74 | 8.21 | 0.02 | 0.85 | 0.11 | 0.42 | 0 | 0.0 |
| Leuctra | 0 | 0.0 | 0.01 | 0.95 | 0 | 0.0 | 0 | 0.0 |
| Marathon | 0 | 0.0 | 0.6 | 13.15 | 0 | 0.0 | 0 | 0.0 |
| Pharsalus | 2.63 | 2.53 | 0.22 | 8.99 | 5.47 | 5.19 | 0 | 0.0 |
| Pydna | 1.16 | 0.53 | 0.21 | 1.52 | 0.39 | 0.18 | 0 | 0.0 |
| Thermopylae | 0 | 0.0 | 0.04 | 9.49 | 0 | 0.0 | 0.19 | 0.62 |
| Waterloo | 1.39 | 0.71 | 0.33 | 4.64 | 0 | 0.0 | 0.06 | 0.03 |
| Zama | 0.97 | 0.67 | 0.24 | 4.86 | 0.4 | 0.28 | 0 | 0.0 |

These are single seeds. Read them as where to look, not as baselines to gate on. Before a fix, take a
baseline at seeds 1-4. The other worst cases in `--detail`:
- **detached:** Austerlitz Moscow Grenadiers (`col3_b`) at 09:37-09:41; Waterloo 1st Guards light companies 1
  (`hougoumont`) at 14:35; Pharsalus Pompeian horse 5 (`pom_cav`) after its charge at 07:33-07:37.
- **offmap:** Hydaspes Indian infantry (behind elephants) 7, Steady at y = 5608 from 10:16.
- **flee_into:** Pydna phalanx bodies running onto Ala sinistra principes 1 at 16:03-16:09; Thermopylae Median
  hazarabam 1 and 2 onto the Thespian hoplites (north) at 09:32-09:46.

All three are measured on the battle record, outside the score. A worker fixing a class gates on its counter
over the 15 battles (seeds 1-4) not rising elsewhere, alongside fidelity.
