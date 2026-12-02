# Contagion and army drain: why bodies break with almost no loss

Agent ct_. Question: at Cannae the Roman maniples rout after about 6 minutes of melee at about 1.2% losses, and the
drain table said the morale they lost before routing was 42% contagion, 30% army term and 6% losses
(circ_cannae_report.md, rout_attrition_report.md). Other battles show the same pattern. What makes the contagion and
army terms so large?

**Short answer: they are not large. The table hid the real driver.** Before the army break, the Roman maniples are
broken by the breach shock (`open_breach`, combat.rs). It costs 0.12 x (1.3 - 0.6 q) of morale and fires again every
60 s for as long as the breach condition holds. That condition is cohesion < 0.35 with the line driven in. None of
this was logged in the drain table. The 30% army share comes only from routs after the army has broken. The fix makes
the breach a one-time shock per breach, of sourced size (`breach_once_k` = 2). It is adopted.

## 1. Measuring

`BSIM_DEBUG_MOR` traces of single bodies, and a temporary per-rout log, not committed. For each rout the log gave the
drain over the decline window, from the last tick at full morale to the rout. It split that drain into the logged
terms (`mdrain_acc`), the breach shock, the other unlogged writes (router passage, reserve shock, news and leader loss,
charge failures) and the residual. The residual is mostly band weighting: fear terms load the rear band by `wf_r`, and
there is the own-rear-melting term.

**Cannae, seed 2, Hastati C 3.** Morale steps 0.771 -> 0.647 -> 0.514 -> 0.382 at 60 s intervals (t = 2812, 2872,
2932 s). These are three breach events of 0.117 each, all at cohesion 0.00. Before them the logged drain was about
0.016/min of loss, with contagion at 0. Hastati R 4 and Principes C 4 show the same thing: four breach shocks of 0.116
each take a maniple from about 0.77 to the rout threshold, at 0.2-0.4% losses.

**Share of the drain over the decline window, Roman routs, Cannae.** Seeds 1 and 2, current defaults.

| Routs | n | loss | contagion | army | breach (unlogged) | other unlogged | logged shock/push |
|---|---|---|---|---|---|---|---|
| before the army break, s1 | 62 | 4% | 10% | 0% | **66%** | 15% | 3% |
| before the army break, s2 | 53 | 6% | 11% | 0% | **55%** | 22% | 4% |
| after the army break, s1 | 49 | 1% | 22% | **50%** | 5% | 18% | 1% |
| after the army break, s2 | 58 | 1% | 25% | **44%** | 4% | 22% | 0% |

The same log over all 15 battles (seed 1) shows the breach shock is the largest term in the low-loss routs before the
army break:

| Battle and side | Breach share before the break |
|---|---|
| Cannae Romans | 66% |
| Thermopylae Persians | 65% |
| Cannae Carthaginians | 53% |
| Cynoscephalae Macedonians | 52% |
| Hydaspes Macedonians | 46% |
| Pydna Macedonians | 38% |
| Leuctra Thebans | 31% |
| Cynoscephalae Romans | 29% |

In the same routs, contagion is 0-24% and the army term 0% (except where an elite rout has added demoralization).
After the army break the army term is 44-85% in every battle.

## 2. Root causes

1. **The drain table was blind to the shocks.** `mdrain_acc` logged only the per-tick drain vector. The breach shock
   (combat.rs `open_breach`), the army-break shock (-0.15 x sens to every body, morale.rs `army_phase`), the reserve
   and news shocks, the leader-loss shock and the router-passage drain all wrote morale directly. With the largest
   term missing, the small per-tick contagion drain (0.02/min at saturation, exactly the sourced rate) and the post-break
   army drain made up most of what was left. The table also pooled routs before and after the army break.
2. **The breach shock repeats.** `open_breach` sets a 60 s breach state (`breach_left`, `flank_hit_left`). When it
   lapses, the same breach is detected again while cohesion < 0.35 and the line is still driven in, and the full shock
   is taken again. A maniple whose cohesion has fallen to 0 takes -0.12 x sens every minute, about 0.12/min. That is
   six times the sourced continuing contagion rate. The 0.12 has no source (rates_audit.md X28: "U, none";
   constants_audit.md X-17).
3. **The army term is large only after the break.** At the break, `demoralization += 0.8` (a standing 0.048/min drain
   to every body) and a one-time -0.15 x sens. It is zero before the break, unless an elite body has routed. This is
   the general retreat, and `army_news` already exists as its replacement (WORSE alone, -53.4, combat_realism_report.md).
   It is not what breaks the maniples at 1-2% losses, so it is not changed here.
4. **Contagion itself is close to its source.** The continuing term is `m_contagion` 0.02/min x min(4 x fleeing/seen, 1)
   x (1 - 0.5 aura) (morale_cohesion.md 5: 0.02/min while a neighbour routs, halved with a leader present). The one-time
   term already takes only the increment in the share seen broken (`rout_shock_k`). Other candidate causes were
   checked:
   - Fugitives passing through: the router-passage write is 0% of the drain (`router_mor_k`).
   - Per-tick against per-minute: the rates are per minute, multiplied by dtm.
   - Double counting with `cascade_k` or `contag_gap`: neither writes morale.

   None of these is a material cause. One small excess remains (see Still open): the one-time hit saturates at
   0.07 x 2 = 0.14, above the sourced 0.05-0.10.

The cohesion collapse that arms the breach is upstream. It falls from 1 to 0 in about 2-5 minutes of melee at under 1%
loss (Hastati R 4: 0.93 -> 0.26 between t = 1976 and 2094 s). That is in the melee and push code, which belongs to the
melee owner.

## 3. Fix: `breach_once_k` (tuning.rs; combat.rs `open_breach`; morale.rs re-arm)

- **Once per breach.** The breach's morale shock is taken once. A body that has taken it (`breach_shk`) takes no new
  shock when the same breach is detected again. The shock re-arms when its files close, at cohesion >= 0.35, the breach
  test's own threshold.
- **The continuing harm.** While the enemy is inside, the continuing harm is the flank state the breach sets. With
  `flank_harm` on (adopted), that is x2 on the loss harm (morale_cohesion.md 3, "flank threat x2.0", du Picq's turned
  flank). The fear of a surprise is front-loaded (morale_cohesion.md 3: x1.5-2 "for the first 2-3 minutes" only). The
  breach state, the -0.2 cohesion and the flank relabel are unchanged.
- **`breach_once_k` = 2.** The shock is also sized as the one-time morale hit of the same source: `m_contagion_shock`
  0.07 x (1.3 - 0.6 q). This is morale_cohesion.md 5, "one-time morale hit of 0.05-0.10", and its summary, "0.07 per
  routing neighbour". It replaces the unsourced 0.12. `breach_once_k` = 1 keeps 0.12, taken once.
- **Accounting (no behaviour change).** The breach shock is now added to `mdrain_acc[7]`, shown as
  "push+shock+breach", and the army-break shock to `mdrain_acc[5]`. `battlesim run` prints a second drain line for the
  routs before the army break. With defaults, Cannae s2 before the break now reads: contagion 26%, army 0%,
  push+shock+breach 52%.

**Default: 2 (adopted).** The A/B was run with the switch at 0 against 2. Ablation: `BSIM_TUNE='{"breach_once_k":0}'`.

## 4. Gate

The pod's web terminal returned 404 throughout, so the gate was run locally on 3a85e44, seeds 1-4 for every battle.

**A/B, battle fidelity per battle, 4 seeds:**

| Battle | Base | v1 (once, 0.12) | v2 (once, 0.07, adopted) |
|---|---|---|---|
| Agincourt | 87.2 | 90.0 | 87.7 |
| Austerlitz | 75.7 | 66.0 | 70.6 |
| Cannae | 67.1 | 73.5 | **74.9** |
| Cowpens | 74.9 | 73.7 | 73.8 |
| Cynoscephalae | 73.2 | 76.4 | **77.9** |
| Gaugamela | 82.7 | 82.9 | 81.0 |
| Hastings | 64.3 | 65.8 | 62.8 |
| Hydaspes | 75.5 | 77.4 | 77.0 |
| Leuctra | 60.8 | 59.9 | 59.4 |
| Marathon | 79.0 | 79.3 | 79.9 |
| Pharsalus | 81.0 | 79.4 | 73.7 |
| Pydna | 84.9 | 85.8 | 84.4 |
| Thermopylae | 77.9 | 79.7 | 72.9 |
| Waterloo | 74.8 | 74.3 | 72.4 |
| Zama | 78.7 | 78.8 | 78.0 |
| **Sum delta** | | **+5.2** | **-11.3** |

Both variants are neutral against the threshold of ±40. v2 is adopted over v1 because it removes the unsourced 0.12;
realism wins over score. Cannae, 8 seeds: 67.7 -> 74.3 (v1 73.6), and `rom_army_breaks` 08:00 -> 08:38 (window
08:30-13:00). The same check after rebasing onto d19465c (unwilling_k, eleph_amok_k, wall_walk_k): 68.8 -> 74.5, and
`rom_army_breaks` 08:02 -> 08:49. `battlesim inv` on Cannae seeds 1-4 after the rebase: 0.

**Physical invariants.** `battlesim inv`, 15 battles x seeds 1-4: **0** in every count, base and v2.

**Realism audit.** 15 battles x seeds 1-4, snapshots every 300 s, mean per run:

| Metric | Base | v2 |
|---|---|---|
| drift_idle | 0.00 | 0.00 |
| overlap, enemy_in, teleport, rout_thru, melee_far | 0 | 0 |
| face3 | 2.90 | 3.71 |
| face3 rate | 18.6% | 19.6% |
| holes | 1.39 | 1.50 |
| blob | 2.67 | 3.08 |

The face3 rise comes with more formed bodies near the enemy (face3_n +23%). Lines that no longer melt in minutes are
sampled longer. The rate rises in Austerlitz (28.6 -> 32.2%), Cynoscephalae (20.8 -> 24.7%) and Hastings
(13.0 -> 16.2%), and falls in Pharsalus, Pydna and Thermopylae. This is facing behaviour that the longer fights expose,
which is the facing owner's area. The judged metric, drift_idle, is unchanged.

## 5. Losses at rout and army break, before and after

Median over seeds 1-4 of the per-seed p50 losses at rout for routs before the army break:

| Battle | Side | Base | v2 |
|---|---|---|---|
| Cannae | Romans | 1.6% | **9.2%** |
| Cannae | Carthaginians | 8.3% | 14.4% |
| Thermopylae | Persians | 2.2% | **15.2%** |
| Cynoscephalae | Macedonians | 2.0% | 6.5% |
| Cynoscephalae | Romans | 8.1% | 15.7% |
| Pydna | Macedonians | 9.2% | 11.8% |
| Pydna | Romans | 13.0% | 20.0% |
| Pharsalus | Pompeians | 4.6% | 8.3% |
| Austerlitz | Allies | 8.3% | 17.4% |
| Austerlitz | French | 13.5% | 19.2% |
| Hastings | English | 11.4% | 15.6% |
| Hastings | Normans | 15.6% | 19.9% |
| Leuctra | Spartans | 4.2% | 3.9% |
| Leuctra | Boeotians | 8.1% | 21.5% |
| Hydaspes | Macedonians | 10.4% | 20.6% |
| Zama | Carthaginians | 7.7% | 8.8% |
| Zama | Romans | 10.8% | 13.2% |
| Marathon | Persians | 8.2% | 7.8% |
| Waterloo | Allies | 41.2% | 45.5% |
| Waterloo | French | 42.4% | 44.9% |

Army break times, median of the seeds that broke:

| Battle | Army | Base | v2 | History |
|---|---|---|---|---|
| Cannae | Romans | 08:00 | **08:56** | 08:30-13:00 |
| Cynoscephalae | Macedonians | 09:56 | 10:21 | 10:30-12:30 |
| Austerlitz | Allies | 13:10 | 15:37 | |
| Zama | Carthaginians | 08:46 | 09:16 | |
| Hastings | English | 12:06 (2 of 4 unbroken) | 12:49 (2 of 4) | 16:00-18:30 |
| Pydna | Macedonians | 16:31 | 16:42 | 16:00-18:00 |
| Pharsalus | Pompeians | 08:44 (0 unbroken) | 08:45 (2 of 4 unbroken) | |
| Waterloo | French | 20:36 (0 unbroken) | 20:39 (2 of 4 unbroken) | |

Agincourt, Cowpens, Gaugamela, Hydaspes and Marathon are within a few minutes of their base times.

## Masked mechanisms (where the score drops)

- **Pharsalus -7.3, Waterloo -2.4.** The Pompeian army does not break in 2 of 4 seeds; the French in 2 of 4. The
  repeated breach shock was finishing the defeated wing. What should take its place is the killing and the
  envelopment, not a repeated shock.
- **Austerlitz -5.1.** The Allied break comes 2.5 h later.
- **Thermopylae -5.0.** The Persian assault columns now hold to 15% losses before breaking, not 2%. The Greek
  checkpoints that depend on quick Persian repulses lose.

## Still open

- **The cohesion collapse at under 1% loss** (melee and push owner). It is what arms the breach in the first place.
- **The one-time contagion hit saturates above its source.** `rout_shock_k` uses f(S) = min(4S, 2), so the hit can
  reach 0.14 against a sourced 0.05-0.10.
- **The post-break army drain** (+0.8 demoralization as a standing drain). `army_news` exists for it but is WORSE
  alone; it needs the morale base.
- **Unlogged shocks.** The reserve, news, leader-loss, charge-failure and router-passage writes are still not in
  `mdrain_acc`. They were 0-6% of the pre-break drain here, but up to 21% after the break at Cynoscephalae and Pydna
  (the chief's loss).
- **Facing.** face3 exposure rises with the longer fights.
