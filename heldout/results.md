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

## 2026-11-29 — run 2 (engine HEAD 046de98, clean; changes: cavalry re-forms and resumes after fall-back, contagion cap, skirmishers not a flank threat to close order, infantry melee bouts with step-back)

| battle | fidelity | Δ vs baseline | winners | notes |
|---|---|---|---|---|
| carrhae | 45.8% | −0.5 | rom 15 / par 1 | unchanged; HA still lose ~50% almost all to pursuit |
| adrianople | 66.0% | −2.2 | rom 10 / goth 6 | within noise; Gothic sally leaves the wagon line, then loses |
| bannockburn | 43.0% | −11.5 | eng 16 | English horse now re-charge after each refusal (15 refusals/run), pinning the schiltrons under rear-archer fire; refusals cost the horse nothing; Scots break 16/16 |
| rocroi | 51.9% | −0.9 | sp 16 | unchanged |
| leuthen | 89.4% | −1.3 | pr 13 / au 3 | within noise |
| **mean** | **59.2%** | −3.3 | | |

Instrumentation (seeds 1-4, all five battles): melee minutes before rout p50 per side-run 2-36 min (median of medians ~11 min; p90 typically 20-40 min); losses at rout p50 mostly 0.2-3% for bodies broken by manoeuvre/contagion (ancient battles, Carrhae, Adrianople, English at Bannockburn, Austrians at Leuthen seed 1) and 8-30% where fire preceded the melee (Scots at Bannockburn 18-32%, French at Rocroi 6-19%, Prussians at Leuthen 2.5-14%). Morale drain before routs: "army" term 32-65% for the losing side in 4 of 5 battles, "flank" 18-50%; "loss" only 1-19%. Melee casualties still 8-258 per side per battle vs pursuit 300-21,000. Infantry bouts ended by a step back: 0 (Carrhae) to 56 per run.
Micro repro order_rejoin: cavalry re-contacts in window 56% of runs (was 0%).

## 2026-11-29 — run 3 (engine HEAD d98e9b8, clean; changes: flat-trajectory fire masked by friendly bodies (bows not yet), melee killed share 0.30 -> 0.11)

| battle | fidelity | Δ vs run 2 | winners | notes |
|---|---|---|---|---|
| carrhae | 45.8% | 0.0 | rom 15 / par 1 | identical (no flat-trajectory fire; melee casualties negligible) |
| adrianople | 66.0% | 0.0 | rom 10 / goth 6 | identical, killed checkpoint included: melee casualties too few for the killed share to matter |
| bannockburn | 43.0% | 0.0 | eng 16 | identical; repeat-charge loop under unmasked bow fire still decides it (12-13 refusals/run, Scots fire casualties 1,400-1,650) |
| rocroi | 49.5% | −2.4 | sp 16 | French army now breaks 05:30-05:55 (seeds 1-3) instead of ~08:00; French fire+artillery on the Spanish ~2-5x lower (seed 1: 272 vs 2,015 at baseline); Spanish guns, sited in front of their line, unaffected |
| leuthen | 89.1% | −0.3 | pr 13 / au 3 | within noise |
| **mean** | **58.7%** | −0.5 | | |
