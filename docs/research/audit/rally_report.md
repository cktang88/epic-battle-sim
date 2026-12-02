# A commander rallying his own fugitives; halt_feed_k adopted

Tag pl_. Follows passage_report.md (045b533). Once the archer jam was gone, Hastings appeared to turn on the Norman
army breaking in the first full assault, with nothing to model William's rally of the fugitives (WP II.17). Two items
were asked for:
1. a general commander's-rally rule, with a check on how the army break latches;
2. a trace of the idle_off rise that held `halt_feed_k` back.

## 1. Commander's rally (`chief_rally_k`, lands at 0)

### Sources

- **William of Poitiers, Gesta Guillelmi II.17** [V, translation on penelope.uchicago.edu/~grout, from the
  Gesta]: "The Normans believed that their duke and lord had fallen"; he "rushed towards them, met them as they
  fled and halted them ... Baring his head and lifting his helmet, he cried, 'Look at me. I am alive, and with
  God's help I will conquer.'"
- **Plutarch, Sulla 21.2** [V, LacusCurtius]: at Orchomenus Sulla "threw himself from his horse, seized an ensign,
  and pushed his way through the fugitives against the enemy ... The fugitives rallied at these words".
- **Caesar, BG 2.25** [V, LacusCurtius]: at the Sambre, "taking therefore a shield from a soldier of the rearmost
  ranks ... calling on the centurions by name"; "his coming brought hope to the troops and renewed their spirit".
- **Bayeux Tapestry**, "Hic est dux Wilelm" [S].

### How the engine handles it today

- **Rally gate.** A routing body may rally only after it has run `rally_min_s` (300 s) and has no enemy within
  `rally_clear_m` (400 m). The rate is then `rally_base` x the leader's aura x officers x quality.
- **Army break latch.** The army breaks once its lost-or-fleeing share has stayed above its threshold for 180 s.
  The break is final (`sides[s].broken`; army_phase skips a broken side), and a general retreat is ordered.
- **Interaction.** The rally gate's 300 s is longer than the break's 180 s. So fugitives cannot rally in time to
  stop a break the commander is present for. This is the latent latch problem the coordinator asked about.

### The mechanism

`chief_rally_k`, in command.rs (`chief_rally_target`, `update_leaders`) and morale.rs (the rally gate):

- **Who rides.** The commander-in-chief. He must be alive, not fled, leading from the front (`leads_from_front`;
  one who directs from his post, like Xerxes on his throne, does not), and his army must not have broken.
- **Where he rides.** At the gallop, to the nearest routing body of his army that is:
  - not light troops;
  - within his presence radius (the aura radius: 300 m before gunpowder, 450 m after);
  - not with the pursuers on it (enemy within 30 m, the `leader_stay_k` distance).
- **What it does.** A routing body he is with (`leader_with`) may rally at the ordinary rate without first running
  `rally_min_s` or getting clear of the enemy. It must not be in hand contact.
- There are no new constants.

### Results

- **Pod A/B, first version** (no radius, no leads-from-front condition): **WORSE**, -50.2 at 4 seeds. Zama -16.5
  (Hannibal galloped into his routed horse and was killed at 07:11), Thermopylae -7.7, Cowpens -7.1, Cannae -6.1.
- **Local, 8 seeds, final version:**

| battle | base | `chief_rally_k` | change |
|---|---|---|---|
| Zama | 80.0 | 80.0 | 0 |
| Thermopylae | 79.4 | 78.5 | -0.9 |
| Cowpens | 73.9 | 73.9 | 0 |
| Hastings | 61.8 | 60.6 | -1.2 |
| Leuctra | 65.8 | 61.9 | -3.9 |
| Cynoscephalae | 80.2 | 71.9 | -8.3 |

  The rallies do happen. Hastings seeds 1, 2 and 5 show 8-14 Norman rallies between 10:30 and 12:00. But the score
  does not improve anywhere.
- **Not adopted:** the switch stays 0.

### Root cause at Hastings: William's death, not the latch

Over seeds 1-8 at the current defaults:
- the Norman army breaks in seeds 3, 4, 6 and 7;
- in every one of them William had been killed first (09:59-12:13);
- the army breaks 5-35 minutes after his death;
- in no seed does it break with him alive.

The commander-in-chief's death drops the army's resolve from 0.85 + 0.3 x courage (1.13) to 0.6 (morale.rs
army_phase), which halves the break threshold.

William dies in about half of the seeds (`william_lives` 50% at 8 seeds). Seed 3 shows how:
- He is placed (`with: centre`, leads from the front) on the centre body nearest the enemy, which is now the Norman
  infantry fighting at the wall.
- His summed hazard reaches 0.5 by 10:11. The terms are front-band melee of Norman infantry 4, 5 and 6 (0.37) and
  missiles (0.11), through leader_risk_report.md's model.
- `passage_report.md` (`screen_pass_k`) brought the infantry into contact, and this exposure rose with it. Before
  that, `william_lives` was 75%.

I tried a data change: William with his household knights (`with: nor_kn1`; WP's three horses killed under him,
the Tapestry). It does not lower his hazard, because the knights fight at the wall too. At 8 seeds `william_lives`
stays at 50%. It was not kept.

What would decide Hastings is in the leader-risk area, not the rally:
- a commander-in-chief's exposure in the front rank of a melee;
- the rumour of his death acting where the death itself does not happen (WP: "believed that their duke ... had
  fallen").

### What would make the rally a positive mechanism

- **Rally into the melee.** A rallied body goes back under its standing order and walks into the same fight.
  Cynoscephalae and Leuctra lose points this way (more losses, later breaks).
- **Reading the sources.** WP's, Sulla's and Caesar's fugitives turned and fought at once, so this may be right.
  If so, the drop is in the scoring of those battles, not in the rally.
- **The latch.** The gate mismatch above (300 s rally against 180 s break) is real. It never decided a Hastings
  seed, because William was always dead first. Re-test it once the commander's exposure is settled.

## 2. `halt_feed_k`: the idle_off rise traced (adopted)

The idle_off examples were taken from the realism audit, example by example, on the pod. Battles: Cannae, Zama,
Hydaspes, Gaugamela, Austerlitz and Pydna, seeds 1-4 each, base and `halt_feed_k` 1. Each example was set against
the run's `army_broken` time.

| | before the first army break | after it |
|---|---|---|
| base | 606 | 188 |
| `halt_feed_k` | 647 (+41) | 347 (+159) |

- **After the break.** 80% of the rise is idle bodies after an army has broken. Cannae alone goes from 35 to 188
  after the break, where the beaten Romans' and the victors' bodies stand idle at mixed facings.
- **Before the break.** The rise is 7%: Cannae 17 -> 26, Austerlitz 496 -> 517, Pydna 93 -> 104.

Earlier evidence (passage_report.md):
- inv 0 on 15 battles x seeds 1-4;
- pod A/B with `screen_pass_k` +0.6 at 16 seeds;
- local A/B alone -12.9 at 4 seeds (neutral);
- drift_idle 0;
- holes 88.6 -> 80.4 (better).

The face3 rise (14.4 -> 16.2%) was not traced example by example. The same mechanism (more contact, a smaller
denominator) applies.

**Re-gate on the current main (863e298):**
- pod A/B against `halt_feed_k` 0 (with `chief_rally_k` 0): +28.6 at 4 seeds, +15.6 at 8, **+14.7 at 16 seeds** (threshold 20): not WORSE;
- inv 0 on 15 battles x seeds 1-4 at the landed defaults (pod).

**Adopted:** default 1.

## Landing

| file | change |
|---|---|
| crates/sim/src/tuning.rs | `chief_rally_k` (0); `halt_feed_k` default 1 |
| crates/sim/src/command.rs | `chief_rally_target`; `update_leaders` rides the commander-in-chief to it |
| crates/sim/src/morale.rs | the routing body the commander-in-chief is with skips the rally gate's run and clear-ground conditions |

## What remains

1. **The commander-in-chief's exposure in a front-rank melee.** William is killed in half the Hastings seeds. A
   winning commander-in-chief was killed in about 4% of medieval battles (leader_risk.md). This now decides
   Hastings.
2. **The rumour of the commander's death** as a morale event distinct from his death (WP II.17).
3. **The rally gate (300 s) against the break persistence (180 s).** Re-test `chief_rally_k` once item 1 is
   settled.
4. **The face3 rise** under `halt_feed_k`.
