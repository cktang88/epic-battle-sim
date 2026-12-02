# The commander-in-chief's household by the state of the press, his post on horseback, and his horse killed under him

Tag pl_. Follows leader_shield_report.md (84f2b7e). That report found that a single household shield share cannot
fit both a winner's and a loser's commander-in-chief. Two follow-ups:
1. a shield that depends on whether the household holds the press;
2. the mounted commander's post and his "horse killed under him".

All four switches were then re-gated together on the pod.

## 1. One law, two bounds, read from the body he is with

The shield is the share `s` of the blows and missiles that would reach a front-rank man of his body and do reach
him. It comes from one law, applied to each side's own figures:

    s = ln(1 - P_cinc) / ln(1 - P_file),   P_file = 1 - (1 - 4 x dead)^leader_risk_k

| | P_cinc (C-in-C killed, leader_risk.md section 3, pre-gunpowder) | dead (Krentz 1985) | P_file | s |
|---|---|---|---|---|
| winners | 4/58 = 0.069 | 0.05 | 0.27 | **s_hold = 0.23** |
| losers | 24/58 = 0.41 | 0.14 | 0.68 | **s_over = 0.47** |

The 0.64 in leader_shield_report.md was a rougher estimate. The same law on the losers' own figures gives 0.47.

`s` runs from `s_hold` to `s_over` with how far the household is overwhelmed, `o` in [0, 1]. `o` is read from the
body he is with, not from which side is winning the battle:
- **Morale:** `o_m = (th_shaken - morale) / (th_shaken - th_waver)`, clamped to [0, 1]. It is 0 at the shaken
  threshold and above, and 1 at the wavering threshold.
- **Push balance:** `o_p = 2 x recv / (recv + out) - 1`, clamped to [0, 1]. It is 0 in an even shove or one being
  won, and 1 when the body is losing the whole of it.
- **Wavering or in flight:** `o = 1`.
- Otherwise `o = max(o_m, o_p)`.

There is no new constant. The bounds are the two derived shares, and the readings use the engine's own morale
thresholds and press tallies.

## 2. The post on horseback and the horse killed under him (`chief_post_k`)

- **The data field.** A scenario leader may be marked `mounted`. In the library only William is: three horses
  were killed under him (WP II.18 [S]), and the Bayeux Tapestry shows him mounted [S]. Harold stays on foot with the
  housecarls. Philip V is not marked: Polybius 18.22-27 [V] does not say whether he fought mounted. 18.26.7 has him
  retire "with a small number of horse and foot", which is his escort, not his own mount.
- **The post.** A mounted commander who leads from the front is posted on the body nearest the enemy among the
  mounted bodies of his post, where it has any. William is still with `centre`, but now among its knights.
- **Riding clear.** In a routing body he rides clear as a rider does (`leader_ride_k`), and is not held in the foot's
  rout.
- **His horse killed under him.** A blow that reaches him unshielded but not shielded (`p <= u < p_unshielded`, on
  the same draw) is taken by his household and horse. For a mounted commander-in-chief it kills his horse under him
  (event `horse_killed`). With `chief_rumour_k`, his army then believes him dead.
- **The correction (`chief_rumour_k`, revised).** When he shows himself (alive, with a body out of hand contact),
  the news that he lives undoes the news that he fell, for the men still in the ranks. This uses the same sizes as
  the shock of the chief's fall, reversed: morale +0.3 x (1.3 - 0.6q), cohesion +0.12, demoralisation -0.45. He is
  in command again. Source: WP II.17, "Look at me. I am alive".
- **Why the correction matters.** Without it, every horse killed left the full shock of a dead chief on the army.
  Norman wins fell to 6 of 24 seeds.

## Results

**Hastings, 24 seeds (local):**

| config | `william_lives` | Norman wins | fidelity |
|---|---|---|---|
| base | 29% | 10 | 64.6 |
| shield (single share), rumour, rally | 75% | 18 | 65.1 |
| all four, rumour not undone | 75% | 6 | 63.8 |
| shield (state), rally, post (no rumour) | 54% | 12 | 64.5 |
| **all four (state shield, post, rumour with correction, rally)** | **79%** | **12** | **66.0** |

**Cynoscephalae, 8 seeds (local), which switch costs it:**

| config | Macedonian wins (of 16 halves) | fidelity |
|---|---|---|
| base | 4 | 76.0 |
| all four | 7 | 70.8 |
| `chief_rally_k` alone | 7 | 70.7 |
| shield, rumour, post | 4 | 76.1 |

## Gate

**All four together** (pod `pl_four2`): -6.4 at 4 seeds and -6.3 at 8 seeds (threshold 28, unclear). The whole of
it is Cynoscephalae -9.3 at 8 seeds, and the table above shows that comes from `chief_rally_k` alone. Philip rallies
his broken bodies and the Macedonians win 7 of 16 runs instead of 4 (which wing he rallies is not traced). Polybius
18.26.7-8 (Paton, Loeb) [V] has the opposite: Philip "retired with a small number of horse and foot to a short distance
from the scene of action and remained to observe the whole scene". When the Romans reached the summits he "decided to
fly, collecting hastily as many Thracians and Macedonians as he could". He rallied survivors only after the battle, at
Gonni (18.27.2). He does not restore the fight. The rally switch stays 0. The 16-seed stage of
this run was cancelled.

**Shield (state), rumour (with correction) and post, without the rally** (pod `pl_three`):

| seeds | real-battle sum delta | threshold | verdict |
|---|---|---|---|
| 4 | -0.8 | 40 | unclear |
| 8 | -0.8 | 28 | unclear |
| 16 | -0.9 | 20 | unclear (not worse): adopted |

Per battle at 16 seeds: Zama +0.8, Gaugamela +0.6, Hastings +0.3, Cannae +0.1, Cynoscephalae +0.1, Leuctra -0.5,
Agincourt -0.6, Hydaspes -0.7, Thermopylae -1.0, and the rest +0.0.

**Adopted:** `chief_shield_k`, `chief_rumour_k` and `chief_post_k` default 1. `chief_rally_k` stays 0.

- **Invariants:** inv 0 on 15 battles x seeds 1-4 (60 runs: friend_ovl, friend_stuck, enemy_in, fug_in, cap_viol
  and leader_viol all 0).
- **Realism audit** (15 x 4, snapshots every 300 s): drift_idle 0.00 -> 0.00, idle_off 0.53 -> 0.51, holes
  1.30 -> 1.31.
  - face3_pct rises 20.1 -> 20.9. Most of the rise is Hastings (16.4 -> 25.1) and Agincourt (8.3 -> 11.6).
  - At Hastings the Norman army no longer breaks at William's death, so it stands longer on the slope with bodies
    off the nearest free enemy. Traced only to the battle, not body by body.

## What remains

1. **Harold, Gyrth and Leofwine** are almost never killed (0-8%). They died in the English collapse at dusk, which
   the engine rarely produces.
2. **Hastings gains little in fidelity** (+0.3 at 16 seeds) though William lives in 79% of runs (local 24 seeds).
   The Norman victory still needs the English collapse (item 1).
3. **Philip V's mount** at Cynoscephalae: Polybius 18.22-27 [V] is silent on it, so he is left unmarked.
4. **The commander's rally** (`chief_rally_k`, still 0) turns Cynoscephalae: Philip's broken bodies are restored, where Polybius 18.26.7-8 has him look on and then flee. A
   commander's rally of a beaten wing needs a limit the sources give before it can be used.
