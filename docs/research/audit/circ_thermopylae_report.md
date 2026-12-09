# Thermopylae (day 3): battle circumstances as sourced inputs

Agent cp2_. Scenario `scenarios/thermopylae.json`. After `breach_once_k` (86a506b), Thermopylae fell about 5 points
at 4 seeds: the Persian assault columns now hold to about 15% losses where the checkpoints expect quick repulses.
Which circumstances of the last day do the sources give that the scenario does not encode?

## 1. Where the battle stands

Main eecdf21, 8 seeds, battle fidelity 75.2. With `breach_once_k` 0 it is 76.6, so most of the reported -5.0 was
seed noise.

The checkpoints that lose the most points:

| Checkpoint | Result | Note |
|---|---|---|
| `leonidas_killed` | 38-44% of runs | |
| `k_hydarnes_rear`, `th_d3/d4_hydarnes` | | The column is still on the mountain at 10:30 in most runs. Movement/pathing, not mine |
| `spartans_killed` | median 50% of the 300 | |
| `greek_total` | median about 650 against 1,700-3,300 | |
| `th_d4_*` | | The hillock survivors |

In seed 1, Persian melee kills only 35 Greeks in 25,500 engaged man-minutes. The Greeks die in the pursuit and to the
archers.

## 2. Circumstances found

[V] means read this session in Godley's translation (Perseus).

| # | Circumstance | Source | In the scenario? | Action |
|---|---|---|---|---|
| 1 | **The assault companies driven forward by whips**: "the leaders of the companies beat everyone with whips from behind, urging them ever forward" | Hdt. 7.223.3 [V] | Partly. The doctrine `persian_levy_driven` (shock, free pursuit) carried it, but the divisions' motivation was a design 0.2-0.3 | **Encoded**: motivation -0.5 and the gated mechanism `driven_k` (section 3) |
| 2 | Xerxes on his own men: under one master they "might out of fear of him become better than they naturally are, and under compulsion of the lash they might go against greater numbers" | Hdt. 7.103.4 [V] | No | The basis of `driven_k`: the lash, not the men's will, takes them in |
| 3 | The Medes "roughly handled" on day 1; on day 2 "the barbarians fought no better" | Hdt. 7.210.2, 7.211.1, 7.212.1 [V] | No | Supports item 1's value |
| 4 | Many pushed into the sea and drowned, "far more trampled alive by each other" | Hdt. 7.223.3 [V] | Yes: compression `crush` kills 600-2,900 Persians a run, the largest Persian cause | Present (engine) |
| 5 | The Greeks fought "much farther than before into the wider part" | Hdt. 7.223.2 [V] | Yes (the sortie order, the `wide_part` zone, keyframe `th_d2`) | — |
| 6 | "Fighting recklessly and desperately" | Hdt. 7.223.4 [V] | Spartan motivation 0.95, Thespians 0.9 | — |
| 7 | **Most of their spears broken; they killed Persians with swords** | Hdt. 7.224.1 [V] | No | Not encoded (section 5): no source gives a breakage rate or the change in a hoplite's killing power with the sword. The reach rule does not move (2.4 to about 1 m against the Persians' 1.8 m is inside `reach_gap_m` 2.0) |
| 8 | Leonidas' body fought over; the Greeks "routed their enemies four times" | Hdt. 7.225.1 [V] | Checked by k_sortie_fight | The repulses now emerge (section 4) |
| 9 | Hydarnes' men arrive; the Greeks withdraw within the wall to the hillock and are buried in missiles | Hdt. 7.225.2-3 [V] | Yes (scripted on their arrival) | Hydarnes' path is a movement problem |
| 10 | The narrowness of the ground | Hdt. 7.176, 7.211.2 [V] | Yes (map) | — |
| 11 | The Persians' "shorter spears" | Hdt. 7.211.2 [V] | Yes: reach 1.8 against 2.4 | — |

### Value of item 1

Men who go forward only under compulsion fall in the class the library gives -0.5:

- the Thebans held against their will in this battle (Hdt. 7.222);
- the Peloponnesian allies at Leuctra (Xen. Hell. 6.4.15).

All three assault divisions are set to -0.5, because the whips beat "everyone". The archers and Hydarnes' Immortals
are unchanged: they are not sent into the press, and the source says nothing of their will. The citation is in
each division's `motivation_note`.

## 3. Mechanism: `driven_k` (tuning.rs; combat.rs `will_to_close`; scenario.rs `Doctrine::driven`)

Motivation -0.5 alone, through the adopted `unwilling_k`, holds half of each charge short (w = 0.5): the divisions
falter at the Greek spears and stand off. That contradicts Hdt. 7.223.3, where they are urged "ever forward", fall in
heaps, and are pushed into the sea.

- **What it does.** A body whose doctrine sets `driven` has will to close w = 1. The lash takes it in, so
  `unwilling_k` does not hold it short.
- **What it keeps.** Its own low motivation still lowers its starting morale and its steadiness, so it breaks sooner
  once in.
- **Where it applies.** The flag is set in the library doctrine `persian_levy_driven` (ancient.json), whose note
  already cited Hdt. 7.223.
- **What changes.** Only bodies with the flag and motivation < 0 change, which today means Thermopylae's three
  assault divisions.
- **Default 1** (adopted). Ablation: `BSIM_TUNE='{"driven_k":0}'`.

Persian casualties and routs, seeds 1-4, per seed:

| | Persian killed | Bodies routed before the army break | Loss at rout (p50) | Crush |
|---|---|---|---|---|
| Before (design 0.2-0.3) | 2102 / 3699 / 1250 / 1524 | 9 / 22 / 2 / 5 | 17.4 / 12.6 / 22.6 / 14.7% | 1412 / 2938 / 594 / 1001 |
| -0.5 without `driven_k` | 1001 / 448 / 1362 / 432 | 2 / 2 / 5 / 1 | 17.7 / 13.1 / 10.0 / 5.6% | 701 / 288 / 679 / 262 |
| -0.5 with `driven_k` (adopted) | 766 / 1635 / 1623 / 1566 | 3 / 12 / 9 / 6 | 13.7 / 9.2 / 11.0 / 13.0% | 559 / 1072 / 967 / 846 |

With `driven_k` the divisions go in, break more often and sooner (9-14% loss at rout against 13-23%), and are still
trampled. That matches the repeated repulses of 7.225.1. Without it, they hang back at the points.

## 4. Results

Battle fidelity, Thermopylae (`battlesim eval`):

| | Seeds 0-15 | Seeds 16-31 | 32 seeds | Persian wins |
|---|---|---|---|---|
| Before | 76.7 | 80.5 | 78.6 | 30/32 |
| -0.5 without `driven_k` | 79.5 | 81.4 | 80.5 | 29/32 |
| **-0.5 with `driven_k` (adopted)** | 77.0 | 79.4 | 78.2 | 27/32 |

- **Adoption.** Not WORSE (-0.4, noise). The data-only variant scores about 2 points higher but plays the battle
  against the source (section 3), so it is not adopted: realism wins over score.
- **Key checkpoints** (seeds 0-15, before -> adopted):

  | Checkpoint | Before | Adopted |
  |---|---|---|
  | persian_total | 75% | 88% |
  | th_d2_persians | 44% | 56% |
  | th_d4_spartans | 19% | 44% |
  | th_d4_thespians | 25% | 38% |
  | th_d4_archers | 38% | 75% |
  | wall_falls | 88% | 100% |
  | leonidas_killed | 44% | 31% |
  | spartans_killed, median share of the 300 | 0.50 | 0.27 |
  | kolonos_stand | 19% | 6% |

**Gate (engine change).**

- **A/B, 15 battles x 4 seeds, `driven_k` 0 against 1** (with the new data, run locally): the 14 other battles are
  byte-identical (fidelity equal to the decimal). Only Thermopylae moves: 80.3 -> 75.2 at 4 seeds, a sum of -5.1
  against the threshold of 40, so neutral. No other scenario uses a `driven` doctrine.
- **Invariants:** `battlesim inv` on Thermopylae seeds 1-4 gives 0 in every count (cap, enemy_in, friend overlap, stuck, fug_in, leader, initial). The others cannot change.
- **Realism audit, Thermopylae seeds 1-4, 300 s snaps, `driven_k` 0 -> 1:**

  | Metric | `driven_k` 0 | `driven_k` 1 |
  |---|---|---|
  | drift | 0.04 | 0.01 |
  | face3 | 0.82 | 0.55 |
  | face3 rate | 6.4% | 6.8% |
  | holes | 0.32 | 0.37 |
  | blob | 10.0 | 10.0 |

  The audit does not get worse.
- `cargo test --release -p battlesim` passes.

## 5. Still missing

1. **The Greek dead.** Persian foot in melee kill almost no Spartans (0.0008-0.003 per engaged man-minute). The
   Spartans die only in the pursuit and to arrows, so Leonidas and "other famous Spartans" falling in the sortie
   (7.224) rarely emerges, and the 300 end at a median 27-50% killed. This is the melee exchange between heavy
   hoplites and light shield-and-bow foot (protection 0.6 against melee_pen 0.4), an engine question.
2. **Broken spears (item 7).** A mechanism is easy to write: a share of the front's spears broken per minute of
   melee, the body then fighting with its secondary weapon. But no source gives a rate, and no source gives the sword
   hoplite's power against the spear hoplite's. The nearest is Diod. 15.86.2, Mantinea, where most spears broke at
   the first clash; it was not read here. Not encoded.
3. **Hydarnes' column** does not reach the Greek rear by 10:30 in most runs (th_d3/d4_hydarnes, k_hydarnes_rear).
   That is the movement owner's area.
4. **The `driven` flag is inherited** by the archers and the Immortals through the side's doctrine. It has no effect
   while their motivation is positive.

## 6. Why the Persian foot kill so few hoplites (follow-up)

`melee_power` for a Persian sparabara against a Spartan, against the reverse:

| Factor | Persian | Spartan | Ratio |
|---|---|---|---|
| melee | 0.008 | 0.016 | 2 |
| q = 0.5 + 0.7q + 0.2x | 0.92 | 1.37 | 1.5 |
| Penetration: `defeat_prob(melee_pen, protection)` | 0.4 against 0.6 + shield, about 0.25 | 0.55 against 0.2, about 0.92 | 3.7 |
| **Total** | | | **about 11** |

The ratio measured in seed 1 was 17.

**The sources support the gap.**
- At Plataea the Persians were "neither less valorous nor weaker, but they had no armor ... unskilled and no match
  for their adversaries in craft" (Hdt. 9.62.3 [V]).
- What harmed them most was that "they wore no armor over their clothes and fought, as it were, naked against men
  fully armed" (9.63.2 [V]).
- On the second day at Thermopylae "a few of the Spartans themselves were also slain" (7.211.3 [V]).

The low Persian lethality in melee is therefore the sourced equipment gap, not a missing mechanism. I made no change.

**Where the Greek dead came from.** In Herodotus most fell at the end: on the hillock, "the barbarians buried them
with missiles, some attacking from the front ... others surrounding them on all sides" (7.225.3 [V]). That phase is
what the sim misses:

- Hydarnes' column does not reach the rear in time (movement).
- The archers are not in place (th_d4_archers, k_hill_shot).
- The Greek bodies rout under unanswered fire and are captured or dispersed (about 500 of each), where Herodotus has
  them fight "with hands and teeth".

Herodotus also gives the source for broken spears: at Plataea "the barbarians laid hold of the spears and broke them
short" (9.62.2 [V]), as at Thermopylae 7.224.1. Neither passage gives a rate, so broken spears stay unencoded.

## 7. Hydarnes' column reaches the rear

**Why it was still on the mountain at 10:30** (seed 1, 300 s snaps):
1. **The attack was triggered by the first arrival.** The order was keyed on `zone_held greek_rear`. The first company
   to reach the road (one body of ten, 09:42) satisfied it for the whole column. The nine bodies still up the path were
   then sent along the attack's single waypoint (2600,385), straight down through the forest at the cliffs. One stood
   against the cliff tip at (2597,520) from 09:45 to after 11:00. Others reached the road only at 10:50-11:00.
2. **The move's waypoints stopped short.** They ended at (2650,1050), short of the end of the path road at the coast
   road, (2800,700) and (2860,420). Bodies cut the corner toward the cliff.
3. **The pace was `walk`.** Herodotus has the column go "down the mountain as fast as possible" (7.218.3 [V]).

**Fixes (data).**
- Pace quick.
- The via follows the path road to its end, east of the pass. The path ends at Alpenus (7.216 [V]).
- The attack fires when half the column has reached the end of its march: `reached` 0.5. Herodotus has the fight go
  on "until the men with Epialtes arrived" (7.225.1 [V]).
- The Greeks' withdrawal to the hillock still keys on the first of them appearing in the rear.

**What was not changed.** The 09:00 departure is a design value [D]. Herodotus has the descent start soon after dawn
(7.218.3) and Xerxes time his attack to it (7.223.1). But the map's path, about 2.5 km from the Phocian post to the
coast road, is shorter than the real descent, so a dawn start would bring the column down before the sortie. The
departure time compensates for the compressed frame.

**Results** (battle fidelity, Thermopylae):

| | Seeds 0-15 | Seeds 16-31 | 32 seeds | th_d3_hydarnes (0-15) | k_hydarnes_rear (0-15) |
|---|---|---|---|---|---|
| Before | 77.5 | 77.9 | 77.7 | 19% | 56% |
| After | 80.8 | 80.3 | **80.55** | **69%** | **75%** |

`battlesim inv`, seeds 1-4: 0 in every count. Data only.

## 8. Last stand (`last_stand_k`) and the hillock's missiles

**Mechanism** (tuning.rs; scenario.rs `Doctrine::last_stand`; combat.rs `World::last_stand`; morale.rs).
- A command whose doctrine sets `last_stand` has resolved to die where it stands:
  - its bodies do not rout from morale, and do not shed rear ranks or files;
  - they are not broken before a charge;
  - they do not give themselves up.
- They fight on, however low their morale, until cut down.
- The scenario sets it on the Spartiates and the Thespians from the sources (Hdt. 7.220.2, 7.222, 7.223.4, 7.225.3
  [V]). The Thebans and the helots do not get it: the Thebans surrendered (7.233), and no source gives the helots'
  resolve.

**Result with the switch on** (16 seeds, after the Hydarnes fix):

| | Without | With |
|---|---|---|
| Battle fidelity | 80.9 | 78.3 |
| Spartans killed (median share of the 300) | 0.42-0.46 | **0.04-0.17** |
| Thespians killed | 0.42-0.49 | 0.11-0.12 |
| Greek dead (median) | 413-678 | 146-365 |
| k_hill_shot | 12-50% | **75-88%** |
| th_d4_spartans | 38-62% | 62% |

- **Item 3, the hillock's missiles.** With the Greeks standing, the archers do come into position and shoot at the
  hillock (k_hill_shot 75-88%). Without the switch the Greeks have usually routed before that phase.
- **The deaths.** Seed 1: 2,000-7,000 arrow shots from each Persian archer body hit the Spartans and Thespians for
  about 170 casualties in all. Hoplite missile protection is 0.8, plus the shield. Persian melee lethality is low and
  sourced (section 6).
- So in the engine the Spartans died in the pursuit after routing. Once they stand, nothing kills them.

**Not adopted (default 0).** The mechanism is sourced and correct: no rout, no surrender. But it moves the outcome
further from Herodotus: all 300 dead (7.224-225), "buried with missiles" (7.225.3). The scenario carries the flags,
inert until the switch is on.

**Masked mechanism.** What killed men who stood for hours:
- spears broken (7.224.1; 9.62.2 at Plataea);
- exhaustion lowering the defence, not only the blow (fatigue now cuts only the attacker's power);
- arrows into the flanks and rear of a body surrounded "on all sides" (7.225.3).

Until the engine reads exhaustion, broken weapons and all-round shooting into the defence, `last_stand` would keep
the 300 alive.

## 9. The pieces that keep `last_stand_k` off (follow-up)

### (a) Shield side: `shield_hand_k` (combat.rs `shield_aspect`, `protection_from`)

**Check.** The fire geometry judged the flank by aspect only: a missile from either flank met 0.35 of the shield.
No left or right was used, although formations already carry `shield_side` (-1 for the hoplite phalanx, the sarissa
phalanx and the shield wall). From the rear the shield already gave nothing.

**Source.** Thuc. 5.71.1 [V] (Crawley, via livius.org): "fear makes each man do his best to shelter his unarmed side
with the shield of the man next him on the right". The shield is on the left; the right is the unarmed side.

**Mechanism.** With `shield_hand_k` 1, a missile into the flank of a body whose formation has a `shield_side`:
- from the shield side meets 0.7 of the shield;
- from the unarmed side meets none (armour only);
- the mean over the two flanks stays 0.35, so the switch moves no average, only the side;
- the deep-rank "raised shield" term (fire_cover) uses the same share.

Melee is unchanged: it already has the unarmed-flank multiplier (x1.15, `melee_def`).

**Pod gate, 15 battles x 24 seeds: -2.4 (threshold 16), neutral. Adopted, default 1.**
- Largest moves: Hastings -1.2, Cynoscephalae -1.0, Pydna +0.3, Thermopylae -0.2. Every other battle is unchanged.
- Tests sum +0.0.
- Invariants 0 locally on Thermopylae and Hastings (seed 1).

**Seed 1, last stand on, shield side on.** Shots into the Greeks by aspect, with the mean chance a hit defeats the
protection (pen 0.35):

| Target | Aspect | Shots | Defeat |
|---|---|---|---|
| Spartiates | Front | 1,443 | 0.053 |
| Spartiates | Flank | 584 | 0.205 |
| Spartiates | Rear | 214 | 0.205 |
| Thespians (north) | Rear | 66,506 | 0.093 |
| Thespians (south) | Flank / Front / Rear | 27,427 / 21,389 / 16,003 | 0.089 / 0.027 / 0.093 |

- The rear fire is shot from a median 167 m (front 31 m, flank 16 m).
- 66,506 rear shots into the north Thespians make 76 casualties.

**16 seeds, Thermopylae, local:**

| Switches | Fidelity | Spartans killed (median share) | Thespians killed | Greek dead | Leonidas killed |
|---|---|---|---|---|---|
| none | 80.0 | 0.435 | 0.471 | 604 | 44% |
| shield side | 79.7 | 0.399 | 0.395 | 557 | 50% |
| last stand | 77.1 | 0.044 | 0.123 | 303 | 12% |
| last stand + shield side | 75.6 | 0.065 | 0.123 | 168 | 0% |

The shield side is right and sourced, but it is not what keeps the 300 alive. Arrows from the unarmed side and the
rear meet armour alone, and the armour still turns 80-95% of them:
- Spartiate missile protection 0.8 and allied hoplites 0.75 (ancient.json) carry no source. They are above the
  project's own table (melee_armor.md 7.2 [K/D]: bronze cuirass + helmet 0.6, linothorax 0.4). A local test with the
  Spartiates at 0.6 (8 seeds, last stand + shield side) gave 0.084 killed: still far short.
- The Persian archers shoot into the rear from about 167 m. Herodotus has them shooting from all sides
  (7.225.3) but gives no range, so the stand-off is not a sourced gap.

### (b) Exhaustion lowering the defence: no effect to source; not built

- **Boxing.** Dunn et al. 2017 (PLoS ONE 12(12): e0188675, elite amateur boxing, n = 26, per round 1/2/3):
  - Guard-drop time rose: 24.1, 31.0, 34.1 s.
  - Defensive actions did not change significantly: 31.2, 30.5, 29.5.
  - The opponents' %Hit did not change significantly: 27.0, 28.4, 28.9.
  - The authors read the guard drops as pacing, with no effect on outcome.
  - So the best quantitative source shows the guard falls under fatigue while defence does not, within the bout
    (+7% hit rate at most, not significant).
- **Shield-holding.** No study measures shield-holding under fatigue. The arm-elevation endurance studies (static
  arm above the shoulder) do not apply to the aspis: its weight rests on the forearm and shoulder (porpax and
  antilabe).
- **Decision.** No switch. Fatigue keeps cutting only the blow (melee power x(1 - 0.6 fatigue)).

### (c) Spear breakage: no rate; not built

Hdt. 7.224.1 and 9.62.2 say spears broke, but no source gives a rate.

### Re-test of `last_stand_k`

It stays off. With everything sourced in place, standing hoplites still lose about 4-7% to the Persian arms, and
Leonidas is not killed in the sortie when nobody routs.

What remains is data, not mechanism:
- the unsourced hoplite missile protection;
- the archers' stand-off range;
- the low Persian melee lethality, which is sourced (section 6).

Herodotus' "buried with missiles" (7.225.3) needs either a sourced arrow-against-bronze figure lower than the table,
or the archers closing to short range. Neither has a source yet.

### `nerve_once_k` and `driven_k` at Thermopylae (switch-off sweep check)

A switch-off sweep at 8 seeds gave Thermopylae +4.5 with `nerve_once_k` off and +4.0 with `driven_k` off. Checked
locally:

| Variant | Seeds 1-16 | Seeds 17-32 | 32 seeds |
|---|---|---|---|
| main | 80.0 | 79.5 | 79.75 |
| `nerve_once_k` 0 | 81.8 | 78.6 | 80.2 (+0.45) |
| `driven_k` 0 | 79.5 | - | -0.5 at 16 |

- The checkpoint moves at 16 seeds are 2-3 runs of 16 each (for example leonidas_killed 44 -> 62%), within
  binomial noise.
- **What the latch does here.** Faltered charges in seeds 1-6 were 83 with the latch and 93 without. The flips between
  the narrow Greek blocks in the pass re-roll the test less often with the latch on.
- With the latch, the whip-driven divisions go in, as Herodotus has them (7.223.3).
- **Verdict.** Noise. The latch is right for waves, and both switches stay on.

## 10. Arrows by energy (`arrow_energy_k`), and `last_stand_k` adopted

**Data blocker.** The hoplite missile protection had no source: 0.8 for the Spartiates and 0.75 for the allied and
Athenian hoplites. It is now derived (docs/research/params/arrow_energy.md):
- **Bronze.** Williams' law, 55 t^1.67 J, x 0.67. Matthew 2012 gives 38 J at 1 mm and 72 J at 1.5 mm, and Blyth
  31.4-41.2 J. The strike falls on a rounded plate: cos^-1.585 of the angle (Matthew: +10% at 20 deg, +200% at 60
  deg), and the point glances off past 70 deg.
- **Thickness.** 0.8-1.5 mm (Lanphier 2025 n. 14; Jarva; reconstructions).
- **Persian arrow.** 24-52 J at release (Krentz, after Blyth), falling as exp(-r/340 m) (Blyth: 35 J, then 30, 26,
  20 J at 50, 100, 200 m; White 2019 [V]).
- **Cover.** Helmet, cuirass and greaves cover 0.42 of the man. The aspis covers 0.53 from the front, by shield
  side.
- **Linen.** Linothorax stops Persian arrows beyond close range much as bronze does (Aldrete et al. 2013), so the
  cuirass's material does not change the result.
- **What a hit does.** A hit on the unarmoured share (arms, thighs, buttocks, neck) defeats the man. Bronze is
  defeated about 14% of the time at point blank and almost never beyond about 150 m.
- **Shield piercing.** The 25-35 J figure has no verified source, so the aspis is taken to stop the arrow.

Defeat by arrow, old rule against new:

| Aspect | Old | New, 50 m | New, 167 m |
|---|---|---|---|
| Front | 0.027 | 0.29 | 0.27 |
| Rear | 0.093 | 0.62 | 0.58 |

**Code.**
- combat.rs `arrow_defeat` and `energy_defeat` (`plate_defeat_k`: the `plate_defeat` law with a metal factor k).
- data.rs: `arrow_j` and `arrow_decay_m` on weapons; `armour_mm`, `armour_k`, `armour_cover`, `shield_share` and
  `shield_j` on units.
- Data set:
  - `composite_bow`, carried only by the Persian unit types;
  - the Spartiate, allied and Athenian hoplites.
- Every other weapon and unit keeps the old rule.

**Pod gate, 15 x 24 seeds.**

| Gate | Result (threshold 16) | Moves |
|---|---|---|
| `arrow_energy_k` | +2.4, neutral | Marathon 80.6 -> 85.2 (Greek dead 0.002 -> 0.011, band 0.012-0.03); Thermopylae 80.4 -> 78.2 |
| `last_stand_k` on top | +5.7 | all at Thermopylae, 78.2 -> 83.9 |

`arrow_energy_k` is adopted, default 1. `last_stand_k` passes its gate, but its default line was added in a34abf0,
and the landing helper refuses patches that remove recently added lines. So the flip to 1 is left to the coordinator.
Invariants were 0 on Thermopylae and Marathon (seed 2).

**Thermopylae with both switches on, 16 seeds:**

| Checkpoint | Value |
|---|---|
| Fidelity | 83.1 (80.1 before both switches) |
| Leonidas killed | 94% (was 38%) |
| Spartans killed | 0.23 (was 0.05) |
| Thespians killed | 0.21 |
| Greek dead | 442 |
| Persian dead | 990 |
| k_hill_shot | 6% |

**Still short.** Herodotus has all 300 dead. Two things remain:
- The archers stand about 167 m off the rear, and k_hill_shot is low (the last-stand position on the hillock is
  reached in only 6% of runs).
- The deep ranks are covered by raised shields.

Neither has a sourced fix yet. Longbow and crossbow against plate carry no release energy, so the old rule stays
there; that is a follow-up.

## 11. Bug fix: the aspis stops arrows (`shield_stop_k`)

The Hastings agent found a bug in `arrow_defeat` as landed in b40145b: a unit with no `shield_j` had its shield
counted as pierced (`through` = 1), so the shield gave the hoplites nothing against arrows. arrow_energy.md 3 takes
the aspis to stop the arrow, because no piercing figure for it is verified, and the tables there were computed that
way.

The fix is additive. `shield_stop_k`, default 1, sets `through` = 0 when the unit has no `shield_j`. The defeat by
arrow from the front is now 0.29 at 50 m, as the doc's table gives; it was about 0.62 with the bug.

**Pod gate, 15 x 24 seeds, fix on against off:**

| | Change |
|---|---|
| Real-battle sum | -1.2, neutral (threshold 16) |
| Marathon | 85.6 -> 84.1 (Greek dead 0.011 -> 0.006, band 0.012-0.03) |
| Thermopylae | 77.7 -> 77.9 |
| Everything else | unchanged |

**Earlier results.** The section 10 gate results for `arrow_energy_k` and `last_stand_k` were measured with this bug
in place. Thermopylae with `last_stand_k` on, 16 seeds local: 82.4 with the fix, 81.3 without.


## 12. Archers do not shoot over their own men locked hand to hand (`own_melee_k`)

**Root.** In the wide part, Persian archers stood 170-185 m back and lobbed over their own divisions at the Greeks
those divisions were fighting. Arrows did 300-600 of the Spartiates' and Thespians' casualties before 10:00; melee
did a few tens. Herodotus gives that phase as hand to hand (7.223.4-7.225.1). The missiles come at the end, on the
held hillock (7.225.3).

**Sources.** No rule and no number for holding fire was found. The practice they show:

- **Hdt. 9.62** (Macaulay, via Lexundria [V]). At Plataea the Persians "put away their bows and came against them".
  They fought about the wicker shields, then hand to hand by the temple of Demeter. The bow comes before the lines
  close; the same men fight with their hands once they do.
- **Hdt. 7.223-225** [V]. Hand to hand in the wide part. Missiles at the hillock.
- **Arrian, *Ektaxis* [S].** Horse archers form close behind the line "to shoot over it". In contact only the fourth
  rank throws javelins overhead, at a few paces.
- **Issus** (Livius account [S]). The archers fell back through their own lines before contact.
- **Agincourt.** The archers shot into the flanks of the French press, not over their own men.

**Mechanism.** `World::own_melee_risk` uses the engine's own scatter model:
- **Aim and spread.** A lobbed shot is aimed at the centre of the target's depth. It falls short with spread
  sigma_g = `sigma_v_total` / t, the vertical spread at the face over the descent slope.
- **Share that falls short.** S = Phi(-depth/2 / sigma_g) lands short of the target's front.
- **Friends hit.** Each short arrow crosses the friend's ranks in the man-height band over h/t of ground. It strikes
  one of them with 1 - exp(-rho a (h/t + b)), firegeo's crowd law.
- **Which friends count.** Only a friend of the shooter that is:
  - in contact with the target;
  - between shooter and target;
  - ahead of the shooter, before its own frontage;
  - crossed by the line of fire.

  So flank archers shooting into the side of a press are not held.
- **When they hold.** When that share is larger than the shot's chance of striking the enemy, the shooters hold.
  More of their arrows would fall among their own than strike the enemy. This threshold is derived, not sourced.

**Size of the effect.**
- With the composite bow at 175 m: t = 0.49 and sigma_g = 18 m, so about 0.4 of the shots fall among a packed
  friendly division.
- At 15-25 m (the rear archer bodies of Agincourt's wings behind engaged ones) the trajectory is flat, so the
  friends stand in the line of fire and the rule holds as well.

**Local gate** (the pod is down; same protocol: 15 battles x 24 seeds through one.sh, seed blocks 1-12 and 13-24,
switch on against off on one binary):

| | Change |
|---|---|
| Real-battle sum | +0.3, neutral (threshold 16) |
| Thermopylae | 77.8 -> 80.4 (+2.6) |
| Pharsalus | +0.3 |
| Agincourt | 86.75 -> 85.95 (-0.8: rear archer bodies 15-26 m behind engaged archer bodies now hold) |
| Marathon, Hastings, Gaugamela, Hydaspes, Cannae | -0.65, -0.55, -0.3, -0.2, -0.1 |
| Austerlitz, Cowpens, Cynoscephalae, Leuctra, Pydna, Waterloo, Zama | unchanged |

Invariants (`battlesim inv`, 15 x seeds 1-4): all 0. Realism audit, seeds 1-2, summed over the 15 battles:
drift 3.52 -> 3.24, idle_off 9.10 -> 6.84, face3 52.8 -> 52.4, holes 22.2 -> 23.1, edge 3.0 -> 3.3; no worse.
Adopted, default 1. `last_wounded_k` stays parked with the `last_stand_k` flip.

## 13. Hydarnes' descent on the real ground: marching by a route (`route_march_k`)

The terrain agent's real-ground Thermopylae (parked, /tmp/claude-0/dpm/terrain_thermopylae.patch) scored 80.1 -> 75.1
because Hydarnes' ten 1,000-man bodies jammed on the 40% plateau edge. Traced on seed 2, the jam had two causes, and
neither was the frontage. The bodies are 16 m wide by 45 m deep, and the map's mountain path is 34 m wide, so they
already fit on it.

1. **Countermarch.** At 09:00 eight of the ten bodies stood 100-270 m from the path's later legs, after driving the
   Phocians to the peak. The order's route starts at the plateau, (1450,1500). Each body marched back 220-490 m to that
   point, against the bodies filing on behind it, up and down the steep edge. Two of them ended side by side at
   (1785,1400), each unable to wheel past the other, and stood there "Moving" at 0.02 m/s until the end.
2. **Column slots off the road.** A `deploy: column` order put its slots on a straight line back from the
   destination, along the bearing from the command's centroid. For Hydarnes that line runs 100-500 m up the cliff band
   north-west of (2700,380). Once (1) was fixed, the column came down by 09:40 and then jammed at the foot of the path
   for over an hour, each body trying to reach a slot on the cliff.

**Mechanism** (`route_march_k`, command.rs):

- **(a) Joining the route.** A body ordered along a route joins it at the nearest point when a later leg is nearer to
  it than the route's first waypoint. The waypoints of the legs it is already past are dropped. Only legs between
  waypoints count; the last leg, from the final waypoint to the body's place, is its approach and is never joined.
- **(b) Halting on the route.** A column ordered along a route halts on it. The head stands at the destination,
  facing along the last leg. The bodies behind are strung back along the road they came by, each its own depth plus
  the column gap apart. The body furthest along the route takes the head. Each body leaves off the waypoints beyond its
  own slot.

**Results.**

- **Seed 2, real ground.** All ten bodies are down by 09:50, against two still on the plateau edge at 11:00 before.
- **Thermopylae on the real ground** (own_melee_k on, 16 seeds): 75.5 -> 78.4. Gains: k_hydarnes_rear 0.19 -> 0.52,
  th_d4_spartans 0.18 -> 0.41, leonidas_killed 0.44 -> 0.62.
- **Local gate, main's ground, 15 battles x 24 seeds:** +0.2, neutral (threshold 16).
  - Hydaspes +0.2, Thermopylae +0.05, Cannae -0.05.
  - Austerlitz, Cowpens, Cynoscephalae, Gaugamela, Pharsalus, Waterloo and Zama are unchanged.
  - Agincourt, Hastings, Leuctra, Marathon and Pydna have no `via` and are identical by construction (checked on 4
    seeds).
- **Invariants and audit:** inv 0 on 15 x seeds 1-4. Audit seeds 1-2 on the ten battles with a `via`, mixed within noise: drift 2.51 -> 2.56, idle_off 4.20 -> 4.48 (Cannae), holes 16.7 -> 15.8, face3 45.8 -> 45.2. Adopted, default 1.

**Hydarnes' departure (Hdt 7.215-218, 7.223.1).** Tested and not adopted. The sources put the descent under way before
the frontal attack. Hydarnes set out at lamp-lighting and reached the summit at dawn (7.215, 7.217). He took no
further account of the Phocians and went down "as fast as possible" (7.218.3). Xerxes waited until market-filling
time because the descent was shorter than the circuit and ascent (7.223.1). The test keyed the move order on the
Phocians reaching the peak or routing (about 06:40-06:55) instead of the [D] 09:00.

On the real ground with `route_march_k` (16 seeds), the score fell 78.4 -> 68.6. The column's head reaches the coast
road about 40 min after setting out, near 07:40, more than two hours before the sortie ends. It closes on the Greeks
before Leonidas falls: th_d3 is met, but k_hydarnes_rear 0.52 -> 0.06 and kolonos_stand 0.88 -> 0.50.

What reconciles the two is the column's length:

- **On the map.** Ten 16 x 45 m bodies with 10 m gaps make a column of about 550 m, which takes about 10 min to pass
  a point.
- **Single file on a footpath.** 10,000 men at 1.5-2 m a man make a column of 15-20 km. That is 7-9 hours at the
  path's 0.6 m/s, so even two abreast the tail is 3.5-4.5 hours behind the head.

This is also the order of the delay Herodotus implies: dawn to the arrival in the Greek rear after Leonidas' death.
So a file column at the Anopaia's real width would make the early departure and the late arrival consistent. On the
map the path is a 34 m road, wider than the bodies, so a file-column rule at the map's width changes nothing at
Thermopylae. It needs a sourced path width first, and that is a Thermopylae data change (not made here).

## 14. `last_wounded_k` (in at 0), and the `last_stand_k` flip as a gate candidate

The section 10 pod gate passed `last_stand_k` (+5.7, Thermopylae 78.2 -> 83.9), but with it on the Spartans still
ended at about 0.22 killed: the standing bodies' wounded were left as survivors when the body was gone.
`last_wounded_k` (sim.rs, end of battle) counts the wounded of a `last_stand` body that is no longer fighting, on a
field the enemy holds, as dead: Hdt. 7.225.3 (the barbarians "buried them with missiles"), 7.229-232 [V] (none at
the pass lived, save the two away at Alpeni and the messenger). It acts only under `last_stand_k`, so no other
battle can change. Both switches are at 0 on main; the engine at defaults is byte-identical (eval --json, 15 battles
x 4 seeds).

**Re-gate on 32bffa4 (local, pod down), both switches on against main then:**

| | Change |
|---|---|
| Real-battle sum, 15 x 24 seeds | +7.0 (threshold 16); 8 seeds +6.2 |
| Thermopylae | 79.2 -> 86.2 |
| spartans_killed (mean of 4-seed medians) | 0.40 -> 0.88 |
| thespians_killed | 0.48 -> 0.83 |
| Everything else | unchanged (bit-identical) |
| inv, 15 battles x seeds 1-4 | 0 on every count |
| Audit seeds 1-2, 15 battles summed | drift_idle 0.00 -> 0.00, overlap 0 -> 0, face3 292.8 -> 291.6, holes 21.40 -> 21.54, idle_off 7.50 -> 7.48 |

**Later, not adopted.** On ac9e27d (before the Thermopylae marsh) Thermopylae 8 seeds 86.13 -> 88.58. On 3e0a4f1
(marsh and shore landed) Thermopylae 8 seeds 87.99 -> 84.81 (-3.2), spartans_killed median 0.33 -> 0.14, thespians
0.48 -> 0.11, Leonidas-killed checkpoint 0.62 -> 0.34: with the marsh the standing last-stand bodies survive (the
masked low-lethality issue of section 8 returns). The flip (`{"last_stand_k": 1, "last_wounded_k": 1}`) needs the
24-seed gate (scripts/gate/gate.sh) on the current defaults, and a trace of who kills the Spartiates on the marsh
ground, before it is adopted.
