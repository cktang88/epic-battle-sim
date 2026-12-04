# Facing: what the facing-away samples are, the metric fix, command-level change of front, frame_k

Base: origin/main 1f21228 for the classification, rebased to 01953f7, 90043c1 and 5874eac during the work.
Code: `fidelity.rs` (metric, `BSIM_DEBUG_FACE`), `scripts/analysis/realism_audit.py` (`face3`), `cli/main.rs`
(snapshot field `cf`), `tactics.rs` (`cof_k`, `frame_k` 2, `charge_screen_k`), `tuning.rs`, `world.rs`
(three `Command` fields), `command.rs` (`base_processing_min` made `pub(crate)`). `movement.rs` is untouched.
New: `scripts/analysis/facing_classify.py`.

At the defaults, every run is bit-identical to main (15 battles and all micro tests, seed 1, run output
compared line by line). The only difference is the `phys_facing` value, because the metric changed.

## 1. What the facing-away samples are

`BSIM_DEBUG_FACE=1` prints one line per facing-away sample of the physical aspect, with the fields needed to
classify it. `scripts/analysis/facing_classify.py DIR` assigns each sample to the first class that fits, in the
order below. The data is 15 battles × seeds 1-2 on 1f21228: 74,569 facing-away samples out of 286,467
eligible body-minutes, a 26.0% share against the 10% tolerance.

| class | share of eligible | what it is | verdict |
|---|---|---|---|
| A in hand contact (Melee, Lull, or touching an enemy) | 5.3% | 61% face the enemy they are touching; the rest are taken in flank or rear by it. The nearest *free* enemy is a different body. | **metric artefact** (fixed) |
| B "Moving" at < 0.2 m/s | 6.4% | Bodies held up by friends. 10k of them face 150-180° off their goal facing: the movement oscillation, with about-faces every ~40 s (Austerlitz s1, Galicia Musketeers 2/2, 09:02-09:38, stuck at (3468,9433)). | **movement** (movement agent) |
| C screened by a formed friend, facing its command's front | 4.7% | Supports, second lines, reserves behind their own line | **metric artefact** (fixed) |
| D screened, off its command's front | 1.1% | Mostly Moving | real |
| E march column on the move | 1.7% | Austerlitz is 12% of its own samples: columns marching past enemy bodies | real, inside the tolerance's "marches across its front" |
| F turning toward the enemy (goal facing within 60° of it) | 1.8% | A wheel in progress | legitimate, inside the tolerance |
| G turning toward something else | 1.1% | | real |
| H facing its own target, a different enemy | 0.2% | | legitimate |
| I moving on the command front / another heading | 0.7% | | mostly legitimate |
| **J holding the command front, enemy on its flank / rear** | **2.0% / 0.8%** | Hold-order bodies. The enemy mostly stands (Firing or Idle) 100-400 m off. Hastings levy against archers at 200-250 m that it cannot answer; Zama car_second; Waterloo jeannin and bylandt. | **missing command-level change of front** (section 2) |
| K Idle, off its command front (stale) | 0.3% | | real, small |

The stale idle facing is small (0.3%). A fight going on behind the line is class A or D.

## 2. Metric fix (fidelity.rs `fid_sample` and realism_audit.py `face3`, changed together)

- **Bodies in hand contact are not eligible:** act Melee or Lull, or a body touching an enemy (`contacts`).
  - A formed line does not wheel in the press (Polybius 18.26.4, 18.30.4; line_dressing.md).
  - A body's facing in a fight is set by the fight, which it cannot leave. The free enemy elsewhere is a
    neighbour's to face, the same rule as the existing face2.
  - A body taken in flank in melee is an outcome, not a facing error. The cells of `update_second_front`
    model its defence.
- **A screened body passes if it faces its command's front.** "Screened" means the segment from the body to
  its nearest free enemy crosses a formed friend's footprint. "Faces its command's front" means within 60° of
  the facing of its command's order.
  - A support or second line meets the enemy only through the line ahead.
  - Polybius 15.9.7-10 and Livy 8.8.9-11 on the Roman lines; the 1791 second line (drill_manuals_1791_1792.md).
- **The mirror in the audit.** The snapshot carries `cf`, the command's order facing. realism_audit.py has
  `screened()` and `face3_pct`. face and face2 are kept for comparison with earlier reports.
- **Agreement:**

  | | Rust | Python |
  |---|---|---|
  | Zama s1 | 14.6% | 13.9% |
  | Waterloo s1 | 17.1% | 17.3% |

- **Effect: 26-27% → 15.8%** (15 battles × seeds 1-2, mean of run shares). The facing aspect stays failing in
  Austerlitz (36%), Gaugamela (32%), Hydaspes (26%) and Cynoscephalae (26%). Those battles are dominated by
  B (stuck movers) and E (march columns).

| battle | old metric | new metric |
|---|---|---|
| Agincourt | 26.3 | 6.2 |
| Austerlitz | 37.9 | 36.0 |
| Cannae | 13.8 | 5.9 |
| Cowpens | 22.6 | 12.4 |
| Cynoscephalae | 40.3 | 25.8 |
| Gaugamela | 36.8 | 31.6 |
| Hastings | 19.4 | 14.2 |
| Hydaspes | 29.9 | 26.2 |
| Leuctra | 17.9 | 11.4 |
| Marathon | 56.8 | 10.7 |
| Pharsalus | 23.5 | 6.2 |
| Pydna | 29.5 | 19.1 |
| Thermopylae | 8.5 | 5.9 |
| Waterloo | 23.3 | 14.6 |
| Zama | 24.0 | 10.8 |

Marathon's 57% was almost all class A: the Greek wings were locked in melee while the nearest *free* Persian
stood elsewhere.

## 3. Command-level change of front (`cof_k`, default 0)

The mechanism, in tactics.rs (`command_fronts`, `cof_threat`, `cof_wing`, `cof_execute`), runs on every full
perception tick.

**Which commands.** A command that holds its own Hold order (not one cascaded from its parent), with at least
one formed close-order body standing in its line.

**What counts as a threat.** The most urgent enemy body that meets all of these:
- not fleeing and not in melee;
- seen (fog and darkness);
- within 400 m and not screened by friends;
- level with the line or behind it, and outside the 60° front sector. An enemy before the line's front face is
  met on the front, or refused body by body by `front_threat`;
- doing something, not guessed at:
  - coming on (horse faster than its walk),
  - or within its charge distance,
  - or shooting into the line from within its effective range while the line can reply;
- fronting the line (facing it within 60°);
- able to close at its own run sooner than the line could wheel onto it. The outer end marches |angle| × the
  line's length at the quick step.

**Who turns.** The bodies from the threatened end inward, as far as the first one *pinned* by an enemy before
its own frontage. An enemy pins a body if it is within charge distance plus its run over the body's own turn,
the same rule as `change_front` (Polybius 18.26.4).
- If no body is pinned, **the whole line changes front**, wheeled about the threatened end. This is the 1791
  Règlement's changement de front on a base subdivision (art. 619-620). Steuben: the pivot "gains no ground,
  but turns on his heel".
- Otherwise **the free wing is refused**, thrown back on its inner end (Dundas 1788's refused flank;
  second_front.md).
- A rear threat is met by facing about and wheeling the rest (Dundas 1792 no. 16, the countermarch;
  Asclepiodotus 10, metabole and epistrophe).
- Ancient examples:
  - the Libyans at Cannae, who "faced to the right" (Polybius 3.115.9);
  - Caesar's cohorts that "wheeled about" (BC 3.93-94);
  - a Spartan company that wheels "so as to front the enemy" (Xen. Lak. Pol. 11).

**Timing.**
- The leader's order time, as `set_order`, comes first. The threat is checked again when the order arrives.
- Each body then gets a new slot (its present position rotated about the pivot), the new goal facing and axis,
  pace 1 (the quick step, the pace of all wheelings: Dundas 1792, 120 a minute), and rotated `dpos`/`dface`.
- Movement and `displace()` do every move. There are no teleports: 0 in the invariant runs.

**Afterwards.**
- After a whole-line change, the order's front (and the fronts of its cascaded sub-orders) follow.
- Once the threat has gone, and no enemy before the line holds it, the line wheels back to its standing front
  about the same pivot, onto its old ground (Asclepiodotus xii.8).

**Revisions made during development, each measured on 15 battles × 2 seeds:**
- **v1** used a whole line about its centroid. It thrashed at Cannae: the Libyans changed front 6 times in
  45 min.
- **"Pinned by the front"** fixed the thrash but froze long lines at Zama. car_second is 1,780 m long and
  engaged in front.
- **The refused wing** came next.
- **"Free and coming on, or in reach"** removed the reactions to cavalry milling past.
- **"Fronting the line"** removed the last thrash: c6 has idle_off back near base.
- **The return to the standing front** followed the pod A/B, where tests/front_reform_after_fight scored -39.3.
  That test now passes on 2 of 4 seeds. On the other two, the return wheel stalls in the friend-on-friend
  movement deadlock (Line 1 and Line 2 Moving at 0 m/s from 08:18), which is the movement agent's.

**Results:**

| | facing (new metric) | events | audit (seeds 1-2) |
|---|---|---|---|
| base (m0, 1f21228) | 16.49 | | overlap 4.58, xcross 1.26, idle_off 6.39, spread 16.4, holes 16.1, face3 16.67 |
| cof_k 1 (c6, before the return-to-front) | 16.81 | 57 in 30 runs | overlap 5.03, xcross 1.44, idle_off 6.72, spread 17.2, holes 13.8, face3 17.0 |

- **Class J falls from 7.8k to 6.5k samples.** Most of what is left is enemies standing off, not a threat by
  this definition. The largest group is Hastings levy against archers it cannot answer.
- **Pod A/B (fa_base4 vs fa_cof4, 4 seeds, 90043c1):** real battles **+1.4**, UNCLEAR (threshold 40).
  - Hydaspes +4.1, Pharsalus -4.3.
  - Tests: front_reform_after_fight -39.3 (addressed above); second_front_legion +3.3.
- **Physical invariants** (`battlesim inv`, 15 battles × seeds 1-2, friend-overlap pair-ticks): base 20 (all
  Waterloo, as on main), cof_k **4**.
- **Not adopted (default 0).**
  - The facing share does not fall: change of front is not where the remaining samples are.
  - The audit is slightly worse on the means: spread +0.8, xcross +0.2, overlap +0.45.
  - Spread rises by design when a wing is refused, but it is counted by the adoption rule.
  - The re-A/B after the return-to-front revision was not run.

## 4. frame_k retried with the command's front (`frame_k` 2)

The frontal corridor is measured across the facing of the command's order. Under `cof_k` that facing turns with
the line.
- **Facing:** 16.3 vs 16.49.
- **Audit** (f2, seeds 1-2): spread 17.5 (+1.0), holes 14.8, idle_off 6.86 (+0.5), xcross 1.25.
- **Pod:** real battles **-6.7**, UNCLEAR.
- **Physical invariants:** friend-overlap **26** vs 20 (Waterloo +6).
- With cof_k 1 (cf2): pod -7.1, invariants 4, audit spread 18.8.
- **Not adopted:** the invariants rise alone and spread rises with cof_k. The command's front is the right frame
  only once lines change front reliably. Today most of the facing failure is stuck movers and march columns,
  which no corridor frame touches.

## 5. Leuctra: the Theban column frozen in Charging (`charge_screen_k`, default 0)

**Root cause.** In decide_attack, Shock (and FireThenCharge) set `Charging` at any target within charge
distance, whatever lay between. Leuctra s1: the Theban column charged "Lacedaemonian horse 2", which was in melee
with the Boeotian horse 45 m ahead. `displace()` stopped it at its own horse, and it stood at (1610,1510),
Charging at velocity 0, from 13:04 to 13:15.

**Fix.** With a formed friend across the way to the target (`World::screened`), the body does not charge. It
waits in order, Idle, facing the enemy, `goal = pos`. As the horse clears, its advance takes it on. Leuctra s1:
the column is Idle behind the horse from 13:04, edges forward as the horse fight moves, and engages the mora at
13:17.

**Results:**
- **Pod (fa_cs4, 4 seeds):** real battles **-2.9**, UNCLEAR.
  - Pharsalus +10.3, Pydna +5.9, Cannae +6.1; Leuctra -6.3, Hydaspes -4.6, Agincourt -4.4.
  - Tests +29.8: triplex_vs_deep_line +16.6, knights_vs_shield_wall +5.4, pike_vs_horse +3.9.
- **Invariants:** friend-overlap **9** vs 20.
- **Audit (seeds 1-2, 90043c1):**

  | metric | base | charge_screen_k |
  |---|---|---|
  | overlap | 4.96 | **3.07** |
  | rout_thru | 3.02 | 2.67 |
  | xcross | 0.82 | 1.12 |
  | idle_off | 4.83 | 6.50 |
  | drift | 0.77 | 1.57 |
  | face3 | 15.8 | 16.4 |

  drift is the waiting body itself: it is Idle while it edges forward between re-checks.
- **Left at default 0:** the audit is mixed (overlap much better; drift and idle_off worse beyond noise).
  - Recommended flip once drift is handled: keep the waiting body `Moving` at the walk while its goal is ahead.
  - Or flip now on the overlap and invariant gains, if the coordinator reads drift as cosmetic.

### 5b. Revision (coordinator's request): Moving while closing up, Idle only when standing

The revision is on main 5874eac.

**What changed.** A body that is waiting behind a friend now:
- keeps its own front (`axis`);
- closes up along that front, Moving, while the friend stands before its frontage and there is more than its
  support gap (`sup_gap`) + 3 m of ground between them;
- is Idle only when it is up to the friend (within the 3 m dressing tolerance), or when the friend is not
  before its front.

`World::screening_friend` returns the nearest screening friend. `screened` is now `screening_friend(..).is_some()`,
with the same result as before.

**First variant (cs2): facing the enemy while waiting.**
- Leuctra s1: the column closes up Moving from 13:03, stands Idle from 13:05, and engages at 13:08.
- Pod (4 seeds): +23.9; at 8 seeds +9.6. Both UNCLEAR.
- Audit, seeds 1-2:

  | metric | base | cs2 |
  |---|---|---|
  | overlap | 4.69 | 4.12 |
  | xcross | 0.84 | 1.27 |
  | drift | 0.78 | 1.22 |
  | idle_off | 5.66 | **9.21** |
  | face3 | 16.34 | 16.77 |

  The idle_off rise comes from waiting maniples facing a target 90° off their line (Pydna s2, hastati 10 at 15:55).

**Second variant (cs3): keeping its own front.**
- Pod (4 seeds): **+28.7**, UNCLEAR. Only the 4-seed stage was run. The 8-seed stage was cancelled once the
  invariants failed.
- Audit, seeds 1-2:

  | metric | base | cs3 |
  |---|---|---|
  | overlap | 4.69 | **3.80** |
  | xcross | 0.84 | **1.73** |
  | drift | 0.78 | **1.26** |
  | idle_off | 5.66 | 6.60 |
  | face3 | 16.34 | 17.35 |

- drift is still up. A body that closes up and then stands is Idle at both snapshots, with ground covered in
  between. The xcross rise is in Waterloo s1 (batteries against moving bodies), a diverged trajectory.
- Invariants (friend-overlap pair-ticks, 15 battles × seeds 1-2): base 8, cs3 **39**. Of these, 38 are in
  Cynoscephalae s1, all `relief_end`: supports closed up into the maniples they were to relieve.

**Third variant (cs4): sup_gap kept, relief-doctrine lines left to covering_friend and relieve_lines.** This
removes the Cynoscephalae overlaps. Invariants: **8,278**. All but one are Cannae s2: "Libyans E 1 / Libyans E 6
by march, gap -0.1", the known movement stall that any change of trajectory can expose.

**Decision: not adopted (default 0).** By the coordinator's criteria:
- the audit is worse on xcross, drift, idle_off and face3;
- the invariants rise.

Pod was never WORSE (+28.7 at 4 seeds). Re-test once the movement stall is fixed. The cs4 code is what is landed.

## 6. Decisions

| item | A/B (4 seeds) | audit | invariants | adopted |
|---|---|---|---|---|
| facing metric fix (measurement) | n/a (both arms) | face3 mirrors it | unchanged | **yes** |
| cof_k | +1.4 UNCLEAR | slightly worse (spread, overlap) | 20 → 4 | no |
| frame_k 2 | -6.7 UNCLEAR | spread +1.0 | 20 → 26 | no |
| charge_screen_k | -2.9 UNCLEAR, tests +29.8; revised +28.7 UNCLEAR | mixed; revised: overlap better, xcross, drift, idle_off, face3 worse | 20 → 9; revised 8 → 39 (relief), then 8,278 (movement stall) | no (see 5, 5b) |

## 7. What remains

1. **Class B, Moving at 0 m/s (6-7% of eligible, the largest class):** the movement deadlock and goal
   oscillation, with about-faces every ~40 s. Repro: Austerlitz s1, Galicia Musketeers 2/2, 09:02-09:38. It also
   stalls the change of front's return wheel in front_reform_after_fight seeds 1 and 4. → movement agent.
2. **Class E:** march columns passing the enemy within 400 m (Austerlitz). They need columns that form front or
   deploy when passing an enemy that is not threatening them.
3. **Class J residue:**
   - bodies with an enemy standing off on their flank that they cannot answer (Hastings levy against archers);
   - non-leaf commands whose Hold is cascaded from an Attack parent.
4. **cof_k:** re-A/B with the return-to-front revision once the movement stall is fixed.

## 8. Turned away after a charge or a rally (`march_hold_k`, `cav_about_k`, default 1)

**Claim.** Two general engine faults leave formed bodies facing away from their command after a charge or a rally.
Neither is about Waterloo, and both appear at Austerlitz.

1. **(class B above) A march held up by a formed friend never ends.** When the oblique step and the right-hand
   side-step both fail, the body stays `Moving` at 0 m/s for hours, facing its line of march. That is the rear
   for a recoil after a charge (combat.rs sends the refused charge 300 m back). The halt behind a standing friend
   (`sup_hold_k`) existed only for the attack march. The arrival when held (`held_at`, unjam_k) applied only
   within the body's half-diagonal of its place.
2. **Horse at the halt cannot face about.** `about_face_ok` (front_k) let only foot face about. Horse more than a
   right angle off its front had to wheel, and friends at its flanks bar the wheel (`friend_turn_clear`). A body
   that rallied facing its line of flight or recoil kept that facing.

The audit's `idle_off` flags the *Idle* siblings of these bodies: their command's mean facing is dragged round
by the stuck ones (case 1), or the stuck body is itself Idle and turned away (case 2).

**Trace** (main 97dd4d8, `BSIM_DEBUG_MV` and a temporary per-300 s print of mode, act, dest, vel, collide_len
and friend_turn_clear; not committed).

Waterloo, seed 6:
- *2e Cuirassiers.* Refused at 17:07 (t 22000; t 0 = 11:00) and sent back on Withdraw (recoil). From t 23640 to about 32000 (17:34-19:53) it
  stands at (3184,2787), 79 m from its recoil goal: `byfr=true`, `step=0.00`, `f=167`, `gf=7`. 1er and 2e
  Carabiniers are the same, at 39 m and 46 m, with hd 39. The 3e Cuirassiers (Idle at 7 or -9, its front) are
  flagged 36 times against the Roussel mean of 122-168.
- *2nd Light KGL coys 1 and 4.* Hold, `act=Moving`, 80-120 m short of their station from 15:55 to 20:20 (coy 4). The
  side-step alternates right and left (`dir` 53 / -127, `step` 0.7, net way made ~0). Coys 2 and 3 (Idle, -180)
  are flagged against the skewed mean.
- *Royal Horse Guards (Blues).* Rallied by 16:30 (t 19800) at (4147,1585), Hold Idle, `gf=-142`, `f=-25`. The first turn
  step fails `friend_turn_clear` at every sample from 16:30 to the end. The body is flagged 51 times.

Austerlitz, seed 2: Walther dragoon regts 1-4 are flagged 50 times (idle_off detail).

**Fix (extends the existing mechanisms; insert-only).**
- `march_hold_k`: sup_hold_k's halt now also covers move, withdraw and hold marches. The body must have been
  held by a friend for 30 s (barred_k's half-minute) and have made less than a tenth of a walk toward its goal
  (sup_hold_k's 'standing'), after the oblique and the side-step were tried. A recoil halted behind its
  supports is where it was going, and re-forms as on arrival (recoil_t).
- `cav_about_k`: ranked horse faces about by threes at the halt, as foot does man by man. *Instructions and
  Regulations for the Formations and Movements of the Cavalry*, 3rd ed. 1799 (Horse Guards orders of 17 June
  1796; archive.org instructionsand00conggoog, the 1796 first edition read alongside) [V]: the squadron is told
  off "Ranks by three's ... calculated for the retreat of the squadron, by each rank independently wheeling to
  the right about by three's" (p. 3); the word is "Three's about Wheel!" (p. 38); and "the middle man of each
  three will turn on his horse's fore feet, and of the other two, one will rein back, and the other moves
  forward" (p. 52), so the three turns within its own ground and the flank friends do not bar it. This
  replaces Cooper, *Concise System of Instructions* (US, 1830s), Part II, "To Retire in Line" ("FOURS RIGHT
  ABOUT"), kept as a secondary [S] for the same drill by fours. The French an XIII ordonnance was not read
  (Gallica behind a challenge page) [U]. A wedge does not.

A first version halted on first touch (no 30 s, no way-made test). It raised holes in 4 of 4 runs because bodies
stopped before going round. Not kept.

**Counterfactual** (idle_off per snapshot; the other audit columns are in the gate below).

| run | both 0 | march_hold only | cav_about only | both 1 |
|---|---|---|---|---|
| Waterloo s6 | 1.11 | 0.39 | 0.61 | 0.26 |
| Waterloo s4 | 0.85 | | | 0.46 |
| Austerlitz s2 | 0.94 | 0.94 | 0.39 | 0.35 |
| Austerlitz s1 | 0.40 | | | 0.41 |

With the fix on, Walther's dragoons drop off the Austerlitz s2 idle_off list (50 -> 0). At Waterloo s6 the
Blues and the 3e Cuirassiers go 87 -> 0.

Gate (rebased on edec7e2, so after 64dd90b, d98e0a7 and 4af4476; base re-measured there, knobs both 0 vs both 1, same binary):
- **A/B, 15 battles x 24 seeds (local, seeds 0-23): sum +3.1, threshold +-16, not WORSE.** Waterloo 81.3 -> 81.3,
  Austerlitz 77.3 -> 76.8, Cowpens 69.9 -> 69.5, Leuctra 69.6 -> 71.3, Thermopylae 80.3 -> 79.2; every battle within +-1.7.
- **inv: 0** on 15 battles x seeds 1-4 (60 runs: no overlap, crossing, stuck, enemy_in, displacement or leader violation).
- **Realism audit, seeds 1-8** (8-seed mean off -> on; paired diff, its se; the base's seed sd):
  - Waterloo: face3 27.0 -> 24.7 % (-2.3, se 1.0; sd 1.5), face2 34.7 -> 32.1 %, spread 12.4 -> 11.1, idle_off 0.39 ->
    0.23 (-0.16, se 0.06; sd 0.17), holes 3.05 -> 3.49 (+0.44, se 0.32; sd 0.52), relief 0.14 -> 0.23 (sd 0.12).
  - Austerlitz: face3 28.0 -> 27.8 %, idle_off 0.59 -> 0.47 (sd 0.47), holes 1.32 -> 1.75 (+0.42, se 0.20; sd 0.48), edge 0 -> 0.06.
  - Cowpens: face3 23.4 -> 23.0 %, face2 30.1 -> 31.9 % (+1.85, se 0.78; sd 3.7), idle_off 0.05 -> 0.07.
  - Every change is within one seed sd of the base, so the audit is no worse. Holes rise by the same amount at
    Waterloo and Austerlitz (about +0.43 a snapshot), so it is probably real and is the thing to watch. In the two
    traced seeds, the new hole pairs were not bodies that march_hold halted short: Waterloo s6, Landwehr Peine holds
    instead of breaking at 16:00 and its pairs count only then; Austerlitz s2, 21e Ligne 1/2-2/2 and 8e Legere
    2/2-45e Ligne 2/3 ended at their destinations, byfr=false.

**Adversarial re-check on the rebased main (seeds re-traced; the examples above are from 97dd4d8).**
- *Claim 1, the held march, holds as the cause.* Over the BSIM_DEBUG_MV trace (every 30 ticks), I counted bodies
  `Moving` whose position did not change while more than 5 m from their destination, in spells of 10 min or more.
  In Move, Hold and Withdraw orders: Waterloo s6 153,180 body-s with the knobs off and 36,420 with them on;
  Austerlitz s2 81,300 off, 50,580 with cav_about only, 1,440 with both on. The march_hold-only arm was not run on
  current main. The bodies are not the ones named above, because the battle paths changed. 2nd Light KGL no longer
  sticks. On s6 1st Guards light coy 2 (12,720 s, f -175), 4th Line Bn KGL, 2/2nd Nassau and Landwehr Bremervorde
  stood with their backs to the enemy. The 2e Cuirassiers now stick in a held *charge* instead, which this switch
  does not touch (see below).
- *The idle_off link is weaker than first measured.* Waterloo s6 0.45 -> 0.35 (was 1.11 -> 0.26 on 97dd4d8). Over 8
  seeds -0.16 (se 0.06), with face3 -2.3 points.
- *Claim 2, horse unable to face about, holds.* Austerlitz s2: Walther's dragoons give 11 idle_off rows off and
  0 with cav_about only or both on. The Blues case does not recur on s6. Checked against the switch turning horse
  away from the enemy: face3 rows for Idle horse do not rise (s6). The rise in mounted face3 rows on s6 (85 -> 183)
  is 47 rows from one body, 12e Cuirassiers, on a recoil 46-69 m from its goal for 4 h with `byfr=false`. The ground
  or phys::displace stops its step, not a friend, and nothing stands within 160 m. That fault was there before.
- *Not fixed here (separate faults, recorded in BATTLE_TODO):* (a) a march stopped by `displace()` while clear_step
  reports the way clear (byfr=false, blk > 0, position unchanged; Waterloo s6 12e Cuirassiers 16:00-20:00, ground
  cost 4.5; Attack-mode spells at Austerlitz s2 off 11,340 s, on 20,580 s, mostly byfr=0); (b) a charge held up by a
  friend that never stands down (`Attack`/`Charging` at 0 m/s, Waterloo s6 off 44,580 body-s: 2e Carabiniers 4,920
  s, 2e Dragons, 7e Dragons, 8e Cuirassiers, 2e Cuirassiers), which barred_k should end.
