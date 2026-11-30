# Morale audit #1, #2 and #3 (plus #4 and #5): strip the compensations

Base f34c534. Patch: `/tmp/claude-0/morfix.diff`. Nothing is committed. All switches default to off, so the defaults run bit-identical to the old code.

All evals ran on the pod over the whole suite (15 real battles plus tests), 4 seeds each. The base label is `morfix_b`.
- At 4 seeds, the summed real-battle noise threshold is ±24, and a single battle swings ±8. For example, Agincourt under the same mechanism scored −3.8 in one run and −17.9 in another.
- The x_chief=2 rows are paired with their own base, `morfix_bx2`.

## What was built (all in the patch)

| switch | mechanism (formula, source) |
|---|---|
| `mor_cap_fix` (#2, already present) | A cap may limit recovery but never discard a drain. Under `mor_relax` the cap is gone entirely. |
| `mor_relax` (#3) | Recovery is `k (target - M)`, applied per band; the cap is removed and the `contact_rec_k`/`blow_only` exception is bypassed. **target** = `morale0 + 0.08 aura`. **k** = `rec_k0 (0.4+0.6 officers)(0.5+quality)(1+aura)(1+0.3 [support])(1+fb)`, times 0.3 under fire or face to face. Sources for k:<br>• `rec_k0` = 0.02/min is derived from morale_cohesion.md §7 (Routing→Wavering in 10-30 min, Wavering→Steady in 30-90 min). Using the doc's thresholds and target 1 gives k = 0.011-0.034 and 0.008-0.023; 0.02 lies in both ranges. It is also the doc's own b1 in §9.1.<br>• Quality: §7 "veterans faster", using the same form as the rally odds.<br>• Leader ×(1+aura): §7, leader present ×2.<br>• Support ×1.3: §7, reserve within 300 m.<br>• Contact ×0.3: §7, "under fire ×0.3"; Sabin JRS 2000 p.15 (accumulated loss and fatigue).<br>• Above its target a band now relaxes down (a leader who has left loses his lift). |
| `army_news` (#1) | **Drain and threshold.** The `m_army_drain × demoralization` drain is gone. The army breaks on `bad_frac > army_break × resolve` only; the chief is counted once, through `resolve`.<br>**Leader loss.** It is a one-time shock of morale 0.05 and cohesion 0.10 (morale_cohesion.md §9.1). This is multiplied by the leader's standing (charisma, ×1.5 if he leads from the front, the same quantity as his aura) and by the caller's killed : fled : wounded proportion. It is full within his aura radius and falls as r/d beyond (collapse_triggers.md:46; Gesta Guillelmi II.18). The chief's loss reaches the whole army; a subordinate's reaches his own command.<br>**Elite breaking.** It is a one-time shock in the contagion shock's form and unit, `m_contagion_shock × Δmin(4·S, 2)` (morale_cohesion.md §5). S is the share of the army's men in elite bodies that have broken, each body counted once, so the result does not depend on how many elements the corps is split into. Zama can no longer reach 1.11 from 15 elements. The ×2 local contagion for elites is dropped.<br>**What is removed.** The four-fold count of the chief's loss and the +0.8 at the army break.<br>**Kept level and rally.** The kept level decays with τ = 900 s and is used for display only. Rally odds are multiplied by `(1 − bad_frac)`, replacing the step ×0.2 once demor > 1. |
| `router_mor_k` (#4, 1 = old) | Routers passing through a body still break its ranks (cohesion), but the extra morale write is gone; contagion already counts the overlapping router. |
| `flank_union` (#5) | The flank weight is the union over enemy bodies: each enemy counts once, by the maximum of its threat, wrap and contact contributions. This adds `threat_by`/`wrap_by` lists (tactics.rs, plus one line in combat.rs). |

There is also a `BSIM_DEBUG_ARMY` trace, every 10 minutes, of `bad_frac`, the threshold, `resolve`, the demoralization level and whether the chief is gone.

The 0.08 aura lift, the 0.3 contact factor and the 1.3 support factor are anchors from the old cap or the doc, not fits. The 0.08 lift is the one that remains unsourced.

## Results (real battles, delta against `morfix_b`, 4 seeds)

| battle | base | #2+#3 (`f23`) | #1 alone (`f1`) | **#1+#2+#3 (`f123`)** | f123+x_chief2 | f123+x2+#4+#5 |
|---|---|---|---|---|---|---|
| Agincourt | 79.8 | −12.9 | −5.3 | **−10.2** | −17.9 | −17.1 |
| Austerlitz | 85.9 | +5.3 | −8.1 | **−6.4** | −6.4 | −9.9 |
| Cannae | 74.1 | +0.6 | −5.9 | **+1.1** | +1.1 | +4.8 |
| Cowpens | 80.6 | −7.3 | −2.2 | **−4.4** | −4.4 | −1.4 |
| Cynoscephalae | 76.0 | +8.8 | +1.3 | **−3.8** | −0.6 | +8.5 |
| Gaugamela | 77.2 | −0.6 | +2.9 | **−6.5** | −8.8 | −10.0 |
| Hastings | 70.4 | −6.7 | +6.1 | **−4.9** | −4.5 | −4.9 |
| Hydaspes | 81.8 | −14.3 | +9.0 | **+2.4** | +4.9 | +3.3 |
| Leuctra | 53.6 | −7.8 | +2.1 | **−3.4** | −3.4 | −3.2 |
| Marathon | 73.5 | −1.1 | −0.7 | **−1.1** | −1.1 | −7.7 |
| Pharsalus | 97.2 | −0.3 | −22.6 | **−16.8** | −16.8 | −23.4 |
| Pydna | 79.8 | +5.5 | −2.0 | **+3.2** | +3.2 | +3.9 |
| Thermopylae | 74.7 | −6.6 | −7.3 | **−3.0** | −3.0 | −1.1 |
| Waterloo | 70.3 | −7.1 | +1.4 | **−3.2** | −3.2 | −2.2 |
| Zama | 80.7 | +1.2 | −10.4 | **−4.7** | −4.7 | −23.2 |
| **sum** | | **−43.3** | **−41.7** | **−61.7** (WORSE) | −65.6; −30.8 against its own base `bx2` | −83.6; −48.8 against `bx2` |

Earlier forms of the same switches, measured on the way:
- **Constant-magnitude versions** (the chief shock kept at 0.3; the elite shock capped at 0.3 with 8×share):
  - #2+#3: −71.8.
  - #1: −20.4.
  - #1+#2+#3: −38.3 (Agincourt −12.6, Austerlitz −9.3, Cowpens −7.9, Hastings −5.5).
- **#4** on top of that: −40.2, so #4 is neutral (−1.9).
- **#5** alone: −6.9, neutral (Hydaspes −10.9, Pydna −8.0; Leuctra +5.2, Agincourt +4.7).
- **unans_harm_k=1 (audit #6)** alone: −25.1, of which Cannae is −18.4.
- **rec_k0 = 0.04** (the old m_recover): −29.7. **rec_contact = 0.5**: −97.5 (Pharsalus −43.8).

These rec_k0 and rec_contact checks were sensitivity tests only. The rec_k0 value was not chosen by score.

**Verdict.** The mechanisms are correct, but together they score −62 at 4 seeds, which is clearly worse (threshold 24). Do not turn them on by default until the missing mechanisms below exist. Recommended to turn on now: `router_mor_k=0` (neutral and correct). Every other switch should stay off pending those mechanisms.

## Battles dropping by more than 5: traces and what the old compensation stood in for

**Pharsalus (f123 −16.8; #1 alone −22.6).**
- With `BSIM_DEBUG_ARMY`, seed 2: Pompey leaves at 07:40. In base, `demor` rises to 0.375 and `resolve` falls to 0.6, so `thr` = 0.53→0.266, and the army breaks at 08:02 with `bad_frac` 0.27. Under #1, `thr` is 0.30 and `bad_frac` plateaus at 0.27-0.30, so the army never breaks.
- The 4-fold chief count stood in for **the moral shock of a fresh reserve committed at the decisive moment**. Caesar's third line came in fresh and "all turned their backs" (BC 3.94). collapse_triggers.md implication 6 says: "Reserve commitment at the decisive moment (Pharsalus, Waterloo) should carry a morale shock to the enemy flank, not only added manpower."
- This is missing. Proposal: when an uncommitted body first enters contact, it delivers a one-time shock to the enemy bodies it strikes and to those that see it. Use the contagion form, scaled by its men as a share of the enemy in view and falling off with distance.

**Agincourt (−10 to −18).**
- The default `chief_of` breadth-first search makes **Clignet de Brebant, a cavalry wing commander**, the French "chief". d'Albret sits at depth 2 under "Vanguard", which has no leader. For the English, the search picks Erpingham's archer captains, not Henry.
- In base, Clignet is wounded or killed at about 10:46. The 4-fold count then gives every French body a permanent drain and lowers the threshold, and that is what makes "French army collapses within 3 h" pass. Under #1 alone the French army never breaks (`fr_breaks` 25%) and the English lose 52%.
- Choosing the real chief (`x_chief=2`) is necessary, but it is not sufficient: it ranged from −3.8 to −17.9 across runs.
- The real missing mechanism is the **crush**: the vanguard pressed between woods, unable to fight or flee, killed in place, with the battles behind seeing the slaughter. That belongs to combat and compression (compression_crush.md), not to morale. In v123, seed 1, the French vanguard routs within 15 minutes of contact instead of being destroyed in place.

**Austerlitz (−6.4; #1 alone −8.1).**
- In base, the Russian Guard is split into thirds and squadrons. Each one adds demoralization, up to 0.625 by 13:22, which lowers the Allied threshold from 0.71 to 0.58. The army breaks at about 26,600 s with `bad_frac` around 0.44.
- Under #1, `bad_frac` peaks at about 0.42 against 0.71, and `allies_break` falls from 75% to 0%.
- The compensation stood in for a **per-scenario `army_break` of 0.65, which is an outcome knob** (VALIDATION.md; rates_audit M53). morale_cohesion.md §8 says the break is "25-40% of frontline units broken within an hour", that is, a fraction of the committed line and a rate, not 65% of the whole army.
- Proposal: compute `bad_frac` over committed bodies, with a 1 h window, and derive the threshold from it, retiring per-scenario `army_break`.

**Zama (#1 alone −10.4; f123 −4.7).**
- In base, Carthaginian demoralization reaches **3.40** by 6,600 s (seed 1, per-element elite counting). The threshold falls from 0.83 to 0.58, and the army breaks at 08:20.
- Under #1, demoralization peaks at 0.10. The break comes at 08:54 (85%) in seed 1, and never in seed 2, where the Romans break first in both arms.
- The compensation stood in for the **return of Masinissa's and Laelius' horse onto the rear of Hannibal's third line** (Polybius 15.14). That needs the rear/flank drain and the cavalry's return to work. It is combat and command, owned by another agent.

**Cowpens (f23 −7.3; f123 −4.4) and Hydaspes (f23 −14.3; +2.4 with #1).**
- The checkpoint table for #2+#3: militia not back through the intervals, Washington's dragoons not striking, British captured 0.14→0.06, American losses 0.11→0.19.
- The constant leader/support recovery rallied Morgan's militia and dragoons back to Steady in about 15 minutes. Gap-closing at k0 = 0.02 takes 40-70 minutes, and with k0 = 0.04 Cowpens is +0.7.
- Nothing is missing here. The doc's own range (§7, 30-90 min) is the anchor. The −4.4 is the cost of using the sourced rate.

**Hastings (f23 −6.7) and Waterloo (f23 −7.1).**
- Hastings: Fyrd (western shires) 4, seed 2, `BSIM_DEBUG_MOR`.
  - **Before contact.** In base, every body sits at the old cap (0.90; morale0 0.80 + 0.05 + 0.08 aura). The constant terms put it there, and they also cancel the fatigue drain (0.003/min, a rate applied to a state). Under relax, it rests at 0.79.
  - **Under archery.** Unanswered fire costs a flat 0.027/min, whatever the harm. Old recovery cancelled it. Under relax, the fyrd falls 0.79→0.54 in 6 minutes and breaks before the Breton charge, and the English army breaks at 10:31.
  - **Effect on checkpoints.** `breton_rout` falls to 25% and `en_breaks` is early.
  - Waterloo #2+#3 shows the same pattern: Allied squares break under the grand battery, the Allies break at about 28,700 s, before Bülow and the Guard arrive.
- The old compensation stood in for audit **#6**: unanswered fire should be a multiplier on harm (du Picq; Carrhae and Arsuf show fire borne for hours), not a constant.
- The existing switch `unans_harm_k=1` is only a partial form: alone −25 (Cannae −18). It needs the full #6 rebuild, a loss term × (1 + u·[cannot reply]).
- Fatigue should **lower the target**, not drain at a constant rate (the same rate-on-a-state error as #1).
- With #1 also on, Waterloo's loss is mostly hidden, because 82% of the Allies' old drain was the army drain.

**Gaugamela (f123 −6.5; #1 alone +2.9).** This is noise at 4 seeds. It was −0.5 in the earlier v123 run. Not traced further.

## Not done or open
- Leader-risk probability was not touched.
- The missing mechanisms named above were not implemented, because they belong to combat, command or other agents' areas, or need their own A/B: the reserve shock, committed-line army break, the crush, fatigue in the target, and #6.
- The 0.08 aura lift remains unsourced.
- The worktree has been removed and the patch kept.
