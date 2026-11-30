# Agincourt (25 October 1415): realism review

Reviewer group rvM. Scenario `scenarios/agincourt.json`. Keyframe derivation: `docs/research/grading/agincourt.md` section 7. Source notes: `docs/research/conduct/agincourt.md`, "Verification pass".

Agincourt is mostly right. The field, the two lines, the French battles one behind another and the failure of the mounted wings are all where the sources put them, and the vanguard crowds onto the English centre as the sources describe. There was one clear data error, in the rearguard. Three engine issues remain: facing in melee, pursuit range, and a routed wing that rallies.

## 1. Documented timeline

Tags: [V] read in the source text in this pass (Monstrelet, Johnes translation); [S] secondary (Gesta, Le Fèvre, Waurin, Curry, Keegan, Barker, Rogers, as cited by Wikipedia and the conduct doc); [U] unverified.

| Moment | What the sources say |
|---|---|
| Dawn to about 10:00, standoff | The French stood in battle order "until between nine and ten o'clock" (Monstrelet [V]); Barker says three hours after sunrise [S].<br>**Field.** Open ground between the Tramecourt and Agincourt woods: 750 yd (690 m) in Wikipedia [S], about 940 yd in Burne and Keegan [S]. The user quotes 900–1,000 yd.<br>**English.** One line: men-at-arms four deep in three battles, with York on the right, Henry in the centre and Camoys on the left [S]. Archers on the flanks behind stakes (Gesta [S]). Monstrelet has the archers in front of the men-at-arms [V].<br>**French.** A van of about 4,800 men-at-arms, about 16 deep (Rogers [S]); Monstrelet gives 8,000 [V]. The main battle stood a bowshot behind, then the rearguard of surplus men-at-arms [V]. Mounted wings on the flanks stood "like horns" [S]; Monstrelet gives them as 1,500 and 800 [V]. |
| About 10:30–10:50, English advance | The English, "seeing the enemy not inclined to advance, marched toward them in handsome array" (Monstrelet [V]). They halted about 300 yd from the French and replanted the stakes (Mortimer [S]). |
| About 10:40–10:50, mounted wings | Only "seven score" of the mounted wings actually charged. Their horses, wounded by the arrows, "galloped on the van division and threw it into the utmost confusion" (Monstrelet [V]). |
| About 10:50–11:30, the van at the line | The van walked a few hundred yards through newly sown mud (Monstrelet [V]; Barker [S]). It was drawn toward the English men-at-arms and so packed that "excepting the front line, the enemy could not raise their hands" (Monstrelet [V]). |
| About 11:30–12:00, main battle | The main battle came up into the press, and "the living fell on top of the dead" (Gesta via Curry [S]). The English archers fell on the French flanks with hatchets and swords (Curry [S]). |
| After the van and main battle broke | "The whole rear division being on horseback, witnessing the defeat of the two others, began to fly." Marle and Fauquembergues kept back about 600 men-at-arms and charged; "they were all killed or made prisoners" (Monstrelet [V]). The prisoners were then killed (Gesta [S]). |

## 2. What the sim shows (seed 1 and 8-seed evals)

**10:30–10:45.**
- The English line spans 665 to 1329, faces north and is coherent. It advances to y 1202 by about 10:38.
- The French van stands at y 900, the main battle at 700 and the rear at 480.
- Both mounted wings charge at 10:40 and rout by 10:48 (`cav_fails` passes).

**11:15.**
- The van is at y 1173–1193, pressed onto the English centre between x 843 and 1176.
- The main battle is right behind it, at y 1147–1169.

**Before the fix.**
- The whole rearguard was ordered in at 11:19, when the main battle first engaged, and was fighting at the line by 12:00.

**12:00–12:30.**
- The French army breaks: at 12:17 in seed 1, and between 11:46 and 13:34 across seeds.
- The English archers and York's battle pursue to the map corners. York's battle reaches (14,9) by 13:30, and the right-wing archers reach y = 2. The French fugitives stand Broken at the map corners.

**Disposition keyframes**, 8 seeds (keyframes only, before the data fix):
- 90% closeness; 13 of 15 keyframes pass in nearly every run.
- Failing: `disp_eng_ma_c_1115`, where the King's battle's two bodies face -47 and +35 deg in melee.
- Failing: `disp_rear_1145`, where the rearguard is already at the line.

## 3. Discrepancies

| Moment | Sources | Sim | Cause | Fix |
|---|---|---|---|---|
| 11:19 onward | The rearguard waits, flees on seeing the defeat of the van and main battle, and about 600 make a last charge (Monstrelet [V]). | The whole 1,400-strong rear foot attacks as soon as the main battle is engaged, about 11:19. | (a) Scenario: wrong trigger and the wrong share of the rear committed. | **Fixed.** The rear foot is split: 2 bodies (700 men) charge when the main battle is 50% routed, and 2 bodies plus the rear mounted leave the field at that moment. The source is cited in the command notes. `disp_rear_1145` goes from 0.06 to 1.00. |
| 11:15 | A coherent English line facing north (Gesta [S]). | The King's battle's bodies face -47 and +35 deg, and Camoys' face 70 and 18, while in melee or just after. | (b) Engine: per-body facing toward its own opponent; idle bodies keep a stale facing after the fight. | Reported. Repro: `BSIM_DEBUG_DISP=1 battlesim eval scenarios/agincourt.json --runs 4`, then grep `disp eng_ma_c`. |
| 12:00–13:30 | The English held the field and took prisoners (Gesta [S]; Monstrelet [V]). | English archers and York's battle chase about 1.2 km to the map corners. With `pursuit: limited` and `pursue: false`, the archers' attack order on the parent `vanguard` keeps them advancing on the fleeing target. | (b) Engine: an Attack order on a command whose bodies have all fled keeps chasing. Also, a limited pursuit re-arms after each 500 m. | Reported. Repro: `battlesim run scenarios/agincourt.json --seed 1 --snap f --snap-every 300`; at 12:30, `eng_arch_e` is at y 2 and `eng_ma_r` at (392,34). |
| after about 12:00 | Fugitives fled the field. | French routers stand Broken at the map corners (6,1) for hours, after crossing the woods. | (b) Engine: fugitives stuck at the map edge. | Reported. |
| about 12:00 (seed 4) | The wings did not come back: their horses ran through the van (Monstrelet [V]). | A routed mounted wing rallies and charges again between 12:00 and 12:57, breaking York's battle 2. | (b)/(c) The engine rallies cavalry whose horses were wounded and which had fled. | Reported. |
| 10:30 | Archers in front of the men-at-arms (Monstrelet [V]), or on the flanks and in wedges (Burne, Curry [S]). | Flanks plus wedges. | (c) Source conflict. | Kept; noted in the conduct doc. |
| 10:30 | Field 690 m (Wikipedia [S]) against about 860 m (Burne, Keegan; the user's 900–1,000 yd) [S]. | 690 m gap between the woods. | (c) Source conflict. | Kept the map. The keyframe sd (110 m) spans both figures. Widening the map would move the woods, the stakes, the plough and the zone. |
| 10:30 | The rear was mounted (Monstrelet [V]). | The rear is foot (`french_man_at_arms`) with 200 horse. | (a) Minor. | Not changed: a type change would change the whole fight. Noted. |
| French break | The battle lasted about 3 h [L]. | Breaks at 11:46–13:34. With the fix, some runs break later or not at all inside the window (`fr_breaks` 1.00 → 0.72). | Downstream: the rearguard (1,400) is no longer thrown in at 11:19. Army break counts committed men, and the extra French losses from that ahistorical attack had been bringing the break forward. | Realism over score: kept. |

## 4. What was changed

1. **Fifteen disposition keyframes:**
   - the English army at 10:30, 10:50, 11:15 and 12:30;
   - the two wing archer bodies at 10:50;
   - the King's battle at 11:15;
   - the French van at 10:30 and 11:15;
   - the main battle at 10:30 and 11:45;
   - the rear at 10:30 and 11:45;
   - both mounted wings at 10:30.

   They replace the five old position checkpoints. The sd values are derived in grading section 7.
2. **Rearguard.** It is split into Marle and Fauquembergues' charge (700) and the rest (700, plus the 200 rear horse). The charge goes in when the main battle is half routed; the rest leave the field at the same moment (Monstrelet [V]).
3. **Research notes.** The conduct doc gains Monstrelet's verified passages: the timing of the standoff, the English advance, the wings' strength and their flight through the van, the press, and the rearguard.

## 5. Screenshots (viewer seed 1)

| 11:45 before | 11:45 after |
|---|---|
| ![](../../img/review/agincourt_1145_before.png) | ![](../../img/review/agincourt_1145_after.png) |

- **Before:** the rearguard foot (1,397) is already at the English line.
- **After:** the main battle is in the press and the rear has not been committed. In this seed the main battle is half routed by 11:45, and the rear has left the field.

| 12:30 before | 12:30 after |
|---|---|
| ![](../../img/review/agincourt_1230_before.png) | ![](../../img/review/agincourt_1230_after.png) |

After the fix, at 12:30, the English archers have chased about 900 m up the field (engine item 3).

Close-up at 11:15, after the fix: the English line spans the gap, and the van and main battle press onto its centre.

![](../../img/review/agincourt_1115_after.png)

## 6. Numbers

**Realism audit**, 16 seeds, mean per snapshot, before and after:

| Metric | Before | After |
|---|---|---|
| overlap | 0.048 | 0.012 |
| xcross | 0.036 | 0.001 |
| drift | 0.174 | 0.123 |
| blob | 0.179 | 0.012 |
| face_pct | 20.24 | 20.85 |
| rout_thru | 0.012 | 0.021 |

- Overlap, xcross, drift and blob improve.
- face_pct and rout_thru get slightly worse. The rout_thru cases come from two seeds, where York's battle overlaps the vanguard fugitives it is cutting down while the French break later. That is noise-level, but it is reported.

**Local fidelity**, 8 seeds:
- Disposition: 90.2% → 95.9%.
- Battle fidelity: 89.8% → 87.7%, because `fr_breaks` falls from 1.00 to 0.72, for the reason in section 3.

**Pod A/B**, seeds 1-8. Base is the keyframes only; the variant adds the rearguard fix. Agincourt 89.8 → 87.7 (seeds 1-4: 90.1 → 89.1; seeds 5-8: 89.5 → 86.2). The two-battle sum is -3.9, inside the ±17 noise band at 8 seeds. The drop is `fr_breaks`, explained in section 3.
