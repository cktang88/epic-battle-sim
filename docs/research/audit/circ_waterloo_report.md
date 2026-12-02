
## Eighth landing: P4, Kempt and Pack go back to the ridge (data)

**Trace (seed 2, after horse_lane_k).**
- Picton's two brigades kept the 13:30 order to attack d'Erlon all afternoon.
- Pack's brigade followed the beaten columns down to y ~3100 by 15:30, on the French side of the valley.
- Kempt's brigade stood at y 2200-2860 when Milhaud's cuirassiers came at 16:10, so Ney's horse fought Kempt instead
  of the squares on the ridge.

**Source.** Siborne 1848 pp. 426-427 [V]:
- After d'Erlon's attack, "the French ... had disappeared behind the foremost ridge of their position, to collect
  and re-form their scattered remnants".
- "Pack's and Best's Brigades closed to their right upon Kempt's, so as to fill up the interval occasioned by the
  retreat of Bylandt's Dutch-Belgian Brigade; and the Knoll in front of Kempt's Brigade was again occupied by three
  Companies of the 95th Regiment."

**Encoded.**
- Kempt and Pack move back to the centre of their own starting line, (4610,1935) and (5130,1935), facing 180, in
  line.
- The trigger needs both: the brigade has itself fought (`fought`), and d'Erlon's corps is half in flight. The half
  is [U].
- A first version with d'Erlon 30% routed alone fired at 13:56, before Pack had charged, so it was not used.

**Results** (16 seeds on 122a381).

| | fidelity | k_cav_squares | union_destroyed | hougoumont_held | k_heavies |
|---|---|---|---|---|---|
| main | 77.7 | 0.57 | 0.84 | 0.66 | 0.19 |
| this landing | **77.9** | **0.78** | 0.91 | 0.69 | 0.16 |

- inv 0 on seeds 1-4.

## Austerlitz: the Russian Guard by Blasowitz (tried, not landed)

**Encoded for the trial.**
- A Blasowitz zone.
- Bernadotte's 09:00 attack aimed at the village, not 700 m short of it.
- The Guard infantry's attack aimed at Bernadotte once Blasowitz is French. Stutterheim pp. 109-110: "Blasowitz ...
  was attacked, and carried by the corps under Marshal Bernadotte. The Grand Duke ... advanced in line upon the
  enemy's columns".

**Result.** 8 seeds 74.5 -> 72.1. dp_rguard_counter fell from 0.55 to 0.09: the Guard now fights Bernadotte's
divisions east of Blasowitz from 11:30 and never comes to the Stare Vinohrady.

**Why not landed.** The grading's counter-attack (historyofwar) and Rapp's memoir both put the Guard on Vandamme's
brigades, so the sources disagree on the axis. The patch is kept.
