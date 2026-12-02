# Austerlitz: circumstances and phase-by-phase pass (cw_, 2026-12-02)

Base: origin/main efe031d. This pass builds on motivation_sources_report.md (eba7846), which set the Allied
motivation to 0.1 and Kollowrath's experience to 0. Data only (scenarios/austerlitz.json).

Source read in this session [V]: Stutterheim, *A Detailed Account of the Battle of Austerlitz* (1806; tr. Pine
Coffin 1807; archive.org `detailedaccounto00stut`). He was an eyewitness: a brigade commander in Kienmayer's
advance guard at Telnitz. He is the Austrian account and is partisan. The Russian accounts (Langeron,
Mikhailovsky-Danilevsky) were not read [U].

## Phase table: history and the sim (median run, 16 seeds)

| P | Time | History (Stutterheim [V] unless noted) | Sim before | Sim after |
|---|---|---|---|---|
| P1 | 07:00-08:00 | At 07:00 "the combined army was put in motion", leaving the Pratzen. Between 07:00 and 08:00 hussars reconnoitre the plain before Telnitz, then Kienmayer's Szeklers attack the hill before it (pp. 80-83) | Contact at Telnitz 07:33 (k_telnitz 0.43, expected 08:00) | same (07:33). **First divergence, small**: col1 is ordered at 07:00 "immediate" and meets the outposts about 25 min early |
| P2 | ~09:00 | "Towards nine o'clock" 4,000 of Davout's men from Raigern retake Telnitz "taking advantage of a thick fog which suddenly darkened the whole valley". After Nostitz's charge, "The fog having dispersed", the Allies retake it (pp. 86-87) | Valley fog cleared by 08:54. Friant in contact at 08:12 (k_friant 0.22, expected 10:00) | Valley fog held to 09:00 and clear by 09:30. Friant still 08:12 (k_friant 0.17): his lead brigade's scripted 07:15 march to the Telnitz bridge brings it into the fight before 09:00 |
| P3 | 08:30-09:30 | The 2nd and 3rd Columns come down on Sokolnitz, take it "after a long and useless cannonade", and "crossed upon each other, and some confusion ensued" in a thick fog (pp. 88-89, 117) | Sokolnitz contact 09:10 (expected 08:30, 0.38) | 09:10 (0.41) |
| P4 | 08:00-09:30 | The 4th Column is "not to move till towards eight o'clock". "Near nine o'clock" it has "just arrived on the ground occupied, during the night, by General Przibischewsky", with its advanced guard in Pratze village, when Vandamme's right and St-Hilaire's left come up out of the bottom in front of Pratze (pp. 97-99) | The 4th Column moves at 08:15 via an unsourced point 1 km south of that ground. **Vandamme reaches an empty Stare Vinohrady** and stands idle until the Guard arrives (k_vandamme 0.18, first contact 14:06-15:46) | The 4th Column moves at 08:00 to the 3rd Column's night ground, then at 09:00 goes on through Pratze toward Kobelnitz. **Vandamme meets Miloradovich there at about 09:15-09:45** (k_vandamme 0.82); St-Hilaire meets Kollowrath at Pratze |
| P5 | 09:30-11:30 | The 4th Column's counter-attack on the Pratzen fails; the French hold the heights (Stutterheim pp. 99-110; historyofwar [S]) | col4_counter 0.10 (rout at 14:57); pratzen_held 0.69 | **col4_counter 0.78** (rout by 11:13); **pratzen_held 1.00** |
| P6 | 11:30-13:00 | The Russian Guard counter-attacks Vandamme at the Stare Vinohrady, about 13:00 (historyofwar [S]). Stutterheim p. 92: Constantine's Guard, sent to Blasowitz, was "hardly arrived ... before he found himself in first line" | Contact at 11:36 (k_rguard 0.13) | No contact in the median run (0.08). **Next divergence**: the Guard's 11:20 order targets `vandamme`, and Vandamme is now fighting the 4th Column 1-2 km further south-west |
| P7 | ~13:15 | Rapp's Guard cavalry breaks the Russian Guard horse [S] | 12:23 | 12:17 (k_rapp 0.19) |
| P8 | 14:00-16:30 | The Allied left is cut off and flees over Satschan; the ice of the frozen lake does not bear them all: "frozen over, but not sufficiently so to prevent many from perishing in it" (p. 122) | not modelled (there is no ice) | same |

## Circumstances

| # | Circumstance | Source | Was it encoded? | Now |
|---|---|---|---|---|
| 1 | Valley fog to ~09:00: "a thick fog which suddenly darkened the whole valley" at Telnitz, "towards nine o'clock" | Stutterheim pp. 86-87, 117 [V] | Partly: 150 m below 255 m, clear by 08:54. That time came from the Pratzen's "mist already clearing" at 08:45 (Wikipedia [S]), which is the plateau above the fog line | **150 m to 09:00, clear by 09:30**. The half hour of dispersal is [U] |
| 2 | The "sun of Austerlitz" over the fog on the Pratzen | Wikipedia [S] | Yes: `fog_below` 255 m with the Pratzen top at 321 m | unchanged |
| 3 | The 4th Column's start "towards eight o'clock" and its route over the 3rd Column's night ground and through Pratze | Stutterheim pp. 97-99 [V] | **No**: 08:15, via an unsourced point | **08:00 move to the night ground (7620,5610); 09:00 attack through Pratze (6217,6751) toward Kobelnitz** |
| 4 | Davout's forced march from Vienna | conduct doc [S] | Yes: fatigue 0.5-0.55, rest 0.2-0.3 | unchanged |
| 5 | Weyrother's disposition "delivered to the general officers ... soon after midnight" | Stutterheim p. 69 [V] | The columns move on their scripted times | unchanged. The late issue shows as the start times above. Its German text and translation are not in Stutterheim [U] |
| 6 | Columns crossing one another: Liechtenstein's horse "impeded in its march by the columns of infantry, which crossed upon it"; the 2nd and 3rd Columns crossing in Sokolnitz | Stutterheim pp. 89, 92-93 [V] | Emergent where the paths cross | unchanged |
| 7 | Allied hunger: at Olmutz the army "was almost destitute of provisions", "the army was starving" (late November) | Stutterheim pp. 37-39 [V] | rest 0.5-0.6 (design) | unchanged. The source is about the week before, not the night of 1-2 December, so no value for the battle morning can be derived |
| 8 | Frozen ponds at Satschan | Stutterheim p. 122 [V]; conduct doc 6.3 | `temp_c` -3; the ice itself is not modelled | not encoded (needs a mechanism: ice that breaks under load or shot) |
| 9 | Kollowrath's new levies, the Allied will | motivation_sources_report.md | Yes (eba7846) | unchanged |

## Results (Austerlitz, `battlesim eval`, 16 seeds)

| | fidelity | winners | Fr loss p50 | Al loss p50 | k_vandamme | col4_counter | pratzen_held | dp_col4_plateau | dp_col4_counter | k_rguard |
|---|---|---|---|---|---|---|---|---|---|---|
| before | 69.9 | fr 13, al 3 | 23.7% | 27.8% | 0.18 | 0.10 | 0.69 | 0.86 | 0.34 | 0.13 |
| fog only (8 seeds) | 69.8 (base 70.0) | fr 7, al 1 | | | | | | | | |
| **landed (fog + 4th Column)** | **70.6** | fr 15, al 1 | 22.6% | 31.9% | **0.82** | **0.78** | **1.00** | 0.30 | 0.50 | 0.08 |

Aspects, before -> after:

| aspect | before | after |
|---|---|---|
| contact | 47.0 | 47.5 |
| event | 82.4 | 89.8 |
| objective | 82.4 | 89.2 |
| losses | 60.3 | 64.5 |
| disposition | 64.9 | 53.6 |

The disposition loss is `dp_col4_plateau`. The grading places the 4th Column at 08:30 at (8700,6400): "midway
between its 1 Dec bivouac (USMA map 22) and its 09:00 place (USMA map 23, ~8160,6540)". Stutterheim, an
eyewitness, has it on the 3rd Column's night ground near 09:00. The scenario puts that ground at (7300-7900,
5300-5900), also from USMA map 22. The two readings are about 1 km apart. The modern map and the eyewitness
disagree, and this pass follows the eyewitness. The grading was not changed; a reviewer should reconcile it.

## Gate (data only)

- `battlesim inv` on Austerlitz seeds 1-4: 0 on every count.
- No other battle reads austerlitz.json.

## Still missing / next divergences

- **P6, the Russian Guard.** Its order targets `vandamme`, who now stands further south-west, so in the median run
  it never makes contact. Stutterheim p. 92 has the Guard engaged at Blasowitz with Rivaud's skirmishers and
  Kellermann's horse soon after it arrived, not only at 13:00 on the Stare Vinohrady. The Guard's timing and target
  need a source pass (historyofwar's 13:00 against Stutterheim).
- **P2, Friant too early.** His lead brigade's 07:15 order brings it to Telnitz before 09:00. Stutterheim's
  "towards nine o'clock" is the time of his attack; the 07:15 march time needs its source checked.
- **P1, Telnitz contact 25 min early.** The 07:00 "immediate" attack order to col1. Stutterheim has the hussars
  reconnoitring first, from 07:00 to 08:00.
- **P8, the ice at Satschan.** It needs a general mechanism (a frozen water surface that bears men up to a load
  and breaks under it or under roundshot).
- **French captured** stays far above its band (0.087 against 0.006-0.012). That is the rout and surrender
  mechanism, not an input.

## Second landing: P2 Friant's arrival (data)

**Divergence.** Friant's lead brigade (Kister) entered at the map edge at 07:10 with no source. It was in contact at
Telnitz at 08:12 (k_friant 0.20, expected about 10:00 by historyofwar [S]).

**Source.** Stutterheim pp. 86-87 [V], an eyewitness at Telnitz: "Towards nine o'clock the enemy received a
reinforcement of 4,000 men from the corps under General Davoust. These troops arrived from the convent of Reygern".
Telnitz had first been carried by Kienmayer and the head of the 1st Column, after more than an hour's fight.

**Encoded.** The three brigades arrive one hour later: the lead at 08:10. From the edge to the Telnitz bridge is
2.2 km, so the head reaches Telnitz at about 08:45-08:50. The following brigades keep their 40-minute spacing.

**Results.** 16 seeds on main d179b0e:

| | fidelity | winners | k_friant | telnitz_french | k_vandamme |
|---|---|---|---|---|---|
| main | 72.3 | fr 15, al 1 | 0.20 | 0.53 |  0.83 |
| this landing | 71.8 | fr 14, al 2 | **0.57** (first contact about 09:00) | 0.50 | 0.84 |

- The fidelity change is noise (threshold 20).
- inv 0 on seeds 1-4.

## Open after this landing

- **P1 Telnitz (07:33, against 08:00).** The 1st Column is ordered at 07:00 to attack immediately and reaches
  Telnitz in 33 minutes. Stutterheim pp. 81-86: the Szeklers fought "above an hour" before "the head of the first
  column ... had not yet made its appearance". The column took 1.5-2 hours over the same ground: a long column in
  fog, Kienmayer's horse "jammed in front of the 1st Column". The engine moves a column's head at march pace with
  no allowance for its length or for crossing columns.
- **P6/P7 the Russian Guard and Rapp.** See BATTLE_TODO.
- **P8 the Satschan ice.** Needs a mechanism: a water surface that bears foot and is broken by roundshot. Only that
  is sourced: Stutterheim p. 122, "frozen over, but not sufficiently so to prevent many from perishing in it". The
  drowned thousands are the 30th Bulletin's legend, against two or three bodies found when the ponds were drained.
  Not attempted in this pass.
