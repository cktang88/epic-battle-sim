# Agincourt deployment check

## Relative positions

The eyewitness [*Gesta Henrici Quinti*, ed. Benjamin Williams (1850), XII–XIII, pp. 49–53](https://archive.org/stream/henriciquintian02willgoog/henriciquintian02willgoog_djvu.txt) places York on the English right, Camoys on the left and archers among the divisions. The scenario faces north, so Camoys, Henry and York run west to east. The English start at y = 1560 and advance to y = 1200. The French face south with the van at y = 900, mounted wings to either side, missile troops behind the flanks and the main battle farther north. [Monstrelet, trans. Thomas Johnes, vol. IV, ch. XXXI, pp. 172–176](https://www.gutenberg.org/files/52889/52889-h/52889-h.htm#CHAP_XXXI) describes the English archers in front. Neither account fixes the exact intervals. The 690 m corridor, compass orientation, clock times and 300 m separation after the ordered advance are reconstruction choices.

## Archer melee

[Monstrelet, Johnes CXLVI](command2_report.md#5-citations-marked-from-memory-triggers_reportmd) and the [*Gesta* summary](../conduct/agincourt.md#8-what-the-archers-did) describe archers joining the hand fighting without dating their first encounter. In an [earlier simulation](circ_agincourt_report.md), the French van reached a wedge at 10:57, before the archers received orders to attack. The former 11:35 target was an estimate. `k_archers_melee` now tests participation during the reconstructed 11:10–13:00 phase. One melee tick between either English wing or wedge and the French van or main battle suffices, even if contact began earlier.

## French rear

The *Gesta* describes the rear as “omnes in equis” (p. 49). [Monstrelet, p. 180](https://www.gutenberg.org/files/52889/52889-h/52889-h.htm#Page_180) likewise reports “The whole rear division being on horseback”. [Page 182](https://www.gutenberg.org/files/52889/52889-h/52889-h.htm#Page_182) distinguishes the roughly 600 men retained by Marle and others for a final attack. Their continued mounted status is inferred. The scenario retains 700 for that attack and 900 for withdrawal. Marle commands the attacking group alone. The withdrawing 200 have an unnamed captain.

Four 350-man bodies previously on foot now use the same mounted type as the other 200. Five ranks give each a 70 × 15 m footprint on 75 m centres at y = 480. The 200 remain at y = 420. The rear's weighted centre stays at (1000, 472.5). All 71 starting footprints fit inside the ploughed rectangle with no interior overlaps. The historical sources give no rank count here. The existing `rear_foot` ID preserves the attack order and contact check. Both withdrawal orders still address the remaining groups.

## Seed 1 and the French vanguard

Monstrelet describes the mounted attack failing, the press at the English line and the defeat of the first two French divisions. The [grading notes](../grading/agincourt.md#contact-keyframes-scoring-review-2026-12-01) reconstruct the clock. The 50% rout threshold is also a model choice.

In the archived `historical-v3` seed 1 report (`final-v3.json`), both mounted wings routed by 10:47 (`cav_fails`, `cav_fails_e`). The van met the English men-at-arms at 10:56:12 (`k_van_ma_first`). Missile contact with the van covered 5 of the 15 minutes from 10:55 to 11:10 (`k_arrows_van`). Both press windows were fully covered (`k_van_ma_press`, `k_main_press`), yet the van never reached the rout threshold (`van_routs`). English losses reached 53% (`en_losses`) and reported French captures were 0% (`fr_captured_total`). The passing `k_rear_fled` establishes only that the designated groups avoided melee.

Most of the missile window fell **after** melee began. To distinguish a short approach from ineffective shooting or resilience in the press, trace the van's speed, arrow hits, casualties and cohesion from the first shots through melee. The contact totals alone cannot identify the cause.
