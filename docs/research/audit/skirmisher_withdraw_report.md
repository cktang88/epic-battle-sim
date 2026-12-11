# Skirmishers fall back before formed foot (skirm_retire_k)

**Defect (user, web viewer, Cannae).** The Balearic slingers stood while the hastati closed. The formed foot
overlapped and engulfed them, and they fought hand to hand. Real light troops shoot, then retire through the
intervals of their own line or round its flanks before formed close-order foot reaches them, and rally behind it:
- Polybius 3.113.6-3.114.1: at Cannae the light troops skirmished first, then withdrew.
- Polybius 15.9.9, 15.12.3-4; Livy 30.33.3, 30.33.15: the velites at Zama fell back through the lanes and to the rear.
- Asclepiodotus 6.1; Arrian, *Tactica* 2.10: the psiloi retire through the intervals.

They are caught only when surprised, cornered or pursued by horse.

## Measure: `skirm_melee` (eval physical aspect, audit, not scored)

Loose-order or skirmisher **foot**, not routed, in hand contact with formed close-order foot, in body-minutes per
run. It is sampled once a minute in `fid_sample`, and the first examples are printed per battle. It appears in the
eval text (`physical (audit, not scored): skirm_melee ...`), in the JSON as `skirm_melee`, and as one line in the
suite summary. Elephants, chariots and batteries (also "loose" footprints) are excluded: they are not the point.

## Trace: Cannae, seed 1

At 06:33 `Balearic slingers 1` met `Velites 1` and stood **in melee with the velites for ~25 minutes**. A body
in melee takes the "in contact: fight" branch of `decide` (tactics.rs), which `continue`s *before* the skirmisher
evasion runs. So the 70 m evasion never fired, and at 07:03 `Hastati R 3` walked into a body that was still
locked with the velites. Only once that contact broke did the evasion run, and its goal was "180 m straight
away", not behind its own line.

Of the possible causes:
- An evade rule that exists but did not fire: **yes**, because of the melee lock.
- The order holding the body: no. Its Skirmish order kept it at the velites, but evasion overrides orders.
- Its way back blocked by its own line: no. Loose men pass friends' files (movement.rs).
- The enemy outpacing it: no (hastati walk 1.3 m/s, slingers run 3.8 m/s).

## Fix: `Tuning::skirm_retire_k` (default 1)

A loose-order (`file_w >= 2`) or skirmisher foot body with missiles, not withdrawing, routed or held by horse,
retires when a formed close-order foot enemy is inside

    d_w = inf_charge_dist + v * t_shot

and is coming on (closing at > 0.3 m/s, charging it, or free and inside its charge distance). It does so **out of
a skirmish melee too**, at a cost of 0.05 cohesion, as in `ha_disengage`.
- `inf_charge_dist` (70 m) is the distance from which formed foot launches its charge.
- `t_shot = 60 / rof` of its quickest missile weapon (weapon data): the time to finish a cast before turning.
  Sling, 5/min: 12 s. Musket, 2-3/min: 20-30 s. Rifle, 1/min: 60 s.
- `v` is the enemy's pace toward it now: its march, or its run once it charges.
- Slingers before a walking legion retire at ~86 m, before a charging one at ~112 m.

The first draft used the enemy's *run* speed throughout. That gave riflemen about 280 m: the Cowpens riflemen
left 500 m early and the US lost 2 of 4 seeds.

**Where it goes (route through the intervals or round the flanks).** Its own line is the nearest set of formed
friends back along its line of retreat, plus those standing level with them. The rule takes the line's intervals
and both flanks as lateral openings and picks the nearest one that lets its front through with 8 m to spare. A
narrower interval is passed in file, at a cost per metre of front overlapped (Polybius 15.9.9: the velites
through the lanes). The route has two points, stored on the body (`skirm_back`, `skirm_gate`):
1. A **gate** before the line at that opening. Well clear of the line, the gate stands as far before the line as
   the body's turned front could reach, so the box rotating along the diagonal sweeps no friend. Nearer, it is
   just before the line.
2. The point 25 m behind the line's rear at the same lateral place. The leg from the gate runs straight back,
   aligned with the axis of withdrawal.

With no line behind it, it goes 180 m straight away. When it arrives it **re-forms there**: while formed enemy
foot is within 300 m it stays, and does not march back out through its own ranks. If a threat reaches it again
(not screened), it starts a new retirement.

**Screened.** A threat that a formed friend stands across the way to is ignored. The second draft had the
Cowpens riflemen cascade from line to line, 700 m to the rear.

**Coordinator addendum (Cannae screenshot, ~07:13).** The velites retired *through* their legionaries: rotated
~30°, overlapping the maniples and clumped. Hence the gate route above, the hold behind the line, and a second
audit counter, **`skirm_own`**: loose or skirmish foot, not routed, whose box overlaps a formed friend's by more
than 0.25 m, in body-minutes per run.

**Cavalry.** Unchanged. A body touching horse is not covered by this rule, and the 200 m cavalry evasion
(`cv_evade_k` etc.) still applies, so horse can still catch skirmishers in the open.

## Bug exposed: the countermarch turned into an enemy (Waterloo s1, `enemy_in` 1). Fixed upstream as `cmarch_room_k`

With the switch on, Waterloo s1 had one `enemy_in` ("+turn"). The 25e & 45e Ligne, deployed into line 6 m
from the 27th (Inniskilling), faced from 178° to -34° in one tick. `front_choice` (tactics.rs) countermarches a
marching foot body by files when the threat is more than 90° off: `e.facing = b`, for any b, with no room check.
The 32° beyond the about-face swung the line's flank 34 m into the 27th. A countermarch by files is exactly an
about-face (the same ground). Now, when the full turn to b would sweep into a body it is clear of
(`turn_room`), it faces exactly about, and the rest is a wheel, which checks its room. The same tick also
showed that `Cause::Lattice` (1024) had no name in `CAUSES`, so the onset printed "+turn" with an empty cause.
It is now named `lattice`. Upstream landed the same fix as `cmarch_room_k` while this item ran. In the rebase it was kept and mine was
dropped. The `lattice` cause name stays.

## Micro test: `crates/sim/tests/skirm_retire.rs`

Setup:
- Side a: a slinger screen (115 m front) at y 1250 skirmishing with velites, and a hoplite line (45 m) holding
  at y 1450.
- Side b: velites at y 1200 skirmishing with the screen, and a hoplite block at y 950 attacking the line.

| | hand to hand with the hoplites | on its own line's ground | behind the line when the foe meets it |
|---|---:|---:|---|
| off | 16 s | 17 s | yes |
| on | **0 s** | **0 s** | yes, round the line's flank; 199 m behind its rear at the end |

## Results after the rebase, 15 battles x 2 seeds (`BSIM_EVAL_INV=1`), switch off → on

The rebased base includes upstream's `cmarch_room_k`, which made the same countermarch fix independently. Mine
was dropped in the rebase.

| battle | skirm_melee off | skirm_melee on | skirm_own off | skirm_own on | score off | score on |
|---|---:|---:|---:|---:|---:|---:|
| austerlitz | 145.0 | 52.5 | 374.5 | 84.0 | 63.9 | 65.5 |
| cannae | 70.0 | 24.5 | 1176.0 | 629.0 | 60.6 | 66.3 |
| cowpens | 0.0 | 0.0 | 33.5 | 47.0 | 67.0 | 68.6 |
| cynoscephalae | 33.0 | 37.0 | 1027.5 | 576.0 | 73.2 | 67.5 |
| gaugamela | 1.0 | 0.0 | 181.0 | 75.0 | 75.6 | 75.6 |
| hastings | 0.0 | 0.0 | 500.5 | 454.5 | 58.3 | 58.7 |
| hydaspes | 0.5 | 0.0 | 13.5 | 17.5 | 66.2 | 67.7 |
| pharsalus | 111.0 | 219.0 | 658.5 | 497.5 | 71.7 | 81.6 |
| pydna | 11.5 | 16.5 | 612.0 | 483.5 | 76.2 | 73.3 |
| thermopylae | 6.0 | 0.0 | 17.0 | 15.5 | 81.0 | 79.0 |
| waterloo | 0.0 | 8.0 | 679.5 | 367.0 | 69.3 | 79.7 |
| zama | 75.0 | 39.0 | 403.0 | 366.5 | 68.9 | 64.0 |
| agincourt, leuctra, marathon | 0 | 0 | 0 | 0 | unchanged | unchanged |
| **total / mean** | **453.0** | **396.5** | **5676.5** | **3613.0** | **70.09** | **71.13** |

Without Pharsalus, `skirm_melee` goes 342 → 177.5.

Pharsalus rises (111 → 219): Caesar's 4th-line cohorts fall on Pompey's archers and slingers after his horse has
fled. Caesar, *BC* 3.93.5: the archers and slingers, left defenceless, were cut down. They are cornered (Evading,
with no way out), which is the allowed case.

Invariants: 30 runs, all zero. `cargo test --release` passes.

**Left (next item).** Most `skirm_own` that remains (3613 body-min) is not this rule's retirement. Candidates:
- skirmishers in Skirmish mode advancing *out* through their own line before any threat;
- screens deployed in or behind their line.

Also still open:
- the score moves in Cynoscephalae (−5.7), Zama (−4.9) and Pydna (−2.9), and the Cowpens checkpoints (first
  draft) need tracing at more seeds;
- the Zama `skirm_melee` remaining (slingers on Hastati E late in the day).

