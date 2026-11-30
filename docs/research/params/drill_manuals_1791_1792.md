# Drill manuals 1788-1803: French Règlement 1791 (with Macdonald 1803), Dundas 1788 and 1792

Research note for the battle simulator. Scope: the paces, intervals, deployment, change of front, square and route-column rules in the French 1791 Règlement and the Dundas manuals. This note supersedes the drill-manual items in `march_and_deployment.md` where they conflict. Date of research: 2026-11-30.

**Method.** I downloaded the OCR text of each manual from archive.org (`/download/<id>/<id>_djvu.txt`) and read the passages myself with `grep` and `sed` excerpts. Quotes are as printed in the OCR. Long-s is normalised to "s" in the quotes. Article numbers are as printed in the source. Where the OCR is garbled I say so. I did not read every page. Page-level claims are only given where a page header was legible.

**Grading key (as requested):**
- **[V]** I read the text myself in a fetched OCR file (quote given).
- **[S]** secondary source.
- **[D]** derived by arithmetic from [V] inputs (conversion shown).
- **[G]** gap: searched for, not found in the text I read.

**Units.** French pied du roi = 0.32484 m. Two French pieds (one pas ordinaire) = 0.6497 m (translator's note in 1803 gives "two feet one inch and nearly five-tenths English", i.e. 0.648 m, which agrees). Toise = 6 pieds = 1.949 m. English inch = 0.0254 m; 30 in = 0.762 m; 1 English mile = 1.609 km.

---

## 0. Headline findings

1. **The 1791 French pace rates are now read [V] from the Règlement itself.** Ordinary step 76/min, two pieds (art. 20). Accelerated step 100/min, same length (art. 206). Charge up to 120/min (art. 108). Route step 85-90/min in the battalion school (art. 251 and art. 174). The earlier note had these as [S] via a 1800 letter.
2. **Dundas 1792 quick time is 108/min, not 110.** The 1792 Regulations say "quick time, which is 108 steps in the minute, each of 30 inches" [V]. The 1794 edition gives the same figure [V]. The wheeling / "quickest" time is 120/min [V]. The 110 figure in the brief is not supported.
3. **Dundas 1792 ordinary time is 75/min, but Dundas 1788 says 80/min.** The 1788 *Principles* gives "The ordinary, or slow march, may be eighty in a minute" [V]. The 1792 Regulations give "75 steps in a minute" [V]. The two editions differ. Both are at 30 in.
4. **Battalion spacing is now sourced.** In the 1791 Règlement the interval between battalions is "huit toises" (about 15.6 m) [V]. Within a close column, divisions are separated by "trois pas" (about 1.95 m) [V] [D].
5. **Deployment and change-of-front times in minutes are still not sourced.** I grepped the 1791 text for minute and hour terms. The only minute terms are paces-per-minute. The Règlement gives no minute-based deployment time, no change-of-front time and no square-forming time. The only deployment time numbers I found are in Dundas 1788, for whole-army or large-body formations, not one battalion [V].
6. **Campaign march rates per hour are sourced** for two cases only: Dundas 1788 "two miles and one quarter per hour" (ordinary march) and "two miles and a half per hour" (natural pace in common route marching) [V]. The 1791 text gives route steps, not hourly speeds, except a translator's note (1803) that works 88/min = 5,280 paces/h [V] [D].

---

## 1. Sources table

| # | Source | URL (worked) | Used for | Grade | Access notes |
|---|---|---|---|---|---|
| F1 | *Réglement concernant l'exercice et les manoeuvres de l'infanterie. Du 1.er Août 1791* (Paris, Magimel, 1791; Google Books scan via archive.org) | https://archive.org/download/bub_gb_oVAf_0KIv-gC/bub_gb_oVAf_0KIv-gC_djvu.txt (details: https://archive.org/details/bub_gb_oVAf_0KIv-gC) | Pace rates, intervals, close column, route column, change of front, deployment, square | [V] | OCR, about 23,500 lines. Some OCR errors ("ioo" for "100", "fquare"-style errors). Read by excerpts, not every page. |
| F2 | John Macdonald, *Rules and Regulations for the Field Exercise and Manoeuvres of the French Infantry, issued August 1, 1791*, 2 vols (1803), translator's notes | https://archive.org/download/11765928bsb/11765928bsb_djvu.txt (details: https://archive.org/details/11765928bsb) | English translation of F1; Prussian/Saldern comparison; square; deployment articles 402-410; route-march arithmetic | [V] | Title page read: "By JOHN MACDONALD, Esq." OCR of vol. 1 (about 1 MB). Second archive item 11765929bsb is a short fragment (not used). |
| D1 | Dundas, *Rules and Regulations for the Formations, Field-Exercise, and Movements, of His Majesty's Forces* (War-Office, 1792; "Regulations. 1792", Adjutant General's office, 1 June 1792) | https://archive.org/download/bim_eighteenth-century_regulations-1792-by-_great-britain-army-inf_1792/bim_eighteenth-century_regulations-1792-by-_great-britain-army-inf_1792_djvu.txt | Pace lengths and rates, quick time, wheels, wheel rule (line to column backward, column to line forward) | [V] | OCR is poor (long-s rendered as "ſ"; some words broken). Figures checked against the 1794 reprint (below). |
| D2 | Dundas, *Rules and Regulations ... of His Majesty's Forces* (1794 reprint) | https://archive.org/download/rulesandregulat00fawcgoog/rulesandregulat00fawcgoog_djvu.txt | Cross-check of pace figures only (75 / 108 / 120) | [V] (figures only) | Clean OCR for the figures. |
| D3 | Dundas, *Rules and Regulations ... of His Majesty's Forces* (1795 reprint) | https://archive.org/download/rulesandregulat00commgoog/rulesandregulat00commgoog_djvu.txt | Downloaded; not read beyond the first grep | [G] | Not used for figures. |
| D4 | Dundas, *Principles of Military Movements, chiefly applied to infantry* (1788) | https://archive.org/download/bim_eighteenth-century_principles-of-military-m_dundas-right-hon-sir-d_1788/bim_eighteenth-century_principles-of-military-m_dundas-right-hon-sir-d_1788_djvu.txt | Pace rates (80 ordinary, 120 quick, 150 maximum quick), close column and deployment, march rates per hour, deployment durations | [V] | Long-s OCR, some garbled dates ("In 8711814 178 5" read as 1785, uncertain). |
| X1 | Anon., *Neuestes Exercier-Reglement für die Infanterie ... nach den Grundsätzen des französischen Reglements vom 1ten August 1791* (German adaptation) | https://archive.org/download/10784648bsb/10784648bsb_djvu.txt | Downloaded; not read | [G] | Not used. It is an adaptation, not the French text. |
| — | Gallica texteBrut; HathiTrust full text; Google Books | Gallica and HathiTrust returned HTTP 403 from this sandbox. Google Books not attempted. | — | [G] | Not reached. |

Search that failed: the "Rules and regulations ... 1792" archive.org records for the Dundas 1792 book are several (bim_eighteenth-century_regulations-1792..., cihm_42232 (1794 microform), cihm_40650 (1793 microform), rulesandregulat00commgoog (1795), rulesandregulat00fawcgoog (1794)). I used the 1792 and 1794 items. Microform items were not opened.

---

## 2. Extracted items

### 2.1 Paces, 1791 French Règlement [V] (F1, F2)

- **Pas ordinaire (ordinary step), art. 20.** "La longueur du pas ordinaire sera de deux pieds, à compter d'un talon à l'autre, et la vitesse de 76 par minute." (F1, "Troisième Leçon, Principe du pas ordinaire direct".) Translator (F2, art. 20): "The length of the ordinary step shall be two feet, reckoning from heel to heel; and 76 of these paces shall be taken in a minute." Translator's note: "the French step will be two feet one inch and nearly five-tenths English measure" (F2).
- **Pas accéléré (accelerated step), art. 205-208.** Length "la même que celle du pas ordinaire, mais sa vitesse sera de cent par minute" (F1, art. 206). F2 (art. 206): "the length ... will be the same as that of the ordinary step, but one hundred of these steps must be taken in one minute." Art. 207: "Le pas oblique ne sera jamais accéléré."
- **Pas de charge, art. 108.** "Dans la charge et dans toutes les circonstances qui pourront exiger une grande célérité, ce pas pourra être porté jusqu'à 120 par minute : mais une troupe qui marcheroit ainsi long-temps ne pouvant guère manquer de se désunir, ... les troupes ne seront exercées habituellement qu'au pas accéléré de 100 par minute." (F1, Ecole du peloton, observations on the accelerated step.) So the charge rate is 120/min as a maximum, and the trained rate is 100/min.
- **Pas de route (route step), art. 251.** "La vitesse du pas de route sera dans cette école de 76 par minute ... mais dans l'école de bataillon, la vitesse du pas de route sera de 85 à 90, qui devra être habituellement celle des colonnes en route, lorsque la nature du pays et des chemins le permettra." (F1.)
- **Column march in road conditions, art. 174.** "L'allure ordinaire d'une colonne qui fait route dans de beaux chemins et dans un pays uni, doit être de quatre-vingt-cinq à quatre-vingt-dix pas par minute ; cette vitesse peut se soutenir facilement, quelle que soit la profondeur de la colonne ; mais dans les chemins gâtés par les pluies, dans les terres labourées, dans les sables ou dans les montagnes, l'allure doit être d'environ soixante-seize par minute ... Une colonne d'un régiment ou même d'une brigade pourra marcher facilement de quatre-vingt-dix à cent pas lorsqu'il sera nécessaire." (F1.)
- **Route-march arithmetic (translator), F2.** A marginal figure reads "Average number of paces in a minute, 88 ... 5280 Paces in an hour ... 10560 French feet in an hour." [V] This is the translator's illustration for the 85-90 route rate; it is not a Règlement article.

Conversions [D] (step length 0.6497 m):

| Pace | Rate | Speed |
|---|---|---|
| Ordinary (art. 20) | 76/min | 49.4 m/min = 0.823 m/s = **2.96 km/h** |
| Accelerated (art. 206) | 100/min | 65.0 m/min = 1.083 m/s = **3.90 km/h** |
| Charge, maximum (art. 108) | 120/min | 78.0 m/min = 1.299 m/s = **4.68 km/h** |
| Route, battalion school (art. 251) | 85-90/min | 55.2-58.5 m/min = 0.92-0.98 m/s = **3.31-3.51 km/h** |
| Route, rough ground (art. 174) | 76/min | = 2.96 km/h |
| Route, regiment or brigade pushed (art. 174) | 90-100/min | 3.51-3.90 km/h |
| Translator's 88/min route | 5,280 paces/h | 10,560 French feet/h = 3.43 km/h |

### 2.2 Intervals and distances, 1791 French [V] (F1, F2)

- **Between battalions in line/regiment.** "l'intervalle entre les bataillons sera de huit toises." (F1, regiment formation, Titre I, OCR lines ~66-72; repeated in the "Evolutions de ligne" section, OCR p. 298.) **8 toises = 15.6 m** [D]. The column version appears in the battalion-column rules: "distance de peloton, plus huit toises" between a battalion and the one ahead (F1, OCR ~16525-16535) and "l'espace égal à l'étendue du front de sa subdivision, plus l'intervalle de huit toises qui doit séparer les bataillons" (F1, OCR ~16870-16876).
- **Between divisions in close column (colonne serrée par division).** Art. 80-83: "la première gagnera ... l'espace de trois pas, qui doit la séparer de la deuxième dans la colonne" and "les divisions soient séparées entre elles par un intervalle de trois pas" (F1). **3 pas = about 1.95 m** [D] (pas = 2 pieds).
- **Between subdivisions in a column at distance de peloton.** "distance de peloton" (plus eight toises for battalions) is the spacing used when a battalion breaks into column (F1, OCR ~8536-8545 and 16525-16535). The French text does not give a numeric value for "distance entière" in the passages I read, so I give no metric value for full distance [G].
- **Column length example, art. 178.** "en supposant la longueur de la colonne de 600 toises" (F1). **600 toises = 1.17 km** [D]. This is an example of a battalion-plus column length used to explain why a column must not elongate, not a rule.
- **Deployment of a close column into line (translator, F2 art. 404-406).** "deployments shall be always square, because the first step taken will be to establish the column perpendicular to the line on which it is to deploy." And: "the column ... will be halted two paces, at least, short of them" (the markers). [V] There is no distance in metres in the text. F2 (art. 406): the two markers are "distant from each other a little less than the extent of the front of one of the grand divisions".
- **Halting a column for deployment, F1 art. 566.** The commanders of the three rear battalions "arrêteront leur première division à environ peloton et demi de distance de la queue du bataillon qui les précède" [V]. **One and a half peloton distances** [D] is the spacing in the square-against-cavalry drill.

### 2.3 Deployment (déploiement) from column to line, 1791 [V] (F1, F2)

- **Form column with full distance, then deploy.** The Règlement's battalion school has parts for each mode. F1 Titre IV (Ecole de bataillon): "La quatrième, les différentes manières de passer de l'ordre en colonne à l'ordre en bataille" (F1, OCR ~7947-7984).
- **Close column is formed from full distance by closing each division** (art. 71-85, "Ployer le bataillon en colonne serrée", F1, OCR ~8665-8790). The steps are: division commanders move in front of centre; each division is passed to the centre as the column closes; the first division gains "l'espace de trois pas" and enters the close column "carrément et parallèlement" (art. 80).
- **Column of attack.** "Former la colonne d'attaque et la déployer." (F1, lesson 7 of the Ecole de bataillon, OCR ~15756.) No time or distance given for it.
- **Deployment times and distances.** Not in the 1791 text. I searched for "minute", "heure" and "lieue": the only time references are paces per minute and the sentence "la marche durera plusieurs heures de plus que si elle s'étoit faite en bon ordre" (F1, OCR ~9903, route marching in bad order). [G] for deployment time.
- **Deployment distance (from enemy).** Not in the 1791 text. [G].

### 2.4 Change of front (changement de front), 1791 [V] (F1)

- "Le bataillon étant en bataille, le chef de bataillon voulant lui faire changer de front ... placera toujours deux jalonneurs à un peu moins que distance de peloton l'un de l'autre, sur la nouvelle direction, et devant le peloton qui devra servir de base d'alignement." (F1, "Changement de front", OCR ~15011-15040, art. 619-620, p. 378.) The manoeuvre is by platoon wheel ("par peloton = demi à droite"), not by a timed sequence.
- **Time for a change of front: not stated.** [G].

### 2.5 Column of route vs column of manoeuvre, 1791 [V] (F1)

- Drummers: "En colonne de manœuvre, les tambours marcheront à hauteur du cinquième peloton de leurs bataillons, du côté opposé au guide. ... Dans la colonne en route, ainsi que dans le passage du défilé en avant et en retraite, ils marcheront à la tête de leurs bataillons respectifs, dans les intervalles." (F1, Ecole de peloton, VI leçon, OCR ~7807-7820.)
- Pace distinguishes route (85-90/min in the battalion school; art. 174, 251). The manoeuvre column keeps the drill pace (76 ordinary, 100 accelerated).
- Art. 175-179: a column in route must keep "un mouvement égal et réglé" and must not let distances open. Art. 176 "Une subdivision ne doit jamais laisser trop d'intervalle entre elle et la subdivision précédente" [V].

### 2.6 Square against cavalry, 1791 [V] (F1, F2)

This is the only square procedure in the 1791 text I found. It is a column-to-square drill, not a "form square from line" drill.

- **Trigger.** "Dans un pays ouvert, et pouvant être harcelée sur les deux flancs par des hussards ou de la cavalerie, le commandant en chef fera serrer la colonne à distance de section, puis former les divisions de pied ferme" (F1, art. 564, OCR ~22205-22216, V partie, Evolutions de ligne p. 406).
- **Skirmishers and guns.** Art. 567: the regimental guns move to the flanks "à hauteur de l'intervalle de leurs bataillons". Art. 569: "si le commandant en chef voit l'ennemi s'approcher en force ... il arrêtera la colonne, fera rappeler pour faire rentrer les tirailleurs ... et commandera: 1. Formez le carré." Skirmishers on the flanks were "à quinze ou vingt pas de la colonne" (art. 568).
- **Forming.** The square is formed by sections on the central line: art. 573-577: "Par section à droite et à gauche en bataille" ... "Marche" ... "les deux sections de droite de chacune se formeront à gauche en bataille, et les deux sections de gauche de chacune, se formeront à droite en bataille" (F1). The two leading divisions do not move; the two rear divisions face about (art. 577).
- **F2 translation (art. XIV, "When the column of march forms an oblong hollow square, six deep, in order to oppose cavalry").** Art. 564 (F2): column of four battalions in column of companies "in danger of being harassed by the hussars or cavalry". Art. 580: "When the square being formed, the commander in chief will order ... Guides, à vos places." F2 adds a note on the Prussian hollow square (a "continued wheel on a moveable pivot"), which the translator calls weaker.
- **Time to form.** Not stated. [G].

### 2.7 Dundas 1792 Regulations [V] (D1, D2)

- **Pace length.** "The length of each pace, from heel to heel, is 30 inches, and the recruit must be taught to take 75 of these steps in a minute, without tottering, and with perfect steadiness." (D1.) **30 in = 0.762 m**.
- **Ordinary time.** "ORDINARY TIME (75 steps in the minute)" (D1, "points of march" passage, OCR ~2410-2420). 75 x 0.762 m = 57.2 m/min = 0.953 m/s = **3.43 km/h** [D].
- **Quick time.** "a quick time, which is 108 steps in the minute, each of 30 inches, making 270 feet in a minute" (D1). 108 x 0.762 m = 82.3 m/min = 1.37 m/s = **4.94 km/h** [D]. The 1794 reprint gives the same figure (D2, "Quick time, 108").
- **Quickest / wheeling time.** "quickest time, or wheeling march, is 120 steps of 30 inches each, or 300 feet in the minute" (D1). 120 x 0.762 m = 91.4 m/min = 1.52 m/s = **5.49 km/h** [D]. D2: "Quickest, or wheeling time, 120". 
- **Wheeling step.** "the outward file stepping 33 inches, whether the wheel is from line into column, during the march in column, or from column into line" (D1). 33 in = 0.838 m [D]. The wheeling pace is the same 120/min.
- **File-march step.** The 1792 text does not give a separate file-march step length in the passages I read [G]. The 24-inch file step is from Dundas 1788 (see 2.8).
- **Wheel rule.** "all wheels of the battalion, or line, (when halted and when the divisions do not exceed 16, or 18 files,) into column, should be backward. — And all wheels from column into line, forward." (D1.) This is the Dundas wheel-direction rule; it is not a time.
- **Distances between close columns before deploying.** "to regulate distances between close columns, before deploying" (D1, a small-distance alteration, OCR ~4782). No value given [G].
- **Form columns "within thirty paces of the new position".** D1, OCR ~9190: "when he arrives within thirty paces of the new position, in which he is to form". Used for a column of platoons approaching its formation point [V].
- **Change of front.** The 1792 index lists a change of front by counter-march (OCR ~7214: "16th. Change front by the counter"). No time or distance read [G].
- **Eighteen manoeuvres.** The 1792 book's OCR contents list runs to the manoeuvres (wheelings, marches, files); I did not enumerate all 18. The 1798 reprint is titled as containing "eighteen manoeuvres" (catalogue record only). [G].

### 2.8 Dundas 1788 Principles of Military Movements [V] (D4)

- **Ordinary march.** "The ordinary, or slow march, may be eighty in a minute; each step, thirty inches. It is the pace in parade, common marching in front, and on all occasions where greater celerity is not ordered. It is nearly at the rate of two miles and one quarter per hour." [V] 80 x 0.762 = 61.0 m/min = 1.02 m/s = **3.66 km/h**; 2.25 miles/h = 3.62 km/h [D]. Consistent.
- **Quick march.** "The quick march may be one hundred and twenty in a minute, each step 30 inches. It is the pace in all wheelings, and in all filings of divisions from line to column, or from column to line; and for quick movements in front ... This step may, on urgent motives, be increased to one hundred and fifty in a minute; beyond that degree of quickness, it becomes a run." [V] 120/min = **5.49 km/h**; 150/min = **6.86 km/h** [D].
- **File-march step.** "in movements in file, it will be found necessary to shorten it: it must therefore on such occasion be made at twenty-four inches, in order to insure correct distances." [V]
- **Natural pace of common route marching.** "In common route marching, the same regularity of step cannot be required ... The battalion or column may be carried on at a natural pace of two miles and a half per hour" (D4, OCR ~16466-16476). [V] 2.5 miles/h = **4.02 km/h** [D].
- **Close column to deploy: spacing.** "There will be a distance of two paces from battalion to battalion when halted in close column to deploy." [V] Two paces at 30 in = 1.52 m [D].
- **Close column deployment steps.** The Dundas sequence: (1) platoons "choose up to quarter distance to the leading one" as the column approaches the alignement; (2) the column "halts exactly in the alignement, and its rear marches up close"; (3) every other platoon faces and doubles to the right or left; (4) the whole closes to the front (D4, OCR ~10640-10670, "From close column the battalion is formed by three manners of deployment"). No timing.
- **Deployment from a central division.** "when the head of [the column] is arrived within two hundred paces of the point where it is to be placed in the alignement" the outer battalions face and march to the flanks, the central battalion advances, "and the other battalions ... with an interval betwixt each, equal to the front of two platoons" (D4, OCR ~10975-11000). **200 paces = 152 m; "two platoons" front [V] (platoon front not given in the passage read) [G] for metres.**
- **Warning on deployment.** "Deploying from close column, though in many situations, a most accurate method of taking up a given and fixed position in line, is not on all occasions to be preferred to the marches of the open column; for if once the operation is begun, the line must be completely formed before any other movement can commence" (D4, OCR ~10457-10496). [V]
- **Prussian practice.** "The Prussians were formerly accustomed to begin the deploy from the close column of several battalions in depth ... The deployment of a considerable column is more practised as a cavalry than as an infantry method of formation" (D4, OCR ~11428-11445). [V]
- **Deployment durations quoted by Dundas [V] (D4).** Read as examples, not as drill rules:
  - "Thirty-five squadrons of cavalry, making about 4000 men, marched from camp in two columns ... In less than two minutes one full line of thirty-five squadrons was most correctly formed, extended above an English mile" (OCR ~11540-11553; OCR date "178 5" garbled, read as 1785). **Cavalry, two-squadron-front columns, 2 min to line** [V].
  - "The first line was perfectly formed in fourteen minutes from entering the alignement. The second line required twelve minutes more. The general front was about two thousand two hundred ..." (OCR ~11700-11710; the passage describes a Silesian infantry manoeuvre; date not confirmed in the text I read). **Infantry, two lines: 14 min and 12 min** [V]. This is one review, not a battle.
  - "The columns ought to be formed in half an hour, from the time the leading battalion or squadron begins to move." (OCR ~17410-17412, in an orders-of-march passage; context unidentified.) **Formation of whole columns: 30 min** [V].
  - "Silesian infantry ... march along it in column of half companies for about an hour and a quarter; halt at the signal of a cannon, and form in a most correct line, extending two English miles and a half." (OCR ~9418-9425, the 1785 example.) **About 75 min to march on alignment, then form** [V].
- **Campaign march rate (orders passage, ~3 miles in 1.25 h, OCR ~17955).** "... not exceed three miles in an hour and a quarter." Context is Prince Ferdinand's march orders; the exact subject of the sentence is not clear from the OCR. I give it as printed; conversion would be 2.4 mph = 3.86 km/h [D], but treat as ambiguous [G].
- **Square.** The 1788 text describes a Berlin manoeuvre "the square, or rather oblong, was now formed" (OCR ~16008-16026) by battalion column movements. No time or metres [V] for the movement.

---

## 3. Parameter table

Values for the simulator's parameter file. "Range" is the spread I would use. Where a value is sourced, the range is the source's own spread, not a guess.

| Parameter | Value | Range | Grade | Source |
|---|---|---|---|---|
| French pas ordinaire, step length | 2 pieds = 0.650 m | 0.648-0.650 m | [V] + [D] | F1 art. 20; F2 translator |
| French pas ordinaire, rate | 76 steps/min = 2.96 km/h | — | [V] + [D] | F1 art. 20 |
| French pas accéléré, rate | 100 steps/min = 3.90 km/h | — | [V] + [D] | F1 art. 206 |
| French pas de charge (max) | 120 steps/min = 4.68 km/h | 100-120 (habitual 100) | [V] + [D] | F1 art. 108 |
| French route, battalion school | 85-90 steps/min = 3.31-3.51 km/h | 85-90 | [V] + [D] | F1 art. 251 |
| French route, rough ground | 76 steps/min | 76 | [V] | F1 art. 174 |
| French route, regiment/brigade pushed | 90-100 steps/min | 90-100 | [V] | F1 art. 174 |
| French battalion interval (line/column) | 8 toises = 15.6 m | — | [V] + [D] | F1 Titre I; Evolutions de ligne |
| French close-column division spacing | 3 pas = 1.95 m | — | [V] + [D] | F1 art. 80-83 |
| French halt short of column for deploy | 1.5 peloton distances | — | [V] (distance in peloton, not metres) | F1 art. 566 |
| French column length example | 600 toises = 1.17 km | — | [V] + [D] | F1 art. 178 (example only) |
| Dundas 1792 ordinary time | 75 steps/min, 30 in = 3.43 km/h | 75 | [V] + [D] | D1; D2 |
| Dundas 1792 quick time | 108 steps/min, 30 in = 4.94 km/h | 108 | [V] + [D] | D1; D2 |
| Dundas 1792 quickest / wheeling | 120 steps/min, 30 in = 5.49 km/h | 120 | [V] + [D] | D1; D2 |
| Dundas 1792 wheel outward file step | 33 in = 0.84 m | — | [V] + [D] | D1 |
| Dundas 1788 ordinary march | 80 steps/min, 30 in = 3.66 km/h (text: 2.25 mph) | 75-80 (1788 vs 1792) | [V] + [D] | D4 |
| Dundas 1788 quick march | 120 steps/min = 5.49 km/h; up to 150 = 6.86 km/h | 120-150 | [V] + [D] | D4 |
| Dundas 1788 natural route pace | 2.5 mph = 4.02 km/h | — | [V] + [D] | D4 (OCR ~16466-16476) |
| Dundas 1788 file step | 24 in = 0.61 m | — | [V] + [D] | D4 |
| Dundas 1788 gap between battalions when deploying from close column | 2 paces = 1.52 m | — | [V] + [D] | D4 (OCR ~10515) |
| Dundas 1788 deploy-from-central-division start | 200 paces = 152 m | — | [V] + [D] | D4 (OCR ~10975) |
| Dundas 1788 cavalry line from column | 2 min, 35 squadrons, >1 English mile | — | [V] | D4 (OCR ~11540-11553; date garbled) |
| Dundas 1788 infantry two-line formation | 14 min first line, 12 min second | — | [V] (one review) | D4 (OCR ~11700-11710) |
| Dundas 1788 whole-column formation | 30 min | — | [V] (orders passage) | D4 (OCR ~17410) |
| Column march rate per hour (campaign) | 2.25-2.5 mph = 3.6-4.0 km/h | 3.6-4.0 | [V] + [D] | D4 |
| Translator's route figure | 88 steps/min = 5,280 paces/h = 3.43 km/h | — | [V] + [D] | F2 marginal figure |
| Square: fire-or-form time vs cavalry | **not found** | — | [G] | — |
| Battalion deployment time (1791) | **not found** | — | [G] | — |
| Change-of-front time (1791 or 1792) | **not found** | — | [G] | — |
| Deployment distance from enemy | **not found** | — | [G] | — |
| Full-distance (distance entière) spacing in metres | **not found** in passages read | — | [G] | F1 |

---

## 4. Corrections to `march_and_deployment.md`

- **1791 pace rates now [V].** Earlier notes had 76/min and 100/min as [S] via the Noailles letter. The 1791 text confirms them (art. 20, art. 206) and adds the charge maximum of 120 (art. 108) and route rates of 85-90 (art. 251).
- **1791 step length now [V].** The earlier "2 ft vs 2 ft 2 in ambiguity" is resolved: the French text says two pieds "d'un talon à l'autre", and the translator gives 2 ft 1.5 in English = 0.648 m.
- **Dundas quick step.** Earlier: "110/min (brief), unverified". Now: 108/min in 1792 and 1794 [V]; 120/min for quickest/wheeling [V]; 120/min in 1788 [V].
- **Dundas ordinary step.** Earlier: not read. Now: 75/min (1792) [V] and 80/min (1788) [V]. The two editions differ.
- **Battalion interval.** Earlier: Steuben 20 paces [V]. Now also: French 8 toises = 15.6 m [V]; Dundas 1788 two paces when halted in close column for deploy [V].
- **Deployment times.** Earlier: the only timings were Leuthen/Austerlitz/Waterloo narrative [S]. Now: Dundas 1788 gives two timings for formations (14/12 min infantry lines; 2 min cavalry; 30 min whole columns) [V]. These are drill examples, not battle timings.
- **Campaign march rate.** Earlier: not sourced. Now: Dundas 1788 gives 2.25 and 2.5 miles per hour [V] (3.6 to 4.0 km/h).

---

## 5. Gaps

1. **Deployment time per battalion, in minutes, from a column in the 1791 text.** Not in the Règlement, which gives paces and not durations. Check the Prussian Exerzierreglement 1788 (Macdonald F2 quotes Saldern's Tactics) and Guibert.
2. **Change-of-front time.** Not in either source I read. The 1791 text gives the procedure (art. 619-620) without a timing.
3. **Square formation time.** The 1791 square (art. 564-580) is read, but no timing is given.
4. **Deployment distance from enemy.** Not in any text read. Dundas 1788 uses 200 paces for the start of a central-division deployment and 300 paces between lines [V], but these are drill spacings, not a battle deployment distance.
5. **Full distance (distance entière) in metres.** The 1791 text uses the term throughout but I did not find a numeric definition in the passages read. A full read of the Ecole du peloton section (art. 150-175 approx.) is needed.
6. **Dundas 1792 eighteen manoeuvres.** Not enumerated. The 1792 OCR is poor for the contents pages. Next step: read the 1792 "Manoeuvres" part in full.
7. **Dundas 1795 reprint (rulesandregulat00commgoog).** Downloaded but not read. Check for any 1795 change to the pace figures.
8. **Gallica and HathiTrust.** Both returned HTTP 403 from this sandbox. Gallica texteBrut for Règlement 1791 may give cleaner OCR than archive.org.
9. **Macdonald vol. 2.** Only vol. 1 OCR was read (archive item 11765928bsb). The second archive item (11765929bsb) is about 117 KB and was not used.
10. **Dundas 1788 date-garbled passage** (cavalry two minutes, OCR "178 5"). Verify the year before citing it in the sim documentation.
11. **Ordre mixte, Muir and Oman.** Not part of this brief.

Known limitations:
- The OCR is from scanned copies. Some figures could be OCR errors (for example "ioo" for "100" in the 1791 text, read as "cent" elsewhere in the same paragraph; the Prussian quick-deploy rate in F2 is garbled as "ro$", so I did not use it).
- Page references are from OCR headers, which are only partly legible. Article numbers are as printed and may be misread by OCR in a few places.
- I read passages by excerpt, not every page. "Not found" means not found in the passages I read and in keyword searches of the full text, not a proof of absence.
