# What does holding ground establish?

The 15 training scenarios in `historical-v3.7` include 16 `zone_held` checks
across eight battles. Eleven sample a specified time and five sample the end.
All 16 remain in the published score. The proposals below concern a future
grading revision.

## How to read a result

The [judge](../../../crates/sim/src/sim.rs) uses the last recorded sample
at or before the requested time. Each [active, non-fleeing element](../../../crates/sim/src/world.rs)
whose centre lies inside contributes all its remaining men. A side needs
**more than 75%** of those men. Empty or contested ground gives nobody
control. A single passing element can qualify on otherwise empty ground.
One observation cannot establish uninterrupted possession or identify the
command responsible. The [script condition](../../../crates/sim/src/command.rs)
of the same name reads the map flag, which can retain an earlier owner.

## Four maneuvers already measured more directly

Consider retiring these four zone checks from scoring while keeping their
existing alternatives. The alternatives also use reconstructed times.

| Zone check | Evidence and existing alternative |
|---|---|
| [Pharsalus](../../../scenarios/pharsalus.json) `pom_left_turned` | [Caesar 3.93–95](../grading/pharsalus.md) describes a rear attack and a move against the camp by midday. Occupation behind the original left at 13:00 is uncertain. `ph0800_cae_fourth` tracks the fourth line and `k_fourth_left_rear` tests flank or rear contact. |
| [Marathon](../../../scenarios/marathon.json) `shore_taken` | [Herodotus 6.113–115](../conduct/marathon.md) describes pursuit to the ships. The 10:00 marsh rectangle ends at y = 850, short of the modelled ship location at y = 950. `mar_d4_sea` and `k_pursuit_sea` cover the approach and fighting. |
| [Gaugamela](../../../scenarios/gaugamela.json) `oblique` | [Arrian 3.13](../grading/gaugamela.md) describes movement to the right. Any Macedonian unit can satisfy the 07:20 zone check. `gau_d0700_mac_right` tracks the intended wing. Exact displacement and timing relative to contact remain uncertain. |
| [Thermopylae](../../../scenarios/thermopylae.json) `hydarnes_rear` | [Herodotus 7.216, 225](../grading/thermopylae.md) describes a column passing behind the Greeks. It could have left the road sector by 10:30. `th_d3_hydarnes`, `th_d4_hydarnes` and `k_hydarnes_rear` follow the column and its contact. |

## Interpreting the other twelve checks

- **[Austerlitz](../battles/agincourt_austerlitz.md).** The two Pratzen observations and Sokolnitz suit a question about possession. They cannot count changes of hands. The [Telnitz review](../crosscheck/austerlitz.md) flags uncertainty over Friant’s role.
- **[Waterloo](../battles/waterloo.md).** French control of La Haye Sainte at 19:00 and Allied control of Plancenoit at 20:30 fit the reported sequence. Any Allied contingent qualifies at Plancenoit. Hougoumont at 20:00 cannot establish an all-day defence. [A surrounded garrison](../grading/waterloo.md) can still hold a building despite losing the local head count.
- **[Thermopylae](../grading/thermopylae.md).** Herodotus 7.225 supports the stand on Kolonos and the breach of the wall. The 10:30 stand and noon occupation of the Middle Gate are estimates.
- **[Cowpens](../conduct/cowpens.md), [Hastings](../conduct/hastings.md) and [Gaugamela](../conduct/gaugamela.md).** Treat final presence on the rise, crest and baggage ground as inferences. Pursuit can carry victors onward. Arrian 3.14 describes relief of the Macedonian baggage. The capture of the Persian camp in 3.15 concerns a different place.
