# The commander-in-chief's household, the rumour of his death, and the rally re-tested

Tag pl_. Follows rally_report.md (b3c4142). That report found that every Norman army break at Hastings followed
William's death in the front rank of the infantry fighting at the wall. Three items:
1. a sourced hazard for a commander-in-chief inside his household;
2. the rumour of his death as an event separate from his death;
3. a re-test of `chief_rally_k` and of the break latch.

All three switches land at 0.

## 1. The household shield (`chief_shield_k`)

### Derivation

A commander-in-chief is not a front-rank file. His household interposes shields and bodies, so only a share `s` of
the blows and missiles that would reach a front-rank man of his body reach him. William had three horses killed
under him and lived.

`s` is derived from two per-battle death chances, both under the engine's own hazard law:

    s = ln(1 - P_w) / ln(1 - P_f)

- **P_w = 4/58 = 0.069.** The share of winning commanders-in-chief killed in the pre-gunpowder battles of
  leader_risk.md section 3: the 31 ancient and 27 medieval battles compiled there from the standard accounts.
  The four are Callimachus, Brasidas, Epaminondas and Murad I.
- **P_f.** The per-battle death chance of an unshielded leader in a winning front rank:
  - victors lose about 5% dead (Krentz, GRBS 26, 1985, via rout_pursuit.md);
  - melee losses fall about 4x on the fighting ranks (leader_risk.md section 2, the 8-deep phalanx with 2 fighting
    ranks);
  - the officer ratio is `leader_risk_k`, 1.4.
  - So P_f = 1 - (1 - 0.2)^1.4 = 0.27, which gives **s = 0.23**.

The code computes `s` from these inputs (combat.rs, the leader-risk hit probability). It is not stored as a constant.

The shield applies only to the commander-in-chief, and only while the body he is with is not in flight. Once it
flees, the ring round him goes with it (Harold at the end; Paullus, Livy 22.49).

### Checks against the other commanders

8 seeds per battle, base against `chief_shield_k`:

| commander | should | base | shield |
|---|---|---|---|
| William | live | 50% live | 62.5% |
| Harold | die | 12.5% killed | 0% |
| Leonidas | die | 37.5% killed | 25% |
| Alexander (Gaugamela, Hydaspes) | live | 100% | 100% |
| Caesar | live | 100% | 100% |
| Hannibal (Cannae, Zama) | live | 100% | 100% |
| Epaminondas (Leuctra) | live | 87.5% | 75% |
| Philip V | live | 37.5% | 50% |

Darius has no leader checkpoint, and his body was not hit in these runs. The shield never acts for Alexander,
Caesar, Hannibal or Darius: the engine does not put them in a hand fight.

**Hastings at 24 seeds:**

| | base | shield |
|---|---|---|
| `william_lives` | 29% | 50% |
| Norman wins | 10 | 13 |
| battle fidelity | 64.6 | 62.8 |

Most of the fidelity loss is `harold_killed`, 4% -> 0%.

**Where William's hazard is now** (Hastings seeds 1-5, with the shield; summed hit probability per seed 0.79):

| source | per seed |
|---|---|
| front melee, his body steady | 0.23 |
| melee, his body wavering | 0.20 |
| pursuit, his body routing (unshielded) | 0.14 |
| melee with his body taken in flank | 0.15 |
| the rest (shaken bodies, missiles, impact) | about 0.08 |

A version that also dropped the shield for wavering or flanked bodies did worse (`william_lives` 37.5% at 8 seeds).
That condition was reverted.

**William is still posted on a foot body.** He leads from the front, so the engine places him on the centre body
nearest the enemy, which is now the Norman infantry. Being on a foot body, he cannot ride out of its rout
(`leader_stay_k` treats a front leader on a foot body as on foot), so he goes with its fugitives. A rider in a foot
body's rout gets away (`leader_ride_k`; Philip at Cynoscephalae). This placement is the largest remaining term and is
not changed here.

### Why one shield does not fit both sides

The same derivation for a losing army's commander-in-chief gives a weaker shield:
- losers lose about 14% dead (Krentz), so a front-rank file has about a 0.45-0.55 chance of dying;
- defeated commanders-in-chief died in about 40% of battles (leader_risk.md section 3);
- so s_lose = ln(0.6) / ln(0.45) = 0.64.

The household protects a winner far better than a loser. The deaths on the losing side (Leonidas, Cleombrotus,
Harold) come while the household is being overwhelmed, before their bodies flee. A single `s` therefore spares
losers who should die: Harold and Cleombrotus. This is the pod result below.

### Pod A/B, 4 seeds

**-12.3**, unclear at threshold 40. Only four battles change:

| battle | change |
|---|---|
| Hastings | -5.9 |
| Leuctra | -7.1 (Cleombrotus spared) |
| Cynoscephalae | +0.5 |
| Agincourt | +0.2 |

**8 seeds.** Seeds 5-8 alone gave -14.5 (Leuctra -8.2, Hastings -3.3, Cynoscephalae -1.4, Thermopylae -1.4), so the
8-seed sum is about -13.4 against a threshold of 28. Leuctra loses in both halves.

**Not adopted.** A sourced version needs the household's protection to depend on whether the household holds the
fight round him (winning or losing the press), not on a single share.

## 2. The rumour of his death (`chief_rumour_k`)

When the commander-in-chief is struck down but not killed (wounded):
- his army believes him dead;
- it takes the news of his death (`leader_lost_shock` at the killed size);
- its break threshold drops as for a dead chief (army_phase `resolve` 0.6).

This lasts until he shows himself: alive, and with a body of his army that is not in hand contact, where its men
can see him. Sources: WP II.17 [V, translation]: "The Normans believed that their duke and lord had fallen ...
Baring his head and lifting his helmet, he cried, Look at me". The Malli town, Arrian 6.12-13 [S].

The rule is general: any commander-in-chief, any battle.

**At Hastings it rarely acts.** In seeds 1-4 William was killed outright by his first hit (the melee `kill_frac`) or
never hit, so no rumour started. It acts only through a wound.

WP's rumour started from a fall, his horse killed under him, not from a wound. The engine has no "horse killed under
him" event. The shield's interposed blows are the natural place for one, but none is modelled.

**Not gated on the pod:** it was cancelled behind the queue. It lands at 0.

## 3. `chief_rally_k` and the break latch, re-tested

`chief_rally_k` (rally_report.md), with the shield and the rumour, Hastings 24 seeds:

| config | `william_lives` | Norman wins | fidelity |
|---|---|---|---|
| base | 29% | 10 | 64.6 |
| shield | 50% | 13 | 62.8 |
| shield + rumour | 62.5% | 14 | 63.0 |
| shield + rumour + rally | **75%** | **18** | **65.1** |

With the commander-in-chief's exposure brought down, the rally now does what WP describes. William lives, and the
Norman army no longer breaks in the seeds where he would have rallied it. Norman wins rise from 10 to 18 of 24.

The fidelity barely moves, because the leader aspect also scores Harold, Gyrth and Leofwine, who are almost never
killed (0-8%). That is the English collapse at dusk, which the engine does not produce (what remains, item 4).

**Pod A/B, all three together against all off, 4 seeds: -16.1** (threshold 40, unclear):

| battle | change |
|---|---|
| Cynoscephalae | -6.7 |
| Hastings | -5.3 (seeds 1-4; +0.5 over the 24 seeds above) |
| Leuctra | -1.9 |
| Agincourt | -1.2 |
| Hydaspes | -0.9 |
| Gaugamela | -0.1 |

Further stages were left queued. Cynoscephalae is the rally's problem: Philip rallies his broken left, which goes back
into the fight (rally_report.md). Leuctra is the shield sparing Cleombrotus.

**Not adopted:** all three switches land at 0.

**The latch.** The army breaks after 180 s over its threshold; a routing body may rally only after 300 s. When the
commander-in-chief is present, `chief_rally_k` already lifts the 300 s for the body he is with. So the mismatch only
matters without him, and there the rally gate is the sourced one: the men run until they feel safe. No Hastings seed
breaks with William alive and present at a rout. No latch change is made.

## What remains

1. **Household protection that depends on the state of the fight round him.** It should be strong for a winner and
   weak for a loser being overwhelmed. Sources to read: Barley 2012 pp. 62-70 on generals targeted in defeat.
2. **William's post.** He should be with the horse (WP; the Tapestry), and a mounted chief in a foot body's rout
   should ride clear.
3. **A "horse killed under him" event** as the start of the rumour.
4. **Harold's death** comes only with the English collapse at dusk, which the engine rarely produces.
