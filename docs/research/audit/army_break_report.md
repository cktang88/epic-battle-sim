# Army break before an untouched last line (Zama) — `last_line_k`, `elite_src_k` (2026-12-09)

**Question.** At Zama (seed 1, defaults) Hannibal's army breaks at 09:05, once the mercenaries and the second
line are beaten, while the veterans of Italy have lost 0-13 men. The army rule's committed-line share reaches
0.40 against a threshold of 0.403. Polybius 15.13.9-15.14.6 has the veterans hold and fight a long, even fight
with Scipio's re-formed line; that fight gave most of the ~1,500 Roman dead (15.14.9), the sim gives a median
of 768 over 8 seeds. Can a general, sourced hold-while-a-fresh-line-stands rule fix this without stopping the
breaks at Pharsalus, Gaugamela and Austerlitz? Then: remove the second line's unsourced elite rating and
re-test `strike_room_k` 2.

**Answer.** Not yet; nothing flipped. (1) A Clausewitz fresh-reserves hold (`last_line_k`) is in at 0. It
leaves the Pharsalus, Gaugamela and Austerlitz breaks exactly as they are, but does not move Zama, and it costs
Cynoscephalae -11 because a fresh formed body that historically only looked on keeps Philip's army in the
field. (2) Zama's 09:05 break is not the army rule judging standing veterans: the veterans rout body by body
from the elite second line's rout shock. (3) Removing that unsourced elite rating (`elite_src_k` + `not_elite`)
gives Polybius' Roman dead (1,140-1,350) but Hannibal's army no longer breaks (-10 to -12). The missing piece is
the decisive blow, Masinissa and Laelius returning on the rear (0/8 runs with the rating off); at defaults the
elite shock stands in for it. (4) `strike_room_k` 2 is nearly neutral at Zama once the rating is off (80.1 vs
81.5), but Cannae now loses 1.2 at level 2 on the new defaults; not gated.

## Sources

- Clausewitz, *On War* IV.9 ("The Battle: its decision"), Graham translation, Project Gutenberg #1946 [V]:
  "the final decision is ruled mostly by the relative number of the fresh reserves remaining at the last";
  "From the moment that his reserves begin to become weaker than his enemy's, the decision may be regarded as
  settled"; a commander who "still retains a superiority in reserve force, he will not give up the day". The
  burnt-out battalions ("the cinders of the battered, knocked-about battalions, already burnt out") "must not be
  placed on a level with" fresh ones. So: fresh troops are counted by condition, and the comparison is with the
  enemy's fresh troops.
- Polybius 15.11.1 [V, Paton, LacusCurtius]: "Behind these he placed the native Libyans and Carthaginians, and
  last of all the troops he had brought over from Italy". 15.13.3: "the Carthaginians behaved like cowards,
  never coming near their mercenaries nor attempting to back them up". 15.16.3-4: the Carthaginians were placed
  between the mercenaries and the veterans "to compel the Carthaginians thus hemmed in on both sides to stand
  fast and fight"; "The most efficient and steadiest of his troops he had placed behind at a certain distance".
  No source rates the second line an elite.

## What the engine did (traces, seed 1)

- The army rule (`army_rule` 1): thr = theta x resolve x (1 + R/C), R the uncommitted reserve. The veterans
  count as committed from 07:20 (their command touched by their own elephants; `reserve_foe_k` would hold that
  to 08:20), so R = 0 and thr ~ 0.40 for the rest of the day.
- The elite rating is the unit type's tag: `libyan_heavy` (ancient.json) carries `elite`, and Zama uses that
  type for both the second line and the western veterans. An elite body's rout gives twice the contagion shock
  and an army-wide demoralization step ("La Garde recule", morale.rs).
- **The break at 09:05 is not the army rule acting on standing veterans.** With the hold on (below), seed 1
  logged every 30 s: the veterans' fresh strength falls 12,963 -> 3,581 (value-weighted) between 09:00 and
  09:07 with almost no losses, and the committed lost-or-fleeing share jumps .40 -> .80. The veterans rout body
  by body under the second line's elite rout shock (demoralization .47 at 08:20, .95 at 09:00). The hold lifts
  at 09:04:30, when the Carthaginian fresh strength drops under the Roman one, and the army breaks at 09:08.

## Changes (all default 0; byte-identical at defaults, see Checks)

1. `last_line_k` (tuning.rs, morale.rs `army_phase`). Each side's fresh strength = sum over formed bodies with
   under `last_line_fresh` (0.10) of their men gone, men x quality^1.5 (the army rule's weighting). While the
   chief stands (alive, not fled, not believed dead) and the side's fresh strength is >= the enemy's and
   >= a quarter of its committed line, the army rule's break does not build. Levels:
   1 = steady bodies only; 2 = shaken too (fresh = men not used up, whatever news they heard);
   3 = as 2, close-order foot and horse only (skirmishers screen; they hold no line).
   `BSIM_DEBUG_ARMY=ll` logs every 30 s, `BSIM_DEBUG_ARMY=fresh` lists the fresh bodies every 10 min.
2. `elite_src_k` + scenario group field `not_elite` (scenario.rs, world.rs, morale.rs): the type's elite/guard
   tag does not apply to that group. Zama's two second-line groups carry `not_elite: true` with the citation
   above (`elite_note`).

## Results

Setup: engine 709b503 (main 70fa4d7 + a17d062 + these switches), `battlesim eval --runs 8` (seeds 1-8). "New
defaults" = main after 70fa4d7 (group 1 + footing on, = scripts/gate/candidate_g1ft.json); "old defaults" = the
same binary with those nine switches set back to 0. `hold` = `last_line_k` 3, `elite off` = `elite_src_k` 1. `car_breaks passes` = runs where the Carthaginian army breaks
inside the check's window (around the cavalry return); the others are the checks of the same names.

**Zama, new defaults**

| Variant | Fidelity | Roman dead p50 | Carth. loss% p50 | car_breaks passes | k_cav_rear | k_vets_fight |
|---|---|---|---|---|---|---|
| defaults | 81.5 | 470 | 94.6 | 8/8 | 3/8 | 7/8 |
| hold | 82.0 | 470 | 93.3 | 8/8 | 3/8 | 7/8 |
| elite off | 71.2 | 1,138 | 24.6 | 1/8 | 0/8 | 6/8 |
| elite off + hold level 1 | 70.6 | 1,353 | 24.6 | 0/8 | 0/8 | 6/8 |
| elite off + hold | 69.7 | 1,353 | 24.6 | 0/8 | 0/8 | 6/8 |
| elite off + hold + `relief_line_k` 2 | 73.6 | 1,624 | 44.4 | 0/8 | 0/8 | 4/8 |

**Zama, old defaults**

| Variant | Fidelity | Roman dead p50 | Carth. loss% p50 | car_breaks passes | k_cav_rear |
|---|---|---|---|---|---|
| defaults | 80.3 | 768 | 93.5 | 8/8 | 2/8 |
| hold (first run, before the flank test was added to level 3) | 79.9 | 767 | 90.6 | 7/8 | 3/8 |
| elite off | 68.1 | 1,299 | 24.7 | 0/8 | 0/8 |
| elite off + hold | 68.1 | 1,299 | 24.7 | 0/8 | 0/8 |

**The breaks the hold must not stop (new defaults, 8 seeds, hold vs defaults):** Pharsalus 85.9 = 85.9
(pom_army_breaks p50 5880 s both), Gaugamela 83.0 = 83.0 (per_breaks 7530 s both, darius_flees 7560 s),
Austerlitz 74.7 = 74.7 (allies_break 7/8, p50 21750 s both). Identical on every check: at the moment each of
these armies breaks its fresh strength is below the enemy's, or its chief has fled (Darius).

**What it shows.**
- The hold is safe and general but does not move Zama (+0.5 new defaults, -0.4 old, inside noise). The break at
  09:05 is not the army rule judging standing veterans beaten: the veterans rout body by body from the elite
  second line's rout shock first, and the hold lifts because they stop being fresh (seed-1 trace above).
- Removing the elite rating does what Polybius describes for the infantry fight: the veterans stand, and Roman
  dead reach 1,140-1,350 (sourced ~1,500, 15.14.9). But Hannibal's army then never breaks (Carthaginian loss
  ~25% against ~95% and Polybius' 20,000 dead and nearly as many taken): -10 to -12 points.
- With the elite rating off the hold makes no difference either way (the army is never near its threshold:
  the committed lost share stalls at ~.35 against ~.40). So the hold is not what stops the break.
- **What is missing is the decisive blow, not the army rule.** Polybius 15.14.7-9: the fight with the veterans
  was decided when Masinissa and Laelius returned and fell on the rear. In the sim that blow happens in 3/8 runs
  at defaults and 0/8 with the elite rating off. Seed 1 events: Masinissa routs the Numidian allies by 07:20
  and is recalled at 07:17 onto the mercenaries (Polybius has the horse away "a long time", 15.14.7;
  `k_cav_away` fails in 7/8 at defaults), and Laelius' Italian horse gives way in the horse fight 07:10-07:15
  (Polybius 15.12.5 has Laelius drive the Carthaginian horse off). Scipio's re-formed attack also waits on
  `routed car_second 0.5`, which the second line does not reach once it no longer runs from the elite shock.
- So at defaults the elite rating's rout shock stands in for the missing cavalry return. Removing it is right
  by the sources but cannot be adopted until the horse fight and the return on the rear work.

**strike_room_k 2 (sword room), new defaults, 8 seeds.**

| Variant | Zama | Roman dead p50 | car_breaks passes | k_vets_fight |
|---|---|---|---|---|
| defaults | 81.5 | 470 | 8/8 | 7/8 |
| strike_room_k 2 | 79.1 | 429 | 8/8 | 3/8 |
| elite off | 71.2 | 1,138 | 1/8 | 6/8 |
| elite off + strike_room_k 2 | 80.1 | 776 | 6/8 | 8/8 |
| elite off + hold + strike_room_k 2 | 76.8 | 1,258 | 2/8 | 8/8 |

15 battles x 8 seeds, strike_room_k 2 against the new defaults: Cannae 75.0 -> 73.8 (-1.2), Zama 81.5 -> 79.1
(-2.4), the other 13 identical; sum -3.6. (Under the old defaults Cannae gained +2.1 at level 2; on the new
defaults it loses 1.2. Pydna is unchanged at level 2.) Removing the elite rating makes level 2 nearly neutral at Zama
(80.1 vs 81.5) and the veterans fight in 8/8, but the sum would still be negative (Cannae -1.2, Zama -1.4), and
the elite removal is not adoptable on its own (above). Not gated.

**Hold, 15 battles x 8 seeds against the new defaults:** sum -14.2. Cynoscephalae 78.2 -> 67.1 (-11.1), Cowpens
-2.3, Agincourt -0.9, Hydaspes -0.5, Hastings -0.4, Leuctra +0.5, Zama +0.5, the other eight identical.
Cynoscephalae s1: with the hold the Macedonian army never breaks (defaults: broke 10:12) and the Romans break at
10:59. From ~10:00 the Macedonian committed lost share is .41-.49 against a threshold of .39, but its fresh
strength (6,000-8,000, value) stays above the Roman (~4,000): the fresh line is `mac_left_a`, the head of
Nicanor's column, "formed and looking on" (Livy 33.9.4 'media acies ... spectatrix', Polybius 18.25.3), 15
bodies, 3,165 value, never engaged. Historically that body did not hold the battle: Philip's right was cut down
from the rear by the tribune's twenty maniples and the army fled (Polybius 18.26). **So the sources themselves
give a counter-case to a pure fresh-strength hold:** a fresh formed line stood at Cynoscephalae and the army
still broke. Fresh/foe-fresh is ~1.6 at both Cynoscephalae and Zama, fresh/committed .33-.44 against .36, so no
threshold on these numbers separates them. What does differ is where the commander was and what happened to his
own wing: Philip was with the right, destroyed round him; Clausewitz's rule is the commander's judgement, and
IV.9 also names "the danger of retreat" as a cause to give up.

## Decisions

- `last_line_k`: kept at 0, not gated. It leaves Pharsalus, Gaugamela and Austerlitz identical, but costs
  Cynoscephalae -11.1 (15 x 8 sum -14.2) and does not move Zama: the Zama break is not an army-rule judgement on
  standing veterans. A form that survives Cynoscephalae needs the commander's own position in it (the fresh line
  holds the battle only where the chief stands with it or it is under his hand, not while his own wing is
  being destroyed); that is a guess until traced, so it is left as the next step, not built.
- `elite_src_k`: kept at 0; the not_elite fields stay in zama.json, read only with the switch.
- `strike_room_k` 2: not gated (15 x 8 -3.6; Zama -1.4 even with the elite rating off).
- Next for this workstream: Zama's horse fight and the return on the rear (Laelius losing to the Carthaginian
  horse; Masinissa's recall at 07:17 rather than after a long pursuit), then Scipio's re-form trigger on the
  second line beaten rather than half routed, then elite off + hold + strike_room_k 2 together.

## Checks

- eval 15 x 4 --json at defaults byte-identical to 70fa4d7 (cmp). cargo test: all pass but `fmath_guard`, the known failure on main (hypot in command.rs/tactics.rs, not these lines).

Also queued (handed over by S6): Austerlitz `break_word_k` (a863293, at 0), the standing army drain routing
the Allied left out of contact (austerlitz_hydaspes_leuctra_report.md 1.4).

Raw outputs (not in the repo): /tmp/claude-0/s/517288468461/scratchpad/r/*.txt (eval --runs 8 per variant),
z8/ (old-defaults first runs).

## Build-it-right pass (C3, 2026-12-09)

Under the adoption rule of 2026-12-09 (WORKFLOW.md): a mechanism goes on when it is right, proved by a micro test or
a trace; the score change is recorded, not a veto. Smoke check before each flip: 15 battles x 2 seeds (`eval --runs
2`), `inv` over 15 x seeds 1-2, `cargo test --release`. Base for the score deltas: main 2274a58 at defaults.

### 1. The army's demoralization as news (`break_news_k`, `break_word_k`: on)

**Defect.** The side's demoralization was one level, read every minute by every body at any distance
(`m_army_drain` x level) and never decaying. Its inputs: an elite body's rout (+min(8 share, 0.3)), the chief's loss
(+1.5 x shock) and the army's break (+0.8). Austerlitz s1 at defaults: the level is ~1.0 before the break (elite
routs on the Pratzen), and the 1st-3rd Columns, 4-6 km away and out of contact, go from routed share 0.00-0.08 at
11:30 to 1.00 at 11:50 (snapshots every 5 min; mean morale 0.74-0.85 -> 0.02-0.09) without a French body reaching
them.

**Change.** `break_news_k` reworked (its old levels 1 and 2 are gone):
- Each body keeps the demoralization it has *heard* (`Element::dem_heard`, fading over `demor_decay_s` 900 s,
  morale_audit.md 1(c)); the drain reads that, not the side's level.
- Every rise in the side's level goes out as news from where it happened (`demor_news`): by sight at once, weighted
  as `news_shock` (full within the era's sight radius cut by fog and dark, r/d beyond), else by word, d / courier s
  later at the same weight. Elite rout at the router's place; chief's loss at his place; "he lives" (chief_rumour)
  the same, negative.
- The break: a one-time m_contagion_shock x min(4 S, 2) instead of +0.8 and the distance-free 0.15 x (1.3 - 0.6q).
  With `break_word_k` it goes by sight from the fugitives' centre, else with the chief's word to each depth-1
  command (staff time + courier ride, as `send_order`), whole by word, and the general retreat goes by that courier.
  Before, `break_word_k` and `break_news_k` were exclusive; now they compose.

**Micro tests** (`crates/sim/tests/break_news.rs`, world `scenarios/tests/break_news_far_wing.json`: near command
300 m from the enemy, far wing 4.8 km along the line, beyond the era's ~4 km light range):
- `demoralization_is_news`: +0.3 at the near command: near body 0.300 at once, far body 0 at once and 0.019 after
  the courier's 1,354 s (0.3 x 300/4,700 = 0.019, faded); the near level fades as exp(-t/900).
- `far_wing_not_drained`: side level 1.0 for 15 min: far wing loses 0.352 morale under the old rule, none as news.
- `far_wing_hears_break_by_word`: the near command made to run, the army breaks at 180 s; the far wing hears at
  1,004 s (the chief rides with the near command), heard level 0 before that, and 15 min after the word it is
  Steady (morale 0.88) and withdrawing under the general retreat.

**Traces.**
- Austerlitz s1 (snapshots every 5 min, routed share / mean morale per column): the army breaks at 12:08 instead of
  11:33; the courier reaches Buxhowden at 12:17, the 4th Column 12:30, Liechtenstein 12:42, Bagration 12:45. Columns
  1-3 stay formed (routed 0.00-0.25, morale 0.57-0.84) until 15:00; the 1st Column is beaten in contact (routed 0.27
  at 14:30, 0.68 at 16:00); the 2nd and 3rd are never reached by the turn (in contact 0.00-0.18 of their men). The
  left wing is now beaten only where the French come at it, which is what Stutterheim describes; that they come at
  it too little is the turn's timing (S6's handoff), no longer hidden by the drain.
- Pydna s1 (2-min snapshots): break time unchanged (16:10). At defaults the phalanx and the light foot are all in
  flight by 16:22-16:28 and the agema by 16:16, out of contact (contact share 0.00-0.12). As news: by 16:28 about
  half of each phalanx command is still formed (routed 0.48-0.63, morale 0.39-0.51) and falls back under the general
  retreat, losing men to the pursuit as it goes (pc 4,837 -> 958 by 17:22).

**Why break_news_k was held: the beaten formed bodies march off with their backs to the enemy.** Traced: these are
bodies under the general retreat (Withdraw) marching to the rear in their marching order. Before, the drain routed
them within 5-15 min of the break whatever their distance, so they never stood within 400 m of an enemy as formed
bodies; now they live, and the facing measure (realism audit face3, the eval's physical aspect) counts a formed body
within 400 m of a free enemy facing more than 60 deg from it. That is the correct behaviour of a beaten army's
formed bodies drawing off: Xen. Hell. 6.4.14 (the Spartan left crossed the trench to the camp), Livy 22.6.8-9 (the
van at Trasimene took up its standards and got away 'quam citatissimo poterant agmine', in column). A body still
held by the enemy's points steps back facing it (`retire_face_k`, on); one beyond them turns and marches. Not a bug;
the cost is recorded below.

**Smoke, 15 x 2 seeds, against main 2274a58 defaults (mean 81.09 -> 79.45, sum -24.6):** Zama -7.9, Austerlitz
-3.2, Waterloo -3.1, Cowpens -2.6, Hydaspes -2.1, Pydna -1.8, Gaugamela -1.6, Cynoscephalae -1.5, Marathon -1.5,
Pharsalus -0.8, Cannae +0.9, Leuctra +0.8, the rest within 0.1.
- Zama -7.9 (the one over 5): `car_breaks` passes in 1 of 2 runs (the army breaks at 09:36 in one, not in the
  window in the other). The veterans are no longer routed body by body by the second line's elite rout shock
  through the side-wide drain: that shock was standing in for the cavalry's return on the rear (section above,
  "What it shows"), and is the unsourced elite rating's (fudge_inventory D, zama:637-678). Removed in step 3.

**inv, 15 x seeds 1-2:** 0 in 29 of 30 runs. Pydna s2: `fug_in` 32 ticks, onset `routed_formed_deep g0in` (the
pair already overlapping, legally, on the tick before the rout): Light infantry (right) 1 (skirmish order, 56 x 52 m)
pinned at the north map edge in hand contact with Nasica's horse (front) and a second body (rear), Wavering in
melee, routs at 10,666 s and stays where it is, being cut down, for 64 s; nothing moves into anything. The same seed
is 0 at the old defaults (a changed course). Handed to the physical-invariants owner: whether a fugitive pinned at
the edge in the press it routed in is a violation.

`cargo test --release`: all pass (the three tests above included).

### 2. The fresh-reserves hold at hand (`last_line_k`: reworked, on)

**Defect.** The hold counted every fresh formed body anywhere. Cynoscephalae s1 (level 3): the head of Nicanor's
column (`mac_left_a`, 15 bodies, 3,165 value), never engaged, kept Philip's beaten army in the field.

**Change.** One level now: a fresh *reserve* (Clausewitz IV.9: the fresh reserves, not the "burnt-out battalions")
is formed (steady or shaken), under 10% of its men gone, close-order foot or horse, not threatened in flank or rear,
not in hand contact, and at hand: an enemy within its walk over the break's 180 s persistence plus a 50 m charge.
Levels 1-3 are gone.

**Micro test** (`tests/last_line.rs`, `scenarios/tests/last_line_reserve.json`): front made to run, 2 x 240
reserve 60 m behind it: the army holds (no break in 20 min); the same reserve 4.8 km along the line: the army breaks
at 180 s, as with the switch off.

**Trace, Cynoscephalae s1-2.** With the onlooker out, the Macedonian army still holds past 10:12 in s1 (breaks
10:48) and s2 (10:52 instead of 10:29): at 10:10 the fresh reserve is 5,900 value against the Romans' 1,400 (the
Macedonian right's peltasts and phalanx not yet in contact, the mercenaries, two Thessalian squadrons). By
Clausewitz's measure the Macedonian army had not lost at that moment; in Polybius 18.26 it had, because the
tribune's twenty maniples fell on the rear of Philip's right. In the sim the tribune strikes the right at 10:20
without cutting it down (S5's handoff: the stroke arrives late and loose). Not a defect of the hold.
Tested variants on the way (not kept): counting engaged fresh bodies too, or any formed body with an enemy within
reach, still held Cynoscephalae (a lone hastati maniple wandering within 200 m of `mac_left_a` brought it in).

### 3. The horse's ride-off and return on the rear (`wing_pursuit_k`, `recall_rear_k`: on); Zama's elite rating out

**Bug fixed** (`main_fight_rear`, command.rs): "already behind the line: straight at it" tested only the
fore-and-aft offset, so a horse 3.7 km off the flank and 175 m to the rear was sent straight in and struck the
flank. Now it must also be within the line's length; else it goes round to the rear point.

**Micro tests** (`tests/horse_return.rs`, `scenarios/tests/horse_return_rear.json`, the East army set
`no_retreat` so that no army pursuit stands in): West horse (pursue: true) beats East horse. `wing_pursuit_k` 0: the
pursuit stops at 503 m; 1: it rides 938 m and off the map. `recall_rear_k` 1: led back at 610-830 s, its last
waypoint behind the locked East foot, and it strikes that line in the rear (aspect 2; at 0 it comes in on the flank, aspect 1). The East foot is given `last_stand` in the test so that it is still locked when the horse is back.

**Zama (2 seeds, each variant on the news defaults):**

| variant | fidelity | car_breaks | k_cav_away | k_vets_clash | k_vets_fight | k_cav_rear | Roman dead |
|---|---|---|---|---|---|---|---|
| news defaults | 72.3 | 1/2 | 0/2 | 0/2 | 1/2 | 0/2 | 0.058 |
| + last_line_k | 71.5 | 0/2 | 0/2 | 0/2 | 1/2 | 0/2 | 0.058 |
| + wing, rear | 71.7 | never | 2/2 | 2/2 | 2/2 | 0/2 | 0.040 |
| + elite rating out | 71.3 | never | 2/2 | 2/2 | 2/2 | 0/2 | 0.051 |

The horse is now away while the infantry fights and the veterans fight as Polybius has them, but nothing falls on
their rear, and the army does not break. Trace s1: Masinissa destroys the Numidian allies on the field 07:14-07:40
(they rally 800 m back and are broken again, never driven off), so he is recalled at 07:41 against the main fight
of that hour, the mercenaries; Laelius' Italian horse refuses to close with the Carthaginian horse (07:11) and is
beaten, and the Carthaginian horse is recalled against the hastati at 07:24. Open: the horse fight (Laelius should
drive the Carthaginian horse off, Polybius 15.12.5) and fugitive horse leaving the field rather than rallying at
the edge (pursuit_return_report.md, "What remains").

**Elite rating.** `elite_src_k` deleted: a scenario group's `not_elite` (with its citation) now always takes the
type's elite tag off. Zama's second line keeps its citation (Polybius 15.11.1, 15.13.3, 15.16.3-4).

### 4. The remaining switches

| switch | micro test | result | decision |
|---|---|---|---|
| `reserve_foe_k` | trace, Zama s1 | thr 0.405 from 07:20 at 0; 0.70 at 07:30-08:00 at 1 (the veterans stay the reserve) | on |
| `strike_room_k` | `tests/strike_room.rs` (Gauls in a 0.8 m deep mass vs hastati) | hastati lost x0.73 over 5 min | candidate (level 1), held: section 5. Already scoped by weapon (only `strike_w` types: legionary, Gaul, scutarius, libyan_heavy) |
| `last_stand_k` + `last_wounded_k` | `tests/last_stand.rs` | morale held at 0 in melee 5 min: Gone at 0, standing at 1 | candidate, held (section 5). Thermopylae 2 seeds 89.4 -> 90.4 (the -3.2 of 3e0a4f1 does not reproduce on the current main); spartans_killed 0.33: the standing Spartiates are killed too slowly (the masked lethality of circ_thermopylae_report.md 8) |
| `eleph_crew_k` | `tests/eleph_crew.rs` (velites vs African elephants) | riders lost in 4 min 2.0 -> 0.0 | candidate, held (section 5), after a fix: the switch had replaced the whole maddening hazard, so the beasts could no longer bolt from fright (Polybius 15.12.1-2, the trumpets); the fright term is kept, the loss-rate term goes |
| `chief_rally_k` | `tests/chief_rally.rs` (12 seeds) | the consul rides in among his fugitives (4 m vs 65 m); first rally 631 -> 432 s mean | candidate, held (section 5) |
| `win_rec_k` | `tests/win_rec.rs` (equal lines locked 15 min) | bodies not driven back lately: morale 0.623 -> 0.668 | candidate, held (section 5) |

**Handoff (from Cannae's session, answered here):** the unanswered-fire drain (`m_unanswered` 0.03/min, fudge
inventory F640, owner S1) is a flat rate whenever a body is under fire it cannot answer, whatever the harm: pikes
under pila thrown a tenth at a time for 16 min lose 0.48 morale with no Roman loss. The harm-proportional form
already exists, off: `fire_harm` (loss, suppression and fear terms x (1 + m_unanswered / m_loss_k) under unanswered
fire). That is S1's to flip.

**Smoke, landed batch (`last_line_k`, `wing_pursuit_k`, `recall_rear_k`, `reserve_foe_k` on; elite rating out),**
15 x 2 seeds on main e65c041 + this batch, against the same binary with the four switches at 0 (the elite removal is
in both arms; it cannot be switched off any more): mean 78.24 -> 78.57, sum +4.9. Zama +3.8, Austerlitz +2.5,
Cynoscephalae +1.5, Cowpens +0.6, Gaugamela +0.3, Hastings +0.3, Agincourt +0.1; Cannae -1.8, Waterloo -1.5,
Pharsalus -0.6, Hydaspes -0.3; the rest identical. None over 5. inv 15 x seeds 1-2 (with the section 5 switches
on as well): 0 in all 30 runs. cargo test: passes.

### 5. The second batch, held: score moves to trace

`strike_room_k` 1, `last_stand_k` + `last_wounded_k`, `eleph_crew_k`, `chief_rally_k`, `win_rec_k` together, 15 x 2
seeds against the landed batch: mean 78.57 -> 77.21, sum -20.3. Cynoscephalae -16.7, Cannae -15.1, Leuctra -6.2,
Agincourt -4.2, Austerlitz -2.6, Thermopylae -2.1, Hastings -0.7, Gaugamela -0.9; Zama +8.7, Cowpens +6.9,
Waterloo +4.0, Hydaspes +3.8, Marathon +2.6, Pydna +1.8, Pharsalus +0.4. Each micro test passes (section 4) and
inv is 0, but the six moves over 5 points are not traced yet, so none is flipped. What is known: `strike_room_k`
was Cannae +2/-1.2 and Cynoscephalae -4.3 alone at level 3 before (the Roman rear attack on the phalanx), and
`chief_rally_k` Cynoscephalae -8.3, Leuctra -3.9 (a chief who rides into his fugitives near the enemy). Next: one
1-seed trace per switch at Cannae, Cynoscephalae, Leuctra, Zama and Cowpens to split the moves, then flip them one at
a time. Thermopylae, "-3.2 at 8 seeds once the marsh was on": on the current main `last_stand_k` + `last_wounded_k`
alone reads 89.4 -> 90.4 at 2 seeds; spartans_killed stays ~0.33, because the standing Spartiates are killed too
slowly (circ_thermopylae_report.md 8's low lethality against hoplites), not because of the switch.

### Zama's horse fight (next, assigned by the coordinator)

Trace s1 (charge debug): the easternmost elephant (the line runs x 1600-4000, Laelius stands at x 3850-4110)
charges Italian horse 1 at 07:06 under the elephants' order to attack the hastati. At 07:08-07:11 the horse lines
charge each other evenly (steadiness 0.80 against 0.73); at 07:11 three Carthaginian squadrons charge the
disordered Italian horse 1 (s 0.37, p_break 0.38-0.43) and the Italian wing breaks; Laelius "halts the costly
attack" at 07:27 (over a quarter of his men lost). Polybius 15.12.1-5 has the beasts bolt onto the Numidians of the
Carthaginian left and down the lanes, and Laelius charge the Carthaginian horse "availing himself of the confusion
caused by the elephants"; Livy 30.33.14-16 sends beasts onto the Carthaginian right-wing horse. So the elephant at
the end of the line charging the Roman horse is the first thing to settle (whether a beast ordered at the hastati
should go for a horse body across its front), then the even horse fight (1,500 Italian against 1,980 Carthaginian).

### Open after the rebase (2026-12-11)

The batch (last_line_k, wing_pursuit_k, recall_rear_k, reserve_foe_k on; Zama elite rating out) was rebased by the coordinator onto main after the agent stopped at the usage limit. `tests/horse_return.rs recall_comes_on_the_rear` passed on the batch alone but fails with face_k and rear_hold_k on as well (the recalled horse no longer routes round onto the East line rear). It is marked ignored with this reason until traced.

### Zama's horse fight and the return (2026-12-11)

**`recall_comes_on_the_rear` fixed (un-ignored).** It was not face_k or rear_hold_k (each off alone: same failure). The
recall's first waypoint is a charge distance beyond the end of the line, so on its way the horse came within
`cav_charge_dist` of the line's end body and, sent against a named enemy, charged it there (aspect 0). Now horse on the
recall's route round (`Command::rear_route`, set by the recall, cleared by any new order) takes no target until the route is
ridden, unless an enemy is within 60 m plus its own wheel's sweep (half-diagonal). A scenario's waypoints keep the old
rule: applied to them, Austerlitz s1 had one enemy overlap on a turn.

**Bug fixed: `cav_overlap` (combat.rs).** The engaged width was re-derived from the centres and fell to 1 m when two squadrons
met corner to corner, while `p` was reckoned over the contact's width: the outflanking weight was multiplied up to
60-fold (Zama s1: Carthaginian horse 4, 857 against Italian horse 4's 14). It now uses the contact's width.

**Zama data: the Carthaginian horse's quality 0.82 -> 0.5.** It was typed as Hannibal's veteran Iberian and Gallic horse.
He slaughtered about 4,000 horses he could not ship (Appian Hann. 59) and at Zama "was very poorly off for cavalry"
(Polybius 15.3.5). The horse of his right was raised at Carthage, citizen horse: the library's value for that class
(roman_cav). After this the shock between the fronts is even (117 against 112 for the pair in front of each other).

**Smoke 15 x 2 (BSIM_EVAL_INV=1), base 9898c3e:** mean 71.84 -> 72.91. Gaugamela +5.0, Waterloo +4.9, Cannae +2.5,
Austerlitz +2.1, Pharsalus +2.1, Zama +0.4, Cynoscephalae -0.9, the rest identical. Gaugamela and Waterloo are not traced
(probably the cav_overlap fix). inv: 0 in 30 runs. cargo test passes.

**Still open (Zama k_cav_away, k_cav_rear fail):**
1. Fugitive horse is not driven off. The beaten Numidian allies gallop for ~2 min, are blown (`gallop_blow_s` 150 s,
   their rest 0.3 from the thirst) and are held at walk x 1.6 (about 3 m/s). The pursuers stay in contact and cut them
   down from 330 to 34 in 10 min, 1,700 m south, instead of the wing being chased off the field.
2. The easternmost elephant charges Italian horse 1 at 07:06 (cohesion to 0.26). Polybius 15.12.4-5 has the beasts that
   ran to the right received with javelins, and Laelius using that disturbance against the Carthaginian horse. Italian
   horse 5 then breaks before the charge (p 0.1), and its neighbour is taken in the flank.
