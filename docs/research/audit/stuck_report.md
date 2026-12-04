# Bodies standing at 0 m/s with the way clear, and charges that never stand down (`step_room_k`, `barred_hold_k`)

Two open items from facing_report.md 8 (the march_hold_k re-check, dffeaa5):
1. a march that does not move although every path check says the way is clear;
2. charges held up by a friend that never stand down, which barred_k should end.

Both are general engine faults. Neither is about Waterloo; both appear in most of the 15 battles.

## Measure

`stk.py` (scratchpad `/tmp/claude-0/stk/stk.py`, an extension of the earlier `still.py`) reads a
`BSIM_DEBUG_MV` trace (one line per body every 30 ticks). It counts spells of 10 min or more in which a
non-fleeing body is `Moving` **or `Charging`**, more than 5 m from its destination, and its position does not
change. A temporary debug build adds, per sample, what stopped the step:

| class | meaning |
|---|---|
| byfr | clear_step (the march's path check) reports a formed friend in the way |
| wall | clear_step reports the way clear; displace's `ground_len` (edge_ground_k: the footprint's corners held off a wall) stops the step |
| coll | clear_step reports the way clear; displace's `collide_len` (swept along the path) stops the step |
| press | Charging behind a friend in hand contact, pressing on its back (press_friend). This is by design and not counted as stuck below |
| other | none of these; the body is moved back by something else |

Units are body-seconds, summed over seeds 1-4 of all 15 battles.

## Root cause 1: the march checks a different geometry from the step (`step_room_k`)

The march step makes three checks, and then the step itself runs:
- the terrain look-ahead tests one point: the centre, `depth/2 + 3 m` ahead (movement.rs, `cost >= 99`), and
  slides round an impassable cell;
- `clear_step` tests the footprint **where the step ends** against friends and enemies;
- the step itself (`phys::displace`) is stopped by `collide_len`, which sweeps the footprint **along the path**
  (sweep_k), and by `ground_len`, which holds the footprint's **four corners and edge midpoints** off a wall
  (edge_ground_k).

When the step is stopped by something only the step's own test sees, every check the march makes reports the
way clear. So none of the march's existing rules for a blocked step runs: the oblique (line_room_k 2), the
side-step (unjam_k), the halt (sup_hold_k / march_hold_k) or the stand-down (barred_k). The same zero step is
tried again on every tick, for hours.

Two concrete cases (debug columns `want / coll / ground / made`):
- **Wall.** Waterloo s6, 9e Cuirassiers, t 19,140-31,980 (16:19-19:53), `Attack/Moving`, 46 m from its goal.
  It stands 5 m north of La Haye Sainte's buildings (`building`: horse 99, `blocks_cav`). Each tick: want 0.64,
  coll 0.64, ground **0.00**, made 0. Its centre probe falls on cost 4.52 ground, so the march does not slide.
  Its footprint's corner is on the building, so displace never moves it.
  - The same fault holds the 2/2nd Coldstream at Hougoumont's west wall (t 5,400-7,440, Move) and the French
    battalions charging into the closed Hougoumont perimeter.
- **Swept contact.** Austerlitz s1, 5e Chasseurs, t 12,360-25,320 (3.6 h), `Attack/Moving`, galloping
  (13.9 m a tick). Walther's dragoon regt 4 stands Idle behind its centre (dot -34.7 m), touching
  (gap 5e-4 m). The swept gap along the path is -0.0005 / -0.009 / -0.09 / -0.44 / -0.88 m at 0.001 / 0.01 /
  0.1 / 0.5 / 1 m: the stride cuts the dragoons' corner. At the step's end the footprint is clear (gap 2.74 m).
  - clear_step tests only the end, and ignores a friend whose centre lies behind unless the end overlaps it, so
    it reports the way clear.
  - collide_len stops the step at 0 m on every tick.

**Fix (extends the existing blocked-step logic; it adds no new rule).** `step_room_k` 1. If a formed body's
last step made no way (`vel < 0.1 × speed`), the march asks the step's own test (phys.rs `step_room` =
collide_len, then ground_len):
- If the stop was a formed friend, the body is held up by that friend (`blocked_by_friend`). The existing oblique,
  side-step, march_hold/sup_hold and barred_k then act on it.
- If the stop was the ground, it slides round the wall with the same turns (±0.6, ±1.2, ±1.8 rad) as the centre's
  existing slide round an impassable cell.

Every candidate direction of the oblique, the side-step and the slide is measured by clear_step cut to the
step's own room (`step_room_min`). So the way round that is chosen is one displace will allow. Without this,
the search would pick the same refused direction again.

This fits the planned `movement::free_step` solver (cleanup patch 10): there the `len(dir)` closure is the
site's room test, and `step_room_min` is one call wrapped round the existing clear_step call. The patch is
insert-only. Its one hunk next to free_step's lines (the `let s2 = self.step_room_min(...)` line after each
`clear_step` candidate) folds into free_step's `len` closure.

## Root cause 2: barred_k's stand-down had two exemptions that never lapse, and left out horse (`barred_hold_k`)

barred_k (b) stands a charge down after 30 s held by a friend, except:
- **(i)** when a friend stands before its front, on the grounds that the body presses on that friend's back
  (combat.rs press_friend);
- **(ii)** when an enemy face lies before its own frontage, on the grounds that it can close on that face
  instead (movement.rs).

Horse is left out altogether ("draws off by its own rules").

Trace of Waterloo s6, 2e Ligne 2/2, t 8,160-21,360 (3.7 h `Charging`, `charge_byfr` 72 -> 9,974 s), sampled
every 20 min:
- `sq=true fa=true`.
- The friend ahead is another French battalion, itself held at Hougoumont's wall and in no fight. press_friend
  adds weight only behind a friend **in hand contact** (it is called for a body in a fight), so exemption (i) was
  pressing on nothing.
- The face before its front is the one it was already running at (movement.rs takes the face path from the first
  tick held), and it was held there too. Exemption (ii) gave it an alternative it had already tried, so it never
  lapsed.

Horse has its own end-of-charge rules: the refusal, wall_walk_k and the recoil from a static melee. Each of
them ends only a charge that has reached the enemy. Nothing ends a gallop its own squadrons hold short of the
enemy (Waterloo s2 Guard Lancers 1.9 h, Austerlitz s2 Nansouty's cuirassiers 50 min `Charging` at 0 m/s).

A further flaw in the held count came out on the first fix (Waterloo s1, 1er Ligne 1/2, 42 min at Hougoumont's
wall). The count was reset every tick the body made way. A side-step one way, then back the next tick, makes
way on alternate ticks and none overall, so `charge_byfr` never passed 2 s.

**Fix (extends barred_k).** `barred_hold_k` 1:
- (i) holds only for close-order foot in attack behind a friend in hand contact. These are press_friend's own
  conditions; `friend_ahead_in`.
- "Held" is measured over the whole hold: the way made toward the enemy body charged since the hold began is
  under a tenth of the pace, which is sup_hold_k's 'standing'. It is counted after the face, the oblique and the
  side-step have been tried, so (ii) lapses once held.
- Close-order horse comes under the same stand-down and face path.

## Counterfactual (switches off vs on, same binary, seeds 1-4, all 15 battles)

**All 15 battles, seeds 1-4** (stk.py on the debug build, body-seconds in spells of 10 min or more):

| class | off | on | change |
|---|---|---|---|
| fault 1: wall or swept contact, the way reported clear (Moving + Charging) | 493,112 | 7,228 | -98.5% |
| fault 2: Charging, held by a friend, not pressing | 241,203 | 3,264 | -98.6% |
| march held by a friend (Moving, byfr) | 957,711 | 849,574 | -11% |
| Moving, other | 106,425 | 93,643 | |
| Charging and pressing on a friend in the fight (by design) | 137,071 | 174,040 | |

Per battle, the fault 1 and fault 2 classes (off -> on):
- Waterloo: wall 371k -> 8.7k, held charge 140k -> 0.6k.
- Austerlitz: swept contact 27.6k -> 0.1k, wall 9.1k -> 0, held charge 16.3k -> 0.
- Hastings: swept contact 27k -> 0.6k (the knights against the corner of their own infantry, s1 11,100 s).
- Hydaspes: wall (river edge) 18.7k -> 0.
- Thermopylae: wall 9.3k -> 0.3k.
- Cannae, Pydna, Cynoscephalae: held charge 52k / 16k / 8k -> 0.4k / 0 / 1.4k.
- Agincourt: wall 8.2k -> 0.

**The user's two cases, the earlier scripts** (still.py: still `Moving` spells of 10 min or more; split by whether
clear_step saw a friend; `Charging` counted the same way). Each arm switches on one fix:

| run | off | step_room only | barred_hold only | both (default) |
|---|---|---|---|---|
| Waterloo s6, still Moving (still.py TOTAL) | 150,720 | 36,720 | 129,300 | 54,240 |
| of which no friend seen (fault 1) | 46,620 | 5,400 | 65,400 | 9,960 |
| Waterloo s6, still Charging | 69,180 | 7,620 | 9,960 | 840 |
| Austerlitz s2, still Moving | 25,980 | 2,280 | 10,980 | 18,780 |
| of which no friend seen (fault 1) | 16,140 | 660 | 5,160 | 0 |
| Austerlitz s2, still Charging | 6,540 | 9,300 | 5,580 | 7,260 |

Each class falls when its own switch is on:
- Fault 1 falls with step_room_k.
- The held charge falls with barred_hold_k. At Waterloo s6, step_room_k alone also ends most of the held charges:
  they were French battalions held at Hougoumont's wall.

The Austerlitz s2 'still Charging' that remains is bodies pressing on a friend in the fight, which is by design
(the trace build classes them as 'press'). The Austerlitz s2 still Moving with both on (18,780) is a different
class (below). Its largest part is d'Hautpoul's 3rd cuirassiers, which in this run are on another path
altogether.

**Adversarial check on the claim.**
- *Is the stuck time just moved elsewhere?* The two faults fall by ~98%, and the friend-held march falls too
  (-11%). The pressing class rises (+37k). Those are bodies that by design stand Charging at a friend's back in
  the fight. Their partner is checked to be in hand contact (`friend_ahead_in(i, true)`), so they are not stuck.
- *Do the bodies stand down and then stand Moving instead?* Partly, for horse. An advance on a target held up by
  its own squadrons has no halt: sup_hold_k halts only an advance with no enemy in reach. Example: Austerlitz s2,
  d'Hautpoul cuirassier regt 3, 2.25 h `Attack/Moving`, side-stepping left and right 1.26 km from its target.
  This is a third fault, listed below as still open.
- *Bit-identity.* With both switches at 0 the build is bit-identical to main (eval --json, Austerlitz, Waterloo
  and Cannae, seeds 0-1). The collide_len refactor (`collide_len_by`) changes nothing.

## Gate

Base and variant are the same binary: `{"step_room_k":0,"barred_hold_k":0}` vs the defaults. Main is 63be84e.

**Local A/B, 15 battles x 24 seeds (seeds 0-23).** The pod could not be reached from this session.
```
agincourt          84.1   81.7   -2.4
austerlitz         77.1   77.0   -0.1
cannae             77.6   78.2   +0.5
cowpens            69.7   71.6   +1.9
cynoscephalae      77.3   78.4   +1.1
gaugamela          82.0   82.0   +0.1
hastings           62.8   63.0   +0.2
hydaspes           77.2   76.2   -1.0
leuctra            72.0   73.8   +1.8
marathon           84.4   84.4   -0.0
pharsalus          83.7   82.3   -1.4
pydna              87.9   87.2   -0.7
thermopylae        79.2   80.0   +0.8
waterloo           81.0   79.8   -1.2
zama               80.6   80.4   -0.2
battles 15 seeds 24: sum -0.6 thr +-16 not WORSE (UNCLEAR)
```

**inv: 0** on 15 battles x seeds 1-4 (60 runs: no overlap, crossing, stuck, enemy_in, fug_in, displacement,
cap or leader violation).

**Realism audit, seeds 1-8.** Each line gives the 8-seed mean off -> on, the paired difference with its se, and
the base's seed sd.
- Waterloo:
  - face3 27.1 -> 23.5 % (-3.6, se 1.2; sd 4.1); face 30.9 -> 28.1 %; spread 10.1 -> 9.3.
  - idle_off 0.26 -> 0.30 (+0.04, sd 0.18).
  - **holes 3.27 -> 3.62 (+0.35, se 0.28; sd 0.63)**.
  - edge 0.02 -> 0.06.
- Austerlitz:
  - face 30.0 -> 32.5 % (+2.4, se 1.1; sd 2.3); face2 35.7 -> 38.2 % (+2.5, se 0.9; sd 1.6); face3 27.4 ->
    29.3 % (+1.9, se 1.3; sd 2.6).
  - holes 1.22 -> 1.17. idle_off 0.46 -> 0.51.
- Agincourt:
  - face2 25.2 -> 28.6 % (+3.3, se 0.6; sd 2.9); face3 8.5 -> 10.8 % (+2.3, se 1.2; sd 2.3).
  - idle_off 0.20 -> 0.10; holes 0.86 -> 0.96.
- Cannae:
  - **holes 2.08 -> 3.71 (+1.63, se 0.50; sd 0.99)**; blob 25.6 -> 27.6 (+2.0, sd 1.5).
  - drift_idle 0 -> 0.04.
  - face3 8.0 -> 8.3.
  - Each switch alone: holes +0.82 (se 0.48) with step_room_k, +1.18 (se 0.58) with barred_hold_k.

Every change is within about one seed sd of the base, except the Cannae holes.

**Cannae holes traced** (full detail lists, seeds 1-4, both arms). The hole rows in the fight, before 09:00, are
303 -> 344 (per seed 46-137, within the spread). After 09:00 they are 453 -> 1,076. By then the Romans are gone
and the Carthaginian bodies stand Idle wherever their last fight left them (s3 at 11:00: 67-83 Idle, 3 fleeing,
in both arms). The audit averages over all snapshots, so 4 h of post-battle standing weighs more than the 2 h
fight.
- Before: some of those bodies stood frozen 'Charging' in tight clumps.
- After: they stand down or finish their step.
- The rise is in where the victors stand after the battle, not in the line during it.

Waterloo holes rise by about half a seed sd, as they did with dffeaa5 (+0.44). Austerlitz holes do not rise.

## Still open
- **An advance on a target held up by its own side has no halt.** sup_hold_k halts only an advance with no
  enemy in reach (tactics.rs `let Some((j, d)) = tgt else`). With a target, an Attack march held up by a formed
  friend stands 'Moving', side-stepping on the spot. Examples: Austerlitz s2 d'Hautpoul cuirassiers 3 for 2.25 h;
  Waterloo s1 72e/93e Ligne at Hougoumont for 2.5 h. This class (Mov-byfr) is 850k body-s on seeds 1-4.
- **march_hold_k counts 'held' tick by tick.** A side-step one way and back the next makes way on alternate
  ticks and resets march_byfr. This is the same flaw barred_hold_k fixes for the charge, by measuring over the
  hold. The fix would be the same, in march_hold.
- **An assault on a closed enclosure.** Hougoumont's perimeter has no gap. A charge at a garrison inside slides
  along the wall (step_room_k) or stands down after 30 s held (barred_hold_k); it never reaches the garrison. How
  an assault on a wall is fought belongs to the Waterloo owner and to loophole_k.
- **Free-step compatibility.** The cleanup's `movement::free_step` (dpm/cleanup_paused_10) can take
  `step_room_min` inside each site's `len` closure, and the wall slide is one more free_step site (the candidates
  are the six slide turns, and the first one that gains wins). The candidate lines this patch touches are
  insertions after the lines patch 10 rewrites, so patch 10 needs a one-line rebase at each site.
