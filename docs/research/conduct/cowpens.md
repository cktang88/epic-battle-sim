# Cowpens, 17 January 1781: conduct research for the simulator

Compiled 2026-11-29. Purpose: a reference a scenario author can check `scenarios/cowpens.json` against.

**Read this first: what was and was not verified.**
- Babits, *A Devil of a Whipping* (UNC Press, 1998) could not be read. Its pages were not reachable through search or fetch. Every Babits-attributed claim below comes from a secondary summary (NPS, Wikipedia, Journal of the American Revolution), not the book.
- So the minute-by-minute timeline the brief asks for does not exist in this file. The only clock times I could source are: Tarleton roused at 02:00 (or marched at 03:00), attack "about sunrise"/"around dawn", Virginia militia withdraw at about 07:45, battle over at about 08:00 ("less than an hour"). Everything else is ordered, not timed.
- Morgan's letter (19 Jan 1781) was read only as a summary and quoted fragments. Tarleton's memoir (1787) was not read; the Canadiana scan (oocihm.41900) is searchable but I did not access its Cowpens pages.
- Where a number is my estimate rather than a source's, it is marked **[est]**. Where it is memory, **[memory]**.

Unit conversions: 1 yd = 0.9144 m. 150 yd = 137 m; 100 yd = 91 m; 80 yd = 73 m; 60 yd = 55 m; 30 yd = 27 m; 50 paces ≈ 38 m [est, 30 in pace]; 500 yd field ≈ 457 m; 6 mi = 9.7 km; 16 mi = 26 km.

---

## 1. Sources and reliability

| Source | Access | Used for | Reliability |
|---|---|---|---|
| Babits, *A Devil of a Whipping* | Not read. Publisher: https://uncpress.org/9780807849262/a-devil-of-a-whipping/ | Intended key source | Highest. Not verified directly. |
| NPS, "Battle of Cowpens" | Fetched: https://www.nps.gov/articles/000/battle-of-cowpens.htm | Setting, dispositions, quotes | High for sequence; draws on Babits |
| NPS, Unit 6 education page | Fetched: https://www.nps.gov/cowp/learn/education/unit6thebattleofcowpens.htm | Quotes from Thomas Young (age 17 that day), Morgan's targeting order | Medium: mixes eyewitness memoir with later estimates |
| Journal of the American Revolution, "Morgan's Victory at the Cowpens: Brilliant Tactics or Fortunate Volley?" (2025) | Fetched: https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/ | Brandon, Anderson, Chesney, Tarleton, Morgan on militia, Howard's withdrawal, cavalry | High for the debate; cites primary sources but is an essay |
| Wikipedia, Battle of Cowpens | Fetched: https://en.wikipedia.org/wiki/Battle_of_Cowpens | OOB, times 07:45 / 08:00, casualties, prisoners | Medium. Its summary cites Babits but the times are not footnoted in what I read |
| Morgan to Greene, 19 Jan 1781 | Battlefields.org summary page fetched: https://www.battlefields.org/learn/primary-sources/obtain-compleat-victory-daniel-morgans-letter-after-battle-cowpens. Full text (teachingamericanhistory.org) failed (HTTP 526) | Morgan's own numbers and wording | Primary, self-serving. Check against the Greene Papers before calibrating |
| Tarleton, *History of the Campaigns of 1780 and 1781* (1787) | Not read (catalogue entries only) | Would give intent and casualties | Primary, self-serving |
| SC Encyclopedia, "Cowpens, Battle of" (Babits-written) | Page fetched but body truncated: https://www.scencyclopedia.org/sce/entries/cowpens-battle-of/ . Search snippet only | "at least five battalion volleys" claim (see §8) | Medium. Only the snippet was read |
| Battlefields.org Cowpens article | 403 Forbidden | n/a | n/a |
| Gutenberg, Fleming, *Downright Fighting* | 503 (retry later) | Popular narrative with times | Not read |

Reliability ranking for calibration: Babits (unread) > NPS > JAR essay > Morgan's letter (checked against Greene Papers) > Wikipedia > Tarleton. Tarleton is most useful for intent and for what the cavalry did, not for numbers.

---

## 2. Strengths and order of battle

### 2.1 American (Brig. Gen. Daniel Morgan), total 1,887-1,912 (Babits); Morgan's letter says "800 ... two thirds of which were Militia"

Figures from the JAR article (which cites Babits). These sum to about 1,870 before the uncounted Connelly company, consistent with Babits.

| Command | Leader | Men | Notes |
|---|---|---|---|
| Continental infantry battalion (Del., Va., 3 Md. companies, 60 each) | Lt. Col. John Eager Howard | 300 | Veteran. Bayonet-capable. Wallace's Virginia company is on the right |
| Virginia state militia company | Capt. John Lawson | 75 | |
| SC state troops | Capt. Joseph Pickens | 60 | |
| NC state troops | Capt. Henry Connelly | not given | |
| Virginia militia battalion | Maj. Frank Triplett | 160 | Some sources say 160-170 |
| Three Virginia militia companies | Maj. David Campbell | 50 | |
| NC militia battalion | Col. Joseph McDowell | 260-285 | Riflemen. Rifle detachment on skirmish line per NPS and JAR |
| SC militia brigade | Col. Andrew Pickens | ~730 | Brandon said "some 500" per JAR; Tarleton estimated ~1,000 militia in total |
| Three Georgia militia companies | Maj. Cunningham | 55 | Riflemen |
| 1st and 3rd Continental Light Dragoons | Lt. Col. William Washington | 82 | |
| NC/Va state dragoons | | 30 | |
| SC state dragoons | Maj. James McCall | 25 | |
| Militia dragoons | Maj. Benjamin Jolly | 45 | |

Morgan's order of formation (NPS, JAR): front, a skirmish screen of "small Parties of Riflemen" [Morgan's word]; second line Pickens's militia; third line Howard's Continentals on the rise. Dragoons held behind the Continental line.

Scenario reconciliation (see §12): the scenario's American total is 1,648 (rifles 150, militia 880, Howard 491, dragoons 127), about 240 short of Babits.

### 2.2 British (Lt. Col. Banastre Tarleton), 1,150-1,158 (Babits); Morgan says "no less than 1,150" and that British officers admitted 1,037 engaged

Babits breakdown as summarised by the JAR article and Wikipedia:

| Unit | Commander | Men |
|---|---|---|
| British Legion dragoons | Tarleton | 250 |
| British Legion light infantry | | 200 |
| 17th Light Dragoons, one troop | Capt. David Ogilvie | 50 |
| Royal Artillery, two 3-pdr guns | | 24 |
| 7th Foot | | 177 |
| 16th Foot light company | | 42 |
| 71st Highlanders (Fraser's), 3 coys + regt | Maj. Archibald (Arthur) McArthur | 334 |
| Prince of Wales American Regt light coy | | 31 |
| Loyalist guides | | 50 |

Total 1,158 by these figures. Babits's category split: 300 cavalry, 553 British regulars, 231 Loyalist regulars, 24 artillery, 50 irregulars. The Tarleton-era "Legion" was a mix of Loyalists and regulars, so the 481 Loyalist figure is a Babits total, not a separate unit.

Scenario reconciliation (§12): the scenario's British total is 1,098 men. The 71st is 249 (Babits 334).

### 2.3 Quality and experience

- Howard's Continentals: veteran, drilled, bayonet-trained. Scenario `experience 0.7`.
- Virginia militia on the flank: ex-Continental or militia depending on source (see §10.2).
- Pickens's militia: low to moderate, but several had fought at Kings Mountain (Oct 1780) [NPS / Wikipedia; memory-consistent].
- Riflemen: frontier marksmen. JAR's Brandon describes them as the "small parties of riflemen" (Morgan's term).
- British: 71st and 7th are regular. Legion is mixed and aggressive. Tarleton's cavalry included men from Blackstock's (JAR: about 155 survivors among ~254 Legion cavalry).
- The 17th LD troop and the Legion cavalry are the two units whose conduct matters most: the 17th was driven off by Washington, and the Legion cavalry refused a charge (see §5).

---

## 3. Ground and dispositions

### 3.1 Field

- Open, park-like meadow about 500 yd (~457 m) long and roughly as wide, scattered trees, no undergrowth, grazed (NPS). Trees are partial cover; there are no fieldworks.
- American right: a ravine (Babits, via earlier research). Left: a creek (Babits summary). Neither is confirmed by an independent source in this pass.
- A low rise carries the Continental line. Height not given in any source read. Battlefields/NPS call it "a low hill"; scenario uses two ridges (see §12).
- Broad River flooded, ~6 mi (9.7 km) behind Morgan's camp (NPS). Pacolet also flooded (NPS). Morgan's army crossed it and camped on the Cowpens (Hannah's Cowpens) on 16 Jan.
- Morgan's "swale": the JAR and earlier research say Morgan's camp sat in a swale between two small hills. Not independently confirmed.

### 3.2 Spacing (the important part for the simulator)

| Pair | Source | Distance |
|---|---|---|
| Sharpshooter screen to militia | NPS (unit 6): skirmishers withdraw "to Pickens' militia line 100 yards behind them" | 100 yd = 91 m |
| Same | Earlier research (NPS first pass) | 150 yd = 137 m. **Conflicts with the 100 yd above** |
| Militia to Continentals | NPS (both passes): ~150 yd | 137 m |
| Morgan's own description | Letter: the British "drew up in single Line of Battle 400 yds in Front of our advanced Corps" | 366 m (British front to Americans' advanced corps) |
| British halt vs militia | Brandon (JAR): British came within 80 yd before the militia saw them; militia drove them back "a hundred yards" | Militia first saw British at ~73 m |
| Militia withdrawal | Morgan: retired "about 50 Paces" (JAR) | ~38 m |
| Howard's about-face | Howard: retire "about 100 yards" to Washington's horse (JAR) | ~91 m |
| Howard's close volley | JAR: "within 30 yards" | 27 m |

### 3.3 Formations

- **British:** Tarleton deployed in a single line across the meadow, artillery in the centre, 50-man dragoon troops on each flank, 71st in reserve (NPS; Wikipedia). The JAR and NPS say the British advanced at a trot with drums and fifes, shouting (NPS). Scenario uses British "2 ranks, 18 in intervals" from the brief; **no source read confirms the 2-rank, 18-inch figure**. Treat as [unverified].
- **Continental:** Howard's battalion in two ranks, on the rise, with the Virginia militia on the flanks (JAR). Morgan's first-person account says the line was "formed"; exact rank count not given.

---

## 4. Fire conduct and timeline (ordered; minutes only where sourced)

### 4.1 Pre-dawn

- **~02:00:** Tarleton rouses his men (Babits via NPS; Battlefields/Young/NPS "marched from two in the morning"). **Discrepancy:** Wikipedia summary and an earlier research pass give 03:00 for the march resuming. Both are attested.
- Tarleton's men marched about 80 miles on muddy roads, crossed four swollen rivers (JAR), rested ~22:00-02:00 (JAR, citing Mackenzie, who blamed Tarleton for insufficient rest).
- Morgan's army camped on the Cowpens. Morgan "hardly slept a wink", walked the camp encouraging the militia (NPS; Young). Pickens joined the camp after nightfall on 16 Jan.

### 4.2 Dawn approach and skirmish screen

- **"About sunrise"** (Anderson, JAR; Young, NPS): Tarleton's vanguard came on. Tarleton arrived "around dawn" (JAR, Anderson).
- Anderson: the attack began "with two cannon shots and three huzzas" (JAR).
- Skirmishers, "some 60 or 70 in number" per Brandon, stationed 60-80 yd in front of the militia (JAR). JAR's own estimate: 35 or fewer.
- Skirmishers fired once, probably from behind trees, then withdrew (JAR). The JAR article does not say they targeted officers.
- Dragoons attacked the skirmish line and lost about 15 men shot (NPS/JAR; earlier research). The "15" figure is traditional; the JAR says Babits thinks it wrong.
- Tarleton ordered an immediate infantry advance without pausing to study the American position (NPS; scenario note "without waiting for the 71st").

**Officer targeting.** The NPS (unit 6) says Morgan told the riflemen to "aim for the epaulets", meaning officers and sergeants. The JAR does not confirm the epaulet order and says the skirmishers' fire is not described as targeting officers. The Wikipedia summary says the militia were "to aim at the officers". **Disagreement, not resolved.** Use a 2-level model: riflemen prefer officers when given the choice; the evidence that they actually hit many officers is the British officer count (§7), which is high.

**Range of the skirmish fire.** No source gives it. Riflemen could engage at 100+ yd (91 m); the brief's "100+ yd" is plausible but unsourced. Use [est] 90-110 m for aimed fire, not 140 m as in the scenario (§12).

### 4.3 Militia volleys

- **Morgan's order:** fire two volleys at killing range, then retire behind the Continentals (NPS; Wikipedia; Morgan's letter: "a heavy, galling fire" then retire to the regiments that were to support them).
- **Who fired how:** Brandon: orders were "only one third to fire at a time", but many men broke ranks and fired individually (JAR). Volleys in the sense of battalion volleys are attested by Wikipedia and the SC Encyclopedia snippet, but the JAR says "no militia volley count" is given.
- **Range:** Brandon: the British came within 80 yd before the militia saw them; militia then fired and drove them back "a hundred yards" (JAR). Morgan: they retired "about 50 paces" (JAR). The SC Encyclopedia snippet says that when the British closed to within 30 yd, the militia fired "at least five battalion volleys". Wikipedia attributes a close volley "no more than 30 yards with massive effect" to the Virginians (on the right, near Howard).
- **Disagreement on volley count:** "two volleys" (NPS, Morgan's orders, Wikipedia) vs "at least five battalion volleys" (SC Encyclopedia snippet, Babits). **Unresolved. This is the most important open question for the militia model.** The SC Encyclopedia line is from a search snippet; I could not read the paragraph.
- **How many fell:** No source attributes British casualties to the militia volleys specifically. The British losses at 30 yd in the closing exchange are traditionally credited to the Virginians and to Howard.

**Recommended model:** militia fire volleys at 55-60 m until the enemy is 30 yd (27 m) or two volleys, whichever later; then retire through Howard's intervals in good order (not rout). Volley count 2 per NPS, with a note that Babits may give 5 for the closing exchange.

### 4.4 British advance and fire

- The British line advanced at a trot with drums, fifes and shouts (NPS, Young). Young recalls the advance "at a sort of trot with a loud halloo" about sunrise.
- Brandon: a "solid flame of fire" from one end of the British line to the other (JAR).
- Morgan: the British "received a well-directed and incessant Fire" before gaining the flanks (JAR). His letter: a "heavy, galling fire" from the militia.
- The 71st was held in reserve and sent against the American right when the advance faltered (NPS, Wikipedia). Chesney (JAR): cavalry "supported by a detachment of the 71st Regiment under Major McArthur broke the Riflemen without difficulty". Chesney is a partisan source.

### 4.5 Washington's charge and the 17th LD

- Dragoons pursued the militia. Washington's cavalry struck them "seemingly, out of nowhere" (NPS). Babits: 18 British dragoons lost in this clash (NPS / earlier research).
- JAR: Tarleton's right-flank cavalry charged, was "drove back" by the reserve fire and by Washington's charge. Tarleton then sent the reserve cavalry to threaten the American right.
- **Timing:** No minute given in the sources read. Wikipedia-style sequence puts it between the militia volleys and the Howard episode. Scenario has Washington at 07:10-07:20 [scenario; not sourced].

### 4.6 The Howard line and the "face about"

- Tarleton's 71st moved to flank Howard's right. Howard ordered the Virginia company on the right to turn and face the Scots (Wikipedia). JAR: Howard ordered "Capt. Andrew Wallace's company on the right to change front to meet the flanking British". Some disorder followed, and the company "rather fell back than faced" (JAR).
- The rest of the line, expecting a retreat, faced about and withdrew "in perfect order" (JAR). Howard called it "accidental" but "very fortunate" (JAR).
- Morgan rode up and asked whether Howard was beaten. Howard pointed to the unbroken ranks (NPS). Morgan's order: turn and fire in unison (NPS, Wikipedia).
- **Distance of the withdrawal:** Morgan had Howard retire "about 100 yards" to Washington's horse (JAR). Morgan's letter says "about 50 paces" (JAR says this was the militia figure). The two figures are for different units.
- **The volley and charge:** At ~30 yd (27 m), with two field pieces in front, Howard's men gave an "unexpected and deadly fire" (JAR). Morgan: "formed, advanced on the Enemy & gave them a fortunate Volley which threw them into Disorder" (letter, quoted in JAR). Howard then ordered a bayonet charge, "they never recovered" (JAR, Howard).
- Tarleton's account: "unexpected fire" from Americans who "came about as they were retreating", which halted and confused his men (JAR).
- **Timing:** Wikipedia summary gives about 07:45 for the Virginia militia withdrawal. Counter-volley and charge immediately follow. **This is the only sourced clock time for the turning point.**

### 4.7 Double envelopment and the 71st

- Washington's cavalry and Pickens's militia struck the British flanks and rear (NPS; Wikipedia). Pickens's militia "rallied" and returned on the British left (NPS; scenario note "rallied militia return ... 71st").
- Morgan rallying the militia: "form, form, my brave fellows! Old Morgan was never beaten!" (NPS). The "Old Morgan" line is attributed in the NPS page only; not checked elsewhere.
- The Legion cavalry: Tarleton ordered them to charge; they refused (JAR; Tarleton). Tarleton says 200+ dragoons "forsook their leader"; 14 officers and 40 horsemen stayed (JAR, citing Tarleton). Chesney: former Camden prisoners who refused to fight their own regiment (JAR; **unverified**).

### 4.8 End

- The British line broke. The surrender was en masse (Wikipedia). "Within an hour the battle was over" (Young, NPS). Wikipedia: about 08:00.
- Washington's duel with Tarleton: hand-to-hand; Washington saved by a 14-year-old bugler's pistol shot (Young, NPS; JAR: "accounts vary whether it occurred"). **Disputed; treat as anecdote.**
- Tarleton escaped with about 50 men down the Green River road (NPS unit 6); with 40 horsemen and 14 officers per Tarleton (JAR). Washington pursued ~16 mi (26 km) and gave up near Thicketty Creek (Wikipedia).

---

## 5. Timeline summary (with confidence)

| Clock (approx.) | Event | Source | Confidence |
|---|---|---|---|
| 16 Jan, afternoon | Morgan crosses Broad River, camps at Hannah's Cowpens | NPS, Wikipedia | High |
| 16 Jan night | Pickens joins; Morgan walks the camp | NPS | Medium |
| ~02:00 | Tarleton rouses men | NPS / Babits | High |
| 02:00-03:00 | British march resumes | NPS / Wikipedia | Medium (2 vs 3 am disagree) |
| ~sunrise (~07:15-07:20 [memory]) | British vanguard, skirmishers engaged | NPS, JAR | Medium |
| **[ordered, untimed]** | Skirmishers fire once and withdraw 91-137 m | JAR, NPS | Medium |
| **[ordered, untimed]** | Militia fire (2 volleys per NPS; "5" per SC Enc. snippet) and retire 50 paces | NPS, JAR | Low on count |
| **[ordered]** | Dragoons pursue, Washington charges, 18 British dragoons lost | NPS / Babits | Medium |
| **[ordered]** | 71st flanks American right | NPS, Wikipedia | Medium |
| ~07:45 | Virginia company on Howard's right misreads order, withdraws; line faces about | Wikipedia summary | Medium |
| **[ordered]** | Morgan's volley at ~27 m, Howard's bayonet charge | JAR, Wikipedia | Medium |
| **[ordered]** | Washington and Pickens envelop; Legion cavalry refuses | JAR, NPS | Medium |
| ~08:00 | British surrender | Wikipedia | Medium |
| ~08:00+ | Washington pursues Tarleton ~16 mi | Wikipedia | High for the pursuit |

Tolerance: ±10 min on absolute clocks. Durations: total battle "less than an hour" (NPS, Young); the scenario's 1.5 h duration is too long (see §12).

---

## 6. Troop condition, weather, light

- **British:** forced march from ~02:00-03:00 with about 4-5 h of disturbed rest. "Little rest or food" (NPS unit 6 / Young). Tarleton blamed by Mackenzie for not allowing enough rest (JAR). The JAR also says Tarleton's men had "marched about 80 miles on muddy roads". **Fatigue is well attested.** Strength of the effect on fire and cohesion is not.
- **Americans:** rested overnight in camp. Morgan's army was also short of food (NPS unit 6 / Young). Militia were "in good spirits and very willing to fight" (NPS). The brief's "fed, campfires" is partly supported; "fed" is not.
- **Weather:** Dawn "clear and bitterly cold" (NPS). Young: men "slapping their hands together to keep warm". Rivers flooded (NPS). Temperature not given. Scenario uses 2 °C [est: plausibly -2 to 2 °C at dawn].
- **Light:** Sunrise at Cowpens on 17 Jan 1781 ~07:15-07:20 [memory; not verified]. The attack was "about sunrise" (Anderson, Young). Scenario sets sunrise 07:15 (plausible; ±5 min).
- **Ground:** Morgan's accounts say the fire was "well-directed"; the ground was not described as muddy at the field, only on the march.

---

## 7. Casualties

### 7.1 American

| Source | Killed | Wounded | Captured/missing | Total | Notes |
|---|---|---|---|---|---|
| Babits / Wikipedia infobox | 25 | 124 | - | 149 | Babits names 128 individuals (pp. 150-152, per earlier pass) |
| NPS (first pass / summary) | 12 | 60 | - | 72 | Probably a preliminary count; not reconciled |
| Young (NPS unit 6) | 24 | 120 | - | 144 | Memoir; eyewitness |
| Morgan's letter (per Battlefields summary) | "inconsiderable" | | | | Not quantified in the letter as read |
| Morgan's official report (earlier pass) | - | - | - | 73 | Babits: counts Continentals only |
| NC records (Babits pp. 150-152, earlier pass) | 68 Continental + 80 militia = 148 | | | | |

**Calibration:** 149 (Babits, infobox). Band 135-165.

### 7.2 British

| Source | Killed | Wounded | Captured | Total | Notes |
|---|---|---|---|---|---|
| Babits / Wikipedia infobox | 110 | 229 | 629 captured or missing | 968 | |
| Wikipedia text | "some 110" | | 712 prisoners, 200 wounded | | **Conflicts with 629** |
| Morgan's letter (summary) | ~100 NCOs/privates + 10 officers | ~200 | 502 NCOs/privates + 29 officers = 531 | ~841 | Morgan's own count |
| Young (NPS unit 6) | "more than 100 dead (39 of them officers)" | 229 | 600 | | Eyewitness, 39 officers killed **conflicts with Morgan's 10** |
| NPS summary | ~110 | | ~600 | | |
| Guns | | | 2 guns, 2 standards, 35 wagons, forge (Morgan) | | |

**Calibration:** 110 KIA, 229 WIA, ~600-629 captured. Total 968 (Babits). Scenario checkpoint `br_losses` 0.55-0.97 is consistent. Prisoners: use 629 as a midpoint of 531-712.

**Officer losses:** 10 (Morgan) vs 39 (Young) vs "about 40% of casualties being officers" (Wikipedia summary, unclear source). Officer loss is the most uncertain number in the battle. Use 10-40 killed; do not assert a point value.

**Ratio:** 968 / 149 = 6.5. Historical ~6 (scenario). Good.

---

## 8. Leaders

- **Morgan.** Chose the ground deliberately after crossing the Broad (NPS). Walked the camp the night before, encouraging the militia (NPS unit 6). Reversed the normal linear order by putting the militia in front and the Continentals last (Babits summary; JAR). Improvised the volley-and-charge when Howard's line held (NPS; Morgan's letter). Rallied the militia ("form, form, my brave fellows!"). Prone to self-congratulation in his letter ("Success must be attributed to the Justice of our Cause & the Bravery of our Troops"). Aggression and initiative high; caution moderate. Scenario leader values are defensible.
- **Pickens.** Commanded the militia brigade. Ordered the two volleys and retirement. Rallied and returned to the British left (NPS). Skill and charisma moderate-high; experience at Kings Mountain.
- **Howard.** Continental veteran, calm. His right-flank order was clear to him and misheard by the Virginians. Ordered the bayonet charge. Scenario skill 0.82 is consistent.
- **Washington (William).** Leads from the front; aggression and initiative very high. Charged the dragoons and the Legion cavalry; duel with Tarleton (disputed). Scenario values consistent.
- **Tarleton.** Aggressive; attacked "without rest", "without waiting for reinforcements", without studying the American line (NPS; Wikipedia). Skill moderate. Caution low. Tarleton's account of his own conduct is self-serving (JAR). Scenario aggression 0.95 is supported.
- **McArthur (71st).** Commanded the 71st; regular-trained. Scenario skill 0.7 is plausible.
- **Ogilvie (17th LD).** Charged the militia; driven off by Washington. Scenario aggression 0.8 is supported.
- **Legion cavalry officers.** Refused the order (JAR). Scenario obedience 0.3 is supported; the refusal is attested.

---

## 9. Per-phase checkpoints for the simulator

Times are relative to first contact (T0 = first skirmish fire). Absolute clock anchor: T0 ≈ 07:00 [est]. Tolerances are stated. "A" = must, "B" = should.

| ID | Grade | Checkpoint | Tolerance |
|---|---|---|---|
| CP-1 | A | British march from ~02:00 with no rest; fatigue flag on British front | flag present |
| CP-2 | A | Skirmish line fires once (or two) and withdraws to ≥91 m (100 yd) behind | ±15 m |
| CP-3 | A | Militia fire 2 volleys (if the NPS count is right) before retiring; retire ~38-91 m | volleys exactly 2 (or 5 if Babits) |
| CP-4 | B | British dragoons pursue militia; Washington charges; ≥15 British dragoons lost | 15-20 |
| CP-5 | B | 71st moves to flank American right after dragoons are checked | order by T0+20 min [est] |
| CP-6 | A | Virginia company on Howard's right misreads the order and withdraws (~T0+40 min [est]); line faces about | must occur |
| CP-7 | A | Volley at ≤27 m (30 yd), then Howard's bayonet charge | volley range 20-35 m |
| CP-8 | A | Washington and Pickens envelop; British line breaks | by T0+55 min [est] |
| CP-9 | A | British losses 968 ±10% (Babits); 110 KIA; 229 WIA; ~600 captured; 2 guns | ±10% total; prisoners 530-710 |
| CP-10 | A | American losses 149 ±15 (25 KIA, 124 WIA) | ±15 |
| CP-11 | A | Battle over within ~60 min of first contact (NPS) | ≤60 min |
| CP-12 | B | Legion cavalry refuses charge (discretionary) | refusal happens |
| CP-13 | B | Washington pursues ~26 km (16 mi) off-map | off-map pursuit |
| CP-14 | B | Americans hold the rise at end | zone held |

Notes on the existing checkpoints in `cowpens.json` are in §12.

---

## 10. Disagreements and open questions

1. **Militia volley count:** 2 (NPS, Wikipedia, Morgan's orders) vs "at least five battalion volleys" (SC Encyclopedia snippet, Babits). Unresolved.
2. **Which Virginia unit misread the order:** "Virginia militia on the right" (Wikipedia summary; earlier pass) vs "Capt. Andrew Wallace's company" which the JAR calls a company on the right of Howard's Continental line. Wallace's company may be Continental (Guilford's OOB lists "Wallace's Virginia Light Infantry" as Continental). **Scenario labels the unit "Virginia militia (ex-Continentals, right)"; the source may be Continental. Confirm in Babits.**
3. **Withdrawal distance:** 100 yd (Howard) vs 50 paces (Morgan / militia).
4. **Officer targeting by riflemen:** "aim for the epaulets" (NPS unit 6) vs not described (JAR).
5. **Skirmish line distance:** 100 yd (NPS unit 6) vs 150 yd (NPS first pass).
6. **Skirmish count:** 60-70 (Brandon) vs ≤35 (JAR estimate).
7. **British prisoners:** 712 (Wikipedia text) vs 629 (infobox) vs 600 (NPS / Young) vs 531 (Morgan's letter).
8. **American strength:** 1,887-1,912 (Babits) vs 800 (Morgan) vs "at least 1,500" (Young). Use Babits.
9. **British officer losses:** 10 (Morgan) vs 39 (Young). Use a range.
10. **Dawn timing:** 02:00 rouse (NPS) vs 03:00 march (Wikipedia). Both are used.
11. **Washington-Tarleton duel:** disputed in existence and detail (JAR; Tarleton does not mention it).
12. **Chesney's claim that Legion cavalry were ex-Camden prisoners:** unverified.
13. **Morgan's letter:** the text used here is a Battlefields summary; several quotes differ from other transcriptions (JAR: "compleat Victory" in one version). Verify against Greene Papers before using as a numeric check.
14. **Morgan's 400 yd:** the British line "400 yds in Front of our advanced Corps" (letter). The scenario's British front is ~470 m from the militia. Consistent in magnitude.

---

## 11. Simulation parameters: mapping to `scenarios/cowpens.json` (schema fields)

Schema references are to `crates/sim/src/scenario.rs`. Note that the schema comments say distances are in **metres** (m).

| Parameter | Current value | Source-based suggestion | Notes |
|---|---|---|---|
| `start` | "06:45" | Keep [est]. Sources: first contact ~sunrise | |
| `duration_h` | 1.5 | **1.0-1.25** | "Less than an hour" for the fight (NPS). Checkpoints run to 08:15 |
| `dt` | 2 | Keep | Not a source issue |
| `weather.sunrise` | "07:15" | Keep; [memory] ~07:15-07:20 | ±5 min |
| `weather.temp_c` | 2 | [est] -2 to 2 °C | "bitterly cold" (NPS) |
| `weather.ground_wet` | 0.2 | [est] 0.2-0.4 | Flooded rivers; field not described as wet |
| `morgan` leader | skill 0.92, aggr 0.6, init 0.7, caution 0.4, charisma 0.92, obed 0.7, courage 0.95 | Keep | Morgan improvised the decisive volley; obedience 0.7 consistent with his letter deferring to Greene |
| `tarleton` leader | skill 0.55, aggr 0.95, init 0.7, caution 0.1, charisma 0.6, obed 0.5, courage 0.85 | Keep | Attack without waiting: supported |
| `brline` | Newmarsh skill 0.55 | Keep [unverified] | Name not in sources read |
| `howard` | skill 0.82, experience 0.7 | Keep | |
| `washington` | aggr 0.88, init 0.85, caution 0.2, obed 0.55, leads_from_front | Keep | |
| `drag_r` (Ogilvie) | aggr 0.8, obed 0.6 | Keep | Driven off by Washington (NPS) |
| `legion_cav` | obed 0.3, aggr 0.25, caution 0.8 | Keep | Refused (JAR, Tarleton) |
| `71st` | experience 0.75 | Keep | |
| `rest` (tarleton) | 0.3 | **Lower to ~0.2-0.3** and add a `fatigue` value of ~0.6 on British UnitGroups [est] | Source: forced march, little rest/food |
| `rifles` fire_range | 140 | **90-110 m** [est] | No source gives the range; 140 m is high (see §4.2) |
| `rifles` volleys_then_retire | 2 | **1** volley, then retire 91-137 m | JAR: skirmishers fired once. NPS says two volleys for the militia, not the screen |
| `rifles` retire_to | (1200, 960) | Keep (≈91-137 m behind the line) | |
| `militia` fire_range | 55 | Keep (55 m ~ 60 yd) | |
| `militia` volleys_then_retire | 2 | Keep 2; add an option for 5 if Babits confirms | Unresolved (§10.1) |
| `militia` retire_to | (760, 760) | Keep [est]; must allow retirement *through* Howard's intervals | Retire behind Continentals |
| `howard` doctrine | fire_then_charge, volleys 1, fire_range 60, pursuit limited | Keep | |
| `script` 07:20 withdraw | enemy_near 90 m | Move to ~07:45 (Wikipedia) and make the misread partial (one company) | §4.6 |
| `script` 07:23 volley | enemy_near 70 m | Use **dist ~30-40 m** (≈27 m is the source) | §4.6 |
| `script` 07:08 71st | | Keep order; timing unsourced | |
| `script` 07:10 Washington | | Timing unsourced | |
| `checkpoints` br_breaks | 07:20-08:15 | Change to **07:20-08:05** | Battle over ~08:00 |
| `checkpoints` br_losses | 0.55-0.97 | Keep; tighten to 0.75-0.90 if the 968/1,158 figure is used (84%) | Babits |
| `checkpoints` us_losses | max 0.15 | Keep (149/1,900 = 7.8%) | |
| `checkpoints` ratio | min 3.0 | Keep; add max 10 | ~6.5 |

Schema fields used but not sourced: `doctrine.reverse_slope`, `auto_square` (not relevant to Cowpens); `army_break` 0.45 (British), 0.5 (American): not sourced.

---

## 12. Gaps between `cowpens.json` and the sources

Strength and OOB:
- **American total 1,648 vs Babits 1,887-1,912.** Missing about 240-260 men. Likely missing: Lawson's company (75), SC state troops (60), Connelly NC state (number unknown), McCall's 25 SC dragoons, the NC/Va state dragoons (30), Jolly's militia dragoons (45 vs scenario "McCall" 45), Campbell's 50, Cunningham's 55 (scenario "rifles" group has 150 riflemen and does not include Cunningham's 55 as a separate unit).
- **British total 1,098 vs Babits 1,158.** The 71st is 249 (Babits 334). Light infantry in scenario is 200 across two units (Babits: Legion infantry 200 + 16th light 42 + PWAR light 31). Legion dragoons 50 + 150 (legion_cav) = 200 vs 250 (Babits). 7th Foot 170 vs 177. Guides (50) are missing. Royal Artillery 28 vs 24.
- **Howard's line.** Scenario has 97 × 3 = 291 Continentals and two "Virginia militia (ex-Continentals)" of 100 each on the flanks (491 total). Babits: 300 Continental battalion (Del., Va., 3 Md. companies) plus Virginia militia flank companies. **Re-check the composition.**

Geometry:
- **Spacing:** rifles at y=1140, militia at y=990 (150 m) and Howard at y=850 (140 m). Sources: 100 yd or 150 yd (91-137 m). The scenario is about 10% too wide.
- **Flank naming:** scenario names the "Virginia militia (right)" at x=1430, while the 71st is sent to x≈880 (the American left-side unit at x 860-960). The sources say the 71st flanked the American right and the refused flank was the right. Check which side is which in the coordinate convention (scenario `facing 180` for Americans and `retreat_bearing 0` suggest bearing 0 = toward -y).
- **Terrain:** scenario has light woods on both map edges (x<550 and x>1900), a marsh at (450,900), a stream on the east (x≈2000). Sources describe an open park-like meadow with scattered trees, a ravine on the American right and a creek on the left. **The woods polygons do not match the sources.** Replace with scattered tree cover in the meadow (partial cover) and a ravine/creek on the correct flanks.
- **The "rise":** scenario has two ridges (y=840 and y=520, heights 7 and 8). Sources do not give the rise height; NPS says "a low hill". Keep [est].

Behaviour:
- **Skirmish fire:** scenario gives 2 volleys. JAR: once. See §11.
- **Officer targeting:** not in the schema. Needs a mechanic (see §13).
- **Howard misread order:** scenario uses a whole-line withdraw ("the whole line faces about and retires in good order", note). Sources: only the Virginia company on the right misread the order; the rest of the line faced about in good order because it expected a retreat. Scenario is an approximation; to match, the order should go to a subset (`to` one unit) with a misread-probability.
- **Morgan's volley trigger:** `enemy_near 70` (≈ 70 m, 77 yd). Source: ~30 yd (27 m).
- **Washington charge timing** (07:10 / 07:20): no source time.
- **The 71st attack** (07:08 start): no source time.

Checkpoint:
- `br_breaks` window to 08:15: the source is ~08:00.
- Casualty split: the schema's `Losses` counts killed+wounded+captured+dispersed as one number, so the 629 vs 712 vs 531 prisoner conflict cannot be checked. Add a separate captured-count checkpoint with a wide band.

---

## 13. Mechanics the engine must have to reproduce Cowpens

1. **Skirmish screen with limited shots then retire to a point.** Present (`volleys_then_retire`, `retire_to`). Set to 1 volley.
2. **Militia volleys at killing range, then retirement through the intervals of the line** to a rear point, without rout. Schema has `volleys_then_retire` and `retire_to`. The engine must let units pass through friendly units without breaking.
3. **Officer targeting by riflemen.** No schema field. Add a fire-priority option (`target: officers`), with a tunable hit-probability bonus and a penalty to the victim command's cohesion when a leader is lost. `Condition::LeaderLost` exists; its effect on cohesion must be confirmed in the engine.
4. **Partial misread order**: an order to part of a command (one company, on the right) that the rest of the command interprets as a general withdrawal. Needs a misread probability (function of experience, obedience, noise) and an `about-face` order kind (none in `OrderKind`; `Withdraw` + `facing` is an approximation).
5. **Close-range volley then bayonet charge** at ~27 m. Schema has `fire_then_charge` with `volleys_before_charge`. Ensure the charge begins after the volley, not before.
6. **British forced-march fatigue**: a fatigue value applied to cohesion and fire rate (schema has `fatigue` on UnitGroupSpec, `FatigueAbove` condition).
7. **Discretionary refusal** of a cavalry charge by low-obedience cavalry. Schema `discretionary` plus `obedience`. Present.
8. **Cavalry vs cavalry with a flank threat.** Washington's charge on dragoons pursuing militia. Present (pursue/limited).
9. **Off-map pursuit** (Washington 16 mi): the map is 2,400 m. Either allow the pursuer to leave or stop the sim at the boundary and check a flag.
10. **Captured guns and standards** as a checkpoint (2 guns captured). No `CheckTest` for guns; use `Losses` with a special-case, or add `GunsCaptured`.
11. **Split losses**: killed, wounded, captured. `Losses` aggregates. Needed to test 110/229/629.
12. **Rifle rate of fire** (per-type). The schema has no rate parameter; `ammo` and `fire_range` are the only controls. Note in the engine if rate is hard-coded.
13. **Tree cover** for skirmishers (partial cover on the meadow). Terrain `light_woods` polygons are not right; use scattered tree features.

---

## 14. Next steps (not done here)

1. Obtain Babits pp. 80-100 (the Cowpens narrative) and pp. 150-152 (casualties) via library or Google Books preview. These would settle the volley count, the officer targeting, the 2 vs 3 am question, and the minute-level timing.
2. Read Morgan's letter in the Greene Papers (Showman et al., vol. 6) and check the "two volleys" and "100 yd" statements.
3. Retry the Gutenberg Fleming text (62413) and the Canadiana Tarleton scan (oocihm.41900) for the Legion cavalry and the British account of the militia volleys.

---

## Sources

- https://www.nps.gov/articles/000/battle-of-cowpens.htm (fetched)
- https://www.nps.gov/cowp/learn/education/unit6thebattleofcowpens.htm (fetched)
- https://allthingsliberty.com/2025/01/morgans-victory-at-the-cowpens-brilliant-tactics-or-fortunate-volley/ (fetched)
- https://en.wikipedia.org/wiki/Battle_of_Cowpens (fetched)
- https://www.battlefields.org/learn/primary-sources/obtain-compleat-victory-daniel-morgans-letter-after-battle-cowpens (fetched, summary)
- https://www.scencyclopedia.org/sce/entries/cowpens-battle-of/ (fetched, truncated; snippet only)
- https://uncpress.org/9780807849262/a-devil-of-a-whipping/ (publisher page, not read)
- Babits, *A Devil of a Whipping* (1998) (not accessed)
- Tarleton, *A History of the Campaigns of 1780 and 1781* (1787) (not accessed)
- Greene Papers (Showman et al., eds.), vol. 6 (not accessed)
