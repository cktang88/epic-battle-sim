# Cohesion in the melee: why formed bodies lose their order in minutes

Agent co_. Question (contagion_report.md, rout_attrition_report.md): formed bodies' cohesion falls from 1 to 0
within a few minutes of melee at under 1% loss. That arms the breach test (cohesion < 0.35 with the line driven
in) and the rout. Cohesion is order: files closed, ranks dressed. Which terms take it away, and do they have a
source and a correct unit?

**Short answer.** Two terms take almost all of it, and neither is sourced:

1. **The shove's flat disorder, `push_coh`.** It is 0.3/min × imbalance × share, taken by the loser of the push
   whenever it is "cramped". This was 33-45% of the order lost before routs at Cannae, Pharsalus (Caesarians),
   Cynoscephalae (Romans) and Hastings. It is marked "PROVISIONAL, unsourced" in tuning.rs (rates_audit F7). It
   also counts the same event twice: ground the loser cannot give already closes up its ranks in `packed`
   (press_k, compression_crush.md 4). Packing carries the sourced effects of crowding: the share of men able to
   strike and ward, the kill share and the crush. The cohesion term charges that compression a second time, and
   it feeds a loop: pressure depends on cohesion, so the imbalance grows to 1.0 and the term runs at full rate.
   **Fixed** behind `push_order_k`.
2. **Fugitives passing through a formed friend.** This costs 0.3/min of cohesion **for each router overlapping
   the body, every tick** (movement.rs `separate`: 0.15 × dtm × 2). A router that stays inside a maniple for
   minutes costs it its whole order. This was 17-45% of the loss before the fix and is 29-68% after it. It is in
   movement.rs, which belongs to the movement agent, so it is **not changed here** (see Still open).

The other terms are small or follow from the collapse. Casualties (1.2 × the share lost) are 4-26%. The breach's
-0.2 is 3-35%, and it fires only once cohesion is already below 0.35. Charges refused or recoiled (cavalry) are
0-33%, mostly horse. The second front, news and leader loss, and trampling are 0-10%.

## 1. Measuring

A per-term cohesion log was added (instrumentation, no behaviour change):

- `Element::coh_acc[11]` records the cohesion lost by cause since the body was last fully dressed (cohesion ≥
  0.999). The causes are casualties, push, ground given, breach, second front, news/leader, charge/recoil/evade,
  trample, movement phase (the phase delta, measured in sim.rs, so that movement.rs is not touched) and cohesion
  regained.
- `Element::coh_low_s` records the melee seconds at which cohesion first fell below 0.35.
- `battlesim run` prints a "cohesion lost before routs before the army break, by cause" line per side.
- `BSIM_DEBUG_COHROUT=<name prefix>` prints one line per rout after melee, with the vector.

Within the movement phase, a temporary split by ground (not committed) showed that the in-melee loss at Cannae,
Pharsalus, Cynoscephalae and Hastings was on level ground (rough-ground loss was 0.00-0.04 of 0.2-8.8). A tick
trace of the losses showed steps of exactly 0.0100 per 2 s tick, with facing constant and velocity 0. That is the
router-passage rate, 0.15 × 2 × 2/60, not the about-face (also 0.01, but with the facing flipping).

**The shove trace.** Cannae seed 2, `Hastati C 5` against `Gauls W`, from `BSIM_DEBUG_GIVE`:

- Contact at t = 2496 s with push magnitude 0.05.
- It is "cramped" on every one of 1215 ticks. The probe behind it finds principes on an Attack order
  (`room_behind`). For the first minutes it still gives the ground it is driven (want 0.009 = got 0.009), yet it
  pays the cramped disorder and is packed as well.
- The magnitude climbs as its cohesion, and with it its pressure, falls: 0.20 at +30 s, 0.46 at +3 min, 1.00 from
  +6 min.
- It then stands at full imbalance for 20 minutes. The push takes 0.91 of its order; casualties take 0.09.
- It routs at 12.9% loss after 20 min of melee, having fallen below the breach threshold at minute 4.8.

**Per-term shares before the fix.** Cannae, Pharsalus, Cynoscephalae and Hastings, seeds 1-2, routs after melee
before the army break. Shares are percent of the cohesion lost.

| Battle | Side | Routs | Melee min p50 | Below 0.35 (melee min p50) | Loss at rout p50 | cas | push | breach | charge | move (router passage) | other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Cannae | Romans | 101 | 29.1 | 87/101 at 7.4 | 9.6% | 4 | **41** | 10 | 3 | **41** | 1 |
| Cannae | Carthaginians | 25 | 30.6 | 16/25 at 8.0 | 14.3% | 21 | **33** | 5 | 24 | 17 | 0 |
| Cynoscephalae | Macedonians | 74 | 15.2 | 58/74 at 0.7 | 6.2% | 5 | 12 | 32 | 4 | **43** | 3 |
| Cynoscephalae | Romans | 68 | 25.9 | 43/68 at 10.3 | 15.3% | 22 | **36** | 15 | 0 | 26 | 0 |
| Pharsalus | Caesarians | 67 | 21.5 | 26/67 at 26.9 | 21.5% | 32 | **45** | 3 | 0 | 20 | 0 |
| Pharsalus | Pompeians | 16 | 24.9 | 8/16 at 4.7 | 9.3% | 11 | 8 | 4 | 25 | **43** | 9 |
| Hastings | English | 12 | 29.6 | 7/12 at 27.2 | 13.6% | 18 | **34** | 13 | 0 | 33 | 2 |
| Hastings | Normans | 20 | 35.2 | 13/20 at 9.5 | 17.3% | 9 | **39** | 5 | 14 | 27 | 7 |

(The breach_once_k fix, 86a506b, had already lengthened the melee before rout. The order still went in the first
minutes of melee, and the rest of the fight was fought in the breach state.)

## 2. Each term: source, unit, double counting

| Term | Where | Size | Source | Unit | Verdict |
|---|---|---|---|---|---|
| Push, cramped (`push_coh`) | combat.rs push | 0.3/min × mag × share × (1 − 0.8 held) | none ("PROVISIONAL, unsourced", F7) | per minute, per body, by share of front (correct) | **double count** with `packed` (the same blocked ground). Positive loop through pressure (fighting_order, files_intact) |
| Push, `push_coh_k` alternative | combat.rs | ground wanted / rank slack | compression_crush.md 4 | per metre | counts the ground wanted, not the ground blocked, and is also a second count of `packed`. Not used |
| Ground given (`push_ground_coh`) | combat.rs `give_ground` | 0 (off) | ground_given.md | per metre | off |
| Casualties | morale.rs | 1.2 × cas / men | morale_cohesion.md has c1 = 0.05 per 1%/min, i.e. 5 × the share lost [UNVERIFIED in the note itself] | per man (share of the body), per tick: correct | kept; files closing over the fallen is real disorder, and it is smaller than the note's value |
| Breach | combat.rs `open_breach` | −0.2 once per 60 s state | none | per event | follows the collapse (it needs cohesion < 0.35 already); morale side fixed in 86a506b |
| Router passage | movement.rs `separate` | 0.3/min per overlapping router per tick | none | **per router-tick, summed over routers**: a fugitive that stays inside keeps charging | movement owner; see Still open |
| Rough ground cap | movement.rs | to the ground's cap | Polybius 18.31.5-6 (calibrated) | toward a level, not a rate | sourced; ~0 in melee here |
| Charge refused / recoil / evade | combat.rs, tactics.rs | 0.05-0.12 per event | none | per event | horse; not the foot's collapse |
| Second front | tactics.rs | second_front_cost × cost × sens | second_front.md | per event | 0% in these traces |
| News, leader loss | morale.rs, command.rs | coh × weight | morale_cohesion.md (leader lost: 0.10) | per event | small |
| Packing (`packed`) | combat.rs press | blocked ground / rank slack | compression_crush.md 4; Sabin p. 15; Ammianus 31.13 | per metre blocked | is the compression; not a cohesion write |

No term is per-tick where it should be per-minute; the rates multiply by dt/60. The double count is in the push:
one event (ground driven that cannot be given) writes both `packed` and cohesion. The same imbalance also drives
the morale terms (`push_ground_k`, the logged push shock), which are morale, not order.

## 3. How fast close order actually dissolves: sources

- **Sabin, JRS 90 (2000)** [V] (read in full, melee_bouts_lulls.md pass 2). Battles lasted hours: Livy has
  several; Vegetius 3.9 has two or three; at Ilerda cohorts fought for five hours (Caesar BC 1.45-7). Lines stood
  at a "safety distance", came into contact in "brief and localized" flurries, and stepped back to re-impose the
  distance (pp. 14-15). Formations gave ground, "hundreds rather than tens of yards", "without fleeing altogether"
  (p. 7). The final break came from "the breaching of their line, a psychological shock such as the death of the
  general, or the sheer accumulation of casualties and fatigue". Order did not melt in the shove; crowding came
  from flank and rear attacks, which "crowded the victims in on one another" (p. 15). That is `packed`.
- **Polybius 18.31-32** [V] (LacusCurtius, Paton). The phalanx needs "level and clear ground" (31.5). Obstacles
  "impede and break up such a formation" (31.6). Its formation is broken up when it pursues or retreats and leaves
  parts of the army behind (32.3-4). Disorder comes from ground and movement, both modelled elsewhere, not from
  minutes in the press. Roman spacing is 3 ft every way (18.30.8), the slack that packing closes.
- **Thucydides 5.71-73** [V] (livius.org). The line drifts right as each man covers his unshielded side (71.1).
  Gaps open from manoeuvre (72.1). The Argive centre was routed "instantly ... the greater number not even
  waiting to strike a blow" (72.4): a moral collapse, not order worn away in a shove.
- **Du Picq, Battle Studies** [V] (dupicq_battle_studies.md). Combat between masses was "a series of individual
  conflicts" with the front-rank man relieved from behind. "There is no shock of infantry on infantry. There is no
  physical impulse, no force of mass. There is but a moral impulse." Demoralization "began in the rear ranks".
- **Krentz, "The nature of hoplite battle", ClAnt 4 (1985)** [S] (combat_exertion.md 3c). He rejects the
  rugby-scrum othismos; pushing, if any, did not decide the fight.
- **Goldsworthy, The Roman Army at War (1996)** [S] (via Sabin and combat_exertion.md). Lines withdrew during
  lulls to recover; most front-rank men stayed behind their shields.

None of these gives a rate at which a shove disorders a line. All say a line held its order for long periods in
contact, and lost it to ground, movement, flank and rear crowding, a breach, or the moral collapse of the rear
ranks. The engine models each of these through its own mechanism. A flat per-minute disorder from losing the
shove has no source, and where it is meant to stand for crowding, `packed` already is that.

## 4. Fix: `push_order_k` (tuning.rs; combat.rs push)

With `push_order_k` = 1 and `press_k` on, a body of foot losing the shove takes no `push_coh` cohesion loss. The
ground it cannot give is its compression (`packed`), and that is where the crowding's effects are. Horse keeps the
old term (it is not packed). Nothing else changes: packing, displacement, morale, the push shock and `held`.

Default **1** (adopted; it was gated at 0 against 1, see 5). Ablation: `BSIM_TUNE='{"push_order_k":0}'`.

**After the fix.** The same four battles, seeds 1-2:

| Battle | Side | Melee min p50 | Below 0.35 | Loss at rout p50 | cas | push | breach | charge | move (router passage) |
|---|---|---|---|---|---|---|---|---|---|
| Cannae | Romans | 29.1 -> 27.6 | 87/101 -> 49/99 | 9.6 -> 11.9% | 18 | 0 | 8 | 4 | **68** |
| Cannae | Carthaginians | 30.6 -> 22.0 | 16/25 -> 9/20 | 14.3 -> 17.0% | 38 | 1 | 1 | 30 | 29 |
| Cynoscephalae | Macedonians | 15.2 -> 14.8 | 58/74 -> 50/72 | 6.2 -> 5.5% | 8 | 0 | 30 | 4 | **57** |
| Cynoscephalae | Romans | 25.9 -> 27.4 | 43/68 -> 16/56 | 15.3 -> 15.0% | 44 | 0 | 12 | 1 | 42 |
| Pharsalus | Caesarians | 21.5 -> 24.2 | 26/67 -> 1/63 | 21.5 -> 23.3% | 82 | 0 | 0 | 0 | 17 |
| Pharsalus | Pompeians | 24.9 -> 29.9 | 8/16 -> 15/28 | 9.3 -> 8.2% | 7 | 0 | 9 | 19 | **57** |
| Hastings | English | 29.6 -> 28.7 | 7/12 -> 1/10 | 13.6 -> 13.5% | 56 | 0 | 0 | 0 | 40 |
| Hastings | Normans | 35.2 -> 33.9 | 13/20 -> 13/30 | 17.3 -> 13.5% | 16 | 0 | 5 | 21 | 47 |

The shove no longer dissolves order. Where the cohesion still collapses (Cannae Romans, the Macedonians, the
Pompeians), the remaining cause is fugitives standing inside formed friends.

## 5. Gate

**A/B, full suite, battle fidelity.** First run locally on 86a506b at 4 seeds: +3.4. Then on the pod, with the
switch at 1 against 0, staged by podab.sh:

| Base | 4 seeds | 8 | 16 | 24 |
|---|---|---|---|---|
| 86a506b | +3.2 | +4.5 | -0.9 | **-1.4** (threshold ±16) |
| d706f8d (rebased: driven_k, the Thermopylae, Cowpens, Pharsalus, Waterloo and Cynoscephalae data) | | +10.5 | +4.2 | **+5.3** (threshold ±16) |

Both runs are neutral, so the switch is not WORSE. Per battle at 24 seeds on d706f8d:

| Battle | Base | push_order_k | Delta |
|---|---|---|---|
| Agincourt | 86.1 | 87.3 | +1.3 |
| Austerlitz | 71.3 | 70.8 | -0.5 |
| Cannae | 75.4 | 74.6 | -0.8 |
| Cowpens | 72.1 | 72.2 | +0.0 |
| Cynoscephalae | 78.7 | 80.5 | +1.9 |
| Gaugamela | 82.0 | 82.1 | +0.1 |
| Hastings | 64.1 | 65.0 | +0.9 |
| Hydaspes | 74.6 | 75.0 | +0.5 |
| Leuctra | 67.2 | 64.9 | -2.3 |
| Marathon | 81.2 | 81.1 | -0.0 |
| Pharsalus | 71.0 | 77.3 | **+6.3** |
| Pydna | 86.2 | 84.1 | -2.1 |
| Thermopylae | 78.0 | 79.8 | +1.8 |
| Waterloo | 76.0 | 76.4 | +0.4 |
| Zama | 78.9 | 76.9 | -2.1 |

**Physical invariants.** `battlesim inv`, 15 battles x seeds 1-4, on d706f8d plus this patch (run on the pod):
**0** in every count, for both the base and the switch. On 86a506b, locally: 0 for the switch.

**Realism audit.** 15 battles x seeds 1-4, snapshots every 300 s, mean per run, on d706f8d (pod):

| Metric | Base | push_order_k |
|---|---|---|
| drift_idle | 0.00 | 0.00 |
| overlap, enemy_in, teleport, rout_thru, melee_far | 0 | 0 |
| face3 | 3.20 | 3.46 |
| face3 rate | 14.7% | 15.5% |
| holes | 1.41 | 1.33 |
| blob | 2.93 | 3.05 |
| drift (informational) | 0.18 | 0.21 |

The judged metric, drift_idle, is unchanged. face3 rises slightly with more formed bodies near the enemy for longer
(face3_n 21.8 -> 22.3), as with breach_once_k. That belongs to the facing owner.

**Adopted:** default `push_order_k` = 1.

### Melee before rout, loss at rout and army breaks, before and after

These are on d706f8d, seeds 1-4. For each battle and side, the value is the median over seeds of the per-run
median of routs after melee. Loss at rout is for routs before that side's army broke.

| Battle | Side | melee min p50 before | after | loss at rout (pre-break) before | after |
|---|---|---|---|---|---|
| agincourt | en | 8.1 | 22.6 | 34.3% | 38.7% |
| agincourt | fr | 23.0 | 26.4 | 33.9% | 35.5% |
| austerlitz | al | 31.0 | 51.6 | 17.5% | 19.1% |
| austerlitz | fr | 42.2 | 45.7 | 14.9% | 28.8% |
| cannae | car | 27.8 | 30.2 | 14.6% | 14.7% |
| cannae | rom | 25.0 | 23.6 | 9.8% | 10.4% |
| cowpens | br | 13.2 | 14.3 | 28.4% | 29.9% |
| cowpens | us | 18.7 | 14.9 | 24.7% | 24.5% |
| cynoscephalae | mac | 15.4 | 16.1 | 6.5% | 8.1% |
| cynoscephalae | rom | 21.0 | 27.8 | 13.3% | 15.0% |
| gaugamela | mac | 0.5 | 6.3 | 29.2% | 25.8% |
| gaugamela | per | 8.4 | 4.8 | 19.9% | 26.1% |
| hastings | en | 28.2 | 37.0 | 14.4% | 12.9% |
| hastings | nm | 35.8 | 25.2 | 18.1% | 18.2% |
| hydaspes | ind | 4.5 | 4.0 | 20.7% | 20.4% |
| hydaspes | mac | 18.4 | (no routs after melee) | 27.8% | - |
| leuctra | boeotian | 36.2 | 28.9 | 17.7% | 16.9% |
| leuctra | spartan | 25.3 | 0.3 | 3.6% | 0.6% |
| marathon | greek | 47.1 | (no routs after melee) | 2.0% | - |
| marathon | persian | 45.4 | 44.6 | 7.8% | 7.2% |
| pharsalus | cae | 27.8 | 16.0 | 22.1% | 22.9% |
| pharsalus | pom | 36.5 | 38.2 | 9.7% | 7.0% |
| pydna | mac | 38.2 | 46.9 | 12.4% | 11.7% |
| pydna | rom | 27.9 | 21.0 | 21.0% | 22.0% |
| thermopylae | greek | 27.0 | 71.0 | 12.9% | 17.1% |
| thermopylae | persian | 16.8 | 16.2 | 12.0% | 19.6% |
| waterloo | al | 11.7 | 8.9 | 40.4% | 43.7% |
| waterloo | fr | 17.4 | 18.7 | 41.5% | 38.1% |
| zama | car | 15.1 | 18.4 | 10.6% | 11.8% |
| zama | rom | 40.0 | 48.5 | 14.8% | 19.9% |

| Battle | Army | break before | after |
|---|---|---|---|
| agincourt | French (d'Albret) | 11:45 | 11:53 |
| austerlitz | Russo-Austrian Allies (Kutuzov) | 13:50 | 15:38 |
| cannae | Romans and allies | 08:40 | 08:58 |
| cowpens | Americans (Morgan) | 07:54 | not broken |
| cowpens | British (Tarleton) | 07:42 | 07:45 |
| cynoscephalae | Macedonians (Philip V) | 10:20 | 10:32 |
| cynoscephalae | Romans and allies (Flamininus) | 10:18 | 10:37 |
| gaugamela | Persian Empire (Darius III) | 08:29 | 08:37 |
| hastings | English (Harold) | 12:28 | 12:51 |
| hastings | Normans & allies (William) | 13:01 | 12:25 |
| hydaspes | Indians (Porus) | 09:30 | 09:31 |
| leuctra | Lacedaemonians and allies (Cleombrotus) | 15:29 | 14:32 |
| leuctra | Thebans and Boeotians (Epaminondas) | 14:42 | 14:58 |
| marathon | Persians (Datis & Artaphernes) | 08:44 | 08:44 |
| pharsalus | Caesarians (Caesar) | 09:21 | 08:47 |
| pharsalus | Pompeians (Pompey) | 08:35 | 08:18 |
| pydna | Macedonians (Perseus) | 16:28 | 16:58 |
| waterloo | Allies (Wellington & Blucher) | 20:32 | not broken |
| waterloo | French (Napoleon) | 20:32 | 20:26 |
| zama | Carthaginians (Hannibal) | 09:05 | 10:03 |

Notes:
- **The early Cannae break** moves from 08:40 to 08:58 (history 08:30-13:00). The Roman loss at rout is unchanged
  at about 10%, because their order now goes to fugitives standing inside them (section 4).
- **Pharsalus** (+6.3): the Caesarian cohorts no longer lose their order in the shove. They now rout on loss,
  having lost 82% of their order to casualties. The Pompeian army breaks at 08:18 against 08:35.
- **Zama**: the Carthaginian break moves 09:05 -> 10:03, and the Roman loss at rout 14.8 -> 19.9%.
- **Austerlitz**: the Allied break moves 13:50 -> 15:38.
- **Cowpens and Waterloo**: the Americans and the Allies no longer break in seeds 1-4.
- **Leuctra**: the Spartan pre-break routs are now few, and the Lacedaemonian army breaks at 14:32 against 15:29.

## Masked mechanisms (where the score drops)

- **Pydna (-2.1 at 24 seeds; -8.0 locally at 4).** The phalanx's advance is triggered by `engaged rom_guard` after
  15:20. The Thracians on the river now hold against the Marrucini/Paeligni instead of losing their order, so
  rom_guard is first in melee later. Seed 1: the phalanx order comes at 15:56 instead of 15:38, and
  `pd1550_mac_*` (the phalanx at the Roman line at 15:50) fails. The trigger hangs the main battle's timing on a
  skirmish outcome (triggers owner).
- **Leuctra (-2.3), Zama (-2.1).** Within noise. At Leuctra the Spartan army breaks earlier. At Zama the
  Carthaginian lines hold about an hour longer.

## Still open

- **Router passage (movement owner).** movement.rs `separate`: a formed body overlapped by a fugitive body loses
  0.15 × 2 = 0.3 of cohesion per minute for each router, every tick, for as long as it overlaps. A router stuck
  inside a maniple, the passage-of-lines problem the movement agent is working on, takes its whole order. There is
  no source for the rate. Its unit is per router-tick, where the disorder of a passage belongs to the men passing:
  the share of the body's files crossed, about router men / body men, once per passage. It also sums over
  overlapping routers without sharing. After `push_order_k` it is 29-68% of the order lost before routs.
  Suggested form, for movement.rs: cohesion loss = min(1, crossing men / body men) × the passage's share of the
  front, taken as the router moves through (per metre crossed / body depth), not per tick of overlap.
- **The breach's −0.2 cohesion** is repeated each time the 60 s state lapses while the condition holds. It is
  harmless once cohesion is at 0, but it has no source.
- **Casualty disorder, 1.2 × the share lost**, has no primary source (morale_cohesion.md's c1 is itself marked
  UNVERIFIED and would be about 4 times larger).
- **Pressure depends on cohesion twice** (fighting_order and files_intact; `press_once_k` adopted). With the push
  term gone the loop is broken at the cohesion end.
