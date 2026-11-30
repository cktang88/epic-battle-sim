# Leader casualty risk: report

**Patch:** /tmp/claude-0/leader.diff, against af35356. It changes four sim files and adds
docs/research/params/leader_risk.md.

All switches default to old behaviour.

**Proposed for adoption:** `{"leader_risk_k":1.4,"leader_stay_k":1}`. A further switch,
`leader_kill_k=1`, is promising but was measured at 4 seeds only.

## Root causes found

1. **Double count.** `casualties()` adds `frac x exposure` for every body of the leader's command
   whose footprint he is within 25 m of.
   - Totals from per-hit debug lines (`BSIM_DEBUG_LEADER`), base model:
     - William at Hastings: summed hit probability 0.06-0.40 per day.
     - York at Agincourt, seed 1: 0.45, all of it while the English were routing.
   - The over-count killed or wounded the winning C-in-C. Base pass rates at 8 seeds:
     Alexander lives at Gaugamela 62.5%, William lives 75%.
2. **The wrong hazard.** The old rule used the body's mean loss fraction for every cause, times
   unsourced factors (1.5 in melee, 0.4 for a leader not at the front).
   - Melee losses fall on the front band, so a front-rank leader's real hazard is about
     ranks / melee_ranks times the mean.
   - The overcount had been standing in for that.
3. **The leader jumps out of a breaking body.** A front leader is re-placed every tick on the body
   of his command nearest the enemy. When his body routs or is encircled, he leaves it instantly.
   - Cannae trace, seed 2, t = 13,440 to 13,680 s: Paullus moves from the encircled hastati to
     "Roman equites 1" at (4994, 12), more than 2 km away.
   - Hydaspes, seed 3, with `leader_one_el`: Porus' son leaves his broken horse. He survives,
     the Indians do not break, and the battle flips.
   - This mechanism, not the constant, is what `leader_one_el` exposed at Hydaspes and Cannae.
4. **Missing melee losses, outside the leader model.** Cleombrotus (Leuctra) and d'Albret
   (Agincourt) stand for 40-60 minutes in bodies "in contact" (gap 0-2 m) that lose almost no
   men.
   - Leuctra seed 1: the Spartiates have 697 men at t = 2,040 s and 696 at t = 4,680 s.
   - The Cannae infantry lose about 10 men per body in three hours of encirclement.
   - No leader model can kill a man in a fight that produces no casualties. This is for the
     melee rework.

## What changed

| Switch | Mechanism |
|---|---|
| `leader_risk_k` (use 1.4) | Per hit on the one body he is with: `p = h_post x armour x mount x k`. <br>**Body:** the one whose footprint is within 10 m of him (`leader_with`). A post behind the line has none. <br>**`h_post`:** the band at his post. In melee, the front band if he leads from the front, the rear band if not. For missiles, pursuit, trampling and attacks from several sides, the whole body. <br>**`armour`:** `defeat_prob(pen, best protection in his command) / defeat_prob(pen, body's)`, using the engine's own penetration law. <br>**`mount`:** applies to missiles only, for a rider with a foot body: cavalry target size / the body formation's target_mult. <br>**`k`:** the officer-to-men hazard ratio in the same place. It is a sourced conversion, not a fitted value: Fox (Gettysburg 1.29, Shiloh 1.19), British Peninsula 1.42 killed and 1.61 hits, Agincourt French lords about 1.4, Cannae tribunes 1.0. |
| `leader_stay_k=1` | He cannot leave a melee body he is leading, or a broken body with an enemy within 30 m. He goes with it. |
| `leader_stay_k>=2` | Also replaces the jump with an 8 m/s ride. **Rejected:** Pydna -8 and Thermopylae -6 at 4 seeds, because his aura lags his body. |
| `leader_kill_k=1` | A hit kills with the cause's own `kill_frac`; Peninsula officers had 15% of hits killed outright against 17% for the men. A second wound puts him out of action. Replaces the unsourced flat 0.55. |

Sources and the C-in-C death share by era are in docs/research/params/leader_risk.md. The share
of defeated C-in-Cs killed is about 39% for ancient battles, 44% (plus 15% captured) for medieval
and 7% for gunpowder. Winners' C-in-Cs were killed in 10%, 4% and 7%.

## A/B against base, pod, paired seeds (podab, stopped at 8 seeds as instructed)

| Battle | Base (8 seeds) | Risk + stay (8 seeds) | Change | + kill_k vs risk + stay (4 seeds) |
|---|---|---|---|---|
| Agincourt | 81.9 | 85.0 | +3.1 | +1.1 |
| Austerlitz | 84.0 | 84.4 | +0.5 | +1.8 |
| Cannae | 74.1 | 75.3 | +1.2 | +1.0 |
| Cowpens | 77.8 | 78.3 | +0.5 | 0 |
| Cynoscephalae | 74.6 | 73.2 | -1.4 | -1.7 |
| Gaugamela | 79.2 | 83.9 | +4.8 | 0 |
| Hastings | 70.3 | 68.8 | -1.5 | +5.5 |
| Hydaspes | 80.1 | 79.2 | -0.8 | +1.5 |
| Leuctra | 54.0 | 54.7 | +0.7 | 0 |
| Pydna | 80.5 | 76.2 | -4.4 | +0.1 |
| Thermopylae | 79.1 | 76.4 | -2.7 | +4.9 |
| Waterloo | 70.4 | 72.7 | +2.3 | -1.3 |
| Zama, Marathon, Pharsalus | | | about 0 | 0 |
| **Sum** | | | **+11.8 at 4 seeds, +2.4 at 8 (unclear, threshold 17)** | **+12.9** |

Earlier switches at 4 seeds against the same base:

| Variant | Sum |
|---|---|
| `leader_one_el` | -8.0 (Agincourt -16.3, Hydaspes -8.7) |
| `leader_risk_k` alone | +16.6, but Hydaspes -8.8 |
| `leader_stay_k` alone | -8.2 |

## Leader checkpoints, pass rate

The first two columns are 8 seeds; "+ kill_k" is 4 seeds.

| Checkpoint | Base | New | + kill_k |
|---|---|---|---|
| Paullus killed | 37.5 | **100** | 100 |
| Alexander survives (Gaugamela) | 62.5 | **100** | 100 |
| William lives | 75 | **100** | 100 |
| d'Albret killed | 25 | 37.5 | 75 |
| Domitius killed | 25 | 37.5 | 50 |
| Harold killed | 0 | 12.5 | 0 |
| Leofwine killed | 12.5 | 0 | 25 |
| York killed | 12.5 | 0 | 25 |
| Henry lives | 87.5 | 87.5 | 100 |
| Varro lives | 75 | 87.5 | 50 |
| Leonidas killed | 75 | 62.5 | 50 |
| Hannibal lives (Zama) | 87.5 | 75 | 50 |
| Porus lives | 100 | 75 | 50 |
| Philip lives | 62.5 | 37.5 | 25 |
| **Labienus lives** | 100 | **37.5** | 50 |

These pass 0% under every variant: Gyrth, Cleombrotus, Callimachus and Picton. The cause is
item 4 above (no melee losses), or a late, post-battle setting.

The leader-aspect closeness rises at Cannae (78 to 99), Gaugamela (81 to 100), Agincourt (62 to
66, and 81 with kill_k) and Waterloo (22 to 31). It falls at Cynoscephalae (81 to 69), Pharsalus
(93 to 90), Thermopylae (81 to 72) and Zama (97 to 94).

## Open items

- **Losses for the wrong reason.** Labienus, Philip and Porus now die in some runs. Each is caught
  with a broken body under pursuit.
  - Historically each escaped mounted, ahead of the fugitives.
  - The stay rule holds a rider in a broken *mounted* body too.
  - Proposed refinement: hold him in a broken body only when he is on foot, or when the body is
    surrounded. Not done, to avoid changing the code while the A/B was running.
- **Pydna -4.4.** In seed 1, Salvius (Paelignian front leader, 1,000 men) is killed and the Roman
  army then breaks.
  - The death is plausible: the Paelignians were cut down on the pikes.
  - That a minor commander's fall cascades into an army break is a morale-contagion issue.
- **Correlated draws.** Several hits on the same body in one tick share one RNG draw
  (`rng(0x1EAD0 ^ ci, ti)` per tick).
- **The melee rework.** The new risk is written entirely in terms of the local loss rate: the band
  at his post, and the weapon's penetration against his armour. It will follow the 2-5x change in
  melee intensity automatically. Re-measure jointly on the new base, as planned.
