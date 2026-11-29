# Pydna (22 June 168 BC): scenario cross-check

Scope: `scenarios/pydna.json` against the Wikipedia article "Battle of Pydna" (fetched once this session). Wikipedia was read through a summarising fetch, not verbatim, so the quoted phrases in section 4 must be checked against the live page before they are cited in a grading change. Primary sources (Livy 42-44, Plutarch Aem. 18-21, Poseidonius as relayed by Plutarch) are used only as Wikipedia reports them.

Denominators used below (from the scenario, matching its own checkpoint descriptions):
- Macedonian side: 31,780 (oob sum, cavalry and Thracians included).
- Roman side: 29,640 (oob sum, Nasica column and river guard included).

## 1. Scenario strength sums vs Wikipedia

### Macedonians

| Group | Scenario (count x men) | Subtotal |
|---|---|---|
| Phalanx left, centre, right | 28x256 + 28x256 + 24x256 | 20,480 |
| Agema (royal guard) | 12x250 | 3,000 |
| Light infantry (left, right) | 8x250 + 6x250 | 3,500 |
| Cavalry | 16x250 | 4,000 |
| Thracians | 4x200 | 800 |
| **Total** | | **31,780** |

Wikipedia: infobox "closer to 30,000 (including ~3,000 cavalry)"; Livy 42.51 "more than 20,000" phalangites out of 43,000 at the start of the war.

- Total is about 6% above "closer to 30,000". Acceptable, but at the top of the range.
- Phalanx-type infantry is 23,480 (including the agema) versus Livy's "more than 20,000" phalangites. Within range.
- Cavalry is 4,000 (Macedonian only), against the infobox's ~3,000. It is also 800 Thracian infantry on top, so cavalry plus Thracians is 4,800 against Livy 42.52's "up to 4,000 Macedonians and Thracians". The scenario is above the top of the source range. Recommend reviewing `oob` mac_cav (count 16 to 12 gives 3,000), which is an oob edit, not a checkpoint edit, and is not in the table in section 3.
- The agema is typed `phalangite`. Wikipedia's summary describes the 3,000 Agema as peltasts who held cohesion longer than the phalanx. Recommend checking the unit type against the article's wording.

### Romans and allies

| Group | Scenario | Subtotal |
|---|---|---|
| Four legion/ala brigades (each: hastati 1,500 + principes 1,500 + triarii 750 + velites 1,500 = 5,250) | 4 x 5,250 | 21,000 |
| Paelignians | 5x200 | 1,000 |
| Cavalry (left 1,200; right 1,600; Samnite squadrons 120; Nasica horse 120) | | 3,040 |
| River guard infantry (2 x 300) | | 600 |
| Nasica column infantry (20 x 200) | | 4,000 |
| **Total** | | **29,640** |

Wikipedia: infobox "28,600-37,000 (including 3,400 cavalry)"; body "22,000 to 34,000 infantry".

- Total 29,640 is inside the range.
- Infantry is 26,600, inside 22,000-34,000.
- Cavalry is 3,040, about 11% under the 3,400 cited. Minor.
- Wikipedia does not mention the Paelignians or the river guard. Those 1,600 men (1,000 + 600) rest on Livy and Plutarch only.

Totals check out against the scenario's own checkpoint descriptions: 31,780 (pyd_mac_killed) and 29,640 (pyd_rom_killed).

## 2. Checkpoints that disagree with Wikipedia or their own desc

| id | Scenario | Wikipedia / internal evidence | Verdict |
|---|---|---|---|
| `rom_win` | Roman victory | Infobox "Roman victory" | Agrees |
| `mac_breaks` | Army break 16:15-18:00 | Centres engaged "at about 3 PM"; battle "lasted about an hour"; pursuit "until nightfall" | Start looks about 15 min late. The desc's "~2-3 h total" also does not match an end-of-battle near 17:00 from the 14:30 start. Change start to 16:00. |
| `mac_losses` | 0.55-0.97 of Mac | Infobox 20,000 killed + 11,000 captured = 31,000 against an army "closer to 30,000" | Band is compatible. Wikipedia's own totals exceed its army size, so the upper bound is set by inflated figures. The desc says "of ~32,000"; the denominator is 31,780. Desc text only. |
| `rom_losses` | max 0.05 | Infobox "Moderate", no count | Agrees (no conflict) |
| `ratio` | min 15 | No Roman figure beyond "Moderate" | Not testable against Wikipedia. Rests on Livy's 80-100 dead. Desc says ">> 10", min is 15; consistent. |
| `cav_never` | Grade A, never contacts | Wikipedia: "other sources state that the cavalry did not participate in the fight"; Plutarch: cavalry "had yet to engage"; article presents it as disputed. Perseus fled "with the cavalry on the Macedonian right". | Contested, not settled. Grade A overstates it. |
| `pael_hurt` | Paelignian losses min 0.06 at 15:55 | Wikipedia does not mention the Paelignians | Unsupported by Wikipedia; sole basis is Livy 44.40-42 and Plutarch 20, both pro-Roman. Grade B overstates it. |
| `phalanx_front` | Losses max 0.06 at 15:50, "invulnerable while compact" | Wikipedia: phalanx "lost cohesion" on uneven ground; no invulnerability claim | The rhetoric is Livy's ("irresistible"), pro-Roman. Grade A overstates it. |
| `gaps_then_rout` | Routs 16:15-17:45, frac 0.5 | Same timing issue as `mac_breaks` (battle from about 3 PM, about an hour) | Start looks late. Change start to 16:00 for consistency. |
| `agema_dies` | losses min 0.8 | Wikipedia: Guard "fought to the death" | Agrees |
| `perseus_lives` | leader_killed never; desc "Perseus escapes" | Infobox: Perseus listed as "POW" | Check passes (not killed), but the desc "escapes" conflicts with the infobox. He was captured later, not on the field. |
| `pyd_pc_contact` | Phalanx centre at (2326, 2600) at 15:50 | Wikipedia: centres engaged "at about 3 PM" | About 50 min late. The scenario's own desc places it 30 min after the 15:20 advance, which is itself the design window. Move to 15:30 or revisit the advance time. |
| `pyd_agema_hold` | Guard holds at (3126, 1850) at 16:50 | Wikipedia: Guard fought to the death, "to its left" | Agrees on behaviour. Left/right orientation vs the oob naming should be checked (see section 1). |
| `pyd_pc_flight` | Remnant at (2326, 1000) at 17:00, tol 500, grade C | Livy 44.42 "fled to the shore" (not in Wikipedia's summary). Wikipedia: Perseus fled with the cavalry. | Existence of a rout agrees. The desc calls the point "well south of its line", but y=1000 is in the -y direction (Macedonian retreat bearing 0, which is the rear). The compass word is inconsistent with the scenario frame. |
| `pyd_mac_killed` | 0.55-0.85 of 31,780 | Infobox 20,000 killed. 20,000 = 0.629; 25,000 (Plutarch, "over twenty-five thousand") = 0.787 | Agrees. The desc notes the band would need to rise to about 0.90 if cavalry were excluded; Plutarch's figure is partisan. |
| `pyd_mac_captured` | 0.28-0.40 of 31,780 | Infobox 11,000 captured = 0.346 | Agrees. Livy-only source for the breakdown (6,000 + 5,000). |
| `pyd_rom_killed` | 0.002-0.005 of 29,640 (59-148 men) | Wikipedia gives no count ("Moderate") | Not testable against Wikipedia. Rests on Livy "not more than 100"; Plutarch gives 80-100. |
| `pyd_pael_killed` | Grade C, 4-10% of 1,000 | Not in Wikipedia | Not testable; grade C is right. |
| `pyd_agema_killed` | 0.8-1.0 of 3,000 | "Fought to the death" | Agrees |

## 3. Recommended edits

| Checkpoint id | Field | Old | New | Reason |
|---|---|---|---|---|
| `mac_breaks` | `from` | "16:15" | "16:00" | Wikipedia: centres engaged about 3 PM; battle lasted about an hour |
| `gaps_then_rout` | `from` | "16:15" | "16:00" | Same timing basis as `mac_breaks`; keep the two windows consistent |
| `pyd_pc_contact` | `at` | "15:50" | "15:30" | Wikipedia: centres engaged about 3 PM; 15:50 is about 50 min late. Keep the desc's derivation note, updated. |
| `cav_never` | `grade` | "A" | "B" | Wikipedia reports the cavalry non-participation as disputed ("other sources state...") |
| `pael_hurt` | `grade` | "B" | "C" | Only pro-Roman sources; Wikipedia does not mention Paelignian losses |
| `phalanx_front` | `grade` | "A" | "B" | "Invulnerable" is Livy's rhetoric; Wikipedia says the phalanx lost cohesion |
| `perseus_lives` | `desc` | "Perseus escapes" | "Perseus leaves the field; captured later (infobox: POW). Check is only that he is not killed on the field." | Infobox says POW |
| `pyd_pc_flight` | `desc` | "...well south of its line..." | Replace "south" with the scenario-frame term (the -y / retreat-bearing-0 direction) | Compass word inconsistent with the coordinates; the point lies in the -y direction |
| `mac_losses` | `desc` | "of ~32,000" | "of 31,780" | Denominator matches the oob sum |

Outside the checkpoint table (for the oob owner):
- `mac_cav` count 16 to 12 (3,000 cavalry) would match the infobox's ~3,000. Livy's "up to 4,000 Macedonians and Thracians" also argues against 4,000 Macedonian horse plus 800 Thracians.
- `mac_agema` type `phalangite` may need to be peltast-type per Wikipedia's summary.

## 4. Source-reliability notes (from Wikipedia)

Quotes are from the summarising fetch and must be checked verbatim before use:
- Maintenance tags: the article "lacks inline citations" and "relies excessively on references to primary sources".
- Cavalry: "other sources state that the cavalry did not participate in the fight".
- Corps cut off: "Other reports state that due to confusion or tactical error from the king, a corps of 10,000 Macedonians were cut off." The article tags this "Who?".
- Poseidonius (via Plutarch): the king was injured and taken to Pydna at the start. This conflicts with Perseus fleeing during the battle.
- Wikipedia cites Livy most often (42.51, 42.52, 44.20, 44.32, 44.42), then Plutarch. It does not mention Polybius or Diodorus.

Single-partisan items in the scenario (no independent support in Wikipedia): the Paelignian losses (`pael_hurt`, `pyd_pael_killed`), the Salvius standard episode, the phalanx "invulnerable" claim (`phalanx_front`), and the Roman dead of 80-100 (`pyd_rom_killed`, Livy and Plutarch only). The Macedonian 20,000 killed (Livy "as many as") and 25,000 (Plutarch) are both from pro-Roman authors and may be inflated.
