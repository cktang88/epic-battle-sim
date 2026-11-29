# Waterloo (18 June 1815): scenario cross-check

Scope: `scenarios/waterloo.json` checked against the English Wikipedia article "Battle of Waterloo". Three WebFetch calls were made on the article (the first returned the infobox, Prelude and Armies; the second and third returned the Battle and Analysis/notes sections in 100,000-character windows). The fetch tool summarises the page, so quotations below are the summariser's wording and must be checked against the live article before being cited in grading. The conduct doc (`docs/research/conduct/waterloo.md`), the grading doc (`docs/research/grading/waterloo.md`) and the CW-n sources named in the checkpoint descriptions were not opened.

Scenario covers the full field: Armee du Nord (`napoleon`), Wellington's army (`wellington`) and Blucher's Prussians (`blucher`) are all present in `oob`. The comparisons below are therefore whole-field, not partial.

## 1. Strength sums by side vs Wikipedia

Sums are men x count over all `units` in each army, computed from the JSON.

| Side (scenario id) | Scenario sum | Wikipedia figure | Gap |
|---|---|---|---|
| French, `napoleon` (fr) | 66,176 | Infobox 72,000-73,000; Armies section 74,500; Clodfelter 71,947; Bodart 72,000; Hofschroer 73,000 | -8% to -11% |
| Anglo-allied, `wellington` (al) | 54,904 | Infobox approx. 68,000; Armies section 74,326 | -19% to -26% |
| Prussian, `blucher` (al) | 35,118 | Infobox approx. 50,000 (126 guns) | -30% |
| Allied total | 90,022 | Infobox 118,000-120,000 across all three armies | -24% |

Breakdown by branch, where the categories are comparable:

- French cavalry: scenario about 13,650 (Ney's and Milhaud's and Kellermann's cavalry plus Guard cavalry) vs Armies section 15,830. About -14%.
- French infantry: scenario about 50,450 (derived as total minus cavalry and artillery) vs 54,014. About -7%.
- French artillery: scenario about 2,076 men across seven batteries and the Grand Battery (944) vs 8,775 in Wikipedia. Not like-for-like: Wikipedia's figure probably includes train and crews. The scenario's battery "men" values (48-64 foot, 54 horse) look like crew-only counts. Not treated as an error, but the artillery shortfall should not be read as a strength gap.
- Wellington cavalry: scenario 10,150 (Uxbridge's seven cavalry units) vs 13,400. About -24%.
- Wellington artillery: scenario 1,314 (19 batteries, 1 unit each) vs 5,596 (156 guns). Same definitional caveat as above.
- Brunswick: scenario 4,800 vs 6,124. About -22%.
- Wellington infantry: derived as about 43,440 vs 53,607. About -19%.
- Wikipedia's Armies section breaks the allied army into British 27,985, KGL 7,686, Dutch-Belgian and Nassau 21,035, Hanoverian 11,496 and Brunswick 6,124. The scenario does not separate nationalities, so these cannot be compared line by line.

Reading: the French field is close to the historical range (within about 10% of the lower bound). The allied field is well below every Wikipedia figure, and the Prussian contingent is about 30% short of the approximate 50,000. Any loss band written as a fraction of `wellington` or `blucher` strength is therefore inflated relative to history. The scenario's own grading note already says "the sim's army sizes differ from history". No OOB edit is recommended from this check alone; the gaps need a check against Hofschroer and Adkin, which were not consulted.

## 2. Checkpoints that disagree with Wikipedia or with their own desc

Grades are the scenario's own. "Band" means min/max or from/to as written in the JSON.

### 2a. Band disagrees with the checkpoint's own desc

- **loss_wellington** (`min` 0.18, `max` 0.32). Desc says "loses 20-32%". Band lower edge is 0.18, not 0.20. Also `wellington_casualties` (0.22-0.34) says it is "consistent with the scenario's loss_wellington check (0.18-0.32), which is widened to 0.34 here". The two checks disagree with each other and neither matches its own desc exactly.
- **loss_prussians** (absolute 4,500-9,500). Desc says "6,000-7,500". Wikipedia's 6,604-7,000 sits inside both, but the band is about 40% wider than the desc.
- **ratio** (`min` 1.0, `max` 2.2). Desc says "1.1-2.0 (history ~1.3-1.5)". Band is wider than desc at both ends.
- **fr_captured** (0.10-0.14). Desc says "10-14%" and the desc's own derivation is 8,000/66,176 = 0.121. Band is consistent with the desc, but Wikipedia's captured figures give a narrower and lower range (see 2c).

### 2b. Timings or positions that conflict with Wikipedia

- **derlon_repulsed** (routs, `from` 13:15, `to` 14:45, frac 0.4). Wikipedia: d'Erlon's attack "began a little after 13:00"; "at about 13:30 ... reached the sunken road". A rout window that opens at 13:15 starts before the columns reached the allied line. Suggest `from` 13:30.
- **derlon_mid_slope** (position at 13:50, pos [4500, 2500], tol 300). Wikipedia puts the columns at the sunken road by about 13:30. The sunken-road feature in the map runs at y about 2015-2040, so at 13:50 the columns should be at or near y about 2050, not 2500. The desc's own derivation ("start line at y about 3300 and the crest at y about 2000, halved") gives y = 2650, not 2500. The stated coordinate matches neither the derivation nor the Wikipedia timing. Suggest pos [4500, 2150].
- **guard_contact** (contact `from` 19:20). Wikipedia: the Middle Guard "mounted at around 19:30". Contact before the attack mounts is not possible. Suggest `from` 19:30.
- **hougoumont_attack** (contact 11:10-12:00). Wikipedia: Wellington's dispatch says "about ten o'clock"; "Other sources put it around 11:30"; Andrew Roberts "notes that no one is certain when the battle began"; Fitchett credits Lord Hill's stop-watch with "exactly ten minutes to twelve" (11:50). The 11:10 start is the only window that excludes the dispatch time. The window is defensible against the non-Wellington sources but relies on a source (the dispatch) that Wikipedia itself disputes. See 2e.
- **prussians_arrive** (bulow contact 16:15-17:15). Wikipedia: "Bülow's brigades attacked Lobau at 16:30". Consistent. However, Wikipedia also says "Napoleon first saw Prussian columns at about 13:15". The top-level scenario description says Blucher's Prussians arrive "from ~16:00". This is not a checkpoint conflict, but the description understates the early sighting.
- **ney_cav_contact** (15:45-16:45). Wikipedia: Ney's cavalry attacks "began a little before 16:00", first wave "about 4,800 sabres (Milhaud and Lefebvre-Desnoettes)". Consistent. The desc's "Guard light cavalry, cuirassiers" matches the two named units.
- **milhaud_front_squares** (16:00, pos [3800, 2300]). Consistent with "a little before 16:00". The position is west of La Haye Sainte (map building at about (3965, 2240)), which is plausible. Not contradicted, but not confirmed by any Wikipedia statement.
- **fr_breaks** (19:30-21:00) and **guard_repulsed** (19:40-20:40). Wikipedia: Coalition cavalry pursued "until about 23:00", and the commanders' meeting was "at around 21:00". The Middle Guard "was driven back and then broke in retreat" with no repulse time given. Consistent, but the 19:40-20:40 repulse window is not sourced by Wikipedia.
- **union_charge_valley** (position at 14:15 in the valley). Wikipedia: the Household and Union brigades charged after d'Erlon's attack, and "the cuirassiers and lancers then drove the Union Brigade back, and Ponsonby was captured and killed". Consistent with a valley charge. No coordinate evidence available.
- **picton_killed** (13:30-14:30). Wikipedia: Picton "killed shortly after ordering a counter-attack", no time given. Consistent.
- **lhs_holds_midday** (Allied at 17:15) and **lhs_falls** (French by 19:00; fall about 18:00-18:30). Wikipedia: La Haye Sainte was "captured at about the same time as Ney's combined-arms assault, which has no stated time", and "the King's German Legion's ammunition ran out". No time given for the fall. The 18:00-18:30 window is from one account (the ammunition explanation) and is not supported by a time in Wikipedia. Grade A is too high (see 2d).

### 2c. Losses that disagree with Wikipedia's figures

- **fr_casualties** (fraction 0.42-0.56 of 66,176). Wikipedia's headline 26,000-27,000 and subtotal 25,000 "killed or wounded" plus 8,000 captured give 32,000-35,000, which is 0.48-0.53. Barbero (2006, p. 312) gives "24,000 to 26,000 dead and wounded, including 6,000 to 7,000 captured". On Barbero's reading the total is 24,000-26,000 = 0.36-0.39 of 66,176, which falls below the band. Suggest min 0.36 so the band covers both readings.
- **fr_captured** (0.10-0.14). Wikipedia gives 8,000 captured in the infobox and subtotal and Barbero gives 6,000-7,000. That is 0.09-0.12 of 66,176. Suggest 0.09-0.13.
- **loss_french** (absolute 24,000-45,000). Consistent with every Wikipedia figure (24,000 infobox total up to 35,000 with captured).
- **loss_wellington** and **wellington_casualties**: see 2a. Wikipedia: "17,000 (3,500 killed, 10,200 wounded, 3,300 missing)". Against 54,904 this is 0.25 excluding missing and 0.31 including. Within both bands. Against the historical 68,000-74,326 it is 0.23-0.25.
- **wellington_killed** (0.05-0.08 of 54,904). 3,500 / 54,904 = 0.064. Consistent.
- **blucher_casualties** (0.13-0.22 of 35,118). Wikipedia: 6,604-7,000 total. Consistent (0.19-0.20 against the sim strength). Desc's historical-denominator figure (0.13-0.14 against 50,000) is also consistent.
- **ney_cav_cost** (Milhaud and Kellermann lose 30-95% by 18:00). Wikipedia: "Official recorded heavy cavalry losses were 1,205 troopers and 1,303 horses" against a paper strength of 2,651; "Barbero and others estimate about 2,000 actually present"; Guyot's Guard heavy cavalry "lost 47% of its strength"; and "Barbero argues that official cavalry rolls probably overstate the number of men present, so proportional losses were higher". The band is wide enough to contain these figures but is not directly sourced for Milhaud or Kellermann separately.
- **union_destroyed** (routs, frac 0.5, 14:00-15:30). Wikipedia official returns: initial strength 1,332, casualties 612 (264 killed, 310 wounded, 38 missing), i.e. 46%. The desc says "destroyed". Wikipedia's wording is "drove back", and "by 6 p.m. the Union Brigade could field only three squadrons". See 2e on the dispute.
- **ratio**: see 2a. Wikipedia-implied ratio: French 32,000-35,000 over Allied 24,000 (17,000 Wellington plus 7,000 Blucher, Mantle 2000) = 1.33-1.46. On the Barbero 24,000-26,000 reading the ratio is 1.0-1.1. The desc's "history ~1.3-1.5" is the first reading only.

### 2d. Grades that Wikipedia does not support

- **lhs_falls** (grade A). No time for the fall in Wikipedia. Suggest B.
- **guard_repulsed** (grade A). Wikipedia gives the Guard's attack timing (about 19:30) and that it "broke in retreat", but no repulse time and no fraction. Suggest B.
- **plancenoit_pruss** desc says "changed hands more than once". Wikipedia: "Plancenoit changed hands five times". Desc understates the source; grade B stays.

### 2e. Single-source reliance

- **wellington_ridge_centre** (grade A, pos [4000, 2000] at 15:00). Sources named are Wellington's dispatch and the conduct doc. The coordinate is the map road vertex, not a historical location. Wikipedia does not contest the ridge position in the text fetched, but the dispatch is a partisan source for everything else in the battle timing.
- **hougoumont_attack** (11:10-12:00). Relies on the dispatch for the ten o'clock reading being disputed; the window is a choice among disputed times. See 2b.
- **union_destroyed** and **union_charge_valley** (British sources). Wikipedia: "Chandler, Weller, Uffindell, and Corum argue that the British heavy cavalry was destroyed as a viable force after its first charge. Clark-Kennedy and Wood, citing British eyewitness accounts, argue that the heavy cavalry continued to contribute afterward." The Union strength is disputed: official 1,332; Mills "exceed[ed] 1,200"; Clark-Kennedy "about 900 men in line before the first charge". "Destroyed" is one side of a live dispute and should be graded B with the dispute noted.
- **squares_hold, squares_hold2, squares_hold_all** (grades A, A, B). Not contradicted by the fetched text. Wikipedia does not describe the squares. These rest on British accounts and the conduct doc, which were not checked.
- **Gap in leader checkpoints.** Wikipedia's commander list records Uxbridge "(wounded in action)", the Prince of Orange "(wounded in action)" and Ponsonby "captured and killed". The scenario has a leader-killed check only for Picton. Not an error, but a coverage gap.

## 3. Recommended edits

No file other than this report has been changed. Edits are for the scenario author to apply.

| Checkpoint id | Field | Old | New | Reason |
|---|---|---|---|---|
| loss_wellington | min | 0.18 | 0.22 | Desc says 20-32%; wellington_casualties uses 0.22. Wikipedia 13,700-17,000 of 54,904 = 0.25-0.31. |
| loss_wellington | max | 0.32 | 0.34 | Match wellington_casualties; total 17,000 / 54,904 = 0.31 with margin for the smaller sim strength. |
| loss_prussians | min | 4500 | 6000 | Desc says 6,000-7,500; Wikipedia 6,604-7,000. |
| loss_prussians | max | 9500 | 7500 | As above. |
| ratio | min | 1.0 | 1.1 | Desc says 1.1-2.0. Wikipedia-implied 1.0-1.5 depending on reading. |
| ratio | max | 2.2 | 2.0 | Desc says 2.0; Wikipedia gives no support above 1.5. |
| fr_casualties | min | 0.42 | 0.36 | Barbero's 24,000-26,000 total (captured included) = 0.36-0.39 of 66,176. |
| fr_captured | min | 0.10 | 0.09 | Wikipedia 8,000 and Barbero 6,000-7,000 = 0.09-0.12. |
| fr_captured | max | 0.14 | 0.13 | As above. |
| derlon_repulsed | from | 13:15 | 13:30 | Columns reached the allied line about 13:30 (Wikipedia). |
| derlon_mid_slope | pos | [4500, 2500] | [4500, 2150] | Columns at the sunken road (y about 2015-2040) by 13:30; desc's own arithmetic gives 2650, not 2500. |
| guard_contact | from | 19:20 | 19:30 | Middle Guard "mounted at around 19:30" (Wikipedia). |
| hougoumont_attack | from | 11:10 | 10:00 | Wellington's dispatch "about ten o'clock"; other sources 11:30 and 11:50; Wikipedia: "no one is certain". Widen rather than move, and note the dispute in desc. Grade stays B. |
| lhs_falls | grade | A | B | No time in Wikipedia; 18:00-18:30 rests on one account. |
| guard_repulsed | grade | A | B | No repulse time or fraction in Wikipedia. |
| union_destroyed | desc | "is destroyed by the counter-charge..." | "is driven back by the counter-charge...; official returns 612 of 1,332 lost (46%)" | Wikipedia: "drove back"; "destroyed" is disputed (Chandler et al. vs Clark-Kennedy and Wood). Keep frac 0.5 or set to 0.45. |
| plancenoit_pruss | desc | "changed hands more than once" | "changed hands five times" | Matches Wikipedia. |
| (top-level) | description | "Blucher's Prussians arriving from the east from ~16:00" | "Prussian columns first seen ~13:15; engaged at Lobau from ~16:30" | Wikipedia's sightings and attack times. |
| fr_casualties / ratio | desc | (none) | add note that Barbero's 24,000-26,000 includes captured | Makes the reading behind the band explicit. |

Not recommended as edits: the OOB counts (section 1). Changing them needs a check against Hofschroer and Adkin, which were not consulted. Adding leader-wounded checkpoints (Uxbridge, Prince of Orange, Ponsonby) is optional and needs schema support.

## 4. Source-reliability notes (from Wikipedia, as summarised by the fetch tool)

- Strength: infobox "72,000-73,000" French and "approx. 68,000" Anglo-allied; Armies section "74,500" and "74,326". Notes cite Clodfelter (2017, p. 170) 71,947, Bodart (1908, p. 487) 72,000, Hofschroer (1999, pp. 68-69) 73,000.
- Losses: Barbero (2006, p. 312): "French losses ... 24,000 to 26,000 dead and wounded, including 6,000 to 7,000 captured". Wikipedia's own Armies/infobox figures give 26,000-27,000 headline and "Total: 24,000" in the infobox, which the article says does not match its subtotals.
- Allied losses: "17,000 (3,500 killed, 10,200 wounded, 3,300 missing)". Prussian: "6,604-7,000". Mantle (2000) for Blucher's approximately 7,000 in the main text.
- Casualty sourcing: the article does not state the reliability of its casualty figures in the text fetched. Footnotes that might (for example note 5) were not in the fetched window.
- Siborne: "was in possession of a number of eyewitness accounts from generals, such as Uxbridge. His work is controversial, especially regarding the Dutch-Belgian troops." Knoop's rebuttal relied on "the official Dutch after-battle reports".
- Uxbridge's claim that Dutch carabiniers refused to follow him is "unsupported by Dutch or Belgian sources".
- Mercer (1891, p. 218) on the Brunswickers: "perfect children". A memoir, cited as colour.
- Timing: Wellington's dispatch "about ten o'clock"; Fitchett (2006) credits Lord Hill's stop-watch with "exactly ten minutes to twelve". Roberts: "no one is certain when the battle began". Accounts "disagree on the start time of the Hougoumont attack and on the number of Guard battalions in the final attack".
- Cavalry: Barbero argues official rolls "probably overstate the number of men present". Chandler, Weller, Uffindell and Corum argue the British heavy cavalry was "destroyed as a viable force after its first charge"; Clark-Kennedy and Wood argue it "continued to contribute afterward".
- Union Brigade strength: official 1,332 (Smith 1998, p. 544); Mills "exceed[ed] 1,200" (Glover 2007, p. 59); Clark-Kennedy "about 900" without explanation.
- Napoleonic quotation: "La Garde meurt, elle ne se rend pas!" is described as apocryphal.
- Adkin (2001, p. 392) is cited for the attacking Middle Guard battalions. Barbero (2005) is cited for Ney's role. Hofschroer appears only in citations. Chandler appears in the cavalry dispute and the Armies discussion. The fetched text does not characterise the reliability of Hofschroer or Adkin beyond the citations.
- The article does not describe the memoirs in detail in the text fetched.

Partisan-source reliance summary: the Hougoumont timing, the Union Brigade charge, the squares and the ridge position each rest on British or Wellington-side accounts in the scenario. These are the checkpoints to re-grade first.
