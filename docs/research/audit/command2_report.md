# Command-level orders and conditions, round 2 (tag `co_`)

Area: command.rs (orders, conditions, relief, recall), with call-site hooks in tactics.rs (`pursuit_limit` and
the army-pursuit gate), movement.rs (`passing_lines`), morale.rs (`surrender_phase`), sim.rs (the tick) and the
CLI event list. A/B tests are pod runs over the 15 real battles at 4 seeds against one base suite with this
diff at the old defaults (`co_b4b`, main 01953f7), threshold ±40.

| switch | item | default | A/B (4 seeds, real-battle sum) | adopted |
|---|---|---|---|---|
| `recall_k` | 1, the pursuers come back | **1** | +0.7 (Waterloo +1.7, Cynoscephalae +1.9, Pharsalus -1.7) | **yes** |
| `reached_k` | 2, `reached` condition (Cowpens [7]) | **1** | +1.0 (Cowpens only) | **yes** |
| `relief_iv_k` | 3, relief into the interval beside F | **1** | **+12.3** (Cynoscephalae +6.1, Cannae +4.7, Pydna +2.5, Pharsalus +2.1, Zama -3.1) | **yes** |
| `relief_line_k` 2 with `relief_iv_k` | 3, sibling lines relieve unordered | 0 | 0.0 (-12.3 against `relief_iv_k` alone) | no |
| `cutoff_k` | 4, surrender of cut-off broken foot | **1** | local (pod down), on main c8aa2ce with the other three on, 4 seeds, the 5 battles it moved: Pharsalus 87.0 -> 86.7, Zama 72.6 -> 70.8, Thermopylae 75.4 -> 74.6, Cannae 73.0 -> 71.7, Waterloo 72.2 -> 71.8; sum **-4.6** (not WORSE) | **yes** |
| data | 5, Waterloo Picton 40 -> 37 m, Maitland 50 -> 38 m | - | -2.4 (Waterloo only) | **yes** |

All four together (`co_set4`, before the cut-off fixes below): **+7.8** (Cynoscephalae +4.6, Pydna +3.5, Cannae
+2.1, Austerlitz +1.0; Zama -3.3, Pharsalus -2.0). On main c8aa2ce, all four on against all four off, **local** (the pod went down), 4 seeds, the five battles they move most: Pharsalus 77.7 -> 86.7, Zama 69.2 -> 70.8, Cynoscephalae 52.5 -> 56.4, Pydna 77.2 -> 75.9, Cannae 67.7 -> 71.7; sum **+17.2**. The pod numbers above are from main 01953f7; `co_cut4c` and `co_set4c` were queued when the pod went down and never ran.

## 1. The pursuers come back (`recall_k`)

### Root cause
- At Zama (seeds 1-6) the Carthaginian army breaks at 08:36-09:07, before the cavalry fight is decided, and the
  veterans rout with it. The Roman horse then ride the off-map stream until dark (`pursuit_limit` is infinite
  for an army pursuit). No seed has a wing pursuit that could return.
- Nothing at the command level leads a pursuit back to the battle. A body that comes back from a pursuit rejoins
  its command's order, which is an attack on a quarry that no longer stands, so it holds where it is.

### Mechanism
1. **Pursuit limit while the enemy fights on.** A new per-side flag `fight_on` is set when a formed body of that
   side is in hand contact or in a lull of it. The pursuit of a beaten army runs until dark only once none of it
   still fights. Until then pursuers keep their normal limit (500 m ordered, 1800 m free). A pursuit run out to
   its limit does not restart (tactics.rs army-pursuit gate).
2. **Command-level recall** (`recall_pursuit`, command.rs, every 10 s). It applies to a mounted command whose
   bodies pursued. Once all of them are back (none pursuing, none off the map), and only if:
   - its quarry is beaten (`cmd_beaten_frac` >= 0.5, the compensation-inventory rule for "broke");
   - its horses are not blown (fatigue below 0.85, the pursuit's own stop);
   - its leader is alive and on the field,
   then the leader leads it against the nearest enemy command, other than the quarry, that is still fighting.
   If no enemy command is still fighting, the command keeps its standing order. Foot are not recalled: Scipio's
   recall of the hastati (Polybius 15.14.1-2) is a scripted order.
3. **Control.** Re-forming takes the leader's processing time (`set_order`: echelon, skill, caution) divided by
   his control, `skill x discipline x (1 - fatigue)`, where discipline is the bodies' own (it falls as their
   officers are lost). Examples:
   - Masinissa: 0.8 x 0.7 x ~0.8 = 0.45, back in about 3 min.
   - Laelius: 0.7 x 0.55 x ~0.8 = 0.31.
   - Ponsonby's Union Brigade: 0.45 x 0.22 (br_heavy_cav) x ~0.7 = 0.07, about 18 min. In that time Jacquinot's
     lancers are on them, as in Siborne.

### Sources
- Polybius 15.14.7-8 and Livy 30.35.1: Laelius and Masinissa, "having followed the beaten horse for a
  considerable distance", return and fall on Hannibal's rear.
- Xenophon, Hipparchicus ch. 5 (Dakyns, *The Cavalry General*, ch. V) [V]: "the best safeguard against failure in
  any attempt to enforce pursuit or conduct a retreat lies in a thorough knowledge of your horse's powers".
- Siborne, *The Waterloo Campaign* (5th ed. 1900) pp. 421-422 [V]: Somerset's brigade regained the position;
  Ponsonby's dragoons, "in a state of the utmost confusion and exhaustion", were cut up by Jacquinot's fresh
  lancers.
- Wellington to Hill, 18 June 1812, after Maguilla [S, via the Wikipedia article on Maguilla]: "the trick our
  officers of cavalry have acquired, of galloping at everything -- and then galloping back as fast as they
  galloped on the enemy".
- Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998), on rallying after the charge [S,
  not checked page by page].

### Checks
- **Zama, 6 local seeds** (before the control term): k_cav_rear passes 2 of 6 with recall, against 1 of 6 at base.
  The recall fires once to three times a run. The army breaks before the horse is free in most seeds; the
  cavalry fight itself is decided at 08:30-08:40, not 07:30 (`car_cav_l_routed` fails). Deciding it is the
  combat owner's job.
- **Negative tests:**
  - Cannae: the Numidians are not recalled; they ride down the fugitives (Polybius 3.116.6-8). Hasdrubal's heavy
    horse is recalled from its pursuit; Polybius 3.116.7-8 has him go on to the Roman rear. Correct.
  - Waterloo: the Union Brigade was recalled in seed 2 (Ponsonby alive) before the control term; it now takes
    about 18 min. No Rupert-style case exists in our set.

## 2. `reached`: a planned move has arrived (`reached_k`)

- **Mechanism.** New condition `reached {command, frac}`: the share of the command's men in formed bodies that
  received its current move or withdraw order and stand at the destination it gave them. A body counts once it
  is past every waypoint and within movement's own arrival distance (3 m) of its slot, or halted by a friend
  within its half-diagonal. An attack or hold order has no destination. With `reached_k` 0 the condition reads
  as `withdrawing`, so a scenario that uses it is bit-identical at the old default.
- **Cowpens [7].** New `sourced_when`: `reached howard 0.5` and the enemy within 27 m. Howard faced about when he
  had retired to the point Morgan chose, about 100 yd back (Howard's account, JAR; conduct 4.6), with the
  British coming on in disorder; the volley came at about 30 yd (NPS brochure; Babits, *A Devil of a Whipping*,
  1998).
- **Effect.** The about-face now comes 100-120 s after the retire order (seeds 1, 3, 4), against 10 s before.
  The withdraw target is 110 m back (100 yd = 91 m).
- **A/B.** +1.0 (Cowpens only).
- The same condition could give Pharsalus its "midway" halt (BC 3.93); not wired here.

## 3. Relief into the interval beside the front body (`relief_iv_k`)

### Root cause
pursuit_report.md §2 found three things:
- Caesar's lines are separate commands.
- The reliever counts as an obstacle in the relieved body's way back.
- The relief geometry brings R into F's own file. Even with `relief_pass_k` the two bodies then pass through
  each other: Pydna overlap 0.21 -> 0.67, and 203 friend-overlap pair-ticks at seed 1 at the defaults, which
  the invariant test was exempting as "relief".

### Mechanism (command.rs `relieve_lines`)
- **Bring-up.** When the relief is due (the doctrine relief after its latency, or the commander's ordered relief
  of a body held up behind F), R is sent into the interval beside F, at F's line. It takes the side it already
  stands on, else the other side. The slot must be free of every body, friend or enemy, by movement's contact
  clearance.
- **Side-step.** A reliever standing in F's own file first side-steps behind the interval, using a waypoint at
  its own line.
- **No interval, no relief.** No body passes through another's file.
- **Retirement.** Once R stands in the interval, F falls back straight to R's old line, and only if that strip is
  clear of formed friends. R then takes up its attack where it stands.
- **No exemption.** Under the switch, `passing_lines` no longer exempts a relieved body (movement.rs hook), so the
  invariant test counts every overlap.
- **Sources:** Livy 8.8.9-12; Polybius 15.9.7 and 18.30.6-8; Sabin, JRS 90 (2000) p. 15-16, the supporting line
  "up smoothly into the intervals"; Caesar BC 3.93-94, the second line relieving the first.

### Results
- **Invariants, seed 1, no relief exemption:** 0 friend-overlap pair-ticks at Pharsalus, Pydna, Zama and Cannae,
  with and without `relief_line_k` 2. Pydna was 203 at the defaults.
- **Reliefs per run:** Pharsalus 2 -> 11-13, Zama 5, Pydna 24-28.
- **A/B:** +12.3.
- **Sibling relief.** `relief_line_k` 2 (sibling lines of the same parent relieve without an order) is neutral
  against the base (0.0) but -12.3 against `relief_iv_k` alone, so it stays 0. The sibling relief that the
  parent orders is the commander's ordered relief, which already works across commands and now goes through the
  interval.

## 4. Surrender of cut-off broken foot (`cutoff_k`)

- **Root cause.** `surrender_phase` sees only the body's own line of flight (a body within 120 m and ±45° of it),
  horse within 100 m, or a hemmed-in waverer. A broken body ringed by the enemy, with no way out, is not
  recognised. The ancient "spared" share also applies to a body that capitulates out of hand contact.
- **Mechanism** (`cut_off`, command.rs; hook in morale.rs). It applies to broken foot. There are 16 escape runs
  along bearings, each out to the 150 m the surrender rule surveys (or to the map edge if nearer). A formed
  enemy body bars a run if it can reach some point of it no later than the fugitives:
  - the fugitives run;
  - the enemy closes at a gallop (horse) or a walk (formed foot), capped at the fugitives' pace;
  - its front and theirs come off the lateral distance only.
  The earliest such point has a closed form (the enemy's lead over the run is concave). If every run is barred,
  the body is fully trapped in the existing surrender hazard, and if it gives up out of hand contact everyone is
  taken alive.
- **Sources:** Caesar BC 3.97-98 (the Pompeians cut off on the hill surrender; Caesar spares them); Polybius
  3.117.8-11 (the Romans left in the camps at Cannae taken); Herodotus 7.233 (the Thebans).
- **Fixes on the way.**
  - With the fronts taken off the whole distance, an enemy in contact barred every direction, including the way
    away from it. Thermopylae s1 had six Persian hazarabams and the Spartiates surrender.
  - Cut-off horsemen surrendered in the Pharsalus cavalry fight. Caesar's horse gave up early and his army broke
    in seeds 1 and 4 (`co_cut4b` -8.7, Pharsalus -6.4). Horse now keeps the existing rule (only when ridden down
    and in contact).
- **Effect.** Waterloo s1 French captured 1,813 -> 6,288 (sources: about 7,000 prisoners on the day). Pharsalus
  stays at 3,000-5,000 captured within the run: the 24,000 surrendered the next day, which is not modelled.
- **A/B:** `co_cut4` (first version) +7.5; `co_cut4b` -8.7; `co_cut4c` (foot only) local (pod down), on main c8aa2ce with the other three on, 4 seeds, the 5 battles it moved: Pharsalus 87.0 -> 86.7, Zama 72.6 -> 70.8, Thermopylae 75.4 -> 74.6, Cannae 73.0 -> 71.7, Waterloo 72.2 -> 71.8; sum **-4.6** (not WORSE).

## 5. Citations marked "from memory" (triggers_report.md)

| Citation | Finding | Fix |
|---|---|---|
| Monstrelet on the archers | Verified in Johnes' translation (1840, vol. 1), chapter **CXLVI**, not I.147: the horses "galloped on the van division and threw it into the utmost confusion"; the English then, "throwing down their bows, fought lustily with swords, hatchets, mallets, and bill-hooks". Monstrelet does not say the archers left their stakes. | The four Agincourt `sourced_note`s rewritten |
| Arrian 5.17.2-3 | Verified (Chinnock, Wikisource): the Indian horse fled to the elephants "as to a friendly wall"; "upon this, the drivers of the elephants urged forward the beasts against the cavalry", while the phalanx advanced on the elephants | Hydaspes note |
| Picton's volley distance | Siborne 1900 p. 401 [V]: the column "had arrived within about forty yards of the hedge" when Picton brought Kempt's brigade up to it and ordered the volley. 40 yd = 37 m | Waterloo [17], [18] gap 40 -> 37 |
| Maitland distance | Siborne 1900 p. 523 [V]: the French Guard "had arrived within fifty paces of the spot on which the British Guards were lying down". 50 paces of 30 in = 38 m | Waterloo [45] gap 50 -> 38. Halkett, Colborne and Chassé keep their order after it (70/100) |
| Adye on laying the guns | Verified: *The Bombardier and Pocket Gunner*, 2nd ed. 1804, field exercise pp. 101-104 (archive.org bombardierpocket00adye): on unlimbering No. 11 "ships the traversing handspike, and the whole assume the position for action"; the crew "runs up, traverses, and primes" | limber_move note |

The Waterloo gap change is -2.4 at 4 seeds (`co_b4` against `co_b4b`, Waterloo only): adopted as a data fix.

## Realism audit and invariants

Local, main c8aa2ce, 15 battles x seeds 1-4, snapshots every 60 s; base = this diff with the four switches at 0.
Sums over 60 runs:

| metric | switches off | adopted | |
|---|---|---|---|
| overlap | 16.04 | 14.88 | better |
| xcross | 3.75 | 3.24 | better (the seed-1-2 rise at Waterloo, 1.45 -> 1.88 on the old main, was divergence) |
| rout_thru | 10.77 | 9.98 | better |
| spread | 1093.9 | 995.2 | better |
| holes | 57.5 | 56.7 | better |
| idle_off | 22.6 | 21.7 | better |
| melee_far | 0.07 | 0.03 | better |
| face | 359.4 | 366.2 | worse, +1.9% (Zama 35 -> 44; Waterloo 46 -> 42) |
| edge | 7.63 | 9.57 | worse (Zama 2.45 -> 3.55, Gaugamela 0.52 -> 1.70) |
| shape | 35.1 | 37.4 | worse (Waterloo route columns) |
| blob, drift | 137.1, 3.53 | 140.7, 3.61 | slightly worse |
| teleport, enemy_in | 0.04, 0 | 0.04, 0 | level |

**Edge.** Each switch turned off alone, Zama and Gaugamela, seeds 1-4 (edge sum):

| | all on | recall_k 0 | cutoff_k 0 | relief_iv_k 0 | all off |
|---|---|---|---|---|---|
| Zama | 3.55 | 3.05 | 2.28 | 1.55 | 2.45 |
| Gaugamela | 1.70 | 0.27 | 0.18 | 1.70 | 0.52 |

At Zama no single switch moves edge the same way as the set, so it reads as run divergence. Gaugamela looks real.
With the battle still on, recall keeps pursuers to their limit and brings them back, so fugitives who reach the
edge stand there unpursued. Some of them are also those that the cut-off rule would otherwise have taken. It is
small (1.2 fugitive-snapshots in 8 runs).

**Invariants** (`battlesim inv`, friend-overlap pair-ticks; enemy interpenetration 0 everywhere):
- Seeds 1-2: 8 with the switches off (Cynoscephalae s1 4, Waterloo s2 4) and **5** adopted (Waterloo s2 5): no
  rise.
- Seeds 1-4: 11 against 16. The rise is Cannae s3, 8 pair-ticks of "Principes L 5 / Principes L 6 by rally", a
  rallied maniple re-forming on its neighbour (the rally code, not relief); it does not occur with the switches
  off in that seed.
- On the old main 01953f7 (seeds 1-2) the set took Pydna's 203 relief overlaps to 0: 207 -> 4.
- **After the last rebase (main 3ba0968, push_files_k adopted), seeds 1-2: 4 off -> 7 adopted.** The new pair-ticks
  are Gaugamela s1, "Armenian/Cappadocian horse 5 / Syrian/Mesopotamian horse 1 by rally" (2), and Waterloo s2,
  4 -> 5, whose onsets are "1er Ligne 2/2 / 2e Ligne 1/2 by rally" and "1/95th Rifles / 3/1st Foot Guards by
  form". All are rally or formation-change onsets in the rally/movement code, in runs that diverge from the base
  (Gaugamela has no relief). None is a relief passage, a recall move or a surrender. Taken with the seeds 1-4
  result on c8aa2ce (rally onsets again), I read this as divergence rather than a mechanism, but it is a rise by
  the letter of the rule, and I flag it for the coordinator.

## Remaining
- **Zama.** The cavalry fight must be decided by about 07:40 for a returning pursuit at 09:30. Today it is decided
  at 08:30-08:40 and the army break comes first (combat owner).
- **Recall discipline.** The control term is a delay. A command out of control re-forms late rather than never,
  and it can still be caught while re-forming.
- **Pharsalus.** The next-day surrender on the hill is out of scope. Pompeian captured within the run is about
  3,000-5,000.
- **`reached`** can replace Pharsalus' "midway" halt trigger.
