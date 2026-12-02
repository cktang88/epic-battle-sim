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

## 6. Fugitives inside formed friends (`router_pass_k`) and the breach's order (`breach_coh_k`)

### Router passage

**Root cause.** movement.rs `separate`: a formed body overlapped by a fugitive body lost 0.15 × 2 = 0.3 of cohesion
per minute for each router, on every tick of the overlap, summed over routers (rates_audit P15: unsourced). A
fugitive body standing inside a maniple, while it waits for its way out, took the maniple's whole order in about
3 minutes. After `push_order_k` this was 29-68% of the order lost before routs at Cannae, Cynoscephalae, Pharsalus
and Hastings.

**Sources.**
- Polybius 15.13.9-10 [V]: at Zama Hannibal "did not allow the survivors in their flight to mix with his own men",
  ordering "the foremost ranks to level their spears against them". Fugitives among the files are disorder, and a
  commander keeps them out.
- Xenophon, Hell. 6.4.13 [V]: at Leuctra the beaten Spartan horse "fell foul of their own hoplites".
- Froissart (Berners) on Crécy [V]: the French men-at-arms rode among the fleeing Genoese, and "the press was so
  thick that one overthrew another".
- Livy 8.8.9-12 [V] (line_relief.md): the hastati fall back into the intervals of the principes, and the line
  then fights. A passage through the intervals is not disorder.
- formed_movement_terrain.md 5.2 [L]: routers through a formed block disorder the adjacent files, with 1-2 minutes
  to recover.

**Formula** (`router_pass_k` = 1, movement.rs `separate`, 7 lines). While fugitives stand inside a formed friend,
the files they are among are out of order. The body's cohesion is held at or below 1 - share, where:

  share = min(1, w_router / w_body) × min(1, penetration / d_body) × min(1, men_router / (men_body × lane share))

These terms are the lane of files the fugitives cover, how far in they are, and how many of the men in that lane
they displace. A full straight passage of fugitives as numerous as the lane costs the lane's share once, and the
files re-dress afterwards (the existing quiet regeneration). A fugitive standing still costs nothing more however
long it stays. A passage through the intervals (no overlap) costs nothing. This is a state, not a rate: there is
no per-tick constant.

**Variant rejected.** I first tried a per-tick sweep that charged by the ground the fugitives crossed (swept area
/ body area × crowd). It was **WORSE**: -57.4 at 4 seeds (Pharsalus -25.1, Cynoscephalae -9.1, Cowpens -7.6). It
lets a fugitive body stand among the files at no cost, which the sources above say is exactly the disorder. At
Pharsalus, seed 1, the Pompeian army then never broke and Pompey won.

### The breach's cohesion

**Root cause.** `open_breach` took -0.2 of cohesion, unsourced, each time the 60 s breach state was opened again.
The breach test itself requires the order to be gone already (cohesion < 0.35 and the line driven in, or through
a pike front an opening of 1 - files_intact wide enough for a man), so a flat -0.2 counts that disorder a second
time.

**Formula** (`breach_coh_k` = 1, combat.rs `open_breach`). The files the enemy came through are lost once per
breach, with the same latch as `breach_once_k` (re-armed when the files close to 0.35 or more). The loss is the
share of the body's lateral cells that the breaching contact covered. An entry through a pike front's gaps takes
nothing more, because the gaps are the disorder already counted.

### The casualty term (1.2 × the share lost)

**Not changed.** I found no primary source for a rate of disorder per man fallen. Du Picq's relay ("If he fell
... he was replaced by the man of the second rank", dupicq_battle_studies.md [V]) says close order refills its
front from the rear ranks, which argues for a small term while there are ranks behind. The
morale_cohesion.md value (c1, about 5 × the share lost) is itself marked UNVERIFIED. The term is left as it is
and recorded as unsourced.

### Gate (pod, 15 battles)

| Variant (against main with push_order_k) | 4 seeds | 8 | 16 | 24 (threshold ±16) |
|---|---|---|---|---|
| router_pass_k, per-tick sweep (rejected) | **-57.4 WORSE** | | | |
| router_pass_k = 1 (state) | -11.6 | -15.2 | | **-9.0** |
| breach_coh_k = 1 | +0.5 | +3.9 | -1.8 | **-2.0** |
| both (adopted) | -18.4 | -20.3 | -17.7 | **-11.3** |

All three are neutral; none is WORSE. Per battle for both switches at 24 seeds: Cannae +1.2, Austerlitz +1.2, Zama
+0.7, Pharsalus -5.1, Cynoscephalae -3.0, Hydaspes -1.7, all others within ±1.0.

After rebasing onto 7a78a84 (screen_pass_k, nerve_once_k, nobay_k, no_pursue_k, dry_et_k), both switches against
both off: +2.3 at 4 seeds, -1.6 at 8 seeds (neutral); `inv` 0 on 15 × 1-4.

**Invariants.** `battlesim inv`, 15 battles × seeds 1-4, on the pod, for base and both switches: **0** in every
count.

**Realism audit.** 15 × 4, snapshots every 300 s, mean per run:

| Metric | Base | Both switches |
|---|---|---|
| drift_idle | 0.00 | 0.00 |
| overlap, enemy_in, teleport, rout_thru, melee_far | 0 | 0 |
| face3 rate | 16.8% | 16.5% |
| holes | 1.36 | 1.40 |
| blob | 3.10 | 3.06 |

The audit is no worse. **Adopted:** `router_pass_k` = 1 and `breach_coh_k` = 1.

### Melee before rout, loss at rout and army breaks, before and after both switches (seeds 1-4)

The base is main with `push_order_k`.

| Battle | Side | melee min p50 before | after | loss at rout (pre-break) before | after |
|---|---|---|---|---|---|
| agincourt | en | 22.6 | 13.1 | 38.7% | 42.0% |
| agincourt | fr | 26.4 | 25.1 | 35.5% | 37.0% |
| austerlitz | al | 51.6 | 39.3 | 19.1% | 15.4% |
| austerlitz | fr | 45.7 | 31.9 | 28.8% | 30.0% |
| cannae | car | 30.2 | 24.0 | 14.7% | 14.4% |
| cannae | rom | 23.6 | 25.6 | 10.4% | 21.1% |
| cowpens | br | 14.3 | 14.0 | 29.9% | 33.0% |
| cowpens | us | 14.9 | 15.4 | 24.5% | 22.4% |
| cynoscephalae | mac | 16.1 | 14.4 | 8.1% | 8.1% |
| cynoscephalae | rom | 27.8 | 19.9 | 15.0% | 13.4% |
| gaugamela | mac | 6.3 | 0.5 | 25.8% | 36.4% |
| gaugamela | per | 4.8 | 10.3 | 26.1% | 23.9% |
| hastings | en | 37.0 | 22.8 | 12.9% | 12.3% |
| hastings | nm | 25.2 | 26.0 | 18.2% | 17.8% |
| hydaspes | ind | 4.0 | 5.3 | 20.4% | 20.6% |
| hydaspes | mac | (none) | 25.6 | - | 31.6% |
| leuctra | boeotian | 28.9 | 40.6 | 16.9% | 20.8% |
| leuctra | spartan | 0.3 | 49.9 | 0.6% | 7.8% |
| marathon | persian | 44.6 | 40.8 | 7.2% | 7.7% |
| pharsalus | cae | 20.8 | 20.7 | 24.0% | 23.9% |
| pharsalus | pom | 31.1 | 48.2 | 7.4% | 8.7% |
| pydna | mac | 46.9 | 39.8 | 11.7% | 11.1% |
| pydna | rom | 21.0 | 12.4 | 22.0% | 22.0% |
| thermopylae | greek | 71.0 | 57.2 | 17.1% | 13.6% |
| thermopylae | persian | 16.2 | 14.4 | 19.6% | 16.7% |
| waterloo | al | 7.6 | 7.7 | 43.7% | 43.5% |
| waterloo | fr | 13.3 | 11.6 | 40.5% | 40.0% |
| zama | car | 18.4 | 16.4 | 11.8% | 12.9% |
| zama | rom | 48.5 | 54.8 | 19.9% | 16.8% |

| Battle | Army | break before | after |
|---|---|---|---|
| agincourt | French (d'Albret) | 11:53 | 11:47 |
| austerlitz | Russo-Austrian Allies (Kutuzov) | 15:38 | 14:33 |
| cannae | Romans and allies | 08:58 | 08:49 |
| cowpens | Americans (Morgan) | not broken | 07:47 |
| cowpens | British (Tarleton) | 07:45 | 07:42 |
| cynoscephalae | Macedonians (Philip V) | 10:32 | 10:07 |
| cynoscephalae | Romans and allies (Flamininus) | 10:37 | 10:02 |
| gaugamela | Persian Empire (Darius III) | 08:37 | 08:31 |
| hastings | English (Harold) | 12:51 | 12:02 |
| hastings | Normans & allies (William) | 12:25 | 12:51 |
| hydaspes | Indians (Porus) | 09:31 | 09:40 |
| leuctra | Lacedaemonians and allies (Cleombrotus) | 14:32 | 15:24 |
| leuctra | Thebans and Boeotians (Epaminondas) | 14:58 | 15:27 |
| marathon | Persians (Datis & Artaphernes) | 08:44 | 08:47 |
| pharsalus | Pompeians (Pompey) | 08:24 | 09:17 |
| pydna | Macedonians (Perseus) | 16:58 | 16:52 |
| waterloo | French (Napoleon) | 20:24 | 20:20 |
| zama | Carthaginians (Hannibal) | 10:03 | 09:37 |

- **Cannae**: the Romans now rout at 21.1% loss before the army break, against 10.4%. The army breaks at 08:49
  against 08:58 (history 08:30-13:00). Of the Roman cohesion lost in seed 1, casualties are now 42% and
  fugitives 43% (before: 22% and 67%).
- **Pharsalus** (-5.1): the Pompeian army breaks at 09:17 against 08:24. Fugitives no longer take the Pompeian
  foot's order wholesale. The masked mechanism is the envelopment of Pompey's left by the fourth line and the
  horse after the cavalry's flight (Caesar BC 3.93-94): Pompey's horse fled "to the highest hills" and did not
  pass through the legions.
- **Cynoscephalae** (-3.0): both army breaks come about 25-35 minutes earlier (Macedonians 10:07, Romans 10:02).
- **Leuctra**: the Spartans now fight 50 min before routing (was 0.3) and break at 15:24 (was 14:32).
- **Hastings**: the English break at 12:02 against 12:51.

## 7. Cowpens: a rear threat that was the enemy's line ahead (`line_threat_k`)

**Trace** (seed 1, British Legion infantry 2, 65 men, 30 m front). The company charges Militia bn 2 (245 men, Hold)
and pushes it back. The militia line gives ground diagonally and wheels (facing -165 -> 100 deg), so the company,
in melee with it, wheels from -5 to -92 deg and is drawn 160 m west of its slot. From t = 1188 s the Maryland and
Delaware Continentals, 110-150 m ahead of the British advance (y 850 against 958), lie behind its new facing. They
are counted as a **rear** threat at weight 1.0 (97-100 men against the 65-man company). flank_harm then triples
its loss harm: a drain of 0.13-0.15/min on top of 0.07/min from losses, against near zero before. It routs at
07:07 at about 20% loss. This was not fire shock.

**Fix** (`line_threat_k` = 1: tactics.rs perceive, 3 lines; morale.rs, 5 lines):

- (a) **What counts as the rear.** An enemy behind the body's facing, but on the far side of the body from its
  side's line of retreat, is the enemy line the army was sent against. It counts as a flank threat (x2 harm),
  not a rear one (x3). The dread of the rear is of being cut off: du Picq, "isolate; cut off, flank, turn"
  (Battle Studies, lines 3867-3868), and the Pompeian wing that "heard behind them the shouts of attack"
  (2659-2660). A company that has wheeled to follow its foe still has its own army behind it.
- (b) **Weigh lines against lines.** A flank threat's men are weighed against the men of the line it falls on:
  the body plus friends in order within a front's width of it, from the existing friend survey. They are no
  longer weighed against one company. Tarleton's companies advanced on Howard's line as a line (Tarleton 1787
  pp. 215-217 [V]). This extends the existing proportional weight (Leuctra, 400 men wheeling onto a 3,700-man
  column) to the line.

**Re-facing to the line of advance** (the coordinator's item a) is not part of this change. This company did not
turn to meet a flank threat: it followed its melee foe as the militia's line gave ground and wheeled. A body that
does turn to a flank threat already returns: the per-body turned cells follow the current threat, and the
command's change of front returns home when the threat has gone (`cof_k`, Asclepiodotus xii.8). What remains is a
melee or charge target drawing a body off its ordered axis. That needs a rule for when an attacker stops following
a foe that is giving ground obliquely. It is recorded in Still open.

**Gate.**
- Pod, 15 battles, `line_threat_k` 1 against 0, on 812494b: +0.9 at 4 seeds, -1.7 at 8, +0.9 at 16, **-1.4 at 24**
  (threshold ±16). Neutral.
- Per battle at 24 seeds: Cowpens +2.3, Gaugamela +1.1, Cynoscephalae -1.5, Hydaspes -1.3, the rest within ±0.8.
- Cowpens at 8 seeds, locally: `howard_contact` (the Continental line comes to bayonet point) passes in 12.5% of
  runs before and 62.5% after. `howard_holds` passes in 87.5% before and 100% after. Winners go from us 7 / br 1 to
  us 8. In seeds 1-4 the Americans now never break.
- After rebasing onto 9abcf47 (helpless_k, plate_blow_k, halt_feed_k): -9.7 at 4 seeds (neutral, threshold 40).
- `inv`, 15 x 1-4: **0**, base and variant (pod).
- Realism audit, 15 x 4: drift_idle 0.00 -> 0.00, hard counts 0, holes 1.25 -> 1.32, blob 3.08 -> 2.98. face3 rate
  15.4% -> 16.2%, with face3_n 23.3 -> 24.0: more formed bodies stay in the field near the enemy, and some still
  face where their melee foe drew them (the re-facing item above).

**Adopted:** `line_threat_k` = 1.

**Casualty disorder (1.2 x share lost): still no source.** The drill books close the files toward the centre over
the fallen, which keeps order. I found no text that gives a rate. The term stays as recorded.

## 8. An attacker drawn off its axis by a foe giving ground (`axis_keep_k`, not adopted)

**Mechanism traced** (Cowpens, seed 1). With `nobay_k` the militia have no bayonets. They are held off as by a
hedge and step back facing the British (`pedem_k`) at an angle and wheeling. Between bouts the British company
charges the militia again, at its new position. Each re-charge turns the company toward it, from -5 deg to -92 deg
in about 3 minutes, so it ends facing away from Howard's line.

**Rule tried** (`axis_keep_k` = 1, tactics.rs `decide_attack`). A formed body of close-order foot drops its charge
and comes on along its ordered axis again when the foe it would charge:
- lies more than 45 deg off its axis, past the front and onto the flank, where the engine's own aspects divide; and
- is giving ground, drawing away faster than 0.2 m/s; and
- is neither charging it nor in contact with it.

Sources:
- A change of front is made by word of command for the whole unit (Asclepiodotus 10.1-4; Arrian, Tactica 21 [S]).
- A line marches on the guide and its point of direction (line_dressing.md).
- A phalanx that follows a foe giving ground "is broken up" (Polybius 18.32.3-4 [V]).

A first version without the giving-ground condition was -28.0 at 4 seeds (Austerlitz -12.6, Zama -15.6): it also
let lines decline foes that stood at an angle.

**Gate** (pod, with the giving-ground condition):

| Seeds | Real-battle delta (threshold) | Notes |
|---|---|---|
| 4 | -3.6 (±40) | Cowpens +4.7, Leuctra +4.6, Cynoscephalae -10.3, Zama -4.7 |
| 8 | -3.2 (±28) | |
| 16 | -0.5 (±20) | seeds 9-16 alone: Cowpens -4.0, Zama +1.6, Cynoscephalae +1.5 |

`inv` 0 on 15 battles × seeds 1-4.

**Realism audit.**
- face3 rate 17.9% -> 17.7% overall.
- Per battle: Cowpens 20% -> 25%, Hydaspes 37% -> 43%, Austerlitz 28% -> 32%, Hastings 26% -> 22%.
- Cowpens at 8 seeds: the Continental line comes to bayonet point at a median of 1218 s, against 1916 s, and
  passes `howard_contact` (07:15-08:05) in 25% of runs against 62.5%.

The British reach Howard too early. Their re-charges of the militia were standing in for the militia's volleys and
fire-and-retire, which delayed them. The company also now faces its axis while the militia it left stands on its
flank, and face3 counts that as facing away.

**Not adopted (default 0).** The fidelity A/B is neutral, but the audit metric this change was aimed at does not
improve, Cowpens' facing gets worse, and its contact time moves out of its sourced window. The 45 deg threshold is
a derivation, not a sourced figure. The root of the Cowpens case is on the militia's side. They should fire and
retire round the left by order (Morgan to Greene; `nobay_k` = 2), not stand and give ground step by step in
melee. `nobay_k` = 2 was not adopted because the militia faced about in contact and were caught from behind. That
behaviour is what should be fixed.

## 9. Cowpens re-check on current main, and fugitives making for the intervals (`fug_interval_k`)

### Re-check on c7feaf5

The current main includes `retire_face_k` = 1 and `nobay_k` = 2 (4e38d34).

- **Seed 1, British Legion infantry 2:** the company's facing stays at -5 to +26 deg. It swings to -88 deg once,
  for about a minute, at t = 1086 s, then turns back. It reaches Howard's line (crashes into Continentals 3 at
  07:15) at y 887, against 850 for Howard.
- **Cowpens, 8 seeds:**
  - Base: winners us 8, `howard_contact` 37.5% (median 1798 s).
  - With `axis_keep_k` = 1: winners us 7, br 1, and `howard_contact` comes too early (median 1294 s).
- **Conclusion:** the off-axis drift is gone with the militia's fire-and-retire, and `axis_keep_k` is not needed.
  It stays in the engine at 0.

### Fugitives make for the intervals

**Measured.** Cannae seed 1, pair-ticks of a fugitive body inside a formed friend:

| Who is moving | Pair-ticks |
|---|---|
| Both standing | 50,499 |
| Friend moving | 4,032 |
| Fugitives moving | 2,350 |
| Both moving | 4,071 |

Most of the standing cases are fugitives hemmed in by the enemy around them: their nearest enemy is 0-11 m away,
inside the Cannae envelopment (Polybius 3.116). That is the press, not a choice of route. The routing rule acts on
the moving cases.

**Rule** (`fug_interval_k` = 1; `World::interval_heading` in tactics.rs, 2 lines in movement.rs):
- A fugitive body looks one 30 s run ahead along its line of flight: 100 m at a fugitive's 3.3 m/s.
- If a formed close-order friend stands across that line, it heads for the interval beside that friend's nearer
  flank instead.
- It never turns back toward the enemy to do so.

Sources:
- Polybius 15.13.9-10 [V]: Hannibal "did not allow the survivors in their flight to mix with his own men", and
  they "were obliged to retreat towards the wings and the open ground beyond".
- Livy 8.8.9-12 [V]: the lines fall back through the intervals of the line behind.

**Gate.**

| Seeds | Real-battle delta | Threshold |
|---|---|---|
| 4 | -10.3 | ±40 |
| 8 | -8.0 | ±28 |
| 16 | -4.0 | ±20 |
| 24 | **-2.2** | ±16 |

All neutral. Per battle at 24 seeds: Cannae +1.4, Cynoscephalae +2.1, Leuctra +2.1, Pharsalus -1.8, Thermopylae
-1.8; the rest are within ±1.2.

`inv`: 0 on 15 battles × seeds 1-4, for both base and variant.

**Realism audit** (15 battles × 4 seeds):

| Metric | Base | With `fug_interval_k` |
|---|---|---|
| face3 | 18.7% | **17.8%** |
| holes | 1.27 | 1.24 |
| blob | 3.25 | 3.08 |
| edge | 0.09 | 0.07 |
| drift_idle | 0 | 0 |
| hard counts | 0 | 0 |

The audit is slightly better. In Cannae seed 1, the pair-ticks with the fugitives moving fall from 2,350 to 1,488.

**Adopted:** `fug_interval_k` = 1.

## Still open

- **Casualty disorder, 1.2 × the share lost**, has no primary source (6).
- **Pressure depends on cohesion twice** (fighting_order and files_intact; `press_once_k` adopted). With the push
  term gone the loop is broken at the cohesion end.
- **A melee or charge target drawing a body off its ordered axis** (Cowpens, sections 7-8): `axis_keep_k` is in the
  engine at 0, not adopted. The fix belongs on the militia's side: fire and retire by order (`nobay_k` = 2,
  without the face-about in contact).
- **Fugitives hemmed in among formed friends** (Cannae's envelopment): most fugitive-in-friend pair-ticks are
  bodies with the enemy within 0-11 m, which cannot reach an interval (section 9). That is the press (Polybius
  3.116), carried by `packed` and the router-passage state.
