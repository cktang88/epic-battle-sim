# Hastings deep dive

Patch: `/tmp/claude-0/hast.diff`. It was made against HEAD 53f5228 and is not committed. It adds four new Tuning switches, all off by default. With the switches off the results are bit-identical: every pod base run in the A/Bs reproduced `hast_base` exactly.

## Baseline

| measure | value |
|---|---|
| Pod, 4 seeds | 70.4 |
| Local, seeds 1-24 | 72.2 |
| Local, seeds 101-124 | 70.4 |

The outcome has two modes, and both are wrong in time.

- **Normans win (about 85% of runs).** The English army breaks at 11:30-13:00 (seeds 1-8: 11:38, 11:54, 12:15, 12:40, 12:47, 12:59). History has the line holding all day and breaking at dusk.
- **Normans lose.** The Norman army breaks at 12:39-16:15.

Other mismatches:
- Norman losses are 2.5-4%, against about 25% historically.
- Harold falls at about 11:00-13:00, or survives.
- Melee is almost bloodless: 46-61 English melee casualties in a whole day, at 0.0004-0.0008 per engaged man per minute.

## Root causes found (first divergence first)

1. **Shield-wall blocks pivot out of the line (09:05-10:30).** This is the largest cause. In Hold, a block turns its goal_facing toward any enemy within 250 m (tactics.rs, the hold re-facing; movement.rs turns it toward its target). Fyrd blocks pivot 20-70 degrees:
   - toward Norman archers approaching at 220 m (seed 3: E4 turns from -180 to -159 at 09:05);
   - toward bodies fighting the block next to them.

   The Normans standing in front of the neighbouring block then count as flank or rear threats. One trace (seed 4, Fyrd E4, 10:04-10:26):
   - The block faced -110 to -157 against an enemy 44 m east and 22 m south of it, which was in contact with E5. The threat was rated asp=Rear.
   - Flank drain was 0.08 per minute.
   - Morale fell from 0.89 to 0.43 while only 1 man was lost.
   - The block then broke before a cavalry charge with p_break 1.46 on a "Flank" aspect.

   Flank threat is the largest English morale drain before routs (31-32%, seeds 3 and 4). Break-before-contact by cavalry accounts for about 40% of English routs before the army breaks (3-9 per seed). The same pivot exposed fyrd flanks to arrows: shield factor 0.35 on the flank, and W1 lost 26% of its men in 25 minutes.
2. **Leader death is the trigger of collapse on both sides.**
   - When the English break, Harold is killed in the pursuit after the housecarls rout, and the army then breaks within 3-30 minutes.
   - Every Norman army break in seeds 101-124 (seeds 116, 117 and 120) follows William's death (at 10:48, 13:36 and 11:11). His risk is summed over every body whose footprint he is within 25 m of: up to 15 bodies, a cumulative p of 0.16-0.37 per day.
3. **Archers shoot out in 50 minutes.** They fire 3 loads at 6 shots per minute (ammo 3.00 at 08:50, 0 by 09:50). After that, under an order to shoot, they walk into the shield wall (melee at 11:20, rout at 11:50). The scripted 15:30 "shoot high" order then has no arrows.
4. **The knights never fight.** There were 125 charge refusals in a day, and the knights stayed at 592-600 men all day. This, together with the global melee calibration, is why Norman losses are about 3% instead of 25%. I did not fix it: it needs a halted-cavalry melee model that would affect every battle.
5. **Minor:** the rear levy attacks through its own line on its own initiative (obedience is not set). Its fugitives then stay stuck inside Housecarls 1 for about 10 minutes and drain its cohesion from 1.0 to 0 (seed 7).

## Switches (all default off) and A/B results on the whole suite

The real-battle sum is the total over the 15 real battles.

| switch | Hastings | real-battle sum | verdict |
|---|---|---|---|
| `hold_line_k=1` (no block in a line pivots) | +2.0 | -23.0 at 4 seeds (Pydna -6.8, Marathon -6.3, Cynoscephalae -6.0) | dropped |
| `hold_line_k=2`, first version (keeps facing only toward an enemy in front of the block plus its neighbours) | +7.4 | **-18.0 at 8 seeds: WORSE** (Agincourt -6.8, Cannae -6.8) | refined |
| **`hold_line_k=2`, final version (also exempts foot that shoots beyond charge reach)** | **+4.2 at 16 seeds** (72.2 to 76.3); **+2.0 at 24** (72.2 to 74.2) | +5.8 at 4 seeds, -1.7 at 8, -1.2 at 16, **-4.7 at 24: UNCLEAR** (threshold ±10; Cannae -5.5, Cynoscephalae -1.9, Pharsalus +1.6) | not adopted |
| `cav_era_k=0.35` (pre-gunpowder heavy foot, x0.35 on break-before-contact by cavalry), all aspects | +7.5 | -10.4 at 4 seeds (Cannae -10.4) | dropped |
| `cav_era_k=0.35`, front only | -0.7 | -16.9 at 4 seeds (Cannae -6.4, Cynoscephalae -5.8, Gaugamela -3.5) | dropped |
| `bow_empty_k=1` (bowmen with empty quivers stand off instead of closing) | -0.9 | -0.5 at 4 seeds | neutral; more realistic, no score effect |
| `bow_empty_k>=2` (also refills one load after v minutes idle more than 100 m from the enemy) | +0.7 at 16 local seeds with v=30 (72.9 with `cav_era_k`) | not run on the pod | the late archery is restored, but the English break early again |
| `leader_one_el=1` (a leader shares the risk only of the body nearest him) | +7.3 | **-27.9 at 4 seeds: WORSE** (Agincourt -16.3, Cannae -9.1, Hydaspes -8.1) | dropped |

Notes on the table:
- For the final `hold_line_k=2`, the 4-seed pod run on Hastings gave 70.4 to 83.0. Local runs over 48 seeds gave 71.3 to 74.1.
- The `leader_one_el` result suggests `leader_exposure` was calibrated with the over-count included. A fix would raise the per-body exposure at the same time.

Locally, the combination `hold_line_k` (version 1) plus front-only `cav_era_k` gives the historical sequence in about a third of seeds:
- The wall holds all day.
- The housecarls rout at 16:39 and Harold dies at 16:44.
- The English break at 17:08, and Norman losses are 12-15%.

The other seeds end in a draw.

## Scenario-only tries (judged on Hastings, 16 seeds); neither is in the patch

- **English pursuit doctrine.** The scenario sets English pursuit to "never" for the whole army. The conduct doc (§4.4-4.5, §5) says the fyrd should be allowed to pursue, as Poitiers (Gesta II.17-19) and the Carmen describe. I changed the doctrine to "never" for the housecarls only. Result: 71.6 against 72.2, no gain.
- **Levy leader** given obedience 0.9 and initiative 0.15, like the other English leaders. Result: 72.1, no gain.

## Recommendation

Adopt nothing yet.

- `hold_line_k=2` targets the largest Hastings divergence, but its measured gain is small: Hastings +2.0 over 24 seeds on the pod (+4.2 over 16).
- Across the suite it is neutral to slightly negative, at -4.7 over 24 seeds (within the ±10 noise threshold), mainly because of Cannae (-5.5). The Cannae crescent is also a hand-to-hand holding line, and it seems to depend on blocks turning toward Romans at the junctions.

Next steps:
1. Find out why Cannae depends on that turning before adopting `hold_line_k`.
2. Pair `leader_one_el` with a higher per-body exposure, so the total leader risk is not reduced.
3. Model cavalry fighting at the halt against a wall, which addresses Norman losses.

Research for this dive came from `docs/research/conduct/hastings.md` (Poitiers, the Carmen, the Anglo-Saxon Chronicle, Gravett, Lawson). No subagent tool was available.
