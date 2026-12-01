# Casualty asymmetry under the JB bundle: where the winner's dead come from, and the stand-off

Outcome: **not adopted.** Everything lands behind switches that default to 0; the defaults are unchanged.
- New mechanism `safety_k` (with `safety_duty` 0.35): formed foot that can keep Sabin's "safety distance" is struck
  only in the flurries.
- Bug-hunt fixes turned into switches: `fire_ranks_k` (1/2), `evade_once_k`, `first_volley_k`, `offmap_pursuit_k`.
  `bh_melee_rest` (physio.rs) is left to the physiology agent.
- Debug trace `BSIM_DEBUG_CAS=1`: one tab-separated line per casualty event (time, side, body, cause, state,
  cohesion, packed, band, count, kill share).

Base: the A/B ran on main 212a429 + this diff. The bug-hunt switches were built on main a222c85.

"Final bundle" is JB plus the additions in jb_adoption_report.md (its `BSIM_TUNE` is printed there).

All casualty figures below are **killed only** (the `killed` column of `run`), compared with sources that give dead.

## 1. Where Caesar's dead come from (trace)

Pharsalus, seed 1, final bundle (`BSIM_DEBUG_CAS`). Caesar breaks at 07:51, 44 minutes after contact.

| Caesarian killed by cause and victim state | killed |
|---|---|
| pursuit, body fleeing | 1,096 |
| crush, body fleeing (packed) | 532 |
| melee on fleeing men (packed, killed where they stand) | 443 |
| fire, formed | 304 (+15 disordered) |
| melee, formed, front | 195 |
| melee, formed, flank | 12 |
| **total** | **2,612** |

- **79% of the winner's dead fall after his bodies have broken.** The stand-up fight itself kills about 510, which is
  inside the source band of 200-1,200 (BC 3.99; Appian BC 2.82).
- Pompey's 1,834 dead follow the same pattern: 1,437 die in flight.
- So the stand-up rate does not kill too many. What is wrong is **who breaks, and when**.

Why Caesar's first line breaks:
- Contact starts at 07:07. Between 07:22 and 07:36 every first-line cohort of all three wings routs (`Centre 1st line 3`
  and others), after 13.5 minutes of melee (median) at 18.5% losses.
- **Casualty rate.** The cohort (275 men, 6 deep, 46 m) loses 16% in 12 minutes. The loss rate `lr` runs at about
  0.010 per minute. At m_loss_k 0.03 per (lr/0.01) this drains about 0.03 morale per minute, and no recovery is
  allowed in contact, so morale goes from 0.83 to 0.42 in 12 minutes.
- **Two blocks on one cohort.** Each pair costs about 1.4-1.8 casualties per minute both ways (0.036 per engaged
  man-minute, the F1 rate at melee_mult 6). The Caesarian cohort faces two Pompeian blocks of 409 men in 10 ranks.
- **Depth.** On the same frontage, the same absolute losses are 1.5 times the fraction of Caesar's 275 men that they
  are of Pompey's 409. So the thinner, smaller side reaches its morale floor first.
- **Most losses are wounded.** At the legionary kill share of 0.104 (melee_kill_k), 16% casualties is about 1.7% dead.
- **Result:** the first line is gone before the mechanisms that historically decided the day can act: the fourth
  line's wheel at 07:35-08:00 and the third line at 08:05.

The bug hunt points to the pilum duel as well (§4.2): fire accounts for 1,218 of Caesar's casualties in the trace.

Cynoscephalae (seed 2) has the same *shape*, with a different cause:
- Roman dead are 3,468, of which 3,298 fall in flight. Formed melee kills only 110.
- The Roman left and the Aetolian foot rout from the push, the army drain and the flank, not from stand-up attrition.
- `safety_k` does not touch this, and the Macedonian-wins seeds remain (§3).

## 2. The mechanism: `safety_k` (stand-off at the safety distance)

### Sources
- **Sabin, "The Face of Roman Battle", JRS 90 (2000)** [V]. The OCR text is in docs/research/params/melee_tempo_ancient.md.
  - p. 6-7: continuous contact for "an hour or more ... would surely produce grossly ahistorical mutual casualties".
  - p. 14: lines "sporadically came into contact ... for a brief and localized flurry of hand-to-hand combat". The
    flurry ends when one side steps back "to re-impose the 'safety distance'".
  - p. 15: what turns the stand-off into "one-sided slaughter" is troops "too closely packed together", and flank and
    rear attacks that "crowded the victims in on one another, removing their ability to re-establish the 'safety
    distance'".
- **Zhmodikov** (via Sabin p. 14): sword play lasted "minutes or even just seconds".
- **Goldsworthy** (via Sabin p. 12; Appian BC 3.68): lulls in which the sides "replace wounded front-rankers".
- **Krentz, "Casualties in Hoplite Battles", GRBS 26 (1985) 13-20** [V], read this session from the GRBS PDF, p. 18:
  - "The defeated army rarely lost more than 20%: typical is 10-20%, the average approximately 14%. The winning
    side never lost more than 10%: typical is 3-10%, the average approximately 5%."
  - The low-casualty exceptions are explained by pursuit being prevented (Syracuse 415, Thuc. 6.70.3).
  - p. 20: the Greeks "did not usually pursue far", so losers' losses were "rarely more than a fifth".
- **Vegetius 3.9, and Sabin p. 4** [V]: battles lasted two to three hours; Livy calls several "several hours".

### The rule
The rule acts on foot against foot only. For each pair, the casualties suffered by body y are multiplied by
`duty = f + (1 - f) * (1 - safe)`, where `safe = files_intact(cohesion) * (1 - packed)`.

Safe is 0, so blows land the whole time, when any of these holds:
- y is fleeing;
- y is struck on its flank or rear;
- y is held on two faces;
- y is breached;
- y has no room to step back (`room_behind`).

- The hand-to-hand rate itself (melee_mult, from the Zama anchor) is unchanged. So killing of packed, disordered,
  flanked or trapped men is as before. Killing of fugitives (pursuit) is untouched.
- The winner's rate falls only while he keeps his order. The loser's rate rises relative to the winner's as soon as
  his order goes.
- `f` = `safety_duty` 0.35 is a unit conversion, not a fit. Its derivation:
  - Victors lose ~5% dead over a 2-hour battle (Krentz; Vegetius; Sabin).
  - The engine's legion-on-legion hand-to-hand rate at M=6 is 0.0041 dead per engaged man-minute
    (melee_pursuit_f1_report.md).
  - Two fighting ranks of a 6-8 deep body take 0.0010-0.0014 of the body per minute, or 12-16% over 120 minutes.
  - 5 / 14 = 0.35.

The candidates in the brief map onto this rule as follows:
- **Low symmetric killing in contact, high killing of disordered, fleeing or flank-struck men:** this is the rule.
- **Lethality scaling with cohesion:** `files_intact`.
- **Moment of collapse:** already modelled by press_k and pursuit.
- **Front-rank rotation:** the lull of the stand-off, Goldsworthy's.
- **Armour asymmetry:** already in defeat_prob and melee_kill_k.

### Effect at Pharsalus (seed 2, final + safety_k)
- `Centre 1st line 3` loses 32 men in 30 minutes, against 44 in 12 minutes before.
- The first line stands until the fourth line and the third line come in.
- Caesar wins 3 of 4 seeds, against 2 of 4. Pompeian dead rise to 6,800-8,400.

## 3. Casualty ratios, before and after

Killed only. Median over 4 local seeds. W = historical winner's dead, L = loser's dead, r = median of L/W per seed.
The last column is the historical winner's wins.

| battle | source W / L (L:W) | defaults | final bundle | final + safety_k | final + safety_k + bug-hunt switches |
|---|---|---|---|---|---|
| Pharsalus | 200-1,200 / 6,000-15,000 (5-75) | 1,162 / 3,080, r 2.7, 3/4 | 2,110 / 3,833, r 2.7, 2/4 | 1,967 / 7,320, r 4.1, 3/4 | 2,222 / 8,262, r 3.7, 4/4 |
| Cynoscephalae | 525-875 / 6,500-9,300 (7-18) | 2,818 / 6,556, r 2.5, 3/4 | 3,794 / 2,092, r 0.6, 1/4 | 4,198 / 2,128, r 0.5, 1/4 | 3,892 / 3,307, r 0.9, 1/4 |
| Cannae | 5,700-8,000 / 38,500-54,500 (5-10) | 1,716 / 16,353, r 11, 4/4 | 1,278 / 22,932, r 18, 4/4 | 1,072 / 20,774, r 23, 4/4 | 1,395 / 15,930, r 10, 4/4 |
| Zama | 709-2,837 / 15,000-24,300 (5-34) | 150 / 2,787, r 18, 4/4 | 776 / 9,372, r 19, 4/4 | 672 / 8,748, r 15, 4/4 | 1,058 / 6,123, r 5.8, 4/4 |
| Pydna | 80-100 / 20,000-27,000 (200-338) | 255 / 8,074, r 38, 4/4 | 319 / 6,355, r 20, 4/4 | 284 / 6,172, r 22, 4/4 | 782 / 6,526, r 8.4, 4/4 |
| Marathon | 120-300 / 5,500-7,500 (18-62) | 6 / 6,206, 4/4 | 15 / 8,246, 4/4 | 12 / 8,682, 4/4 | 37 / 8,512, 4/4 |
| Agincourt | 100-600 / 4,000-6,600 (7-66) | 84 / 1,530, r 52, 4/4 | 196 / 1,030, r 4.7, 4/4 | 165 / 1,523, r 8.5, 4/4 | 322 / 1,528, r 4.7, 4/4 |

Reading:
- `safety_k` doubles the Pharsalus loser's dead into the source band and gives the right winner more often. The
  winner's dead stay about 1.6 times the top of the band: they still come from the cohorts that rout.
- It is neutral elsewhere.
- Cynoscephalae is not fixed (§1).
- Loser dead stay below the sources everywhere except Marathon and Pharsalus. Fugitives leave the map (bug hunt #4,
  §4.3), and Cannae is an encirclement the map lets men walk out of.
- The bug-hunt column is on a newer main, so read it as indicative.
  - The pila fix raises Pydna's and Zama's winner dead.
  - The off-map pursuit adds 33 pursuits at Cannae seed 1, against 2 before, but Roman dispersed stay at about 30,000.
    Each pursuer follows one body off and is gone; the stream that follows has nobody behind it.

## 4. Bug-hunt items (/tmp/claude-0/bughunt/combat.md), as switches

| switch | fixes | default |
|---|---|---|
| `fire_ranks_k` 1 | loose order (file_w >= 2) and lobbed bows and slings shoot from every rank (Hdt 7.61, 9.61-62; Strategikon II.6) | 0 |
| `fire_ranks_k` 2 | also: a thrown weapon (non-lobbed, range <= 60 m) is the thrower's own. The front rank no longer throws the whole maniple's pila (Polybius 6.23.8-11: two a man) | 0 |
| `evade_once_k` | one break-before roll, and none after javelin horse has ridden off. The stray `eprintln!` is gone in both modes; with the switch off the debug roll is still drawn, so the default stays bit-identical | 0 |
| `first_volley_k` | the first-volley effect lands on the tick the volley is fired (a pause of more than 90 s marks it) | 0 |
| `offmap_pursuit_k` | a fugitive body leaving the map is followed by every enemy body already pursuing fugitives of its side that can close the gap before dark, not only by the one locked on it. The time to close at sustained paces (horse 1.6 walks, foot a walk) is taken off its time in pursuit; then the existing flee_off_pursuit kill model applies. Only the kill accounting is touched, no position writes | 0 |

Not done:
- `bh_melee_rest` (physio.rs) belongs to the physiology agent.
- The RNG key collisions (bug #6) change only variance, so they were left alone.

## 5. A/B (pod, podab.sh, real-battle sum over 15 battles)

| arm | 4 seeds | 8 | 16 | verdict at the new thresholds (2.5 x 32 / sqrt n: 40 / 28 / 20 / 16) |
|---|---|---|---|---|
| final + safety_k against final (`cas_jb`) | +15.5 | +12.9 | **+13.9** | UNCLEAR at 16 (the old +-12 said BETTER). The 24-seed stage was not run |
| final + safety_k against defaults `{}` (`cas_df`) | +5.7 | -2.6 | **-21.4** | **WORSE** at 16 (threshold +-20) |
| bug-hunt switches (`fire_ranks_k` 2, `evade_once_k`, `first_volley_k`, `offmap_pursuit_k`) on top of final + safety_k (`cas_bh`, main a222c85) | -30.5 | queued | | UNCLEAR at 4 (threshold +-40). The 8-seed stage `cas_bh_b8`/`cas_bh_v8` is queued behind about 30 jobs. Largest moves: Leuctra -16.5, Waterloo -4.8, Pydna -4.5, Pharsalus +4.3, Marathon +3.8 |

Per battle at 16 seeds:

| battle | final | final + safety_k | defaults | final + safety_k - defaults |
|---|---|---|---|---|
| agincourt | 80.9 | 88.0 | 87.5 | +0.5 |
| austerlitz | 80.0 | 82.5 | 89.1 | -6.7 |
| cannae | 84.3 | 84.5 | 82.3 | +2.3 |
| cowpens | 81.4 | 81.7 | 81.7 | -0.0 |
| cynoscephalae | 63.8 | 63.3 | 71.5 | -8.2 |
| gaugamela | 90.3 | 90.5 | 88.3 | +2.2 |
| hastings | 62.8 | 61.2 | 61.4 | -0.2 |
| hydaspes | 76.1 | 77.2 | 75.1 | +2.2 |
| leuctra | 65.3 | 64.6 | 73.6 | -9.0 |
| marathon | 76.1 | 77.8 | 77.5 | +0.3 |
| pharsalus | 82.3 | 83.7 | 90.8 | -7.1 |
| pydna | 87.8 | 88.3 | 90.2 | -1.9 |
| thermopylae | 72.7 | 74.5 | 73.2 | +1.3 |
| waterloo | 71.1 | 71.0 | 73.5 | -2.4 |
| zama | 84.1 | 84.1 | 78.8 | +5.2 |

- `safety_k` recovers 14 of the bundle's 35-point deficit.
- The rest sits where the bundle report left it: Austerlitz timing under army_rule, Cynoscephalae and Leuctra wrong
  winners, and the Pharsalus objective (the fourth line's wheel).
- Micro tests at 4 seeds: `triplex_vs_deep_line` 56 → 100 and `thin_vs_deep_centre` 62 → 72, the very matchup traced
  here.
- The Pharsalus fidelity gain is only +1.4. The casualty checkpoints improve, but the objective and disposition
  checkpoints do not.

## 6. Realism audit

Snapshots every 300 s over all 15 battles, seeds 1-4, cut at the first army break + 30 min. Values are per-snapshot
means over the 60 runs.

| metric | defaults | final | final + safety_k |
|---|---|---|---|
| overlap | 1.75 | 1.87 | 1.94 |
| xcross | 0.09 | 0.09 | 0.11 |
| face_pct | 23.7 | 26.9 | 27.2 |
| rout_thru | 0.33 | 0.29 | 0.26 |
| holes | 1.24 | 1.20 | 1.21 |

- Against the final bundle, the audit is level: overlap +0.07, xcross +0.02 and face +0.3; rout_thru -0.03.
- Against the defaults, face_pct is +3.5, overlap +0.19 and xcross +0.02, while rout_thru and holes are better. This
  is the bundle's own facing deficit, which the report already noted.

## 7. Held-out (agent-free eval, 4 runs, scores only)

| battle | defaults | final | final + safety_k |
|---|---|---|---|
| Adrianople | 64.6 | 78.2 | 86.5 |
| Bannockburn | 63.1 | 46.7 | 47.2 |
| Carrhae | 83.4 | 71.1 | 71.1 |
| Leuthen | 66.6 | 60.9 | 61.1 |
| Rocroi | 50.4 | 48.7 | 47.8 |
| **mean** | **65.6** | **61.1** | **62.7** |

## Decision
- The bundle plus `safety_k` does not beat the defaults: -21.4 at 16 seeds is WORSE.
- No default is flipped. `safety_k`, `safety_duty` 0.35 and the four bug-hunt switches land at 0, with the defaults
  bit-identical (Zama seed 2 summary compared).
- `safety_k` should go into the JB bundle whenever the bundle is adopted: +13.9 at 16 seeds, inside the new noise.

## Next
1. Pharsalus winner dead: the cohorts that still rout. The no-recovery-in-contact rule (mor_relax / the recovery
   withheld at close range) and the loss drain on wounded who are passed back in the lulls are the next suspects.
   Measure `lr` on first-line cohorts with `safety_k` on.
2. Off-map pursuit: a pursuer that follows one body off should keep killing the stream behind it (a side-level
   off-map fugitive pool against the victor's free horse until dark).
3. Cynoscephalae: the Roman left routs under the phalanx push and the army drain, not from attrition.
