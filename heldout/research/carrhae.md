# Carrhae, 9 June 53 BC — research notes (held-out)

## Sources
- Plutarch, *Crassus* 23-31 (main narrative; hostile to Crassus, dramatic, written ~150 years later).
- Cassius Dio 40.21-24 (independent but thinner; agrees on the square, the arrows, Publius).
- Ovid, *Fasti* 6.465 (date 9 June).
- Wikipedia, "Battle of Carrhae" (fetched 2026-11-29): Romans ~42,000 (34,000 legionaries per its reading, 4,000 light, 4,000 cav incl. 1,000 Gauls); Parthians ~10,000 (1,000 cataphracts, 9,000 horse archers) with a 1,000-camel arrow train; Roman losses ~20,000 killed, ~10,000 captured, 5-10,000 escaped (whole campaign, including the retreat).
- Modern: Sampson, *The Defeat of Rome in the East* (2008); Sheldon, *Rome's Wars in Parthia* (2010); Hospodor (2022) on the route along the Balikh (the "waterless desert" is Plutarch's colour).

## Cross-check of numbers
| item | Plutarch/Dio | Wikipedia / modern | used |
|---|---|---|---|
| Roman heavy inf | 7 legions | 28-35k | 30,720 (48 face cohorts + 4 reserve + Publius' 8, 480 each) |
| Roman cav | ~4,000 | 4,000 | 2,700 on faces + 1,300 with Publius |
| Roman light | ~4,000 | 4,000 | 4,000 velites + 500 archers |
| Parthian HA | (10,000 total) | 9,000 | 9,000 |
| cataphracts | — | 1,000 | 1,000 |
| Publius' detachment | 1,300 horse, 500 archers, 8 cohorts | same | same (≈5,640) |
| Publius' survivors | 500 taken alive | — | band: detachment losses 0.8-1.0 |
| wounded abandoned at night | 4,000 (Plut. 28) | — | used to floor the battle-day loss band |

Battle-day Roman casualties are not given separately; floor = Publius' ~5,800 + 4,000 wounded left behind (~25%), ceiling well below the campaign's 30,000 → band 0.15-0.45. Parthian losses: no figure; every source implies negligible → ≤5%.

## Modelling choices / components
- Square: 4 faces × 12 cohorts (Plut. 23.4 "twelve cohorts on each side", horse alongside), reserve and light troops inside.
- Cataphracts: shared `french_knight_mounted` (closest armoured shock lancer). **Gap:** no cataphract (armoured horse + kontos).
- Horse archers: shared `horse_archer` / `horse_bow` (range 150 m, pen 0.33, 40 arrows). **Gap:** no heavy composite steppe bow; **mechanism gap:** no ammunition resupply. The camel train is represented by an ammo multiplier (12×) as a proxy: ~1,000 camels × ~5,000 arrows ≈ 550 arrows per archer ≈ 14× the 40-arrow load (my estimate, noted as such).
- Testudo: **gap** — legionary types only allow `manipular`/`deep_mass`; no shield-roof formation with high missile_def and low mobility.
- Orders scripted: Surena's envelopment and harassment, Crassus' light-troop sortie, Crassus' order to Publius, the Parthian feigned flight before Publius and the turn of the cataphracts on him, the Parthian withdrawal at nightfall. Crassus' short advance toward Publius omitted (moving a hollow square is not representable cleanly).
- Times: no clock times in the sources; start 09:30 and the Publius order at 11:30 are design estimates, so event windows are wide and weighted low.
