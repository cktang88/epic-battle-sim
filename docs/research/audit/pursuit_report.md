# Pursuit, the losers' dead and the winners' early breaks (round 2, tag `pu_`)

Base: main 1f21228 (army_rule, reserve_cmd_k, army_commit_k on). All casualty figures are **killed only**.

| switch | item | default | A/B (4 seeds, pod, real-battle sum) | audit / invariants | adopted |
|---|---|---|---|---|---|
| `offmap_pool_k` | 1, off-map pursuit of the stream | **1** | **+10.1** UNCLEAR (threshold 40) | level (edge 0.15 -> 0.18, idle_off 0.45 -> 0.42, rest identical); invariants equal | **yes** |
| `flee_round_k` | 4, fugitives frozen in place | **1** | -9.4 UNCLEAR | better: edge 0.15 -> 0.07, xcross 0.08 -> 0.05, face_pct 23.3 -> 22.7, holes 1.09 -> 1.06; overlap level. Invariants: Waterloo s2 friend_ovl 4 -> 20 (square forming and rally, not flight); seeds 3-6 base 130 vs 10, so noise | **yes** |
| `relief_pass_k` | 2, relief never completes | 0 | -2.2 UNCLEAR | **worse**: overlap 0.31 -> 0.34, xcross 0.08 -> 0.10 (all at Pydna: passages through a body standing in the same file) | **no** |

Both adopted switches together: see "Combined" at the end.

## 1. Off-map pursuit (`offmap_pool_k`)

### Root cause
`flee_off_pursuit` (movement.rs) settles the pursuit of a body that leaves the map at the moment it leaves. Only
the bodies locked on that body follow it (`e.charge == r`). Each pursuer kills from that one body and is then
gone for its time off the map. Every body of the stream that leaves after it has nobody behind it, so it is
booked as `dispersed`. `offmap_pursuit_k` (bug hunt) only adds more pursuers per exit, each again against one
body: Cannae seed 1 got 33 pursuits and still about 30,000 Romans dispersed.

### Mechanism
Fugitives who leave the map join their side's **off-map stream** (`World::off_pool`: body, side, men, sustained
pace). A body that follows fugitives off the map, by the existing rules (`flee_off_pursuit`; its time off is its
pursuit limit, or dark for the pursuit of a beaten army), becomes a **pursuer of that stream**
(`World::off_pur`: its rate, its pace, from, until). It no longer kills only the body it followed.

Each tick, `offmap_pursuit` lets every active pursuer cut down fugitives at its own rate:
- **Rate.** The engine's existing pursuit rate (`pursuit_cas` against the body it followed). The matchup
  formula is unchanged and no new constant is added.
- **Who it hits.** The kills are spread over the stream's bodies by their numbers. So the bodies that went before
  and those that come after are hit alike.
- **Catch.** Each fugitive body is caught at `1 - v_fugitive / v_pursuer`, at the sustained paces of
  `sustained_paces` (foot a walk; horse the trot it can hold, 1.6 walks). Each pace is divided by the ground's
  movement cost for that kind of troops where the stream left the map (`offmap_pace`). Horse chasing foot
  catches about half. Foot chasing foot at the same walk catches none.
- **When it ends.** At the pursuer's time: its limit, or **dark** (`env.dark_in`) for the pursuit of a beaten
  army. It also ends when the stream is gone. `finish()` runs the remaining pursuit on after the battle on the
  map is over, so a stream that leaves at 10:00 is ridden down until dark, not only until the run ends.

**Accounting per command.** Losses are booked to each fugitive body, and so to its command and side: killed,
wounded and captured in the `Cause::Pursuit` shares of `combat::casualties`, taken off `dispersed`.

**Sources.**
- Krentz, GRBS 26 (1985) p. 18-20 [V]: losers 10-20% (about 14%), winners 3-10%. Losses were low where the
  pursuit was prevented.
- Polybius 3.116.5: the Numidians ride down the fugitives.
- Caesar BC 3.95-98: the pursuit to the camp and the hills.
- Arrian 3.15: Alexander's pursuit to the Lycus until dark.
- Thucydides 4.96.8: night ends the killing, "the multitude of them that fled was the easier saved".

No source gives a kill rate per minute (rout_pursuit.md §3). So the rate is the engine's matchup pursuit rate,
not a number fitted to battle totals.

### Effect (killed only, median of seeds 1-4, local)
W = historical winner's dead, L = loser's dead, disp = loser's men dispersed off the map.

| battle | source W / L | defaults W / L (disp) | offmap_pool_k W / L (disp) |
|---|---|---|---|
| Cannae | 5,700-8,000 / 38,500-54,500 | 844 / 14,112 (43,354) | 844 / **27,146** (10,630) |
| Zama | 709-2,837 / 15,000-24,300 | 456 / 2,304 (35,292) | 456 / **15,046** (2,653) |
| Pydna | 80-100 / 20,000-27,000 | 1,439 / 6,830 (20,400) | 1,439 / **10,648** (10,720) |
| Gaugamela | | 1,278 / 12,928 (31,574) | 1,278 / **19,756** (13,686) |
| Pharsalus | 200-1,200 / 6,000-15,000 | 1,231 / 3,106 (52,118) | 1,231 / **4,849** (48,290) |
| Cynoscephalae | 525-875 / 6,500-9,300 | Roman 5,264 / Mac. 1,440 | Roman 9,165 / Mac. 1,438 (Macedonians win 4/4: item 3) |

- **Zama** is now inside its band.
- **Cannae and Pydna** roughly double, and Gaugamela rises by half.
- **Cannae** keeps 10,600 dispersed, against Polybius' 3,000 infantry escaping to the towns and Livy's ~14,500.
- **Pharsalus** is barely touched. Few of Caesar's bodies follow the Pompeians off the map, and the 24,000 who
  surrendered on the hill next day (BC 3.97-98) are a surrender, not a pursuit. It is not modelled here.
- **Cynoscephalae** gets worse because the wrong side wins (item 3), and the pool rides the Romans down.

Pod 4 seeds: **+10.1**. Zama +5.8, Pydna +2.1, Hydaspes +1.5, Cannae +1.2, Agincourt -0.7, Thermopylae -0.7.

## 2. Pharsalus: why relief and rotation do not refresh the front

Traced on seed 1 at the defaults. `BSIM_DEBUG_RELIEF`, `BSIM_DEBUG_MOR`.
- **Contact at 07:07.** The first Caesarian cohort routs at 07:23 (16 min). In each seed, 75-92 first-line
  bodies of the two sides rout.
- **Morale of `Centre 1st line 15`.** It falls from 0.87 to 0.28 in 17 minutes, with 24 of 275 men lost (9%).
- **Drain per minute (x sens 0.74).** Loss 0.014-0.031 and push 0.007-0.015, with shock spikes of 0.06-0.15 at
  bouts. Recovery is about 0.007.

**Does relief happen? No, for three reasons.**
- **(a) The default pool is the body's own command (`relief_line_k` 0).** Caesar's lines are separate commands,
  so the doctrine relief never finds a reliever ("no reliever behind" every 30 s).
- **(b) The commander's relief (line_room_k 2) is blocked by the reliever itself.** This is a bug. The ordered
  relief requires R to stand directly behind F and be held up against it. But in the passage test, F's way back
  counts every friend between F and R's line, R included, while R's way forward already excludes F. So
  `blocked` is 0.6-1.0, and the passage needs a re-forming of files of 74-119 s, more than the 90 s lull. It
  almost never fits. Seed 1: 2 reliefs all day.
- **(c) Geometry.** Even with `relief_line_k` 2, the second line has 3 cohorts per legion behind 4 (4-3-3). The
  bring-up places R straight behind F, not into the interval beside it, so (b) applies again.

**Is there morale recovery in a lull? No, by design.**
- `contact_rec_k` 3 counts a lull as "at close" (lull_left > 0, or an enemy within 2 x bout_step_m). Recovery
  then offsets only the fear terms, never the blow terms (loss, push). The design note cites Sabin JRS 90 (2000)
  p. 15: lines broke from "the sheer accumulation of casualties and fatigue". The loss term is a 5-min average of
  the loss rate, so its time integral equals 3 x the fraction lost: the lull spreads the drain out, it does not
  add to it.
- **Rotation by ranks.** For morale it does not exist. `band_relief_s` 0 moves fatigue only, and `band_fear_k` 1
  gives no front/rear split of the blow terms. So rotation could not refresh the front's morale even if it ran.
  Sabin's and Goldsworthy's "replace wounded front-rankers" (Appian BC 3.68) is in the lull only as fatigue
  (melee_burst_k).

**Fix tried: `relief_pass_k`.** R is not an obstacle in F's way back (Livy 8.8.9-10; Polybius 18.30.6-8, the
legionary's 3 ft of room on each side).
- Reliefs at Pharsalus go from 0-5 per run to 10-21, and to 36-49 with `relief_line_k` 2.
- The first-line routs do not move: first rout 07:15-07:16 in every arm. The reliever comes only after the 07:25
  scripted "second line goes in", and one cohort in four has none.
- Pod: -2.2. The realism audit is worse at Pydna (overlap 0.21 -> 0.67): the bodies interpenetrate in one file.
- **Not adopted.**

**What remains.**
- **The relief geometry.** The relieving line should come up into the interval beside F (Sabin p. 15-16: "up
  smoothly into the intervals"), not into F's file. That needs a lateral bring-up and a waypoint.
- **The stand-up rate.** At the defaults the first line still breaks in 16 minutes. Under JB + `safety_k` it holds
  until the fourth and third lines act (casualty_report.md §2). So the root of the early break at the defaults is
  the continuous-contact loss and push rate, which `safety_k` addresses, not relief.

## 3. Cynoscephalae

The Romans lose 4 of 4 seeds on the new main, also with army_rule 0 and with army_news 1. Their army breaks at
09:46-10:25 at 48% lost or fleeing.

Causal chain (seed 2):
- **The left collapses from 08:44.** The Athamanians and Aetolian foot are broken before contact by the
  Thessalian horse, eleven times between 08:41 and 09:45. Legio II and the left ala go between 08:58 and 09:38
  under the doubled peltasts and the phalanx.
  - `Legio II triarii 7` (60 men) loses no men. Its cohesion goes 1.00 -> 0.38 in two minutes of push (pressure
    23 against 107), it is breached and routs.
  - The Roman morale drain at rout is 49% the standing army drain (m_army_drain x demoralization), 16% push and
    shock, 3% losses.
- **The right does not win in time.** It gets its order at 09:10 and first touches Nicanor's column at 09:21
  (left_contact passes).
  - But the column holds the elephants for 25 minutes with no loss of morale. The column head's pressure is 105
    against the elephants' 6.
  - `engaged_men` counts 8 beasts in a 240 m line as 0.5 beast across the 16 m column head, at a mass of 6 men
    per crewman. No foot fear of elephants exists (horse_fear is horse only).
  - Polybius 18.25.7 and Livy 33.9.3-5: the elephants' charge alone broke the left, still in march order.
- **No fix landed.** The two causes are the elephant push and terror against foot out of battle order, and the
  standing army drain. The second is the existing `army_news`, which alone does not change the winner. The first
  needs an elephant-against-column mechanism. Both are outside pursuit, so they are recorded here for their
  owners.

## 4. Fugitives frozen in place (`flee_round_k`)

**Root cause.** A fugitive body held up by a formed body looks for a way round it at ±0.7, ±1.4 and ±2.1 rad,
trying the left side first every tick.
- Hastings s4: `Breton infantry 4` is broken and boxed in by its own knights, which stand stuck "Charging" (the
  movement stall, not mine).
- One tick it steps 101° one way, the next it steps 99° the other way (BSIM_DEBUG_MV). It stood "fleeing" for 49
  min at (830, 688) with the enemy 176 m off.
- The same stuck fugitive later rallies on its friends' ground, which is the tactics report's "rallied where it
  stood, on top of its neighbours".

**Fix.** A crowd going round an obstacle keeps to the side it took (last tick's heading off the direct line),
trying the other side only when its own side is shut. Men stream along an obstacle to its end.

**Result.** Hastings s4: the 49-min freeze becomes 4 min.
- The remaining "stuck" fugitives in that run are in hand contact (pinned, which is correct).
- Audit `edge` (fugitives standing at the map edge) halves, 0.15 -> 0.07.

## Gate: the JB bundle + `safety_k` on the new main (pod, 4 seeds, against the defaults `pu_b4`)

| arm | real-battle sum | largest moves |
|---|---|---|
| JB final + safety_k | **-36.6** (UNCLEAR, threshold 40) | Zama -9.0, Leuctra -8.3, Pharsalus -8.2, Hastings -5.1, Austerlitz -4.4, Cannae +4.1 |
| JB final + safety_k + offmap_pool_k + flee_round_k + relief_pass_k | **-40.6** (WORSE edge) | Zama -10.4, Leuctra -8.2, Hastings -6.8, Pharsalus -6.0, Thermopylae -5.7, Cannae +3.5 |

**My fixes do not close the bundle's gap.** The difference between the two arms is -4.0, which is noise. The gap
sits where the casualty and JB reports left it: Zama, Leuctra, Pharsalus (objective and fourth-line timing) and
Hastings.

## Combined
`pu_set4`, flee_round_k + offmap_pool_k against pu_b4, 4 seeds: **-2.4**, UNCLEAR.
- Pydna +3.3, Waterloo +1.3, Thermopylae -2.7, Pharsalus -2.0, Agincourt -1.6.
- Tests +3.5.
- Adopted together, as the defaults now are.

## Next
1. **Relief.** Bring the relieving line up into the interval beside F (a lateral bring-up and a waypoint), then
   retest `relief_pass_k` with `relief_line_k` 2.
2. **Cynoscephalae.**
   - Elephants against foot in march order: per-beast mass and contact geometry, and the foot's terror of the
     beasts (Polybius 18.25.7; Livy 33.9).
   - Adopt `army_news` with the JB bundle.
3. **Pharsalus surrender** of the beaten army on the hill (BC 3.97-98): a surrender of the off-map and cornered
   stream, not pursuit.
