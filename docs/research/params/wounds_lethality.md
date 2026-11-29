# Wounds and lethality in pre-gunpowder hand-to-hand combat

Grades: [V] = verified in a source text fetched this session. [S] = secondary summary (Wikipedia, citing Gravett/English Heritage/Fiorato etc.), not checked against the primary work. [U] = not verified this session; figure or claim comes from the research brief or general knowledge and must be checked before use.

Scope note: this session had a fetch budget of about 12. Wikipedia pages for Towton, Visby and Aljubarrota were retrieved as raw wikitext. Tollense returned a Wikimedia error page. The Vegetius texts on penelope.uchicago.edu and two archive.org Vegetius scans either failed or were OCR garbage, so Vegetius 1.12 is unverified. Celsus, Josephus, Frolich and the Caesar Ilerda figures were not retrieved.

## 1. Killed vs wounded ratios

- [V] Towton (Wikipedia raw text, sourcing Gravett 2003 and others): contemporary casualty figures are given only as dead. A newsletter of 4 April 1461 reported 28,000 casualties, from heralds' estimates of the dead. Milan letters give 8,000 Yorkist dead and 20,000 Lancastrian dead. Bishops reported 800 Yorkist dead. Hall gives 36,776. The Annales rerum anglicarum gives 9,000 Lancastrian casualties. A recent source and archaeology analysis gives a total of 2,800 to 3,800. **No source in this set reports a wounded count, so no killed:wounded ratio can be taken from Towton.**
- [U] Caesar BC 1.46 (Ilerda, ~70 killed / ~600 wounded), Josephus and medieval chronicles: from the brief only, not retrieved. Treat as the only ratio data point so far, pending a check of the Latin.
- [S] Aljubarrota infobox (Wikipedia): Portuguese casualties fewer than 1,000. Castilian casualties 4,000 to 5,000 in the battle and a further 5,000 in the aftermath. The text says the Castilian rout was followed by pursuit "killed many more", and that up to 5,000 more were killed by locals in the night and next day. The rout phase carries most of the dead. No wound counts are given.

## 2. Skeletal and archaeological evidence

- [V] Towton mass graves (found 1996 on): more than 50 skeletons analysed. Most were aged 24 to 30, and many were veterans of earlier engagements (Wikipedia, citing Sutherland and Schmidt 2003). Injuries concentrate on the upper torso, arms and skulls, which were "cracked or shattered". Post-mortem mutilation is extensive. Remains were stripped of clothing and non-perishable items. Some bodies were later moved or used as fertiliser, so the sample is biased.
- [V] Towton 25: frontal skull bisected by a slash across the face, plus a second deep blade cut across the back of the skull. This is an example of multiple head wounds on one man, consistent with being downed and then finished.
- [S] Towton context: Lancastrians threw off helmets and armour while fleeing, and were then cut down from behind or after surrender. Gregory's Chronicle records 42 knights killed after capture. Many died drowning in Cock Beck. Bodkin arrows are named as a major killer.
- [S] Visby 1361 (Wikipedia): mass graves at Korsbetningen (excavated from 1905). Many Gutes wore only a mail coif for head protection, and helmets may have been stripped from bodies after the battle. Several skeletons wore a mail shirt or coat of plates. Very few weapons survive. No wound counts are given in the text fetched.
- [U] Tollense Valley (Bronze Age): page not retrieved. Wound statistics from the Tollense publications are not verified here.
- [U] Aljubarrota: no skeletal study retrieved.
- [U] Wounds per victim, head vs leg location split, and the share of victims with multiple wounds: no quantified dataset was retrieved. The Towton 25 case is anecdotal.

## 3. Thrust vs cut lethality

- [U] Vegetius 1.12 ("a stab of two inches is mortal"): not verified. Both the penelope.uchicago.edu text and the archive.org scans failed, so this line is taken from the brief. Check against the Latin or the Clarke 1767 translation before use.

## 4. Share of blows stopped by shields or armour

- [S] Visby: freemen wore chain-mail shirts or coats of plates, and many men had little head protection. Shields used included round and heater types. No blow-stopping rate is given.
- [S] Towton: fleeing men shed armour, which the text links to greater vulnerability. This implies armour reduced casualties when worn.
- No quantitative figure found for the share of blows stopped by armour or shield.

## 5. Ancient medicine and wounded survival

- [U] Celsus, Roman valetudinaria, Frolich's Iliad wound count: not retrieved. No survival rate is verified.

## Parameter table

| Parameter | Stand-up fight | Rout / pursuit | Source grade |
|---|---|---|---|
| Killed : wounded | Not found | Not found | Towton: no wounded counts reported. Caesar Ilerda ~70:600 is [U] |
| Dead share of total casualties | Not quantified | Majority of dead in rout (Aljubarrota, Towton narrative) | [S] |
| Wounds per dead man | Not found; Towton 25 shows two head wounds | Multiple head and torso wounds reported in Towton mass grave | [V] anecdote, [S] |
| Share of blows stopped by armour/shield | Not found | Armour removal increased losses (Towton) | [S] qualitative |
| Wounded who later die | Not found | Not found | [U] |
| Dead from drowning | n/a | Significant at Towton (Cock Beck) | [S] |
| Post-surrender killing | n/a | Gregory's Chronicle: 42 knights killed after capture (Towton) | [S] |

## Implications for a sim

1. Model dead and wounded separately. The only reliable historical figures are dead counts, so use a killed rate and treat wounded as an unvalidated extra. Do not calibrate wounded numbers to any source here.
2. Make rout casualties a separate phase with a higher kill rate, not a continuation of the melee rate. Towton and Aljubarrota both put most of the dead in the rout and pursuit.
3. Armour removal during flight should raise vulnerability. This is a qualitative effect and needs a parameter that is not yet sourced.
4. Allow multiple wounds per downed combatant, with a finishing-blow probability. Towton 25 supports the mechanism, not a rate.
5. Add a drowning and terrain hazard for routs near rivers, as at Towton.
6. Before setting any numeric lethality parameter, retrieve: Vegetius 1.12 Latin, Caesar BC 1.46, the Towton osteological report (Fiorato, Blood Red Roses, 2007), and a Celsus book 5 wound passage.

## Pass 2 (main session): Vegetius, read in full text [V]
Clarke's 1767 translation, archive.org "military-institutions-of-vegetius-in-five-books" (OCR).
- **1.12, cut vs thrust:** "A Stroke with the Edge, tho' made with ever so much Force, seldom kills, as
  the vital Parts of the Body are defended both by the Bones and Armor. On the contrary, a Stab, though
  it penetrates but two Inches, is generally mortal. Besides, in the Attitude of striking, it is
  impossible to avoid exposing the right Arm and Side; but ... the Body is covered while a Thrust is
  given." -> a thrusting weapon (gladius point, spear) kills a larger share of the men it hits than a
  cutting one (Gallic long sword), and the man thrusting stays covered.
- **3.9, duration:** "a Battle is commonly decided in two or three Hours".
- Caesar BC 1.46 (Ilerda, verified in classical_melee_passages.md): ~70 killed, ~600 wounded on the
  side that held -> ~11% of melee casualties killed in a stand-up fight; the engine's 30% is unsourced.
