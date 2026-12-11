# Idle units and target choice: counters, causes, first fix

Question (user, watching the viewer): "a lot of units are generally just staying too still", and "there's
probably a lot of errors around how units engage with which units". The worker built two diagnostic counters,
ranked the causes by unit-seconds and fixed the top cause that was in its own area.

## 1. The counters (`battlesim eval`, not scored; commit 9055636)

Every tick, for each fighting body (fidelity.rs `idle_tick`). Neither army may be broken.

**IDLE** (body-min): a body under an attack, move or hold order, with no enemy in contact or within its
missile range (min 20 m), standing still (< 0.2 m/s), with act Idle or Moving.
- Legitimate:
  - `hold`: a hold order with nothing pending.
  - `reserve`: a hold order with a scripted order for it, or for a superior, still to come.
  - `no_order`.
  - `support`: a fighting friend stands within 150 m before it, toward the foe (Livy 8.8.9-11; Vegetius 3.17).
- Illegitimate:
  - `blocked`: sup_hold, halted behind a friend across its way.
  - `target_gone`: the named enemy command is beaten off or gone.
  - `at_objective`: an attack or move order, standing on its slot, nobody within reach.
  - `other`.
  - `trigger_never`: a `reserve` whose order never came, reclassified at the end of the run.

**TARGETING** (body-min, bodies under an attack order; `eng_tgt` is the enemy `decide_attack` chose to close
with, a scratch field):
- `flank_ignored`: an uncovered flank or rear threat, `threat_by`, while it closes with another enemy.
- `farther`: a steady enemy 1.5x nearer and more than 100 m closer than the chosen one.
- `routed_lock`: the chosen enemy is fleeing or gone, and not in contact.
- `pile`: three or more non-support bodies, wider together than the foe's front plus 2 x depth plus 40 m, close
  with it, while a fighting enemy body within 300 m of it has nobody on it.
- `pike_frontal`: horse in front of a steady hedge (cav_resist >= HEDGE_RESIST).

The per-battle table is printed under `=== SUITE`, with the worst bodies per battle. The JSON carries
`idle_min`, `idle_bad_min`, `target_min` and `target_bad_min`, for hillclimbing. `BSIM_DEBUG_IDLE=<class>`
prints each idle body once a minute: its order, act, chosen enemy, nearest enemy, the distance to its goal and
slot, and the friend it is halted behind.

Two refinements came from traces. Roman principes and triarii, and division columns, standing behind their
front line made up most of `other` and `pile`. They are supports, not idlers or pilers, and now count as such.
After the refinement the totals were: targeting 52.6k -> 9.7k body-min on 4 battles, and pile 49.5k -> ~1.5k
on 15.

## 2. Baseline and ranking (15 battles, 2 seeds, main 4beedde + counters)

Illegitimate idle, body-min per run (`blocked target_gone at_objective other trigger_never`):

| battle | bad | blocked | tgt_gone | at_obj | other | trig_never |
|---|---|---|---|---|---|---|
| austerlitz | 10362 | 1007 | 237 | 8545 | 571 | 2 |
| waterloo | 1797 | 931 | 20 | 374 | 472 | 0 |
| hastings | 1162 | 88 | 415 | 7 | 106 | 547 |
| thermopylae | 1158 | 784 | 301 | 42 | 31 | 0 |
| cynoscephalae | 1113 | 804 | 0 | 128 | 181 | 0 |
| hydaspes | 1073 | 191 | 350 | 356 | 176 | 0 |
| pydna | 997 | 130 | 12 | 15 | 42 | 798 |
| others | < 650 each | | | | | |
| **total** | **20546** | | | | | |

Targeting total: 10.8k body-min. The largest classes are pike_frontal (Hastings 2.5k: Norman horse at the
shield wall, which is the historical conduct) and farther (Cannae 0.9k, Waterloo 0.7k).

At seed 1 on dd3e8e2, before W4's Zama work landed, `trigger_never` was 24k: Zama 19k, the principes and
triarii waiting on "car_second 50% routed". On 4beedde it is about 0.

## 3. Causes (traced, seed 1)

1. **at_objective, Austerlitz (8.5k).** Batteries and battalions stand on the point they were sent to take,
   with no enemy within their perception or engage reach, for 3-4 h. They include IV Corps batteries 2-3,
   Kursk and Vladimir Musketeers, and the 95e Ligne. obj_done_k 4-6 deliberately holds a command on its taken
   ground when every enemy within the commander's 1500 m look is already engaged with friends, to stop
   commands marching across the field to join others' fights. A sourced "support the nearest fight / march
   to the guns" rule would undo that decision, so it needs its own A/B. **Not fixed: handoff** (command.rs
   obj_done_k).
2. **blocked behind another command holding its post (Waterloo 0.9k, Cynoscephalae, Austerlitz).**
   - Waterloo s1: 1er Leger 1/2-2/2 (Soye) stood 479 min each behind Pire's 6e Lanciers, 380 m short of their
     goal: `sup_on=6e Lanciers[pire]/Hold/Idle`.
   - Cynoscephalae s1: Legio I triarii stood behind the tribune's principes, on Hold.
   - sup_line_k marches round a friend that is not "its line", but `line_ahead` counts any friend *drawn up
     ahead* as its line, so a holding body deployed in front barred the attack for good. **Fixed: sup_pass_k
     below.**
3. **blocked in a column queue, Thermopylae (0.8k).** The Immortals' flank column 1-5, 7 and 8 stand in a
   chain behind Immortals 6, which is "Moving" at 0.1 m/s on the mountain path. This is a movement or path
   jam at the column's head, not target choice. **Handoff.**
4. **trigger_never / target_gone.** These are scripted conditions that do not occur in a run: Pydna 0.8k,
   Hastings 0.5k, Agincourt rearguard. They depend on the scenario and its battle owner. Listed in the
   per-battle table for those owners.

## 4. Fix: sup_pass_k (on)

`line_ahead` (tactics.rs) no longer treats another command's body on a hold order as the line a body on an
attack or move march supports. Through sup_line_k, the march goes round it after the 30 s look, as it does
round any other friend's body.
- Sources: Règlement of 1 Aug 1791, titre V, "passage des lignes"; Livy 8.8.9-12.
- The support still stands behind its own command's bodies, and behind a line ahead that is itself attacking
  or marching.

Micro test `crates/sim/tests/sup_pass.rs`: a column sent 300 m past a friend of another command on hold.
- sup_pass_k 0: halted 1070 s, ends 206 m short.
- sup_pass_k 1: halted 30 s (the look), ends 12 m short.

Smoke, 15 battles x seeds 1-2, BSIM_EVAL_INV=1: **inv 0** in all 30 runs, at both settings. `cargo test
--release` passes.

| battle | fid k0 | fid k1 | idle bad k0 -> k1 | blocked k0 -> k1 |
|---|---|---|---|---|
| austerlitz | 72.8 | 71.2 | 10362 -> 10591 | 1007 -> 911 |
| cynoscephalae | 77.1 | 80.9 | 1113 -> 1360 | 804 -> 865 |
| pharsalus | 83.0 | 83.2 | 514 -> 168 | 0 -> 0 |
| pydna | 81.1 | 80.5 | 997 -> 997 | 130 -> 130 |
| waterloo | 77.9 | 79.7 | 1797 -> 2477 | 931 -> 199 |
| other 10 | identical | | | |
| **mean** | **77.1** | **77.3** | 20546 -> 21355 | |

What moved:
- **Waterloo.** 1er Leger passes Pire's lancers and reaches Hougoumont. Blocked falls 931 -> 199. It then
  stands on its objective (at_objective 137 min). Downstream divergence makes 1.2k of `trigger_never` appear
  in one run.
- **Austerlitz.** Perm Musketeers 2/2 now passes and stands on its objective, which feeds cause 1.
- **Cynoscephalae.** The run diverges after an early pass. The Legio I triarii still stand behind the
  tribune's principes: round_flank finds no free way, so this case remains.

Every move is within 2-seed noise. The total illegitimate idle rises slightly because bodies freed from
`blocked` mostly end in `at_objective`, the next cause.

## Next

- Cause 1 (obj_done_k, at_objective) is the largest remaining idle source.
- Thermopylae's column-head jam (cause 3).
- The targeting `farther` class: Cannae 0.9k, Waterloo 0.7-1.2k (4e Lanciers, 4e Leger). Trace whether
  `front_enemy` beats a nearer enemy because of the order_stick or ordered-target overrides.

## 5. Fix: obj_next_k (on), cause 1 (commit b6facfb)

Trace (Austerlitz s1, 09:00-13:50, 8.3k body-min at_objective). The bodies stood under their Attack-on-a-place
order, not under the obj_done_k 4 hold (that hold counts as legitimate `hold`, so it was hidden). Three things
kept the objective-taken step in leader_ai from re-tasking them:
1. `planned` (~3.6k): any order still to come for the command or a superior skipped the step. Drouet and
   Rivaud stood on Bernadotte's 09:00 place from 09:36 until his 12:20 order. Thiebault and Morand stood on
   the Pratzen waiting for St-Hilaire's conditional 12:00 order.
2. Leaderless commands (~3.4k): the corps' and columns' batteries (soult_arty, col2_arty, lannes_arty ...)
   have no commander of their own, and leader_ai skipped them.
3. busy_near hold (obj_done_k 4): every enemy near is engaged with friends, so the command holds.

Fix, one switch `obj_next_k` (tuning.rs, doc and sources there): (a) instead of the busy hold, the command is
sent on against the nearest engaged enemy, with obj_done_k 5's near-part aim: march to the guns. (b) A pending
plan order no longer blocks the step; the order supersedes when it comes. (c) A leaderless command is sent on
by the nearest commander above. Attested holds (Hold orders, reserves) are untouched. Sources: Soult off the
Pratzen onto the Allied left (Duffy 1977 pp. 130-140; Goetz 2005 ch. 11; 30th Bulletin).

Micro test `tests/obj_next.rs`: a division on its taken point, with the only enemy 500 m off at blows with a
friend, plus a leaderless command. k0: they end 475 / 484 m from the foe. k1: 81 / 125 m.

A/B at Austerlitz s1-2 (fid / illegit idle / at_objective / hold body-min):

| config | fid | illegit | at_obj | hold |
|---|---|---|---|---|
| obj_done_k 6 (old) | 73.7 | 10748 | 8307 | 13120 |
| obj_done_k 6 + obj_next_k 1 (new) | 72.5 | 3548 | 1535 | 11664 |
| obj_done_k 3 | 72.9 | 10473 | 8222 | 14490 |
| obj_done_k 3 + obj_next_k 1 | 72.8 | 5031 | 2626 | 20364 |

Lowering obj_done_k alone does not touch the idle. Causes 1 and 2 above carry it.

Smoke, 15 battles x s1-2. BSIM_EVAL_INV=1: **inv 0** in all 30 runs. `cargo test --release` passes.
**at_objective 9320 -> 2368 body-min** (Austerlitz 8307 -> 1535, Hydaspes 397 -> 250, Thermopylae 43 -> 13).
Illegit idle 22969 -> 13990. Mean fid 76.2 -> 77.1 (information).

| battle | fid k0 -> k1 | traced (s1 objective events) |
|---|---|---|
| thermopylae | 85.2 -> 91.9 | The Greek rearguard (Spartiates, Thebans, Helots) goes on from its places against the Persian first division at 08:53-08:58: the last day's sortie into the wider pass (Hdt 7.223). |
| hydaspes | 73.1 -> 77.8 | Alexander sends Cleitus and Ariston on against the elephants and the infantry 07:11-10:17, where before they held. hyd_d0900_ind_inf FAIL -> PASS (the crowding, Arrian 5.17). |
| hastings | 64.5 -> 66.1 | The Franco-Flemish archers go on against Gyrth's wing at 13:17. |
| austerlitz | 72.6 -> 71.4 | Bernadotte's divisions and the batteries go on. Within 2-seed noise. |
| gaugamela | 83.6 -> 82.2 | The sarissophoroi go on against the Bactrian horse at 07:23 (Arrian 3.13). Noise. |
| waterloo | 77.6 -> 78.4 | Durutte goes on against Saxe-Weimar at Papelotte at 14:35, and Milhaud's divisions against the centre at 15:50-16:07. k_counter_charge 4.0 -> 1.66. Its bad idle rose 1269 -> 1645: trigger_never 0 -> 410 and blocked 213 -> 352, from the run diverging; at_objective did not move (342 -> 333). |

Not in scope: the Pydna river guard is sent on into Perseus' horse (k_cav_never, silence_audit.md). It comes
from obj_taken re-tasking that existed before, and is identical at k0 and k1.
