# Austerlitz realism review (2 December 1805)

Reviewer group rvN, 2026-12-01. Scenario `scenarios/austerlitz.json`; keyframe derivation in `docs/research/grading/austerlitz.md` section 8.
Tags: [V] read in the source text; [S] secondary source read this session or carried from the conduct doc; [U] unverified. Duffy and Goetz were not reachable.

## 1. Documented timeline
| Time | What the sources say | Source |
|---|---|---|
| dawn, fog | Soult's IV Corps massed in the Goldbach valley below Puntowitz and Kobelnitz, hidden by the fog, facing the Pratzen to the east; Lannes astride the Olmutz road by the Santon; Bernadotte, the Guard and Oudinot's grenadiers in reserve behind Soult; Murat's cavalry between Lannes and Bernadotte. Legrand holds Telnitz (3e Ligne, Po tirailleurs) and Sokolnitz (26e Legere); Davout's Friant marching up from Raigern. | Wikipedia [S]; napoleon-empire [S] |
| 07:00-09:00 | The Allied columns come down off the Pratzen to the south-west: Kienmayer and Dokhturov (1st Column) on Telnitz, Langeron (2nd) and Przybyszewski (3rd) on Sokolnitz; the 4th Column (Kollowrath, Miloradovich) held on the plateau. First contact at Telnitz ~08:00; the Szekler Grenz storm across the Goldbach. | Wikipedia [S]; warhistory.org 2019 [S] |
| ~08:45-09:00 | Mist clears; "less than twenty minutes, sire"; Napoleon orders the attack ~09:00. St-Hilaire climbs to the Pratzeberg (first regiment in line, second in closed battalion columns behind), Vandamme to the Stare Vinohrady. | Wikipedia [S]; Sigler 2011 [S] |
| 09:00-11:00 | The 4th Column turns back to retake the plateau and fails; St-Hilaire fights "on three sides". Friant counter-attacks Telnitz and Sokolnitz from ~10:00. | historyofwar [S]; frenchempire [S] |
| 11:30-13:00 | The Russian Guard moves ~11:30 and assaults the Stare Vinohrady ~13:00, breaking Vandamme's first line; Napoleon, now on the Stare Vinohrady, sends Rapp with the Guard Chasseurs and Mamelukes, then the Grenadiers a Cheval; the Russian Guard cavalry breaks. | historyofwar [S]; frenchempire [S]; warhistory.org [S] |
| 14:00-16:30 | The centre won, St-Hilaire and Vandamme turn south onto the rear of the Allied left; Sokolnitz retaken; the left wing escapes over the Satschan ponds. | Wikipedia [S]; conduct doc CA-10 [S] |

## 2. Discrepancies
| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| Dawn | Soult, Bernadotte, the Guard and Oudinot face east toward the Pratzen | 88 French bodies of those corps (and their batteries and Margaron) **face north** (`facing: 0`) for 2.5 h, at right angles to the enemy | (a) scenario data | facing 90 |
| St-Hilaire, Vandamme | First regiment in line, second in battalion columns behind; 1791 interval 8 toises | Each brigade a row of 6 battalion columns along x at **90 m** (too close to deploy), so with the enemy to the east each brigade was a file of battalions, one behind another | (a) | Re-laid: brigade lines run north-south (front east), battalions at 120 m centres (line3 ~104 m + 15.6 m); Morand x 4000, Thiebault 3850, Vare 3700; Schiner 4000, Ferey 3850 |
| Telnitz 08:00-13:00 | Kienmayer's infantry storm the village; his hussars charge outside it | Whole advance guard (5 cavalry regiments) ordered to "attack" the village point; the horse stands in a 300 m knot in front of the 1st Column for five hours | (a) order | `kien_inf` attacks Telnitz; `kien_cav` forms south-east of the village to cover (spot [U]) |
| Guard foot, Oudinot 09:15 | Move up behind Soult toward the Pratzen | Ordered to arrive facing north (`facing: 0`) | (a) | facing 90 |
| Rapp's charge ~13:00 | Ordered by Napoleon on the Stare Vinohrady | Guard cavalry 3.5 km back with no order until 12:10; only the Mamelukes reach the fight; `dp_guard_cav_rapp` z ~6 | (a) missing move (hour [U]) + (b) friendly jam | 11:00 move up to the plateau (`deploy: line`); the Chasseurs and Grenadiers a Cheval then still jam behind Margaron's idle brigade and the Guard foot (see engine items) |
| 1st Column at Telnitz | Fought for the village from 08:00 | One battalion at a time attacks; the other 10 stand stacked 10 m apart within 250 m, "Moving", for 4 h | (b) engine: every body of a column given an attack-to-point converges on the one point | Reported |
| Artillery | Guns limber to move | Batteries move unlimbered at ~3.5 m/min (IV Corps battery 2: 08:55 to 09:45 covered 180 m); the Allied column batteries never reach the front | (b) engine: no limber/unlimber on move orders | Reported |
| Allied 2nd and 3rd Columns after taking Sokolnitz | Stalled, then were trapped | Idle in march column 4-5 km deep beyond Sokolnitz, 300 m from idle French | (c) (the left wing did stall) / (b) (column depth) | Reported (column depth) |
| Murat's cavalry | Faced east between Lannes and Bernadotte, in lines | Rows facing north; rotating them in place stacks Nansouty's and d'Hautpoul's lines on each other (audit overlap 0.4 to 0.9), so left as it was | (a), needs a re-layout | **Done 2026-12-01** (`austerlitz_remap.md`): four division lines 300 paces apart facing bearing 80 toward Bagration and Liechtenstein, in the Bosenitz brook valley north-west of Girzikowitz |
| Map scale | Sokolnitz to the Pratzeberg ~2.9 km; Santon east of Sokolnitz | 2.05 km; Santon 0.55 km west of Sokolnitz; compressed ~0.6x north of Sokolnitz [U: from village coordinates, not checked here] | (a) map | **Done 2026-12-01** (`austerlitz_remap.md`): map rebuilt on Nominatim/OSM coordinates and SRTM relief. On the ground Sokolnitz to the Pratzeberg is 3.5 km and the Santon lies 3.1 km east of Sokolnitz |

## 3. Fixes (scenario)
- 88 French bodies of IV and I Corps, Oudinot and the Guard face east at the start; the 09:15 Guard foot and Oudinot moves arrive facing east.
- St-Hilaire's and Vandamme's 30 battalions re-laid at the 1791 deploying interval with north-south fronts.
- Kienmayer's order split: infantry on Telnitz, cavalry covering.
- 11:00 Guard cavalry move to the Stare Vinohrady (hour [U]).
- Four position checkpoints replaced by 17 disposition keyframes.
- Follow-up 2026-12-01: the map was re-made on the real ground and every keyframe, zone and script target moved with it. Murat was re-laid. See `docs/research/review/austerlitz_remap.md` and grading section 9.

## 4. Evidence
| | 08:30 | 09:45 |
|---|---|---|
| before | ![](../../img/review/austerlitz_0830_before.png) | ![](../../img/review/austerlitz_0945_before.png) |
| after | ![](../../img/review/austerlitz_0830_after.png) | ![](../../img/review/austerlitz_0945_after.png) |

At 08:30 after: St-Hilaire and Vandamme stand as two north-south fronts of battalion columns facing the Pratzen. Before: rows of chevrons facing north. Also committed: `austerlitz_0630_*` and `austerlitz_1245_*`.

Realism audit (mean per snapshot, snaps every 60 s), before then after:
- seeds 1-4: overlap 0.39 / 0.69, xcross 0.15 / 0.11, face_pct 32.3 / 34.8, rout_thru 0.38 / 0.43, drift 0.86 / 1.08
- seeds 5-8: overlap 0.60 / 0.41, xcross 0.07 / 0.11, face_pct 35.9 / 36.5, rout_thru 0.41 / 0.37, drift 1.49 / 0.86
- 8-seed mean: overlap 0.49 / 0.55, xcross 0.11 / 0.11, face_pct 34.1 / 35.6, rout_thru 0.40 / 0.40, drift 1.18 / 0.97

The overlap totals are dominated by a few idle cavalry pairs left overlapping after charges, which differ by seed (before: Chevalier Guards on Horse Guards 236 snapshots in seed 2; after: 4e on 5e Hussars 396 in seed 1, d'Hautpoul on Walther 189 in seed 3). None of them is a body this review moved. face_pct is +1.5 at 8 seeds, inside the seed spread (32-37). An earlier version that also rotated Murat's cavalry made overlap clearly worse (0.94) and was dropped.

Fidelity (same keyframes on both): local 8 seeds 77.1 before, 83.9 after. Every run is a French win, and the Allied break falls inside its window (the before version had an Allied win in seed 2).

## 5. Engine items (repro, for central handling)
1. **Column converges on its attack point.** `battlesim run scenarios/austerlitz.json --seed 1 --snap s.jsonl --snap-every 300`: at 10:00, 11 bodies of `col1` stand within x 4785-5094, y 8752-8895, some 10 m apart and overlapping. They are "Moving" from 08:30 to 12:30 while one battalion at a time attacks Telnitz.
2. **Guns do not limber.** In the same run, IV Corps battery 2 moves 3.5 m/min from 08:55 under `soult_arty` attack. The 1st-3rd Column batteries sit at x 7600-8450 "Moving" all day.
3. **Friendly deadlock.** Same run with the 11:00 Guard cavalry order: Guard Chasseurs a Cheval (3251,5676) and Grenadiers a Cheval (3315,5866) stay "Moving" from 11:30 to 13:30 beside Margaron's idle 8e Chasseurs (3300,5700). Grenadiers a pied 1 has been stuck at (3493,5601) since its 09:15 order.
