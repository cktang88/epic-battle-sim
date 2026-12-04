# Adversarial re-gate of hillclimb_review.md items 2, 4, 5, 8, 9 (2026-12-04)

The pod was down, so every run is local through /tmp/claude-0/one.sh. Each comparison uses one binary with paired
seeds: main 4727dc6 plus an env-gated per-run line in `battlesim eval`. `BSIM_EVAL_RUNS=1` prints each run's winner
and each side's break time to stderr.

Raw output is in /tmp/claude-0/av/res: `*.json` is eval JSON and `*.runs` the per-run lines. The suite is the 15
training battles. Austerlitz seeds 21-24 ran on the new Vandamme condition in every configuration.

## Item 2: horse-archer set C (9371813) and loose_max_w (938d577), on the training battles only
Each change was switched off against today's defaults, 24 seeds. Battles bit-identical at seeds 1-4 were not re-run.

| variant | sum of real-battle deltas | largest per-battle deltas |
|---|---|---|
| set C off (pre-9371813 values of the 12 switches) | +1.7 (threshold 16) | Gaugamela +1.3, Cynoscephalae -1.2, Cowpens +1.0, Hydaspes +1.0 |
| loose_max_w 0 | -0.6 | Waterloo -0.9, Hastings +0.7 |

Neither default is worse on the training battles, so both are kept. The held-out gains quoted in the commits are not
evidence. Carrhae, Adrianople, Leuthen and Bannockburn are marked contaminated in heldout/README.md,
heldout/results.md and README.md: 9371813, 938d577, 1f99e92 and bb2180c used them, and e6af7e8 and 6439264 edited
them in the main loop.

## Item 4: 6901e55 own_melee_k
`BSIM_DEBUG_FIRE=OWNMELEE` prints every test the rule makes. Thermopylae, 16 seeds:

| model | own_melee on | off | tests | held | f / p |
|---|---|---|---|---|---|
| table (fire_geo 0, today's default) | 80.08 | 79.93 | 59,248 | 59,241 | > 2 in 97% |
| fire_geo 1 + fire_sigma 1 | 79.76 | 77.60 | 57,877 | 57,448 (vs table p); 30,957 vs absolute p_geo | |

- **The inequality never decides under the default model.** Whenever a friend is in contact between the shooter and
  the target, the rule holds. The friends' share f is 0.34-0.42 and the table's p is 0.015-0.08. So the root claimed
  ("more would fall among friends than strike the enemy") is not what operates. The rule is "never lob over a
  friend locked with the target". It is sourced in kind (Hdt 9.62), but the numbers are decorative.
- **The claimed Thermopylae gain is gone on today's main** (+0.15). Under one model (firegeo) it is +2.2.
- **The friendly share also ignored flat shots.** It counted only arrows falling short of the target, not low
  shots through the friend's backs. The 16-30 m rear bodies are an example.

own_melee_k 2 (parked: dpm/av_own_melee_k2.patch) puts both sides in firegeo:
- **Friends.** P(height over the friend < a man), where the height is aim + t x D + N(0, sigma_v). This is multiplied
  by the crowd law over the ground the shot spends in the man-height band inside the friend's chord.
- **Enemy.** The absolute p_geo of the shots that cleared the friends.

Results with own_melee_k 2:
- **Thermopylae.** The 160-170 m lobs sit at the margin (f 0.09-0.21 against 0.13-0.21) and hold about half the time.
  The 16 m rear bodies still hold (f 0.75 against 0.21).
- **Suite, 24 seeds, on the 8 battles it touches:** +0.6, neutral. Pharsalus +1.1, Zama +0.9, Agincourt -1.6.

The default flip to 2 is blocked by the revert guard until about Dec 6. Gate still needed: inv 15 x 1-4 and the audit.

## Item 5: unsourced trigger thresholds
Each `frac` was swept on scenario copies, 16 seeds, fidelity:

| commit / trigger | 0.1 | 0.3 | 0.5 | 0.9 | check with the largest swing |
|---|---|---|---|---|---|
| a88a630 Austerlitz col1 on Telnitz (was 0.3) | 76.99 | 77.14 | 77.27 | 77.21 | dp_telnitz_held 0.68 / 0.88 / 0.87 / 0.86 |
| 3dac841 Austerlitz Vandamme holds (was 0.3) | 77.06 | 77.14 | 77.27 | 75.23 | dp_rguard_counter 0.47 / 0.41 / 0.54 / 0.28 |
| ebe7c9c Waterloo Kempt/Pack return (was 0.5) | 79.55 | 79.31 | 79.49 | 79.40 | k_cav_squares 0.75 / 0.69 / 0.76 / 0.76 |
| af83986 Thermopylae Hydarnes attacks (was 0.5) | 79.21 | 80.08 | 80.08 | 79.48 | th_d3_hydarnes 0.26 / 0.32 / 0.45 / 0.49 |

None of the four sets the battle's score: the spread is about 1 point between 0.1 and 0.5. Single checks do swing,
though, so each threshold remains [U] debt.

3dac841 is replaced with Stutterheim's own condition (landed 4af4476). He writes "the enemy, being once in
possession of the heights, did not disturb this retreat", which is the French holding zone staro_vinohrady. Result:
77.80, fr 16/16, inv 0 on seeds 1-4. ebe7c9c's k_cav_squares, the check its commit cited (0.57 -> 0.78), is flat
across the sweep: its gain is not from the threshold.

Hydarnes' sourced ~06:45 departure (b070084, 78.4 -> 68.6) stays unrestored. Restoring it needs the column's real
length on a one-file path (circ_thermopylae_report.md). That depends on a sourced path width, and without it the
sourced time gives a known-wrong 07:40 arrival.

## Item 8: a7d89e5 redress_fire_k
Cowpens, 16 seeds, on today's main (pedem_oblique_k 1, nobay_k 2, retire_face_k 1):

| | redress_fire_k 1 (default) | 0 |
|---|---|---|
| fidelity / winners | 68.33, us 12 / br 4 | 72.24, us 16 / br 0 |
| Howard's routs before the break (Continentals and Virginians, BSIM_DEBUG_COHROUT) | 8 | 8 |
| k_line_howard / k_bayonet / dp_militia_retired_left | 0.47 / 0.43 / 0.77 | 0.37 / 0.39 / 0.80 |
| 15 x 24 suite | | +8.4 (threshold 16); Cowpens +2.1, Agincourt +1.7, Zama +1.3, Austerlitz -0.7 |

With redress_fire_k off, Howard no longer collapses: the militia's sourced retirement round the left
(pedem_oblique_k) took away the case it was added for. The term is compensating and now obsolete. Its rate under fire,
"the quiet rate", is [U]: no source for a dressing rate under fire was found (drill manuals and secondary literature
searched).

The underlying term is still open. router_pass_k's share (penetration / depth) zeroes a 2-rank line in one passage.
Parked: dpm/av_redress_fire_k0.patch, guard until about Dec 6. Gate still needed: inv 15 x 1-4 and the audit.

## Item 9: b923a46 first_break_k (victor rule)
In the base suite (15 x 24), 21 runs end with both armies broken. None is at Hydaspes, the battle the rule was
adopted on. Each run was re-run with `first_break_k` 0; break times were identical, so the sims are the same up to
the verdict.

| battle | seeds | first-break verdict | zone/loss verdict | sourced victor |
|---|---|---|---|---|
| Agincourt | 9, 11, 17 / 20 | fr / en | fr / en | en |
| Cowpens | 19 | br | br | us |
| Cynoscephalae | 5, 12, 21, 23 / 13, 17, 22 | rom / mac | rom / mac | rom |
| Hastings | 3, 4, 10, 18, 23, 24 | nm | nm | nm |
| Hastings | 19 (nm broke at 10290 s, en at 11070 s) | **en** | **nm** | nm |
| Pharsalus | 12, 14 | pom | pom | cae |

The rule decides 1 run in 360, and in that run it names the side that lost the field. It is a single-battle grading
rule. Default 0 is parked (dpm/av_first_break_k0.patch, guard until about Dec 5).
