# Cavalry, chariot horse and elephant parameters: research notes

Scope: physiology and battlefield performance of cavalry horses, with brief notes on chariot horses and elephants, for the epic-battle-sim parameter set.

Method and limits: web search plus fetch. Many primary journal pages (Nature, J. Exp. Biol. via silverchair) returned HTTP 403 and could not be read. Figures marked **[S]** come from search-result summaries or secondary sites and need checking against the original paper. Figures marked **[P]** were read directly from an open-access primary or review source. Figures marked **[A]** are assumptions or background knowledge, not sourced here, and are flagged as such.

**Update (second research pass, 2026-11-29):** the WebSearch budget for this run was exhausted after four queries, so the searches for Eaton/Rose/Hodgson VO2 data, Wickler 2001 load effects, and Hutchinson 2003 / Heglund 2010 elephant speeds were **not run**. The Nature PDF for Hoyt & Taylor 1981 redirected to an institutional login (not readable). The PMC article PMC6916616 is Usherwood (2019), *J. Exp. Zool. A* 333(1):9-19, doi 10.1002/jez.2268, a theoretical paper with no horse speed or VO2 values; it is used below only as a secondary citation of the Hoyt & Taylor abstract. No new numeric values were added in this pass. Items still at [S] or [A] remain so.

---

## 1. Gait speeds and energetics

| Item | Value | Source | Status |
|---|---|---|---|
| Hoyt & Taylor 1981 | "Gait and the energetics of locomotion in horses." *Nature* 292: 239-240, 1 July 1981. DOI 10.1038/292239a0. Authors Hoyt and Taylor. Finding: the walk, trot and gallop are each selected at speeds consistent with minimising metabolic cost (abstract wording as quoted in Usherwood 2019, PMC6916616). Volume 292 is confirmed by the publisher listing and the DOI. "Work on ponies" is not confirmed. | Search listing; Usherwood 2019 quoting the abstract | [P] for the qualitative finding and the citation; [S] for everything else. Per-gait ml O2/kg/min values and transition speeds **not read** (Nature PDF behind login). |
| Walk, dressage horses | 1.4-1.8 m/s | Scientific review cited by search | [S] |
| Walk to trot transition (ponies) | ~2 m/s | same review | [S] |
| Trot to gallop transition (ponies) | ~4-5 m/s | same review | [S] |
| Canter | 16-27 km/h = 4.4-7.5 m/s | Wikipedia "Canter and gallop" | [S] secondary |
| Gallop (typical) | 40-48 km/h = 11-13 m/s | Wikipedia "Canter and gallop" | [S] secondary |
| Racing Thoroughbred maximum | ~71 km/h = ~20 m/s | Research paper cited by search | [S] racehorse, not warhorse |
| Trot | not sourced | n/a | [A] use 3.5-4.5 m/s |

Cost of transport and work load: no value read. The search hit "Effect of load on preferred speed and cost of transport" (Journal of Experimental Biology, indexed but not read). Qualitatively, extra load raises the cost per metre and lowers the preferred speed. Magnitude unknown. Treat the rider-load effect as a model parameter with a wide range (see section 7).

**VO2max**

- Treadmill studies of Thoroughbreds (Rose, Hodgson and colleagues; Eaton and colleagues on the same protocols): 131-153 ml/kg/min in 8 horses; altitude study 143.5-172.6 ml/kg/min. VO2 rises linearly with speed up to ~10 m/s and plateaus at a speed of 9.3-12.0 m/s. [S] Read from search summaries; the Eaton and Hodgson/Rose primary papers were not opened.
- Rose et al. (1990) comparing five treadmill protocols in eight untrained Thoroughbreds: slow speed with high gradient gave the highest measured VO2max, with no plateau. [S]
- Working warhorses (not racehorses) would have lower fitness, so VO2max is likely lower than these trained values. [A]

---

## 2. Endurance, recovery and charges per day

**Sustained exertion and water loss [P]:** Lindinger (2022), "Oral Electrolyte and Water Supplementation in Horses," *Veterinary Sciences* 9(11): 626. DOI 10.3390/vetsci9110626.
- Total sweat rate: 10-15 L/h in horses, vs 2-3 L/h in humans (500 kg horse, 80 kg human).
- Sweat rate per area: 50 mL/m²/min (horse), 30 (human); horse surface area 5.09 m².
- Sweat can exceed 15 L/h on warm days during moderate work (cited van den Berg et al. 1998; Friend 2000).
- Unsupplemented endurance: about 40 L lost over 80 km at 16-18 km/h (Snow, cited by Ecker and Lindinger 1995).
- 45 min at 50% peak VO2: 11 L lost.
- Clinical dehydration threshold: 3% of body mass, about 15 L for a 500 kg horse.

**Blown horses and recovery:**
- Zorndorf (1758): Frederick required his mounted regiments to deliver three successive full-gallop charges. Prussian regiments that formed at the halt and then charged in loose order often ended with blown horses. [S]
- Waterloo: Ponsonby's brigade came back with roughly 500 of 1,119 men. The Household Brigade and the Greys' horses were described as totally blown after their charges. [S]
- No source found for recovery time (minutes or hours) after a gallop, nor for a defined number of charges per day for British heavy cavalry, French cuirassiers or Seydlitz's regiments. This remains an open gap.

---

## 3. Drill: walk, trot, canter, gallop in a charge

- Standard charge sequence described for the period: walk on the march, trot when near the enemy, then gallop, with the gallop started close to the target. [S] One 19th-century British text says the gallop was to begin within 50 yards of the enemy front. This is 19th century, not Napoleonic.
- Murat reportedly walked on the march and trotted in contact. Wellington's cavalry usually went at full gallop. [S]
- A Wikipedia figure of a maximum charge speed of about 20 km/h (5.6 m/s) is tagged "citation needed." Faster progress broke formation and blew horses. [S, weak]
- Many cavalry-on-cavalry charges, including at Eylau, were probably made at the trot to keep formation. This comes from a forum post and is anecdotal. [S, weak]
- Nolan (*Cavalry: Its History and Tactics*, 1853) and Marbot's memoirs are the primary sources for exact pace distances. Not read. [A] Use the Wikipedia 20 km/h cap as an upper bound for a formed charge until these are checked.
- Knee-to-knee order at speed: no quantitative source found. Formation breaks down with speed. [S, from Zorndorf and the forum points above]

---

## 4. Heat, water, mud

- Heat: horses have a body-mass to surface-area ratio about 2.5 times a human's (100 vs 40 in the Lindinger table). This means fast heat storage and a rapid core-temperature rise. [P] No numeric heat-storage limit given.
- Humid heat raises sweat rate more than dry heat, because evaporation is less effective. [P qualitative]
- Water intake: no L/day value found in the source read. [A] Assume 40-60 L/day when working in hot conditions.
- Mud and ploughed ground: at Waterloo the churned, wet ground was said to incapacitate the British cavalry. [S] No speed-penalty figure found. [A] Model a speed penalty of 20-40% on soft or ploughed ground.

---

## 5. Horses refusing to close with formed infantry, squares, elephants and camels

- Keegan (cited secondhand): cavalry charges against disciplined infantry often failed because horses would not gallop into a dense mass. [S]
- Infantry square: infantry often held fire until the charging horses were about 30 m away. [S, Wikipedia "Infantry square"]
- Pike walls, squares and stakes blunted charges. [S]
- Elephants: feared mainly for their tendency to panic and stampede, including into their own lines. [S]
- Camels: could panic horses that had never encountered them. Pterium: Lydian horses panicked against dromedary riders. [S, single source]
- Horses avoided formed infantry, but wounded horses were unpredictable and sometimes crashed into them. [S, forum]

Model suggestion: a per-charge refusal or break probability against dense formed infantry (not a fixed speed), and a panic check for horses facing elephants or camels when not habituated.

---

## 6. Elephants

- Walking: "a leisurely 38 cm/s" stroll, fastest recorded in that study 4.97 m/s. Heglund et al. (2010), *Journal of Experimental Biology*, 34 elephants, Thai Elephant Conservation Center. [P, via Scientific American summary of the paper]
- A 2003 Nature study (42 Asian elephants on a 100 ft track) found average walking speed of 4.5 mph (2.0 m/s), with some elephants up to 15 mph (6.7 m/s). [S]
- Kinematics study (48 Asian elephants, 2006): fastest reliable speed 6.8 m/s, slow walk 0.40 m/s. [S] Conflicts with the 4.97 m/s from Heglund; the two studies used different protocols.
- Energetics: minimum cost of transport at walking speeds 1.3-1.5 m/s. [S]
- Heat: 2013 *Journal of Experimental Biology* study, two Asian elephants at Audubon Zoo, 8-34.5 degrees C. In full sun, 56-100% of metabolic heat was stored in the body; nocturnal activity reduced storage to 5-64%. [S] Very small sample.
- Endurance: no data found on sustained pace or distance. [A]

---

## 7. Recommended model values

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Walk speed (cavalry) | 1.5 m/s | 1.4-1.8 | Medium-high | [S] dressage review |
| Trot speed | 4.0 m/s | 3.5-4.5 | Low | [A] |
| Canter speed | 6.0 m/s | 4.4-7.5 | Medium | [S] Wikipedia |
| Charge (gallop) speed, formed | 7-9 m/s | 5.6 (20 km/h cap) to 11 | Low-medium | [S] cap; [S] gallop 11-13 |
| Max gallop speed (warhorse) | 11 m/s | 10-13 | Medium | [S] Wikipedia |
| Sustained gallop before blown | 1-2 km at full pace (assumption) | 0.8-3 km | Low | [A] Zorndorf/Waterloo anecdote |
| Recovery between charges | 15-30 min (assumption) | 10 min to several hours | Low | [A] no source |
| Charges per horse per day | 1-3 full-gallop charges | 1-4 | Low | [A] Frederick's 3-charge requirement |
| VO2max, cavalry horse | 130 ml/kg/min | 110-170 | Medium | [S] Thoroughbred treadmill, discounted for working fitness |
| Sweat rate, hard work | 10 L/h | 5-15 (up to >20 on warm days) | Medium | [P] Lindinger 2022 |
| Dehydration threshold | 3% body mass (~15 L for 500 kg) | 3-5% | Medium | [P] Lindinger 2022 |
| Water need, hot working day | 40-60 L/day | 30-80 | Low | [A] |
| Horse mass, light cavalry | 500 kg horse | 450-550 | Medium | [A] typical |
| Rider + kit, light cavalry | 90 kg | 80-100 | Medium | Given in brief |
| Rider + kit, cuirassier/knight | 135 kg | 120-150 | Medium | Given in brief |
| Speed penalty for load (cuirassier vs light) | 5-10% | 0-20% | Low | [A] qualitative source only |
| Speed penalty, soft/ploughed ground | 25% | 20-40% | Low | [A] |
| Elephant walk speed | 1.2 m/s | 0.4-2.0 | Medium | [P] Heglund 2010; [S] 2003 study |
| Elephant charge speed | 4.5 m/s | 4.0-6.8 | Low-medium | [P] 4.97 m/s; [S] 6.8 m/s |
| Elephant endurance | not set | n/a | None | No source |
| Heat limit, elephant in sun | not set | n/a | None | [S] 2013 study, small n |
| Infantry square hold-fire distance | 30 m | 25-40 | Medium | [S] Wikipedia |
| Horse refusal into dense formed infantry | probabilistic, morale-based | n/a | Medium | [S] Keegan (secondhand) |

---

## 8. Gaps to close before the model is finalised

1. Hoyt & Taylor 1981 (Nature 292:239-240): read the numeric speeds and VO2 values directly. Still open: the Nature PDF redirects to login; try a library copy or a review that tabulates the per-gait values.
2. Eaton et al. (1995) and Rose et al. (1990) for the VO2max protocols; the summaries conflict on values.
3. Nolan 1853 and Marbot's memoirs for exact charge pace and distances.
4. Recovery time after gallop and charges-per-day figures: look for remount and casualty histories (Waterloo, Zorndorf, Eylau) and Prussian/French cavalry regulations.
5. Cost of transport under load (Journal of Experimental Biology "Effect of load on preferred speed and cost of transport").
6. Elephant speed discrepancy: 4.97 m/s (Heglund 2010) vs 6.8 m/s (2006 kinematics). Read both papers.
7. Chariot horses: nothing researched beyond the general notes above.
