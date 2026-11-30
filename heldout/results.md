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

## 2026-11-30 — run 4 (engine HEAD bdb55ea, built in a clean worktree; paired compare.sh style, 4 runs, 6 if |Δ| < 3)

Changes since run 3: per-ray fire masking with height clearance; ground given stays given; summed frontal pressure; pursuit temptation by experience/obedience; depth bands merged neutral.
(A) default; (B) bands on: BSIM_TUNE='{"band_fear_k":2.0,"band_step_s":4.0,"band_relief_s":240.0}'.
Note: a first pass using the repo's target/release binary gave different A numbers for two battles because that binary was rebuilt mid-run from a working tree; the table uses frozen builds of d98e9b8 and bdb55ea.

| battle | run3 (paired) | A | A−run3 | B | B−A | runs | winners (6 runs) run3 / A / B |
|---|---|---|---|---|---|---|---|
| carrhae | 46.0 | 46.1 | +0.1 | 45.0 | −1.1 | 6/6 | unchanged (rom) |
| adrianople | 67.3 | 63.6 | −3.7 | 65.3 | +1.7 | 6/6 | rom 4 goth 2 in all three |
| bannockburn | 46.3 | 47.5 | +1.2 | 46.0 | −1.5 | 6/6 | eng 6 in all three |
| rocroi | 48.5 | 57.6 | +9.1 | 61.7 | +4.1 | 4/4 | sp 6 / sp 5 fr 1 / sp 5 fr 1 |
| leuthen | 84.0 | 89.3 | +5.3 | 92.8 | +3.5 | 4/4 | pr 4 / pr 5 / pr 5 |

Rocroi A: attacker's army break moves from 05:30-05:55 to 06:30-07:50 (seeds 1-3); its fire+artillery on the defender back to ~1,100-2,000 per run (run 3: ~270).

Instrumentation, seeds 1-4, per battle (median over side-runs of the per-side p50; A -> B):
| battle | melee min before rout p50 | p90 | losses at rout p50 | melee cas/run | pursuit cas/run |
|---|---|---|---|---|---|
| carrhae | 3.3 -> 4.2 | 11 -> 8 | 2.4% -> 3.3% | 57 -> 69 | 5,700 -> 6,900 |
| adrianople | 9.4 -> 13.6 | 25 -> 34 | 3.4% -> 2.4% | 58 -> 94 | 7,600 -> 7,400 |
| bannockburn | 10.0 -> 9.9 | 18 -> 13 | 9.2% -> 10.6% | 56 -> 46 | 4,200 -> 3,400 |
| rocroi | 19 -> 29 | 95 -> 91 | 11.7% -> 16.7% | 780 -> 930 | 6,200 -> 7,300 |
| leuthen | 9.4 -> 14.2 | 48 -> 29 | 9.4% -> 9.3% | 500 -> 490 | 28,600 -> 28,700 |
Drain before routs (mean share): "army" 9-37% (A) vs 2-30% (B); "flank" 22-48% (A) vs 31-47% (B); "loss" 6-18% (A) vs 4-22% (B).
