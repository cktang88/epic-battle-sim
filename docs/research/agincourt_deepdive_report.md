# Agincourt deep dive (agin)

Patch: /tmp/claude-0/agin.diff

## Root causes (from snapshots and traces)
1. **The French crossbowmen killed most of the English losses.** The scenario placed 2,400 crossbowmen in front of the vanguard with "answer the archers" attack orders. They caused 400-1,000 English casualties by fire in every run, and the routs they started led to pursuit losses. With the crossbows at 1 man, English losses fall to 60-190, inside the historical 100-600. Sources: the missile troops were "regarded as unnecessary and placed behind" the men-at-arms and "seem to have played almost no part" (Wikipedia, citing Barker 2015 pp.275-279, Rogers 2008 pp.64-69, Mortimer 2009 pp.429-430). Scenario fix: moved to y=820, behind and to the sides of the vanguard; attack orders removed.
2. **The stakes protected the wrong side.** A stakes cell's melee_def counted only for a body standing on it, which is the attacker who walked into it. The archers behind the stakes got nothing. The French deep blocks (pressure 115 vs 23) shoved the archer wedges back 40-50 m, came through the gaps, and turned the men-at-arms. York and Camoys then faced backwards, took "flank threat" drains from bodies 120-150 m away (30-45% of English drain), routed, and were pursued.
3. **The bout loser is fixed, not drawn.** When a bout ends, the side behind on pressure always steps back 8 m, and a holding body's goal moves back with it. In the near-even centre (King's battle vs vanguard, s = -0.08) the English lost every bout and were walked back 100-200 m over an hour. The second French line then stacked onto them.
4. **The archers sallied too early.** The "archers out of arrows" sally triggered on the King's battle's first contact, before the archers were out of arrows. Archers who left their stakes were caught by the main battle and rallied horse.
5. With x_chief=2 the real chiefs are picked: d'Albret's resolve keeps the French army threshold at 0.83 instead of Clignet's 0.45. So the English must win by grinding down the vanguard and main battle, which needed causes 1-3 fixed.

## Changes
- `TerrainDef.barrier` (true for stakes) and Tuning `barrier_k` (default 0; recommended 1). A holding body with a barrier just before its front cannot be pushed through it either way. It does not step back at the end of a bout. Blows it takes, and the charge daunting test, are divided by the barrier's melee_def. The attacker standing in the stakes cell no longer gets that melee_def. Source: Gesta c.11.
- Tuning `bout_luck` (default 0): the side that steps back at the end of a bout is drawn with probability (1+s)/2 by pressure.
- Tuning `crush_k` (default 0; not recommended): a body with its own attacking ranks pressed against its back counts as pressed on a second side in the crowding terms (compression_crush.md). It measured negative on Agincourt (79.7 -> 73.7).
- New condition `ammo_below {command, frac}`. The archer sally now needs `engaged eng_ma_c` and `ammo_below 0.05` (Curry p.159).
- The French crossbows are redeployed, as described in cause 1.

## Results (Agincourt 16 runs; others 12 runs)
| config | Agincourt | en wins |
|---|---|---|
| HEAD default | 71.4 | 9/16 |
| HEAD x_chief=2 | 56.8 | 3/16 |
| new scenario, default switches | 78.1 | 13 |
| + barrier_k=1 | 80.6 | 13 |
| + barrier_k=1, bout_luck=1 | 81.5 | 14 |
| x_chief=2 + barrier_k + bout_luck | 79.7 (en_win 88%, fr_losses 88%, van_routs 94%, henry_lives 94%) | 14 |
| x_chief=2 + barrier_k only / bout_luck only | 68.7 / 65.4 | 8 / 8 |

Other battles, `{}` vs `{"barrier_k":1,"bout_luck":1}` (barrier_k has no effect without stakes, so this column measures bout_luck): Hastings 64.5->68.1, Austerlitz 75.5->79.9, Waterloo 70.6->70.7, Gaugamela 75.8->75.0, Pharsalus 61.0->58.2, Cannae 72.7->66.9 (Romans win 3/12; 70.8 at bout_luck 0.5). Net is about -1.3 over these six.

Recommend: barrier_k=1 (Agincourt only, safe). bout_luck=1 is needed for Agincourt with the real chiefs, but it costs Cannae; investigate the Cannae envelopment timing before adopting it.
Open: fr_killed_total still 0% (French dead 16% vs 30-49%; melee lethality ~0.0004/man/min, so the slaughter in the crush is not modelled); en_losses 31%; pos_eng_* (10:38) fail because the mud slows the advance.
