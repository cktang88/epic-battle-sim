# Morale, Breaking Points and Cohesion: Parameter Research (Ancient to Napoleonic)

Status: research notes for model parameters. Built from web search and page fetches across two passes. Most primary texts (Clark 1954, Muir, Nosworthy, du Picq's text, Clausewitz's text, Bodart's tables) were still NOT read directly. Where a figure comes from a page summary, it is marked as such. Do not hard-code any value marked LOW confidence without a primary check.

Overlap: `docs/research/morale_cohesion.md` covers the core literature and state machine. This file adds the numeric parameter table and the sourcing status of each figure. Nothing else in the repo was edited.

**Pass 2 limits (read this):** The web-search budget for this run was exhausted before any search was made, so pass 2 used direct page fetches only. Project Gutenberg (du Picq, Clausewitz) returned HTTP 503 with Retry-After 6 h. Wikisource returned 404. Facts below from Dupuy Institute pages are the Institute's summaries, not Clark's or FM 105-5's text. Wikipedia figures are secondary and are cited to the books Wikipedia names, which were not opened. Spiller (RUSI 1988) was read from the PDF page images, pp. 63-65 only.

---

## 0. Source status (read this first)

| Source | Status | What is actually known |
|---|---|---|
| Dorothy Clark, *Casualties as a Measure of the Loss of Combat Effectiveness of an Infantry Battalion*, ORO (Johns Hopkins), 1954 | Not read. Described via Dupuy Institute pages (pass 1 and 2). | 43 WWII battalions (Institute; the "44" count from pass 1 was not found again). Mean casualties about 40%, range about 1% to near 100%. 15 of 43 (35%) exceeded 40% before breaking. One category rests on nine observations (Institute critique). Clark's conclusions, as quoted by the Institute: a fixed casualty percentage is "a gross oversimplification not supported by combat data"; "average loss percentages alone have limited meaning." These are quotes via a page summary; verify verbatim. Sources: https://dupuyinstitute.org/2024/03/26/the-40-rule/ and https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/ |
| FM 105-5 *Maneuver Control* | Not read. Described by the Institute. | Edition date conflicts: body text 1964, footnote 1967 (Institute cites "December 1967, pp. 128-133"). Chart as described: attacker halt (Type I) approaches 100% at about 20% casualties, attacker break (Type II) reaches 40% at that point; defender break approaches 100% at about 40%. Institute has found no data behind the charts and says it has "absolutely no idea" where the rule of thumb originated. Many models applied 30-40% to units of any size, including divisions. Do not use as evidence. |
| HERO Report 117 (1988) and Report 112 (1987) | Cited by the Institute; not read. | 1988 breakpoint study: over 30 factors narrowed to about a dozen; follow-on test contract never happened. Institute says no further quantitative breakpoint study between 1954 and 1988. |
| Dupuy, *Numbers, Predictions and War* (1979) | Not read. Institute cites it as 1979 (pass 1 said 1978; corrected). | Institute cites pp. 223-224 for an exhaustion method. Dupuy's 1979 rules, as summarised by the Institute: exhaustion drops 0.05 per day of combat with a floor of 0.5; reserve units recover 0.1 per day; reinforcements at full effect if at least half the unit's size, 0.5x for one-half to one-quarter, 0.25x for one-quarter to one-tenth. Validation rules as stated by Dupuy: battle outcomes should match history about 4 of 5 times; attrition and advance rates within a factor of about 1.5; historical deviations generally under a factor of 2.0. Sources: https://dupuyinstitute.org/tag/david-rowland (fetched pass 2) |
| David Rowland, "Assessments of Combat Degradation," *RUSI Journal*, June 1986; "Assessment of Combat Performance With Small Arms," MORS 1989; *The Stress of Battle* (2006) | Not read. Dupuy Institute summary only. | Quoted by Dupuy: "there is an additional degradation of performance by a factor ranging between 10 and 7" (garbled; read as one-tenth to one-seventh). Other Dupuy text: "small arms weapons have had only one-seventh to one-tenth of their theoretical effectiveness." Pass 1's wording "of training-exercise values (MILES)" is NOT what the Institute page says. The page says MILES trials were the starting point that conflicted with historical results. Re-label the factor as relative to theoretical effectiveness. Advocacy-leaning source. |
| S.L.A. Marshall, *Men Against Fire* (1947) | Not read directly. Spiller read (see next row). | Marshall's numbers as quoted by Spiller: "In an average experienced infantry company ... the number engaging with any and all weapons was approximately 15 per cent of the total strength." "In the most aggressive infantry companies, under the most intense local pressure, the figure rarely rose above 25 per cent." Marshall later said the ratio "had risen beyond 55 per cent in night defense and daytime attack" (1951 report). Do not use as inputs. |
| Roger Spiller, "S.L.A. Marshall and the Ratio of Fire," *RUSI Journal*, Winter 1988, pp. 63-65 (of a longer article; read from PDF page images) | Read pp. 63-65 of the PDF (https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf). Later pages not read. | Spiller on the 1951 output: "No one seems to have disagreed with Marshall, at least in print. Precise evidence systematically collected by an experienced observer of men in combat forestalled any intellectual disagreements or personal observations that might have been offered." Spiller notes Marshall recommended "three days of interviewing for one day of combat." The "undocumented statistical basis" point in pass 1 is consistent with this but the specific critique is on pages not read. Jordan (2002) disputes the Korea explanation (not read). |
| Ardant du Picq, *Etudes sur le combat* (*Battle Studies*), Greely & Cotton translation | Gutenberg #7294 unavailable (503). Not read. Wikipedia summary read. | Wikipedia (sourced to Earle 1973, p. 217) gives: "Cohesion is no longer ensured by mutual observation"; "employ fire up till the last possible moment; otherwise, given modern rates of fire, no attack will reach its objective"; "he will win who has the resolution to advance." Wikipedia names *Combat antique* as his earlier work. The "four brave men" passage was NOT located in any retrieved text. Still unverified. |
| Clausewitz, *On War*, Book 3 Ch. 3 "Moral Forces" | Not read. Gutenberg and Wikisource unavailable. | Wikipedia confirms only that Clausewitz held moral forces had significant influence on outcomes, and that the defender with stronger "emotional and political motivations" tends to have advantage. No quote, no ratio. Translations listed by Wikipedia: Graham (1873), Jolles, Rapoport, Howard and Paret. |
| Brent Nosworthy, *With Musket, Cannon and Sword* (1995) | Not read. | Morale and Cohesion chapter, pp. 193-216 (JSTOR listing). Quoted line "Aimed fire and volley fire were by their very nature mutually exclusive practices" is secondhand. |
| Rory Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (Yale, 1998) | Not read. Review-level only. | Casualties matter less than cohesion (review). No threshold numbers found. |
| Keegan, *The Face of Battle* (1976) | Not read. Critical retrospective read (acoup). | Qualitative thesis: fear and cohesion, not casualty totals, decide when men stop. Keegan's Waterloo and Agincourt case studies are the places to check. |
| Richard Holmes, *Acts of War* (1985); Lynn, *Bayonets of the Republic*; Sabin on ancient morale | Not read. | Named in the literature only. |
| Gaston Bodart, *Militär-historisches Kriegs-Lexikon (1618-1905)*, Wien/Leipzig, 1908; *Losses of life in modern wars* (1916) | Not read. Wikipedia summary read. | 1908 lexicon "examined several thousand battles of the early modern era"; loss presentation and method not described on the Wikipedia page. 1916 book, per Wikipedia, "compiled participants and casualties from more than 1500 battles." No battle-level loss figures retrieved. |
| 27th (Inniskilling) Regiment at Waterloo | Wikipedia read (pass 2). | See section 1. Cites Smith, *The Napoleonic Wars Data Book* p. 543, and Hamilton-Williams, *Waterloo: New Perspectives* pp. 336-337. Neither book opened. |
| Albuera (16 May 1811) | Wikipedia read (pass 2). Cites Oman and Weller. | See section 1. Oman and Weller not opened. |
| Hastings, Leuctra, Gaugamela, Chaeronea | Narrative sources only (Xenophon, Plutarch, Arrian, William of Poitiers, Bayeux Tapestry, via encyclopedic summaries). | See section 4 and the Sacred Band entry in section 2. |

---

## 1. Loss levels at which units broke (and held)

**Supported by retrieved sources**

- **Clark (1954), via the Institute:** mean battalion casualties about 40% (range about 1% to near 100%). 15 of 43 battalions (35%) exceeded 40% before breaking. The Institute critiques the sample (43 cases; one category with nine observations). LOW-MEDIUM confidence in the mean; LOW in every derived threshold. Clark's own caveat is the main finding.
- **Institute on WWII divisions (pass 2):** only 2 of 91 committed U.S. Army divisions exceeded 30% casualties in a week. The 106th Infantry Division kept fighting after more than 40% losses (Dec 1944). The Philippine Division (Bataan, 9 April 1942) lost 100% in one day. Institute claim; not checked against the unit records. Good evidence that cumulative casualty thresholds at division level are not stable.
- **27th Inniskilling at Waterloo (pass 2, Wikipedia citing Smith 1998 p. 543):** 698 men going in; 105 killed and 373 wounded (478 total, about 68%). The battalion was in square on the Ohain road after La Haye Sainte fell (about 6:30 pm) and is described as holding "without breaking." The article describes the square as "lying dead." This is the cleanest single unit datum in this file: a battalion held a square at about 68% casualties. Not verified against Smith.
- **Albuera, 1811 (pass 2, Wikipedia citing Oman and Weller):** Hoghton's brigade (29th, 1/48th, 1/57th) lost 971 men and 56 officers from 1,556 men and 95 officers (about 62%), and the article says the brigade "lost two-thirds of its strength" (Oman pp. 386-387). The 57th "held its ground in complete order" (unnumbered source). Colborne's brigade's first three regiments were "virtually annihilated" by Polish lancers and hussars, and only the 31st Foot survived by forming square. A French brigade (Werle's) "finally broke and ran" after 20-30 minutes of musketry with the Fusiliers. Note: the 57th's own casualty figure was not separated from the brigade total. Do not claim a 57th percentage.
- **Waterloo and Albuera together:** units held at roughly 60-70% losses in square or in line. Cumulative loss alone did not determine the break. Context (artillery at short range, cavalry threat, unanswered fire, leadership) did.

**Not supported by retrieved sources**

- The FM 105-5 chart (20% halt / 40% break for attackers; 40% for defenders). The Institute found no data behind it.
- The "about a third of armies give up" claim. No citation found.

**Loss rate vs cumulative loss, and other causes**

- Clark's own conclusion was that casualties were probably not the primary cause of the break and that more data was needed. Muir (via review) makes the same point: cohesion, not casualties, drives the outcome. Rate of loss in a short period is the likely driver, but no published quantitative weighting was found.
- Flank threats, inability to reply (artillery or cavalry without answer), seeing friends flee, loss of officers, and fatigue are all named in the literature. None was quantified in the sources retrieved. Albuera (cavalry on a square-less brigade, flank threat) is a qualitative example of context mattering.

**Recommendation (revised after pass 2):** The evidence does not support a 30% cumulative threshold. The Clark mean (about 40%) is the nearest figure, and the Waterloo and Albuera units held well above it. Model break probability as a function of a cohesion state, with casualties entering as a rate-weighted term plus a cumulative term of lower weight. Use a broad curve centred near 40% cumulative, with the upper tail reaching 70% for elite or square-formed units, not a switch.

---

## 2. Differences by troop quality

Only the Sacred Band and the Waterloo/Albuera units have retrieved evidence. Everything else is a design judgment.

- **Sacred Band at Chaeronea (338 BC):** Plutarch (*Pelopidas* 18, via Wikipedia) says all 300 were killed. Excavations found remains of 254 men under the Lion of Chaeronea; Cawkwell (1978, p. 148) judges that unlikely to be every member. Wikipedia infobox: about 2,000 killed on the Greek side and 2,000 captured (unverified). Diodorus: over 1,000 Athenians died and 2,000 were taken prisoner. Macedonian army about 30,000 infantry and 2,000 cavalry (Diodorus). Greek army size: no reliable number; modern historians consider the sides roughly equal. Model as very high break threshold with catastrophic loss on break (LOW confidence). Note: "fell where they stood" from pass 1 is NOT confirmed by this fetch; Plutarch says all were killed, not where they stood. The "150 couples" claim from pass 1 was not rechecked.
- **Veterans vs conscripts:** no numeric source retrieved. Planning multiplier 1.2-1.5 on the cohesion threshold is a design judgment.
- **Elites (Old Guard, Spartiates):** narratives only.
- **Triarii, militia, mercenaries:** no sources retrieved.

---

## 3. Rallying

- Napoleonic rallying: battalions were supposed to rally on colours; regimental officers and colour sergeants held the colours. Source: https://weaponsandwarfare.com/?p=17749 (pass 1, LOW-MEDIUM for qualitative points).
- Rally time: NOT FOUND in pass 2. Placeholder only. Needs Muir or primary memoirs.
- Albuera's 57th "in complete order" after taking casualties is a counterexample to any rule that units must rally after losses; it did not need to rally.

---

## 4. Army-level breaking

- Not quantified in any retrieved source.
- Commander death or flight (narrative, pass 1 only; not re-checked in pass 2):
  - **Leuctra (371 BC):** Cleombrotus killed; Spartan army fought on, then broke. Plutarch's figures (10,000 infantry, 1,000 cavalry) not re-verified.
  - **Gaugamela (331 BC):** Persian centre broke when Darius fled. Arrian main source.
  - **Hastings (1066):** shield wall held through repeated attacks; broke after a late cavalry attack. Harold's death disputed.
- Modelling implication (judgment, LOW confidence): a leader's death or flight is a one-time cohesion shock to units in command radius, plus a raised break probability for the army. Not a single global collapse rule.

---

## 5. Cohesion (order) vs morale (will)

- The literature treats them as separate: cohesion is the unit's ability to act together; morale is willingness to keep fighting. Du Picq (via Wikipedia) emphasises cohesion lost "by mutual observation" in smoke and confusion. Keegan and Holmes emphasise cohesion; Muir frames outcomes as cohesion questions.
- Recommended model split: a cohesion variable (formation damage, flank threat, officer loss) governs whether a unit can execute orders; a morale variable (casualty rate, fear sources, fatigue) governs willingness to stay in contact. Both thresholds must be crossed to rout.

---

## 6. Recommended model values

| Parameter | Central | Range | Confidence | Basis |
|---|---|---|---|---|
| Battalion cumulative loss at which break probability reaches 50% | 40% (revised from 30%) | 25-70% (upper tail for square/elite units) | LOW | Clark mean about 40% and 15/43 exceeding 40% before break (Institute); 27th at ~68% held (Wikipedia/Smith); Albuera Hoghton ~62% (Wikipedia/Oman). FM 105-5 20/40 is unsupported. |
| Break probability vs cumulative loss | smooth curve, not a step | n/a | MEDIUM (design) | Clark's own caveat; Institute critique |
| Weight of loss rate vs cumulative loss | rate dominant | rate 2-3x cumulative | LOW | Muir/Clark qualitative; no quantitative source |
| Combat effectiveness under fire, small arms | 1/7 to 1/10 of theoretical effectiveness | 1/5 to 1/10 | LOW | Rowland 1986 via Dupuy (secondhand, advocacy). Relabelled from "training values". |
| Marshall ratio of fire (riflemen firing) | do not use as input | n/a | NONE | Spiller 1988 (pp. 63-65 read) notes no systematic evidence; Jordan 2002 disputes |
| Dupuy exhaustion | -0.05 per combat day, floor 0.5; reserves +0.1 per day | n/a | LOW-MEDIUM | Dupuy 1979 rules as summarised by Institute (not read) |
| Dupuy reinforcement effect | 1.0 (>= half size), 0.5 (1/2-1/4), 0.25 (1/4-1/10) | n/a | LOW-MEDIUM | Same |
| Veteran cohesion ceiling multiplier vs conscript | 1.3x | 1.2-1.5x | LOW | Qualitative (Keegan, Holmes, Muir) |
| Elite unit break threshold | high (about 50%+ cumulative) but catastrophic on break | 40-70% | LOW | Sacred Band (Plutarch: all 300 killed; 254 remains) and Waterloo square evidence |
| Rally time, officers and colours present | 2 min game time | 1-5 min | LOW | No source found; placeholder |
| Rally time, no officers or colours | unlikely under pursuit | n/a | LOW | Memoir evidence (1815), pass 1, not re-checked |
| Commander death, one-time cohesion shock in command radius | -15 cohesion points | -10 to -25 | LOW | Leuctra, Gaugamela, Hastings narratives (not re-checked) |
| Army-level break share | 30% of units | 20-40% | VERY LOW | No citation found; placeholder |
| Flank threat weight | high | n/a | LOW | Qualitative in all sources |
| Cavalry threat to unsquared infantry | high; Colborne's brigade "virtually annihilated" | n/a | LOW | Albuera narrative (Oman/Weller via Wikipedia) |

Confidence key: HIGH = primary source read and figure confirmed; MEDIUM = secondary source with consistent figures; LOW = secondhand or design judgment; VERY LOW / NONE = no usable basis. No row reaches HIGH.

---

## 7. Open items for primary checking

1. Clark (1954), ORO report: read the actual text; confirm 43 battalions and the 15/43 figure; check the "gross oversimplification" quote verbatim. The Institute's "44" count from pass 1 is unresolved.
2. Smith, *Napoleonic Wars Data Book* p. 543, and Hamilton-Williams pp. 336-337: confirm the 27th Inniskilling figures (698; 105 killed; 373 wounded).
3. Oman, *History of the Peninsular War* vol. 6 pp. 386-392 and Weller, *Wellington at Waterloo*/Albuera pp. 176-185: confirm Hoghton brigade and Colborne figures; separate 57th and 7th Fusiliers numbers.
4. Muir (1998), Morale and Cohesion chapters: any casualty thresholds or rally times.
5. Nosworthy (1995), Morale and Cohesion chapter (pp. 193-216).
6. Rowland (1986) RUSI article and MORS 1989 paper: exact degradation factor and derivation. Verify the "theoretical effectiveness" wording.
7. Spiller 1988, later pages (beyond pp. 63-65): his specific critique of the Marshall data.
8. Du Picq, Gutenberg text (503 when tried; retry after the Retry-After window): locate the "four brave men" passage and confirm wording.
9. Clausewitz, *On War* Book 3 Ch. 3 "Moral Forces": get the Graham or Howard/Paret text and check for any ratio language.
10. Bodart 1908 lexicon / 1916 *Losses of life in modern wars*: find battle-level loss tables for Napoleonic battles.
11. Dupuy (1979), *Numbers, Predictions and War*, pp. 223-224: confirm exhaustion and reinforcement numbers against the book.
12. Plutarch, *Agesilaus* and *Pelopidas* (Leuctra; Chaeronea 18-19), Arrian *Anabasis* III, William of Poitiers (Hastings): direct reading.
13. Rally timings from Napoleonic memoirs (none retrieved).
14. Army-break examples beyond the 1815 and Leuctra narratives: none retrieved in either pass.
15. French columns breaking before contact (fire-fear, e.g. Waterloo and Albuera French accounts): none retrieved beyond Werle's brigade at Albuera.

---

## 8. Sources consulted

Pass 1:
- https://dupuyinstitute.org/2024/03/26/the-40-rule/
- https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/
- https://dupuyinstitute.org/2018/04/27/what-is-a-breakpoint/
- https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf (Spiller, RUSI 1988)
- https://www.gwern.net/doc/history/s-l-a-marshall/2002-jordan.pdf (Jordan 2002)
- https://acoup.blog/2023/03/31/michael-taylor-on-john-keegans-the-face-of-battle-a-retrospective/
- https://gutenberg.org/ebooks/7294 (du Picq; page listing only)
- https://www.everand.com/book/472062329/Tactics-and-the-Experience-of-Battle-in-the-Age-of-Napoleon (Muir listing)
- https://en.wikipedia.org/wiki/Battle_of_Leuctra and https://www.worldhistory.org/Battle_of_Leuctra/
- https://www.britannica.com/event/Battle-of-Gaugamela and https://www.iranicaonline.org/articles/gaugamela-
- https://english-heritage.org.uk/learn/1066-and-the-norman-conquest/8-facts-about-1066
- https://www.worldhistory.org/Sacred_Band/
- https://weaponsandwarfare.com/?p=17749

Pass 2 (fetched this pass):
- https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/ (re-fetched: FM 105-5 chart, HERO reports, WWII divisions, citations)
- https://dupuyinstitute.org/2024/03/26/the-40-rule/ (re-fetched: Clark summary, quotes via summary)
- https://dupuyinstitute.org/tag/david-rowland (Rowland quotes, Dupuy 1979 rules)
- https://www.gwern.net/doc/history/s-l-a-marshall/1988-spiller.pdf (pp. 63-65 read from page images)
- https://en.wikipedia.org/wiki/27th_(Inniskilling)_Regiment_of_Foot (Waterloo, Smith 1998 and Hamilton-Williams cited)
- https://en.wikipedia.org/wiki/Battle_of_Albuera (Oman, Weller, Gates, Fort, Esdaile cited)
- https://en.wikipedia.org/wiki/Ardant_du_Picq (Earle 1973 cited for quotes)
- https://en.wikipedia.org/wiki/Battle_of_Chaeronea_(338_BC) (Plutarch, Diodorus, Cawkwell 1978)
- https://en.wikipedia.org/wiki/Gaston_Bodart (1908 lexicon; 1916 book)
- https://en.wikipedia.org/wiki/On_War (no Book 3 Ch. 3 text)

Unavailable in pass 2: https://www.gutenberg.org/cache/epub/7294/pg7294.txt, https://www.gutenberg.org/ebooks/7294.txt.utf-8, https://www.gutenberg.org/files/7294/7294-h/7294-h.htm (all HTTP 503); https://en.wikisource.org/wiki/On_War/Book_3/Chapter_3 (HTTP 404).
