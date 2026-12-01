# Cavalry decision: horse against horse, and horse at the halt against a foot charge

Round 2, tag `cv_`. Area: cavalry-against-cavalry and cavalry-against-foot decision mechanics (combat.rs
`resolve_charges` and `cav_decide`, tactics.rs skirmisher evasion). The pod was down, so every A/B is local
(`battlesim eval`, 15 battles, 4 runs per block, thresholds ±40 at 4 seeds and ±28 at 8). The final gate was run
on main efdb87d (after relief_line_k, falter_once_k and retreat_off_k were adopted). Audit: `realism_audit.py`, 300 s
snapshots, sums over the 15 battles of the per-battle seed mean. Invariants: `battlesim inv`, 15 battles x seeds 1-4.

## Summary

| Switch | Item | What it changes | Default |
|---|---|---|---|
| `cv_evade_k` | 1, Zama | a mounted skirmisher evades enemy horse only if it can outrun it | **1** |
| `cv_halt_k` | 2, Pharsalus | horse at the halt keeps 0.4 of its resistance to a foot charge; no hedge or pre-gunpowder damping for horse | **1** |
| `cav_decide_k` | retest | the existing horse-against-horse decision (cav_eleph_report.md item 1) | **1** (was 0) |

| Gate (all three on, against main efdb87d) | Result |
|---|---|
| A/B seeds 1-4 | **+19.6** (Leuctra +18.4, Hydaspes +3.5, Zama +2.3, Pharsalus -2.7) |
| A/B seeds 5-8 | **-10.1** (Pharsalus -7.6, Cynoscephalae -3.4, Leuctra +3.0, Cannae -2.4) |
| A/B 8 seeds | **+9.5**, neutral (threshold 28); not WORSE |
| Invariants, 60 runs | 0 (cap, enemy_in, friend_ovl, ovl90, stuck, xcross, leader all 0) |
| Audit, 8 seeds | level (table in "Audit") |

## 1. Zama: the horse fight is decided too late

### What happens at the defaults
Seed 1 at the defaults (main 855a8c7), per 5-minute snapshot:
- **Masinissa against the Numidian allies.** From 07:10 to 08:30 both commands are `Moving`/`Evading`, never in
  contact for more than a moment. Losses all that time: 13 Carthaginian, 1 Roman. The allies rout only at 08:29-08:33,
  with their army's break. `car_cav_l_routed` passes in 0 of 4 runs (median 7260 s, the army break).
- **Laelius against the Carthaginian horse.** Laelius' 1,500 Italian horse (quality 0.5) are beaten by 1,980
  Carthaginian horse (quality 0.82) at 07:10-07:24 in a melee that runs 13 minutes. The Carthaginian horse is beaten
  later (07:35-07:55), piecemeal, after it has been recalled against the hastati. `car_cav_r_routed` median 6180 s.

### Root causes
1. **Two swarms of the same horse evade each other without end (the main cause).** tactics.rs, skirmisher evasion: a
   skirmisher (`udef_skirm`) evades any "heavy" enemy within `evade_d`, and every `Kind::Cavalry` counts as heavy,
   with `evade_d` 200 m for horse. Numidian against Numidian, each side is inside 200 m of the other, so each evades,
   rides back when its 25 s evade ends, and evades again. Neither side can be the attacker. The `jav_horse` rule's
   condition for riding off (Polybius 3.116.5: the swarm is faster) was applied in combat.rs (`outrun`: own run
   above the charger's) but not in this evasion path.
2. **Horse against horse in melee is decided by the slow foot drain.** This is the `cav_decide_k` diagnosis of
   cav_eleph_report.md item 1 (Leuctra 10-18 min). At Zama it makes Laelius' fight last 13 min.
3. **Numbers and quality on Laelius' wing.** In the data the Romans are weaker there (1,500 at q 0.5 against 1,980 at
   q 0.82). The sources give Laelius the win through the elephants' disorder of the Carthaginian horse: Polybius
   15.12.5 [V] "Laelius, availing himself of the disturbance created by the elephants, charged the Carthaginian
   cavalry" and "forced them to headlong flight" (15.12.6 [V]); Livy 30.33.16 (as cited in the scenario). The sim's
   elephants run from the nearest enemy (`rampage_away`), back through their own foot, and not out onto their own
   wing horse. That is an elephant mechanism (not mine, below).
4. **Numbers on Masinissa's wing** are on the Roman side: 3,960 against 2,640 in the scenario. Polybius 15.5.12-13
   [V]: Masinissa brought 6,000 foot and 4,000 horse; 15.3.7 [V]: Tychaeus brought Hannibal 2,000 horse. Not changed.

### Fix (`cv_evade_k`)
A mounted skirmisher evades enemy horse or chariots only if its horses can outrun them: its unit run above the
enemy's, and not blown (`blown < 0.8`). This is the same test as the `jav_horse` charge rule and `horse_shy`. Evasion is
escape by speed: from horse as fast as itself there is none, and the swarm closes and fights. Numidians still ride
away from Roman or Carthaginian close-order horse (run 8.5 against 7.0) and from foot, as before.

**Sources.**
- Polybius 3.116.5: the Numidians, the faster, wore down the Roman allied horse "attacking from all sides".
- Polybius 15.12.1-2 [V]: the Numidian horse had been skirmishing; then "Massanissa attacking simultaneously, the
  Carthaginian left wing was soon left exposed".
- Livy 30.33.14: the Numidian wing stripped of its horse.

**Effect** (Zama, 4 runs, on main 855a8c7):

| | `car_cav_l_routed` | `car_cav_r_routed` | fidelity |
|---|---|---|---|
| defaults | median 7260 s, 0/4 | median 6180 s | 68.4 |
| cv_evade_k | **3120 s (07:22), 4/4** | 4320 s | 72.5 |
| cv_evade_k + cav_decide_k + cv_halt_k | **2580 s (07:13), 4/4** | 4200 s | 74.4 |

Masinissa's fight: contact at 07:14, every allied body routed by 07:21.

**A/B `cv_evade_k` alone** (main 855a8c7): seeds 1-4 **+3.3** (Zama +4.1, Cannae -0.8), seeds 5-8 **+1.6**, 8 seeds
+4.9, neutral. Only Zama and Cannae move.

### What still stops the rear charge (`k_cav_rear` 0/4 in every arm)
- **The horse comes back too soon.** The scenario orders `pursue: true`, and the ordered pursuit limit is 500 m
  (`pursuit_limit`). So `recall_k` rallies Masinissa at 07:15-07:24 and leads him against the nearest enemy still
  fighting: the mercenaries' flank (seed 1: melee 07:25-07:53), then the second line (08:04-08:38). `k_cav_away`
  fails (0/4). Polybius 15.12.6 [V] has Laelius and Masinissa pursue closely, and 15.14.7 [V] "returning from the
  pursuit of the cavalry, arrived providentially at the proper moment", after the whole infantry fight. Making the
  wing horse pursue free (1,800 m) does not change this: `k_cav_rear` is still 0/4, because the beaten horse leaves
  the field and the recall then starts.
- **The Carthaginian army breaks at 08:10-08:30**, 57-60% lost or fleeing, before the veterans' clash (expected
  ~08:45-09:00). So there is no locked veterans' line for the horse to take in the rear at 09:30.
- **Both are for the pursuit and command owners:** a pursuit of a beaten wing that runs off the field for its sourced
  time, and a recall that does not throw the horse into the nearest fight first. The army-break timing is the army
  rule's. The elephants' stampede onto their own wing horse (cause 3) is for the elephant owner.

## 2. Horse at the halt must give way to a determined foot charge

### What happens
- **Foot charging horse.** In `resolve_charges` a foot charge on a horse body is resolved like one on foot: the
  contest of nerve r = a / (a + d), with d = steadiness x (0.8 + 0.4 fired) x tdef x hedge.
- **Three errors for a mounted defender.**
  - The horse's lances count as a "hedge of longer points" (hedge 1.2-1.44 against legionaries; the hedge rule is
    the phalanx's, Polybius 18.29-30).
  - A horse body standing still resists as well as one counter-charging.
  - The pre-gunpowder damping (`era_k` 0.35, "close-order shielded bodies were built to receive a charge") applies
    to horse whose protection passes the heavy test.
- **Pharsalus seed 1** (`cav_decide_k` 1, main 855a8c7). The six cohorts charge halted Pompeian horse at r 0.15-0.54.
  - Most charges falter (p_falter 0.16-0.81), and the cohorts "halt and open fire" short of the horse.
  - The horse is broken before contact only by flank and rear charges.

### Sources
- **Caesar BC 3.93 [V]** (McDevitte and Bohn tr., Wikisource):
  - "Our cavalry did not withstand their charge: but gave ground a little";
  - the six cohorts "instantly rushed forward and charged Pompey's horse with such fury, that not a man of them
    stood; but all wheeling about, not only quitted their post, but galloped forward to seek a refuge in the highest
    mountains".
- **BC 3.94 [V]:** "by them the cavalry were routed".
- **Plutarch Pompey 71.4-5 [V]** (Perrin, LacusCurtius):
  - "the cohorts drawn up to oppose the enveloping movement ran out, three thousand men";
  - "they thrust their javelins upwards, aiming at the faces of the riders";
  - "wheeling about and putting their hands before their faces, they ingloriously took to flight".
- **Plutarch Pompey 69 and Caesar 45** (the same order and outcome) [M].
- **The cavalry rule that horse must never receive a charge standing** [M, to be checked]: Frederick II's cavalry
  regulations (1743) and his *Instructions for his Generals* (1747); Nolan, *Cavalry, its History and Tactics* (1853).
  A horse body's power is its impetus.

### Fix (`cv_halt_k`)
In the foot-charge test, when the target is a horse body (`Kind::Cavalry`):
- **Impetus.** d is multiplied by the horse's own impetus toward the attacker, t_imp = 0.4 + 0.6 x clamp(v_toward /
  run, 0, 1). This is the law the same test already applies to the attacker's impetus (`impetus`, after du Picq).
  - Horse standing keeps 0.4 of its resistance.
  - Horse counter-charging at its run keeps all of it.
  - The horse's fatigue is not added here: it is already in its steadiness, so it would be counted twice.
- **No hedge.** The riders' reach is used from a moving horse; a halted line of horse is not a wall of points.
- **No pre-gunpowder damping.** `era_k` 0.35 is for foot built to receive a charge, not for horse.

The outcome when the test goes against the horse is the existing break before contact: it routs, as in BC 3.93.
Horse charging the cohorts is unchanged: the existing refusal and break tests already have the horses refuse a
steady formed body (seed 1: 4-10 refusals at the cohorts).

**Effect** (Pharsalus seed 3): the cohorts' charges on halted horse run at t_imp 0.40-0.60. The flank and rear
charges break the horse (p_break 0.32-0.75); frontal charges on steady horse still often falter (r 0.2-0.5).

**A/B `cv_halt_k` alone** (main 855a8c7):
- Seeds 1-4 **-14.1**: Pharsalus -5.8, Cynoscephalae -5.2, Hydaspes -4.8, Zama +3.6. Each of the three losses is one
  run changing winner. At Cynoscephalae s1 and Hydaspes s1 the first difference is a foot charge on a halted horse
  body (Roman triarii on Thessalian horse at t 876 s; Indian foot on a Companion ile), after which the runs diverge.
- Seeds 5-8 **+2.2**: Pharsalus +5.2, Hydaspes -4.0, Austerlitz -3.0.
- 8 seeds **-11.9**, neutral.
- Pharsalus alone, seeds 5-12: defaults 79.1, cv_halt_k 81.6.

### `cav_decide_k` retested with it
Pharsalus, seeds 5-12 (main 855a8c7):

| arm | fidelity | Caesar wins |
|---|---|---|
| defaults | 79.1 | 5/8 |
| cav_decide_k | 70.0 | 2/8 |
| cav_decide_k + cv_halt_k | 75.9 | 4/8 |

So cv_halt_k recovers about two thirds of cav_decide_k's Pharsalus cost.

Suite at seeds 1-4 (main 855a8c7):

| arm | sum | largest moves |
|---|---|---|
| cav_decide_k | +6.8 | Leuctra +12.3, Zama +6.4, Pharsalus -6.0 |
| cav_decide_k + cv_halt_k | +3.8 | Leuctra +12.6, Zama +4.9, Pharsalus -5.4, Cynoscephalae -5.5 |
| all three | +5.5 | |

On the current main the old -10 of cav_decide_k is gone: the Pharsalus horse fight is no longer what decides that
battle.

**What Pharsalus still loses.** With all three on, the Pompeian horse is routed at 07:29 rather than 07:42, and Caesar's
horse gives ground at 07:15 rather than 07:27, both as BC 3.93 has it. The loss (-10.3 over 8 seeds) is in the line
fight:
- **On main efdb87d at the defaults, Pompey wins all 4 of seeds 5-8 and 2 of 4 of seeds 1-4.** Seed 5 at the
  defaults: nine Caesarian first-line cohorts of the centre rout between 07:20 and 07:30, before the horse matters.
- **With all three on,** the freed Pompeian horse are the ones that come round onto that collapsing line.
- **The cohorts still lose some fights.** They break 1-8 horse bodies a run, but some are routed by horse charges in
  flank or rear (p_break 0.25-0.42). Others are spent from running at the horse again and again (front fatigue 0.81)
  and surrender "cut off and spent". BC 3.93-94 has the cohorts go on at once to the archers and slingers and then
  wheel onto Pompey's left: the follow-up order is scripted (07:46), and the cohorts chase single horse bodies
  until then.
- **Masked mechanism:** the first line's breaking rate at Pharsalus (pursuit_report.md 2, casualty_report.md 2), and
  the cohorts' follow-up after the horse breaks.

## Gate on main efdb87d (all three on)

**A/B, real battles:**

| seeds | sum | largest moves |
|---|---|---|
| 1-4 | **+19.6** | Leuctra +18.4, Hydaspes +3.5, Zama +2.3, Pharsalus -2.7, Gaugamela -1.4 |
| 5-8 | **-10.1** | Pharsalus -7.6, Cynoscephalae -3.4, Leuctra +3.0, Cannae -2.4, Gaugamela +1.9 |
| 8 | **+9.5** | neutral (threshold 28) |

**Audit (sum over 15 battles of the per-battle seed mean):**

| metric | base s1-4 | all3 s1-4 | base s5-8 | all3 s5-8 | 8-seed delta |
|---|---|---|---|---|---|
| overlap | 3.19 | 2.96 | 3.42 | 3.12 | **-0.27** |
| xcross | 1.09 | 1.17 | 1.01 | 0.97 | +0.02 |
| rout_thru | 2.35 | 2.44 | 2.16 | 2.08 | +0.01 |
| face3_pct | 250.9 | 260.1 | 259.7 | 255.1 | +2.3 (block-to-block noise ~9) |
| holes | 18.24 | 16.91 | 15.45 | 16.33 | -0.23 |
| drift_idle | 0.03 | 0.13 | 0.13 | 0.11 | +0.04 |
| idle_off | 4.79 | 6.32 | 7.54 | 6.09 | +0.04 |
| edge | 1.67 | 3.38 | 2.58 | 1.98 | +0.55 |
| drift (old, informational) | 3.03 | 3.27 | 3.21 | 3.57 | +0.30 |

Every delta is inside the block-to-block spread of the base itself (holes 18.24 / 15.45, idle_off 4.79 / 7.54, edge
1.67 / 2.58). The audit is level; overlap is better. The overlap and xcross rise reported for `cav_decide_k` in
cav_eleph_report.md (9.7 -> 12.1) does not recur on the current main.

**Invariants:** 15 battles x seeds 1-4 with all three on: 0 in every count.

**After rebasing onto ba82759 (pedem_k adopted):**
- Invariants with the new defaults: 0 on 60 runs.
- Spot check at 4 seeds, all three on against off: Pydna 80.6 / 80.0, Pharsalus 72.9 / 75.6, Zama 74.0 / 71.7,
  Leuctra 74.0 / 55.6. These are the same as on efdb87d.

**Adopted:** `cv_evade_k` 1, `cv_halt_k` 1, `cav_decide_k` 1.

## Files
- tactics.rs: skirmisher evasion, `cant_outrun` (`cv_evade_k`).
- combat.rs `resolve_charges`, infantry branch: `horse_t`, `t_imp`, hedge and `era_k` for a horse target
  (`cv_halt_k`). `BSIM_DEBUG_CHARGE` prints `t_imp`.
- tuning.rs: `cv_evade_k`, `cv_halt_k` (new, default 1); `cav_decide_k` default 0 -> 1.

## Open
- **Zama, for the pursuit and command owners:**
  - the wing horse's pursuit should run off the field for its sourced time and not end at the 500 m ordered limit;
  - the recall should not lead the horse into the nearest fight at once (`k_cav_away` 0/4);
  - the army break comes before the veterans' clash.
- **Zama, for the elephant owner:** the beasts' stampede onto their own wing horse (Polybius 15.12.2, 15.12.5;
  Livy 30.33.14-16), which is what let Laelius' smaller, weaker horse win.
- **Pharsalus:**
  - the first-line break rate;
  - the cohorts' follow-up after the horse breaks (chasing single horse bodies, then "cut off and spent");
  - Caesar wins only 0-2 of 4 on the current main at the defaults.
- **"Both drew off"** in horse against horse is still not modelled (cav_eleph_report.md).
- **[M] citations to check:** Frederick II 1743/1747, Nolan 1853, Plutarch Pompey 69 and Caesar 45 (Pompey 71.4-5 and
  BC 3.93-94 were verified).
