# Combat / movement / tactics / physio compensation audit

Scope: `crates/sim/src/{combat,movement,tactics,physio,world,geom}.rs` and their Tuning fields, at HEAD af35356.
Leader risk, `morale.rs` and `command.rs` are out of scope; they are only mentioned where a signal from this scope feeds them.
The analysis is read-only. One trivial bug fix is in `/tmp/claude-0/audit_combat.diff` (switch `refuse_fire_fix`, default 0, so the default build is unchanged). The worktree has been removed.
No pod runs were used. All evidence comes from local single-seed runs of the HEAD binary (`target/release/battlesim`, built at HEAD) and from Python checks of `--snap` geometry.

Line numbers refer to HEAD.

---

## Evidence: where the losses come from (seed 1, default tuning)

| battle | side | melee cas | pursuit cas | fire cas | historical note |
|---|---|---|---|---|---|
| Cannae | Romans | 251 | 21,122 | 622 | encircled legions "killed where they stood" (Polyb. 3.116) |
| Cannae | Carthaginians (victor) | 533 | **9,913** | 1,659 | ~5,700 lost, mostly in the melee (Polyb. 3.117) |
| Zama | Romans (victor) | 118 | 0 | 81 | >1,500 dead (Polyb. 15.14) |
| Marathon | Greeks (victor) | 5 | 0 | 88 | 192 dead (Hdt 6.117) |
| Pharsalus | Caesarians (victor) | 57 | 85 | 1,362 | 200 men + 30 centurions (Caesar BC 3.99) |
| Hastings | English | 48 in 9.5 h | 2,238 | 771 | a day-long melee; ~4,000 English / ~2,000 Normans dead (Marren, est.) |
| Agincourt | French | 40 | 1,525 | 1,654 | the French dead fell in the press at the English line |

Across 8 battles melee is 0.5-3% of all casualties. The victors' losses are mostly fire. The losers' losses are 70-95% pursuit.
The engine's own lethality meter reads 0.0004-0.0015 per "engaged man" per minute. That sits inside the band in `melee_dynamics.md` §9, so the per-man calibration is not obviously wrong. The total is wrong because of how that band was derived (F1) and how "engaged men" are counted (F2).

---

## TOP 3 (fix first)

### F1 (TOP 1): Melee calibrated at army level is too bloodless; pursuit carries the loser's losses through a hidden ×10 and no armour

**Code.**
- `tuning.rs:600`: `melee_mult: 0.1`. Added in d994618 with the comment "0.0003-0.0006 deaths per engaged man per minute (melee_dynamics.md §9; Sabin, victors <= 5% over hours)".
- `combat.rs:1853` (`pursuit_hit`): `cas = engaged * pu.pursuit * pursuit_mult * surrounded * blown * tag * dt/60 * 10.0`.
  - The literal `* 10.0` is hidden inside the rate.
  - There is no `defeat_prob` / protection term. Melee applies one at `combat.rs:1724`.
- `combat.rs:535`: Pursuit kill_frac 0.45 plus capture, against Melee 0.11 (`:534`).
- `movement.rs:181-198`: a pursuing foot body runs at `ut.run`. Fugitives run at `0.85 * ut.run` (×0.8 formation floor, fatigue-limited). So formed foot outruns foot fugitives of its own type.
  - `foot_pursuit_k` (default 0) exists for this case.

**Why this is a compensation.**

(a) The §9 band converts "victors lose ≤5% of the ARMY over hours" into a rate per ENGAGED man.
- 5% over about 150 min is about 0.0003 per army man per minute. That is the band's number, but it was applied per engaged man.
- Only the front 2-2.5 ranks of an 8-deep body are "engaged", and much of an army is not in contact at any moment.
- So the per-engaged-man rate is understated by roughly army/engaged, about 4-8×.
- The sources' own victors' totals agree. Zama, Cannae (Carthaginian side), Marathon and Pharsalus victors lost 1-12%. The engine gives 0.7-1.5%, nearly all of it from fire.

(b) The loser's heavier losses while being driven need a mechanism of their own. Krentz, du Picq ("the conquered alone loses men") and `melee_dynamics.md` 3.4(b) all describe them. The engine has three candidates, all default OFF:
- `leth_k` (`combat.rs:1532-1564`, `leth_mult` `:1758`)
- `collapse_k` (`:1813`)
- `field_wounded_k` (`sim.rs:192`)

So all of the loser's dead go through pursuit. To produce Cannae-scale totals from pursuit alone, pursuit needs:
- the ×10;
- an unarmoured target;
- foot pursuers faster than foot fugitives.

Per engaged hoplite pursuer: 0.01×10 = 0.1 cas/min, which is 10× `melee_dynamics` §9's "collapse phase" 0.01. Per engaged horseman: 0.6-0.8 cas/min.

(c) The single-seed probe below shows the coupling.

| tuning | Cannae result | Zama result |
|---|---|---|
| default | Romans break, Carthaginians lose 28% (9.9k of it pursuit) | Romans lose 0.7% |
| `melee_mult` 0.4 | Carthaginians break instead (pursuit 20k) | Romans lose 3.2% (melee 399, pursuit 628) |

With `melee_mult 0.4`, Zama's Romans are much closer to Polybius. The Cannae flip shows that army-break and loss-rate morale downstream are tuned to a bloodless melee.

**Correct single model.**
1. Stable melee: derive a per-engaged-man rate from victor totals ÷ (engaged fraction × contact time). Expect `melee_mult` ≈ 0.3-0.6, but only after F2 fixes the engaged count, or the overcount doubles it.
2. Driven-front lethality: make `leth_k` the one loser mechanism. Its inputs are push imbalance, ground given, disorder and faces. Drop `collapse_k` and `field_wounded_k`, or keep exactly one of them.
3. Pursuit:
   - Remove the ×10. Put the real rate into the `pursuit` field data.
   - Apply body-armour `defeat_prob` with shield 0. Fugitives threw shields away, but kept helmets and corslets.
   - Make the kill rate depend on the speed difference: foot pursuing foot runs at the fugitives' pace (`foot_pursuit_k=1`), so its kills come from the slowed and blocked, while horse does the killing (du Picq; `rout_pursuit.md`).

Sources: `melee_dynamics.md` §1, §9, pass 3 (Pydna, Cynoscephalae, Mantinea ratios); Sabin JRS 2000 (via summary); Krentz GRBS 1985 (thesis only); the casualty passages quoted above.

**Impact / dependence.** Every battle. Bimodal ancient battles (Cannae, Pydna, Hydaspes) will swing most, because army-break thresholds and loss-rate drains (morale.rs, the other agent's scope) assume the current split.

**Risk:** high. It must be retuned jointly with F2 and with the morale agent's loss drain.
**Effort:** 2-3 days. Switches: `melee_mult`, `leth_k` (existing), a new `pursuit_x10_k`/`pursuit_armour_k`, `foot_pursuit_k` (existing). Do it with ≥16 seeds per decision.

### F2 (TOP 2): Contact frontage measured on the wrong axis and summed over pairs without a cap (the "15× leader risk" pattern)

**Code.**
- `combat.rs:1258-1259`: `w = ea.overlap_on(&eb, axis.perp())`, where `axis` = centre-to-centre direction.
- `combat.rs:1286-1292`: `engaged_share` caps the sum of shares at 1. But shares are only used for push displacement and cohesion (`:1414`, `:1436`), and push magnitude ignores them when `push_bal_k=1` (`:1350`).
- `melee_power` (`:1702`) uses the uncapped `w` for engaged men, casualties and pressure, once per pair.
- The instrumentation (`:1320-1330`) sums `w/fw*2` per pair as well. The 0.1 calibration therefore used an inflated denominator.

**Why it double-counts.**

(1) Wrong axis.
- When the centres are offset laterally, the perpendicular to the centre axis is tilted toward the depth direction.
- With parallel lines, the overlap is underestimated: 100 m-wide fronts offset 30 m give 34 m instead of 70.
- With rotated boxes, the depth gets projected into the width and the overlap is overestimated.
- Snap check (`--snap`, Python replica of `overlap_on`, frontal contacts):

  | battle | engine w ÷ lateral overlap on the defender's front |
  |---|---|
  | Marathon | median 1.42 |
  | Cannae | sum 1.96 (heavy tail) |

- Example, Marathon 07:24: Athenian taxis (left) 1 vs hazarabam (west) 2. The engine gives w = 35 m; the real lateral overlap is 10 m.

(2) Per-pair sum.
- Bodies with ≥2 frontal contacts have Σw / own width:

  | battle | median | p90 |
  |---|---|---|
  | Marathon | 1.77 | 3.0 |
  | Cannae | 2.63 | 6.0 |

- In Cannae, 99% of those body-ticks are above 1. So the same front-rank men are counted 2-6× as engaged, both as strikers and as pressure.

**Confirmation.** `x_contact_cap=2` (`:1269-1284`) caps the free face. In Cannae seed 1 it cut melee casualties 4× (251→58 Roman, 533→121 Carthaginian). So about 75% of Cannae's melee is overcount.

`x_contact_cap` is order-dependent: the first pair in the loop takes the whole face. That may explain the Pydna -20 recorded in the brief.

**Correct single model.**
- Contact width = the length of the shared boundary. Project both boxes onto the tangent of the face of each body that is in contact: `right` for Front/Rear, `fwd` for Flank. Keep only the part within the contact gap.
- Then share each body's face length among its contacts in proportion to the raw overlap (not first come, first served). Every pair uses the allocated width for engaged men, casualties and pressure.
- Fix the instrumentation the same way.

**Impact.** Every melee. Most where a line meets several narrow blocks or stacked bodies: Cannae, Pydna (maniples vs phalanx), Marathon, Gaugamela, Hydaspes, Hastings.

**Risk:** medium-high. It changes melee totals and push for the battles tuned on the current behaviour. Do it before re-deriving `melee_mult` (F1).
**Effort:** 1 day plus A/B. New switch `contact_face_k`: 1 = face-tangent width, 2 = plus proportional allocation.

### F3 (TOP 3): Flank, envelopment and breach counted in up to seven places

For a hoplite taken in flank, `casualty_mult` and `protection` stack as follows:

| factor | code | value |
|---|---|---|
| shield coverage | `combat.rs:53-60`, `shield_f` 0.35 → `defeat_prob` | 0.33→0.45, **×1.36** |
| flank multiplier | `casualty_mult` `:1797-1801`, `1 + (flank_mult-1)·flank_exposure` | **×2.3** |
| naked side | `:1803-1805`, `shield_side < 0` | **×1.15** (both flanks, not only the right) |
| surrounded | `:1809` | **×1.5** per extra face on EVERY pair, including the frontal one, which already gets its own casualties |
| crowding | `melee_power :1709` (power and pressure) | the defender's own output **÷1.6** per extra face |

On top of that:
- `overhang_wrap` (`:1597-1689`) adds flank casualties with `flank_mult` and flank pen for files with no contact pair. It also sets `threat_flank` and `wrap_men`, which feed morale `m_flank`.
- **Breach** (`deform :1076-1080`) costs -0.2 cohesion and -0.12 morale, AND sets `flank_hit_left=60`. Then `melee_pair :1262` re-labels the whole FRONT contact as Flank. `engaged_men` then switches to the flank formula `(w/rank_d).min(ranks)*1.5` (`:1248`):
  - for a 100 m front, about 12 fighters instead of about 277;
  - so its power and pressure fall about 23×, and its casualties rise ×2.6;
  - losing the shove then costs more cohesion, which is a positive feedback loop that only the 60 s timer stops.

Net: a frontal pair on a body hit on a second face takes about 1.36×2.3×1.15×1.5 ≈ 5.4× per striker, before the flank pair's own casualties. Shield side and flank exposure both model "the shield does not cover this side". The surrounded multiplier and the per-pair sum both model "more enemies".

**Correct single model.**
- Armour and shield by aspect live in `protection` only. Drop `shield_side` 1.15, or make it side-specific and drop the shield term from protection.
- `flank_mult` stands only for the turning and disorder of files taken obliquely, and only on the flank pair.
- No surrounded multiplier. The extra pairs already add their blows.
- Crowding (fewer men can strike) stays, as the one real cramping effect (`compression_crush.md` §4).
- A breach should open a local flank contact of breach width (the `seg` cells already know where), not re-label the whole contact.

Sources: `flank_attack_break.md`, `flanking_dynamics.md`, `compression_crush.md`. `rates_audit.md` X10/X11/X21 marks every one of these values U.

**Impact.** Envelopment battles: Cannae, Gaugamela, Pharsalus, Zama, Leuctra (overlap), Hastings (breach).
**Risk:** medium. **Effort:** 1 day. Switches: `flank_once_k` (no surrounded multiplier, no shield_side), `breach_local_k`.

---

## Further findings (priority order)

### F4: Charge contest counts the same state two or three times; one unsourced 0.35 era constant is copied three times (medium)

Double counts:
- `steadiness` (`combat.rs:648-662`) multiplies `morale_front()` by `sf`, a step function of the state, which is itself set by morale thresholds. Morale is counted twice.
- The attacker term (`:862`) is `a = sa * … * cohesion.max(0.2) * impetus`. But `sa = steadiness(i)` already contains `(0.4+0.6 coh)` and `(1-0.3 fat)`, and `impetus` contains `(1-0.5 fat)` (`:861`). The attacker's cohesion and fatigue are each counted twice.

The 0.35 constant:
- `era_k = 0.35` (`:880`) stands for "no killing volley before firearms" for a heavy defender.
- `attacker_era_k` (`:893-899`) copies it to a heavy attacker without missiles.
- `cav_era_k` (`tuning.rs:510`, default 1) proposes it a third time.
- `charge_nerve.md` marks R1-R9 [J], and `rates_audit` lists C02-C09 as U.
- What era stands in for is the fire actually received. `fired` (`:866`) only raises the defender's resolve; nothing lowers the attacker's for the fire it is taking.

Model: use morale once (morale × quality × cohesion, no `sf`). The attacker's resolve should drop with its own `loss_rate` and `incoming_tick` during the approach, and the defender's with the attacker's impetus and its own exposure. Then era_k is no longer needed, because pre-gunpowder approaches simply have no fire.

Battles: Marathon, Leuctra, Hastings, Agincourt (charges by heavy foot), and all Napoleonic charges.
Risk: medium. Effort: 0.5-1 day. Switch: `charge_once_k`.

### F5: Shock of impact counted twice (medium-low)

The impact (`combat.rs:933-948`) does two things, both proportional to `shock*speed_f*blown_f`:
- it inflicts `files*0.04*shock*speed_f*…` casualties and a `deform` push;
- it then sets `charge_bonus = shock*speed_f*blown_f*0.6`, which multiplies BOTH melee power and pressure (`:1723`, `:1757`) and decays at 1/min (`tactics.rs:859`).

For Companions (shock 1.8) that doubles power and pressure for about a minute after the impact casualties have already been taken. The defender also takes fear `terror*1.5` per impact casualty (morale m_shock).

Model: one impulse. Either the impact resolves the collision (casualties plus displacement), or a decaying bonus does. Not both.
Effort: 0.5 day. Switch `impact_once_k`.

### F6: Dead or overridden knobs that look live (low risk, cleanup)

- `push_share_k=1` and `push_sum_k=1` are dead while `push_bal_k=1`:
  - `:1350`: `k = if bal {0} else {push_share_k}`;
  - `:1357`: `on_a/on_b` are only used in the non-bal branch.
  - The brief's "push_share_k=1 double-discounts frontage" no longer applies at the defaults.
- `melee_fatigue`, `f_walk`, `f_quick`, `f_run` and `f_recover` are never read. `movement.rs:448-453` computes `rate` and then discards it with `let _ =`.
- `f_fire` (`combat.rs:469`) is added to `fatigue` and then overwritten by `physio_phase` (`physio.rs:296`) in the same tick (`sim.rs` order: fire → … → physio).
- All of these were already listed in `rates_audit.md`.

Model: delete them, or mark them DEAD in `tuning.rs`, so nobody "tunes" them. Effort: 1 h.

### F7: Hidden constants inside rates (low-medium)

- The ×10 in pursuit (F1).
- `mag*0.03*dt/60*10` (`:1436`) is a disguised 0.3/min cohesion loss from push.
- The same push is applied as `push*0.6` to segments (`:1405`) but `push*0.5*share` to the position (`:1414`).
- `fx.melee_mult` appears in power but as `sqrt` in pressure (`:1758`).
- `armour = 0.6 + prot.melee + 0.5 shield` in pressure: protection counts again in the shove, in addition to `defeat_prob`.

None of these is sourced (`rates_audit` X20, X24, X26). Model: name each one as a Tuning field with a source, or remove it.

### F8: Physio counts heat three times; the formation fatigue factor is used for both marching and fighting (low-medium)

Heat (`physio.rs:61-63, 240, 278, 294-296`):
1. `capacity(core, dehyd)` lowers critical power, so W' drains faster.
2. `rr = r/cap` drains the slow store faster.
3. `heat = 0.6*smoothstep(1.5, 3, core)` is then ADDED to fatigue.
4. Men also drop out at core > 2.

(1)-(3) all express the same reduced capacity. Model: keep (1) and (2), which come from Cheuvront and Nybo, and drop the additive (3), or make it the only one.

`fm.fatigue` multiplies the fight share (`:182`) AND the walking terrain factor `eta` (`:229`, `:250`). Its doc says "dense formations tire faster to maneuver", so applying it to fighting is a second use.

Battles: the hot ones (Cannae, Pharsalus, Marathon, Hydaspes, Zama). Effort: 0.5 day. Switch `heat_once_k`.

### F9: Firing bodies wheel to face the target's centre, which makes oblique boxes that inflate F2 and expose flanks (medium, tactics)

Marathon seed 1: the Persian hazarabam holding in line turn from 180° to -123° (57° off) while shooting at the approaching taxeis (07:20-07:24). They then meet the hoplites with a rotated 53×14 m box. The engine counts 35-53 m of contact where the lateral overlap is 8-40 m, and the aspect geometry shifts.

`hold_line_k` (default 0) is the existing remedy for this. Sources: `formations_spacing.md`, `line_dressing.md`. Model: a body in line keeps its facing and shoots within its arc (`fire_arc_deg`). Only off-arc threats make the end files wheel (the `turned` cells).
Effort: small (switch exists). Measure together with F2.

### F10: Four mechanisms for the loser's dead and three for prisoners (medium, coordination)

Dead:
- pursuit kill_frac 0.45;
- `leth_k` + `leth_kill` 0.5;
- `collapse_k` (as Pursuit);
- `field_wounded_k` (converts the loser's wounded to dead at the end).

Turned on together, these double-count the wounded who were killed on the field: pursuit's 0.45 kill_frac already includes fugitives finished off.

Prisoners: `capture_frac` in `casualties` (`combat.rs:535`), morale `surrender_phase` (`morale.rs:826`) and `command.rs:458`.

Model: one wounded→dead path (who holds the field, at the end), one capture path (surrender), and pursuit with no capture term.
Effort: 0.5 day plus a coordination check with the morale agent.

### F11: Refusal staggered by fire on the wrong body (trivial bug, PATCHED behind a switch)

`combat.rs:800`: "a volley at close range staggers the charge" adds +0.05 refusal when `self.els[ti].incoming_tick > 0`. That is fire the DEFENDER is receiving. The term should read the charging horse's own `incoming_tick` (`i`).

Patch: `/tmp/claude-0/audit_combat.diff` adds `refuse_fire_fix` (default 0 = old behaviour) and compiles. Impact is small: it touches only charges against foot that is under fire (Waterloo, Hastings archers).

### F12: The pursuit "surrounded" multiplier stacks on per-pursuer sums (low)

`pursuit_hit` (`:1849`) multiplies each pursuer's kills by `1 + 0.7*(faces-1)`, while every pursuer pair already adds its own kills. With 3 pursuers on 2 faces that is ×1.7 on top of ×3. The router's width is also not shared among pursuers: `files = min(widths)` per pair, with no `engaged_share`. It is the same pattern as F2. Fold this into the F1 pursuit rework.

---

## Suggested order and switches

1. **F2**: `contact_face_k`, together with the F12 width sharing for pursuit. Measure first; it changes the denominator of every other calibration.
2. **F1**: remove the pursuit ×10 and add armour (`pursuit_x10_k`, `pursuit_armour_k`), turn on `foot_pursuit_k=1`, re-derive `melee_mult` from victor totals on the corrected engaged count, and turn on `leth_k` as the single loser mechanism. Coordinate with the morale agent, because loss-rate drain and army break will see 3-5× more melee loss.
3. **F3**: `flank_once_k`, `breach_local_k`.
4. **F4**, **F5**, **F8**, **F9**: separate small A/Bs.
5. **F6**, **F7**: cleanup with no behaviour change.

Every finding above except the F11 patch is analysis only. The pod was not used, and none of the switches suggested here exist yet apart from `x_contact_cap`, `leth_k`, `foot_pursuit_k`, `hold_line_k` and the patched `refuse_fire_fix`.
