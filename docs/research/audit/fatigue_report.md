# Melee fatigue: the fighting men's own physiology (`melee_burst_k`)

Bug: bughunt combat.md, finding 3. Switch: `Tuning::melee_burst_k` (crates/sim/src/tuning.rs), code in
crates/sim/src/physio.rs. Micro test: scenarios/tests/melee_fatigue_lulls.json and
crates/sim/tests/melee_fatigue.rs. Status: **adopted** (default `melee_burst_k` 1).

## What was wrong

Melee did not tire anyone, and a body in melee recovered as if it were resting (physio.rs, old 181-183 and
259-266). There were three faults.

1. **The work:rest ratio was counted twice.** The Compendium's ~10 W/kg (sparring 9.1, simulated round 10.8,
   judo 13.1 W/kg) is a *bout average*: the pauses are already in it. The code multiplied it by 2/3 again
   ("10 W/kg for two-thirds of the time").
2. **The effort was a mean, not bursts, and it was averaged over every rank.** A man fighting without pause
   averaged 695 W against a critical power of 813 W (65 kg, 25 kg kit, quality 0.6). Below CP, W' never
   drains, and the rank averaging pushed it further down (hoplite phalanx: ~330 W). In the CP/W'bal model
   (Skiba et al. 2012), intermittent work above CP empties W' even when the mean is below CP. Combat-sport
   lactate shows the bursts are above CP: judo 8-14 mmol/L; an armoured HEMA bout went 4.7 -> 6.9 -> 8.2
   mmol/L over three 90 s rounds, with HR reaching 193 (Mohammadalizadeh et al., *Sensors* 24:3443, 2024).
3. **The slow store treated melee as rest.** At r < 0.2 it recovered at the "halt" rate (food, water,
   sitting down) of 5%/h. Hastati C 8 at Cannae went from 0.07 to 0.00 in melee.

As a result, the exhaustion lull (combat.rs: both fronts above `lull_fatigue` 0.75) never happened. At Cannae
the median fatigue of bodies in contact was 0.05.

## The model (melee_burst_k = 1)

- **Bursts.** In contact, a fighting man exchanges blows for `FIGHT_WORK_SHARE` = 2/3 of the time. Sources
  for the 2:1 work:pause: judo effort:pause 2:1-3:1 (20-30 s on, ~10 s off); HEMA in armour 90 s : 45 s.
  During an exchange he spends `exchange_power` = (10 − 1.5) / (2/3) = **12.75 W/kg above standing** per kg
  of body plus half his kit. Here 10 W/kg is the Compendium 2024 bout average and 1.5 W/kg is standing
  (~1.3 MET). In 35 kg of armour this gives the same ~12 W/kg bout average as before.
  - For a 65 kg man with 25 kg of kit, an exchange costs ~1.1 kW against a CP of 0.81 kW (CP 70-80% of
    VO2max, Poole et al. 2016).
  - W' (80 kJ metabolic ≈ 18 kJ work, Black et al. 2016) drains at (P − CP) during the exchanges and refills
    only in the pauses (Skiba 2012 τ).
  - Without relief he is spent (90% of W') in about 6-8 min (unit test: 4-12 min). This fits Poole 2016
    (exhaustion above CP in 2-15 min) and the HEMA bout (near maximal after 4.5 min of work).
  - A 90 s lull spent standing gives back about a fifth of W'.
- **Only the fighting ranks fight.** The front band (formation `melee_ranks`, already tracked by
  `band_reconcile` for close-order bodies) keeps its own W' (`ff_f`). The rear band stands and recovers
  (`ff_r`).
  - Within a body, the bands swap places only through relief by ranks (`band_relief_s`), and that stays off
    by default. Hoplite rear ranks replaced the fallen but did not rotate (line_relief.md 2).
  - A spent front is refreshed in one of two ways:
    - by a lull (Sabin JRS 2000 pp. 12-15; Appian BC 3.68, "drew apart ... to take breath");
    - by line relief (`relief_k` doctrines: Livy 8.8.9-13; Caesar BC 1.45, "the unexhausted were always
      taking the place of the exhausted"; BC 3.94).
  - `fatigue` stays the men-weighted mean. `fat_df`/`fat_dr` carry the band offsets, so `fatigue_front()` is
    what melee power, the lull test, the charge reception and the front band's morale already read. No
    combat or morale code was changed.
  - Loose-order and all-round foot keep one store (their men take turns), so the duty is diluted
    by the rank share. Horses are unchanged.
- **Slow store.** It is drawn per man (intensity², weighted by the number of men in each band). It is not
  refilled while the body is in contact.
- The formation's unsourced manoeuvre multiplier (`FormationDef::fatigue`) no longer scales the exchange of
  blows.

When the switch is 0, output is bit-identical to the old code (checked with md5 on Cannae and Hastings,
seed 1).

## Micro test: two equal lines, 30 min, no relief

scenarios/tests/melee_fatigue_lulls.json: 4 × 240 legionaries, six deep, on each side, meeting head on.
crates/sim/tests/melee_fatigue.rs runs it at both settings:

| | front spent (>0.7) after contact | max front fatigue | max body mean | exhaustion lulls | routed in 30 min |
|---|---|---|---|---|---|
| old | never | 0.09 | 0.09 | none | no |
| melee_burst_k 1 | **5.4 min** | 0.78 | 0.33 | yes (168 body-ticks apart while spent) | no |

Trace (North 2, burst): front fatigue 0.27 at 08:02, 0.51 at 08:04 and 0.73 at 08:06. At 08:09 it crosses
0.75, both lines draw apart (`Lull`), the front recovers to ~0.64, and the lines close again. After that the
front fatigue saw-tooths between 0.64 and 0.77, with a lull every ~2-3 min. The rear stays at 0.07-0.14.

## Fatigue reached per battle

Measured on bodies in `Melee` (not fleeing), sampled each minute over seeds 1-3 (base 2f40035). Values are median / p90 /
max. "Lull min" counts body-minutes spent in `Lull` while the front band was above 0.7 (exhaustion lulls).

| battle | old: body fatigue | new: body mean | new: front band | exhaustion-lull body-min (old -> new) |
|---|---|---|---|---|
| agincourt | 0.21 / 0.28 / 0.45 | 0.30 / 0.44 / 0.60 | 0.70 / 0.88 / 0.90 | 0 -> 84 |
| austerlitz | 0.09 / 0.35 / 0.71 | 0.16 / 0.42 / 1.00 | 0.28 / 0.78 / 1.00 | 0 -> 52 |
| cannae | 0.07 / 0.10 / 0.57 | 0.10 / 0.15 / 0.50 | 0.22 / 0.67 / 0.89 | 0 -> 51 |
| cowpens | 0.12 / 0.27 / 0.78 | 0.25 / 0.51 / 0.76 | 0.26 / 0.59 / 0.90 | 0 -> 0 |
| cynoscephalae | 0.15 / 0.28 / 0.76 | 0.22 / 0.36 / 0.88 | 0.30 / 0.62 / 0.89 | 0 -> 17 |
| gaugamela | 0.11 / 0.23 / 0.36 | 0.18 / 0.24 / 0.72 | 0.20 / 0.45 / 0.87 | 0 -> 0 |
| hastings | 0.12 / 0.16 / 0.39 | 0.24 / 0.49 / 0.70 | 0.45 / 0.79 / 0.92 | 0 -> 14 |
| hydaspes | 0.11 / 0.35 / 0.91 | 0.11 / 0.37 / 0.91 | 0.14 / 0.52 / 0.91 | 0 -> 1 |
| leuctra | 0.12 / 0.29 / 0.57 | 0.18 / 0.32 / 0.64 | 0.46 / 0.85 / 0.89 | 0 -> 13 |
| marathon | 0.05 / 0.18 / 0.37 | 0.14 / 0.31 / 0.44 | 0.29 / 0.56 / 0.88 | 0 -> 35 |
| pharsalus | 0.06 / 0.22 / 0.44 | 0.17 / 0.34 / 0.51 | 0.44 / 0.73 / 0.89 | 0 -> 76 |
| pydna | 0.05 / 0.12 / 0.68 | 0.18 / 0.29 / 0.42 | 0.40 / 0.73 / 0.87 | 0 -> 122 |
| thermopylae | 0.10 / 0.25 / 0.37 | 0.21 / 0.33 / 0.40 | 0.27 / 0.73 / 0.87 | 0 -> 0 |
| waterloo | 0.09 / 0.29 / 0.64 | 0.21 / 0.44 / 0.85 | 0.32 / 0.77 / 0.94 | 0 -> 64 |
| zama | 0.04 / 0.09 / 0.39 | 0.11 / 0.24 / 0.35 | 0.24 / 0.70 / 0.87 | 0 -> 14 |

**Scenario triggers.** `fatigue_above` (command.rs) reads the maximum of the *body mean* `fatigue` over the
command's bodies, sampled each minute. Seeds 1 and 2:
- **Cannae `car_centre` > 0.5** (the Libyans wheel in):
  - body mean: old max 0.46 / 0.48 (from the advance, not the fight); new max 0.25 / 0.30. Never fires
    under either model;
  - front band (new): passes 0.5 at 07:00-07:02, about 10 min into contact, and reaches 0.86.
- **Pharsalus `cae_l1/c1/r1` > 0.5** (the second line goes in):
  - body mean: old 0.46 / 0.42 / 0.50 (seed 1) and 0.44 / 0.44 / 0.59 (seed 2, `cae_r1` fires at 08:12);
    new 0.42-0.47, so it never fires;
  - front band (new): passes 0.5 at 07:09-07:12 and reaches 0.73-0.87.
- **Pharsalus third-line triggers at > 0.6**: dead on the body mean under both models. The front bands
  reach 0.73-0.87.

For the compensation agent: these triggers mean "the fighting line is tiring". They should read the front
band (`World::els[i].fatigue_front()`), which now reaches 0.5 about ten minutes after contact and 0.75-0.9 at
exhaustion. Alternatively they can give way to `relief_k`, which already reads front-band fatigue through
melee pressure. On the body mean, the rear ranks (standing, fresh) keep a deep body below 0.5.

## A/B (pod, podab.sh, whole suite)

Base 2f40035, variant `{"melee_burst_k":1}` against the old defaults:
- 4 seeds: real-battle sum **+14.1** (threshold ±40), UNCLEAR;
- 8 seeds: **+1.0** (threshold ±28), UNCLEAR.

The 16-seed stage was cancelled. The result is neutral, a WORSE verdict would need a further −20, and the
adoption rule asks only that podab does not say WORSE. A first run on the older base a222c85 gave +17.0 at 4
seeds and +6.8 at 8 seeds.

Mean fidelity over seeds 1-8 (base, variant, delta):

| scenario | base | variant | delta |
|---|---|---|---|
| agincourt.json | 82.4 | 82.3 | -0.1 |
| austerlitz.json | 73.1 | 74.1 | +1.0 |
| cannae.json | 65.9 | 66.1 | +0.2 |
| cowpens.json | 72.3 | 72.3 | +0.0 |
| cynoscephalae.json | 69.1 | 66.5 | -2.5 |
| gaugamela.json | 80.2 | 80.2 | +0.0 |
| hastings.json | 61.7 | 67.7 | +6.0 |
| hydaspes.json | 72.2 | 70.9 | -1.3 |
| leuctra.json | 66.7 | 66.3 | -0.3 |
| marathon.json | 80.1 | 81.5 | +1.5 |
| pharsalus.json | 81.3 | 80.3 | -1.0 |
| pydna.json | 81.1 | 80.7 | -0.4 |
| tests/melee_fatigue_lulls.json | 95.9 | 93.4 | -2.5 |
| tests/triplex_vs_deep_line.json | 77.0 | 79.6 | +2.5 |
| thermopylae.json | 74.0 | 73.3 | -0.7 |
| waterloo.json | 74.2 | 71.7 | -2.5 |
| zama.json | 63.1 | 64.2 | +1.1 |

The largest move is Hastings, +6.0: the English line now lasts into the afternoon instead of breaking around
11:00. The others are within ±2.5 per battle.

`tests/melee_fatigue_lulls` loses 2.5. This is the physical aspect: the lines step apart in lulls. Its
contact and hold checkpoints pass.

`tests/triplex_vs_deep_line` gains 2.5. The unrelieved deep line now breaks sooner (median 32 min instead of
41 at seeds 1-4, base a222c85), while the relieved triplex acies holds.

## Realism audit (scripts/analysis/realism_audit.py, every 60 s, 15 battles)

Rechecked at landing on base bcd84ce (geometry commits), seeds 1-2, old -> new:
- overlap 4.95 -> 4.70, xcross 1.81 -> 1.48, rout_thru 3.12 -> 2.91, teleport 0.01 = 0.01, enemy_in 0 = 0;
- face 120.8 -> 110.8, holes 17.9 -> 15.1;
- blob 36.8 -> 38.5, edge 1.35 -> 1.89.

The micro test's lines were widened to 400 m there (Roman file 1.8 m since e6e223e).

Base 2f40035, seeds 1-3. Sum over the battles of the mean over seeds, old -> new:

| metric | old | new | |
|---|---|---|---|
| overlap (friendly formed) | 5.81 | 5.60 | better |
| xcross | 0.87 | 0.68 | better |
| enemy_in | 0.00 | 0.00 | = |
| rout_thru | 3.12 | 2.70 | better |
| teleport | 0.02 | 0.02 | = (Gaugamela, the same in both) |
| melee_far | 0.01 | 0.02 | one sample |
| face / face2 | 102.3 / 115.3 | 96.2 / 107.5 | better |
| shape / blob | 10.1 / 37.1 | 8.8 / 35.3 | better |
| holes | 16.9 | 18.1 | slightly worse |
| idle_off | 7.9 | 7.6 | better |
| spread | 267.5 | 242.2 | better |

Before the upstream rebase (base a222c85), the same audit showed overlap +1.0 and xcross +0.8, almost all at
Hastings. There the longer fight (army break 17:35 / 10:43 / none under the new model, against
10:39-11:28 under the old) exposed old movement defects: pursuers stacking, and archers stuck inside a
knights' body. Upstream cfec13b (one displacement path) removed them. On the current base Hastings overlap is
0.16 / 0.76 / 0.10 -> 0.33 / 0.30 / 0.08.
