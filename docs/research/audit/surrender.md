# Surrender and prisoner accounting in historical-v3.4

The old rule assigned 65% of surrendering survivors in ancient battles, 55% in medieval battles and 5% in later battles to the dead when the enemy was among them. No attack had inflicted those deaths. Scripted orders and some early capitulations already took everyone alive.

## What changed

Once a formation surrenders, all its remaining soldiers become prisoners together. The same transition handles a command order and a spontaneous surrender. Earlier deaths, wounds and prisoners remain recorded. Expected quarter can still affect the decision to give up. There is no separate model for rejected offers or deaths in captivity.

- `captured` includes everyone taken in pursuit and everyone taken by surrender. `surrendered` is the subset who gave up as a unit. Total losses remain killed + wounded + captured.
- A `losses` or `loss_ratio` checkpoint with `"count": "surrendered"` uses the independently weighted `surrender` aspect. Use an army, a command or its parent, with the same count clock as other losses. A missing required count earns zero credit. A zero denominator makes a ratio undefined and earns zero credit.
- The army panel and end records show the surrender subtotal. Use those totals for arithmetic. Event text rounds the men in each formation separately. The legacy snapshot field `surrender_killed` stays zero in new runs.
- A grade only applies where a scenario has evidence for it. A source reporting the number of prisoners alone cannot establish how many surrendered together. Related claims about the same people can still be correlated.

## Paired runs

The reference was `89cf63e`, historical-v3.3. These are seed 1 replays sampled every 300 seconds. Figures are rounded independently to the nearest soldier. The last column is part of the new prisoner total.

| Battle and army | Dead before | Dead now | Prisoners before | Prisoners now | Of whom surrendered |
|---|---:|---:|---:|---:|---:|
| Pydna, Macedonia | 12,021 | 7,106 | 5,610 | 10,525 | 8,645 |
| Pydna, Rome | 436 | 277 | 93 | 252 | 245 |
| Zama, Carthage | 9,232 | 3,396 | 4,077 | 9,913 | 9,744 |
| Zama, Rome | 143 | 143 | 0 | 0 | 0 |
| Thermopylae, Greeks | 530 | 480 | 527 | 577 | 477 |
| Thermopylae, Persians | 231 | 231 | 1 | 1 | 0 |

All 177 sampled formation records, 3,184 non-surrender events and 82 spontaneous surrender times matched. The winners, wounds, dispersal and total losses stayed the same. The Thebans already obeyed a conditional surrender order. Their surrender now appears in the event log too.

| Battle | v3.3 score | v3.4 score | Main change |
|---|---:|---:|---|
| Pydna | 87.30 | 87.07 | The Macedonian prisoner check passes. The Agema and Macedonian death checks lose credit. |
| Zama | 71.68 | 71.79 | The death ratio improves from 64.55 to 23.74. Two checks on Carthaginian deaths lose credit. |
| Thermopylae | 83.43 | 83.30 | About 50 Thespians previously classed as dead now count as prisoners. Both the contingent and Greek death checks lose credit. |

These figures explain a change in accounting and measurement. Use separate score baselines by version. The scores do not estimate the probability that a reconstruction is accurate.

## Historical controls

At [Thermopylae](../grading/thermopylae.md) all 400 Thebans surrender at 09:28:10 after the Persians take the Greek rear. The previous grade B allocation of 0.866 points is preserved. The command follows a conditional script, and its absence from late melee is a consequence. This run still misses the sequence of events. Leonidas falls at 11:01:16, over 93 minutes later.

At [Cowpens](../grading/cowpens.md) the grade C check asks if any of the 71st surrender. The account does not justify a precise number or a time. The battalion has no surrender order. Across seeds 1–4, **zero of four** runs reproduce this surrender, even though the Americans win three. The British average 39.74 prisoners, comprising 34.49 surrendered and 5.25 taken in pursuit. Only the light infantry and 7th Foot surrender. The broader prisoner claim remains separate.

Six of the twelve company runs in the 71st break. In three seeds one steady company appears to follow routed riflemen off the north edge. The next test should trace the pursuit and its recall, contact with Howard and the remaining paths of retreat. A higher universal surrender probability would obscure which formations were actually in a position to yield.

## Verification and remaining limits

The first seed of each of the 15 battles averaged 74.64 points. Pydna and Pharsalus reached 85. The independent weight audit reproduced the run scores. No stock battle had an undefined loss ratio in this sweep.

The 61 small scenarios ran on seeds 1–4. Two exposed undefined ratios. In `enfilade_vs_frontal` the comparison group took no casualties in all four seeds. Dividing by an invented loss of one had awarded full credit. The scenario now scores 71.95 instead of 91.95. `mollwitz_firefight` also lacks a denominator and already failed the check. Both need a separate investigation of the observations underlying the comparison.

All 259 runs had zero hard physical violations. This does not rule out crowding inside formations, which is a separate diagnostic. The ordinary Rust suite skips a longer multi-seed test with additional engine settings. The web tests use the compiled WASM engine and inspect the data sent to the renderer. In a 900-man surrender, both close-up and overview now remove every surrendered figure on the first tick and add no fallen markers.

## Reproduction

Run each comparison from its own revision. For the paired traces use `pydna`, `zama` and `thermopylae` in place of the battle name.

```sh
cargo build --profile fastrel -p battlesim-cli
target/fastrel/battlesim run scenarios/pydna.json --seed 1 --inv \
  --snap /tmp/pydna.snap --snap-every 300 --eval-json /tmp/pydna.json
BSIM_EVAL_INV=1 RAYON_NUM_THREADS=2 target/fastrel/battlesim eval \
  scenarios/cowpens.json --runs 4 --json > /tmp/cowpens.json
python3 scripts/analysis/weight_audit.py /tmp/cowpens.json
```
