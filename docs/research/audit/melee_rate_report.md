# Formed melee lethality: where the shortfall comes from

Base: origin/main 3d509ef (work started on 1ae33f3 and was rebased). The pod was down, so every A/B here is
local, paired seeds, `battlesim eval`, the real-battle sum against ±40 at 4 seeds and ±28 at 8.

**Outcome: root cause found; the sourced fix is not adopted (defaults unchanged, bit-identical).**
- The fix is `BSIM_TUNE='{"melee_mult":1.95,"steel_k":0.05,"standoff_k":1}'`.
- Its A/B, audit and micro tests pass. It is held back because the invariant count rose from 0 to 4 at Cannae
  seed 3. That is a loose-body overlap the new trajectories expose; the base has the same bug at Cannae seed 9.
  The historical winner also wins less often: Hastings 3/4 → 1/4 and Hydaspes 2/4 → 1/4. See Decision.
- Landed:
  - the `BSIM_DEBUG_MTERMS` instrumentation (combat.rs `melee_terms`);
  - the corrected derivation in the `melee_mult` comment (tuning.rs) and in melee_dynamics.md 9;
  - this report.

## 1. The quoted factor of 3 compares casualties with dead

`battlesim run`'s "melee lethality" line counts **casualties**: killed and wounded, every man removed from the
body (`melee_stat`, combat.rs). It does not count dead. rout_attrition_report.md compared its 0.0005 per engaged
man-minute with casualty_report.md's 0.0014, which is **dead** per engaged man-minute.

- At the engine's melee kill share (`melee_kill` 0.11), 0.0005 casualties are 0.000055 dead. That is about **25
  times** below the sourced dead rate, not 3 times.
- Put in casualties, the sourced rate is 0.0014 / 0.11 ≈ 0.012, again about 20-25 times the engine's rate.

## 2. Term by term (instrumented)

`BSIM_DEBUG_MTERMS=1` prints, for every melee pair and tick, each factor of the casualty rate of the struck body:
- the striker's engaged men against the struck body's instrumented engaged men (its files × 2 ranks);
- blow, q, cohesion (`fighting_order`), front-band fatigue, morale state, formation `melee_mult`, bonus, charge,
  reach, slope, crowd (1 − packed), steel, tuning `melee_mult` M, penetration;
- `casualty_mult`, barrier and the safety duty.

It also prints the pairs skipped in a lull. Tables are weighted by engaged man-minutes, for infantry victims.
"Nominal" means the static factors only, at M = 1: fresh, steady, closed files.

| Term | All 15 battles, seed 1, M 0.1 (base) | Hastings seed 2, English struck | Hastings seed 2, Normans struck |
|---|---|---|---|
| realized casualties / engaged man-min | **0.00062** | 0.00046 | 0.00038 |
| M (`melee_mult`) | **0.1** | 0.1 | 0.1 |
| nominal rate at M = 1 | 0.0111 | 0.0096 | 0.0073 |
| realized / (nominal × M) | 0.56 | 0.48 | 0.53 |
| — front-band fatigue (1 − 0.6 f) | 0.69 | 0.62 | 0.59 |
| — striker's order (cohesion^0.7) | 0.81 | 0.53 | 0.95 |
| — crowd (1 − packed) | 0.88 | 0.59 | 0.96 |
| — morale state | 0.97 | 0.99 | 0.99 |
| engaged striker / engaged victim | 0.98 | 0.85 | 0.99 |
| casualty_mult (flank, melee_def) | 1.42 | 1.18 | 1.03 |
| penetration | 0.73 | 0.71 | 0.55 |
| lull share of contact body-minutes | 17-41% by battle (outside both numerator and denominator) | 19% | 22% |

Checked and **not** a cause:
- **Per tick vs per minute.** `cas = power × casualty_mult × dt/60`, with power per minute. Correct.
- **Poisson draws.** Exact Knuth for λ < 30. Expected and drawn totals agree (Hastings 32.3 vs 38).
- **Engaged men.** The striker's engaged men (fighting ranks × files) are 0.98 of the instrumented files × 2.
- **Frontage.** Contact width is 0.6-0.9 of the body's width while in melee.
- **Per man vs per body.** Each pair's casualties go to the struck body once.
- **Lulls.** They take 17-41% of contact time. They are outside the measured rate, and they are sourced
  (Goldsworthy, Sabin).

The dynamic factors (fatigue first, then order and packing) take the realized rate to about 0.55 of nominal.
They are sourced mechanisms (fatigue_report.md, compression_crush.md), not a bug. Hastings is the extreme case:
the Norman strikers stand at cohesion 0.53 and 41% packed against the shield wall.

**The root cause is M itself.**
- `melee_mult` 0.1 (d994618) was set by matching the instrumented casualties to "0.0003-0.0006 deaths per engaged
  man per minute" from melee_dynamics.md 9.
- That band is Sabin's and Krentz's ~5% victor dead spread over 1.5-3 hours: 0.05 / 150 min = 0.00033. It is per
  man of the army, and it is dead.
- Two conversions were left out:
  - **the engaged share.** Only 2 of 8 ranks fight, so per engaged man the rate is ×4. This is the "factor 3" the
    brief expected.
  - **the kill share.** The instrumentation counts casualties, and the band is dead: ×1/0.11 = ×9.
- The constant therefore sits about 20 times below the sources. It stayed there unnoticed because the killing
  that decides the totals is done in pursuit.
- It also absorbed two per-matchup terms that the defaults leave off:
  - firearm-armed foot, where steel seldom crosses. At 0.1, Waterloo's melee came out near the sources only
    because of this.
  - the pike hedge's own reach (`standoff_k`).

## 3. The sourced conversion

melee_mult is a unit conversion (modeling_principles.md 2a). It converts the unit `melee` blow values into
casualties per engaged man-minute of contact.

- **Anchor.** Victors lose about 5% dead (Krentz, GRBS 26, 1985, p. 18: typical 3-10%) over a battle of two to three
  hours (Vegetius 3.9; Sabin JRS 2000 p. 4). That figure already includes the stand-off and its flurries.
- **Dead per engaged man-minute.** 2 of 8 ranks fight, so 0.05 / (150 × 2/8) = 0.00133.
- **Casualties per engaged man-minute.** At `melee_kill` 0.11 (Caesar BC 1.46), 0.00133 / 0.11 = 0.0121.
- **The engine's rate at M = 1.** Greek hoplite against greek hoplite (hoplite_phalanx, fresh, steady, closed
  files, front), worked out from data: 0.0060-0.0063 (experience 0.3-0.5). So **M = 1.95**.
- This is the casualty_report.md construction in the default path. There, F1's flurry rate of 6 times the
  `safety_duty` of 0.35 gives 2.1.

Per-matchup terms that the single fitted constant had absorbed:
- **`steel_k` 0.05 (F1).** Foot with firearms against foot: du Picq and Muir; sabre and bayonet wounds were 0.4% of
  US Civil War wounds. 1.95 × 0.05 ≈ 0.1, so gunpowder foot melee is unchanged. Waterloo melee comes out at 390 /
  163 against the sourced 464 / 378 (F1).
- **`standoff_k` 1 (F1).** A body held at an intact hedge's points is reached by the pikes as little as it reaches
  them (Livy 44.42.8; Plut. Aem. 20). Pydna's Roman dead fall from about 950 to 350 against the same set without it (source 80-100).
- **`cav_cav_k` is not taken.** Its 0.4 was derived against M 6 (0.097 at 6 against Arrian's 0.04). At 1.95 the same
  derivation gives ≥ 1, and the Companions measured 0.030 per engaged rider-minute at Gaugamela. Taking it gave
  +29.8 (Pharsalus +8.7), but that would be a value whose derivation does not hold.

**Realized after** (all 15 battles, seed 1, infantry victims):
- 0.0071 casualties, or 0.00079 dead, per engaged man-minute. That is 0.59 of the anchor; the rest is fatigue and
  order (section 2).
- On the instrumented measure, ancient formed foot runs at 0.005-0.02 (table below).

## 4. Results

### A/B (fidelity, real-battle sum)

| Run | Seeds | Δ | Verdict |
|---|---|---|---|
| on 1ae33f3 | 1-4 | +7.3 | neutral (±40) |
| on 1ae33f3 | 1-8 | **+3.0** | neutral (±28) |
| rebased 3d509ef | 1-4 | **+13.4** | neutral (±40) |
| M alone, on 1ae33f3 | 1-4 | +8.1 | |
| with `cav_cav_k` 0.4, on 1ae33f3 | 1-4 | +29.8 | not taken |

Rebased, per battle (base → new): Agincourt +2.2, Austerlitz +3.0, Cannae +0.4, Cowpens +5.7, Cynoscephalae −2.5,
Gaugamela +3.5, Hastings +3.4, **Hydaspes −7.0**, Leuctra −0.8, Marathon +3.6, Pharsalus −2.9, Pydna +2.9,
Thermopylae −2.0, Waterloo +3.0, Zama +1.0.

Micro tests (45, seeds 1-4): **+26.1**. Knights against a schiltron +8.0, sarissa phalanx taken in flank +8.5,
knights against the shield wall +6.8, hoplites against sparabara +6.5, deep block with horse on its rear +4.7;
triplex against a deep line −7.8.

### Audit and invariants (rebased, 15 battles × seeds 1-4)

| Measure | Base | New |
|---|---|---|
| **drift_idle** | 0.04 | **0.04** |
| overlap | 0.01 | 0.02 |
| xcross | 0.00 | 0.01 |
| rout_thru | 0.20 | 0.15 |
| holes | 20.00 | 19.57 |
| face3_pct (sum) | 265.1 | 273.0 |
| idle_off | 6.61 | 5.87 |

- face3 rises by about +8 on both bases (+6.7 on 1ae33f3). Cowpens accounts for +5.3 to +5.7 of it each time.
- `battlesim inv`: **friend_ovl 4, friend_ovl90 4** (base 0). All four are one tick at Cannae seed 3, t = 2954:
  `Velites 5` (skirmish, 145 m wide, loose) by give_way + turn, its occupied ground 15 m into four hastati
  maniples (`friend_cls` loose).
- This is the occ_k loose-body check (phys.rs, movement.rs give_way). The base shows the same class at Cannae
  seed 9 (`loose` 2), and the new tree has none there. So it is a latent movement bug the changed trajectories
  expose, and it is outside this area.
- cargo test: `melee_fatigue` would fail under the new values. Its default seed routs a line 29.3 minutes after
  contact against the test's 31-minute horizon. Over seeds 0-8 the first rout comes at 27-41 minutes (median 35),
  at about 10% lost.
  - The flat fatigue drain (`m_fatigue`, unsourced, rout_attrition_report.md "what remains" 2) is 36% of that
    line's drain. With it at 0, no line breaks before 34 minutes.
  - The test is unchanged, since the defaults are.

### Losses at rout before the army break

Median of the per-seed p50 values, rebased tree. Per-seed values are in brackets.

| Battle | Side | Base | New |
|---|---|---|---|
| Hastings | English | 6.6% (4.2, 8.0, 7.4, 5.7) | **13.3%** (13.5, 12.2, 13.1, 16.2) |
| Hastings | Normans | 0.9% | 11.0% |
| Cannae | Romans | 0.5% (0.6, 0.4, 0.4, 1.2) | **1.7%** (2.1, 1.7, 1.0, 1.7) |
| Cannae | Carthaginians | 3.1% | 11.1% |
| Cynoscephalae | Macedonians | 1.0% (1.2, 1.2, 0.8, 0.8) | **2.0%** (2.0, 2.0, 1.6, 2.0) |
| Cynoscephalae | Romans | 1.2% | 7.7% |
| Pydna | Macedonians / Romans | 6.2% / 0.7% | 8.4% / 14.3% |
| Zama | Romans / Carthaginians | 2.4% / 6.6% | 8.6% / 9.9% |
| Leuctra | Boeotians / Spartans | 2.7% / 0.2% | 7.2% / 4.7% |
| Marathon | Persians | 0.5% | 7.5% |
| Gaugamela | Persians | 1.2% | 16.5% |
| Agincourt | English / French | 0.6% / 33.8% | 11.7% / 32.9% |
| Waterloo | French / Allies | 42.6% / 33.2% | 40.7% / 40.0% |

Cannae's Romans and Cynoscephalae's Macedonians still rout at about 2%, now for a different reason than the rate:
- **Short contact.** The Roman maniples rout after 8.7 minutes of melee (p50).
- **Deep bodies.** Engaged men are 0.05-0.10 of a deep body's men.
- **Drains.** They break on contagion, the army term and the flank, not on loss (cannae_report.md,
  line_phalanx_report.md).

### Formed melee casualties per engaged man-minute

Median over seeds 1-4, base → new. "W" is the historical winner's side, "L" the loser's.

| Battle | W | L |
|---|---|---|
| Hastings | 0.00034 → 0.0083 | 0.00046 → 0.0066 |
| Cannae | 0.00040 → 0.0072 | 0.00085 → 0.0184 |
| Cynoscephalae | 0.0015 → 0.0199 | 0.0007 → 0.0099 |
| Zama | 0.0007 → 0.0143 | 0.0004 → 0.0094 |
| Pharsalus | 0.0004 → 0.0095 | 0.0004 → 0.0081 |
| Leuctra | 0.0009 → 0.0173 | 0.0004 → 0.0088 |
| Waterloo | 0.0008 → 0.0023 | 0.0003 → 0.0009 |

### Killed: historical winner W / loser L (median, seeds 1-4), r = median L/W, wins

Bands are from casualty_report.md 3.

| Battle | Source W / L (r) | Base | New |
|---|---|---|---|
| Pharsalus | 200-1,200 / 6,000-15,000 (5-75) | 3,936 / 3,082, r 1.6, 2/4 | 4,820 / 3,750, r 1.7, 2/4 |
| Cynoscephalae | 525-875 / 6,500-9,300 (7-18) | 1,216 / 7,486, r 7.6, 4/4 | 1,539 / 9,202, r 6.5, 3/4 |
| Cannae | 5,700-8,000 / 38,500-54,500 (5-10) | 878 / 24,593, r 29, 4/4 | 1,177 / 24,262, r 23, 4/4 |
| Zama | 709-2,837 / 15,000-24,300 (5-34) | 614 / 11,038, r 15, 4/4 | 897 / 15,135, r 20, 3/4 |
| Pydna | 80-100 / 20,000-27,000 (200-338) | 462 / 10,683, r 25, 4/4 | 348 / 10,958, r 32, 4/4 |
| Marathon | 120-300 / 5,500-7,500 (18-62) | 8 / 2,958, r 270, 4/4 | 18 / 1,402, r 69, 4/4 |
| Agincourt | 100-600 / 4,000-6,600 (7-66) | 16 / 1,873, r 125, 4/4 | **188 / 2,329, r 23, 4/4** |
| Hastings | — | 248 / 2,708, r 9.3, 3/4 | 178 / 1,093, r 5.3, **1/4** |
| Hydaspes | — | 409 / 5,418, r 25, 2/4 | 3,220 / 1,192, r 0.7, **1/4** |

Closer to the sources:
- Agincourt W and r both enter their bands.
- Marathon r falls from 270 to 69 (band 18-62).
- Pydna W falls toward its band, and Cannae W rises toward its band.
- Zama L enters its band.

Not closer:
- Pharsalus and Cynoscephalae W stay above their bands. Their dead come from cohorts that rout
  (casualty_report.md 1).

The historical winner wins 46 of 60 runs, against 50 in the base: Hastings −2, Hydaspes −1, Thermopylae −1,
Cynoscephalae −1, Zama −1; Cowpens +1, Waterloo +1.

## 5. Masked mechanisms

- **Hastings.** The Normans break in 3 of 4 runs. Hand-to-hand is now symmetric at the sourced rate. The shield
  wall (melee_def 1.4) on the slope out-kills attackers who come in disordered and packed (section 2). The Norman
  win came from the English breaking ranks after feigned flights, Harold's death and the late high-angle archery
  (rout_attrition_report.md 5). None of these is yet strong enough on its own.
- **Hydaspes.** Elephant and horse melee scale with the same M. Neither has an anchor of its own in the default
  path: `cav_cav_k`'s anchor needs to be redone at this M, and the elephants' blow of 0.09 has no source.
- **The kill share.** With `melee_kill` 0.11, Krentz's 5% victor dead means about 45% victor casualties over the
  battle. That is the even-fight problem: two equal lines lose 10% in about 35 minutes and break.
  - 0.11 is Ilerda's missile ratio (Tuning::melee_kill, audit F10).
  - No source in docs/research gives a hand-to-hand kill share. melee_kill_k's armoured end is Ilerda again.
  - A share near 0.27 (the Napoleonic aggregate) would put the conversion at M ≈ 0.8. Choosing it now would
    mean picking an unsourced number.

## Decision

Not adopted. The defaults are unchanged and bit-identical: Zama seed 2 matches, and the base audit reproduces
rout_attrition_report.md's figures. The A/B, drift_idle and micro tests pass. Three things hold it back:
- the invariant count rose (0 → 4, a pre-existing loose-body bug exposed by changed trajectories);
- the historical winner wins less often (Hastings, Hydaspes);
- `melee_fatigue` would fail.

To adopt, flip the three values once:
- the occ_k loose give_way + turn overlap is fixed (movement), and
- either the flat fatigue drain gives way to its sourced form (`fat_target`), or a hand-to-hand kill share is
  sourced.

## What remains

1. The loose-body give_way + turn overlap: Cannae seed 3 t = 2954 under the new values; Cannae seed 9 on the base.
2. A hand-to-hand kill share (or the share of wounded who leave the ranks). It sets whether the sourced dead rate
   is 0.012 or about 0.005 casualties per engaged man-minute.
3. Per-kind anchors at the new M: horse against horse (redo `cav_cav_k`), elephants, chariots.
4. Losses at rout of the losers that break within minutes (Cannae Romans, Cynoscephalae Macedonians) are set by the
   drains and the engaged share of deep bodies, not by the rate.
5. Fatigue is the largest dynamic factor (×0.69 on the blows; ×0.6 at Hastings) and 36% of the even-fight drain.

## Files

- combat.rs: `melee_terms` and the `BSIM_DEBUG_MTERMS` lines in `melee_pair` and `melee_phase`. They are inert
  unless the variable is set.
- lib.rs: the debug key.
- tuning.rs: the `melee_mult` comment (derivation and bundle).
- melee_dynamics.md 9: the correction.
- README: the debug variable.
