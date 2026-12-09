# Austerlitz, Hydaspes, Leuctra (S6, 2026-12-09)

Workstream S6 (WORKSTREAMS.md): Austerlitz's turn south, Hydaspes' foot and first contact, Cleombrotus' death.
Base: main at 70fa4d7 and later (group 1 + footing are the defaults). Binaries built from main at each step.
Seeds 1-8 unless marked "24" (seeds 1-24, paired: same seeds, both sides). The scenario-file A/B tests ran the
variant as a copy of the scenario file under `scenarios/` (terrain paths are relative), since deleted.

## Summary

| Battle | Finding | Change | Effect |
|---|---|---|---|
| Austerlitz | St-Hilaire's turn fired on an unsourced clock (12:00), and Vandamme had no order after 10:00. The deeper cause: the Allied left (columns 1-3, still attacking 4-6 km from the Pratzen) is routed within 5-15 min of the army break by the army-wide demoralization drain, not by any French attack | Scenario: both turns fire when the Russian Guard horse is beaten (Stutterheim pp. 111-112, 121, 124). Engine: `break_word_k` landed at 0 (the break reaches a body by sight or by the chief's courier) | **24 seeds 74.6 -> 75.6** (committed a816a73). `break_word_k` +0.4 at 8 seeds; the army rule is S3's: handed off |
| Hydaspes | Both worst checkpoints are clock or frame mismatches in the grading. The sim does what Arrian says | None (grading correction proposed below) | - |
| Leuctra | Under the new defaults Cleombrotus falls in 7 of 12 seeds, all inside 13:05-15:00. In 3 of the 5 misses a Lacedaemonian heavy-foot body breaks *before contact* at 13:06, the allies' sourced withdrawal fires, and the army breaks at 13:09-13:18 with 8-15% lost, before the fight round the king | None landed. A data change to the allies' trigger was tested and is inert | Finding, handed off |

## 1. Austerlitz

### 1.1 Trace (seed 1, defaults, snapshots every 5 min; `cmdtrace.py` sums each command's men, routed share, centroid, contacts)

Old defaults (before 70fa4d7): St-Hilaire got the 12:00 wheel, met col3 at 12:30. The Allied army broke at 12:35
("50% lost or fleeing"), and at that tick every top command, the left wing included, got the general retreat.
Columns 1-3 went from routed share 0.07 to 1.00 between 12:35 and 12:50.

New defaults: the army breaks at 11:33. Columns 1-3, still attacking Sokolnitz and Telnitz (routed share 0-0.11),
are all in flight by 11:50, before any French body reaches them. St-Hilaire's later "contact" is with fugitives.
This explains the task's note that under the defaults the turn is scored only by charging broken columns.

Morale of one body of the 2nd Column (Rjazan Musketeers 1/2, `BSIM_DEBUG_MOR`, out of contact the whole time;
the drain vector is per minute, slot 5 = the army term):

| clock | morale | army drain /min | note |
|---|---|---|---|
| 11:40 | 0.62 | 0.058 | before the break reaches it: side demoralization ~1.0 already (elite routs elsewhere) |
| 11:43 | 0.37 | 0.097 | break shock 0.15 x (1.3 - 0.6q) and the +0.8 standing level |
| 11:46 | 0.04 | 0.100 | |
| 11:47 | 0.00 | 0.104 | routs; never touched by the enemy |

So the left wing does not fall to St-Hilaire's and Vandamme's attack. It melts under `m_army_drain` x the side's
demoralization, a term that acts on every body at any distance and never decays (the fault already named for
Leuctra in circ_leuctra_report.md 11.4/12). That rule belongs to S3 (army break).

### 1.2 Sources on the timing (read this session)

- Stutterheim, *A Detailed Account of the Battle of Austerlitz* (1806, tr. 1807), archive.org
  `detailedaccounto00stut` djvu text [V]:
  - p. 115: the first three columns marched "without thinking of the enemy's movements".
  - p. 117: the 2nd and 3rd Columns in Sokolnitz, "when they saw themselves surrounded, immediately surrendered";
    Przybyszewski taken "together with 6,000 men".
  - p. 118: the 1st Column was "informed, when too late, of the attack made by the French upon the centre".
  - pp. 111-112: after the Horse Guards' fight with Rapp's horse grenadiers, "the Russian guards effected their
    retreat upon Austerlitz".
  - p. 121: Vandamme's division, "in proportion as the French crowned that height, had gradually moved upon the
    chapel, above Aujest"; "the French rushed like a torrent down upon the village".
  - p. 124: "It was now about two o'clock in the afternoon; the action was decided and finished along the rest
    of the line, when the division of Vandamme advanced to complete it".
  - p. 127: "about four o'clock, and already began to grow dark".
- Buxhowden's report to Kutuzov (RGVIA f. 26 op. 152 sv. 563 d. 1; *M.I. Kutuzov: sbornik dokumentov* II, 1954;
  tr. Mikaberidze, bigboardgaming.com 2012) [S, read through a fetch agent, quoted in fragments]: "at 2:00 p.m.
  I received news from Your Excellency that all other columns were routed"; "I ordered my column to retreat at
  around 3:00 p.m.".
- warhistory.org 2019 [S]: about 11:00 Langeron heard of the 4th Column's collapse and sent the messengers on to
  Buxhowden, "who remained inactive about a mile away".

So the turn came after the centre's fight was over (the Guard beaten), about 14:00. The left wing learned of the
disaster late (sources differ: about 11:00 by Langeron's messengers, 14:00 by Buxhowden's own report) and was
still fighting, or standing, until the turn. Duffy and Goetz were not available to this session.

### 1.3 Scenario change (committed a816a73)

- St-Hilaire's wheel on Sokolnitz: `after 12:00` [U] -> `routed rguard_cav` (the condition's default 0.5), with
  the sources above as the trigger note.
- New order: Vandamme attacks Augezd (5648,10865) on the same condition (Stutterheim p. 121). Before, Vandamme
  held the Stare Vinohrady until dark, so `k_turn_south` ("St-Hilaire and Vandamme turn south") could be met only
  by St-Hilaire.

| 24 seeds | base | turn on the Guard's defeat |
|---|---|---|
| battle fidelity | 74.6 | **75.6** |
| winners | fr 24 | fr 24 |
| k_turn_south | 0.33 (median z 4.0) | 0.50 (1.15) |
| dp_sth_wheel_south | 0.39 | 0.58 |
| left_wing_routs | 0.92 | 0.92 |
| przybyszewski_late | 0.92 | 0.92 |
| pratzen_held | 0.98 | 1.00 |
| k_rapp | 0.22 | 0.19 |

`battlesim inv` on seeds 1-4: 0 on every count. No other scenario reads austerlitz.json.

### 1.4 Engine: `break_word_k` (landed at 0, a863293; S3's area, not flipped)

At the army break the shock, the +0.8 standing demoralization and the general retreat reached every body and
every top command in the same tick. With `break_word_k` 1, a body that can see the fugitives' centre (sight_weight,
the era's sight radius) takes the shock and the drain at once. Every other body takes them when the chief's word
arrives at its depth-1 command: the chief's staff time plus the courier ride from his position, as `send_order`
times any order. That command then gets the general retreat as an order and adds its own processing time. The
chief's own order lapses, so his re-aim cannot re-issue an attack over the retreat. Byte-identical at 0:
`battlesim eval scenarios/*.json --runs 4 --json` cmp-equal before and after.

| 8 seeds, Austerlitz | fidelity |
|---|---|
| base (new defaults) | 74.7 |
| break_word_k 1 | 75.1 |
| turn fix (A) | 75.4 |
| A + break_word_k 1 | 75.3 |
| A + break_news_k 1 | 72.6 (left_wing_routs 0.44: the left wing then never routs at all) |
| A + break_news_k 2 | 73.4 |

Why it does little: Kutuzov is near the Pratzen, so the word reaches Buxhowden in ~9 min (s1: 11:33 -> 11:42).
The drain that was already running before the break (side demoralization ~1.0) still routs the columns within
10 minutes. What would fix it is S3's: a drain that does not reach bodies far from the disaster. And the left wing
must then be beaten by the turn itself (with `break_news_k` it is never beaten, 72.6).

`cargo test --release -p battlesim`: `fmath_guard` failed at the time on six `.hypot` lines in command.rs and
tactics.rs that are not in this change. They were fixed on main by 745d388.

## 2. Hydaspes (76.0 at 8 seeds on the new defaults; no change)

Trace s1 (snapshots every 2 min):

- `hyd_d0900_ind_inf` (expected (3100,2750) sd 400; median z 1.25). The Indian infantry never moves: every centre
  body is within 30 m of its 07:00 place at 09:00, as Arrian 5.15.6 and 5.17 say. Its men-weighted centroid at
  07:00 is (3318,2690), the deployed line, and the grading's own 07:00 keyframe for the array (`hyd_d0700_ind_centre`)
  is (3320,2690). The 09:00 point is ~225 m west of where the grading itself puts the line, although its text says
  "pressed together where it stood". The rest of the miss is the measure: it counts unrouted bodies only, and by
  09:00 the left-wing infantry is routing, which moves the centroid east. **Proposed grading correction (not
  made):** pos (3320,2690), the grading's own 07:00 line. This is for the grading's owner, since it moves the score
  without any change in the sim.
- `k_alex_left` (expected 08:50 sd 20; sim ~08:06). The grading says "No source gives a clock time; times are the
  disposition section's reconstruction". In s1 the sim's sequence follows Arrian 5.15-16: the son's sortie meets
  Alexander at 07:03 (k_son graded 07:30); the phalanx comes up and halts at 07:36; the horse archers go at 07:40;
  Alexander's order arrives 07:56 and he is in contact at 08:06. Son to Alexander's attack is 63 min in the sim
  against the reconstruction's 80. About 27 min of the 44-min miss is the sortie's own earlier start.
- Tested: Alexander's and the horse archers' attacks also waiting for the phalanx to come up (`reached
  mac_phalanx`; Arrian 5.16.1, "he halted his cavalry, so as to take up the advancing infantry"). Identical
  output, because the phalanx is already up at 07:36. The rest Arrian describes ("caused his infantry to rest until
  their strength was recruited") has no measurable trigger: the phalanx's fatigue is 0.06-0.09 throughout, since the
  scenario starts it with the post-rest values (rest 0.8; conduct doc: crossing party fatigue 0.5 before the rest,
  0.2 after). A sourced form would start the foot at the pre-rest values and have Alexander attack once their
  fatigue is back to 0.2. That needs a `fatigue_below` condition (scenario schema). Not built.

## 3. Leuctra (79.1 at 24 seeds on the new defaults)

Cleombrotus, seeds 1-12 (`battlesim run --events`):

| seed | king killed | army broke | Spartan side lost |
|---|---|---|---|
| 1 | - | 14:00 | 80% |
| 2 | 13:26 | 13:42 | 90% |
| 3 | 14:23 | 14:26 | 78% |
| 4 | 14:30 | 14:44 | 71% |
| 5 | - | **13:18** | **12%** |
| 6 | 14:16 | 14:19 | 61% |
| 7 | - | **13:09** | **8%** |
| 8 | 13:22 | 13:57 | 90% |
| 9 | 14:48 | 14:50 | 79% |
| 10 | 14:26 | 14:47 | 90% |
| 11 | - | 15:26 | 66% |
| 12 | - | **15:09** | **15%** |

At 24 seeds `cleombrotus_falls` passes 42% (close 0.58). When he falls, it is in the window. The early-collapse
seeds (s5, s7):

- s7 13:02: the beaten Lacedaemonian horse rides back through the Spartiates (Xen. 6.4.13: sourced). Their
  cohesion drops 1.00 -> 0.29. At 13:06 the Theban column charges. The break-before-contact test (`BSIM_DEBUG_CHARGE`)
  reads s 0.66 (steadiness, through the cohesion), a 0.72 v d 0.52, r 0.58, era_k 0.35 (heavy pre-gunpowder foot),
  p_break 0.09. The roll is 0.04, so the Spartiates break before contact.
- s5 13:06: the outer mora breaks before the Sacred Band's charge.
- In both, a fifth of the Lacedaemonian wing is then in flight, and the allies' withdrawal fires at 13:06. Its live
  condition is `sourced_when` (routed 0.2, the project rule in compensation_inventory.md 5; Xen. 6.4.14). The army
  breaks at 13:09 / 13:18, and the king never fights.

Tested: the allies' `when` threshold 0.3 -> 0.5 (24 seeds): byte-identical (79.1 both), because `sourced_k` 1
replaces `when` with `sourced_when`. Not changed: the 0.2 is the project's documented rule.

What diverges is the break before contact of a body of elite heavy hoplites whose disorder comes from friends, not
foes. Xenophon has the men round the king "at first winning" (6.4.13). The engine's own comment cites Hanson and
Sabin (close-order shielded bodies usually collided). But Thucydides 5.72.4 has hoplites at Mantinea give way before
contact, which is what era_k 0.35 encodes. A sourced rule would have to separate disorder (friends running through
the ranks) from the will to stand. Not built; handed off (combat, unowned).

## Next

- S3 (army break): the standing `m_army_drain` x demoralization reaches every body at any distance. At Austerlitz
  it routs the Allied left 4-6 km from the centre within 5-15 min of the break, before the French turn. With it
  gone (`break_news_k`) the left wing is never beaten at all. `break_word_k` is at 0, ready to be measured with
  their rule.
- Hydaspes grading: `hyd_d0900_ind_inf` pos -> the grading's own 07:00 line (3320,2690); a `fatigue_below` trigger
  for Arrian 5.16.1's rest.
- Leuctra: the break-before-contact test for heavy foot disordered by its own fugitives (combat.rs `era_k`, s from
  steadiness).
- Austerlitz still: k_rguard (Guard contact 11:45 v 13:00) and k_rapp, the largest losses (circ_austerlitz_report
  P6/P7).
