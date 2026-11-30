# Morale mechanisms behind the audit fixes: reserve shock, fire as a harm multiplier, committed-line army break, news by sight

Base commit f9d2957 (main, F1 melee bundle committed but off). Patch: `/tmp/claude-0/mormech.diff`. Nothing is committed and every new switch defaults to off, so default runs are bit-identical to before.

All A/B tests ran on the pod over the whole suite with `podab.sh` (4 seeds, extended only when unclear). The noise threshold for the summed real-battle delta is ±24 at 4 seeds, ±17 at 8 and ±12 at 16. A single battle swings by up to ±10 at 4 seeds; Pharsalus and Hydaspes are bimodal.

- **Morale base (B1):** `{"mor_cap_fix":1,"mor_relax":1,"army_news":1,"x_chief":2}`. On seeds 1-4 it is **−99.4** against the current defaults (m2_all base vs m2_alld base).
- **Joint base (J):** B1 plus the F1 bundle the coordinator named.
- **M** (the mechanisms, all on): `{"reserve_shock":1,"fire_harm":1,"fat_target":1,"army_rule":1,"news_vis":1}`.

## Verdict (8 seeds; thresholds ±17)

| comparison | real-battle sum | verdict |
|---|---|---|
| J+M vs J (joint base, the one to adopt) | **+30.1** (4 seeds: +36.7) | BETTER |
| B1+M vs B1 | **+19.3** (4 seeds: +52.4) | BETTER, marginally |
| B1+M vs current defaults `{}` | **−56.7** (B1 alone is about −99 at 4 seeds) | WORSE |

**Recommendation.** Adopt M together with the morale base and the F1 bundle: J+M is clearly better than J. M does not make the morale base beat today's defaults. The remaining gap is in four battles (Pharsalus −20, Leuctra −11, Zama −10, Cannae −6.5); each is traced below to a missing non-morale mechanism.

**Each mechanism on B1.**

| switch | result |
|---|---|
| `army_rule=1` | **clearly better** (+41.6 at 4 seeds; Agincourt +22, Zama +17, Hydaspes +6) |
| `fire_harm`+`fat_target` | **neutral**: +41.9 at seeds 1-4 but −25.3 at seeds 5-8, so +8.3 over 8 seeds. Pharsalus +32.5 then −10.0 shows the bimodality. Separately at 8 seeds: `fire_harm` −13.3, `fat_target` −12.7 (both unclear). |
| `reserve_shock` | **neutral** (−7.3 at 16 seeds); Pharsalus +22.2 at 8 seeds |
| `news_vis` | **neutral** (−2.2 at 16 seeds) |
| `army_rule=2` | on B1, +29.2 against B1 (4 seeds), less than `=1`; on J+M, against `=1`, −5.1 (4 seeds), unclear |
| `victor_holds` | on B1+M, −3.0 at 8 seeds: neutral, not recommended |

`fire_harm`, `fat_target`, `reserve_shock` and `news_vis` are correctness changes. They remove a flat constant and a rate-on-a-state, and they add the sourced mechanisms the brief asked for. They cost nothing measurable, so adopt them with `army_rule=1`.

**Once the scenario overrides are retired:** propose deleting `army_break` from all 15 scenarios and from `SideSpec`. This was not done in this patch, because the switch still reads them when it is off.

## 1. Fresh reserve shock (`reserve_shock`)

The code is `World::reserve_shock` in morale.rs; combat.rs calls it at a body's first melee contact.

**Trigger.**
- A body comes to blows for the first time.
- Its own command first came to blows more than one bout (`bout_lull_s`, 90 s) after the enemy body it strikes began fighting.
- So the opening clash of two lines, whose elements meet within seconds of each other, is not a reserve. Neither is a late element of a line that is already fighting.

**Formula.** The shock uses the contagion shock's form and unit (morale_cohesion.md §5, a one-time 0.05-0.10):

`hit_j = m_contagion_shock × [min(4·S1, 2) − min(4·S0, 2)] × aspect × (1.3 − 0.6 q_j)`

- **S:** the fresh men witness j has seen thrown in, divided by its own side's men around it. The denominator is the contagion survey's measure (own side within `m_contagion_r`, distance-weighted).
- **Incremental per witness:** each witness keeps its S (`fresh_seen`) and takes only the increment. So a reserve has the same effect however many elements it is split into, which avoids the audit #1 element-count fault.
- **Decay:** S fades with `demor_decay_s`, so the new force becomes the line it fights.
- **Struck bodies:** weight 1. The aspect factor is `flank_mult` on a flank and `rear_mult` in the rear, the same weight a blow from there carries in melee.
- **Witnesses:** weighted by `sight_weight` (see item 4: what they can see, cut by fog and line of sight). A witness takes the front aspect, since a blow landing on someone else turns no flank of its own.
- **Sources:** Caesar BC 3.94 (the third line, "fresh and unhurt"); collapse_triggers.md implication 6; Clausewitz, On War IV.4 (the moral weight of fresh reserves).

**Development (two fixes before the measured version).**
- v1 triggered on every element whose target had fought for 3 s. Pompey's late first-line elements then shocked 86 Caesarian bodies (sum of hits 11.3 per event). It also took the flank aspect for witnesses beside the impact.
- Those two faults are fixed.
- A fatigue-contrast form was tried and dropped. Pompey's men stood still (BC 3.92), so Caesar's real second line showed no contrast against them.

**Pharsalus seed 1 (v2).**
- Caesar's 2nd lines give 0.01-0.08 per witness.
- The 4th line gives 0.02-0.035 to the Pompeian horse, which is diluted by the 7,000 horse around them.
- The Pompeian 2nd line gives up to 0.136.

## 2. Fire as a multiplier on harm (`fire_harm`) and fatigue in the target (`fat_target`)

**`fire_harm`.**
- There is no flat `m_unanswered` (0.03/min) any more.
- Under fire that cannot be answered (`incoming_tick > 0 && !can_reply`), the loss, suppression and fear-shock terms are multiplied by `1 + m_unanswered/m_loss_k` (= 2).
- This is a unit conversion of the old constant: at the reference loss rate `m_loss_ref` (1%/min), the extra drain equals the old 0.03. The doc's own a6/a1 is of the same order (§9.1).
- Fire that harms nobody now costs nothing. This matches Carrhae (Plut. Crassus 24-27) and Arsuf (Baha ad-Din).
- `unans_harm_k` should be retired in its favour, since it added a second, capped loss term.

**`fat_target`** (requires `mor_relax`).
- Fatigue no longer drains morale every minute. Instead it lowers the relaxation target: `target −= (m_fatigue/rec_k0) × sens × fatigue_band`.
- That is the equilibrium the old drain reached against the base recovery rate. The doc's a7/b1 is 0.02/0.02 = 1, the same ratio.
- Hastings seed 2: the fyrd now settles at 0.71 instead of 0.78 before contact. Under the Norman archery it holds at about 0.6 instead of falling to 0.27.

## 3. Army break over the committed line (`army_rule`, `army_window_s`)

**What counts.**
- **Committed:** bodies engaged (melee, shot at or hit; `engaged_t`) within `army_window_s` = 3600 s, plus every body already fleeing or out. The window is morale_cohesion.md §8, "within an hour".
- **Break test:** the share lost or fleeing of the committed bodies (value-weighted as before) must exceed `θ × resolve × (1 + R/C)`.
  - θ = 0.40 − 0.15 × (mean fatigue of the committed bodies). This is §8: "25-40% of frontline units broken within an hour, lower when the army is already exhausted".
  - R/C is the intact reserve over the committed strength. Clausewitz IV.4/IV.9: the commander judges the battle lost by the fresh reserves left.
  - An intact reserve is a formed body, Steady or Shaken, not committed, under no flank or rear threat and not touching the enemy. The packed inner maniples at Cannae are no reserve.
- `resolve` is unchanged: 0.85 + 0.3 × the chief's courage, or 0.6 with the chief gone.
- The scenario's `army_break` is ignored.

**Variants.**
- `army_rule=1` counts lost-or-fleeing men (casualties plus fugitives).
- `army_rule=2` counts *units broken* as the doc does. A routing, broken or gone body counts at its starting strength; a standing body counts only the men who slipped from its ranks, so its casualties do not count. This answers the coordinator's point about F1's wounded.
  - On B1: +29.2, against +41.6 for `=1`.
  - On the joint base: see the addendum.

**Per-scenario overrides to retire.**
- Resolve is from `BSIM_DEBUG_ARMY` under x_chief=2.
- "Old thr" is `army_break × resolve`.
- The new rule's threshold with the whole army committed and fresh is 0.40 × resolve, and is higher while reserves stand.

| scenario | side | army_break | resolve | old thr | new thr (all committed, fresh) |
|---|---|---|---|---|---|
| Agincourt | English | 0.60 | 1.13 | 0.68 | 0.45 |
| Agincourt | French | 0.75 | 1.11 | 0.83 | 0.44 |
| Austerlitz | French | 0.50 | 1.12 | 0.56 | 0.45 |
| Austerlitz | Allies | **0.65** | 1.09 | 0.71 | 0.44 |
| Cannae | Romans | **0.97** | 1.00 | 0.97 | 0.40 |
| Cannae | Carthaginians | **0.90** | 1.12 | 1.01 | 0.45 |
| Cowpens | Americans | 0.50 | 1.13 | 0.57 | 0.45 |
| Cowpens | British | 0.45 (default) | 1.11 | 0.50 | 0.44 |
| Cynoscephalae | Macedonians | 0.50 | 1.09 | 0.55 | 0.44 |
| Cynoscephalae | Romans | 0.45 | 1.09 | 0.49 | 0.44 |
| Gaugamela | Macedonians | 0.40 | 1.15 | 0.46 | 0.46 |
| Gaugamela | Persians | 0.70 | 0.91 | 0.64 | 0.36 |
| Hastings | English | **0.85** | 1.13 | 0.96 | 0.45 |
| Hastings | Normans | 0.70 | 1.13 | 0.79 | 0.45 |
| Hydaspes | Macedonians | 0.55 | 1.15 | 0.63 | 0.46 |
| Hydaspes | Indians | 0.55 | 1.11 | 0.61 | 0.44 |
| Leuctra | Thebans | 0.50 | 1.12 | 0.56 | 0.45 |
| Leuctra | Lacedaemonians | 0.45 | 1.12 | 0.50 | 0.45 |
| Marathon | Athenians | 0.60 | 1.11 | 0.66 | 0.44 |
| Marathon | Persians | 0.65 | 1.03 | 0.67 | 0.41 |
| Pharsalus | Caesarians | 0.65 | 1.13 | 0.74 | 0.45 |
| Pharsalus | Pompeians | 0.50 | 1.06 | 0.53 | 0.42 |
| Pydna | Macedonians | 0.50 | 0.91 | 0.46 | 0.36 |
| Pydna | Romans | 0.45 | 1.09 | 0.49 | 0.44 |
| Thermopylae | Greeks | **0.90** | 1.13 | 1.02 | 0.45 |
| Thermopylae | Persians | 0.70 | 1.06 | 0.74 | 0.42 |
| Waterloo | French | 0.50 | 1.11 | 0.55 | 0.44 |
| Waterloo | Allies | 0.60 | 1.12 | 0.67 | 0.45 |
| Zama | Romans | 0.70 | 1.11 | 0.77 | 0.44 |
| Zama | Carthaginians | 0.75 | 1.11 | 0.83 | 0.44 |

**Proposal.** Once `army_rule` is adopted, delete `army_break` from all 15 scenarios and the field from `SideSpec`. No scenario needs an outcome knob for this rule: the overrides above 0.6 (Cannae, Thermopylae, Hastings, Austerlitz, Agincourt, Zama) were standing in for the mechanisms named in the last section.

`victor_holds` (also in the patch, default off) skips the break test for a side once every enemy army has broken (Clausewitz IV.4). It is neutral to slightly negative: −6.5 at 4 seeds, see the addendum. Do not adopt it.

## 4. News of a disaster by sight (`news_vis`)

**Check result: the existing army_news shocks did not scale with visibility.** `news_shock` used a fixed radius: full within the leader-aura radius (300/450 m), r/d beyond, delivered instantly to everyone. It ignored fog, darkness and terrain.

**`news_vis`** routes the shock through `sight_weight`, which `reserve_shock` also uses:
- **Effective radius:** r_eff = min(sight radius, `env.vis_range` at the witness), so fog and light shrink the full-weight disc. Within r_eff the weight is 1; beyond it, r_eff/d.
- **Seen:** within `vis_range` and with `terrain.los ≥ 0.15` from the witness's eye height. These are the same tests perception uses (tactics.rs), and bodies within 60 m are always seen.
- **Not seen:** the news arrives by word, d / era courier speed later. That is about 9.5 min at 2 km, matching §8's "5-10 min to propagate". Queued news is held in `World::news_q` and delivered in `morale_phase`.

**Result:** neutral (−2.2 at 16 seeds). Only Austerlitz (−1.5, valley fog) and battles with a chief lost or an elite corps broken differ at all. Adopt for correctness.

## Per-battle tables

Each cell is base → variant (delta). Seeds 1-4 unless stated. `mm_fh` is fire_harm+fat_target together; its code is identical to the final patch.

| battle | reserve_shock | fire_harm+fat_target | fire_harm | fat_target | army_rule=1 | army_rule=2 | news_vis | victor_holds (on B1+M) |
|---|---|---|---|---|---|---|---|---|
| agincourt | 70.0 → 63.7 (-6.4) | 61.7 → 62.9 (+1.2) | 72.7 → 65.6 (-7.1) | 72.7 → 73.1 (+0.4) | 61.7 → 84.0 (+22.3) | 61.7 → 82.3 (+20.6) | 70.7 → 70.0 (-0.7) | 80.9 → 82.2 (+1.2) |
| austerlitz | 76.3 → 76.5 (+0.2) | 74.5 → 74.3 (-0.2) | 76.5 → 77.1 (+0.5) | 76.5 → 74.2 (-2.3) | 74.5 → 76.0 (+1.5) | 74.5 → 76.5 (+2.0) | 76.2 → 74.8 (-1.5) | 78.7 → 78.7 (+0.0) |
| cannae | 78.8 → 75.8 (-3.0) | 80.4 → 73.8 (-6.6) | 79.1 → 76.8 (-2.2) | 79.1 → 75.5 (-3.6) | 80.4 → 76.8 (-3.6) | 80.4 → 78.6 (-1.8) | 78.7 → 78.8 (+0.1) | 73.4 → 73.4 (+0.0) |
| cowpens | 79.7 → 79.3 (-0.3) | 78.5 → 80.3 (+1.8) | 79.5 → 79.9 (+0.4) | 79.5 → 80.1 (+0.5) | 78.5 → 79.8 (+1.3) | 78.5 → 77.2 (-1.3) | 79.6 → 79.7 (+0.0) | 80.2 → 80.2 (+0.0) |
| cynoscephalae | 79.1 → 81.1 (+2.0) | 77.3 → 80.8 (+3.5) | 79.7 → 77.8 (-1.9) | 79.7 → 76.0 (-3.6) | 77.3 → 74.0 (-3.3) | 77.3 → 73.4 (-3.9) | 76.7 → 78.0 (+1.3) | 80.5 → 76.7 (-3.8) |
| gaugamela | 78.6 → 79.8 (+1.2) | 85.4 → 83.6 (-1.8) | 80.3 → 82.8 (+2.5) | 80.3 → 74.4 (-5.9) | 85.4 → 84.9 (-0.5) | 85.4 → 78.6 (-6.8) | 78.2 → 78.6 (+0.4) | 80.6 → 80.6 (+0.0) |
| hastings | 67.0 → 64.2 (-2.8) | 68.2 → 66.5 (-1.7) | 68.3 → 67.5 (-0.8) | 68.3 → 64.5 (-3.8) | 68.2 → 69.6 (+1.4) | 68.2 → 68.5 (+0.3) | 66.5 → 66.8 (+0.3) | 66.4 → 66.4 (+0.0) |
| hydaspes | 84.1 → 74.1 (-10.0) | 75.0 → 88.0 (+13.0) | 83.7 → 79.5 (-4.1) | 83.7 → 88.7 (+5.0) | 75.0 → 81.4 (+6.4) | 75.0 → 80.8 (+5.8) | 81.9 → 85.4 (+3.5) | 83.8 → 82.2 (-1.6) |
| leuctra | 47.5 → 47.6 (+0.2) | 47.9 → 46.8 (-1.1) | 48.5 → 47.4 (-1.1) | 48.5 → 47.9 (-0.6) | 47.9 → 47.9 (+0.0) | 47.9 → 47.9 (+0.0) | 49.4 → 47.5 (-1.9) | 45.1 → 45.1 (+0.0) |
| marathon | 65.2 → 64.7 (-0.5) | 71.7 → 71.5 (-0.2) | 68.7 → 66.5 (-2.2) | 68.7 → 69.5 (+0.8) | 71.7 → 71.0 (-0.7) | 71.7 → 69.7 (-2.0) | 65.9 → 65.2 (-0.7) | 72.3 → 72.3 (+0.0) |
| pharsalus | 79.0 → 91.2 (+12.2) | 60.3 → 92.8 (+32.5) | 73.0 → 76.2 (+3.2) | 73.0 → 73.4 (+0.4) | 60.3 → 59.5 (-0.8) | 60.3 → 59.2 (-1.1) | 79.1 → 79.0 (-0.1) | 75.0 → 77.6 (+2.6) |
| pydna | 76.9 → 77.8 (+0.9) | 82.6 → 82.7 (+0.1) | 78.9 → 81.4 (+2.5) | 78.9 → 81.1 (+2.1) | 82.6 → 83.1 (+0.5) | 82.6 → 84.5 (+1.9) | 76.8 → 77.0 (+0.2) | 77.5 → 78.7 (+1.2) |
| thermopylae | 73.5 → 75.5 (+2.1) | 73.6 → 77.5 (+3.9) | 76.2 → 68.3 (-8.0) | 76.2 → 75.0 (-1.2) | 73.6 → 74.0 (+0.4) | 73.6 → 73.9 (+0.3) | 73.8 → 73.5 (-0.4) | 79.1 → 79.1 (+0.0) |
| waterloo | 71.4 → 67.4 (-4.0) | 70.3 → 68.7 (-1.6) | 72.8 → 70.5 (-2.3) | 72.8 → 66.4 (-6.3) | 70.3 → 70.4 (+0.1) | 70.3 → 70.5 (+0.2) | 69.9 → 70.6 (+0.7) | 70.7 → 70.8 (+0.1) |
| zama | 65.7 → 66.6 (+0.9) | 66.2 → 65.3 (-0.9) | 61.1 → 68.3 (+7.2) | 61.1 → 66.5 (+5.4) | 66.2 → 82.8 (+16.6) | 66.2 → 81.2 (+15.0) | 64.1 → 65.5 (+1.4) | 74.1 → 71.3 (-2.7) |
| **sum** | **-7.3** (16 seeds) | **+41.9** (4 seeds) | **-13.3** (8 seeds) | **-12.7** (8 seeds) | **+41.6** (4 seeds) | **+29.2** (4 seeds) | **+2.7** (16 seeds) | **-3.0** (8 seeds) |

**All together** (8 seeds: 1-4 from the podab runs, 5-8 from direct podsuite jobs). Columns: defaults `{}`; B1; B1+M; deltas; then J, J+M, delta.

| battle | defaults | B1 | B1+M | B1+M − defaults | B1+M − B1 | J | J+M | J+M − J |
|---|---|---|---|---|---|---|---|---|
| agincourt | 80.4 | 72.7 | 80.9 | +0.5 | +8.2 | 64.0 | 74.3 | +10.3 |
| austerlitz | 82.2 | 76.5 | 78.7 | -3.6 | +2.1 | 74.8 | 80.6 | +5.8 |
| cannae | 80.0 | 79.1 | 73.4 | -6.5 | -5.7 | 77.9 | 74.7 | -3.2 |
| cowpens | 81.5 | 79.5 | 80.2 | -1.2 | +0.7 | 76.8 | 77.9 | +1.1 |
| cynoscephalae | 79.0 | 79.7 | 80.5 | +1.5 | +0.8 | 80.6 | 73.0 | -7.6 |
| gaugamela | 80.2 | 80.3 | 80.6 | +0.4 | +0.3 | 69.0 | 75.7 | +6.6 |
| hastings | 70.8 | 68.3 | 66.4 | -4.4 | -1.9 | 68.1 | 63.8 | -4.3 |
| hydaspes | 80.9 | 83.7 | 83.8 | +2.9 | +0.2 | 76.4 | 77.3 | +0.9 |
| leuctra | 56.0 | 48.5 | 45.1 | -10.8 | -3.4 | 42.5 | 45.4 | +2.9 |
| marathon | 72.0 | 68.7 | 72.3 | +0.3 | +3.6 | 63.2 | 64.7 | +1.5 |
| pharsalus | 95.2 | 73.0 | 75.0 | -20.3 | +2.0 | 75.1 | 79.5 | +4.4 |
| pydna | 81.1 | 78.9 | 77.5 | -3.6 | -1.4 | 83.3 | 83.1 | -0.2 |
| thermopylae | 77.1 | 76.2 | 79.1 | +2.0 | +2.8 | 69.8 | 74.8 | +4.9 |
| waterloo | 74.3 | 72.8 | 70.7 | -3.7 | -2.1 | 69.7 | 70.8 | +1.0 |
| zama | 84.2 | 61.1 | 74.1 | -10.2 | +13.0 | 73.6 | 79.7 | +6.1 |
| **sum (8 seeds)** | | | | **-56.7** | **+19.3** | | | **+30.1** |

At 4 seeds the three sums were −47.0, +52.4 and +36.7. Seeds 5-8 alone gave −66.5, −13.7 and +23.5. The 4-seed numbers were flattered by bimodal Pharsalus and Hydaspes.

## Battles still more than 5 below the current defaults (B1+M vs `{}`, 8 seeds), traced

The checkpoint evidence below is from seeds 1-4 (podfull m2_alld_b4/v4) plus local traces.

- **Pharsalus (−20.3 at 8 seeds; −12.8 at 4; bimodal).**
  - Seeds 1-4, all switches: in seed 3 Caesar's army breaks first. In the others it breaks 3-9 min *after* the Pompeians, so `cae_wins` is 25-75%.
  - Even under defaults, Caesar's first-line elements rout from 07:13 and cycle rout→rally 60-100 times. The old high threshold (0.74) hid this, against 0.45 now.
  - **Missing (combat/command):** the triplex acies relief, where a tired line falls back through the intervals in order and the next steps up (Livy 8.8; Sabin JRS 2000). The engine has no orderly withdrawal, so relief happens through rout and rally, and those count as fleeing. `victor_holds` does not fix it.
- **Zama (−10.2; −11.3 at 4).** The Carthaginian army breaks in 75% of runs instead of 100%, and the Roman hastati hold 25% instead of 75%. **Missing:** Masinissa's and Laelius' horse returning onto the rear of Hannibal's third line (Polyb. 15.14). Out of scope (command), owned elsewhere.
- **Leuctra (−10.8; −9.7 at 4; already the lowest battle).**
  - The refused Boeotian wing ("withdraw gradually as the enemy attacks", Diod. 15.55.2) carries a flank drain of 0.141/min from 13:18 while it withdraws in echelon, and routs at 13:22 in both B1 and B1+M.
  - The old constant recovery and cap buffered it.
  - **Missing (perception):** a body executing an ordered, covered withdrawal in echelon should not perceive the enemy following it as a flank threat. The flank-threat geometry is out of my scope.
  - The Lacedaemonian mora wheeling onto the column (Plut. Pel. 23.2) also gives a reserve shock of up to 0.12.
- **Cannae (−6.5; −6.1 at 4).**
  - `rom_army_breaks` (2-6 h) falls from 50% to 0%: the Romans break at about 1.6-1.8 h (army_rule threshold 0.38-0.40 instead of 0.97), and Roman losses drop from 0.63 to 0.43.
  - **Missing (combat):** the crush in place. An encircled army cannot retreat; it was "killed where it stood" (Polyb. 3.116). The army break should not hand an enclosed mass a withdraw order that lets it escape. This is the same mechanism as Agincourt's crush, owned by the combat agent.
- **Austerlitz (−3.6 at 8 seeds, within the limit; −5.4 at 4).**
  - The Allies break at 6.6 h instead of 8.2 h, and `left_wing_routs` falls from 100% to 0%: the left wing (Buxhöwden) is still engaged and unbeaten when the army-wide retreat is ordered.
  - §8 says breaks come "typically in a concentrated sector".
  - **Missing:** a sector (wing) break, where the beaten centre retreats while a wing fights on until cut off, instead of one army-wide retreat order. A follow-up for `army_rule`.
- **Waterloo (−3.7 at 8 seeds, within the limit; −5.1 at 4).**
  - The French break about 23 min earlier (33,540 s against 34,920 s).
  - French losses fall from 30k to 21k and Prussian losses from 7.7k to 3.0k, so `loss_french` drops from 100% to 0% and `loss_prussians` from 75% to 0%.
  - The French committed line reaches the 0.44 threshold before the long Plancenoit fight bleeds both sides.
  - **Missing:** the same sector rule. The French right at Plancenoit was its own front against Bülow, while the main line broke after the Guard was repulsed.
- **Hastings (−4.4, within the limit).** `en_breaks` stays late. The archery is no longer a flat drain (fyrd morale holds around 0.6), but the Norman feigned flights still do not draw the fyrd.

**Thermopylae** (B1 −3; fire_harm alone −10, fat_target alone +9.7): Persian losses are 1,231 under defaults, 498 under B1 and 262 under B1+M.
- The Persian waves start at morale0 0.78; the old constant lift had them at 0.84.
- In contact they lose 0.019/min to `m_push` with nothing to offset it, and they break after fewer losses.
- **Missing (command):** compulsion. Officers with whips drove the Persian waves forward (Hdt 7.223), which kept them in contact longer than their own morale would.

## Joint base (F1 bundle + B1): battles that drop

- **Cynoscephalae (−16.6 at 4 seeds, −7.6 at 8).** The Macedonians break at 5,820 s instead of 7,440 s, the left never routs on its own, and `rom_win` falls to 50%.
- **Hydaspes (−11.8 at 4 seeds, +0.9 at 8, so noise).** The Indians break at 8,430 s instead of 11,130 s, and Indian losses fall from 0.83 to 0.46.

At 4 seeds both showed the same pattern: with F1's bloodier melee, the committed line reaches the threshold early, before the slaughter the loss checkpoints expect. At 8 seeds only Cynoscephalae stays below (−7.6). Its Macedonian left, still arriving historically, is swept into the army break instead of routing on its own. `army_rule=2` (units broken; casualties of standing bodies do not count) is the doc's own measure. On the joint base it does not rescue them (see the addendum), so the cause is the committed line failing sooner, not the wounded count.

## Coordinator's points

1. **Loss drain keyed on visible dead at the front.** Not implemented. For the army level it is addressed by `army_rule=2`. For the per-body loss drain, the change belongs with audit #7 (the loss rate against the men actually exposed, plus a bounded amplifier) and needs its own switch and A/B.
2. **Surrender kills and captures bypass `cas_cause`.** Confirmed, at morale.rs surrender_phase: `captured` and `killed` are added with no `cas_cause` entry. This is bookkeeping only; outcomes are unaffected. Not changed, because it needs a 7th Cause column, and the F10 owner is named.

## Out of scope (noted)

- Agincourt's crush in place (combat): army_rule alone gives Agincourt +22.3, but the crush is still missing.
- Zama's returning cavalry (command).

## Switch list (all in crates/sim/src/tuning.rs, default 0 = old)

| switch | meaning |
|---|---|
| `reserve_shock` | the fresh reserve shock (item 1) |
| `fire_harm` | unanswered fire multiplies the harm instead of a flat drain (item 2) |
| `fat_target` | fatigue lowers the recovery target instead of draining at rest (item 2) |
| `army_rule` | committed-line army break (item 3): 1 = lost or fleeing, 2 = units broken |
| `army_window_s` | the committed-line window, 3600 s (item 3) |
| `news_vis` | news of a disaster by sight (item 4) |
| `victor_holds` | no break test once every enemy army has broken (not recommended) |

New fields: Element `engaged_t`, `fresh_seen`, `fresh_t`, `first_melee_t`; World `news_q`. There is also a `BSIM_DEBUG_RESERVE` trace.

## Addendum
- **army_rule=2 on the joint base** (J+M with `=2` vs `=1`, 4 seeds): −5.1, unclear (Gaugamela −10.3, Cowpens −5.2, Agincourt +7.2, Pharsalus +5.9). Counting units broken instead of wounded does **not** rescue Cynoscephalae or Hydaspes on the joint base. Their early break is not the wounded count; it is the committed line genuinely failing sooner under F1's melee. Keep `army_rule=1`.
- **Defaults unchanged:** with every switch off, the output of `battlesim run` on Cowpens, Hastings, Pharsalus and Zama (seed 3) is identical to f9d2957 apart from the wall-clock line.
- **Labels:** pod labels are `mm_*` (v1 code; mm_fh and mm_nv are valid for the final code, the rest superseded), `m2_*` (v2) and `m3_*` (final). Logs and tables are in `/tmp/claude-0/mormech_logs/`.
