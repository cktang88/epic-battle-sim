# Cross-check: scenarios/austerlitz.json vs Wikipedia "Battle of Austerlitz"

Scenario file: `/home/user/epic-battle-sim/scenarios/austerlitz.json`
Reference: https://en.wikipedia.org/wiki/Battle_of_Austerlitz (fetched once; the cached text was truncated at about 100k of 220k characters, so the Endgame section, footnotes c-h and the source-reliability discussion were not read; see section 4).
Internal references: `docs/research/conduct/austerlitz.md`, `docs/research/battles/agincourt_austerlitz.md`.

No other file was edited.

---

## 1. Strength sums by side vs Wikipedia

The OOB tree was walked from the two roots (`napoleon`, `kutuzov`). Totals are sum of `count` x `men` over all leaf units. The scenario models the whole listed field in terms of named corps and columns, but a few named Wikipedia formations are missing or are not separately modelled (see below).

| Side | Scenario men | Units (artillery units) | Wikipedia infobox | Wikipedia text | Position |
|---|---|---|---|---|---|
| French | 72,958 | 163 (16) | 65,000-75,000 | "some 72,000 men and 157 guns" | Inside both |
| Allied | 75,518 | 139 (18) | 73,000-89,000 | "about 85,000 soldiers ... and 318 guns" | Inside the infobox range, but about 9,500 (11%) below the text figure and at the bottom of the range |

Subtree detail for the Allied gap:

- `buxhoeveden` (Left Wing, incl. Kienmayer): 32,548
- `col4` (Centre, Russian + Austrian): 17,960
- `bagration` (Right Wing): 11,282
- `liechtenstein` (Cavalry column): 4,360
- `rguard` (Russian Imperial Guard): 9,368

The research notes (`docs/research/conduct/austerlitz.md`, around line 23 and 278) record that Wikipedia gives 43,000 for the left wing where napoleon-empire gives 30,000. The scenario's 32,548 follows the lower figure. Adding about 10,000 to the left wing would bring the Allied total close to the Wikipedia text figure of about 85,000. I could not verify the 43,000 figure in this session because the fetched text did not reach the relevant part of the article.

Whole-field gaps (not editable from the sources checked here):

- Wikipedia's French list includes "Royal Guard (Kingdom of Italy)". The OOB has no such unit.
- Wikipedia's Allied list includes a separate "Advance Guard of the Tsar". The OOB places Dolgorukov's advance guard under Bagration (`bag_a`) and has no separate Tsar's advance guard.
- Artillery is modelled as batteries (16 French, 18 Allied units), not guns. Wikipedia's gun totals (157 and 318) cannot be compared directly without the per-battery gun count.

---

## 2. Checkpoints whose band or time disagrees with Wikipedia or with their own desc

Wikipedia's fetched text gives times for only a few events (contact at Telnitz about 08:00; Pratzen attack about 08:45-09:00; Napoleon's "One sharp blow" order). Most timing checks below are therefore tested against the scenario's own `desc`, its `script` orders and the research notes, which in turn cite secondary sources.

**A. `przybyszewski_late`: internal contradiction (high).** The check is `routs`, `frac` 0.5, `never: true`, `to: "12:30"`. The desc says the column "still fights at 13:00 (rearguard action to ~16:00)". A window ending at 12:30 contradicts the desc, and `never: true` with a 12:30 end is inconsistent. Evidence: Przybyszewski's report, quoted on Wikipedia as "engaged in battle from 7 a.m. to 4 p.m." (the report is Allied, so this is a participant source); research note CA-11 also gives about 16:00.

**B. `left_wing_routs`: start time (high).** Band 12:30-16:30. The desc says the left wing routs "12:30-16:30" but the sub-note in the same desc and research CA-10 say the left wing collapses from 14:00 ("dangerously separated" at 14:00, research note `conduct/austerlitz.md` line 183). Wikipedia's fetched text gives no left-wing collapse time. Evidence is secondary-only.

**C. `guard_cav_routed`: band opens before the order that causes it (high).** Band 10:30-13:45. The script orders the Russian Guard cavalry to charge at 11:50 (`rguard_cav`, Constantine) and Rapp's counter-charge at 12:10 (`guard_cav`). A rout cannot precede the charge. The desc also says 10:30. Wikipedia's fetched text does not describe Rapp's charge. The composition of Rapp's force comes from frenchempire.net (2 squadrons, a partisan French source) versus a Wikipedia-derived snippet (4+4 squadrons), so the band rests on a single French source.

**D. `guard_counter`: start time (medium).** Band 10:15-13:30. The script orders the Guard infantry counter-attack at 11:20 (`rguard_inf`). The desc gives 10:15. Wikipedia gives no time for the Guard counter-attack. The grading note records a dispute between 11:30 and 13:00. The band end of 13:30 is compatible with both.

**E. `telnitz_contact`: start time (low).** Band 07:00-08:30; desc says 07:30-08:15. Wikipedia: "The battle began at about 8 a.m., with the first allied lines attacking the village of Telnitz." The band is compatible with Wikipedia but starts 30 minutes earlier than the desc.

**F. `loss_french`: band wider than desc and infobox (medium).** Band 6,500-11,000 absolute. Desc says 8,000-10,000. Wikipedia's French total block is 8,569-9,288 (dead 1,288-1,537; wounded 6,708-6,991; captured or missing 573-760). The band is not contradicted, but it is about 2x looser than the sourced range.

**G. `loss_allies`: band wider than desc (low).** Band 24,000-40,000; desc 25,000-38,000. Wikipedia's Allied total block is 27,000-36,000 (killed or wounded 15,000-16,000; captured 12,000-20,000). Both the band and the desc contain it.

**H. `austerlitz_al_captured`: desc understates Wikipedia (medium).** The desc says the sourced Allied captured figure is "11,000-12,000" and calls the upper bound 0.27 (20,000) unsupported. Wikipedia's infobox gives Allied captured as 12,000-20,000. The upper bound therefore now has a Wikipedia source, although the footnote text was not read. The band (0.13-0.27) is unchanged; only the desc needs revising.

**I. `ratio`: minimum looser than the Wikipedia totals (low).** Min 2.5. Wikipedia totals imply 27,000/9,288 = 2.9 at the lowest and 36,000/8,569 = 4.2 at the highest. The desc says "historical ~3-4".

**J. `telnitz_french` and the Friant script target: source conflict, no band edit (review).** The check (Telnitz French-held by 12:00) is consistent with the research notes. But the script sends Friant to Telnitz at 10:15 (`friant`), whereas Wikipedia's text says "Friant's division retook Sokolnitz" and gives no time. The Telnitz retake comes only from the research notes (`conduct/austerlitz.md` sections 2.2 and 4). This needs Duffy or Goetz before either the script target or the check is changed.

**Consistent, no edit recommended:** `allies_break` (12:00-16:30); `fr_win`; `fr_never_breaks`; `pratzen_taken` (11:00; Wikipedia's situation map is at 09:00, and the desc's hour of fighting from about 09:00 is compatible); `pratzen_held` (13:00); `soult_contact` (08:50-10:00, against the 08:45 order); `col4_counter` (08:50-11:30); `sokolnitz_french` (14:00); `telnitz_french` band itself; `legrand_tel_hold` (08:30); `legrand_sok_hold` (09:30); `liech_cover_centre` (09:00); `davout_goldbach_hold` (09:30; Wikipedia says Davout "force-marched from Vienna", the desc says "110 km march in 48 h" from the research notes; not contradictory); fog table (clears about 08:54 by `fog` [2.4 h], against Wikipedia's "mist already clearing" at about 08:45).

**Losses checks, sourced figures:** `austerlitz_fr_killed` (0.015-0.025; Wikipedia 1,288-1,537 of 72,958 = 0.018-0.021), `austerlitz_fr_captured` (0.006-0.012; Wikipedia 573-760 = 0.008-0.010) and `austerlitz_al_captured` band (Wikipedia 12,000-20,000 = 0.159-0.265) are all consistent with Wikipedia.

**Single partisan source:** `austerlitz_rguard_cav_killed` and `austerlitz_rguard_cav_captured` rest on frenchempire.net ("500 dead", "200 taken prisoner"), a French-partisan source for a Russian loss. Wikipedia does not give these figures. Grade C is appropriate.

---

## 3. Recommended edits

Only the scenario file would change. None has been applied.

| Checkpoint id | Field | Old | New | Reason |
|---|---|---|---|---|
| przybyszewski_late | to | "12:30" | "16:00" | Desc says fights to about 16:00; "7 a.m. to 4 p.m." quote; 12:30 contradicts `never` and the desc. |
| przybyszewski_late | desc | "3rd Column still fights at 13:00 (rearguard action to ~16:00)" | keep, after the `to` change, state that the window covers the rearguard | Make the band and desc agree. |
| left_wing_routs | from | "12:30" | "14:00" | Desc and CA-10 say the left wing collapses from 14:00; Wikipedia gives no time (verify with Duffy/Goetz). |
| guard_cav_routed | from | "10:30" | "12:10" | Rapp's charge is ordered at 12:10 and the Guard cavalry charge at 11:50; a rout cannot precede them. |
| guard_cav_routed | desc | "routed by Rapp 10:30-13:45" | "routed by Rapp 12:10-13:45" | Align with the revised band. |
| guard_counter | from | "10:15" | "11:20" | Script orders the Guard infantry counter-attack at 11:20. Keep `to` at 13:30 (covers the 11:30 vs 13:00 dispute). |
| guard_counter | desc | "10:15-13:30" | "11:20-13:30" | Align with the revised band. |
| telnitz_contact | from | "07:00" | "07:30" | Desc says 07:30-08:15; Wikipedia "about 8 a.m." is compatible with both. |
| loss_french | min | 6500 | 8000 | Desc range; Wikipedia French total 8,569-9,288 lies inside. |
| loss_french | max | 11000 | 10000 | As above. |
| loss_allies | min | 24000 | 25000 | Align with desc; Wikipedia 27,000-36,000 lies inside. Low priority. |
| loss_allies | max | 40000 | 38000 | As above. |
| austerlitz_al_captured | desc | "Sourced 11,000-12,000 ... The upper bound 0.27 (20,000) ... was not found in any source checked" | Add: "Wikipedia infobox gives Allied captured 12,000-20,000 (footnote not read)." | Wikipedia now supports the upper bound. Band unchanged. |
| ratio | min | 2.5 | 2.9 | Optional. Wikipedia totals imply 2.9-4.2. |
| telnitz_french / friant script | (review only) | Friant to Telnitz 10:15 | No change until verified | Wikipedia says Friant retook Sokolnitz. Check Duffy/Goetz. |
| OOB (Allied left wing) | (review only) | buxhoeveden 32,548 men | No change until verified | Wikipedia 85,000 text vs 75,518 sim; research notes give 43,000 for left wing. Check Duffy/Goetz before changing unit counts. |
| OOB (French) | (review only) | No Royal Guard of Italy unit | No change until verified | Listed by Wikipedia. Needs a source for strength and time of arrival. |

---

## 4. Source-reliability notes (quoted from Wikipedia where possible)

- Infobox: "Strength: French 65,000-75,000 ... Allied 73,000-89,000" (footnotes c and d not captured).
- Text: Napoleon had "some 72,000 men and 157 guns"; the Allies had "about 85,000 soldiers ... and 318 guns."
- Casualty blocks (side labels inferred, not printed): "Total: 8,569-9,288" (most likely French, since the dead 1,288-1,537 match the research figures) and "Total: 27,000-36,000" (most likely Allied: killed or wounded 15,000-16,000, captured 12,000-20,000). Russian sub-entries "~21,000 [14] or >=28,000 [15]" and Austrian ">=6,000 [h]" are given as alternatives, which the article presents as a disagreement among sources.
- Timing: "The battle began at about 8 a.m., with the first allied lines attacking the village of Telnitz." "At about 8:45 a.m., the mist was already clearing." Napoleon ordered the attack "About 15 minutes later"; the map caption reads "Situation at 0900."
- Przybyszewski: "Many soldiers, now incessantly engaged in battle from 7 a.m. to 4 p.m., had no cartridges left." This is an Allied participant report.
- Several passages carry "[citation needed]", including Napoleon's Pratzen quote and the Russian Guard counter-attack passage.
- No passage in the fetched text states that the French bulletins and Allied reports disagree. Disagreement is visible only in the casualty ranges and the alternative Russian and Austrian figures.
- Not read (truncated at about 100k of 220k characters): the Endgame section (Rapp's charge, left-wing collapse times, Guard counter-attack time), footnotes c-h, and any source-reliability discussion. Two fetches were used, which was the budget. The items in section 3 marked "verify" depend on these.

Preference applied: where Wikipedia and the research notes disagree, the scenario's sourced figures were tested against the Wikipedia infobox and modern estimates (Duffy, Chandler, Goetz) as cited in the research notes. Duffy and Goetz were not accessed in this session, so no edit relies on them.
