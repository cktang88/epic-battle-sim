# push: depth/pressure law and push->morale coupling (deep dive)

Patch: /tmp/claude-0/push.diff (against 572dd21). All switches default off; with defaults the code paths are unchanged
(depth law constants reproduce 0.5/4 exactly; give_ground and the ground decay only run when a push_ground switch is on).

## Root causes (trace evidence, Leuctra seed 1, BSIM_DEBUG_MELEE / BSIM_DEBUG_MOR)
1. **Depth saturates by 12 ranks.** depth_f = 1 + 0.5 ln(1 + r/4): 50 ranks 2.30 vs 12 ranks 1.69 (x1.36). Column vs Spartiates
   pressure 503 vs 410 on 52 m: s ~ 0.1, i.e. a creep. Xen. Hell. 6.4.12/14 and Diod. 15.55 credit the 50-deep mass; Delium
   (25 vs 8, Thuc. 4.93-96) and Nemea (Xen. 4.2.18) give the same result. Polybius 18.30.4: rear ranks "by the sheer pressure
   of their bodily weight add to its force".
2. **Ground given costs nothing.** The push morale drain is m_push*push_tick, a rate on the instantaneous balance; bout
   step-backs (8 m each, most of the ground actually lost) carry no morale cost (bout_shock_k=0), and nothing grows with the
   ground already given. Spartiates trace: push=0.00 most minutes, morale 0.92 after an hour face to face with the column.
3. **Column/Sacred Band target drift (not fixed, reported).** The column's goal is re-aimed at the Lacedaemonian horse
   (goal (1614,1900) -> (1560,1583) at t=84 s), so it strikes the inner mora (x 1553) instead of the king (x 1614). The
   Sacred Band gets its order at 13:05 and is in contact at 13:07 (timing right), but it hits the inner mora west of the
   column, not the extending right wing on the column's shoulder (Plut. Pel. 23.2). The column then takes a flank contact
   from allied block 6 (crowd 0.625), and its pressure on the Spartiates drops to 322 vs 413: it loses that pair.
4. **No killing at the Spartan right.** Melee lethality ~0.0009/man/min (melee_mult 0.1, Sabin calibration); even in
   Boeotian wins, Spartiates dead is about 0.3%. A disorder casualty multiplier (x1 to x3) was tried and made no
   difference, so it was dropped. Reaching 400 of 700 needs a different mechanism (killing at the collapse, or fighting
   over the king's body), not the push law.

Sacred Band unit (ancient.json): quality/discipline 0.95, drill 1.5, experience 0.85, motivation 0.95, leads_from_front
Pelopidas. That is consistent with Plut. Pel. 18-19 (picked, state-kept, full-time, paired lovers). Nothing to change.

## Switches (tuning.rs)
- `depth_k`, `depth_n0` (default 0.5, 4): proposed 1.5 and 16. Shallow lines barely change (6 ranks 1.48 vs 1.46; 8 ranks
  1.61 vs 1.55). Deep ones keep gaining (16: 2.04, 25: 2.42, 50: 3.11).
- `push_ground_k` (morale per metre), `push_ground_m` (scale G0), `push_ground_coh` (cohesion per metre). The blow per metre
  is k * sens * d * min(G/G0, 3), so the cost of a retreat grows with its square: a few metres of sway are free and a
  steady retreat is ruinous (Thuc. 4.96 "step by step"; Xen. 6.4.14; du Picq). Push displacement and bout step-backs both
  count. Ground given before an intact pike hedge counts at 0.2 (Pydna: the Romans fell back on the hill in order, Plut. Aem.
  20, Polyb. 18.31-32). G decays with tau 10 min after a respite.
- `push_ground_regain` 1: ground taken back by coming on again is subtracted (Sabin's bouts give nothing net).
- `push_ground_room` 1: a body pinned by its own pressing ranks has no ground cost (Polyb. 18.30.4; Hdt. 7.223).

## Fidelity
Pod, 24 runs, HEAD 572dd21 (base = defaults):
| variant | leuc | pydna | phars | cyno | cannae | zama | mara | hast | therm | sum d |
|---|---|---|---|---|---|---|---|---|---|---|
| base | 54.3 | 72.8 | 60.7 | 81.4 | 71.4 | 83.5 | 72.0 | 69.2 | 76.7 | |
| depth only | 57.4 | 69.2 | 58.5 | 80.9 | 68.4 | 84.1 | 72.7 | 72.6 | 76.0 | -1.8 |
| A dep+gk.005 coh.002 G50 | 64.7 | 80.5 | 60.9 | 74.7 | 64.2 | 85.4 | 71.7 | 70.5 | 66.0 | -3.4 |
| B = A+regain | 59.6 | 78.4 | 58.3 | 78.8 | 61.8 | 84.4 | 72.2 | 70.3 | 75.0 | -3.2 |
| C dep+gk.003 coh.001 G100 | 57.0 | 73.1 | 59.5 | 74.7 | 66.7 | 86.7 | 71.6 | 70.2 | 69.7 | -12.8 |
| E dep+gk.005 coh.002 G100 | 58.9 | 78.1 | 57.8 | 78.5 | 69.8 | 84.9 | 71.8 | 72.7 | 69.9 | +0.4 |
(push2_A may have been rewritten to 4 seeds by the pod policy change; treat it as indicative.)
Local, 32 runs, HEAD a0d54c1: base L51.5 P72.3 Ca68.6 T74.5 C78.7; A L63.0 P81.2 Ca63.4 T71.5 C74.5; B L58.5 P78.0 Ca64.6 T74.2 C76.4.

ER (E + regain + room), podab sequential A/B: see the result appended below.

## Losers and why
- Cannae: the Gallic/Spanish centre (deep_mass) breaks after about 30 minutes of being driven back (crescent_holds 62% -> 0%
  with A). Livy 22.47 has them flee and Polybius 3.115 has them give way, but the checkpoint wants the crescent to hold.
- Thermopylae: the Persian hazarabam lose bouts, step back, and rout in waves, so fewer Spartans are killed and
  leonidas_killed drops 56% -> 12%.
- Cynoscephalae: a deeper 32-rank right phalanx plus the ground term make mac_breaks rarer.

## Recommendation
Do not adopt any of these as a default yet. Leuctra and Pydna gain a lot and consistently: Leuctra +4 to +10, Pydna +5 to
+8. Hastings and Zama gain a little. Cannae, Thermopylae and Cynoscephalae lose. Variant E is neutral in sum. Leuctra's
remaining gap comes from root causes 3 and 4 (column/band target drift, and no killing at the collapse), which push laws
cannot fix. Next steps: (a) stop an attacking body's goal being re-aimed at a passing enemy (horse) when it has an ordered
point target; (b) killing at the break/collapse, for the Spartiates' 57% dead.

### ER (E + push_ground_regain + push_ground_room), podab stage 1 (4 seeds, pod)
leuc 53.6->60.6 (+7.0), pydna 79.0->70.6 (-8.4), phars +2.9, cyno +7.8, cannae -8.0, zama +2.5, mara +0.4, hast -5.8,
therm -3.4; sum -5.0, which is inside the 4-seed noise band (+-24). The run stopped after stage 1 because the pod queue was
saturated. Unclear. To decide, re-run with `podab.sh <label> '<ER json>'` after applying the diff.
