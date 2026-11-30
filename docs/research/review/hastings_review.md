# Hastings (14 October 1066): realism review

Reviewer group rvM. Scenario `scenarios/hastings.json`. Derivation of every keyframe: `docs/research/grading/hastings.md` section 8. Source corrections: `docs/research/conduct/hastings.md` section 12.

The user flagged the 14:45 README screenshot as badly wrong: the shield wall is broken into thin strips at random angles, some facing backwards, and the Normans are bunched into a cluster. That is confirmed. Almost all of it comes from the engine, not from the scenario's placement. The armies start where the sources put them, and each English wing's centre stays on the crest all day. What goes wrong is how the English bodies face, how some of them rout, and what the Norman horse does.

## 1. Documented timeline

Tags: [V] read in the source text in this pass (William of Poitiers' Latin and translation in *CfA Bellaria* 34; Carmen extracts, Barlow translation); [S] secondary; [U] unverified.

| Moment | What the sources say |
|---|---|
| 09:00, deployment | **English:** on a hill near the forest they had come through, all dismounted, "huddled very densely together" (WP [V]; Carmen ll.373-384 [V]). The front was about 700 yd (~640 m) (English Heritage via summary [S]). **Normans:** three divisions; WP has Bretons left, Normans centre, French and Flemish right [V], while the Carmen has French left and Bretons right [V]. Each division had archers and crossbowmen in front, mailed foot second and horse last, with the duke in the middle (WP [V]). The fight begins "at the third hour" (Jumieges [V, extract]). |
| 09:00-10:15, first assault | The foot come close and shoot. The English answer with javelins, axes and stones on sticks, and the horse come up and fight with swords "for some time with the utmost violence" (WP [V]). The crossbows shatter shields "as if by a hail-storm" (Carmen ll.411-412 [V]). The English hold their ground "without advancing" (*sine procursu*, WP [V]). |
| ~10:00-11:00, Breton flight | The Breton foot and horse and every auxiliary on the left give way, and "almost every line of the duke's" gives way on a rumour of his death (WP [V]). "A great part" of the English leap forward and chase them (WP [V]). |
| ~11:00, the rally | William bares his head and rallies his men. The Normans surround the "several thousand" pursuers and destroy them (WP [V]). The English army, "though it endured the greatest losses, did not appear any smaller" (WP [V]). |
| ~12:00-15:00, feigned flights | Feigned flight is used **twice**, each time drawing several thousand English after it, who are then cut down. The English are still "a line of battle inspiring fear and very difficult to encircle" (WP [V]). No source gives a clock time [L]. |
| ~15:00-16:30, last phase | The Normans attack "with sallies and different movements" while the English endure "as though fixed to the earth". The Normans "shoot, strike, pierce" (WP [V]); Wace has the arrows shot high [S]. |
| ~16:30-17:00, collapse | Harold dies about twilight (Florence of Worcester [S]; Carmen "It was evening" [V]; Tapestry [S]). The English flee "when the day had already turned", after the king and his brothers fell, some on horses and most across country (WP [V]). |

**Is the early fyrd rout historical? No.** No source has any part of the English wall break before dusk. The English who left the crest did so as *pursuers*, by choice, and the Normans killed them on the slope. The wall itself stood "without advancing" and "as though fixed to the earth" until the king was dead (WP [V]). Fyrd bodies routing to the rear at 10:00 under archery and the first infantry contact, then standing Broken at the north map edge for hours, are both wrong. Section 3 traces the causes: the engine accounts for most of it, and the scenario's English pursuit setting for part.

## 2. What the sim shows (seed 0 and 8-seed evals)

- **09:30.** The line is correct: all three wings on y = 500, facing -180, with 647 m of front. Every 09:00 keyframe passes in every run.
- **09:05-09:30, archery.** Fyrd (eastern shires) 1 loses 67 of 475 men to shortbows shooting from 161 m. Its unanswered-fire drain is 0.03/min, and its morale falls from 0.89 to 0.46 before any Norman reaches it.
- **10:00, first infantry contact.** That block routs at the first contact with the Norman infantry. Eastern fyrd 3 and 6 and the rear levy 2 follow by 10:30.
- **10:00-10:30, facings.** The fyrd blocks still standing pivot to bearings of -95 to -136, and later to 147, 93, 88 and 38.
- **12:00.** Fugitives are Broken at the north map edge (y = 2): fyrd W2, E4 and E5, housecarls 4 and the levy. At 15:00, housecarls 4 is still there with morale 0.81, and fyrd E2 with morale 0.89.
- **Norman horse.** Knights refuse to close 30 times in one day ("horses refuse to close ... swirl around and fall back"). They bunch 100-250 m below the wall, as the 14:45 shots show.
- **Outcome.** 8 seeds: English win 3-4, Normans 4-5. Historically it is a Norman win at dusk.

**Disposition keyframes, 8 seeds.**
- The English wing centres stay on the crest: the position z is 0.0-0.3 at every time.
- The wing facings and spreads fail from 10:00 on. Leofwine measures -125 to -130 with a spread of 21-37 deg at 10:00; Gyrth measures a spread of 39-45 deg at 10:00 and a facing of 109 at 15:30.
- The Norman divisions pass at 09:00 and 10:15, are partly off at 12:00 and 15:30, and the Franco-Flemish division is the worst.

## 3. Discrepancies

| Moment | Sources | Sim | Cause | Fix |
|---|---|---|---|---|
| 10:00-12:00 | The English wall holds "without advancing" and never routs before dusk (WP [V]). | Fyrd blocks rout at the first infantry contact. In seed 0, E1, E3, E6, W1, W2 and the levy all rout by 12:00. | (b) Engine. Archery at 160 m kills 14% of a fyrd block in 25 min, and the unanswered-fire drain takes its morale from 0.89 to 0.46 before contact. WP says the English stood the missiles [V]. Blocks that pivot expose a flank, which adds a flank drain (deep dive `hastings_deepdive_report.md`, cause 1). | Reported. Repro: `battlesim timeline scenarios/hastings.json --seed 0 --trace "Fyrd (eastern shires) 1" --every 60`, 09:05-10:00. |
| 10:00 onward | A dense line facing south (WP, Carmen [V]). | Wing facings of -95 to -165, then 147, 93, 88, 38 and 66. Spreads of 35-55 deg. | (b) Engine: idle formed bodies keep a stale facing after a fight, and a command's front fragments into bodies at different angles. | Reported. Repro: `BSIM_DEBUG_DISP=1 battlesim eval scenarios/hastings.json --runs 4`, then `grep "disp leofwine"`. |
| 10:00 to the end | Pursuers were cut down on the slope. Nobody fled to the rear until dusk (WP [V]). | Routers run to y = 2 and stand Broken all day. Housecarls 4 is at (1419,3) with morale 0.81 at 15:00, and fyrd E2 at (1995,2) with morale 0.89. | (b) Engine: fugitives stuck at the map edge. | Reported. Repro: `battlesim run scenarios/hastings.json --seed 0 --snap f --snap-every 300`, then the 15:00 snapshot. |
| all day | The gaps closed: "because of their great density, those killed were scarcely able to fall down" (WP [V]). | Gaps left by routed blocks are never closed. | (b) Engine: lines that never close the gaps left by routed bodies. | Reported. |
| 10:00-16:00 | The knights fought at the wall with swords (WP [V]). | 30 charge refusals a day. The knights mill 100-250 m below the wall, bunched in the centre. Norman losses are 3-8%, against about 25%. | (b) Engine: no melee at the halt for cavalry against a steady wall (deep dive cause 4). | Reported. |
| 09:05 to 12:00 | The English held "without advancing" (WP [V]). | The levy attacks the Norman archers "on own initiative" at 09:05 and stands jammed against the back of the housecarls all morning. | (a) Scenario: the levy leader had no initiative or obedience, so the defaults applied. Every other English leader has 0.15 / 0.9. | **Fixed:** initiative 0.15, obedience 0.9, with a note citing WP. |
| 10:00-15:00 | The fyrd broke ranks to pursue the Bretons and, twice more, the feigned flights (WP [V]). | English doctrine `pursuit: never` for the whole army, so no fyrd body pursues. The feints draw nobody. | (a) Scenario, a compensation: it contradicts WP and the scenario's own conduct doc (section 8.4). | **Not adopted.** Tested over 8 seeds: removing it drops dispositions from 62% to 56%. The pursuers run 1-2 km (English depth 1,918 m at 12:00) and are not cut off by the Norman horse, which does not fight. With the engine as it is, the fix makes positions less like history, not more. Re-test once cavalry melee and the pursuit range of undisciplined foot are fixed. |
| 09:00 | Bretons on the left (WP [V]); on the right (Carmen [V]). | Bretons on the west (left). | (c) Source conflict. | Kept WP; both are cited. |
| 09:00-09:50 | Archers shoot first (WP, Carmen [V]), and again in the last phase (WP [V]; Wace [S]). | Each archer has 3 loads (120 arrows) with no source cited, all shot by 09:50. The 15:30 "shoot high" order finds empty quivers. | (a/b) The ammunition figure is unsourced, and the engine has no resupply. | Reported, not changed: cutting the ammunition would remove the morning archery the sources describe, and resupply is engine work. |
| ~16:30 | The English break at dusk after Harold dies. | Outcome is split 4-4. When the English do break, the timing varies widely. | Downstream of the items above. | (c) / engine. |

## 4. What was changed

1. **Disposition keyframes (30).**
   - English army and the three wings at 09:00, 10:00, 12:00 and 15:30.
   - Housecarls at 16:15.
   - The three Norman divisions at 09:00, 10:15, 12:00 and 15:30.
   - The Norman army's front at 10:00.

   They replace the five old position checkpoints. Every sd is set from how precise the source is (see grading section 8.4). Each `desc` cites its source and the map anchor (the crest at y = 500).
2. **Levy leader:** initiative 0.15 and obedience 0.9, as for every other English command. The source is WP's *sine procursu*, and a `note` field is added.
3. **Research notes:**
   - The conduct doc's claim that the archers stood behind the infantry is corrected: WP puts them in front.
   - The feigned-flight count (two) and the Breton passage are verified.
   - "Twilight" is attributed to Florence of Worcester.

## 5. Screenshots (viewer seed 1)

The levy's place is the only visible change: it is jammed behind the housecarls before the fix and in the rear after it. The angled strips and the cluster of Norman horse are the engine issues listed above.

| 14:45 before | 14:45 after |
|---|---|
| ![](../../img/review/hastings_1445_before.png) | ![](../../img/review/hastings_1445_after.png) |

| 12:00 before | 12:00 after |
|---|---|
| ![](../../img/review/hastings_1200_before.png) | ![](../../img/review/hastings_1200_after.png) |

## 6. Numbers

**Realism audit**, 8 seeds, mean per snapshot, before → after:

| Metric | Before | After |
|---|---|---|
| overlap | 1.67 | 1.59 |
| xcross | 0.171 | 0.145 |
| face_pct | 18.31 | 18.38 |
| rout_thru | 0.039 | 0.039 |
| drift | 0.24 | 0.27 |

Overlap and xcross improve. face_pct and drift are within noise: identical in 2 of 3 spot-checked seeds, because the initiative roll does not fire there.

**Fidelity**, local, 8 seeds, keyframes only → keyframes plus the levy fix:
- Disposition: 66.2% → 68.7%.
- Battle fidelity: 67.5% → 65.8%. The winner flips in one seed (Normans 5-3 → 4-4), which is within noise.

The README's 72 for Hastings did not include dispositions. Weighted at 3, the new dispositions pull Hastings down by about 5 points, because the wall really is fragmented.

**Pod A/B**, seeds 1-8. Base is the keyframes only; the variant adds the levy fix. Hastings 67.5 → 65.8 (seeds 1-4: 65.1 → 65.7; seeds 5-8: 69.9 → 65.9). The two-battle sum is -3.9, inside the ±17 noise band at 8 seeds: neutral.
