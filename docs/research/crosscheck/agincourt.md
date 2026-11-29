# Cross-check: scenarios/agincourt.json vs Wikipedia "Battle of Agincourt"

Scope: strengths, casualty bands, loss ratio, leader fates and timings in `/home/user/epic-battle-sim/scenarios/agincourt.json`. One Wikipedia fetch (chars 0-100000 of 152786; the reference list was not read). Only the fetch summary was available, so quotations below are the summariser's rendering, not verified verbatim. No other file was edited.

## 1. Strength sums (count x men)

| Side | Scenario sum | Wikipedia / modern range | Assessment |
|---|---|---|---|
| English | 5,998 (archers 4,998 = 83%; men-at-arms 1,000) | Infobox 6,000-8,100; Barker, Sumption, Rogers ~6,000 (~5,000 archers, 900-1,000 MaA); Curry ~9,000 | Agrees with the low end. Scenario rests on the Barker/Sumption/Rogers view and does not use Curry's 9,000. |
| French | 13,200 (vanguard 4,800; main 3,200; rear 1,600; mounted wings 1,200; crossbows 2,400) | Infobox 14,000-15,000 (up to 24,000-25,000 with gros valets); Curry ~12,000; Sumption ~14,000 | Sits between Curry and Sumption, below the infobox range. Defensible; the description's "about 13,000" is consistent. |

Single-source note: the French total and the mounted-wing counts derive from the St Denis monk and the Gesta (Wikipedia says Curry and Mortimer question the Gesta's proportions). The 75-man mounted "men" value and the 300-man crossbow value are not in Wikipedia and are unverified.

## 2. Checkpoints that disagree with Wikipedia or their own desc

| id | Issue | Evidence | Severity |
|---|---|---|---|
| fr_losses | Desc and band disagree. Desc says "25-45%+ of ~13,000"; band is 0.25-0.6 (3,300-7,920 of 13,200). Desc's own "4,000-6,500" equals 30-49% of 13,200. | Arithmetic above. Wikipedia: ~6,000 killed (Curry 2006, Sumption 2015). The checkpoint has no `count` field, so it is unclear whether it means killed or all casualties. | Medium |
| ratio | Desc says "historical >10"; the scenario band min is 6.0. Wikipedia's figures give exactly 10:1 (6,000 French vs 600 English, Monstrelet) and ~54:1 against the 112 identified English dead. | Wikipedia infobox and Barker 2015. "> 10" is only true against the 112 identified figure. | Low |
| fr_captured_total | Desc attributes "chronicle claims of 1,500-1,600" (Monstrelet, Le Fevre, Wavrin) to French prisoners. Wikipedia attributes 600 English dead to Monstrelet and 1,600 English fatalities to Wavrin. Wikipedia gives no French-prisoner figure of 1,500-1,600 for these sources. | Wikipedia section 4. The 700-2,200 band (Barker 2015) itself matches Wikipedia. | Medium (misattribution) |
| fr_killed_total | Desc calls Berry's "10,000 men-at-arms" a partisan casualty figure. Wikipedia cites Berry as an eyewitness supporting a strength of ~10,000 men-at-arms, not a death count. | Wikipedia section 2 and 6. Exclusion is still correct, but the stated reason is inaccurate. | Low |
| pos_eng_centre_bowshot | Desc cites "Wikipedia via conduct §2.1, §6.3" and "Sumption p.454 via WP" for x=1000. The fetched article gives no positions. | Wikipedia does not locate Henry's battle. Position is derived from the scenario's own frontage, not from Wikipedia. | Medium (source attribution) |
| pos_eng_archers_w_flank / pos_eng_archers_e_flank | Desc cites Wikipedia for forward flank archers and woods. The article does not describe archer placement; "Mortimer pp.436-439 via WP" is not verifiable here. | Wikipedia section 3 is about the English line in general terms only. | Low |
| pos_van_a_contact / pos_van_b_contact | Clock time 11:10 is an admitted assumption (grade C). Script walk of ~260 m from 10:36 to 11:10 implies ~0.13 m/s, far below walk pace; the "long advance through mud" needs the time or pace to be reconciled. | Scenario script 10:36 walk order; Wikipedia gives no clock times. | Low (internal consistency) |
| cav_fails, cav_fails_e (10:35-11:10) | Window timing is unsourced. Wikipedia gives no clock time for the cavalry attack; it says the flank attack failed after the English opened fire, and that the stakes and woods blocked it. Outcome agrees. | Wikipedia section 5. | Low |
| van_contact (10:50-11:50), archers_melee (11:10-13:00), fr_breaks (11:30-14:30) | Windows are unsourced. Wikipedia says no fighting for three hours after sunrise (sunrise 07:10 gives 10:10, consistent with a 10:30 start) and that the melee lasted about three hours. fr_breaks is consistent with ~3 h from ~11:00. | Wikipedia sections 1 and 5. | None |
| cav_no_line, en_win, henry_lives, dalbret_killed, van_routs, archers_melee, en_losses | Agree with Wikipedia. Henry's helm was struck by an axe blow that removed part of the crown; d'Albret died in the mud (Barker says he drowned in his helmet); English dead were up to 600 (112 identified). | Wikipedia sections 1, 4, 5. | None |
| york_killed (grade C) | Wikipedia names the Duke of York among the English dead, with no detail. Agrees; the grade C could arguably be B. | Wikipedia section 4. | None |

## 3. Recommended edits

| checkpoint id | field | old | new | reason |
|---|---|---|---|---|
| fr_losses | desc | "French dead 4,000-6,500+ (25-45%+ of ~13,000)" | "French dead 4,000-6,500 (30-49% of 13,200)" | Matches the arithmetic against the scenario's own sum. |
| fr_losses | min / max / count | 0.25 / 0.6 / (none) | If killed only: 0.3 / 0.5 / "killed". If all casualties: 0.5 / 0.62 / (none) | Band should match what it measures. Wikipedia: 6,000 killed; killed + captured 6,700-8,200. |
| ratio | desc | "French:English loss ratio high (historical >10)" | "French:English loss ratio about 10:1 (6,000:600, Monstrelet); ~50:1 vs 112 identified" | Wikipedia gives exactly 10 on the 600 figure. |
| fr_captured_total | desc | "Chronicle claims of 1,500-1,600 (Monstrelet, Le Fevre, Wavrin; via search summary) fall inside the band." | Delete that sentence, or replace with a verified source for a French-prisoner figure of 1,500-1,600. | Wikipedia attributes 600 and 1,600 to Monstrelet and Wavrin as English dead. |
| fr_killed_total | desc | "Berry 10,000 men-at-arms are partisan and not used." | "Berry's ~10,000 men-at-arms is a strength figure, not a death count; not used for losses." | Wikipedia uses Berry as a strength source. |
| pos_eng_centre_bowshot | desc | "Wikipedia via conduct §2.1, §6.3" | Remove the Wikipedia attribution, or cite the conduct doc only. Mark as "not verified against Wikipedia". | Article gives no position data. |
| pos_eng_archers_w_flank, pos_eng_archers_e_flank | desc | "Wikipedia via conduct §2.1, §3.1" | Same as above. | Article gives no archer placement. |
| pos_van_a_contact, pos_van_b_contact | desc or time | 11:10 "assumption" | Keep grade C; add a note that the 260 m walk implies ~0.13 m/s, so the 11:10 time or pace needs reconciling. | Internal consistency. |
| cav_fails, cav_fails_e | desc | "...repulsed (stakes, arrows, mud)" | Keep; note timing unsourced in Wikipedia. | Outcome agrees; time does not. |
| york_killed | grade | C | Optionally B | Wikipedia names York among the dead. |

## 4. Source-reliability notes (from the Wikipedia fetch)

- Gesta Henrici Quinti: an anonymous English chaplain in the baggage train; Curry and Mortimer question it as possible royal propaganda and find its English proportions differ from the pre-Harfleur army. The scenario's English composition relies on it.
- Walsingham: attributes 3,069 knights and squires killed to the heralds. Wikipedia also cites about 4,000 dead in that group. Partisan; not used, as the scenario does.
- Berry herald: eyewitness whose account supports about 10,000 French men-at-arms (strength, not deaths).
- Monstrelet: 600 English dead. Wavrin: 1,600 English fatalities "men of all ranks". Neither is a French-prisoner figure.
- Barker 2015: 700-2,200 French captured; at least 112 English dead identified. Also criticises Curry's use of administrative records.
- Curry: 12,000 French and 9,000 English (2005); her method is criticised by Barker, Sumption and Rogers and partly endorsed by Mortimer. Her 6,000 French killed figure is cited by Wikipedia alongside Sumption.
- Sumption: French ~14,000 from the monk of St Denis.
- Rogers: counts gros valets, giving French ~24,000.
- Wikipedia itself gives no clock times for the French advance, cavalry attack or melee beyond "three hours" phrasing, so most timing checkpoints are unverifiable against it.
