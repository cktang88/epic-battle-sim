
## P6/P7: Vandamme holds the Stare Vinohrady; Rapp's sourced trigger (data)

**Trace (seed 1, before).** Vandamme's 08:45 attack order on the Stare Vinohrady stood all day. Once the 4th Column was
beaten, Schiner's and Ferey's brigades followed it east and stood at x 8600-9300 by 12:00, past the Russian Guard. So
the Guard's counter-attack and Rapp's charge had nothing to fall on near the hill.

**Sources.**
- Stutterheim 1806 p. 107 [V]: "The fourth column marched upon Waschan ... The enemy, being once in possession of the
  heights, did not disturb this retreat, and remained near Pratzen".
- Rapp, Memoirs of General Count Rapp (1823) pp. 61-62 [V, archive.org memoirsofgeneral00rapp]:
  - The Russian Guard "advanced ... without the movement being perceived by Napoleon; for the nature of the ground
    screened it from his observation. A discharge of musketry was soon heard: a brigade, commanded by General
    Schinner, had been penetrated by the Russians."
  - "Napoleon ordered me to take the Mamelukes, two squadrons of chasseurs, and one of grenadiers of the guard."
  - When he arrived, "the enemy's cavalry was in the midst of our square, and was sabring our troops".
- Stutterheim pp. 110-111 [V]: the Horse Guards "captured a French eagle belonging to a Battalion of the fourth
  regiment" before the horse grenadiers "under the command of General Rapp, had arrived".

**Encoded.**
- Vandamme: when the 4th Column is 30% routed, move to the hill he took, (7727,5983), in line, facing 30°. That is the
  bearing from the hill to the Russian Guard's station.
- Rapp: `routed {schiner, 0.16}`, one battalion of six. It was any of {vandamme 0.2 routed, rguard_cav engaged}.

**Results** (16 seeds on fbd58f8).

| | fidelity | dp_vandamme_vinohrady | k_rguard | k_rapp | guard_cav_routed |
|---|---|---|---|---|---|
| main | 74.5 | 0.55 | 0.16 | 0.31 | 1.00 |
| this landing | **74.9** | 0.55 | 0.11 | 0.17 | 0.97 |

- inv 0 on seeds 1-4.
- In seed 1 the Guard now attacks Vandamme on the hill at 12:00-12:40, and Rapp is sent at 12:28 and charges by 12:40.
  Both are about 45 min early against the 13:00 and 13:15 of the grading, which is why k_rguard and k_rapp fall.
- The next divergence is the Guard's own axis. Stutterheim pp. 109-110 has it first engaged with Bernadotte's columns
  at Blasowitz. The sim marches it straight at Vandamme (order: attack vandamme at 11:20).
