# Drill paces, marching cadence and charge practice by era and army

Research note for the battle simulator. Scope: ordered marching paces (cadence, step length, speed in m/s), where and when troops broke into a run or charge, who set the pace, systematic drift, and achieved speeds in real attacks.

Status legend: **V** = verified against a fetched text in this session; **S** = secondary or search-snippet only; **D** = derived by arithmetic from V/S inputs; **U** = unverified, recalled from memory, not confirmed; **G** = gap, not found.

Conversion: 1 Roman mile = 1,479 m; 1 yard = 0.9144 m; 1 in = 0.0254 m; 1 foot = 0.3048 m; 1 Attic stadion ~185 m (Olympic 192.3 m).

---

## 1. Cadence and step length by army

### 1a. Roman (Vegetius, *Epitoma rei militaris* 1.9)

- Military step: 20 miles in 5 "summer hours" (recruit training standard). **S** (secondary quote via https://en.wikipedia.org/wiki/Military_step; also search snippet from https://classicsforall.org.uk/sites/default/files/uploads/Bellaria%20Part%202/CfA%20Bellaria%20104%20Vegetius%202.pdf).
- Full step: 24 miles in the same time. **S** (same sources).
- Beyond these, "they no longer march but run, and no certain rate can be assigned." **S** (Wikipedia Military step, quoting Vegetius).
- No cadence (steps/min) or step length is given in this passage. **G**.
- Summer-hour length is uncertain: 5 summer hours may equal 5 to 6+ modern hours (sources disagree; the summer hour is a fraction of a longer daylight day). **G** (flagged in search results only).
- Derived speeds (D): 29.6 km / 5 h = 1.64 m/s at 60-min hours; 29.6 km / 6 h = 1.37 m/s. Full step 35.5 km / 5 h = 1.97 m/s; / 6 h = 1.64 m/s. Working range for the military step is 1.3 to 1.6 m/s, full step 1.6 to 2.0 m/s.
- Note this is a training standard for recruits, not a record of combat or campaign marches. Vegetius (late 4th c. AD) is not a reliable source for the actual late-Roman army.

### 1b. Greek hoplites (classical)

- No cadence figures in the sources checked. **G**.
- Thucydides 5.70 is the only detailed source on rhythm: the Spartan army advanced "slowly and to the music of many flute-players." **V** (text fetched from https://www.livius.org/sources/content/thucydides-historian/the-battle-of-mantinea-418-bce/, translation of Thucydides, Mantinea 418 BCE).
- The flutes "are a standing institution in their army, that has nothing to do with religion, but is meant to make them advance evenly." **V** (same source, 5.70).
- So the Spartan army kept a steady, metered step, while the Argives and their allies advanced "with haste and fury." **V** (same source, 5.70).
- Hoplite speed for a metered advance is not stated; use the general hoplite walking range (1.0 to 1.3 m/s) as an assumption, **U**.

### 1c. Medieval foot

- No sourced cadence figures found in this session. **G**. The simulator should treat medieval foot as ordinary march ~1.0 to 1.3 m/s with no drilled quick step. **U**.

### 1d. British and Continental drill: Steuben (US, 1779), Dundas (British), French 1791

**Steuben, *Regulations for the Order and Discipline of the Troops of the United States* (1779)**

- Common step: "Is two feet, and about seventy-five in a minute." **V** (fetched from https://en.wikisource.org/wiki/Revolutionary_War_Drill_Manual, ch. V "The Common Step").
- Quick step: "Is also two feet, but about one hundred and twenty in a minute." **V** (same source, ch. V "The Quick Step").
- Charge sections (ch. XI art. 2) say the line "quickens their step" with no numeric rate. **V**.
- D: common 75 x 0.610 m = 45.7 m/min = **0.76 m/s**. Quick 120 x 0.610 = 73.2 m/min = **1.22 m/s**.

**Dundas, *Principles of Military Movements* (British)**

- Ordinary step ~75 paces/min, quick step ~108 paces/min, 30-inch pace. **S** (table cited in https://www.e-rara.ch/zut/content/pagetext/21153679 ; secondary discussion at https://www.tapatalk.com/groups/2nd95thrifles/sir-henry-clinton-on-drill-t1384-s30.html lists 75/108/120).
- A Hamilton Papers annotation gives the English step as 30 inches at **80** ordinary and **120** quick, citing Dundas pp. 42-43; this conflicts with the 75/108 figures and probably reflects a different edition. **S** (https://founders.archives.gov/documents/Hamilton/01-24-02-0270).
- Publication date: the query said 1792, but Wikipedia (https://www.wikipedia.org/wiki/Sir_David_Dundas) gives 1788 as first publication, and a Wellcome Collection record gives 1795 for a copy. Neither source confirms 1792. **S/U**: treat the edition as unresolved.
- D (using 75 and 108, 0.762 m pace): ordinary 57.2 m/min = **0.95 m/s**; quick 82.3 m/min = **1.37 m/s**. Using the 120 quick figure: **1.52 m/s**.

**French, *Règlement concernant l'exercice et les manoeuvres de l'infanterie* (1 August 1791)**

- The regulation itself exists (catalogued at https://collections.americanrevolutioninstitute.org/record/17625 and the French Ministry of Defence library). **V** (existence only).
- The cadences recalled for it are pas ordinaire 76/min, pas accéléré 100/min, pas de charge 120/min (step about 75 cm). **U**: my searches did not return the text or any source confirming these figures; the one number-bearing result was an American manual. Verify against the 1791 text before use.
- D (if confirmed, 0.75 m step): ordinary 76 x 0.75 = 57 m/min = **0.95 m/s**; accéléré 100 x 0.75 = **1.25 m/s**; charge 120 x 0.75 = **1.5 m/s**.

**Prussian, Austrian, Russian**: no sourced figures found. **G**.

### 1e. American Civil War: Hardee, *Rifle and Light Infantry Tactics* (1855)

- Common time: about 90 steps/min, 28-inch step, about 70 yd/min. **S** (snippets from https://civilwartalk.com/goto/post?id=2273604 and https://drillnet.net/manualarms_1.htm; the wording "Common time is 90 steps per minute, length 28 inches. This covers 70 yards a minute" appears in the search results).
- Quick time: 110 steps/min, 28-inch step, about 85.5 yd/min. **S** (same sources).
- Double-quick: 165 steps/min, 33-inch step, about 151 yd/min. The manual allowed up to 180 per minute under urgent circumstances. **S** (same sources).
- D: common 90 x 0.711 m = 64.0 m/min = **1.07 m/s**; quick 110 x 0.711 = 78.2 m/min = **1.30 m/s**; double 165 x 0.838 = 138.3 m/min = **2.31 m/s**; urgent 180 x 0.838 = 150.8 m/min = **2.51 m/s**.
- Cross-check: the fetched summary of https://en.wikipedia.org/wiki/Military_step gives modern US quick time 120/min at 30 in (76 cm) and double time about 180 at 36 in. The Hardee numbers are older and use shorter steps; the simulator should use the period figures.

**Other modern reference (for sanity only)**: modern US quick time 120/min x 0.76 m = 1.52 m/s; double time 180 x 0.914 m = 2.74 m/s. **V** (Wikipedia Military step).

---

## 2. Distance at which troops broke into a run or charge

- **Marathon (490 BCE)**: Herodotus 6.112 says the space between the armies was "no less than eight stadia" (about 1.5 km at 185 m stadion; 1.54 km at Olympic stadion). **V** (Wikipedia Battle of Marathon, citing Herodotus 6.112, note 81: https://en.wikipedia.org/wiki/Battle_of_Marathon).
- Herodotus implies the Athenians ran the whole distance; this is "generally thought to be impossible under the weight of hoplite armour." **V** (same article, note 87).
- The more likely model: march until within the archers' "beaten zone" (about 200 m), then break into a run. **V** (same, note 88, attributed to a modern scholar). Lazenby (1993) argues they "broke into a trot when the arrows began to fall." **V** (same, note 96).
- Derived: charge phase about 200 m at a run, roughly 3 m/s for 60 to 70 s. Assumption **U**.
- **Cunaxa (401 BCE)**: Secondary accounts say the Greeks began their advance from about 600 to 800 yards (about 550 to 730 m) and then broke into a run, with the paean. **S** (https://www.historynet.com/?p=13754633 and https://warfarehistorynetwork.com/?p=7508). Xenophon's exact wording (Anabasis 1.8, 1.10) could not be fetched. **G** for the primary text.
- **Mantinea (418 BCE)**: Argives and allies "advancing with haste and fury" against the Spartans' slow flute-paced advance. **V** (livius.org, 5.70). No charge distance given. **G**.
- **Romans (pila at about 15 m, then charge)**: no source checked. **G**.
- **Napoleonic bayonet charges (pas de charge start point, how often a bayonet charge ran)**: no sourced figures found. The standard view (not verified here) is that columns walked to about 100 to 200 m and then advanced at the charge pace, while actual bayonet melee was rarely a run. **U**.
- **Highland charge and Swiss pike**: no sources checked. **G**.
- **Pickett's Charge (Gettysburg, 3 July 1863)**: the infantry column stepped off at about 2:00 pm and "lasted less than an hour"; the men "marched deliberately in line" and quickened only within a few hundred yards of the enemy; the last cover (the Emmitsburg Road depression) was about 300 yd (274 m) from the Union line; fire began at about 400 yd. **S** (Wikipedia Pickett's Charge, citing Coddington 1984 p. 502; Hess 2001 pp. 162, 171; Sears 2003 pp. 415, 424-26; Clark 1987 p. 137; https://en.wikipedia.org/wiki/Pickett%27s_Charge).
- The distance is "nearly three-quarters of a mile across open fields," about 1.2 km. **S** (same article). The user's figure of 1.2 km is consistent with this.

---

## 3. Who set the pace, and early running / loss of order

- Thucydides 5.70 says the Spartan flute-players existed to "make them advance evenly," which implies the army's pace was set centrally by the music, not by individual units. **V**.
- Steuben's 1779 regulations set a commander-given march rate (common or quick, ordered by the officer) and a quickening of the step in the charge. **V** (Wikisource, ch. V and ch. XI).
- Cunaxa and Mantinea loss-of-order: no fetched source confirms that the phalanx lost its line by running too early. Secondary descriptions say the Greek right ran and pursued but do not quantify the drift or the loss of order. **G**.
- Pickett: the charge was ordered as a single "quick march" by division commanders, with no sourced evidence of individual units outrunning the line. **G**.

---

## 4. Rightward drift

- Thucydides 5.71.1: "All armies are alike in this: on going into action they get forced out rather on their right wing." **V** (livius.org, 5.71). Each man shifts right to shelter his unshielded right side behind his neighbour's shield. This is a systematic drift of the whole line toward the right.
- At Mantinea the Mantineans overlapped beyond the Sciritae, and the Spartans and Tegeans overlapped the Athenians. **V** (5.71.2).
- Drift in the simulator: model as a slow lateral shift of the front line to the right of the attacker, separated from speed. **U** for magnitude; the sources give direction and mechanism, not a rate.
- Napoleonic and 19th-century column drift: no sourced magnitudes found. **G**.

---

## 5. Achieved speeds in actual attacks

- **Pickett's Charge**: about 1.2 km (3/4 mile) in under an hour, from a 2:00 pm step-off; the approach to the Emmitsburg Road was roughly 15 min by one account. Average advance speed D: 1.2 km / 20 min = **1.0 m/s**; 1.2 km / 45 to 60 min = **0.33 to 0.44 m/s** (including halts and fire). **S**; the 20-minute figure in the request is not confirmed by a fetched source.
- **D'Erlon's attack at Waterloo (18 June 1815)**: no timing or distance found in searches. **G**. Use the Napoleonic deliberate-attack pace (about 1.0 m/s for ordinary march) as the working assumption. **U**.
- **Napoleonic 1 km in a battle**: no fetched source gives a time for 1 km. Working estimate: deliberate column attack 1.0 m/s (about 17 min per km), with artillery and fire halts pushing the average to 0.6 to 0.8 m/s. **U**.
- **Marathon**: 1.5 km with a run only for the last ~200 m (derived above). **S**.

---

## 6. Recommended pace values (m/s)

Speeds are for simulation use, derived from the step-length x cadence figures above. Confidence reflects source quality.

| Era / army | Pace order | Steps/min | Step (m) | Speed (m/s) | Working range (m/s) | Confidence |
|---|---|---|---|---|---|---|
| Roman (Vegetius) | military step (ordinary march) | not given | not given | 1.4 | 1.3 to 1.6 | Low (D from S; summer-hour length uncertain) |
| Roman | full step | not given | not given | 1.8 | 1.6 to 2.0 | Low (same) |
| Roman | run | n/a | n/a | 3.0 | 2.5 to 3.5 | Low (U, no source) |
| Hoplite (Greek) | steady advance (Mantinea Spartan, flute-paced) | not given | ~0.7 | 1.1 | 1.0 to 1.3 | Low (U; Thucydides gives rhythm, no numbers) |
| Hoplite | charge / run | n/a | n/a | 3.0 | 2.5 to 3.5 | Low (U) |
| Steuben (US 1779) | common step | 75 | 0.61 | 0.76 | 0.7 to 0.8 | High (V) |
| Steuben (US 1779) | quick step | 120 | 0.61 | 1.22 | 1.2 to 1.3 | High (V) |
| Dundas (British) | ordinary | 75 | 0.76 | 0.95 | 0.9 to 1.0 | Medium (S, edition unresolved) |
| Dundas (British) | quick | 108 | 0.76 | 1.37 | 1.3 to 1.5 | Medium (S) |
| Dundas (British) | quick (alt edition) | 120 | 0.76 | 1.52 | 1.4 to 1.6 | Low (S; conflicting edition) |
| French 1791 | pas ordinaire | 76 | 0.75 | 0.95 | 0.9 to 1.0 | Low (U, figure not verified) |
| French 1791 | pas accéléré | 100 | 0.75 | 1.25 | 1.2 to 1.3 | Low (U) |
| French 1791 | pas de charge | 120 | 0.75 | 1.5 | 1.4 to 1.6 | Low (U) |
| Hardee (US 1855) | common | 90 | 0.71 | 1.07 | 1.0 to 1.1 | Medium-high (S, several concordant sources) |
| Hardee (US 1855) | quick | 110 | 0.71 | 1.30 | 1.25 to 1.35 | Medium-high (S) |
| Hardee (US 1855) | double-quick | 165 | 0.84 | 2.31 | 2.2 to 2.5 | Medium-high (S) |
| Hardee (US 1855) | urgent double | 180 | 0.84 | 2.51 | 2.4 to 2.7 | Medium (S) |
| Napoleonic line/column | deliberate attack, ordinary pace | ~76 (assumed) | 0.75 | 0.95 | 0.8 to 1.0 | Low (U) |
| Napoleonic | charge run (last ~100 to 200 m) | ~120 (assumed) | 0.75 | 1.5 to 2.5 | 1.5 to 2.5 | Low (U) |

Notes on the table:
- Steps/min and step lengths are the period drill values; speeds are D from those.
- The "charge" and "run" rows are assumptions. The sources (Marathon, Pickett, Vegetius) give distances, not speeds, for the run phase.
- For the simulator, ordinary march speed for ordinary-era troops should be about 1.0 m/s, and quick 1.3 m/s, with charges at 2.2 to 2.7 m/s over short distances.

---

## 7. Gaps and next steps

- French 1791 regulation: fetch the 1791 text (library.bibliotheques-numeriques.defense.gouv.fr copies exist) and check the 76/100/120 figures and step length. **Priority**.
- Hardee 1855: fetch the manual or a Gutenberg/archive.org copy to confirm 90/110/165 and the step lengths.
- Dundas: confirm the edition and figures (75/108 vs 80/120) from a bibliographic record. The 1792 date in the request was not confirmed.
- Vegetius 1.9: fetch the Latin/English text (not reachable this session; Penelope returned a DNS failure, archive.org returned 403).
- Xenophon Anabasis 1.8 and 1.10 (Cunaxa): Gutenberg and Perseus returned 502/503. Fetch later.
- Waterloo (D'Erlon), Pickett's exact timing, Napoleonic bayonet charge distances, Highland and Swiss pike, Roman pila distance: not found. Candidate sources: Ropes, *The Campaign of Waterloo* (Gutenberg 56995); Coddington 1984; Hess 2001; Sears 2003; Hanson/Lazenby on Marathon.

## 8. Source list (all fetched in this session unless marked)

- Thucydides 5.70-5.71 (English): https://www.livius.org/sources/content/thucydides-historian/the-battle-of-mantinea-418-bce/ (fetched, V)
- Steuben 1779 Regulations, ch. V and XI: https://en.wikisource.org/wiki/Revolutionary_War_Drill_Manual (fetched, V)
- Wikipedia, Military step (secondary; Vegetius quote, modern US/Commonwealth figures): https://en.wikipedia.org/wiki/Military_step (fetched, S)
- Wikipedia, Battle of Marathon (Herodotus 6.112, notes 81, 87, 88, 96): https://en.wikipedia.org/wiki/Battle_of_Marathon (fetched, S)
- Wikipedia, Pickett's Charge (distances, timing, citing Coddington, Hess, Sears, Clark): https://en.wikipedia.org/wiki/Pickett%27s_Charge (fetched, S)
- Hamilton Papers annotation on Dundas (80/120): https://founders.archives.gov/documents/Hamilton/01-24-02-0270 (snippet, S)
- Dundas table, e-rara.ch: https://www.e-rara.ch/zut/content/pagetext/21153679 (snippet, S)
- Dundas edition/date: https://www.wikipedia.org/wiki/Sir_David_Dundas (snippet, S); https://wellcomecollection.org/works/h4rzckky (snippet, S)
- Hardee 1855 figures: https://civilwartalk.com/goto/post?id=2273604 ; https://drillnet.net/manualarms_1.htm (snippets, S)
- Cunaxa secondary: https://www.historynet.com/?p=13754633 ; https://warfarehistorynetwork.com/?p=7508 (snippets, S)
- Vegetius 1.9 secondary: https://classicsforall.org.uk/sites/default/files/uploads/Bellaria%20Part%202/CfA%20Bellaria%20104%20Vegetius%202.pdf (snippet, S)
- Regulation de 1791, catalogue record: https://collections.americanrevolutioninstitute.org/record/17625 (snippet, existence only)

Unreachable this session (502/503/403/DNS): Gutenberg Anabasis (1170), Perseus Thucydides and Anabasis mirrors, Penelope Vegetius, archive.org Vegetius (403), Wikipedia "Marching rates" PDF (404), armyheritage.org marching-rates PDF (404).

No files other than this one were edited. No git commit made.
