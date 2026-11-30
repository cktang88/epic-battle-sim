# Morale audit: compensating mechanisms (morale.rs, command.rs, sim.rs, tuning.rs)

Date 2026-11-30. Base af35356. Read-only, except one trivial bug patch behind a switch (`/tmp/claude-0/audit_morale.diff`).
Leader *risk* (who gets hit, `leader_exposure`) is out of scope. This audit covers what happens to morale *after* a leader is lost.

## How the evidence was gathered

I added env-gated counters to a throw-away worktree. The instrumentation diff is in the scratchpad at
`/tmp/claude-0/-home-user-epic-battle-sim/2aa29b66-fd49-57a2-b99b-399b0bf27bf0/scratchpad/audmor_instrument.diff`.
I ran six battles on seed 1. The counters, totalled per side over the whole battle in morale units (one unit = a full 0-1 morale bar), were:
- `total`: the sum of all drain terms in the debug vector `mdbg[0..8]` over non-fleeing bodies.
- `army`: the part of that total from `m_army_drain * demoralization`.
- `router`: the direct morale writes from routers passing through friends (movement.rs). These are **not** in `total`.
- `frozen`: drain thrown away by the morale-cap clamp (finding 2).
- `flank w`: the summed flank weight, and the same sum with the three overlapping sources replaced by their maximum.

| battle (seed 1) | side | total drain | army drain | router hits | frozen (lost) | flank w / dedup |
|---|---|---|---|---|---|---|
| Waterloo | French | 502 | **216 (43%)** | 5.2 | 19.7 | 1094 / 1077 |
| Waterloo | Allies | 700 | **572 (82%)** | 11.0 | 21.6 | 542 / 537 |
| Pharsalus | Pompeians | 93 | **67 (72%)** | 11.3 | 0.9 | 1011 / 991 |
| Hastings | Normans | 185 | **111 (60%)** | 4.2 | 2.4 | 320 / 320 |
| Hastings | English | 58 | 28 (48%) | 0.4 | 0 | **218 / 180** |
| Zama | Carthaginians | 109 | **65 (59%)** | 12.8 | 3.4 | 529 / 524 |
| Cannae | Romans | 113 | 2 | **30.2** | 9.0 | 1209 / 1181 |
| Cannae | Carthaginians | 88 | 0 | 9.5 | **11.8** | 559 / 557 |
| Leuctra | Thebans | 11.7 | 0 | 0 | **4.1 (35%)** | 82 / 79 |

Demoralization events in the same runs:
- Zama: one Carthaginian elite foot corps, modelled as 15 elements, adds **+0.079 per element** to the side's demoralization, reaching **1.11**. The capped value for one body would be 0.3.
- Hastings: William is killed at 13:46, which adds +0.45. The Norman army breaks at 15:12 and the English win (historically the Normans won).
- Pharsalus: Pompey is lost at t=1816 s, which adds +0.375 and drains the whole army from then on.
- Waterloo: the same Guards battalion routs, rallies and routs again, and is counted twice.

Single-seed figures show the shape of each effect, not its size in fidelity.

---

## TOP 3 TO FIX FIRST

### [1] Army demoralization is a permanent per-minute drain on every body, fed by element-count-dependent sources and used three ways (HIGH impact)

**What the code does**

- morale.rs:288 `drain += tun.m_army_drain * demor;` with `m_army_drain = 0.06` (tuning.rs:699). This applies every tick to every body of the side, wherever it stands.
- `demoralization` only ever rises. Nothing decays it; `elite_rally_k` can withdraw some of it but is off by default. Its sources are:
  - command.rs:830 `demoralization += shock * 1.5` when the chief is killed (0.45), flees or leaves (0.375), or is wounded (0.075).
  - morale.rs:642 `+= (frac*8).min(0.3)` on **every rout of every elite foot element**. With `elite_cap_mode=1`, foot bodies bypass the cap (morale.rs:626).
  - morale.rs:701 `+= 0.8` when the army breaks.
- The same variable is also used:
  - in the army break threshold at morale.rs:689, `thr = army_break * resolve * (1 - 0.3*demor.min(1))`;
  - in rallying at morale.rs:548, `if demor > 1.0 { mult *= 0.2 }`.
- The loss of the chief is counted **four times**:
  1. A one-time shock of 0.3×(1.3−0.6q) to every element of his command tree, at **any distance** (command.rs:820-826; for the root command that is the whole army).
  2. +0.45 demoralization, which lowers the break threshold by 13.5%.
  3. The same +0.45 as a permanent drain of 0.027/min on every body.
  4. `resolve` falls from 0.85+0.3·courage to 0.6 (morale.rs:688), which lowers the break threshold by another 30-40%.
  - On top of this, his aura disappears, so the recovery from `m_leader` stops. `root_gone` is computed and then discarded (morale.rs:686, 690).

**Why it double-counts and compensates**

- "The army has lost heart" is already measured by `bad_frac`: casualties, routing and broken men, weighted by value. That is the doc's own definition (morale_cohesion.md §8: "army morale is a function of the fraction of frontline units in Routing or Broken").
- `demor` is a second, non-decaying integrator of the same events. It feeds back as a drain everywhere, which causes more routs, which raises `bad_frac`.
- A constant drain on a level that never decays is a rate applied to a state. Its integral grows without bound with battle length: 0.027/min over 3 h is 4.9 morale units per body.
- Only the recovery terms hold it in check, and those are themselves constant (finding 3). With `m_recover = 0.04` and the "not quiet" factor of 0.25, the equilibrium deficit under 0.027/min is about 2.7. The body is guaranteed to rout once it is in contact.
- The elite foot rule depends on element count. The same corps adds 0.3 as one body and 1.1 as fifteen elements (Zama). Rout, rally and rout again adds it twice (Waterloo).
- docs/research/hydaspes_deepdive_report.md:29 says "Elite foot keep the old rule, which Zama and Waterloo need". So this is a constant tuned to the suite, and it is compensating for something else that keeps those lines from breaking.
- The elite rout is also doubled locally: the contagion shock is ×2 for elite bodies (morale.rs:604), on top of the army-wide term.

**Correct single mechanism**

- (a) **Army break** comes from `bad_frac` against `army_break × resolve` only. Count the chief's loss once, here, through `resolve`; it is already in the code. Drop the `(1 − 0.3·demor)` factor on the threshold.
- (b) **News of a disaster** (chief killed or fled, elite corps broken) is a **one-time shock to bodies that can see or hear of it**, weighted by proximity. Model it like the contagion shock (the `m_contagion_r` survey around the event). Sources:
  - collapse_triggers.md:46: "Leader flight should be a contagion term ... a morale shock to units near and within sight of the leader, weighted by proximity".
  - morale_cohesion.md §8: a "5-10 minute delay for information to propagate".
  - Hastings (conduct/hastings.md §4.4, Gesta Guillelmi II.18): the rumour of William's death caused a flight that was **reversed** when he showed himself. That is a shock that recovers, not a permanent drain.
- (c) If a lasting level is wanted, it must **decay** (τ ≈ 10-20 min) and be measured by **share of the army's men**. For elite bodies, use the summed `men0` of the elite bodies that are currently out, so the value does not depend on how many elements the corps is split into (`elite_cap_mode=0` is a step towards this). It should never be a per-element increment.
- (d) `leader_lost_shock` applies only within the leader's aura radius, or scales with distance.

**Impact and dependants**

- Decisive in Waterloo (82% of Allied drain), Pharsalus (72% of Pompeian drain), Hastings (60%; a wrong winner in seed 1 after William's death) and Zama (59%).
- Fixing it will **lower** fidelity on Zama and Waterloo until whatever the element sum is compensating for is found. The Hydaspes report records `elite_cap_mode=0`: Hydaspes +13, Austerlitz −7.8.
- Expect Pharsalus and Hastings to change the most.

**Risk** high (four battles move). **Effort** M: three switches.
- `army_drain_k` (0 = no per-minute drain);
- `demor_decay_s`;
- `chief_shock_r` (proximity-weighted shock).

Measure them together, because removing one path alone shifts the balance onto the others.

### [2] Morale-cap clamp throws away every drain while a band is above its cap (BUG; patch provided)

**What the code does** (morale.rs:378, 391)

```rust
let cap = (e.morale0 + 0.08 * aura + 0.05).min(1.0);
m_b[b] = if m_new > cap { m.max(cap.min(m_new)).min(m.max(cap)) } else { m_new }.clamp(0.0, 1.0);
```

- When the old value `m` and the new value `m_new` are both above `cap`, the expression returns `max(m, cap) = m`, the **old** value.
- Every drain smaller than `m − cap` is therefore discarded on every tick. Per-tick drains are rate × dtm, with dt = 2 s, so about 0.001-0.01.
- A band left above its cap stays frozen there until a direct shock knocks it below. The direct shocks are contagion shock, breach, and leader loss.
- A band ends up above its cap when:
  - the leader rides off or dies (the cap falls by 0.08·aura, up to 0.12);
  - band re-centring raises the front band's offset `mor_df`;
  - the elevated morale was set when the aura was larger.

**Why it compensates** It makes a leader's lift sticky after he leaves. It also makes the **death** of a leader shield nearby bodies from drain. Both directions are unintended.

**Correct mechanism** The cap only limits recovery: `m_new.min(m.max(cap))`. All three cases check out:
- m < cap < m_new: result is cap;
- cap < m_new < m: result is m_new;
- cap < m < m_new: result is m.

**Evidence** In seed 1, the Theban (Leuctra) drain lost to the clamp is 4.1 units, **35% of all Theban drain**. Cannae loses 9.0 (Romans) and 11.8 (Carthaginians); Waterloo about 20 per side. With the switch on, Cannae seed 1 changes from a Roman army break at 11:46 (97% lost) to 08:13 (63% lost).

**Patch** `/tmp/claude-0/audit_morale.diff` adds `mor_cap_fix` (default 0 = old). Pod A/B result: see the end of this file.

**Risk** medium. It removes a hidden morale buffer from bodies near leaders, which helps whichever side has more leaders who lead from the front (Thebans at Leuctra, Alexander's side). **Effort** trivial.

### [3] Recovery is additive constants, which forced a cap and then a "no recovery in contact" patch (HIGH impact, structural)

**What the code does**

- morale.rs:322-330 computes recovery:
  - `m_recover * (morale0 − M) * …` is proportional to the deficit, which is fine;
  - but then it adds constants: `+ m_leader*aura` (up to 0.045/min), `+ m_support` (0.012/min), `+ 0.01*fb + 0.004*mot` (0.003-0.008/min, unsourced).
- Constant recovery pushes morale above baseline without limit, so a cap was added (M28, morale.rs:378). That cap was then mis-coded (finding 2).
- The constants also cancel the contact drains. The code says so at morale.rs:336-338: "Without this a leader aura and a support (0.028/min together) cancel the drain of being driven back bout after bout (0.03/min ...)".
- That led to `contact_rec_k` (default 3), the `blow_only` branch (morale.rs:345-388). It splits drains into recoverable "fear" and unrecoverable "blow" terms so that the constants cannot cancel the blow terms.
- So there are three layers, each compensating for the one before:
  1. constant recovery;
  2. a cap;
  3. a contact exception.

**Correct single mechanism** Relaxation toward a target: `rec = k · (target − M)`.
- `target = morale0 + lift`, where `lift = 0.08·aura` gives the bounded leader lift;
- `k = k0 · (0.4 + 0.6·officers) · (1 + a·aura) · (1 + s·support) · (quiet ? 1 : c_contact)`.
- Leaders and supports then speed recovery and raise the ceiling, which is what the sources describe:
  - morale_dynamics.md Q4/Q5: recovery comes from relief, leader presence and a successful counter-attack, not from elapsed time;
  - morale_cohesion.md §9.1: b1·C·(1−M) is already a relaxation form.
- No cap is needed, because the target bounds it. The contact rule becomes a single small `c_contact`, which can be sourced to Sabin JRS 2000 p.15 (lines broke from accumulated loss and fatigue). `blow_only` and the cap can then go.

**Impact** Every battle, through every body that has a leader or a support. Pharsalus already notes that `contact_rec_k=3` "freezes half of Caesar's first line" (pharsalus_deepdive_report.md:58).

**Risk** high: a re-calibration. **Effort** M: a `rec_relax_k` switch that replaces lines 322-349 and the cap. Pair it with [2].

---

## Further findings (prioritised)

### [4] Routers passing through friends: a second contagion term, summed per overlapping body (MEDIUM, easy)

**What the code does** movement.rs:741-748, for each overlapping fleeing body and each tick:

```rust
o.cohesion -= 0.15*dtm*2.0;
o.morale -= 0.03*dtm*2.0;
```

- That is 0.06/min **per router** that overlaps the body, summed over routers.
- It has no `sens`, no leader steadying, no fort damping and no cap.
- It is not recorded in `mdbg`/`mdrain_acc`, so it is invisible in BSIM_DEBUG_MOR and in the rout-drain statistics.

**Why it double-counts** The continuing contagion term (morale.rs:201, 286) already counts every fleeing friend within 200 m, and an overlapping router is the nearest possible one, so it gets the highest weight. The direct write is 3× `m_contagion` per body. In seed 1 at Cannae it is 30 morale units on the Romans (about 21% of all their morale loss).

**Correct mechanism** Keep the **cohesion** disorder of a crowd passing through the ranks (physical, Agincourt), and drop the morale write; contagion already models the fear. If an extra term is wanted, put it inside the contagion weight, for example with a weight above 1 when the router overlaps.

**Risk** medium: Cannae and Zama lean on it. **Effort** S: a `router_mor_k` switch (1 = old).

### [5] Flank weight sums three overlapping measures of the same enemy (MEDIUM)

**What the code does**

- morale.rs:249-250: `flank_men = e.threat_men + e.wrap_men + contact_flank_men; weight = (flank_men/men).min(1.0)`.
- An enemy in contact on our flank and facing us passes the perception test, so it is counted:
  - in `threat_men` with imm = 1 (tactics.rs:591-728);
  - again in `contact_flank_men` (morale.rs:208);
  - and, if it overlaps our end in melee, a third time in `wrap_men` (combat.rs:1679).
- `min(1.0)` hides the sum whenever the threat is large. It bites exactly in the case the comment cites, a small force on a large body (Leuctra, 400 men against 3,700).

**Evidence** At Hastings the English flank weight is 218 summed against 180 with the three sources replaced by their maximum. That maximum is a lower bound on the true union, so the true overcount is at most 21%. Elsewhere it is 0-4%.

**Correct mechanism** The union by enemy body: for each enemy element, take the maximum of its three contributions, then sum over enemies.

**Risk** low-medium. **Effort** S. This needs a small per-body enemy list. `threat_w`/`th_men` already exist in perception.

### [6] Fire is counted four times: loss rate, fear shock, suppression and unanswered fire (MEDIUM)

**What the code does** A body under missile fire it cannot answer pays:
- the loss-rate drain (morale.rs:238);
- `m_shock * fear_tick/men` (morale.rs:357);
- `m_supp_k * suppression.min(1.5)` (morale.rs:238). Suppression is clamped at 2.0 at the hit (combat.rs:505) and at 1.5 again here, and decays with τ = 30 s;
- a **constant** `m_unanswered` 0.03/min whenever `incoming_tick > 0` (morale.rs:276).

The option `unans_harm_k` makes `m_unanswered` scale with the loss rate, which literally adds a second loss term.

**Why it double-counts** Four terms with one cause. morale_cohesion.md §6 itself says "suppression alone should not make it rout". Carrhae and Arsuf, cited in the code, show that harmless fire was borne for hours.

**Correct mechanism**
- `fire_drain = loss_drain × (1 + u·[cannot reply])`: unanswered fire is a *multiplier* on the harm, du Picq's "fire one cannot answer".
- Suppression acts on the body's own fire effectiveness only.
- `m_shock` only for causes whose terror exceeds their lethality (artillery, elephants, impact).

**Risk** medium: Agincourt, Carrhae, Waterloo and Hastings archery. **Effort** M.

### [7] Losses are counted twice, and the amplifier is an unbounded quadratic (MEDIUM)

**What the code does**

- The loss drain is `m_loss_k·(lr/m_loss_ref)·amp` with `amp = 1 + (lr − 0.03)/0.03` and no ceiling (morale.rs:227). That makes the drain quadratic in the loss rate: at 9%/min it is 0.81/min.
- On top of that:
  - `m_shock·fear·cas/men·sens` adds about 12%×fear of the same casualties again (morale.rs:357; melee fear is the enemy's `terror`, trample fear is 3.0);
  - cohesion falls by `1.2·cas/men` (morale.rs:429), which leads to a rout through `cohesion < 0.1`.

**Why it compensates** The quadratic is what makes concentrated losses decisive. It also makes a corps split into many elements break sooner than the same corps as one body: the front elements take all the losses and their `lr` doubles, so the drain goes up 2-4×. The loss rate is per element, not per fighting front.

The doc proposed ×1.5 above 3%/min (morale_cohesion.md §9.1) and labels it an "inference". rates_audit M03 flags it as well.

**Correct mechanism**
- A bounded amplifier (×1.5), or none.
- The loss rate measured against the men actually exposed, so it does not depend on how a body is split.
- `fear_tick` kept for terror only, as in [6].

**Risk** medium-high: it is the main breaking driver. **Effort** S for the switch, then calibration.

### [8] Three implementations of "being driven back" (MEDIUM, cleanup)

- `m_push·push_tick` (morale.rs:352). `push_tick` is summed over contacts and capped at 1.0 per tick (combat.rs:1437), a clamp that hides a sum over neighbours.
- `bout_shock_k` (combat.rs:1489-1497, off by default).
- `push_ground_k` (combat.rs:1004-1023, off by default).

All three model the same thing: ground given (Thuc. 4.96; du Picq). The two direct writes bypass `drain_b` and `blow_only`, though they do log to `mdrain_acc[7]`.

**Correct mechanism** Pick one. `push_ground_k`, the cost per metre of ground given, is the best sourced (ground_given.md). Retire the others, and do not cap a sum over contacts.

**Risk** low while the alternatives are off. **Effort** S.

### [9] Chief flight, death and wounding (part of [1]; listed separately for the leader-risk agent)

- leader_ai flight (command.rs:741-751, p = (0.45 − courage)·0.9·(1 + routing)/min) and `chief_leaves` (command.rs:229) both call `leader_lost_shock(0.25)`.
- Death calls it with 0.3 for depth 0 and 0.15 otherwise (combat.rs:624).
- For the chief, each of these becomes the four paths in [1]. In addition:
  - cohesion falls by 0.4·shock with no clamp; it is clamped at the next morale tick;
  - the shock ignores distance and uses (1.3 − 0.6q), not `sens`.
- The doc proposal is morale −0.05, cohesion −0.10, with a replacement within 10 min (morale_cohesion.md §9.1; rates_audit item 11). The code uses 0.3 and 25-40 min.

**Interaction with the leader-risk fix** Once it lands, chief deaths will become rarer. Some battles may then lose a mechanism they relied on, such as Hastings needing Harold's death. That is expected and correct.

### [10] The du Picq front-sees-rear term counts present men as fleeing (LOW-MEDIUM)

- morale.rs:296-300: when rear-band morale is below `th_rout`, all of `rear_men` are added as "fleeing" (`own = 4·rear_men/men`) to the front's contagion. Those men are still standing.
- The men who have actually gone, through `band_leave` (morale.rs:462-474), are moved to `absent` and drop out of every contagion survey.
- The `rear_gone` rout rule (morale.rs:450) then adds a third path.

**Correct mechanism** Contagion from the rear counts `rear_fled` (men seen going) over the last few minutes, not the men still present.

**Effort** S.

### [11] Quality is counted three or four times in break resistance (LOW; document, do not necessarily change)

- morale0 +0.3q (world.rs:764).
- `sens` −0.6q on every drain (morale.rs:228).
- `th_rout` −0.1q (morale.rs:295, 442).
- The contagion and leader shocks −0.6q.
- Surrender resolve q·mot.
- Army value q^1.5.

A q = 0.9 body against a q = 0.3 body: +0.18 start, ×0.68 drain, −0.06 threshold. Together that is about 3× the time to break. Each factor is defensible on its own, but nothing calibrates their product. Clark's data (a third of battalions over 40% loss before breaking) is the check named in morale_cohesion.md §9.2.

### [12] Surrender: quarter applied twice by era (LOW)

morale.rs:729-733 scales the surrender hazard by `quarter` (0.5/0.45/0.85), and morale.rs:819-827 kills `1 − spared` (0.65/0.55/0.05) of those who do surrender. Both encode "is quarter given in this era". Ancient: 0.5 × 0.35 = 0.175 of the modern capture yield. These are arguably two different things: the willingness to try, and the outcome. But rout_pursuit.md gives one figure (quarter refused ~20%, 0-50% medieval), not two. Magic numbers: cavalry ×2 in `enemy_men`, the 0.4 ratio, and the additive `trapped` weights. The doc's 0.1-0.3/min is close to the code.

### [13] Rally (LOW; mostly already in rates_audit)

- morale.rs:530-551: the Broken factor (×0.08, or ×0.3 with an aura above 0.3) contradicts the doc's Broken base being higher than Routing.
- `demor > 1.0 → ×0.2` is a step threshold on an unbounded integrator. With the per-element elite counting, Zama's Carthaginians cross it from one corps.
- Every rally resets morale to `th_waver + 0.05`, whatever the body's officers or leader.
- No double count, but `aura` enters rallying twice: `1 + 1.5·aura`, and the Broken branch at `aura > 0.3`.

### [14] Contagion "seen" includes the witness's own men (LOW)

morale.rs:173 starts `seen` at `men.max(10)`. A large body dilutes the panic it sees, so splitting a witness into k elements raises each element's contagion by up to k×. The new-rout shock uses the same `friend_seen`. The fix is to weight own men by a fixed visibility (for example half of own men), or to use the men within r around the witness's position whatever element they belong to.

### [15] Initiative (command.rs:777-805): no double counting found

- It is gated per minute, the RNG is tick-seeded, and there is a 600 s refractory period.
- Unsourced constants: 0.1, 0.08, ×2 / ×0.3 for "vulnerable", ×0.3 beyond 1 km, and (aggression × initiative)^1.5.
- "Halt costly attack" (command.rs:806-815) rolls 0.3·caution each minute once losses pass 25-65%.
- Low priority.

### [16] Hygiene (trivial)

- morale.rs:240-356: the whole-body `drain` is computed and then discarded (`let _ = drain;`). Only `drain_b` is used.
- The debug vector `mdbg` re-derives each term by hand and has drifted: `mdbg[2]` (flank) omits the `(1 − 0.7·fort)` factor that the real term has.
- Direct morale writes never reach `mdrain_acc`, so they are invisible to BSIM_DEBUG_MOR and `rout_drain` (the `give_ground` and `bout_shock` writes in combat.rs do log to slot 7). They are:
  - routers ([4]);
  - `leader_lost_shock`;
  - breach −0.12 (combat.rs:1080);
  - charge refused or faltered −0.04/−0.05;
  - army broken −0.15;
  - the contagion shock.
- Fix: one `apply_morale_hit(i, kind, v)` helper that logs every write.

---

## Source notes
- No primary source gives a per-minute morale rate. All drain and recovery rates are design values (morale_dynamics.md §Q6; morale_cohesion.md §9.3).
- So the argument for each change is structural: one cause, one term.
- The specific anchors are:
  - du Picq (contagion from the rear; withdrawal brings terror; the leader steadies);
  - Sabin JRS 2000 p.15 (accumulated loss and fatigue);
  - Gesta Guillelmi II.18 (a rumour of the chief's death is reversible);
  - collapse_triggers.md:46 (leader flight is a proximity-weighted contagion shock);
  - Clark 1954 via the Dupuy Institute (no fixed threshold);
  - morale_cohesion.md §8 (army morale is the routing/broken fraction, with a 5-10 min delay).

## Suggested order
1. [2] `mor_cap_fix` (bug, trivial).
2. [1] army drain, decay and proximity shock (three switches, measured together).
3. [3] relaxation recovery, which retires the cap and `contact_rec_k`/`blow_only`.
4. [4] routers.
5. [5] flank union.
6. [6] and [7] fire and loss consolidation.

Re-measure Zama and Waterloo after [1] and look for what the per-element elite sum was hiding.

## Pod A/B: `mor_cap_fix=1` (podab.sh, 4 seeds, the whole suite)

The summed change over the real battles is **−29.5**, which is past the ±24 threshold, so the result is WORSE.
- Down: Cannae −12.1, Hydaspes −16.9, Pydna −3.6, Agincourt −2.7.
- Up: Zama +7.2, Thermopylae +2.7.
- Tests: no change.

This bears out the point of the audit: the suite depends on a buggy morale buffer near leaders. The fix is still correct, but **do not turn it on by itself**. Turn it on together with [3] (relaxation recovery, which removes the cap) and [1] (army drain), then find out what Cannae and Hydaspes were getting from the frozen morale. Seed 1 suggests what that is: the Carthaginian/Macedonian lines near Hannibal and Alexander, who lead from the front, kept their morale through the frozen bands, and that held their centres.
