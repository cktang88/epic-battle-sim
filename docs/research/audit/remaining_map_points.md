# The 76 scored map points

Across 15 training scenarios, 76 of 167 scored position observations measure
distance to a fixed map point. The other 91 use 73 live relationships and
18 geographic sectors. These categories describe how the simulation scores
position. Historical confidence varies within each category.

Run `python3 scripts/analysis/historical_coverage.py --json` and sum
`anchors.scored.point`. The [audit](../../../scripts/analysis/historical_coverage.py)
counts each in-run `position` or `disposition` checkpoint with a location once,
excluding setup and zero-weight checks. A `relation` takes precedence over
its diagnostic `pos`. Both scored leader checks use live references.
All 76 points concern commands. The table counts checkpoints, so one command
can appear at several times. Grades come from the scenarios. The last
column counts checks whose subject has children in the order of battle.

| Scenario | Points | A | B | C | Parent command |
|---|---:|---:|---:|---:|---:|
| [Agincourt](../../../scenarios/agincourt.json) | 4 | 2 | 2 | 0 | 4 |
| [Austerlitz](../../../scenarios/austerlitz.json) | 12 | 0 | 9 | 3 | 9 |
| [Cannae](../../../scenarios/cannae.json) | 8 | 0 | 8 | 0 | 2 |
| [Cowpens](../../../scenarios/cowpens.json) | 2 | 0 | 2 | 0 | 0 |
| [Cynoscephalae](../../../scenarios/cynoscephalae.json) | 3 | 1 | 2 | 0 | 2 |
| [Gaugamela](../../../scenarios/gaugamela.json) | 3 | 1 | 2 | 0 | 3 |
| [Hastings](../../../scenarios/hastings.json) | 7 | 4 | 3 | 0 | 3 |
| [Hydaspes](../../../scenarios/hydaspes.json) | 2 | 0 | 1 | 1 | 0 |
| [Leuctra](../../../scenarios/leuctra.json) | 2 | 0 | 2 | 0 | 1 |
| [Marathon](../../../scenarios/marathon.json) | 5 | 0 | 5 | 0 | 2 |
| [Pharsalus](../../../scenarios/pharsalus.json) | 4 | 0 | 4 | 0 | 1 |
| [Pydna](../../../scenarios/pydna.json) | 7 | 0 | 6 | 1 | 0 |
| [Thermopylae](../../../scenarios/thermopylae.json) | 5 | 0 | 5 | 0 | 0 |
| [Waterloo](../../../scenarios/waterloo.json) | 9 | 1 | 7 | 1 | 5 |
| [Zama](../../../scenarios/zama.json) | 3 | 0 | 3 | 0 | 0 |
| **Total** | **76** | **9** | **61** | **6** | **32** |

## Three checks worth revisiting

**Pydna · `pyd_pc_flight`.** [Livy 44.42 as quoted in the grading notes](../grading/pydna.md)
describes flight toward the shore. The 17:00 target comes from the scenario's
own retreat bearing. The [recorded centre](../../../crates/sim/src/sim.rs)
follows fighting bodies while any remain. Test the retreat of fugitives
separately if the shoreline can be located independently. Meanwhile,
`gaps_then_rout` measures whether the phalanx broke.

**Hydaspes · `hyd_d0915_mac_coenus`.** [Arrian 5.16–17 in the grading notes](../grading/hydaspes.md)
places Coenus behind cavalry gathered against Alexander. Neither Indian wing
alone represents [that changing group](relative_macedonian.md). Test whether
the participating horse can be identified across both wings before replacing
the 09:15 estimate. Keep `k_coenus_rear` separate as evidence of contact.

**Austerlitz · `dp_col4_counter`.** [Stutterheim and Sigler](austerlitz_source_check.md)
distinguish Miloradovich's approach near the village from Kollowrath's toward
the crest. The mapped objectives are 1,495 m apart. The parent centre can
look plausible even if both branches are misplaced. Test their north–south
order and whether each reaches its sector. As a control, reverse their order
while keeping the weighted centre fixed.
