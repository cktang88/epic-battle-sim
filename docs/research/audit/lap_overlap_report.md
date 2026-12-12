# Lap and overlap at Thermopylae: why blocks never wrapped a narrower enemy (W12, 2026-12-11)

## Question

The user's Thermopylae screenshot shows the Persian hazarabam meeting the small Greek blocks as rigid rectangles,
turned at odd angles and seeming to run into the Greeks. They never lap round a flank or bend their front round a
narrower block. Should the Persians envelop the Greeks?

From the sources: the Greeks held the narrows precisely so that numbers could not envelop them. Hdt. 7.175-176 [V,
Godley Loeb III]: the way at Thermopylae is narrow, and in front of and behind it only "a single wagon-way"; the
Phocian wall stood at the Middle Gate. On the last day they went out "much farther than before into the wider part
of the strait" (7.223), and they were finally taken from behind by the Anopaea path (7.217-225). So the correct
emergent behaviour has three parts:
- wherever the ground leaves room, a wider, deeper mass laps round the flanks of a narrower block, its outer files
  wheeling round the end of the line;
- where cliffs and the sea press on the flank, it cannot, and the fight stays frontal;
- formed hostile bodies never stand on each other's ground.

## Geometry (step 2): not a data bug

Map (scenarios/thermopylae.json): sea edge y 290-300 and cliff foot y 415 at the Middle Gate wall (x 1700), so 120 m
from sea to cliff, of which ~60 m is firm ground and the rest the seaward marsh (passable, slow; Hdt. 7.176
"marshes and sea"). In the wider part at x 1300: sea at y 235, cliff at y 445, so 210 m (marsh to y 336). The
reconstructions put the 480 BC Middle Gate at roughly 100 m between the shoreline and the cliff (Kraft et al. 1987,
J. Field Archaeology 14, via conduct/thermopylae.md [SEC]; Pritchett, Studies in Ancient Greek Topography, not
retrieved). Herodotus' half-plethron (~15 m) and "single wagon-way" are the West (Phoenix/Anthela) and East (Alpeni)
gates, not the Middle Gate where the fight is. The map is within those bounds, so nothing was changed.

## Metrics (step 3): new, in every eval breakdown

The physical aspect already had `enemy_in`: formed enemies interpenetrating *outside* melee, a hard invariant.
Nothing measured overlap *in* melee, and nothing measured lapping. Added two diagnostics, not scored, sampled once a
minute (fidelity.rs `lap_sample`), printed as `lap/overlap:` in `battlesim eval` and as `enemy_ovl_m2s`,
`flank_lap` and `flank_lap_n` in `--json`:
- **enemy_ovl** (m²·s): hostile footprints on each other, in or out of melee. A body whose cells are its body is
  measured by its cells, otherwise by its box.
- **flank_lap**: the share of eligible flank side-minutes that are engaged. A side is eligible when a formed body in
  hand contact has an opposed (facings > 134 deg apart), wider, formed enemy whose front overhangs that flank by 3 m
  or more, and the strip beside the flank is free. The strip is as deep as the lapping body and as long as the
  flank; free means passable and with no friend of the flanked body on it. The side is engaged when a hostile body's
  cells stand within 1.5 m of the flank behind the front rank.

Debug: `BSIM_DEBUG_LAP=1` prints `lapm` (each eligible side), `ovl` (each overlapping pair) and `wheel` (each wing's
wheel).

## What was wrong (step 4)

Traced in a micro test (tests/lap_overlap.rs, scenarios/tests/lap_open.json: 2,400 Gauls 12 deep, 160 m of front,
against 400 hoplites, 45 m). At the defaults the flank lap was **0 of 76** eligible side-minutes, and the overlap 0.

1. **The overhang never moved onto the flank.** combat.rs `overhang_wrap` decides that a wider line's free wing
   wraps, and deals flank blows for it. Its only geometry is the `seg` curl, and under the lattice (`lattice_k` 3,
   cells are the body) the slots (lattice.rs `lattice_slots`) read `seg` only as a bend *straight forward*. So the
   outer files advanced in parallel past the enemy's flank, 57 m out from it, while flank casualties were dealt by
   files that never stood there. This is the "rigid rectangle" in the screenshot.
2. **Order capped how far the wheel ever got.** The wrap's extent was `min(melee_s/180, 1) x cohesion x drill`. A
   mass at cohesion 0.36 (Median hazarabam 3 on the Spartans, Thermopylae s1) never wheeled past a third of a
   quarter-turn, and at 0.10 past a tenth.
3. **Gates that do not test the ground.** No terrain test: a wing "wrapped" a flank pressed against the cliffs. And
   any friend of the target within 30 m (an unsourced proxy) forbade a wrap, even when the interval left room for a
   wing as deep as the lapper.
4. **Cell size.** A deep mass's cell is a block of 15 files, 12 m wide (MEN_FOOT 60 over a 4-rank band, 0.8 m a
   file). The typical Thermopylae overhang is 9-15 m, so no cell lay wholly beyond the hinge.

Interpenetration: at the engine level, formed-on-formed hostile overlap is ~0 everywhere. Thermopylae measures 2 m²·s
over two runs at the old defaults, and the lattice contact holds enemy cells apart (lattice.md 6). The large
`enemy_ovl` values (Cannae 108 k, Cynoscephalae 1.8 M m²·s at k 0) are all open-order bodies intermingling in melee:
velites with Balearic slingers, loose horse on loose foot. occ_pair lets loose bodies stand among each other by
design (Polyb. 15.12.4). That belongs to W9 (skirmishers). The overlap the user sees between formed blocks is drawing,
not engine state: wings shown advancing straight past the Greek flank (point 1).

## Fix: `lap_wheel_k` (default 0, case for 1 below)

combat.rs `overhang_wrap`, lattice.rs `lattice_slots`, world.rs `Element::lap_wheel`/`lap_hit`, sim.rs (the wheel back):
- Each overhanging wing wheels forward about the enemy's front corner (the hinge). A cell whose centre lies beyond
  the hinge, s along the line and r behind the front, goes to (hinge ± r, front + s) after a full quarter-turn,
  facing the flank, so the rear ranks stand outward from it. The files are on the flank and the ranks outside it,
  never on the enemy's ground.
- The angle grows at a quarter-turn per 180 s times order (`cohesion x (0.5 + 0.5 drill)`). At the start of each
  tick a wing that wrapped nothing on the previous tick wheels back at the base pace. Each wing's progress
  determines its share of the wrap and the resulting flank blows.
- A wing wraps only if the strip it will stand on is passable and held by no other body: as deep out from the flank
  as the wing is, and along the flank's length. This replaces the 30 m neighbour proxy.
- The `seg` curl is not applied when the switch is on, since the wheel replaces it.
- Foot only. A horse line's overlap is `cav_overlap_k`'s (Warnery 1798). With both acting on horse,
  tests/horse_return.rs failed: the West horse's wheel changed the horse fight, so the East horse never fled and
  was never pursued or recalled.

Sources:
- Thuc. 5.71.1: each army's right overlapping the other's left.
- Xen. Hell. 4.2.20: the Lacedaemonians, outflanking the Athenians, wheeled and struck their unshielded side [from
  memory].
- Asclepiodotus Tact. 10 and Arrian Tact. 21-24: the wheel (epistrophe) of a block about its end file [from memory].
- Hdt. 7.175-176 and 7.223 for the narrows.

## Results

Micro tests (tests/lap_overlap.rs, both pass):
- (a) open ground: flank lap 0/76 at k 0, **64/76 (84%) at k 1**, overlap 0 m²·s;
- (b) cliffs 50 m apart: the mass narrows to 41 m to fit the gap, flank lap 0 (no free ground), overlap 0, a frontal
  fight for the whole 37 minutes.

Smoke on e387e9d (main) + this change (foot only), 15 battles x seeds 1-2, BSIM_EVAL_INV=1. Each cell gives
k 0 / k 1:

| battle | fid k0 | fid k1 | d | inv | enemy_ovl m²·s | flank_lap (eligible side-min) | winners |
|---|---|---|---|---|---|---|---|
| agincourt | 74.8 | 80.0 | +5.2 | 0/0 | 0 / 2 | 0.03 (409) / 0.05 (511) | {'en': 2} / {'en': 1, 'fr': 1} |
| austerlitz | 61.8 | 60.1 | -1.7 | 0/0 | 511110 / 405 | 0.19 (12361) / 0.27 (13678) | {'fr': 2} / {'fr': 2} |
| cannae | 60.6 | 66.0 | +5.3 | 0/0 | 108191 / 61688 | 0.27 (3136) / 0.15 (2815) | {'rom': 2} / {'car': 1, 'rom': 1} |
| cowpens | 67.0 | 62.2 | -4.8 | 0/0 | 0 / 0 | 0.04 (83) / 0.01 (86) | {'us': 2} / {'us': 2} |
| cynoscephalae | 64.9 | 67.1 | +2.2 | 0/0 | 1826169 / 24878 | 0.08 (1521) / 0.04 (1538) | {'rom': 2} / {'rom': 2} |
| gaugamela | 75.6 | 74.8 | -0.8 | 0/0 | 38 / 0 | 0.28 (489) / 0.14 (466) | {'mac': 2} / {'mac': 2} |
| hastings | 58.3 | 62.0 | +3.6 | 0/0 | 1 / 0 | 0.08 (938) / 0.08 (811) | {'en': 1, 'nm': 1} / {'nm': 2} |
| hydaspes | 66.2 | 66.7 | +0.5 | 0/0 | 5985 / 15 | 0.40 (581) / 0.14 (447) | {'mac': 2} / {'mac': 2} |
| leuctra | 68.6 | 66.8 | -1.8 | 0/0 | 8 / 0 | 0.23 (265) / 0.28 (429) | {'boeotian': 2} / {'boeotian': 1, 'spartan': 1} |
| marathon | 78.2 | 77.7 | -0.5 | 0/0 | 61 / 7 | 0.17 (1816) / 0.04 (1953) | {'greek': 2} / {'greek': 2} |
| pharsalus | 71.7 | 80.3 | +8.6 | 0/0 | 9 / 129896 | 0.12 (8243) / 0.07 (8145) | {'cae': 1, 'pom': 1} / {'cae': 2} |
| pydna | 76.2 | 72.8 | -3.5 | 0/0 | 30 / 8 | 0.17 (1879) / 0.16 (1432) | {'rom': 2} / {'rom': 2} |
| thermopylae | 81.0 | 82.0 | +1.0 | 0/0 | 0 / 0 | 0.07 (193) / 0.25 (206) | {'persian': 2} / {'persian': 2} |
| waterloo | 73.5 | 79.4 | +5.9 | 0/0 | 308 / 45 | 0.28 (2107) / 0.16 (3328) | {'al': 2} / {'al': 2} |
| zama | 68.9 | 75.0 | +6.1 | 0/0 | 3266 / 8 | 0.22 (3347) / 0.31 (3644) | {'rom': 2} / {'rom': 2} |

Mean 69.83 -> 71.52 (information only; 2 seeds, noise ±3-9 a battle). Invariants are 0 in all 60 runs. Winners
change at 2 seeds:
- Hastings: Normans 2/2, as historically.
- Pharsalus: Caesar 2/2, as historically.
- Agincourt: s2 now French.
- Cannae: s2 now Carthaginian, as historically.
- Leuctra: s2 now Spartan.

**Why it is not on: tests/second_front.rs fails at 1.** `legion_faces_about_phalanx_cannot`: the legion (1,800 men,
6 deep, manipular) breaks at 804 s with or without `second_front_k`. At 0 it breaks at 2,118 s without and never
with. The frontal Gallic mass now laps the legion physically and at full extent, where the old wrap was capped by
cohesion. So the test no longer isolates the facing about (Caesar BG 1.25-26: pinned in front, taken in flank by
the Boii and Tulingi, the third line faced about). Next:
- (a) check whether the frontal mass in second_front_legion.json overhangs the legion (BG 1.25 gives no overlap in
  front; if the layout makes the front mass the wider, move it to match the source);
- (b) or check whether the wrap's full extent at low cohesion is too strong. The old cap had no source either.

Then flip.

**Traced movers** (before the foot-only scope; horse no longer wheels). In every battle that moved, the wheel acts: `BSIM_DEBUG_LAP` `wheel` lines on seed 1, given as
wing-ticks and of them at a full quarter-turn. The moves are the mechanism, not divergence noise.

| battle | wheeling bodies | wing-ticks | at full quarter-turn |
|---|---|---|---|
| Cynoscephalae | Aetolian foot and horse, velites | 6,306 | 1,909 |
| Hastings | the wider fyrd lapping the Norman divisions | 13,000 | 4,207 |
| Hydaspes | Indian infantry, the hypaspists, Antigenes' taxis | 10,718 | 4,418 |
| Agincourt | Camoys' and the King's battles, the archers | 4,330 | 2,120 |
| Cowpens | militia battalions | 1,500 | 171 |
| Pydna | the principes, Thracians, Macedonian horse | 2,960 | 772 |

Thermopylae: flank lap 0.07 -> 0.25, overlap 0. In the wider part (x 1100-1300) the hazarabam lap the Spartans'
open flank. At the wall the Thespians' flank on the cliff side (cliff within 10 m, a hazarabam 14 m deep) is not
lapped, which is the frontal fight Herodotus' narrows imply.

## One-sided cliffs and lulls

`tests/lap_cliff.rs` puts a cliff beside just one flank of the narrow block in
`lap_open.json`. The block faces north and its attacker faces south. A western cliff
should stop the attacker's right wing and leave its left wing free to turn east of the
block. An eastern cliff should have the opposite effect. Both controls check the actual
movement cost on each flank before checking the first wheel.

At first contact (168 s) the blocked wing turned in both cases. `overhang_wrap` measured
the overhang in the attacker's coordinates and checked the same sign in the defender's
coordinates. The two right axes point in opposite directions. The room check now uses
the sign of their dot product to select the corresponding strip. Both mirrored controls
pass. This changes only the existing opt-in foot wheel. The default remains
`lap_wheel_k=0`.

The open and narrow controls in `tests/lap_overlap.rs` also pass. The open case engaged
34 of 68 eligible sides with the wheel on and 0 of 68 with it off. Between two cliffs
there were no eligible sides and no laps. All three runs measured zero hostile overlap.
The historical results above predate the correction.

**The wings unwind after recontact.** In `lap_open.json` with `lap_wheel_k=1`,
`recharge_k=1` and `engage_k=0`, the second lull opened a 3.614 m gap at 456 s.
At 458 s both contact lists were empty, but movement closed the gap to 0.500 m.
At 460 s each body again recorded the other in contact, with 86 s of lull left.

During the lull `melee_phase` skips the pair, leaving both `lap_hit` flags clear.
The next tick unwinds each wing by 0.01745 radians. Both flank strips intersected
the attacking cells at 468 s and neither did at 470 s as the angles fell from
0.801 to 0.784 radians. The gap stayed at 0.500 m. A diagnostic hold starting at
460 s preserved both strips at 470 s with angles of 0.871 radians and zero wrap
blows. The simulator still applies the original decay.

**Proposed implementation.** `Element::lap_wheel` already stores each wing's
hinge and angle. Record the opponent in `overhang_wrap` with one `[u32; 2]` per
body (eight bytes of IDs, `u32::MAX` for none as in `impact_tgt`). Retain the ID
until the angle unwinds to zero. Replace each `lap_hit` boolean with a one-byte
state distinguishing unused, turned, paused in contact and paused apart.
At both `lull_left` assignments in `melee_pair`, mark only wings belonging to
that pair. With `engage_k`, use `standoff_pair`. Hold only on mutual contact
with the recorded opponent, a gap under 2.5 m and a clear strip on that wing.
A distant standoff allows decay.

**Regression.** From 460 through 470 s, both 1.5 m flank strips must intersect
attacking cells, both angles must stay at their 460 s values, `wrap_men` must
stay zero and `wrap_by` empty. Fixing the first lull can change the starting
angles. The 0.871 radian value comes from holding only the second lull. Check
that blocking one strip releases only that wing and a new opponent inherits
no angle. Retain the 50% minimum and require overlap below 1 m²·s.

## Open, next

- Agincourt s2 French win: belongs to W11 (Agincourt). With the wheel the English battles lap the French columns;
  check whether a lapping wing leaves the line it came from open.
- Loose-on-loose intermingling in melee (Cannae, Cynoscephalae, Pharsalus `enemy_ovl` 10^4-10^6 m²·s): belongs to
  W9 (skirmishers).
- The wheel is rigid: files beyond the enemy's depth carry on past its rear corner instead of turning a second
  corner round the rear. Rear envelopment is left to the existing `threat_flank` 2 when wrap_len >= depth.
- Thermopylae's remaining unlapped eligible sides: wraps gated by state (Wavering masses do not wheel), by contact
  elsewhere on that stretch of front, or by oblique facings (> 30 deg off opposed), which the wrap's overhang
  measure along x's front does not see as overhang.
- Resolve the second_front test (above), then flip; 8-seed run for the record (not done here: token budget).
