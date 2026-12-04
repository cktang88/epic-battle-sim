# Held-out results

Fidelity = aspect-weighted closeness (as `battlesim eval`), 16 runs each.


**Contamination:** Carrhae, Adrianople, Leuthen and Bannockburn have been used to adopt or design engine changes
or edited in the main loop (9371813, 938d577, 1f99e92, bb2180c, e6af7e8, 6439264). Their scores below are not clean
held-out measures; see README.md "Contamination".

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

## 2026-11-30 — run 5 (frozen build of f4f3a1f in a temporary worktree; bands ON by default in this build)

Variants via BSIM_TUNE: A defaults; B second_front_k 1.0 (re-facing with turning cost); C as B with second_front_cost 0; D seg_fear_k 1.0, seg_diffuse 0.5, seg_breach_shock 0.15 (lateral cell morale); E bands off (band_fear_k 1.0, band_step_s 0, band_relief_s 0).
compare.sh protocol (4 runs, 6 if |Δ|<3); because 4-run deltas swung by up to ±5 on a single winner flip, every battle with |Δ|≥3 was re-checked at 8 runs (fixed seeds 1-8). Values: compare.sh Δ / 8-run fidelity.

A vs run-4 B: identical in all five (65.3 / 46.0 / 45.0 / 94.4 / 60.8 at 6 runs). E reproduces run-4 A exactly. The "never within a window" scoring fix does not touch these battles.

| battle | A (8 runs) | B Δ (cmp / 8-run) | C Δ | D Δ | E Δ |
|---|---|---|---|---|---|
| carrhae | 45.0 (6) | −1.3 | −1.6 | −0.3 | +1.1 |
| adrianople | 62.1 | +3.6 / 60.3 (−1.8) | −5.3 / 57.4 (−4.7) | +4.5 / 60.2 (−1.9) | −1.7 / 62.6 (+0.5) |
| bannockburn | 47.1 | 0 / 47.1 (0) | 0 / 47.1 (0) | +8.4 / 50.2 (+3.1) | +1.5 / 48.6 (+1.5) |
| rocroi | 58.5 | −9.4 / 51.0 (−7.5) | −9.7 / 51.8 (−6.7) | −5.3 / 55.7 (−2.8) | −4.1 / 55.0 (−3.5) |
| leuthen | 92.6 | −9.4 / 85.1 (−7.5) | 0 / 92.8 (+0.2) | +2.1 / 95.9 (+3.3) | −3.5 / 92.7 (+0.1) |

Winners at 8 runs: Leuthen pr 6 au 2 (A), pr 3 au 5 (B: in 3 of 4 traced seeds no army breaks at all, the result falls to the tie-break), pr 8 (C, D). Rocroi sp 7-8 in all. Adrianople rom 6-8 in all (C rom 8). Bannockburn eng 8 in all.

Instrumentation, seeds 1-4 (median of side-run p50s; E -> A -> B / C / D):
| battle | melee min before rout p50 | p90 | losses at rout | melee cas/run |
|---|---|---|---|---|
| carrhae | 3.3 -> 4.2 -> 5.5 / 5.3 / 5.0 | 11 -> 8 -> 12 / 15 / 12 | 2.4 -> 3.3 -> 1.7 / 2.2 / 4.2% | 57-69 |
| adrianople | 9.4 -> 13.6 -> 14.9 / 16.2 / 17.9 | 25 -> 34 -> 38 / 39 / 45 | 3.4 -> 2.4 -> 2.8 / 1.8 / 3.0% | 58 -> 94 -> 128 / 120 / 136 |
| bannockburn | 10.0 -> 9.9 -> = / = / 9.4 | 18 -> 13 -> = / = / 42 | 9.2 -> 10.6 -> = / = / 22.8% | 56 -> 46 -> = / = / 145 |
| rocroi | 19 -> 29 -> 18 / 19 / 23 | 95 -> 91 -> 67 / 102 / 94 | 11.7 -> 16.7 -> 21.4 / 18.6 / 16.2% | 780-930 |
| leuthen | 9.4 -> 14.2 -> 16.9 / 13.8 / 12.9 | 48 -> 29 -> 46 / 36 / 26 | 9.4 -> 9.3 -> 6.5 / 11.7 / 8.2% | 360-500 |
Army-break times: Adrianople later with C/D (D up to 17:54); Rocroi attacker breaks earlier with B/C (07:31-08:21 vs A 07:47-09:50); Leuthen B: one break in 4 seeds.
Pursuit casualties still 3,100-28,700 per run in every variant.

### run 5 re-check at 16 runs per variant (seeds 1-16; same frozen f4f3a1f build). Supersedes the 8-run figures above.
Fidelity (historical winner rate). Historical winners: Carrhae par, Adrianople goth, Bannockburn sco, Rocroi fr, Leuthen pr.

| battle | A | B | C | D | E (bands off) |
|---|---|---|---|---|---|
| carrhae | 43.9 (0/16) | 41.8 (0) | 42.9 (0) | 43.6 (0) | 45.4 (1) |
| adrianople | 62.9 (5/16) | 65.2 (5) | 58.1 (1) | 57.2 (1) | 60.4 (3) |
| bannockburn | 47.9 (0/16) | 47.9 (0) | 47.9 (0) | 49.4 (0) | 46.7 (0) |
| rocroi | 57.5 (1/16) | 57.6 (2) | 54.4 (0) | 55.7 (0) | 55.7 (2) |
| leuthen | 92.6 (14/16) | 85.8 (8) | 94.1 (16) | 94.3 (15) | 93.5 (15) |
| sum Δ vs A | | −2.5 | −7.3 | −4.6 | −3.1 |

At 16 runs D's Adrianople result reverses (8 runs: −1.9; 16 runs: −5.7, winner rate 5/16 -> 1/16): enveloped bodies shed their end segments and keep fighting, armies break later, so the envelopment no longer destroys the army. B: neutral except Leuthen (winner rate 14 -> 8/16; armies often never break, decided on tie-break). C: re-facing without cost blunts envelopment/rear attacks (Adrianople 5 -> 1, Rocroi 1 -> 0). Bands on (A) vs off (E): +3.1 summed, within seed noise per battle.

## 2026-11-30 — run 6 (frozen build of origin/main cbff1f1 "Fixes from the Agincourt/Gaugamela root-cause analysis", temp worktree; 16 runs, seeds 1-16)
A6 = defaults (bands neutral; C-in-C = shallowest leader; cavalry rides for its named target; charge nerve not re-tested in lulls, scaled by impetus). B6 = A6 + second_front_k 1.0 (new re-facing: cost when turning segments in melee or under fire; no turn when pressed on both sides or contacted on 3+ sides). Baseline = run-5 E (bands off, f4f3a1f). Fidelity (historical winner wins / 16).

| battle | run-5 E | A6 | A6−E | B6 | B6−A6 |
|---|---|---|---|---|---|
| carrhae | 45.4 (1) | 43.1 (0) | −2.3 | 42.8 (0) | −0.3 |
| adrianople | 60.4 (3) | 59.7 (4) | −0.7 | 55.0 (2) | −4.7 |
| bannockburn | 46.7 (0) | 48.5 (0) | +1.8 | 48.5 (0) | 0 (bit-identical) |
| rocroi | 55.7 (2) | 60.0 (2) | +4.3 | 55.8 (1) | −4.2 |
| leuthen | 93.5 (15) | 89.2 (11) | −4.3 | 90.5 (13) | +1.3 |
| sum | | | −1.2 | | −7.9 |

Checkpoint pass rates behind the moves (16 runs, E -> A6 -> B6):
- Rocroi: defender's right-wing horse broken (by the ride round into its rear) 25% -> 69% -> 25%; defender's left-wing horse broken 38% -> 62% -> 81%; rear-attacked second-line infantry routs 6% -> 6% -> 6%; tercios routing late 19% -> 6% -> 6%.
- Leuthen: historical winner 94% -> 69% -> 81%; counter-attacking cavalry wing routed 75% -> 38% -> 75%; defender's army breaks 94% -> 69% -> 69%; flank wing routs 100% in all; village taken 75% -> 69% -> 38%.
- Adrianople: defender of the laager wins 19% -> 25% -> 12%; Roman army breaks 19% -> 25% -> 12%; Roman losses in band 19% -> 19% -> 6%.
None of my scenarios lacks a leader on the root command, so fix (1) should not apply here; the moves are from (2)/(3).

## 2026-11-30 — run 7 (frozen build of origin/main a0d54c1 in a temp worktree, removed after; 16 runs, seeds 1-16)
A7 = defaults (adds since run 6: fog/darkness perception, fugitives route round enemies, leader goes with routed command, initiative waits for pending orders, key zone counts only if occupied, support_lateral, attacker_era_k, flank_interval, barrier_k + carried stakes, Marathon set close_fire_m/push_bal_k/contact_rec_k/close_dress_k/hold_wheel_k, named-target cavalry turns to meet horse within 250 m). B7 = A7 + x_chief 2.

| battle | A6 | A7 | A7−A6 | B7 |
|---|---|---|---|---|
| carrhae | 43.1 (0/16) | 42.7 (0) | −0.4 | 43.3 (0) |
| adrianople | 59.7 (4) | 64.2 (4) | +4.5 | = A7 |
| bannockburn | 48.5 (0) | 56.8 (1) | +8.3 | = A7 |
| rocroi | 60.0 (2) | 56.0 (1) | −4.0 | = A7 |
| leuthen | 89.2 (11) | 86.2 (13) | −3.0 | = A7 |
B7 is bit-identical to A7 except Carrhae: every held-out side already has its named commander on the root command.

Ablations at A7 (16 runs, one switch group turned off; fidelity):
| switch off | bannockburn | leuthen | rocroi | adrianople |
|---|---|---|---|---|
| (A7) | 56.8 | 86.2 | 56.0 | 64.2 |
| stake planting (stake_plant_s 1e9) | 57.1 | 86.2 | 56.0 | 64.2 |
| barrier_k 0 | 53.9 | 86.2 | 56.0 | 64.2 |
| flank_interval 0 | 58.0 | 86.3 | 58.2 | 64.6 |
| support_lateral 0 | 51.9 | 89.3 (15/16) | 57.4 | 62.5 |
| attacker_era_k 0 | 57.2 | 86.2 | 56.0 | 64.2 |
| Marathon set 0 | 51.0 | 91.1 (15/16) | 53.4 | 62.3 |
| plan_waits + leader_follows 0 | 50.8 | 86.1 | 57.6 | 61.9 |
Carrhae with close_fire_m 0: 42.7 (identical; horse-archer fire happens at 50-150 m).
Leuthen A7 checkpoint shifts vs A6: flanked wing routs in window 100% -> 44% (median rout ~2 h after the attack opens), defender's army breaks 69% -> 19%, counter-attacking cavalry routed 38% -> 19%.

## 2026-11-30 — run 8 (RunPod pod; worktree at origin/main 22f0633, clean; ho8_los at 477564e with LOS memory). Held-out files uploaded to the pod's /workspace/heldout/ (outside the repo).
16 seeds except ho8_los (4 seeds, after the 4-seed policy change). Fidelity (historical winner wins / runs). Pod and local builds agree exactly (ho8_ff0 = local A7 except Bannockburn, whose longbowmen no longer carry stakes).

| battle | A7 | A8 | A8−A7 | HA | HA−A8 | standoff only | +evade | shot only | flank only |
|---|---|---|---|---|---|---|---|---|---|
| carrhae | 42.7 (0/16) | 45.2 (0) | +2.5 | 42.5 (0) | −2.7 | 44.1 (0) | 42.7 (0) | 42.2 (0) | 44.2 (0) |
| adrianople | 64.2 (4) | 63.2 (4) | −1.0 | 69.6 (8) | +6.4 | 60.8 (3) | 60.1 (3) | 64.9 (4) | 65.1 (5) |
| bannockburn | 56.8 (1) | 56.4 (1) | −0.4 | 47.5 (0) | −8.9 | 47.5 (0) | 47.5 (0) | 56.4 (1) | 56.4 (1) |
| rocroi | 56.0 (1) | 58.0 (0) | +2.0 | 56.4 (1) | −1.6 | 56.4 (1) | 56.4 (1) | 58.0 (0) | 58.0 (0) |
| leuthen | 86.2 (13) | 87.6 (14) | +1.4 | 87.6 (14) | 0 | 87.6 (14) | 87.6 (14) | 87.6 (14) | 87.6 (14) |

Ablations at A8 (16 seeds): flank_free 0 = 64.2 / 57.1 / 42.7 / 86.2 / 56.0 (adr/ban/carr/leu/roc; reproduces A7, so A8−A7 is flank_free + stakes off the unit type); Marathon set 0 = 56.8 / 52.9 / 42.6 / 89.6 / 53.7; support_lateral 0 = 66.0 / 51.7 / 43.1 / 86.7 / 56.5.
los_perceive 1 (4 seeds) vs A8 at seeds 1-4 (local): carrhae 44.6 vs 44.6, adrianople 53.3 vs 53.2, bannockburn 53.1 vs 53.1, rocroi 60.1 (1/4) vs 57.5 (0/4), leuthen 88.1 (3/4) vs 87.4 (3/4).
Trace notes: with the HA set, Carrhae horse archers (500-man elements in cav_loose, 2 ranks x 2.5 m = ~625 m frontage) still come into hand contact: when an element turns to evade, its rigid 600 m front sweeps into the square's faces. Same scenario with the HA elements at 4 ranks (local, 8 seeds): A 43.5 (1/8) -> HA 50.3 (3/8). ha_standoff's flank exemption applies to all cavalry vs infantry, which is what moves Bannockburn (no horse archers there).

## 2026-11-30 — run 9 (RunPod; worktree at origin/main 2ea2b68, HA5 + its paired A at e404402 — A identical at both commits). 4 seeds per label, every label extended with seeds 5-8; values below are 8-seed means of the two 4-seed fidelities (historical winner wins / 8).

| battle | A9 | L250 | L250HA | L400HA | HA5 |
|---|---|---|---|---|---|
| carrhae | 45.3 (0) | 50.3 (0) | 65.9 (0) | 56.4 (0) | 77.7 (4) |
| adrianople | 58.2 (1) | 73.1 (4) | 69.8 (3) | 74.8 (4) | 68.1 (2) |
| bannockburn | 54.2 (0) | 54.2 (0) | 54.2 (0) | 54.2 (0) | 54.2 (0) |
| rocroi | 58.3 (0) | 63.4 (1) | 63.4 (1) | 58.3 (0) | 55.9 (1) |
| leuthen | 86.5 (6) | 86.5 (6) | 86.5 (6) | 86.5 (6) | 87.5 (7) |
Per 4-seed half (seeds 1-4 / 5-8): A9 carr 44.6/45.9, adr 53.2/63.1, ban 53.1/55.2, roc 57.5/59.1, leu 87.4/85.6; L250 48.0/52.5, 72.6/73.6, =, 70.8/55.9, =; L250HA 68.8/63.0, 72.0/67.6, =, 70.8/55.9, =; L400HA 58.9/53.9, 74.9/74.7, =, 57.5/59.1, =; HA5 74.5/80.8, 58.2/77.9, 53.1/55.2, 59.7/52.0, 88.6/86.3.
HA5 seeds 5-8 Carrhae: Roman losses p50 19% (source band 15-45%), Parthian p50 21% (band <=5%; A9 ~55%).
Bannockburn and Leuthen are bit-identical under loose_max_w (no open-order bodies wider than 250 m). Rocroi moves only when the cap is below the commanded-musketeer body's skirmish frontage (~375 m): L250 changes it, L400 does not. Local trace (L250HA, seed 2): horse archers still caught by Roman horse sallying from the square and then by cohorts; fire on the Romans 670-1,370 per run (A: 50-210).

## 2026-11-30 — run 10 (RunPod; worktree at origin/main e156e6e; defaults now include loose_max_w 250, mask_exact/traj_k, Hydaspes elephant switches, chief_leaves). 8 seeds = two 4-seed labels (1-4, 5-8), mean shown; historical winner wins / 8.
C = HA set + ha_bow_only + swarm_front_m 200 + ha_evade_cav + ha_disengage + feint_shoot + ha_band + loose_turn_clear 2 + ltc_pivot; B = C without loose_turn_clear/ltc_pivot.

| battle | A10 | C | C−A10 | B | B−A10 |
|---|---|---|---|---|---|
| carrhae | 50.3 (0) | 85.1 (7) | +34.8 | 78.9 (4) | +28.6 |
| adrianople | 73.1 (4) | 75.3 (5) | +2.2 | 60.5 (1) | −12.6 |
| bannockburn | 54.2 (0) | 54.2 (0) | 0 | 54.2 (0) | 0 |
| rocroi | 61.2 (2) | 59.2 (1) | −2.0 | 61.2 (2) | 0 |
| leuthen | 87.0 (8) | 88.2 (7) | +1.2 | 87.0 (8) | 0 |
Halves (1-4 / 5-8): A10 48.0/52.5, 72.6/73.6, 53.1/55.2, 67.9/54.5, 88.3/85.7; C 84.2/86.0, 82.4/68.1, =, 59.8/58.5, 86.5/89.8; B 78.0/79.7, 57.8/63.2, =, 67.9/54.5, 88.3/85.7 (B bit-identical to A10 on Rocroi, Leuthen, Bannockburn).
Carrhae loss medians (halves): A10 Romans 2.0/5.9%, Parthians 60/56%; C Romans 26.8/34.3%, Parthians 14.8/11.9%; B Romans 16.2/21.6%, Parthians 31.6/38.7%. Source bands: Romans 15-45%, Parthians <=5%.

## 2026-12-02 — run 11: which of today's adoptions cost the held-out set (RunPod; main 8050d09 = engine of a087603; old = 118189c)
Seeds 1-16 for every label: four 4-seed jobs (seed offsets 0/4/8/12), and each battle's value is the mean of the four 4-seed fidelities. Each variant turns one switch off on main through BSIM_TUNE. Off is 0 for every switch except nobay_k, which goes 2 -> 1.

**Baseline check**
| build | adrianople | carrhae | leuthen | rocroi | bannockburn | mean |
|---|---|---|---|---|---|---|
| old 118189c, seeds 1-4 | 88.7 | 83.2 | 70.7 | 66.3 | 62.0 | 74.2 |
| old 118189c, 16 seeds | 85.8 | 79.2 | 71.0 | 60.9 | 58.1 | 71.0 |
| main, 16 seeds | 87.7 | 75.9 | 72.2 | 58.0 | 51.7 | 69.1 |
| main − old (16) | +1.9 | −3.3 | +1.2 | −2.9 | −6.4 | −1.9 |

The 74.2 in the README came from a lucky 4-seed draw: the old build at seeds 1-4 reproduces it exactly. At 16 seeds the drop is 1.9, not 5.8. Most of it is Bannockburn (−6.4), which is lower in all four seed groups (old 56.0-62.0, main 50.7-53.2).

**One switch off on main** (delta = off − main; positive means the switch costs the held-out set)
| switch off | adrianople | carrhae | leuthen | rocroi | bannockburn | mean | training delta at adoption (seeds) |
|---|---|---|---|---|---|---|---|
| breach_once_k | +2.7 | +3.1 | +0.8 | +0.3 | +2.2 | +1.9 | −11.3 (4, local) |
| bend_k | +3.2 | +3.2 | +0.3 | -0.3 | +1.7 | +1.7 | −8.4 (24, with press_wall_k) |
| fug_interval_k | +2.1 | +1.9 | -1.8 | +3.2 | +0.4 | +1.2 | −2.2 (24) |
| line_threat_k | +3.0 | -0.8 | +0.5 | +2.5 | -0.2 | +1.0 | −1.4 (24) |
| wheel_room_k | +2.4 | +0.9 | +0.9 | +0.7 | +0.0 | +1.0 | +0.1 (24) |
| halt_feed_k | +1.4 | +0.3 | +1.0 | +0.6 | +0.3 | +0.7 | +14.7 (16) |
| plate_blow_k | +0.0 | +0.4 | +0.0 | +0.0 | +3.1 | +0.7 | +0.7 (24) |
| wall_walk_k | +1.1 | +2.4 | +0.0 | +0.0 | +0.0 | +0.7 | −2.3 (4, local) |
| dry_et_k | +0.0 | +0.0 | +0.7 | +2.0 | +0.2 | +0.6 | +2.3 (8) |
| screen_k | +1.5 | -0.2 | -0.4 | +2.5 | -0.4 | +0.6 | −0.9 (24) |
| blow_fatigue_k | +1.3 | +3.8 | -3.5 | +1.8 | -0.8 | +0.5 | +12.1 (24) |
| breach_coh_k | +1.7 | +0.5 | -0.3 | +0.3 | +0.1 | +0.5 | −2.0 (24) |
| router_pass_k | -0.1 | +0.5 | +0.7 | +0.9 | +0.4 | +0.5 | −9.0 (24) |
| horse_lane_k | +1.7 | -0.8 | -0.2 | +0.2 | +1.0 | +0.4 | −3.7 (24) |
| no_pursue_k | +0.0 | +0.2 | +0.7 | +0.5 | +0.7 | +0.4 | +5.2 (24) |
| sweep_k | +1.1 | +1.7 | -0.7 | +1.3 | -1.4 | +0.4 | +1.1 (24) |
| nerve_once_k | +1.8 | -2.0 | -0.7 | +1.7 | +0.4 | +0.3 | +10.9 (24) |
| press_wall_k | +1.6 | -0.8 | +0.7 | -0.1 | +0.0 | +0.3 | −8.4 (24, with bend_k) |
| push_order_k | +0.4 | +0.3 | +1.5 | -0.5 | -0.3 | +0.3 | −1.4 (24) |
| helpless_k | +2.2 | -1.3 | -0.6 | +0.0 | +0.5 | +0.2 | +0.5 (24) |
| horse_doctrine_k | +0.0 | +0.0 | +1.5 | -0.4 | +0.0 | +0.2 | +1.2 (8) |
| repulse_k | +1.2 | +0.0 | -0.4 | -0.3 | +0.2 | +0.2 | +0.2 (16) |
| shield_hand_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.2 | +0.1 | −2.4 (24) |
| arrow_energy_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +2.4 (24) |
| chariot_wheel_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Hydaspes only |
| chief_post_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | −0.9 (16, chief set) |
| chief_rumour_k | +0.0 | +0.0 | +0.0 | -0.2 | +0.0 | -0.0 | −0.9 (16, chief set) |
| driven_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Thermopylae only, noise |
| dust_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Cannae only, noise |
| edge_ground_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Waterloo only, noise |
| eleph_amok_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Hydaspes only |
| first_break_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.7 (4, Hydaspes only) |
| ground_rest_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Hydaspes only |
| nobay_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Cowpens −1.1 (4) |
| retire_face_k | +0.0 | +0.0 | +0.0 | +0.1 | +0.0 | +0.0 | −2.2 (24) |
| screen_pass_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +1.4 (16) |
| standard_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Pydna only, noise |
| unwilling_k | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 | Leuctra only |
| chief_shield_k | +0.0 | +0.0 | +0.0 | -0.9 | +0.0 | -0.2 | −0.9 (16, chief set) |

**Conclusions**
- **No switch costs the held-out mean 3 or more.** The largest costs are breach_once_k (+1.9) and bend_k (+1.7). Both were adopted on a negative but not WORSE training A/B (−11.3 at 4 seeds; −8.4 at 24 seeds with press_wall_k). These are the two adoptions whose generalisation is weakest: they cost the training suite and the held-out set together.
- **Per battle, a few switches cost 3 or more**: bend_k (adrianople +3.2, carrhae +3.2), breach_once_k (carrhae +3.1), fug_interval_k (rocroi +3.2), plate_blow_k (bannockburn +3.1), line_threat_k (adrianople +3.0). Single-battle moves of about 3 at 16 seeds are near paired noise.
- **Bannockburn −6.4 has no single-switch culprit.** The biggest single switch is plate_blow_k (+3.1), then breach_once_k (+2.2) and bend_k (+1.7). The rest of the loss comes from changes since 118189c that have no switch (data, library or ungated engine changes), or from switches interacting. Next step: a joint off-variant (plate_blow_k + breach_once_k + bend_k), then bisect 118189c..a087603 on Bannockburn alone.
- **Big training gains carried no held-out cost**: halt_feed_k (+0.7), blow_fatigue_k (+0.5, though leuthen −3.5 when it is off), nerve_once_k (+0.3), no_pursue_k (+0.4).
- **Bit-identical on all five held-out battles (0.0)**: arrow_energy_k, chariot_wheel_k, chief_post_k, driven_k, dust_k, edge_ground_k, eleph_amok_k, first_break_k, ground_rest_k, nobay_k, retire_face_k, screen_pass_k, standard_k, unwilling_k. shield_hand_k, chief_rumour_k and chief_shield_k move less than 1.
