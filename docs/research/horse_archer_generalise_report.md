# Horse-archer switches at Cannae and Hydaspes: root causes and fixes (ha2)

Patch: /tmp/claude-0/ha2.diff (engine plus a debug-only snapshot field; nothing committed; heldout/ not read).
Baseline: main 938d577. All A/B runs are on the pod; local runs were single-seed traces only.

## Recommended switches (podab verdict, full suite, 24 seeds)
HA4 + `ha_bow_only`:1 + `swarm_front_m`:200 + `ha_evade_cav`:1 + `ha_disengage`:1 + `feint_shoot`:1 + `ha_band`:1
+ `loose_turn_clear`:2 + `ltc_pivot`:1 ("C")
- **podab: real-battle sum +1.7 (threshold ±10), verdict UNCLEAR, i.e. neutral.** The two problem battles are now Cannae −3.6 and Hydaspes +4.3. The other changes are Pydna +5.5, Austerlitz +2.8, Cynoscephalae −3.8, Pharsalus −2.3, Zama −1.3, and Gaugamela −0.4. Micro tests: vs_legion 51.6→100, vs_square 86.2→100, camel_resupply 73.6→72.9.
- Same set without `loose_turn_clear`/`ltc_pivot` ("B"): **sum +2.6 (±10), UNCLEAR, i.e. neutral.** Only Gaugamela (+2.3) and Hydaspes (+0.3) move; every other battle is identical. The micro tests score the same as with C.
- Before this work: HA4 + five gave −18.5 / −20.8 at 8 seeds.
- Use C if the held-out battle needs `loose_turn_clear` (the forensic report found it to be the largest single factor there), otherwise B. I could not re-measure the held-out battle with these changes.

## Diagnosis (pod, Cannae + Hydaspes, 8 seeds; base C 73.8 / H 79.9)
| variant | Cannae | Hydaspes |
|---|---|---|
| HA4 | 66.0 | 78.9 |
| ha_standoff alone | 66.0 | 75.7 |
| HA4 without ha_standoff | **73.8** | 76.5 |
| HA4+ha_evade_cav | 66.0 | **68.3** |
| HA4+swarm / +disengage / +feint | 66.0 | 78.9 / 78.3 / 78.9 |
| HA4+ltc2 | 62.8 | 68.3 |
| HA4+ecav+**ha_band** | 66.0 | **77.2** |
| HA4+**bow_only** | **73.8** | 76.0 |
| ltc2 / ltc2+**pivot** (alone) | 74.2 / 74.1 | 74.5 / 76.3 |
| ltc1+pivot (alone) | 64.6 | 77.4 |
| C (all, pivot) | 74.1 | 80.1 |

### 1. Cannae: `ha_standoff` leaks onto javelin horse
The Numidians (javelin, 35 m) are not horse archers. `horse_archer_kind` already excludes them, so ha_evade, ha_shot, ha_flank and the five switches do nothing at Cannae. `ha_standoff`, however, tests only "loose cavalry skirmisher with missiles". It has three effects on the Numidians:
- It holds them off at 84–100 m, so they can never throw at foot.
- It removes their gallop disorder (loose_k).
- It drops flank threats from foot.

The single-seed traces show a different cavalry fight on the Roman left, ending in a chaotic change in the centre: 3 of 8 runs end with the Carthaginian army broken, and Roman losses fall from 0.67 to 0.26. The cohesion part costs the most (masking it alone: 66→71).

Polybius 3.116.5 says the Numidians "neither gained any great advantage nor suffered any serious loss owing to their peculiar mode of fighting … attacking them from all sides". That is a javelin skirmish, not the horse archer's bowshot stand-off.

**Fix `ha_bow_only`=1:** all `ha_standoff` effects apply only to `horse_archer_kind`. Result: Cannae under HA4 is exactly the base again, 73.8.

Still open: in both base and HA4 the Numidians stand in melee with the allied horse and lose a third to two thirds of their strength by 08:00. That is unhistorical, and a separate javelin-skirmish mechanism is needed.

### 2. Hydaspes: horse archers never shoot horse
Bow range is 150 m. Two rules sent the archers off before they were in range:
- The generic skirmisher evasion makes any skirmisher flee horse or chariots within a 200 m gap.
- `ha_evade_cav` makes them flee even standing close-order horse within 168 m.

Trace (seed 1, HA4+ecav): the Dahae swing between Moving and Evading at 200–400 m from Porus' son's cavalry, with no target and quivers at 90–100% after two hours. Even under HA4 alone they spend only 10–30% of their arrows. Arrian 5.14.3 and 5.16.4 have them routing the chariots, and later the Indian left, with arrows. The Indian win and Alexander's death come from a weak, scattered fight on that wing.

**Fix `ha_band`=1:**
- Horse archers take on horse and chariots from the bowshot band, as they already do foot: they hold at 0.8× range and shoot.
- They flee close-order horse or chariots only when these come on at them: charging them, or closing at more than 1 m/s within 2× reach. Standing horse makes them flee only inside the foot's charge reach (84 m).
- The generic 200 m evasion no longer applies to them for horse.
- With empty quivers they fall back instead of riding in.

Sources: Plutarch, Crassus 24–25 ("the Parthians shot as they fled"; they wheeled on Publius' pursuers); Maurice, Strategikon 11.2. After the fix the Dahae spend their arrows on the chariots and the Indian cavalry by 08:10. Hydaspes with ecav goes from 68.3 to 77.2.

### 3. `loose_turn_clear`: frozen turns
`BSIM_DEBUG_EL` trace (Hydaspes seed 1, ltc=2) found 78 blocked turns for the Dahae. The blocked turns are:
- turns by fleeing or evading bodies with the pursuer 2–40 m away;
- ~110° single-tick turns (loose turn rate 1 rad/s × dt).

Each left the swarm facing the pursuer for the whole flight. At Cannae the Numidians (69×72 m, near square) also stuck once touching: movement stops a body 0.5 m short of the enemy, and then any rotation reads as a "sweep".

**Fix `ltc_pivot`=1, in this order:**
1. A turn of more than 90° is an about-face. The footprint is unchanged and the men turn where they stand, as close-order foot already do.
2. The remainder is a rotation about the centre if that is clear.
3. Otherwise a wheel about the end nearest the blocking enemy.
4. Otherwise rotate while stepping back up to 20 m clear of it.
5. Otherwise keep the facing for this tick.

A turn counts as a sweep only if it drives the footprint at least 1 m deeper into the enemy (the last half metre no longer counts).

Result: Dahae blocks fall from 78 to 2 attempts. ltc2 alone: Hydaspes 74.5→76.3; HA4+five+ltc2: Cannae 62.8→74.1, Hydaspes 68.3→80.1. `loose_turn_clear`=1 (foot skirmishers too) still costs Cannae about 9 (64.6), so keep it at 2.

## Switches added (all default 0 = old behaviour)
`ha_bow_only`, `ha_band`, `ltc_pivot` (crates/sim/src/tuning.rs; code in tactics.rs and movement.rs, with citations in comments). The CLI `--snap` now also writes `tg` (fire target) and `am` (ammo fraction), which the debugging needed. The debug print "ltc-block" is under BSIM_DEBUG_EL.

## Caveats
- No Haiku sub-agent tool was available in this session. Sources were checked directly: Polybius 3.116 and Plutarch, Crassus 24–25 (LacusCurtius); Arrian 5.14–16 via docs/research/conduct/hydaspes.md.
- Hydaspes is bimodal, so per-battle 8-seed numbers are ±5. Judge from the 24-seed podab rows.
