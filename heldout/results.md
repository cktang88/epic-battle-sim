# Held-out results

Fidelity = aspect-weighted closeness (as `battlesim eval`), 16 runs each.

## 2026-11-29 — baseline (engine HEAD e6af7e8 + uncommitted working-tree changes present at the time; binary built 19:05)

| battle | fidelity | closeness | pass | winners | weakest aspects |
|---|---|---|---|---|---|
| carrhae | 46.3% | 52.6% | 32.3% | rom 15 / par 1 | event 10%, losses 28% |
| adrianople | 68.2% | 63.5% | 42.4% | goth 8 / rom 8 | losses 48%, leaders 51% |
| bannockburn | 54.5% | 57.8% | 40.1% | eng 13 / sco 3 | losses 27%, position 46% |
| rocroi | 52.8% | 56.5% | 26.9% | sp 16 | position 33%, objective 50% |
| leuthen | 90.7% | 88.9% | 73.0% | pr 13 / au 3 | killed shares too high |
| **mean** | **62.5%** | | | | |

Diagnostic notes (traces, seed 1-3):
- Carrhae: horse archers fire only ~120 casualties in 2 h; they oscillate approach/evade at 50-150 m,
  get caught in melee by velites/cohorts, cannot disengage, rout and are run down by infantry pursuit
  (Parthian loss ~55-70%, ~all "pursuit"). Feint-turn charges into formed infantry. HA that lost a brush with formed foot fell back
  (Withdraw) and then sat in Hold for the rest of the battle. First attributed to `immediate` t0 orders;
  a micro repro (2026-11-29) shows the cause is the cavalry fall-back path, whatever the order type.
- Adrianople: Gothic blocks placed 100 m inside the wagon ring lost (Roman win, Goth losses 59%);
  the same blocks placed on the ring cells won (Roman losses 65%). Obstacle benefit depends on the
  element centre lying on the obstacle cell. Roman melee deaths ~20; losses almost all pursuit.
- Bannockburn: rear archers shoot through their own cavalry (~1,500 Scottish fire casualties);
  English horse refuse the schiltrons but lose ~0.3%; no crushing/drowning against the burns.
- Rocroi: Napoleonic 12-pdr roundshot breaks 6-deep French musket elements at ~900 m within
  20 min; French army breaks ~08:00 in all runs.
- Leuthen: flank march, deployment and echelon attack all work (position 100%); killed share 2-3×
  the sourced killed:wounded split.
