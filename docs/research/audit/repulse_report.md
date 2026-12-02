# A beaten-off assault falls back and comes again (`repulse_k`), and why Hastings ends by mid-afternoon

Tag pl_. This follows leader_post_report.md.

## 1. The trace: why the English never collapse at dusk

The trace covers 16 seeds of Hastings on main (baea041), read from the event logs.

- **The Normans break in 10 of 16.**
  - In 4 of them (seeds 2, 9, 10, 15) William is killed at 10:41-12:40 and the army breaks within 3 minutes.
  - In the rest (seeds 1, 3, 4, 12, 14, 16) the army breaks at 13:55-14:53 at 43-54% lost or fleeing, with only about
    6% dead. In seed 1 (`BSIM_DEBUG_ARMY=cmd`) the bad share grows steadily from 0.23 at 11:10 to 0.43 at 14:47: the
    Breton foot is wholly routed (326/326) and the Franco-Flemish foot and horse pile up. The break threshold falls
    from 0.59 to 0.42 as the reserve is used. A feigned flight is not counted (`!e.feigning`): what counts is the
    foot's routs.
- **The English break in 6 of 16, five of them at 11:05-14:12,** from fyrd blocks that rout and then give themselves up.
  Harold dies after the break, in 3 of those 5 (seeds 5, 7, 13; seed 11 is 41 min after).
- **Only seed 8 has the historical sequence:** both armies stand at 16:00, Harold falls at 16:03 and the English break
  at 16:06. When the fight lasts to evening, the existing chief's-death rule gives the collapse William of Poitiers
  describes.
- **The commander's rally on (`chief_rally_k`)** does not carry the day to dusk. The breaks still fall at 11:16-16:28,
  and William is killed in 4 of 16 runs while riding to rally.

So Harold is rarely killed because the battle is over by about 14:50, not because the wall cannot dissolve at evening.

**Sources for the end of the day.**
- William of Poitiers II.21-23 (dot-domesday extracts) [V]: "The English began to weaken"; "The Normans shot,
  smote and pierced"; then the flight.
- Carmen ll.557-562 [V]: "It was evening ... when God made the duke the victor".
- William of Malmesbury, Gesta Regum III.242-243 [V]: Harold fell "his brain pierced by an arrow"; "the flight of the
  English ceased not until night".
- Henry of Huntingdon VI.30 [V, written about 1130, a late tradition]: "struck in the eye"; "a host of knights broke
  through and killed the wounded king".
- The fuller "those who remained were almost exhausted" is known here only from a secondary paraphrase [S].

## 2. The repulse (`repulse_k`)

**What the engine did before.** Foot whose fighting ranks fell below the rout threshold routed, whatever the
circumstances. Only horse had a recoil (combat.rs: cavalry in a static melee against formed foot). A rout counts
towards the army break, spreads contagion and rallies only 400 m clear of the enemy after 300 s.

**The rule.** A foot body that is assaulting (Attack mode) and whose fighting ranks lose heart (front morale below the
rout threshold) falls back under control instead of routing, when all of these hold:
- its order holds: cohesion at least 0.1 and its rear ranks not melted away (the other two rout conditions);
- it has lost less than a quarter of its men (0.25, the low bound of morale_cohesion.md 8's 25-40% at which a front
  breaks);
- nothing threatens its flank or rear;
- the enemy before it holds its ground: every body in contact with it, and the nearest enemy, is in Hold mode, is not
  horse, chariots or elephants, and is not charging or pursuing.

**What it does.**
- It walks back (the withdraw pace) to the rally distance from the enemy (`rally_clear_m`, the distance the rally rule
  already uses).
- It is marked `feigning`, so on the way it is not counted as fleeing in the army break, does not spread contagion and
  fights as a formed body if it is struck.
- Once clear, its officers re-form it through the existing rally path (Rallying for 120-300 s). Under `rally_k` it then
  holds until steady and goes back under its standing order: it comes again.
- If an enemy that is not holding (a pursuer) comes into hand contact with it on the way, the recoil becomes a rout.
- It does not re-form on a formed friend's ground; it steps on back until it has room. The first version did re-form
  there, which showed in `inv` as two friend overlaps at Cannae seed 1, onset `rally`.

**Sources.**
- William of Poitiers II.21 [V, extract]: the Normans attack "with sallies and different movements" while the English
  endure "as though fixed to the earth".
- Herodotus 7.210-211 (Godley) [V via circ_thermopylae_report.md]: the Medes, then the Immortals, attack again and
  again and draw off.
- The French assaults on Hougoumont, beaten back and renewed through the day [S].

## Results

**Hastings, seed 1.** routs (both sides) fall from 75 to 24, and the Normans no longer break. The English now break
earlier, at 11:36: fyrd blocks rout after a median 39 minutes of melee at about 12% loss. Their drain before routing
is fatigue 33%, losses 19%, unanswered fire 18% and push 16%.

**Hastings, 4 seeds (local).** Norman wins 7 -> 11 of 16, fidelity 65.1 -> 62.9. en_breaks now falls at a median of
11:53, so the English noon collapse is what is left.

**The front rank's fatigue.** Fyrd (western shires) 1 in seed 1:
- the front band's fatigue goes from 0.18 to 0.84 in the first 20 minutes of melee (09:55-10:15) and stays there;
- through the morale target (`fat_in_target`), front morale falls from 0.90 to 0.40 by 10:45 at 10% loss;
- it routs at 10:49.

The fyrd surrenders that follow ("cut off and spent") come after these routs: the routed body has Norman horse within
100 m (the `cav` term), or a body at the east end of the line is wavering with contacts on two sides (the hemmed rule).
A body in a contiguous wall, struck only in front, is neither cut off nor hemmed. The surrender is downstream; the
front-rank fatigue is the cause.

## Gate

**Pod A/B** (`repulse_k` 1 against 0):

| seeds | real-battle sum delta | threshold | verdict |
|---|---|---|---|
| 4 | -5.3 | 40 | unclear |
| 8 | -3.0 | 28 | unclear |
| 16 | +0.2 | 20 | unclear (not worse): adopted |

- **Per battle at 16 seeds:** Zama +1.0, Austerlitz +0.6, Agincourt +0.4, Cannae +0.2, Gaugamela +0.1, Waterloo -0.1,
  Thermopylae -0.5, Pharsalus -0.5, Leuctra -0.5, Hastings -0.6. The rest are +0.0.
- **Hastings loses** because the English now collapse at noon (section "Results").
- **The first version** (re-forming on a friend's ground) gave -7.9/-4.2/-0.5 at 4/8/16 seeds. At Waterloo (8 seeds,
  pod) its phys_overlap fell 1.00 -> 0.94 and k_hougoumont_day 0.30 -> 0.11. That version was not adopted.
- **Invariants:** inv 0 on 15 battles x seeds 1-4 (pod, 60 runs).
- **Realism audit** (15 x 4, snapshots every 300 s): drift 0.19 -> 0.19, drift_idle 0 -> 0, idle_off 0.50 -> 0.49,
  face3_pct 20.5 -> 20.3, holes 1.22 -> 1.26.

## What remains

1. **The English front rank tires too fast.** Fatigue goes 0.18 -> 0.84 in 20 minutes of melee, and through the morale
   target it breaks fyrd blocks at noon at about 12% loss. Next: check the melee exertion rate and whether a shield
   wall's ranks relieve the front (combat_exertion.md; melee_tempo_medieval.md on bouts and pauses).
2. **Fyrd surrender ("cut off and spent")** follows those routs (horse within 100 m of foot fugitives; the east end of
   the line hemmed in). A contiguous wall struck only in front is not counted cut off. It should fall away with item 1.
3. **William is still killed in about a quarter of runs** before 12:45 (4 of 16 on main), with the army breaking within
   3 minutes.
