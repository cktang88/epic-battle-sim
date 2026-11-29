# Cross-check: scenarios/zama.json against Wikipedia "Battle of Zama"

Source checked: https://en.wikipedia.org/wiki/Battle_of_Zama (fetched once; infobox, body and historiography sections read; the last ~52k characters of the article were not read).

## 1. Scenario strength sums vs Wikipedia

Sums are count x men per unit, from the `oob` block.

| Side | Scenario sum | Wikipedia (infobox / body) | Assessment |
|---|---|---|---|
| Romans (all) | 35,460 | c. 40,000 (lead; Bagnall 1999/2011) or 29,000-30,000 (infobox; "they usually give") | Inside the 29k-40k span, above the infobox figure. |
| Roman infantry | 30,000 incl. velites (6,000); 24,000 excl. velites | 23,000-24,000 infantry | Matches only if velites are excluded from the infantry figure. State this in the JSON or desc. |
| Roman cavalry | 5,460 (Laelius 1,500 + Masinissa 3,960) | 6,100 | About 10% under. Acceptable. |
| Carthaginians (all) | 40,500 | c. 40,000 or 50,000 (lead and infobox) | Matches the low reading. Scenario picks the lower figure without saying so. |
| Carthaginian infantry (incl. slingers, mercenaries, elephants) | 35,880 (elephants 240 counted as men) | 36,000 | Good match. |
| Carthaginian cavalry | 4,620 (Numidian allies 2,640 + Carthaginian horse 1,980) | 4,000 | About 15% over. |
| War elephants | 20 units x 12 "men" = 240 | 80 elephants | Mismatch. The desc says "80 elephants" but the JSON has count 20. Either each count is a group of 4 elephants (not stated) or the count is wrong. Needs a decision. |

Note on Roman strength: the Wikipedia lead says ~40,000 while the infobox says 29,000-30,000. Wikipedia itself is inconsistent here; the scenario's 35,460 sits between them.

## 2. Checkpoints that disagree with Wikipedia or with their own desc

| id | Field | Scenario | Evidence | Verdict |
|---|---|---|---|---|
| car_losses | desc | "Polybius 20,000 + 'nearly as many'" | Wikipedia: Polybius says 20,000 killed and "as many again taken prisoner". "Nearly as many" is not Wikipedia's wording. | Minor desc mismatch. Band 0.45-1.0 is consistent with Wikipedia's 40,000 total. |
| car_losses / car_dead / zm_car_captured | internal consistency | dead + captured = 40,000 vs army 40,500 | Wikipedia's own figures: 20,000 killed + 20,000 captured = 40,000, plus Hannibal's escape with 6,000 infantry and 500 cavalry (Taylor 2019). That totals about 46,500. This only fits if the Carthaginian army was 50,000, not 40,000. The scenario's 40,500 with 40,000 losses leaves about 500 survivors, which contradicts the escape. | Real conflict. Flag it. The army size or the casualty bands should change. |
| car_cav_r_routed | to | 07:50, desc "within 40 min" | Script charge by Laelius at 07:02 (rom_cav_r/rom_cav_l orders). 07:50 is 48 min after the charge. Wikipedia gives no times. | Internal mismatch between band and desc. |
| car_cav_l_routed | to | 07:50, desc "within 40 min" | Same as above; Masinissa charge at 07:02. | Same. |
| car_dead | min / max | 15,000-45,000 | Wikipedia: 20,000 killed. The band is consistent but very wide (covers nearly any plausible value). | Consistent; band is loose. |
| zm_car_captured | max | 0.50 (20,250 men) | Wikipedia 20,000 captured = 0.494 of 40,500. Only 0.006 inside the max. | Consistent but fragile. |
| zm_car_killed | desc | "modern estimate 15,000" | Wikipedia gives no modern estimate for Carthaginian dead; it gives only Polybius's 20,000. The "15,000 modern estimate" is not supported by the Wikipedia text fetched. | Desc attribution is unverified here. Band still contains 20,000 (0.494). |
| rom_losses / zm_rom_killed | band | 500-3,000; 0.02-0.08 | Wikipedia: "at least 1,500 killed", "five per cent or more". 1,500 = 0.042 of 35,460. | Consistent. |
| ratio | band | 8-40 | Wikipedia 20,000 / 1,500 = 13.3. | Consistent. |
| car_breaks | from | 07:45, desc "around the cavalry return" | Scripted cavalry return is 08:10. Window opens 25 min before the return. Wikipedia gives no times. | Not contradicted by sources; the window is loose relative to its own desc. |
| hannibal_lives | never | Hannibal escapes | Wikipedia: "Hannibal was one of the few Carthaginians to escape"; reached Hadrumetum with 6,000 infantry and 500 cavalry. | Consistent. |
| scipio_lives | never | Scipio survives | Wikipedia names Scipio as commander and gives him the Africanus title; survival is implied, not stated in the fetched text. | Consistent (implied). |
| rom_hast_holds | never, frac 0.5 | "Hastati never break" | Wikipedia says nothing about Roman legion routing; it is a design assumption. | Unsourced; grade B overstates it. |
| rom_win / rom wins | winner | Roman victory | Wikipedia infobox: Roman victory. | Consistent. |
| vets_contact, eleph_spent, mercs_break, car_cav_*_routed (except 07:50) | times | various | No clock times in Wikipedia. Desc and script timing agree for eleph_spent (07:00 order, 30 min). mercs_break window (07:20-08:15) is plausible but its contact time is not stated. | No source conflict. |
| zm_vets_deploy_rear, zm_second_holds, zm_cav_l_rear_east, zm_cav_r_rear_west | position | various | Wikipedia gives no coordinates; positions are derived from the scenario frame. Desc arithmetic checks out against the JSON lines (e.g. veterans W at x 2000, tolerance covers 1700). | No source conflict; cannot be verified from Wikipedia. |

Non-checkpoint oob note: Wikipedia describes the third-line veterans as "mostly Bruttians". The scenario gives the east half of the veterans as `iberian_scutarius` (quality 0.8). Wikipedia does not say which unit types they were; flag only as a type question.

## 3. Recommended edits

| checkpoint id | field | old | new | reason |
|---|---|---|---|---|
| car_cav_r_routed | to | "07:50" | "07:42" | Desc says within 40 min of the 07:02 charge; 07:50 is 48 min. Alternatively keep 07:50 and change desc to "within 48 min". |
| car_cav_l_routed | to | "07:50" | "07:42" | Same as above. |
| car_losses | desc | "Polybius 20,000 + 'nearly as many'" | "Polybius 20,000 killed and 'as many again' taken (Wikipedia paraphrase; Polybius 15.14.9)" | Match the source wording. |
| car_losses | desc (add) | (none) | Add: "Dead + captured 40,000 + Hannibal's escape (~6,500) exceeds a 40,500 army; this implies the Carthaginian army was closer to 50,000 (Wikipedia's alternative)." | Records the internal conflict so later edits are not made blind. |
| zm_car_captured | max | 0.50 | 0.55 | 20,000 / 40,500 = 0.494 sits 0.006 below the max; widen to keep the Polybius value inside the band with margin. |
| car_dead | min / max | 15000 / 45000 | 17000 / 25000 | Wikipedia gives 20,000 (Polybius only); the current band is loose enough to pass almost any outcome. Optional. |
| rom_hast_holds | grade | "B" | "C" | No source in Wikipedia supports "hastati never break"; it is a design assumption. Or keep B and change desc to "design assumption, not in sources". |
| zm_car_killed | desc | "modern estimate, conduct doc" for 15,000 | Mark the 15,000 low end as unverified; Wikipedia gives only 20,000 | Desc attribution cannot be confirmed against the Wikipedia text. Band unchanged. |
| car_breaks | from | "07:45" | "08:00" (optional) | Desc says "around the cavalry return" (08:10 in script). Narrower window reduces spurious passes. Design choice, not a source fact. |
| (oob) car_eleph | count / men | count 20, men 12 | Either count 80 (1 unit = 1 elephant) or add a note that count 20 x 4 elephants | Desc and Wikipedia both say 80 elephants; the JSON sums to 240 men-equivalent. Needs a decision by the scenario author. |
| (oob) car_cav totals | - | 4,620 cav | optional: reduce Numidian allies 8 -> 7 (4,290) | Carthaginian cavalry is 15% above Wikipedia's 4,000. Optional. |

## 4. Source reliability (quoted from Wikipedia)

- Polybius: "broadly objective and largely neutral" (Lazenby 1996, pp. x-xi; Hau 2016, pp. 23-24). The article notes he treated the relatives of Scipio Aemilianus "unduly favourably" (Goldsworthy 2006, pp. 20-21; Lazenby 1996, pp. 82-84). Andrew Curry calls him "fairly reliable".
- Casualty figures rest on Polybius: "Polybius states that 20,000 Carthaginians were killed and as many again taken prisoner." Roman 1,500 killed is also Polybius's figure ("five per cent or more" of the force, per the article).
- Livy: "relied heavily on Polybius"; Goldsworthy says "reliability is often suspect" (2006, p. 222); Hoyos says Livy's Zama account is "bizarrely at odds with Polybius' which he seems not to understand fully" (2015, p. 3).
- Appian: 50,000 Carthaginians "is discounted by many modern historians" (Goldsworthy 2006, p. 302). Appian and Dio are "clearly far inferior" to Livy (Lazenby 1998, p. 87).
- Modern estimates given in the article: Roman 29,000-30,000 (infobox) or 40,000 (Bagnall); Carthaginian 40,000 or 50,000; second line 12,000 (uncertain, "poor morale or freshly raised recruits", Lazenby 1998, p. 222); veterans 12,000-20,000 ("battle-hardened", Carey 2007, p. 116; Goldsworthy 2006, p. 303; Miles 2011, p. 317).
- The article gives no clock times for the battle.

Reliance summary: every casualty band in the scenario (car_losses, car_dead, rom_losses, ratio, zm_car_*, zm_rom_killed) traces back to Polybius with at most a Livy echo. Grades should reflect that the casualty picture is single-source (Polybius) with a modern cross-check that is only partly independent.
