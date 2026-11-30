# Line relief (triplex acies): report

Patch: /tmp/claude-0/relief.diff (against origin/main 4f9fa44, a docs-only commit ahead of ae69751). Nothing is committed and the worktree has been removed.
Research: docs/research/params/line_relief.md (in the patch).
Switch: `relief_k` (default 0, which keeps the old behaviour). **Recommendation: turn on `relief_k=1`.** At 24 seeds it changes only Pydna (+8.2) and Cynoscephalae (-0.3) and wins the micro test by +62.5. The suite sum is +8.0, just under the ±10 noise threshold, so the verdict is "unclear" overall. But the Pydna gain is positive at every stage (+5.0 / +2.8 / +14.9 / +5.9).

## 1. Research (line_relief.md)

**Primary texts read this session [V]:**
- **Livy 8.8.9-13**, in Latin. The trigger is "si hastati profligare hostem non possent": the hastati are relieved when they cannot beat the enemy, not after a set time. They retire "pede presso ... in intervalla ordinum principes". The triarii kneel under the standards, take both lines into their intervals and close them ("res ad triarios rediit").
- **Polybius 14.8.5**: "the usual Roman practice". **15.9.7**: the quincunx is the custom, and at Zama the maniples stood in files instead. **15.13.7**: the principes' officers "brought up their ranks to assist"; this is support, not a passage of lines. **15.13.9-10**: Hannibal's third line levelled spears against its own fugitives. **15.14.3**: the principes and triarii closed up on the wings.
- **Polybius 3.113.3**: at Cannae the maniples were placed "closer together than was formerly the usage", with depth "many times" the front.
- **Polybius 18.30.6-8**: open order of three feet each way. **18.24.10**: troops received "into the gaps between the maniples".
- **Caesar BG 1.25**: the third line met a new threat. **BG 1.52**: Crassus sent in the third line because he "could move more freely" than the officers in the line, so commander presence matters. **BC 1.45-46** (Ilerda): "the unexhausted were always taking the place of the exhausted", for five hours. **BC 3.89, 3.93, 3.94**: the third line was held back until Caesar's flag signal, then came up "fresh and vigorous in place of the exhausted".
- **Herodotus 7.212**: the Greeks fought "in turn" by nation.

**Polybius 6.21-23** gives only the classes and their arms, not the battle order.

**Modern work:**
- Sabin JRS 2000 [V, OCR, per the coordinator]: lulls, supports held back outside javelin range, and a move "up smoothly into the intervals".
- Taylor, Historia 2014 [S]: intervals of about 10-20 m that never fully closed.
- Zhmodikov 2000 [S]: change-overs happened in the missile phases.
- Goldsworthy, Wheeler and Koon [M/S]: not read directly.
- No source gives how long a line fought before it was relieved.

**Other armies:**
- Documented only for Thermopylae day 2 (Hdt 7.212) and Caesar's cohorts (BC 1.45).
- Not relief: Gaugamela's second line [M], Carthage at Zama, Agincourt, the Swiss echelon, the tercio countermarch, and the linear "passage of lines" [M].

## 2. Engine (relief_k)

**Data, not scenarios:**
- `Doctrine.relief` is set to true in the presets `roman_manipular` and `roman_triarii`.
- The unit type `roman_triarius` has `last_reserve: true`.
- New preset `greek_contingents_in_turn` (Hdt 7.212). It is not applied to any scenario.

**Supports** (tactics.rs `covering_friend`, `interval_beside`):
- A close-order body of a relief doctrine holds station behind a body of a line drawn up ahead of it in its own command, at the gap at which it was deployed (Sabin p. 15-16; Livy 8.8.10).
- A body behind an interval counts as covered.
- This applies only if the line ahead was drawn up with passable intervals: at least half the supporting body's front (Polybius 18.30, open order to close order).
- With the intervals closed (Cannae, Polybius 3.113.3) the lines stay one deep mass, as before.

**Relief** (command.rs `relieve_lines`, every 30 s), all formulas with no thresholds:
- **Shares.** The front body's push share is s_F = P_F/(P_F+P_E), and the relieving body's is s_R = P_R/(P_R+P_E'). Both use the engine's own `melee_power` pressure: front men, front-band fatigue, morale state, cohesion, depth and armour. So fatigue, losses, being driven back and freshness are each counted once.
- **Condition.** Relief happens when s_F ≤ ½ (Livy's "cannot beat") and s_R > s_F.
- **Who relieves.** Relievers come from the same command and from a line drawn up behind, standing as supports and not yet relieved themselves. A relieved body follows behind and is not sent in again (hastati, then principes, then triarii).
- **Triarii.** They are used only when no other line behind would do better.
- **Order latency.** The condition must persist through the command's processing time plus the signal's travel from the nearest leader. These are the same terms `send_order` uses, so commander presence and era enter here.
- **Execution is physical:**
  - It happens only in a lull.
  - It happens only if the relievers can march up at the quick step and the front can pass back before the lull ends.
  - Passage time = gap / v_quick + (blocked share) × the formation's change time.
  - The blocked share comes from the lateral overlap of other formed friends in the front body's way back or the relievers' way forward. It is 0 in a quincunx and 1 for files (Zama) or closed intervals (Cannae).
  - The relievers advance straight to the front line. The relieved body withdraws to their old line and then rejoins its order.

**Other changes:**
- `melee_power` is now pub(crate).
- The old scripted `rotate_lines` is untouched. No scenario uses it.
- New micro test: scenarios/tests/triplex_vs_deep_line.json.
- Debug output: `BSIM_DEBUG_RELIEF="<name prefix>"`.

## 3. Measurements

### Pod A/B, whole suite, `relief_k=1` vs base

Sequential podab `relief_e`, 4 → 8 → 16 → 24 seeds. Nonzero deltas:

| Battle | 4 | 8 | 16 | 24 (base → var) |
|---|---|---|---|---|
| pydna | +5.0 | +2.8 | +14.9 | 78.9 → 87.1, **+8.2** |
| cynoscephalae | +0.5 | +5.2 | -2.6 | 78.9 → 78.6, -0.3 |
| tests/triplex_vs_deep_line | +62.5 | +62.5 | +62.5 | 37.5 → 100 |

All other battles show +0.0 at every stage: agincourt, austerlitz, cannae, cowpens, gaugamela, hastings, hydaspes, leuctra, marathon, pharsalus, thermopylae, waterloo, zama. The real-battle sum is +5.5, +6.8, +9.5 and +8.0, all "unclear".

Pydna checkpoints at 16 seeds (base → var):
- rom_win: 75 → 100%
- mac_breaks: 75 → 100%
- mac_losses: 12.5 → 62.5%
- rom_losses: 0 → 87.5%
- ratio: 0 → 87.5%
- gaps_then_rout: 75 → 100%
- pyd_pc_flight: 0 → 37.5%

### Micro test

A three-line legion against one 15-deep line, both of 3,000 of the same men. With relief_k=0 the legion lost all 4 local seeds. With relief_k=1 it won all 4, with 4-9 relief events per run, mostly principes relieving hastati. Triarii came in after their principes had been relieved.

### Earlier version rejected

My first version held supports back regardless of intervals. It cost Cannae -10 to -15: the Roman lines no longer pressed into the front, Roman losses fell from 78% to 46%, and car_wins dropped to 75%. That did not fit Polybius 3.113-115, which led to the interval gate above. With the gate, Cannae is bit-identical to the base.

### Relief events per Roman battle (local, relief_k=1, seeds 1-4)

| Battle | Relief events per run | When | Against the sources |
|---|---|---|---|
| pydna | 24-30 | from 15:49 (contact about 15:40) to 16:30-17:04; mostly principes for hastati, then triarii | No source describes relief at Pydna. The Roman front gave ground before the phalanx (Plut. Aem. 20), and the battle took about an hour (Plut. 22); the relief window fits that hour. |
| cynoscephalae | 2-4 | 09:40-10:05, and once at 12:10 | Almost all are Legio I triarii relieving hastati on the Roman right, where the principes are away with the tribune (Polyb. 18.26). On the left, against the phalanx, fresh principes would do no better (s_R ≈ s_F ≈ 0.15), so there is no relief; Polybius 18.25 has the left simply driven back. |
| zama | 0 | none | Matches Polybius 15.13-14: support, then extension to the wings, no passage. Each line is a separate command and the maniples stand in files, so the passage time exceeds the lull. |
| cannae | 0 | none | Matches: the intervals were closed (3.113.3), so the lines form a single mass. |
| pharsalus | 0 | none | Each line is its own command, so the scripted orders still govern (see below). |

## 4. Scenario audit

- **Doctrine and deployment.** Every Roman scenario already uses the roman_manipular or roman_triarii presets.
  - Zama: files with lanes (15.9.7). Matches.
  - Cannae: deep maniples with closed intervals (3.113.3). Matches.
  - Cynoscephalae and Pydna: quincunx, with the principes offset by half a spacing. Matches.
  - Pharsalus: three cohort lines (BC 3.88-89).
  - No scenario edits were needed.
- **Fake rotation in pharsalus.json.** `cae_l2`, `cae_c2` and `cae_r2` carry the note "Second line goes in to support the tiring first line (triplex acies)". They trigger on `fatigue_above 0.5` or 20% routed. That is a constant-threshold stand-in for relief with no source: Caesar does not describe a second-line relief at Pharsalus. The third-line order is a documented commander's signal (BC 3.89/3.94), though its trigger is a proxy too. I left both in place. Merging the line commands would let relief_k drive the second line, but that changes the scenario for everyone, so it is a separate decision.
- **Thermopylae** (coordinator's note):
  - scenarios/thermopylae.json contains no RotateLines order; no scenario uses it.
  - It models the third day, when all fought outside the wall (Hdt 7.223), so Hdt 7.212's turn-by-nation does not apply. I did not apply the new preset `greek_contingents_in_turn`; it is ready for a day-2 scenario.
  - The Persian "second division relieves the first" order is a scripted follow-on wave, not a documented relief.

## 5. Coordination with the "lines" agent

- **tactics.rs `decide_attack`.** I added an early return right after the target is chosen (`let j = j as usize;`) and before the charge and fire logic. It applies only when relief_k > 0. If the lines agent changes target choice or facing in `decide_attack`, this branch needs to stay after target selection.
- **New helpers** `covering_friend` and `interval_beside` sit just above `decide_attack`.
- **Not touched:** frontage, contact width and facing code.
- **combat.rs:** only the visibility of `melee_power` changed.
- **The relief trigger reads `melee_power` with full-front width** (min of the two bodies' widths). If the lines agent changes how frontage enters pressure, the shares change with it, consistently.
