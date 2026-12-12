# Macedonian battles · position and order evidence

The texts support relative positions and a sequence of events. Map coordinates below refer to scenario reconstructions. This review compares the deployments, orders and scoring targets without using replay outcomes.

## [Pydna](../../../scenarios/pydna.json)

**Evidence correction.** [Livy 44.41.1–2](https://www.perseus.tufts.edu/hopper/text?doc=Liv.+44.41) assigns L. Albinus and the second legion to the white shields in the middle of the enemy line. Both the original deployment (`ad04238`) and the revised orientation (`54553db`) explicitly name the Leukaspides only under `mac_pl`. The sole group in `mac_pc` is “Phalanx centre”. Livy's broad description of the middle does not establish the boundaries of these model divisions.

The old `pd1610_leg2` target used the midpoint of `mac_pc` at x 2254. It now uses x 2758, the midpoint of `mac_pl` (2506–3010), consistent with `pd1550_mac_pl` and the opponent in `k_leg2_leuk`. This shifts the target 504 m, or 2.52 position standard deviations. Grade B, y 2650, 16:10, facing and uncertainty remain unchanged. The first legion already uses the corresponding midpoint of `mac_pr`.

- [Plutarch, Aemilius 18, 20, 22](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Plutarch/Lives/Aemilius*.html) gives alternative accounts of the river incident, describes the cohorts entering gaps and places victory within an hour of 15:00. Both 16:10 legion checks extend beyond that approximate hour. The exact delays and gap locations are assumptions.
- Livy 44.41 places elephants and allies on the Roman right near the river. Elephants are absent from the scenario. `rom_cav_r` initially holds. The text leaves the precise composition and movement of the allied contingent uncertain.
- Facing increasing y, Macedonian right is lower x. The names and order notes for `mac_light_w` and `mac_light_e` reverse these wings.

## [Cynoscephalae](../../../scenarios/cynoscephalae.json)

[Polybius 18.23–26](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/18*.html) supports Philip's deepened right advancing downhill against the Roman left while his other wing was still forming. The staggered deployments capture that asymmetry. The marching columns and 500 m reform trigger are design choices. The elephants start ahead of the Roman right, but `k_rright_left` measures the whole wing's engagement and cannot establish which troops led.

Flamininus moved from left to right. His initial posting on the right means the 09:20 check misses that transfer. The tribune detached up to twenty maniples from the victorious right. A separate command holding from the start makes the 09:10 check largely a test of deployment before the earliest 09:20 release. Polybius and Livy 33.9 describe a rear attack, [Plutarch, Flamininus 8](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Plutarch/Lives/Flamininus*.html) a flank attack. `k_tribune_rear` accepts either. The precise waypoint is conjectural.
